//! Guards of the boundary between the binary and `candler_core`, read from the tokens of
//! `crates/candler/src`, outside top-level `#[cfg(test)]` modules.
//!
//! They cannot see a core item that `ops` re-exports or a method call returns, a record built
//! under another name or deserialised into being, a document written with `format!` or
//! `serde_json::Value`, a `json!` under another name, or a direct read of the store. A pattern
//! such as `let JobList { .. } = list;` is taken for a record being built.
#![cfg(test)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::spanned::Spanned as _;

use crate::support::contract_pages::repo_root;

/// The types outside `ops` and `refusal` that the signatures of the operations name.
const ALLOWED: [&str; 9] = [
    "experiment::request::ExperimentRequest",
    "jobs::events::Progress",
    "jobs::follow::Waited",
    "jobs::lost::JobLiveness",
    "jobs::runtime::TEARDOWN_BOUND",
    "runner::evidence::provenance::EvalInfra",
    "runner::harnesses::Harnesses",
    "supervise::EventSink",
    "trace::TranscriptForm",
];

/// The one record the binary builds, the `refusal/1` of a command line the parser rejects.
const BUILT: (&str, &str) = ("commands/refusal.rs", "RefusalRecord");

/// The Rust files under `dir`.
fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).expect("a directory") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            files.extend(rust_files(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
    files
}

/// Whether `item` is a module under `#[cfg(test)]`.
fn is_test(item: &syn::Item) -> bool {
    let syn::Item::Mod(module) = item else {
        return false;
    };
    module.attrs.iter().any(|a| {
        a.path().is_ident("cfg") && a.parse_args::<syn::Ident>().is_ok_and(|i| i == "test")
    })
}

/// Calls `visit` at each token of `stream` and of its groups, with the tokens of its level.
fn walk(stream: TokenStream, visit: &mut dyn FnMut(&[TokenTree], usize)) {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    for (at, token) in tokens.iter().enumerate() {
        visit(&tokens, at);
        if let TokenTree::Group(group) = token {
            walk(group.stream(), visit);
        }
    }
}

/// Calls `visit`, with the file's name under `src`, at each token of the binary outside its test
/// modules.
fn each_token(mut visit: impl FnMut(&str, &[TokenTree], usize)) {
    let src = repo_root().join("crates/candler/src");
    for path in rust_files(&src) {
        let name = path.strip_prefix(&src).expect("under src").display();
        let name = name.to_string();
        let source = fs::read_to_string(&path).expect("a source file");
        let skipped: Vec<_> = syn::parse_file(&source)
            .expect("Rust")
            .items
            .iter()
            .filter(|item| is_test(item))
            .map(|item| item.span().start().line..=item.span().end().line)
            .collect();
        walk(source.parse().expect("tokens"), &mut |tokens, at| {
            let line = tokens[at].span().start().line;
            if !skipped.iter().any(|lines| lines.contains(&line)) {
                visit(&name, tokens, at);
            }
        });
    }
}

fn is_punct(token: Option<&TokenTree>, c: char) -> bool {
    matches!(token, Some(TokenTree::Punct(p)) if p.as_char() == c)
}

fn is_ident(token: Option<&TokenTree>) -> bool {
    matches!(token, Some(TokenTree::Ident(_)))
}

/// Adds to `paths` what `rest`, the tokens after the path `prefix`, makes of it: one path, or one
/// per branch of a `use` group.
fn expand(prefix: &str, rest: &[TokenTree], paths: &mut Vec<String>) {
    let separated = is_punct(rest.first(), ':') && is_punct(rest.get(1), ':');
    match rest.get(2) {
        Some(TokenTree::Ident(ident)) if separated => {
            expand(&format!("{prefix}::{ident}"), &rest[3..], paths);
        }
        Some(TokenTree::Group(group)) if separated && group.delimiter() == Delimiter::Brace => {
            let branches: Vec<TokenTree> = group.stream().into_iter().collect();
            for branch in branches.split(|t| is_punct(Some(t), ',')) {
                match branch.first() {
                    Some(TokenTree::Ident(ident)) if ident == "self" => {
                        paths.push(prefix.to_owned());
                    }
                    Some(TokenTree::Ident(ident)) => {
                        expand(&format!("{prefix}::{ident}"), &branch[1..], paths);
                    }
                    Some(_) => paths.push(prefix.to_owned()), // a glob
                    None => {}
                }
            }
        }
        _ => paths.push(prefix.to_owned()),
    }
}

/// Whether `path` is `root` or under it.
fn under(path: &str, root: &str) -> bool {
    path.strip_prefix(root)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
}

/// The names of the structs of `candler-schemas` that have a `schema` field.
fn record_names() -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for path in rust_files(&repo_root().join("crates/candler-schemas/src")) {
        let source = fs::read_to_string(&path).expect("a source file");
        walk(source.parse().expect("tokens"), &mut |tokens, at| {
            let [keyword, name, TokenTree::Group(body), ..] = &tokens[at..] else {
                return;
            };
            let fields: Vec<TokenTree> = body.stream().into_iter().collect();
            if matches!(keyword, TokenTree::Ident(k) if k == "struct")
                && fields.windows(2).any(|pair| {
                    matches!(&pair[0], TokenTree::Ident(f) if f == "schema")
                        && is_punct(pair.get(1), ':')
                })
            {
                names.insert(name.to_string());
            }
        });
    }
    names
}

/// Whether the name at `at` builds a value: `Name::item`, or `Name { .. }` where the braces are
/// not the body after a type.
fn builds(tokens: &[TokenTree], at: usize) -> bool {
    if is_punct(tokens.get(at + 1), ':') && is_punct(tokens.get(at + 2), ':') {
        return is_ident(tokens.get(at + 3));
    }
    if !matches!(tokens.get(at + 1), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace)
    {
        return false;
    }
    let mut start = at;
    while start >= 3 && is_punct(tokens.get(start - 1), ':') && is_ident(tokens.get(start - 3)) {
        start -= 3;
    }
    let before = start.checked_sub(1).and_then(|i| tokens.get(i));
    let after_type = is_punct(before, '>')
        || matches!(before, Some(TokenTree::Ident(i)) if i == "for" || i == "impl");
    !after_type
}

/// Guards: the binary names nothing of `candler_core` outside `ops`, `refusal` and `ALLOWED`, and
/// every entry of `ALLOWED` is used.
/// Oracle: the list, written from the signatures of the operations.
/// Bite: import a store or job module in a verb, by any spelling; drop the last use of an entry.
#[test]
fn the_binary_reaches_the_core_through_its_operations() {
    let mut bypasses = Vec::new();
    let mut used = BTreeSet::new();
    each_token(|file, tokens, at| {
        if !matches!(&tokens[at], TokenTree::Ident(i) if i == "candler_core") {
            return;
        }
        let mut paths = Vec::new();
        expand("candler_core", &tokens[at + 1..], &mut paths);
        for path in paths {
            let inner = path.strip_prefix("candler_core::").unwrap_or_default();
            if let Some(entry) = ALLOWED.iter().find(|entry| under(inner, entry)) {
                used.insert(*entry);
            } else if !under(inner, "ops") && !under(inner, "refusal") {
                bypasses.push(format!("{file}: {path}"));
            }
        }
    });
    assert_eq!(bypasses, Vec::<String>::new(), "call an operation instead");
    let unused: Vec<_> = ALLOWED.iter().filter(|e| !used.contains(**e)).collect();
    assert_eq!(unused, Vec::<&&str>::new(), "allowed and not used");
}

/// Guards: the binary builds no record that has a `schema` field, save the `refusal/1` of a
/// command line the parser rejects, which it still does.
/// Oracle: the structs of `candler-schemas` that have the field.
/// Bite: a verb that builds its own record; an exception nothing uses.
#[test]
fn the_binary_builds_no_record() {
    let records = record_names();
    let mut built = BTreeSet::new();
    each_token(|file, tokens, at| {
        let TokenTree::Ident(ident) = &tokens[at] else {
            return;
        };
        let name = ident.to_string();
        if records.contains(&name) && builds(tokens, at) {
            built.insert((file.to_owned(), name));
        }
    });
    let exception = BTreeSet::from([(BUILT.0.to_owned(), BUILT.1.to_owned())]);
    assert_eq!(built, exception, "a record comes from an operation");
}

/// Guards: the binary writes no document by hand.
/// Oracle: the empty list.
/// Bite: a verb that prints a `json!` value.
#[test]
fn the_binary_writes_no_json_by_hand() {
    let mut written = Vec::new();
    each_token(|file, tokens, at| {
        if matches!(&tokens[at], TokenTree::Ident(i) if i == "json")
            && is_punct(tokens.get(at + 1), '!')
        {
            let line = tokens[at].span().start().line;
            written.push(format!("{file}:{line}: json!"));
        }
    });
    assert_eq!(written, Vec::<String>::new(), "print a record instead");
}
