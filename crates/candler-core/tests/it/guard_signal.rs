//! Guard for the source scan that keeps control markers unshared. The `/proc` readers are held by
//! `src/supervise/platform/tests.rs`; the table and the delivery of a signal are held over a
//! recording signaller by `src/supervise/signal/tests.rs`.
#![cfg(test)]

/// The `.rs` files under `dir`.
fn rust_files(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("a directory lists").flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

/// The places in `text` that parse a marker from a string literal starting with `control`:
/// `Marker::from_str("control…")`, `"control…".parse`, or a `&str` constant of that value that
/// `Marker::from_str` or `.parse` takes.
fn control_literals(text: &str) -> Vec<String> {
    let direct =
        regex::Regex::new(r#"from_str\(\s*"control|"control[^"]*"\s*\.parse"#).expect("a pattern");
    let constant =
        regex::Regex::new(r#"(?:const|static|let)\s+(\w+)\s*(?::\s*&str\s*)?=\s*"control"#)
            .expect("a pattern");
    let mut found: Vec<String> = direct
        .find_iter(text)
        .map(|m| m.as_str().to_owned())
        .collect(); // BORROW: .to_owned() keeps the text
    for caps in constant.captures_iter(text) {
        // INDEX: group 1 is the name, which the pattern always captures
        let name = &caps[1];
        let taken = regex::Regex::new(&format!(
            r"from_str\(\s*{name}\b|\b{name}\s*\.parse|parse::<Marker>\(\s*{name}\b"
        ))
        .expect("a pattern");
        if taken.is_match(text) {
            found.push(name.to_owned()); // BORROW: .to_owned() keeps the name
        }
    }
    found
}

/// The control calls of the core carry the marker `control_marker` gives them, never a literal
/// they share.
///
/// Guards: I22 — no marker is parsed from a literal starting with `control` outside `control_marker`.
/// Oracle: the text of the source of the core, and a planted literal that must be found.
/// Bite: put `Marker::from_str(CONTROL_MARKER)` over a `"control"` constant back at one site.
#[test]
fn no_control_call_parses_a_shared_marker_literal() {
    let planted =
        "const CONTROL_MARKER: &str = \"control\";\nlet m = Marker::from_str(CONTROL_MARKER);";
    assert_eq!(
        control_literals(planted).len(),
        1,
        "the scan cannot see a planted literal"
    );
    assert_eq!(
        control_literals("let m = \"control\".parse::<Marker>();").len(),
        1
    );
    assert_eq!(
        control_literals("const CONTROL_ROLE: &str = \"control\";").len(),
        0
    );
    assert_eq!(
        control_literals("let shared = \"control\";\nlet m = Marker::from_str(shared);").len(),
        1,
        "the scan cannot see a planted `let` literal"
    );
    assert_eq!(
        control_literals("static SHARED: &str = \"control\";\nlet m = Marker::from_str(SHARED);")
            .len(),
        1,
        "the scan cannot see a planted `static` literal"
    );

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    assert!(files.len() > 50, "the scan read {} files", files.len());
    let mut offending = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).expect("a source file");
        for hit in control_literals(&text) {
            offending.push(format!("{}: {hit}", file.display()));
        }
    }
    assert_eq!(offending, Vec::<String>::new());
}
