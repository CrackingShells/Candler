//! Verification harness for the markdown extractor (scratch example, never committed upstream).
//!
//!   md_checks dump  <root> <list.tsv> <out.jsonl> [shard N]   one JSON line per unit
//!   md_checks check <root> <list.tsv> <out.json>              markdown invariants (branch build)
//!   md_checks fuzz  <seed> <count>                            synthetic markdown invariants
//!
//! `list.tsv` holds `repo<TAB>relpath` lines. Parsing follows the indexer: language from
//! `detect_language(full_path)`, source from `read_to_string`, units from
//! `extract_units(relpath, source, lang)`.
use colgrep::parser::{detect_language, extract_units, Language};
use sha2::{Digest, Sha256};
use std::io::{BufWriter, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::time::Instant;

fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
fn q(s: &str) -> String { serde_json::to_string(s).unwrap() }

fn lines_of(path: &str) -> Vec<(String, String)> {
    std::fs::read_to_string(path).unwrap().lines()
        .filter_map(|l| l.split_once('\t').map(|(a, b)| (a.to_string(), b.to_string()))).collect()
}

fn is_md(p: &str) -> bool {
    let l = p.to_lowercase();
    l.ends_with(".md") || l.ends_with(".markdown") || l.ends_with(".mdx")
}

fn dump(root: &str, list: &str, out: &str) {
    let mut w = BufWriter::new(std::fs::File::create(out).unwrap());
    std::panic::set_hook(Box::new(|_| {}));
    for (repo, rel) in lines_of(list) {
        let full = Path::new(root).join(&repo).join(&rel);
        let id = format!("{repo}:{rel}");
        let Some(lang) = detect_language(&full) else { writeln!(w, "{{\"path\":{},\"skip\":\"nolang\"}}", q(&id)).unwrap(); continue };
        let Ok(src) = std::fs::read_to_string(&full) else { continue };
        match catch_unwind(AssertUnwindSafe(|| extract_units(Path::new(&rel), &src, lang))) {
            Err(_) => writeln!(w, "{{\"path\":{},\"panic\":true}}", q(&id)).unwrap(),
            Ok(units) => {
                if units.is_empty() { writeln!(w, "{{\"path\":{},\"units\":0}}", q(&id)).unwrap(); }
                for u in units {
                    writeln!(w,
                        "{{\"path\":{},\"language\":{},\"unit_type\":{},\"name\":{},\"qualified_name\":{},\"parent_class\":{},\"signature\":{},\"line\":{},\"end_line\":{},\"code_sha256\":\"{}\"}}",
                        q(&id), q(&format!("{:?}", u.language)), q(&format!("{:?}", u.unit_type)), q(&u.name),
                        q(&u.qualified_name), q(&format!("{:?}", u.parent_class)), q(&u.signature),
                        u.line, u.end_line, hex(&Sha256::digest(u.code.as_bytes()))).unwrap();
                }
            }
        }
    }
}

/// Invariants for one markdown source. Returns violations as strings.
fn check_one(rel: &str, src: &str) -> (Vec<String>, usize, Vec<String>) {
    let units = extract_units(Path::new(rel), src, Language::Markdown);
    let lines: Vec<&str> = src.lines().collect();
    let mut cover = vec![0u32; lines.len() + 2];
    let mut viol = vec![]; let mut over = vec![];
    for u in &units {
        if u.name.trim().is_empty() { viol.push(format!("empty name at line {}", u.line)); }
        if u.line < 1 || u.end_line < u.line || u.end_line > lines.len() {
            viol.push(format!("bad range {}..{} (file has {} lines)", u.line, u.end_line, lines.len())); continue;
        }
        for l in u.line..=u.end_line { cover[l] += 1; }
        let n = u.end_line - u.line + 1; let c = u.code.chars().count();
        if n > 60 || c > 4000 { over.push(format!("{}lines", if n > 1 { "MULTI " } else { "" }) + &format!("  {}..{} ({} lines, {} chars, {:?}) sig={:?}", u.line, u.end_line, n, c, u.unit_type, u.signature.chars().take(40).collect::<String>())); }
    }
    for (i, l) in lines.iter().enumerate() {
        let c = cover[i + 1];
        if !l.trim().is_empty() && c == 0 { viol.push(format!("gap at non-blank line {}", i + 1)); }
        if c > 1 { viol.push(format!("overlap at line {}", i + 1)); }
    }
    (viol, units.len(), over)
}

fn check(root: &str, list: &str, out: &str) {
    std::panic::set_hook(Box::new(|_| {}));
    let (mut files, mut units, mut panics, mut nviol, mut nover) = (0, 0, vec![], 0, 0);
    let (mut tot, mut max, mut maxf) = (0f64, 0f64, String::new());
    let (mut viols, mut overs) = (vec![], vec![]);
    for (repo, rel) in lines_of(list) {
        if !is_md(&rel) { continue }
        let full = Path::new(root).join(&repo).join(&rel);
        let Ok(src) = std::fs::read_to_string(&full) else { continue };
        let id = format!("{repo}:{rel}"); files += 1;
        let t = Instant::now();
        let r = catch_unwind(AssertUnwindSafe(|| check_one(&rel, &src)));
        let dt = t.elapsed().as_secs_f64(); tot += dt; if dt > max { max = dt; maxf = id.clone(); }
        match r {
            Err(_) => panics.push(id),
            Ok((v, n, o)) => { units += n; nviol += v.len(); nover += o.len();
                for x in v.iter().take(5) { viols.push(format!("{id}: {x}")); }
                for x in o { overs.push(format!("{id}: {x}")); } }
        }
    }
    let j = serde_json::json!({"md_files": files, "units": units, "panics": panics, "violations": nviol, "cap_exceedances": nover,
        "total_s": tot, "max_s": max, "max_file": maxf, "violation_samples": viols, "exceedances": overs});
    std::fs::write(out, serde_json::to_string_pretty(&j).unwrap()).unwrap();
    println!("{}", serde_json::to_string(&j["md_files"]).unwrap());
}

// ---- fuzz: small seeded xorshift generator ----
struct Rng(u64);
impl Rng { fn next(&mut self) -> u64 { let mut x = self.0; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.0 = x; x }
    fn pick<'a>(&mut self, v: &[&'a str]) -> &'a str { v[(self.next() % v.len() as u64) as usize] } }

fn gen(r: &mut Rng) -> String {
    let frag = ["# Title", "## Sub", "### 深い見出し", "#", "##   ", "#tag", "Setext\n===", "Setext2\n---", "---", "===", "***", "```", "```rust", "~~~", "~~~~", "````",
        "- item", "  - nested", "    - deeper", "> quote", "> > > nested", "- ```sh", "> ```", "| a | b |", "|---|---|", "| 1 | 2 |", "a | b", "", "", "text line", "日本語のテキスト、絵文字😀🎉", "  indented code", "\ttab", "<!-- c -->",
        "1. one", "10) ten", "[ref]: http://x", "---\ntitle: x\n---", "Hello  \nworld", "😀".repeat(900).leak(), "x".repeat(5000).leak(), "word ".repeat(1200).leak()];
    let nl = if r.next() % 3 == 0 { "\r\n" } else { "\n" };
    let n = 1 + r.next() % 150;
    let mut s = String::new();
    for _ in 0..n { s.push_str(r.pick(&frag)); s.push_str(nl); }
    if r.next() % 4 == 0 { s.pop(); }
    s
}

fn fuzz(seed: u64, count: usize) {
    std::panic::set_hook(Box::new(|_| {}));
    let mut r = Rng(seed | 1);
    let (mut panics, mut viol, mut over, mut units, mut multi) = (0, 0, 0, 0, 0);
    let mut samples: Vec<String> = vec![]; let mut oversamples: Vec<String> = vec![];
    let t = Instant::now(); let mut max = 0f64;
    for i in 0..count {
        let s = gen(&mut r);
        let t0 = Instant::now();
        let res = catch_unwind(AssertUnwindSafe(|| check_one("fuzz.md", &s)));
        max = max.max(t0.elapsed().as_secs_f64());
        match res {
            Err(_) => { panics += 1; if samples.len() < 5 { samples.push(format!("case {i}: PANIC")); } }
            Ok((v, n, o)) => { units += n; viol += v.len(); over += o.len(); multi += o.iter().filter(|x| x.starts_with("MULTI")).count();
                if !v.is_empty() && samples.len() < 5 { std::fs::write(format!("/tmp/fuzzcase_{seed}_{i}.md"), &s).ok(); samples.push(format!("case {i}: {}", v[0])); }
                if o.iter().any(|x| x.starts_with("MULTI")) && oversamples.len() < 5 { oversamples.push(format!("case {i}: {}", o[0])); } }
        }
    }
    println!("{}", serde_json::json!({"seed": seed, "cases": count, "units": units, "panics": panics, "violations": viol, "cap_exceedances": over, "multi_line_cap_exceedances": multi,
        "total_s": t.elapsed().as_secs_f64(), "max_case_s": max, "violation_samples": samples, "exceedance_samples": oversamples}));
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "dump" => dump(&a[2], &a[3], &a[4]),
        "check" => check(&a[2], &a[3], &a[4]),
        "fuzz" => fuzz(a[2].parse().unwrap(), a[3].parse().unwrap()),
        _ => panic!("mode"),
    }
}
