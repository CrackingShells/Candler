//! The test agent's image for the real-Docker guards of the binary, built by the `docker` client
//! and removed once the guard that built it ends.

use std::process::Command;

/// The build context of the test agent: busybox with `nc`, `wget` and `sh`.
pub const TESTAGENT_CONTEXT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../candler-core/tests/assets/testagent"
);

/// An image a test uses, removed by its id when the value is dropped if the test built it.
pub struct TestImage {
    id: String,
    made: bool,
}

/// The id docker prints for `args`, or `None` when it does not succeed.
fn docker(args: &[&str]) -> Option<String> {
    let out = Command::new("docker").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

impl TestImage {
    /// The image of `context`, found or built.
    pub fn new(context: &str) -> Self {
        let tag = "candler-test-cli:testagent";
        let found = docker(&["image", "inspect", "--format", "{{.Id}}", tag]);
        let id = docker(&["build", "-q", "-t", tag, context]).expect("the image builds");
        let made = found.as_ref() != Some(&id);
        Self { id, made }
    }

    /// The image's id, which docker takes as an image reference.
    pub fn id<'a>(&'a self) -> &'a str {
        self.id.as_str()
    }
}

impl Drop for TestImage {
    fn drop(&mut self) {
        // A container still on the image keeps it and is reported, never forced.
        if self.made && docker(&["rmi", self.id()]).is_none() {
            eprintln!("the test image {} was not removed", self.id());
        }
    }
}
