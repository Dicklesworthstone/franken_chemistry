//! Shared helpers for the enumeration-ratchet (BD-025.01–.03) and check-maturity (BD-024.01–.04) tests: the repository
//! and fixture paths, the in-process CLI, synthetic Cargo workspaces under `CARGO_TARGET_TMPDIR` (the repository's
//! `rust-toolchain.toml`, a lockfile made offline, so `cargo metadata --locked` and `cargo rustdoc --locked` run on
//! them), and §56.0 logs written with the `check-log` reader's validation. Tests never call git.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::journey::run_log::emit;

/// The repository root.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .to_path_buf()
}

/// `xtask/tests/fixtures/<rel>`.
pub fn fixture(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(rel)
}

/// The text of `xtask/tests/fixtures/<rel>`.
pub fn read_fixture(rel: &str) -> String {
    std::fs::read_to_string(fixture(rel)).unwrap_or_else(|e| panic!("fixture {rel}: {e}"))
}

/// `CARGO_TARGET_TMPDIR`.
pub fn tmp() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
}

/// A scratch directory under `CARGO_TARGET_TMPDIR`, fresh per name and process (never reused, never removed).
pub fn scratch(name: &str) -> PathBuf {
    let d = tmp().join(format!("lint-{name}-{}", std::process::id()));
    assert!(!d.exists(), "scratch dir {} already exists", d.display());
    std::fs::create_dir_all(&d).expect("scratch dir");
    d
}

/// The cargo that runs these tests (same toolchain), else `cargo`.
pub fn cargo() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

/// Run the xtask CLI in-process: (exit code, stdout, stderr).
pub fn cli(args: &[&str]) -> (i32, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = xtask::run_cli(args.iter().copied(), &mut out, &mut err);
    (
        code,
        String::from_utf8_lossy(&out).into_owned(),
        String::from_utf8_lossy(&err).into_owned(),
    )
}

/// Write a workspace of dependency-free crates `(package, src/lib.rs)` at `crates/<package>` under `root`, plus any
/// extra files `(path, text)`, and lock it offline.
pub fn write_workspace(root: &Path, crates: &[(&str, &str)], extra: &[(&str, &str)]) {
    let members: Vec<String> = crates
        .iter()
        .map(|(p, _)| format!("\"crates/{p}\""))
        .collect();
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
    for (package, lib) in crates {
        set_lib(root, package, lib);
        std::fs::write(
            root.join("crates").join(package).join("Cargo.toml"),
            format!(
                "[package]\nname = \"{package}\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n\
                 [dependencies]\n"
            ),
        )
        .expect("manifest");
    }
    for (rel, text) in extra {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().expect("parent")).expect("dir");
        std::fs::write(&p, text).expect("extra file");
    }
    let out = cargo()
        .current_dir(root)
        .args(["generate-lockfile", "--offline"])
        .output()
        .expect("spawn cargo generate-lockfile");
    assert!(
        out.status.success(),
        "generate-lockfile in {}: {}",
        root.display(),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Replace a fixture crate's `src/lib.rs` (a variant added or removed between runs).
pub fn set_lib(root: &Path, package: &str, lib: &str) {
    let dir = root.join("crates").join(package).join("src");
    std::fs::create_dir_all(&dir).expect("src dir");
    std::fs::write(dir.join("lib.rs"), lib).expect("lib.rs");
}

/// `pub enum <name> { V0, V1, … }` with `n` variants, in a crate root.
pub fn enum_lib(name: &str, n: usize) -> String {
    let vs: Vec<String> = (0..n).map(|i| format!("V{i}")).collect();
    format!(
        "//! Fixture crate for the enumeration ratchet.\n\n/// The ratcheted enum.\npub enum {name} {{\n{}}}\n",
        vs.iter().map(|v| format!("    {v},\n")).collect::<String>()
    )
}

/// Validate every line with the `check-log` reader (an `unrecorded` `git_rev` is tolerated only when
/// `FCHEM_GIT_REV` is not a recorded revision), print them and write them to `CARGO_TARGET_TMPDIR/<file>` with
/// their BLAKE3.
pub fn keep(file: &str, lines: &[String]) -> String {
    assert!(!lines.is_empty(), "{file}: empty log");
    let recorded = std::env::var("FCHEM_GIT_REV").is_ok_and(|r| r.len() == 40);
    for (i, line) in lines.iter().enumerate() {
        let bad: Vec<String> = xtask::journey::log::validate_log_line(i + 1, line)
            .into_iter()
            .filter(|f| {
                recorded || !(f.field == "git_rev" && line.contains("\"git_rev\":\"unrecorded\""))
            })
            .map(|f| format!("{}: {}", f.rule, f.field))
            .collect();
        assert!(
            bad.is_empty(),
            "{file}: line {} invalid: {bad:?}\n{line}",
            i + 1
        );
    }
    emit(&tmp(), file, lines).expect("write log")
}

/// The lines of a CLI `--log` file.
pub fn log_file_lines(p: &Path) -> Vec<String> {
    std::fs::read_to_string(p)
        .unwrap_or_else(|e| panic!("log {}: {e}", p.display()))
        .lines()
        .map(str::to_owned)
        .collect()
}

/// The `[rule] …` finding lines of a CLI run's output.
pub fn finding_lines(out: &str) -> Vec<String> {
    out.lines()
        .map(str::trim)
        .filter(|l| l.starts_with('['))
        .map(str::to_owned)
        .collect()
}

/// SplitMix64: the seeded generator of the property tests (std only).
#[derive(Debug, Clone)]
pub struct SplitMix(pub u64);

impl SplitMix {
    /// The next value.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value in `0..n` (`n` > 0).
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}

/// The master seed: `FCHEM_PROP_SEED` when it parses, else `default`.
pub fn master_seed(default: u64) -> u64 {
    std::env::var("FCHEM_PROP_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}
