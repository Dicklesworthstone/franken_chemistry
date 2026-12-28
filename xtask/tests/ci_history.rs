//! The merge lane compares the candidate with the commit it is merged onto (plan §47.5, §48.10; CGR-05, CGR-07,
//! INV-SUB-06, KILL-WEDGE-10).
//!
//! Six checks hold a rule about the past: contracts do not shrink, claim rows and registered ids are not deleted, the
//! enumeration ceilings and the tolerances do not change, a frozen crate does not grow. Each reads the past from the
//! commit named by its base option and takes `HEAD` when none is given. In a lane `HEAD` is the candidate. Until
//! `fc-bd-001-rgsj0` the lane gave them no base, so they compared the candidate with itself and passed whatever it
//! committed. The planted arms of the checks did not show it, because they name a base themselves.
//!
//! These tests run the real lane (`xtask ci --lane merge --only …`) with the real checks on a small workspace with its
//! own history. Planted: a commit that breaks all six rules, and a lane that is not told its base. Honest: a commit that
//! only adds. Only `cargo` is a stand-in.
//!
//! Green does NOT prove that the rules themselves are complete; the arms of each check carry that. A base that is a real
//! commit but not the one the candidate is merged onto is not noticed here: `loc` and `check-stack-lock` refuse a base
//! that is the candidate, and the caller of the lane names the base.

mod ci_support;
#[path = "ci_support/scratch_git.rs"]
mod scratch_git;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ci_support::{all_ok, repo_root, scratch, script};
use xtask::check_chem_claims::model::Registry;
use xtask::ci::lanes::Lane;
use xtask::ci::registry::{self, Entry, Kind, REGISTRY};
use xtask::ci::run::base_option;

/// Each check that reads the past through [`base_option`], and the words of its finding on the planted commit.
const HISTORY: [(&str, &str); 6] = [
    ("check-contracts", "CGR-07/contract-file-shrink"),
    ("check-chem-claims", "[rule-1]"),
    ("check-ratchet", "inv-sub-06/ceiling-change"),
    ("check-non-deletion", "cgr-07/id-deleted"),
    ("check-tolerances", "cgr-05/exact-changed"),
    ("check-journey-coverage", "added 1 public item(s)"),
];

const TOLERANCES: &str = r#"schema = "franken-chemistry-gate-tolerances-v1"

[gate."G-VV-CGR-05"]
semantics = "exact"
quantity  = "unrequalified_region_changes_accepted"
bound     = 0
history = [
  { change = "initial", phase = "M0", bead = "BD-060.05", evidence = "crates/fchem-elements/src/lib.rs" },
]
"#;

/// A claim without evidence. A green row would need the tests and the records that it cites.
const CLAIM: &str = "species-thermo/nasa9-bridge/cp-h-s-consistency";

/// The two gates that [`CLAIM`] names, the gate of [`TOLERANCES`], and the one that the planted commit deletes.
const GATES: [&str; 4] = ["G-VV-CG0-09", "G-VV-CG5-01", "G-VV-CGR-05", "G-VV-CGR-07"];

const CLAUSE: &str =
    "- Contract text stays above 80% of HEAD unless moved to a linked part file.\n";

fn entries() -> Vec<Entry> {
    HISTORY
        .iter()
        .map(|(name, _)| *REGISTRY.iter().find(|e| e.name == *name).expect(name))
        .collect()
}

/// A workspace of one crate with one contract, one claim row, the ceilings, four gate ids and one tolerance.
struct Small {
    root: PathBuf,
    out: PathBuf,
    base: String,
}

impl Small {
    fn new(name: &str) -> Self {
        let top = scratch(name);
        let (root, out) = (top.join("tree"), top.join("out"));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&out).unwrap();
        let mut small = Self {
            root,
            out,
            base: String::new(),
        };
        for rel in [
            ".cargo/config.toml",
            "data/vv-corpus/chem/chem-v1.tsv",
            "registries/fchem-enumeration-ratchet.json",
            "registries/loc_budget.toml",
            "registries/non_deletion.toml",
            "registries/obligation_floor.toml",
        ] {
            small.put(rel, &read(&repo_root().join(rel)));
        }
        // The lane reads that each registered arm is a live test.
        for arm in entries().iter().flat_map(|e| e.arms) {
            let rel = registry::arm_file(Path::new(""), arm);
            small.put(&rel.display().to_string(), &read(&repo_root().join(&rel)));
        }
        small.put("Cargo.toml", "[workspace]\n");
        small.put("data/journeys/INDEX.toml", "");
        small.put(
            "crates/fchem-vv/build.rs",
            "// Reads registers/gates.txt.\n",
        );
        small.put(
            "xtask/src/ratchet/enumeration.rs",
            "// Reads registries/fchem-enumeration-ratchet.json.\n",
        );
        small.put(
            "xtask/src/check_chem_claims/floor.rs",
            "// Reads registries/obligation_floor.toml.\n",
        );
        small.put("fchem-claims.json", &claims(true));
        small.put("crates/fchem-vv/registers/gates.txt", &gates(4));
        small.put("crates/fchem-vv/fchem-gate-tolerances.toml", TOLERANCES);
        small.put(
            "crates/fchem-elements/Cargo.toml",
            "[package]\nname = \"fchem-elements\"\nversion = \"0.0.0\"\n",
        );
        small.put("crates/fchem-elements/src/lib.rs", "pub fn a() {}\n");
        small.put("crates/fchem-elements/CONTRACT.md", &contract(35));
        small.git("2026-11-20T12:00:00Z", &["init", "-q"]);
        small.base = small.commit("2026-11-20T12:00:00Z");
        small
    }

    fn put(&self, rel: &str, text: &str) {
        let path = self.root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn git(&self, date: &str, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(args)
            .current_dir(&self.root)
            .env("GIT_AUTHOR_NAME", "xtask-test")
            .env("GIT_AUTHOR_EMAIL", "xtask-test@local")
            .env("GIT_COMMITTER_NAME", "xtask-test")
            .env("GIT_COMMITTER_EMAIL", "xtask-test@local")
            .env("GIT_AUTHOR_DATE", date)
            .env("GIT_COMMITTER_DATE", date)
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }

    fn commit(&self, date: &str) -> String {
        self.git(date, &["add", "-A"]);
        self.git(date, &["commit", "-q", "-m", "step"]);
        self.git(date, &["rev-parse", "HEAD"])
    }

    /// Run the merge lane over the six checks with `HEAD` as the candidate, as the worker's lane job runs it.
    fn lane(&self, base: Option<&str>) -> Output {
        let metadata = self.out.join("cargo-metadata.json");
        std::fs::write(
            &metadata,
            format!(
                r#"{{"packages":[{{"id":"fchem-elements 0.0.0","name":"fchem-elements","dependencies":[],"manifest_path":"{root}/crates/fchem-elements/Cargo.toml"}}],"workspace_members":["fchem-elements 0.0.0"],"workspace_root":"{root}","resolve":null}}"#,
                root = self.root.display()
            ),
        )
        .unwrap();
        let mut body = format!(
            "if [ \"$1\" = metadata ]; then\n  exec cat '{}'\nfi\n",
            metadata.display()
        );
        for (test, status) in all_ok(&entries()) {
            body.push_str(&format!("echo 'test {test} ... {status}'\n"));
        }
        let cargo = script(&self.out, "cargo", &body);
        let names: Vec<&str> = HISTORY.iter().map(|(n, _)| *n).collect();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_xtask"));
        cmd.current_dir(&self.root)
            .env_remove("FCHEM_MERGE_BASE")
            .env(
                "FCHEM_GIT_REV",
                self.git("2026-12-01T12:00:00Z", &["rev-parse", "HEAD"]),
            )
            .args(["ci", "--lane", "merge", "--only", &names.join(",")])
            .arg("--workspace-root")
            .arg(&self.root)
            .arg("--out-root")
            .arg(&self.out)
            .arg("--cache-dir")
            .arg(self.out.join("cache"))
            .arg("--cargo")
            .arg(cargo)
            .arg("--sbh")
            .arg(self.out.join("unused"));
        if let Some(base) = base {
            cmd.env("FCHEM_MERGE_BASE", base);
        }
        cmd.output().expect("xtask runs")
    }
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The honest contract of the `check-contracts` arms, with `more` further invariant clauses.
fn contract(more: usize) -> String {
    let honest = read(&repo_root().join("xtask/tests/fixtures/contracts/honest_contract.md"));
    assert_eq!(honest.matches(CLAUSE).count(), 1);
    let mut clauses = CLAUSE.to_owned();
    for i in 1..=more {
        clauses.push_str(&format!(
            "- Invariant clause {i:02}: checked rational conservation holds verbatim.\n"
        ));
    }
    honest.replace(CLAUSE, &clauses)
}

/// The claims registry with the row [`CLAIM`] alone, or without any row.
fn claims(row: bool) -> String {
    let text = read(&repo_root().join("fchem-claims.json"));
    let mut registry = Registry::parse(&text).expect("fchem-claims.json reads");
    registry.rows.retain(|r| row && r.key.to_string() == CLAIM);
    assert_eq!(registry.rows.len(), usize::from(row), "{CLAIM}");
    registry.gate_evidence = None;
    registry.render()
}

/// The first `n` rows of [`GATES`] in the gate register.
fn gates(n: usize) -> String {
    let text = read(&repo_root().join("crates/fchem-vv/registers/gates.txt"));
    let rows: Vec<&str> = text
        .lines()
        .filter(|l| l.split(' ').next().is_some_and(|id| GATES.contains(&id)))
        .collect();
    assert_eq!(rows.len(), GATES.len(), "{rows:?}");
    rows[..n].iter().map(|l| format!("{l}\n")).collect()
}

/// The part of the lane's report that belongs to `name`: its line and the indented lines below it.
fn report_of(text: &str, name: &str) -> String {
    let mut lines = text
        .lines()
        .skip_while(|l| l.starts_with(' ') || l.split_whitespace().nth(1) != Some(name));
    let head = lines
        .next()
        .unwrap_or_else(|| panic!("no line of `{name}` in:\n{text}"));
    let mut part = format!("{head}\n");
    for l in lines.take_while(|l| l.starts_with(' ')) {
        part.push_str(l);
        part.push('\n');
    }
    part
}

fn text_of(run: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    )
}

/// Planted (`fc-bd-001-rgsj0`): one commit breaks all six rules. Every check must fail in the lane, with its own finding.
#[test]
fn a_committed_break_of_each_history_rule_fails_the_lane() {
    if scratch_git::ran_in_child() {
        return;
    }
    let small = Small::new("history-broken");
    let ratchet = read(&small.root.join("registries/fchem-enumeration-ratchet.json"));
    let raised = ratchet.replacen("\"ceiling\": ", "\"ceiling\": 1", 1);
    assert_ne!(raised, ratchet, "a ceiling was raised");
    small.put("registries/fchem-enumeration-ratchet.json", &raised);
    small.put("fchem-claims.json", &claims(false));
    small.put("crates/fchem-vv/registers/gates.txt", &gates(3));
    small.put(
        "crates/fchem-vv/fchem-gate-tolerances.toml",
        &TOLERANCES.replace("unrequalified_region", "unqualified_region"),
    );
    small.put(
        "crates/fchem-elements/src/lib.rs",
        "pub fn a() {}\npub fn b() {}\n",
    );
    small.put("crates/fchem-elements/CONTRACT.md", &contract(0));
    small.commit("2026-12-01T12:00:00Z");
    let run = small.lane(Some(&small.base));
    let text = text_of(&run);
    assert_eq!(run.status.code(), Some(1), "{text}");
    for (name, finding) in HISTORY {
        let part = report_of(&text, name);
        assert!(part.starts_with("FAIL "), "{name}:\n{part}");
        assert!(
            part.contains(finding),
            "{name} without `{finding}`:\n{part}"
        );
    }
}

/// Honest: the next commit adds a contract clause and removes nothing. The whole lane passes on the same workspace.
#[test]
fn a_commit_that_only_adds_passes_the_lane() {
    if scratch_git::ran_in_child() {
        return;
    }
    let small = Small::new("history-kept");
    small.put("crates/fchem-elements/CONTRACT.md", &contract(36));
    small.commit("2026-12-01T12:00:00Z");
    let run = small.lane(Some(&small.base));
    let text = text_of(&run);
    assert_eq!(run.status.code(), Some(0), "{text}");
    for (name, _) in HISTORY {
        let part = report_of(&text, name);
        assert!(part.starts_with("PASS "), "{name}:\n{part}");
    }
}

/// Planted: a lane that is not told the base, or is told a commit that does not exist, compares nothing. It must fail.
#[test]
fn a_lane_without_a_real_merge_base_fails_every_history_check() {
    if scratch_git::ran_in_child() {
        return;
    }
    let small = Small::new("history-unbound");
    let absent = "d".repeat(40);
    for base in [None, Some(absent.as_str())] {
        let run = small.lane(base);
        let text = text_of(&run);
        assert_eq!(run.status.code(), Some(1), "{base:?}: {text}");
        for (name, _) in HISTORY {
            let part = report_of(&text, name);
            assert!(part.starts_with("FAIL "), "{name} with {base:?}:\n{part}");
        }
    }
}

/// A check of the merge lane whose usage offers a base commit gets the merge base from the lane. A new check with such an
/// option fails here until [`base_option`] names it. `loc` takes its base through its registered arguments.
#[test]
fn every_merge_check_that_offers_a_base_is_given_one() {
    let mut offered = BTreeSet::new();
    for entry in registry::lane_entries(REGISTRY, Lane::Merge) {
        let Kind::Xtask(args) = entry.kind else {
            continue;
        };
        let help = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args([args[0], "--help"])
            .output()
            .expect("xtask runs");
        let help = text_of(&help);
        let words: BTreeSet<&str> = help
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .collect();
        for option in ["--base", "--contract-base", "--merge-base"] {
            if words.contains(option) {
                let given = base_option(entry.name) == Some(option) || args.last() == Some(&option);
                assert!(
                    given,
                    "`{}` offers {option}, the lane does not give it",
                    entry.name
                );
                offered.insert(entry.name);
            }
        }
    }
    let expected: BTreeSet<&str> = HISTORY
        .iter()
        .map(|(n, _)| *n)
        .chain(["check-stack-lock", "loc"])
        .collect();
    assert_eq!(offered, expected);
}
