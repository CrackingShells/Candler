//! Guards for the loopback rule of the stop step's HTTP call.

use super::loopback_target;

/// Guards: R01 §escalation and the loopback rule — only `http` URLs to `localhost`, `127.0.0.0/8` and `[::1]` without userinfo are loopback. Oracle: the hand-written URL table. Bite: drop all three userinfo refusals of `loopback_target` (the username, the password and an `@` in the authority); each alone is caught by another one.
#[test]
fn only_loopback_urls_are_targets() {
    let accepted = [
        "http://127.0.0.1:8080/x",
        "http://127.1.2.3/",
        "http://[::1]:9/",
        "http://localhost/",
        "http://localhost:3000/a?b=c",
        "http://127.0.0.1#@evil.com/",
        "http://2130706433/",
        "http://0x7f.0.0.1/",
    ];
    let refused = [
        "http://127.0.0.1.evil.com/",
        "http://127.0.0.1@evil.com/",
        "http://evil.com@127.0.0.1/",
        "http://user:pw@127.0.0.1/",
        "http://evil.com\\@127.0.0.1/",
        "https://127.0.0.1/",
        "http://[::ffff:127.0.0.1]/",
        "http://0.0.0.0/",
        "http://127.0.0.1:0/",
        "http://localhost.evil.com/",
        "http://10.0.0.1/",
        "ftp://127.0.0.1/",
        "127.0.0.1",
        "",
    ];
    for url in accepted {
        assert!(loopback_target(url).is_some(), "{url:?} should be loopback");
    }
    for url in refused {
        assert!(
            loopback_target(url).is_none(),
            "{url:?} should not be loopback"
        );
    }
}
