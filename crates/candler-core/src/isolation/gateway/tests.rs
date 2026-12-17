//! Guards of the gateway's pure steps: the egress proxy's server blocks.

use super::render_egress;
use crate::resolve::steps::egress::HostPort;

/// The allowlist of `entries`, each `host:port`.
fn allowlist(entries: &[&str]) -> Vec<HostPort> {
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

/// Guards: D2 — one host on a port gets everything, plain or with its own SNI.
/// Oracle: the rule, written by hand.
/// Bite: the proxy's server block rendered without `ssl_preread` or with the wrong upstream.
#[test]
fn plan_render_one_host_per_port() {
    let expected = "  map $ssl_preread_server_name $egress_up_443 {\n    hostnames;\n    default \"\";\n    \"\" a.test:443;\n    a.test a.test:443;\n  }\n  server {\n    listen 443;\n    ssl_preread on;\n    proxy_pass $egress_up_443;\n    proxy_connect_timeout 10s;\n    js_filter egress.guard;\n  }\n";
    assert_eq!(render_egress(&allowlist(&["a.test:443"])), expected);
}

/// Guards: D2 — hosts sharing a port need a matching SNI; a plain connection is closed.
/// Oracle: the rule, written by hand.
/// Bite: the plain-connection row rendered for a port that several hosts share.
#[test]
fn plan_render_shared_port_needs_sni() {
    let out = render_egress(&allowlist(&["a.test:443", "b.test:443", "c.test:8443"]));
    assert!(out.contains(
        "$egress_up_443 {\n    hostnames;\n    default \"\";\n    a.test a.test:443;\n    b.test b.test:443;\n  }"
    ));
    assert!(!out.contains("\"\" a.test:443"));
    assert!(out.contains("\"\" c.test:8443;"));
    assert!(out.contains("listen 8443;"));
}
