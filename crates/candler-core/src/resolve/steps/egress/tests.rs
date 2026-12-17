//! Guards for the parse of `isolation.egress`: the canonical list and the refusals.

use candler_schemas::refusal::Refusal;
use serde_json::{Value, json};

use super::settle;

/// The text of a label of `n` copies of `c`.
fn label(c: char, n: usize) -> String {
    std::iter::repeat_n(c, n).collect()
}

/// What a `settle` row expects: the canonical entries, or the code and a text the detail names.
type Expect = Result<Vec<String>, (&'static str, String)>;

/// Guards: R06 D3 — `isolation.egress` is a list of `host:port` entries that resolves to its
/// canonical form (lowercase, sorted, no duplicates) or is refused naming the entry: IP literals,
/// wildcards, schemes, paths, port 0, a port above 65535, a missing port and a name that is no
/// RFC 1123 hostname with a dot are `isolation.egress_invalid`; any entry with
/// `isolation.network = bridge` is `isolation.egress_with_bridge`.
///
/// An empty list is no allowlist and settles to absent, with or without `bridge`.
///
/// Oracle: RFC 1123 §2.1, worked by hand (letters, digits and hyphens; no leading or trailing
/// hyphen; labels of 1 to 63 characters; at most 253 characters; at least one dot), and the sort
/// order of the `host:port` text.
///
/// Bite: an IP literal accepted (a parser that checks characters only); a missing port defaulted
/// to 443.
#[test]
fn egress_parse_table() {
    let ok = |want: &[&str]| -> Expect { Ok(want.iter().map(|text| (*text).to_owned()).collect()) };
    let invalid = |entry: &str| Err(("isolation.egress_invalid", entry.to_owned()));
    let long_host = format!(
        "{}.{}.{}.{}.com:443",
        label('a', 63),
        label('b', 63),
        label('c', 63),
        label('d', 57)
    );
    let too_long = format!(
        "{}.{}.{}.{}.com:443",
        label('a', 63),
        label('b', 63),
        label('c', 63),
        label('d', 58)
    );
    let rows: Vec<(&str, Value, Option<Value>, Expect)> = vec![
        (
            "one entry",
            json!(["pypi.org:443"]),
            None,
            ok(&["pypi.org:443"]),
        ),
        (
            "mixed case is lowercased",
            json!(["PyPI.Org:443"]),
            None,
            ok(&["pypi.org:443"]),
        ),
        (
            "duplicates go, the order is sorted",
            json!([
                "files.pythonhosted.org:443",
                "pypi.org:443",
                "PYPI.ORG:443",
                "files.pythonhosted.org:443"
            ]),
            None,
            ok(&["files.pythonhosted.org:443", "pypi.org:443"]),
        ),
        (
            "one host on two ports stays two entries, sorted by text",
            json!(["a.example.com:8080", "a.example.com:443"]),
            None,
            ok(&["a.example.com:443", "a.example.com:8080"]),
        ),
        (
            "a leading zero of a port goes",
            json!(["a.example.com:0443"]),
            None,
            ok(&["a.example.com:443"]),
        ),
        (
            "the largest port",
            json!(["a.example.com:65535"]),
            None,
            ok(&["a.example.com:65535"]),
        ),
        (
            "digits and hyphens inside labels",
            json!(["a-1.b2-c.io:1"]),
            None,
            ok(&["a-1.b2-c.io:1"]),
        ),
        (
            "a 253 character name",
            json!([long_host.clone()]),
            None,
            ok(&[long_host.as_str()]),
        ),
        ("an empty list is no allowlist", json!([]), None, ok(&[])),
        (
            "the internal network allows a list",
            json!(["a.example.com:443"]),
            Some(json!("internal")),
            ok(&["a.example.com:443"]),
        ),
        (
            "a bridge with no entry",
            json!([]),
            Some(json!("bridge")),
            ok(&[]),
        ),
        (
            "IPv4 literal",
            json!(["93.184.216.34:443"]),
            None,
            invalid("93.184.216.34:443"),
        ),
        (
            "IPv6 literal",
            json!(["2001:db8::1:443"]),
            None,
            invalid("2001:db8::1:443"),
        ),
        (
            "bracketed IPv6 literal",
            json!(["[2001:db8::1]:443"]),
            None,
            invalid("[2001:db8::1]:443"),
        ),
        (
            "wildcard",
            json!(["*.example.com:443"]),
            None,
            invalid("*.example.com:443"),
        ),
        (
            "scheme",
            json!(["https://example.com:443"]),
            None,
            invalid("https://example.com:443"),
        ),
        (
            "path",
            json!(["example.com:443/index"]),
            None,
            invalid("example.com:443/index"),
        ),
        (
            "port 0",
            json!(["example.com:0"]),
            None,
            invalid("example.com:0"),
        ),
        (
            "port above 65535",
            json!(["example.com:65536"]),
            None,
            invalid("example.com:65536"),
        ),
        (
            "port with a sign",
            json!(["example.com:+443"]),
            None,
            invalid("example.com:+443"),
        ),
        (
            "missing port",
            json!(["example.com"]),
            None,
            invalid("example.com"),
        ),
        (
            "empty port",
            json!(["example.com:"]),
            None,
            invalid("example.com:"),
        ),
        (
            "no dot",
            json!(["localhost:80"]),
            None,
            invalid("localhost:80"),
        ),
        (
            "leading hyphen",
            json!(["-a.example.com:443"]),
            None,
            invalid("-a.example.com:443"),
        ),
        (
            "trailing hyphen",
            json!(["a-.example.com:443"]),
            None,
            invalid("a-.example.com:443"),
        ),
        (
            "empty label",
            json!(["a..example.com:443"]),
            None,
            invalid("a..example.com:443"),
        ),
        (
            "trailing dot",
            json!(["example.com.:443"]),
            None,
            invalid("example.com.:443"),
        ),
        (
            "underscore",
            json!(["a_b.example.com:443"]),
            None,
            invalid("a_b.example.com:443"),
        ),
        (
            "a label of 64 characters",
            json!([format!("{}.com:443", label('a', 64))]),
            None,
            invalid(&label('a', 64)),
        ),
        (
            "a 254 character name",
            json!([too_long.clone()]),
            None,
            invalid(&too_long),
        ),
        (
            "an all-digit last label",
            json!(["a.123:443"]),
            None,
            invalid("a.123:443"),
        ),
        (
            "an entry that is no string",
            json!([443]),
            None,
            invalid("443"),
        ),
        (
            "a value that is no list",
            json!("example.com:443"),
            None,
            invalid("example.com:443"),
        ),
        (
            "the bad entry is named among good ones",
            json!(["pypi.org:443", "example.com"]),
            None,
            invalid("`example.com`"),
        ),
        (
            "an entry with bridge",
            json!(["pypi.org:443"]),
            Some(json!("bridge")),
            Err(("isolation.egress_with_bridge", "pypi.org:443".to_owned())),
        ),
    ];
    for (name, egress, network, expect) in rows {
        let got = settle(Some(&egress), network.as_ref());
        match (got, expect) {
            (Ok(None), Ok(want)) => assert!(want.is_empty(), "{name}: settled to absent"),
            (Ok(Some(entries)), Ok(want)) => {
                assert!(!want.is_empty(), "{name}: an empty list settles to absent");
                let text: Vec<String> = entries.iter().map(ToString::to_string).collect();
                assert_eq!(text, want, "{name}");
            }
            (Err(refusal), Err((code, names))) => {
                assert_eq!(Refusal::code(&refusal).as_str(), code, "{name}");
                assert!(
                    refusal.to_string().contains(&names),
                    "{name}: {}",
                    refusal.to_string()
                );
            }
            (got, want) => panic!("{name}: got {got:?}, wanted {want:?}"),
        }
    }
    assert_eq!(
        settle(None, Some(&json!("bridge"))),
        Ok(None),
        "absent stays absent"
    );
}
