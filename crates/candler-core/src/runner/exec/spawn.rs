//! Starting one attempt of a run in its container, with a reader that watches the output live.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::time::sleep;

use candler_harness::reader::{FrameIn, ReaderError, TraceReader};
use candler_harness::spec::Observed;
use candler_schemas::primitives::RunKey;
use candler_schemas::raw::{RawFrame, RawRef, StreamName};
use candler_schemas::trace::{Session, SessionEvent};

use super::session::SessionWatch;
use crate::isolation::{EndFacts, IsolatedRequest, Isolation, IsolationError};
use crate::runner::Runtime;
use crate::supervise::SuperviseError;
use crate::supervise::spawn::{Child, FrameObserver};
use crate::supervise::stop::StopHandle;

/// What the live reader holds while the run writes.
struct Live {
    /// The reader, until the handle finishes it.
    // TRAIT_OBJECT: the reader is the harness driver's
    reader: Option<Box<dyn TraceReader>>,
    /// The events the reader returned so far, in order.
    events: Vec<SessionEvent>,
    /// The first frame error, which stops the reading.
    error: Option<ReaderError>,
}

/// The observer that feeds each flushed frame of the run's stream to the live reader.
pub struct LiveObserver {
    /// The stream the frames belong to.
    stream: StreamName,
    /// The state shared with the handle.
    shared: Arc<Mutex<Live>>,
    /// The session's watch, which sees each frame after the reader has.
    session: Option<Arc<SessionWatch>>,
}

/// The sessions and events a live reader produced.
#[derive(Debug)]
#[non_exhaustive]
pub struct LiveTrace {
    /// The sessions of the stream, the root first.
    pub sessions: Vec<Session>,
    /// The events of the stream, in the order the frames came.
    pub events: Vec<SessionEvent>,
}

/// The caller's end of a [`LiveObserver`]: it takes the result once the run has ended.
pub struct LiveHandle {
    /// The state shared with the observer.
    shared: Arc<Mutex<Live>>,
}

/// A live observer for `reader` on `stream`, and the handle that finishes it.
#[cfg(test)]
#[must_use]
// TRAIT_OBJECT: the reader is the harness driver's
pub fn live_observer(
    reader: Box<dyn TraceReader>,
    stream: StreamName,
) -> (LiveObserver, LiveHandle) {
    live_observer_with(reader, stream, None)
}

/// A live observer for `reader` on `stream` that also tells `session`, when there is one, about
/// each frame, and the handle that finishes it.
#[must_use]
// TRAIT_OBJECT: the reader is the harness driver's
pub(crate) fn live_observer_with(
    reader: Box<dyn TraceReader>,
    stream: StreamName,
    session: Option<Arc<SessionWatch>>,
) -> (LiveObserver, LiveHandle) {
    let shared = Arc::new(Mutex::new(Live {
        reader: Some(reader),
        events: Vec::new(),
        error: None,
    }));
    (
        LiveObserver {
            stream,
            shared: Arc::clone(&shared),
            session,
        },
        LiveHandle { shared },
    )
}

impl FrameObserver for LiveObserver {
    fn frame(&mut self, index: u64, frame: &RawFrame) {
        let mut live = self.shared.lock().unwrap_or_else(PoisonError::into_inner);
        if live.error.is_none()
            && let Some(reader) = live.reader.as_mut()
        {
            let raw_ref = RawRef::new(self.stream.clone(), index); // BORROW: the reference owns its stream name
            match reader.feed(FrameIn::new(raw_ref, None, frame)) {
                Ok(mut events) => live.events.append(&mut events),
                Err(error) => live.error = Some(error),
            }
        }
        if let Some(session) = &self.session {
            // The session follows the stream even when the reader failed: closing does not
            // depend on the trace.
            session.feed_stream(&frame.data.to_bytes());
        }
    }
}

impl LiveHandle {
    /// What the live reader has seen so far: the ids of the sessions and the inventory its stream
    /// showed. Empty once the handle has finished.
    #[must_use]
    pub fn observed(&self) -> Observed {
        let live = self.shared.lock().unwrap_or_else(PoisonError::into_inner);
        live.reader
            .as_ref()
            .map_or_else(Observed::default, |reader| reader.observed())
    }

    /// A view of what the live reader has seen, for a stop action that fills the session id from
    /// the ids the reader observed. The view stays valid after the handle finishes and then shows
    /// nothing.
    #[must_use]
    pub(crate) fn view(&self) -> crate::isolation::ObservedView {
        let shared = Arc::clone(&self.shared); // BORROW: the view shares the reader's state
        Arc::new(move || {
            let live = shared.lock().unwrap_or_else(PoisonError::into_inner);
            live.reader
                .as_ref()
                .map_or_else(Observed::default, |reader| reader.observed())
        })
    }

    /// Ends the stream and returns what the reader made of it.
    ///
    /// # Errors
    /// Returns the first frame error, or the reader's own error when it cannot finish.
    pub fn finish(self) -> Result<LiveTrace, ReaderError> {
        let mut live = self.shared.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(error) = live.error.take() {
            return Err(error);
        }
        let Some(reader) = live.reader.take() else {
            return Err(ReaderError::Incomplete {
                detail: "the live reader was already finished".to_owned(), // BORROW: owned detail
            });
        };
        let events = std::mem::take(&mut live.events);
        let sessions = reader.finish()?;
        Ok(LiveTrace { sessions, events })
    }
}

/// A run's child and the facts its end will leave behind.
#[non_exhaustive]
pub(crate) struct Started {
    /// The supervised child.
    pub child: Child,
    // TRAIT_OBJECT: the facts come from the hook the request carries
    /// What the run's end leaves behind, read after the wait.
    pub end_facts: Arc<dyn EndFacts>,
}

/// How a run is stopped while its container lives: the daemon stops the agent, and the attached
/// client, which nothing signals, relays the agent's last output and exits with the container's
/// code. The client is ended by the supervisor's ladder only when the daemon could not be asked or
/// the client outlives the container by `relay`.
#[derive(Clone)]
pub(crate) struct RunStopper {
    handle: StopHandle,
    // TRAIT_OBJECT: the facts come from the hook the request carries
    facts: Arc<dyn EndFacts>,
    key: RunKey,
    relay: Duration,
}

impl RunStopper {
    /// The stopper of the run `key` whose client `handle` stops, giving the client `relay` to
    /// leave once the daemon has stopped the container.
    #[must_use]
    pub fn new(handle: StopHandle, facts: Arc<dyn EndFacts>, key: RunKey, relay: Duration) -> Self {
        // TRAIT_OBJECT: the facts come from the hook the request carries
        Self {
            handle,
            facts,
            key,
            relay,
        }
    }

    /// Begins the stop in a task of its own and returns at once.
    pub fn request(&self) {
        let stopper = self.clone(); // BORROW: .clone() gives the task its own handles
        // EXPLICIT: the stop task is detached; its effect is the stop, and the run's wait reports the end
        drop(tokio::spawn(async move { stopper.stop().await }));
    }

    /// Stops the agent container through the daemon, then lets the client leave by itself for
    /// `relay`; the ladder ends the client when the daemon failed or the client is still there.
    pub(crate) async fn stop(&self) {
        if self.facts.stop_agent(&self.key).await.is_ok() {
            sleep(self.relay).await;
        }
        self.handle.request();
    }
}

/// The isolation of the runtime.
///
/// # Errors
/// Returns [`IsolationError::Unavailable`] when the runtime has none: a run never falls back to
/// the host.
// TRAIT_OBJECT: the runtime holds its isolation as a trait object
pub(crate) fn require_isolation(rt: &Runtime) -> Result<&Arc<dyn Isolation>, IsolationError> {
    rt.isolation
        .as_ref() // BORROW: lend the isolation without taking it out of the runtime
        .ok_or_else(|| IsolationError::Unavailable {
            detail: "the runtime has no isolation".to_owned(), // BORROW: owned detail for the error
        })
}

/// Spawns the request of one attempt. The stop hook is the one the request carries.
///
/// # Errors
/// Returns the supervisor's error when the program cannot start.
pub(crate) fn start_attempt(
    rt: &Runtime,
    isolated: IsolatedRequest,
) -> Result<Started, SuperviseError> {
    let IsolatedRequest {
        request, end_facts, ..
    } = isolated;
    let child = rt.supervisor.spawn(request)?;
    Ok(Started { child, end_facts })
}
