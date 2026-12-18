//! Helpers for the guards of the gateway: builders and fixtures, never expected values.
use std::path::Path;

/// The upstream fake, written into the fake's own directory at test time.
pub const FAKE_SCRIPT: &str = include_str!("../../fixtures/gateway/tls_upstream.py");

/// The pinned Python image the fake runs in (3.12, slim-bookworm), by digest.
pub const PYTHON_IMAGE: &str =
    "python@sha256:935c3c5b12357a7e10caa9c1e6ca5692344d97cf229832ef584be2cec9fc03df";

/// The host name the fake's certificate is valid for and the sidecar forwards to.
pub const UPSTREAM_HOST: &str = "upstream.test";

/// The port the fake serves TLS on.
pub const UPSTREAM_PORT: u16 = 8443;

/// The name the gateway's token is resolved under.
pub const SECRET_NAME: &str = "model.token_secret";

/// The cell digest of the run keys these tests use.
pub const CELL_HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// The experiment digest the sidecar is labelled with.
pub const EXPERIMENT: &str =
    "sha256:cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd";

// ---------------------------------------------------------------------------------------------
// The docker command line, as a test uses it.
// ---------------------------------------------------------------------------------------------

// The runner is one source shared with the core's own unit tests; see its module doc.
#[allow(dead_code, reason = "each include site uses only part of the file")]
#[path = "../../../src/test_support/docker.rs"]
mod docker_shell;
pub use docker_shell::{Ran, client_env, docker, fake_docker, random_hex, random_job, run};

/// A random canary token: it stands in for the real one.
pub fn canary() -> String {
    // The slash makes the JSON-escaped form differ from the plain one.
    format!("cnd-canary-{}/{}", random_hex(), random_hex())
}

/// `path` as text; the path must be UTF-8.
pub fn path_text(path: &Path) -> String {
    String::from(path.to_str().expect("a utf-8 path"))
}

/// Makes a certificate authority `<name>.pem` with its key `<name>.key` in `dir`.
pub fn make_ca(dir: &Path, name: &str) {
    run(
        "openssl",
        &[
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-keyout",
            &path_text(&dir.join(format!("{name}.key"))),
            "-out",
            &path_text(&dir.join(format!("{name}.pem"))),
            "-days",
            "2",
            "-subj",
            &format!("/CN=candler-gateway-test-{name}"),
            "-addext",
            "basicConstraints=critical,CA:TRUE",
            "-addext",
            "keyUsage=critical,keyCertSign,cRLSign",
        ],
        &[],
    )
    .must("openssl req of a certificate authority");
}

/// Makes the server's key and a certificate for `UPSTREAM_HOST`, signed by the authority `ca`.
pub fn make_server_cert(dir: &Path, ca: &str) {
    let path = |name: &str| path_text(&dir.join(name));
    run(
        "openssl",
        &[
            "req",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-keyout",
            &path("key.pem"),
            "-out",
            &path("server.csr"),
            "-subj",
            &format!("/CN={UPSTREAM_HOST}"),
        ],
        &[],
    )
    .must("openssl req of the server key");
    std::fs::write(
        dir.join("server.ext"),
        format!(
            "subjectAltName=DNS:{UPSTREAM_HOST}\nbasicConstraints=CA:FALSE\nkeyUsage=digitalSignature,keyEncipherment\nextendedKeyUsage=serverAuth\n"
        ),
    )
    .expect("an extension file");
    run(
        "openssl",
        &[
            "x509",
            "-req",
            "-in",
            &path("server.csr"),
            "-CA",
            &path(&format!("{ca}.pem")),
            "-CAkey",
            &path(&format!("{ca}.key")),
            "-CAcreateserial",
            "-out",
            &path("cert.pem"),
            "-days",
            "2",
            "-extfile",
            &path("server.ext"),
        ],
        &[],
    )
    .must("openssl x509 of the server certificate");
}
