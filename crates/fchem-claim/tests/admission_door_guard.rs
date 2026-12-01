//! Guard for the `admission-fixtures` door (`IngestCapability::issue_for_admission_fixtures`, src/origin.rs).
//!
//! The door issues the capability that mints `Measured` origins, so fchem-admit's tests can build K-OBS refusal
//! fixtures before BD-151's ingest path exists. Production code must never reach it: NL-01 keeps computed values out
//! of the measured corpus. Cargo unifies features, so one enable on a normal dependency (or through another crate's
//! `[features]`) would expose the door to production builds. This test fails if any workspace manifest enables
//! `admission-fixtures` outside a dev-dependency table; only fchem-claim's own `[features]` may declare it.
//!
//! Green proves: no manifest under the repository root (build, cache and VCS directories skipped) enables the feature
//! outside `[dev-dependencies]` or `[target.*.dev-dependencies]`, and the planted manifests below are caught. Green
//! does NOT prove: that no code path mints `Measured` by other means (the sealed constructors and compile_fail
//! doctests cover that), or anything about manifests outside this repository.
//! Retire when BD-151's ingest path replaces the door, or when `xtask check-substrate` (BD-019) carries this rule.

use std::fs;
use std::path::{Path, PathBuf};

const FEATURE: &str = "admission-fixtures";
const SKIP: [&str; 7] = [
    "target",
    ".git",
    "cache",
    ".deps",
    "quarantine",
    "evidence",
    "node_modules",
];

/// Lines enabling the feature outside a dev-dependency table. `owner` is true for fchem-claim's own manifest, whose
/// `[features]` table declares the feature.
fn violations(manifest: &str, owner: bool) -> Vec<String> {
    let mut table = String::new();
    let mut found = Vec::new();
    for (n, line) in manifest.lines().enumerate() {
        let code = line.trim();
        if code.starts_with('#') {
            continue;
        }
        if code.starts_with('[') {
            table = code.to_owned();
            continue;
        }
        if !code.contains(FEATURE) {
            continue;
        }
        let dev = table.ends_with("dev-dependencies]") || table.contains("dev-dependencies.");
        let declaration = owner && table == "[features]" && code.starts_with(FEATURE);
        if !dev && !declaration {
            found.push(format!("line {}: {code} (in {table})", n + 1));
        }
    }
    found
}

fn manifests(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if !SKIP.contains(&name.as_ref()) && !name.starts_with('.') {
                manifests(&path, out);
            }
        } else if name == "Cargo.toml" {
            out.push(path);
        }
    }
}

#[test]
fn admission_fixtures_is_enabled_only_through_dev_dependencies() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut found = Vec::new();
    manifests(&root, &mut found);
    found.sort();
    // Non-vacuity: the walk sees the workspace root, this crate and the crate that uses the door.
    let names: Vec<String> = found
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    for expected in [
        "crates/fchem-claim/Cargo.toml",
        "crates/fchem-admit/Cargo.toml",
    ] {
        assert!(
            names.iter().any(|n| n.ends_with(expected)),
            "walk missed {expected}: {names:?}"
        );
    }
    let mut bad = Vec::new();
    let mut dev_enables = 0;
    for path in &found {
        let text = fs::read_to_string(path).expect("manifest readable");
        let owner = path.ends_with("crates/fchem-claim/Cargo.toml");
        let v = violations(&text, owner);
        dev_enables += text.lines().filter(|l| l.contains(FEATURE)).count();
        bad.extend(
            v.into_iter()
                .map(|line| format!("{}: {line}", path.display())),
        );
    }
    assert!(
        bad.is_empty(),
        "admission-fixtures enabled outside dev-dependencies:\n{}",
        bad.join("\n")
    );
    assert!(
        dev_enables >= 2,
        "expected the declaration and fchem-admit's dev enable, saw {dev_enables} mentions"
    );
    println!(
        "admission door guard: {} manifests, 0 violations",
        found.len()
    );
}

#[test]
fn planted_manifests_are_caught_and_honest_ones_pass() {
    let planted = [
        (
            "normal dependency",
            "[dependencies]\nfchem-claim = { workspace = true, features = [\"admission-fixtures\"] }\n",
        ),
        (
            "dotted table",
            "[dependencies.fchem-claim]\nworkspace = true\nfeatures = [\"admission-fixtures\"]\n",
        ),
        (
            "another crate's feature",
            "[features]\nfixtures = [\"fchem-claim/admission-fixtures\"]\n",
        ),
        (
            "target normal dependency",
            "[target.'cfg(unix)'.dependencies]\nfchem-claim = { workspace = true, features = [\"admission-fixtures\"] }\n",
        ),
        (
            "build dependency",
            "[build-dependencies]\nfchem-claim = { workspace = true, features = [\"admission-fixtures\"] }\n",
        ),
    ];
    for (name, text) in planted {
        assert_eq!(
            violations(text, false).len(),
            1,
            "planted {name} not caught"
        );
    }
    let honest = [
        (
            "dev dependency",
            "[dev-dependencies]\nfchem-claim = { workspace = true, features = [\"admission-fixtures\"] }\n",
            false,
        ),
        (
            "target dev dependency",
            "[target.'cfg(unix)'.dev-dependencies]\nfchem-claim = { workspace = true, features = [\"admission-fixtures\"] }\n",
            false,
        ),
        (
            "dotted dev table",
            "[dev-dependencies.fchem-claim]\nfeatures = [\"admission-fixtures\"]\n",
            false,
        ),
        (
            "owner declaration",
            "[features]\nadmission-fixtures = []\n",
            true,
        ),
        (
            "comment",
            "[dependencies]\n# admission-fixtures is dev-only\nfchem-claim.workspace = true\n",
            false,
        ),
    ];
    for (name, text, owner) in honest {
        assert!(
            violations(text, owner).is_empty(),
            "honest {name} flagged: {:?}",
            violations(text, owner)
        );
    }
}
