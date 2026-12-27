//! The harness drivers a caller supplies, selected by the name an experiment's `request.harness`
//! gives. The core names no driver crate: it is handed the drivers, and asks the registry for the
//! one of a harness by name.

use std::collections::BTreeMap;
use std::str::FromStr as _;
use std::sync::Arc;

use candler_harness::driver::HarnessDriver;
use candler_harness::reader::TraceReader;
use candler_schemas::primitives::Name;
use candler_schemas::raw::StreamName;

use crate::import::raw::Recognised;
use crate::ops::refusal::OpRefusal;

/// The harnesses a caller ships, by the name of their driver.
#[derive(Clone)]
pub struct Harnesses {
    drivers: BTreeMap<String, Arc<dyn HarnessDriver>>,
}

impl std::fmt::Debug for Harnesses {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Harnesses").field(&self.names()).finish()
    }
}

impl Harnesses {
    /// The registry of `drivers`, each under the name it gives itself.
    // TRAIT_OBJECT: the driver is chosen by the harness's name at runtime
    #[must_use]
    pub fn new(drivers: impl IntoIterator<Item = Arc<dyn HarnessDriver>>) -> Self {
        Self {
            drivers: drivers
                .into_iter()
                .map(|driver| (driver.id().to_string(), driver))
                .collect(),
        }
    }

    /// The names of the registered harnesses, in order.
    #[must_use]
    pub fn names(&self) -> Vec<String> {
        self.drivers.keys().cloned().collect() // BORROW: the names are owned by the caller
    }

    /// A new reader of the live output of the harness `name`, or `None` when no harness has that
    /// name or its driver reads none.
    // TRAIT_OBJECT: the reader is the driver's, chosen by the harness's name at runtime
    #[must_use]
    pub fn reader(&self, name: &str) -> Option<Box<dyn TraceReader>> {
        self.drivers.get(name)?.live_reader()
    }

    /// The streams the harness `name` collects after a run, each with the offline reader its
    /// driver gives it, for a run whose cell is not known: no MCP server is declared to it. A
    /// harness that is not registered, or that collects none, gives none.
    // TRAIT_OBJECT: the readers are the drivers', chosen by the harness's name at runtime
    #[must_use]
    pub fn offline(&self, name: &str) -> Vec<(StreamName, Box<dyn TraceReader>)> {
        let Some(driver) = self.drivers.get(name) else {
            return Vec::new();
        };
        driver
            .offline_streams()
            .into_iter()
            .filter_map(|stream| {
                let reader = driver.offline_reader(&stream, &[])?;
                Some((stream, reader))
            })
            .collect()
    }

    /// What the first harness that recognises `sample`, the start of a raw stream, says of it. The
    /// harness is named as its driver names itself, and a version is supported when the driver's
    /// requirement matches it.
    #[must_use]
    pub fn recognise(&self, sample: &[u8]) -> Option<Recognised> {
        self.drivers.iter().find_map(|(name, driver)| {
            let version = driver.detect(sample)?;
            let supported = driver.supported().matches(&version);
            Some(Recognised::new(
                Name::from_str(name).ok()?,
                version,
                supported,
            ))
        })
    }

    /// The driver of the harness `name`.
    ///
    /// # Errors
    /// [`OpRefusal::UnknownHarness`], naming the harness and the registered ones, when no
    /// harness has that name.
    pub fn driver(&self, name: &str) -> Result<Arc<dyn HarnessDriver>, OpRefusal> {
        self.drivers.get(name).cloned().ok_or_else(|| {
            OpRefusal::UnknownHarness {
                name: name.to_owned(), // BORROW: the refusal owns the name
                registered: self.names().join(", "),
            }
        })
    }
}
