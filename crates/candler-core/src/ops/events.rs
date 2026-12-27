//! `events`: the events of a job, those logged so far or every one until it ends.

use candler_schemas::execution::Envelope;
use candler_schemas::primitives::JobId;

use super::context::Context;
use super::error::OpError;
use crate::jobs::dir::JobDir;
use crate::jobs::follow::Follower;
use crate::store::layout::StoreLayout;

/// The verb the failures name.
const VERB: &str = "watch";

/// The events of one job, a batch at a time. [`crate::jobs::events::Progress`] folds them into
/// how far the job is.
#[derive(Debug)]
pub struct Events {
    follower: Follower,
}

impl Events {
    /// The events logged since the last batch, in log order, or nothing once there are no more.
    /// When following, it waits until there is one, and there are no more once the job ends.
    ///
    /// Following a job that is found lost recovers it, which writes to the store; the events of
    /// the recovery are the last ones. Dropping the future halfway loses no event, since the
    /// position moves only with a batch that is returned. A recovery cut short releases the
    /// job's lock and leaves the job lost, so a later call recovers it again.
    ///
    /// # Errors
    /// [`OpError::Failed`] when the log cannot be read or holds a line that is not an event, or
    /// the recovery fails.
    pub async fn next(&mut self) -> Result<Option<Vec<Envelope>>, OpError> {
        self.follower.next().await.map_err(|e| e.of_verb(VERB))
    }
}

/// The events of the job `id`: those its log holds, or, with `follow`, every one until the job
/// ends. Nothing is read before [`Events::next`].
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::events::events;
/// use candler_schemas::primitives::JobId;
/// # async fn example(context: &Context, job: &JobId) -> Result<(), Box<dyn std::error::Error>> {
/// let follow = true;
/// let mut log = events(context, job, follow).await?;
/// while let Some(batch) = log.next().await? {
///     println!("{} events", batch.len());
/// }
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// The errors of [`Context::store_root`], and [`OpError::Failed`] when the store holds no such
/// job or its log cannot be opened.
pub async fn events(context: &Context, id: &JobId, follow: bool) -> Result<Events, OpError> {
    let root = context.store_root(VERB).await?;
    let dir = JobDir::open(&StoreLayout::new(&root), id).map_err(|e| OpError::failed(VERB, e))?;
    let follower = Follower::new(dir, follow).map_err(|e| e.of_verb(VERB))?;
    Ok(Events { follower })
}

#[cfg(test)]
mod tests {
    use std::fs::{self, OpenOptions};
    use std::io::Write as _;

    use candler_schemas::execution::{Envelope, EventPayload, JobEnd, JobRecord};
    use serde_json::json;

    use super::{Context, JobDir, JobId, StoreLayout, events};
    use crate::jobs::events::JobEvents;
    use crate::jobs::lock::JobLock;
    use crate::runner::harnesses::Harnesses;
    use crate::store::Store;
    use crate::supervise::EventSink as _;

    /// The sequence numbers of a batch.
    fn seqs(batch: Option<Vec<Envelope>>) -> Option<Vec<u64>> {
        batch.map(|batch| batch.iter().map(Envelope::seq).collect())
    }

    /// Guards: following a running job yields each envelope exactly once over several batches, a
    /// line that is not yet whole in the batch after it is, and nothing after the job's end.
    /// Oracle: the sequence numbers of the events in the order they are logged.
    /// Bite: a follower that does not move its position, moves it past a torn line, or stops or
    /// goes on at the wrong batch.
    #[tokio::test]
    async fn a_followed_job_yields_each_event_once() {
        let temp = tempfile::tempdir().expect("a temp dir");
        let root = temp.path().join("store");
        Store::init(&root).expect("a store");
        let id: JobId = "018f2b3c-4d5e-7a6b-8c7d-000000000003"
            .parse()
            .expect("a job id");
        let record: JobRecord = serde_json::from_value(json!({
            "schema": "job-record/1",
            "id": id.to_string(),
            "supervisor": {"pid": 4242, "start": {"kind": "unavailable"}},
            "spec_digest": format!("sha256:{}", "0".repeat(64)),
            "state": "running",
        }))
        .expect("a job record");
        let dir = JobDir::create(&StoreLayout::new(&root), id.clone(), &record)
            .expect("the job directory");
        let _held = JobLock::acquire(&dir).expect("the lock");
        let log = JobEvents::open(&dir).expect("the log");
        let path = dir.path().join("events.jsonl");
        log.emit(None, EventPayload::job_started());
        let first = fs::read(&path).expect("the log").len();
        log.emit(None, EventPayload::job_started());
        let both = fs::read(&path).expect("the log");
        let torn = first + (both.len() - first) / 2;
        let file = OpenOptions::new().write(true).open(&path).expect("the log");
        file.set_len(u64::try_from(torn).expect("a length"))
            .expect("a torn line");

        let mut context = Context::new(
            temp.path().to_path_buf(),
            Harnesses::new([]),
            "candler".into(),
        );
        context.store = Some(root);
        let mut followed = events(&context, &id, true).await.expect("the operation");
        let batch = followed.next().await.expect("the first batch");
        assert_eq!(seqs(batch), Some(vec![0]));

        OpenOptions::new()
            .append(true)
            .open(&path)
            .and_then(|mut file| file.write_all(&both[torn..]))
            .expect("the rest of the line");
        let batch = followed.next().await.expect("the second batch");
        assert_eq!(seqs(batch), Some(vec![1]));

        log.emit(None, EventPayload::job_ended(JobEnd::Completed));
        let batch = followed.next().await.expect("the last batch");
        assert_eq!(seqs(batch), Some(vec![2]));
        assert_eq!(seqs(followed.next().await.expect("the end")), None);
    }
}
