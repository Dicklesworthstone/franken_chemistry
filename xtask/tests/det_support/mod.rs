//! Shared helpers for the CG5-03 tests (BD-062.04, BD-062.07): synthetic crates built in memory (no checked-in `.rs`
//! fixture, so the real-tree run never scans a planted snippet), a synthetic workspace on disk under
//! `CARGO_TARGET_TMPDIR` for the CLI, a std-only seeded PRNG, the CLI runner and §56.0 log checks. Tests never call git.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::time::Instant;

use xtask::det_lints::{CrateInput, CrateVerdict, Rule, SourceFile, lint_crate, log_line};
use xtask::journey::run_log::emit;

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
    pub fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).unwrap_or(0)
    }
}

/// The base seed: `FCHEM_SEED` when set, else a fixed constant (logged with every case).
pub fn base_seed() -> u64 {
    std::env::var("FCHEM_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x0062_0004_C5C5_0003)
}

/// The workspace root.
pub fn ws_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits in the workspace")
        .to_path_buf()
}

/// A would-be `cross-isa` replay cell (the in-cell single-ISA branch form).
pub const WOULD_BE: &str = "cross-isa (fails closed to same-isa until OPEN-SUB-102)";

/// A `CONTRACT.md` whose `## Determinism class` table has these `(operation, replay scope)` rows.
pub fn contract(rows: &[(&str, &str)]) -> String {
    let mut s = String::from(
        "# fchem-demo contract\n\n## Purpose\n\nA synthetic crate for the CG5-03 tests.\n\n## Determinism class\n\n\
         | Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |\n\
         |---|---|---|---|---|---|\n",
    );
    for (op, replay) in rows {
        s.push_str(&format!(
            "| {op} | ExactValue | Proof | {replay} | none | shown: rch x86_64 Linux workers |\n"
        ));
    }
    s.push_str("\n## Conformance tests\n\n- none\n");
    s
}

/// An in-memory crate.
pub fn krate(name: &str, contract: Option<String>, files: &[(&str, &str)]) -> CrateInput {
    CrateInput {
        name: name.to_owned(),
        contract,
        files: files
            .iter()
            .map(|(rel, text)| SourceFile {
                rel: (*rel).to_owned(),
                text: (*text).to_owned(),
            })
            .collect(),
    }
}

/// `(file, line, rule)` of every finding.
pub fn hits(v: &CrateVerdict) -> Vec<(String, usize, Rule)> {
    v.findings
        .iter()
        .map(|f| (f.file.clone(), f.line, f.rule))
        .collect()
}

/// Lint and render the §56.0 line (validated by the `check-log` reader as it renders).
pub fn lint_logged(input: &CrateInput, lines: &mut Vec<String>) -> CrateVerdict {
    let started = Instant::now();
    let v = lint_crate(input);
    lines.push(log_line(input, &v, started).unwrap_or_else(|e| panic!("log line: {e}")));
    v
}

/// Print the lines and write them to `CARGO_TARGET_TMPDIR/<file>`.
pub fn write_log(file: &str, lines: &[String]) {
    emit(Path::new(env!("CARGO_TARGET_TMPDIR")), file, lines).expect("write log");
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

/// A scratch directory under `CARGO_TARGET_TMPDIR`, fresh per test name and process (never reused, never removed).
pub fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("det-lints-{name}-{}", std::process::id()));
    assert!(!d.exists(), "scratch dir {} already exists", d.display());
    std::fs::create_dir_all(&d).expect("scratch dir");
    d
}

/// Write `crates` as a workspace under `root` (`crates/<name>/Cargo.toml`, `CONTRACT.md`, files).
pub fn write_workspace(root: &Path, crates: &[CrateInput]) {
    for c in crates {
        let dir = root.join("crates").join(&c.name);
        std::fs::create_dir_all(&dir).expect("crate dir");
        std::fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname = \"{}\"\n", c.name),
        )
        .expect("manifest");
        if let Some(text) = &c.contract {
            std::fs::write(dir.join("CONTRACT.md"), text).expect("contract");
        }
        for f in &c.files {
            let p = dir.join(&f.rel);
            std::fs::create_dir_all(p.parent().expect("parent")).expect("file dir");
            std::fs::write(&p, &f.text).expect("file");
        }
    }
}

/// Every line of a log validates under the `check-log` reader (the CLI too when `FCHEM_GIT_REV` is recorded).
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
        assert!(bad.is_empty(), "{what}: line {} invalid: {bad:?}", i + 1);
    }
}
