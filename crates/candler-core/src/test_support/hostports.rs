//! An allowlist written as data, for the guards of the egress allowlist.

use candler_core::resolve::steps::egress::HostPort;

/// The allowlist of `host:port` entries as written, already sorted and without duplicates: data,
/// not what `isolation.egress` is settled to; the sort and the duplicates are the parse guard's.
///
/// # Panics
/// On an entry that is not `host:port`.
#[must_use]
pub fn hostports(entries: &[&str]) -> Vec<HostPort> {
    entries
        .iter()
        .map(|entry| {
            let (host, port) = entry.split_once(':').expect("a host:port entry");
            HostPort {
                host: host.to_owned(),
                port: port.parse().expect("a port"),
            }
        })
        .collect()
}
