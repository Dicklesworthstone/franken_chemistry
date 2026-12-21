//! Shared helpers for the BD-060 ratchet tests (CGR-05, CGR-07, CGR-08): the real workspace's registers, the on-disk
//! fixtures under `tests/fixtures/ratchet/`, a std-only seeded PRNG, the CLI runner and §56.0 log emission to
//! `CARGO_TARGET_TMPDIR`. Tests never call git: base revisions are injected texts or trees.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

use xtask::check_chem_claims::check::read_gates;
use xtask::journey::b3::digest;
use xtask::journey::run_log::{RunLine, emit};
use xtask::ratchet::Finding;
use xtask::ratchet::gate_tolerances::{TolInput, TolVerdict, check_tolerances};
use xtask::ratchet::tol_file::TolFile;

/// SplitMix64: std-only, deterministic, seeded.
#[derive(Debug, Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `0..n` (`n > 0`).
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    /// Pick one element.
    pub fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[usize::try_from(self.below(xs.len() as u64)).unwrap_or(0)]
    }
}

/// The workspace root.
pub fn ws_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits in the workspace")
        .to_path_buf()
}

/// The ratchet fixture directory.
pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ratchet")
}

/// A workspace file's text.
pub fn ws_text(rel: &str) -> String {
    std::fs::read_to_string(ws_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// A fixture's text.
pub fn fixture(rel: &str) -> String {
    std::fs::read_to_string(fixtures().join(rel))
        .unwrap_or_else(|e| panic!("read fixture {rel}: {e}"))
}

/// The real closed gate register.
pub fn gates() -> BTreeSet<String> {
    read_gates(&ws_text("crates/fchem-vv/registers/gates.txt"))
}

/// Every OC record fixture (`oc/<file>`) plus every committed workspace OC record (`registries/oc/<file>`).
pub fn oc_fixtures() -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for e in std::fs::read_dir(fixtures().join("oc"))
        .expect("oc fixtures")
        .flatten()
    {
        let name = e.file_name().to_string_lossy().into_owned();
        out.insert(
            format!("oc/{name}"),
            std::fs::read_to_string(e.path()).expect("oc text"),
        );
    }
    if let Ok(entries) = std::fs::read_dir(ws_root().join("registries/oc")) {
        for e in entries.flatten() {
            if e.path().is_file() {
                let name = e.file_name().to_string_lossy().into_owned();
                out.insert(
                    format!("registries/oc/{name}"),
                    std::fs::read_to_string(e.path()).expect("workspace oc text"),
                );
            }
        }
    }
    out
}

/// True when `p` is a file in the workspace or the fixture directory (as `check-tolerances` resolves history evidence).
pub fn exists(p: &str) -> bool {
    // Fixtures first: a lookup of `oc/…` at the workspace root would be an input no gate can declare.
    fixtures().join(p).is_file() || ws_root().join(p).is_file()
}

/// Parse a tolerance text, panicking with the error.
pub fn tol(text: &str) -> TolFile {
    TolFile::parse(text).unwrap_or_else(|e| panic!("tolerance text does not parse: {e}\n{text}"))
}

/// Run CGR-05 on texts, with the fixture OC records on both sides and an empty `live_default` map.
pub fn cgr05(base: Option<&str>, now: &str) -> TolVerdict {
    cgr05_with(base, now, &BTreeMap::new())
}

/// Run CGR-05 on texts with a `live_default` map.
pub fn cgr05_with(
    base: Option<&str>,
    now: &str,
    live: &BTreeMap<String, Vec<String>>,
) -> TolVerdict {
    let b = base.map(tol);
    let n = tol(now);
    let oc = oc_fixtures();
    let gates = gates();
    let ex = exists;
    check_tolerances(&TolInput {
        base: b.as_ref(),
        now: &n,
        base_oc: &oc,
        now_oc: &oc,
        gates: &gates,
        live_default: live,
        exists: Some(&ex),
    })
}

/// Replace exactly one occurrence of `from` in `text`.
pub fn swap(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "`{from}` must occur once");
    text.replacen(from, to, 1)
}

/// The rules a list of findings carries.
pub fn rules<'a>(fs: impl Iterator<Item = &'a Finding>) -> BTreeSet<&'static str> {
    fs.map(|f| f.rule).collect()
}

/// Run the xtask CLI; (exit code, stdout, stderr).
pub fn cli(args: &[&str]) -> (i32, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = xtask::run_cli(args.iter().copied(), &mut out, &mut err);
    (
        code,
        String::from_utf8_lossy(&out).into_owned(),
        String::from_utf8_lossy(&err).into_owned(),
    )
}

/// A scratch directory under `CARGO_TARGET_TMPDIR`, fresh per test name and process.
pub fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("ratchet-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("scratch dir");
    d
}

/// One §56.0 line for a test case, validated by the `check-log` reader as it renders.
pub fn case_line(
    bead: &str,
    stage: &str,
    started: Instant,
    pass: bool,
    inputs: &[(&str, &[u8])],
    extra: &[(&str, String)],
) -> String {
    let mut l = RunLine::check(bead, stage, started).outcome(if pass { "PASS" } else { "FAIL" });
    for (n, b) in inputs {
        // §56.0: `inputs.seed` carries the seed itself (`seed:<u64>`); every other input is a BLAKE3 digest.
        let value = match <[u8; 8]>::try_from(*b) {
            Ok(le) if *n == "seed" => format!("seed:{}", u64::from_le_bytes(le)),
            _ => digest(b),
        };
        l = l.input(n, value);
    }
    for (n, j) in extra {
        l = l.extra(n, j.clone());
    }
    l.render()
        .unwrap_or_else(|e| panic!("log line does not validate: {e}"))
}

/// Print the lines and write them to `CARGO_TARGET_TMPDIR/<file>`.
pub fn write_log(file: &str, lines: &[String]) {
    emit(Path::new(env!("CARGO_TARGET_TMPDIR")), file, lines).expect("write log");
}

/// A JSON string literal.
pub fn js(s: &str) -> String {
    xtask::json::format_json_string(s)
}

/// A tree: path to text at one revision.
pub type Tree = BTreeMap<String, String>;

/// The non-seed fixture registry the CGR-07 tests add (a `toml-rows` registry keyed `item:id`).
pub const FIXTURE_REGISTRY: &str = "registries/fixture_rows.toml";
/// The synthetic contract the CGR-07 tests shrink and move.
pub const DEMO_CONTRACT: &str = "crates/fchem-demo/CONTRACT.md";

/// The non-seed fixture registry with these item ids.
pub fn fixture_registry(ids: &[String]) -> String {
    let mut s = String::from(
        "# CGR-07 non-seed fixture registry (BD-060.03).\nschema = \"fixture-rows-v1\"\n",
    );
    for id in ids {
        s.push_str(&format!(
            "\n[[item]]\nid = \"{id}\"\nnote = \"fixture row\"\n"
        ));
    }
    s
}

/// A `chem-v1.tsv` with these `vvreg:` ids.
pub fn corpus_tsv(ids: &[String]) -> String {
    let mut s = String::from("# chem-v1 fixture (BD-060.03)\nid\tname\n");
    for id in ids {
        s.push_str(&format!("{id}\tfixture\n"));
    }
    s
}

/// The real inventory plus a row covering the fixture registry.
pub fn nd_inventory() -> String {
    format!(
        "{}\n[[registry]]\npath = \"{FIXTURE_REGISTRY}\"\nextractor = \"toml-rows\"\nrows = [\"item:id\"]\n",
        ws_text("registries/non_deletion.toml")
    )
}

/// A synthetic contract: three sections of numbered lines.
pub fn demo_contract() -> String {
    let mut s = String::from("# fchem-demo contract\n");
    for sec in ["Purpose", "Invariants", "Conformance tests"] {
        s.push_str(&format!("\n## {sec}\n\n"));
        for i in 0..12 {
            s.push_str(&format!(
                "- {sec} line {i}: a clause this contract keeps unless it moves.\n"
            ));
        }
    }
    s
}

/// The seed tree: the real inventory (plus the fixture row), claims registry, tolerance file, gate and planted-defect
/// registers with their producer, a synthetic `chem-v1.tsv`, the fixture registry and the demo contract.
pub fn seed_tree() -> Tree {
    let mut t = Tree::new();
    t.insert("registries/non_deletion.toml".to_owned(), nd_inventory());
    for p in [
        "fchem-claims.json",
        "crates/fchem-vv/fchem-gate-tolerances.toml",
        "crates/fchem-vv/registers/gates.txt",
        "crates/fchem-vv/registers/planted_defects.txt",
        "crates/fchem-vv/build.rs",
    ] {
        t.insert(p.to_owned(), ws_text(p));
    }
    let v: Vec<String> = (0..3).map(|i| format!("vvreg:fixture-{i}")).collect();
    t.insert("data/corpus/chem-v1.tsv".to_owned(), corpus_tsv(&v));
    let items: Vec<String> = (0..3).map(|i| format!("item-{i}")).collect();
    t.insert(FIXTURE_REGISTRY.to_owned(), fixture_registry(&items));
    t.insert(DEMO_CONTRACT.to_owned(), demo_contract());
    t
}

/// Write a tree under `dir`.
pub fn write_tree(dir: &Path, tree: &Tree) {
    for (p, text) in tree {
        let f = dir.join(p);
        std::fs::create_dir_all(f.parent().expect("parent")).expect("mkdir");
        std::fs::write(&f, text).expect("write tree file");
    }
}

/// The spans of the claims registry's row objects (`    {` … `    }`).
pub fn claims_row_spans(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut at = text.find("\"rows\": [").expect("rows");
    while let Some(i) = text[at..].find("\n    {\n") {
        let start = at + i + 1;
        let end = start + text[start..].find("\n    }").expect("row end") + "\n    }".len();
        out.push((start, end));
        at = end;
    }
    out
}

/// Remove claims row `i`.
pub fn remove_claims_row(text: &str, i: usize) -> String {
    let spans = claims_row_spans(text);
    let (s, e) = spans[i];
    if i + 1 < spans.len() {
        format!("{}{}", &text[..s], &text[spans[i + 1].0..])
    } else {
        let prev_end = spans[i - 1].1;
        format!("{}{}", &text[..prev_end], &text[e..])
    }
}

/// Add a copy of claims row 0 under a new `numerical_image`, first in the list.
pub fn add_claims_row(text: &str, image: &str) -> String {
    let (s, e) = claims_row_spans(text)[0];
    let row = &text[s..e];
    let k = row.find("\"numerical_image\": \"").expect("image") + "\"numerical_image\": \"".len();
    let end = k + row[k..].find('"').expect("image end");
    let copy = format!("{}{image}{}", &row[..k], &row[end..]);
    format!("{}{copy},\n{}", &text[..s], &text[s..])
}

/// The tolerance file's entry blocks: each `[gate.` header line to the next.
pub fn tolerance_blocks(text: &str) -> Vec<(usize, usize)> {
    let starts: Vec<usize> = text.match_indices("\n[gate.").map(|(i, _)| i + 1).collect();
    starts
        .iter()
        .enumerate()
        .map(|(j, &s)| (s, starts.get(j + 1).copied().unwrap_or(text.len())))
        .collect()
}

/// A new exact tolerance entry for `gate`.
pub fn exact_entry(gate: &str) -> String {
    format!(
        "\n[gate.\"{gate}\"]\nsemantics = \"exact\"\nquantity = \"violations\"\nbound = 0\nhistory = [\n  {{ change = \"initial\", phase = \"M0\", bead = \"BD-060.03\", evidence = \"xtask/tests/cgr_07_rules.rs\" }},\n]\n"
    )
}

/// Validate a CLI-written §56.0 log with the `check-log` reader. Without `FCHEM_GIT_REV` the lines carry
/// `git_rev: "unrecorded"`, which `check-log` refuses; that one finding is then the only one tolerated (the runner
/// recipe sets `FCHEM_GIT_REV`, and then `cargo xtask check-log` must pass the file as written).
pub fn assert_log_valid(path: &Path, what: &str) {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{what}: read log: {e}"));
    assert!(!text.trim().is_empty(), "{what}: empty log");
    let recorded = std::env::var("FCHEM_GIT_REV").is_ok_and(|r| r.len() == 40);
    if recorded {
        let (code, out, err) = cli(&["check-log", path.to_str().expect("utf-8")]);
        assert_eq!(code, 0, "{what}: check-log\n{out}\n{err}");
    }
    for (i, line) in text.lines().enumerate() {
        let bad: Vec<String> = xtask::journey::log::validate_log_line(i + 1, line)
            .into_iter()
            .filter(|f| {
                recorded || !(f.field == "git_rev" && line.contains("\"git_rev\":\"unrecorded\""))
            })
            .map(|f| format!("{}: {}", f.rule, f.field))
            .collect();
        assert!(bad.is_empty(), "{what}: line {}: {bad:?}", i + 1);
    }
}
