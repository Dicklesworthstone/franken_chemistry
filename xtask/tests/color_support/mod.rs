//! Shared fixtures for the `check-color` tests (BD-023.01-.04): synthetic Cargo workspaces written under
//! `CARGO_TARGET_TMPDIR` (each with its own `[workspace]`, the repository's `rust-toolchain.toml` and a lockfile made
//! offline, so `cargo metadata --locked` and `cargo rustdoc --locked` run on them), stub `fs-evidence` and
//! `fchem-admit` crates shaped like the real ones, the CLI runner and §56.0 log checks. Tests never call git.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::journey::run_log::emit;

/// `fs-evidence` as far as colour goes: `Color` with the upstream variant shapes, the sealed `AdmittedColor`.
pub const FS_EVIDENCE: &str =
    "//! Stub of the upstream colour types (fs-evidence color.rs, admitted.rs).

pub mod color {
    /// A stated validity regime.
    pub struct ValidityDomain;

    /// The upstream colour.
    pub enum Color {
        Verified { lo: f64, hi: f64 },
        Validated { regime: ValidityDomain, dataset: String },
        Estimated { estimator: String },
    }
}

pub mod admitted {
    /// The capability-gated positive colour.
    pub struct AdmittedColor {
        color: crate::color::Color,
    }
}

pub use admitted::AdmittedColor;
pub use color::{Color, ValidityDomain};
";

/// `fchem-admit`, the one verifier: holds a bare `AdmittedColor`, mints colour, issues the handle.
pub const ADMIT: &str = "//! Stub of the one AdmissionVerifier.

use fs_evidence::{AdmittedColor, Color, ValidityDomain};

/// The private, claim-bound handle.
pub struct ClaimAdmissionHandle {
    receipt: u64,
}

/// An admission: the upstream admitted colour and the handle.
pub struct Admission {
    pub colour: AdmittedColor,
    handle: ClaimAdmissionHandle,
}

/// A refusal.
pub struct Refusal;

pub use fs_evidence::AdmittedColor as Minted;

/// Only the verifier mints a positive colour.
pub fn recompute(lo: f64, hi: f64) -> Color {
    if lo <= hi {
        Color::Verified { lo, hi }
    } else {
        Color::Validated { regime: ValidityDomain, dataset: String::from(\"none\") }
    }
}
";

/// One crate of a fixture workspace.
#[derive(Debug, Clone)]
pub struct Krate {
    /// The package name (what every verdict keys on).
    pub package: String,
    /// Its directory under the workspace root.
    pub dir: String,
    /// Path dependencies, by package name.
    pub deps: Vec<String>,
    /// `(path under the crate dir, text)`.
    pub files: Vec<(String, String)>,
}

/// A crate with `src/lib.rs` = `lib` and further files.
pub fn krate(package: &str, dir: &str, deps: &[&str], lib: &str, more: &[(&str, &str)]) -> Krate {
    let mut files = vec![("src/lib.rs".to_owned(), lib.to_owned())];
    files.extend(more.iter().map(|(p, t)| ((*p).to_owned(), (*t).to_owned())));
    Krate {
        package: package.to_owned(),
        dir: dir.to_owned(),
        deps: deps.iter().map(|d| (*d).to_owned()).collect(),
        files,
    }
}

/// The `fs-evidence` stub at `upstream/fs-evidence`.
pub fn fs_evidence() -> Krate {
    krate("fs-evidence", "upstream/fs-evidence", &[], FS_EVIDENCE, &[])
}

/// The `fchem-admit` stub at `dir`.
pub fn admit(dir: &str) -> Krate {
    krate("fchem-admit", dir, &["fs-evidence"], ADMIT, &[])
}

/// The repository root.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .to_path_buf()
}

/// The cargo that runs these tests (same toolchain), else `cargo`.
pub fn cargo() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

/// A scratch directory under `CARGO_TARGET_TMPDIR`, fresh per test name and process (never reused, never removed).
pub fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("check-color-{name}-{}", std::process::id()));
    assert!(!d.exists(), "scratch dir {} already exists", d.display());
    std::fs::create_dir_all(&d).expect("scratch dir");
    d
}

/// Write `crates` as a workspace under `root` and lock it offline.
pub fn write_workspace(root: &Path, crates: &[Krate]) -> PathBuf {
    // Cargo discovers members from the physical cwd. On a worker the target
    // directory may use a symlink, giving the same path dependency two IDs.
    let root = root.canonicalize().expect("physical fixture workspace");
    let members: Vec<String> = crates.iter().map(|c| format!("\"{}\"", c.dir)).collect();
    std::fs::write(
        root.join("Cargo.toml"),
        format!(
            "[workspace]\nmembers = [{}]\nresolver = \"3\"\n",
            members.join(", ")
        ),
    )
    .expect("workspace manifest");
    std::fs::copy(
        repo_root().join("rust-toolchain.toml"),
        root.join("rust-toolchain.toml"),
    )
    .expect("toolchain");
    for c in crates {
        let dir = root.join(&c.dir);
        std::fs::create_dir_all(&dir).expect("crate dir");
        let mut m = format!(
            "[package]\nname = \"{}\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n[dependencies]\n",
            c.package
        );
        for d in &c.deps {
            let target = crates
                .iter()
                .find(|k| &k.package == d)
                .expect("dependency in the fixture");
            m.push_str(&format!(
                "{d} = {{ path = \"{}\" }}\n",
                root.join(&target.dir).display()
            ));
        }
        std::fs::write(dir.join("Cargo.toml"), m).expect("manifest");
        for (rel, text) in &c.files {
            let p = dir.join(rel);
            std::fs::create_dir_all(p.parent().expect("parent")).expect("file dir");
            std::fs::write(&p, text).expect("file");
        }
    }
    let out = cargo()
        .current_dir(&root)
        .args(["generate-lockfile", "--offline"])
        .output()
        .expect("spawn cargo generate-lockfile");
    assert!(
        out.status.success(),
        "generate-lockfile in {}: {}",
        root.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    root
}

/// A fixture workspace in a fresh scratch dir.
pub fn workspace(name: &str, crates: &[Krate]) -> PathBuf {
    write_workspace(&scratch(name), crates)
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

/// `cargo xtask check-color --rules <rules>` over a fixture workspace with the repository's schedule and authority
/// registries, rustdoc into `<root>/target`, the log at `<root>/check-color.jsonl`.
pub fn check_color(root: &Path, rules: &str) -> (i32, String, String, PathBuf) {
    let log = root.join("check-color.jsonl");
    let repo = repo_root();
    let (root_s, log_s) = (root.display().to_string(), log.display().to_string());
    let sched = repo.join("registries/schedule.toml").display().to_string();
    let auth = repo
        .join("registries/authority_types.toml")
        .display()
        .to_string();
    let target = root.join("target").display().to_string();
    let (code, out, err) = cli(&[
        "check-color",
        "--workspace-root",
        &root_s,
        "--schedule",
        &sched,
        "--authority",
        &auth,
        "--target-dir",
        &target,
        "--rules",
        rules,
        "--log",
        &log_s,
    ]);
    print!("{out}");
    eprint!("{err}");
    (code, out, err, log)
}

/// Print the lines and write them to `CARGO_TARGET_TMPDIR/<file>`.
pub fn write_log(file: &str, lines: &[String]) {
    emit(Path::new(env!("CARGO_TARGET_TMPDIR")), file, lines).expect("write log");
}

/// Copy a CLI log's lines under `CARGO_TARGET_TMPDIR/<file>` (printed with its digest), after validating them.
pub fn keep_log(path: &Path, file: &str) -> Vec<String> {
    assert_log_valid(path, file);
    let lines: Vec<String> = std::fs::read_to_string(path)
        .expect("log")
        .lines()
        .map(str::to_owned)
        .collect();
    write_log(file, &lines);
    lines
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

/// Validate in-memory lines by writing them under `CARGO_TARGET_TMPDIR/<file>` and checking that file.
pub fn log_lines(file: &str, lines: &[String]) {
    write_log(file, lines);
    assert_log_valid(&Path::new(env!("CARGO_TARGET_TMPDIR")).join(file), file);
}

/// The `[rule] …` finding lines of a CLI run's stdout (`cgr-*`, `check-color/*` and INV-CLM-02's `inv-clm-02/*`).
pub fn finding_lines(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| {
            let l = l.trim_start();
            l.starts_with("[c") || l.starts_with("[inv-clm-02/")
        })
        .map(|l| l.trim().to_owned())
        .collect()
}
