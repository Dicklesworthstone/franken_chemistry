#![forbid(unsafe_code)]
//! BD-603 (`G-SUB-103`): DSR qualification adapter (`xtask dsr-qualify`), canonical
//! execution-input digest (`BD-603.05`), DSR aggregate receipt join (`BD-603.06`), and atomic
//! compare-and-swap bare-repository integration (`xtask integrate`, `BD-603.07` & `BD-603.08`).
//!
//! Exercises ALL thirteen G-SUB-103 arms in throwaway scratch repositories (never real `main`),
//! plus the 1,000-case seeded execution-input digest property test (`BD-603.05`) and the
//! no-candidate-code-at-integration-privilege marker test (`BD-603.07`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use xtask::dsr::digest::{collect_commit_execution_inputs, compute_execution_input_digest};
use xtask::dsr::integrate::{
    IntegrateConfig, IntegrationTargetMode, check_bare_worktree_list, check_direct_worktree_list,
    integrate_candidate, integrate_with_retry,
};
use xtask::dsr::policy::{QualificationPolicy, SeparationMode, StrongPrincipalAttestation, verify_policy_upgrade};
use xtask::dsr::qualify::{
    QualifyConfig, RunnerOutcome, TraceAllowlist, analyze_strace_reads, evidence_from_trace,
    qualify_candidate_with, resolve_path, run_command_with_containment,
};
use xtask::dsr::receipt::{
    ContainmentEvidence, DsrAggregateReceipt, QualificationReceipt, verify_dsr_join,
    verify_qualification_receipt,
};
use xtask::dsr::sha256::{compute_dsr_clean_snapshot, sha256_hex};
use xtask::journey::b3;
use xtask::journey::run_log::RunLine;

#[path = "ci_support/scratch_git.rs"]
mod scratch_git;

static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Self {
        let n = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!("fchem_gsub103_{tag}_{}_{}", std::process::id(), n));
        std::fs::create_dir(&p).expect("fresh scratch repository");
        Self(p)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}

/// `new` made this directory, and a repository left in a worker's temporary directory stops later source syncs.
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn git_in(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "fchem-dsr-test")
        .env("GIT_AUTHOR_EMAIL", "dsr-test@example.invalid")
        .env("GIT_COMMITTER_NAME", "fchem-dsr-test")
        .env("GIT_COMMITTER_EMAIL", "dsr-test@example.invalid")
        .env("GIT_AUTHOR_DATE", "2026-12-05T00:00:00Z")
        .env("GIT_COMMITTER_DATE", "2026-12-05T00:00:00Z")
        .output()
        .expect("spawn git");
    assert!(
        out.status.success(),
        "git {args:?} in {} failed: {}",
        dir.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn make_authority_and_work(root: &Path) -> (PathBuf, PathBuf, String) {
    let bare = root.join("authority.git");
    let work = root.join("work");
    std::fs::create_dir_all(&bare).unwrap();
    std::fs::create_dir_all(&work).unwrap();

    git_in(&bare, &["init", "--bare", "-q", "-b", "main"]);
    git_in(&work, &["init", "-q", "-b", "main"]);
    git_in(&work, &["remote", "add", "authority", bare.to_str().unwrap()]);

    std::fs::create_dir_all(work.join("src")).unwrap();
    std::fs::write(work.join("Cargo.lock"), "# lock v1\nversion = 4\n").unwrap();
    std::fs::write(work.join("src/lib.rs"), "pub fn answer() -> u32 { 42 }\n").unwrap();
    git_in(&work, &["add", "."]);
    git_in(&work, &["commit", "-q", "-m", "base"]);
    let base = git_in(&work, &["rev-parse", "HEAD"]);
    git_in(&work, &["push", "-q", "authority", "main"]);
    (bare, work, base)
}

/// Lay out the run the real `dsr quality` left in the fixture, with its receipt naming `candidate`'s own snapshot.
/// Only the snapshot changes, so every field and file name stays DSR's.
fn write_dsr_run_artifacts(
    bare: &Path,
    run_dir: &Path,
    candidate: &str,
) -> (PathBuf, DsrAggregateReceipt) {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/dsr_hosted_run");
    for (from, to) in [
        ("checks-config.yaml", "checks-config.yaml"),
        ("check-1.log.txt", "check-1.log"),
    ] {
        std::fs::copy(fixture.join(from), run_dir.join(to)).unwrap();
    }
    let real = std::fs::read_to_string(fixture.join("receipt.json")).unwrap();
    let recorded = DsrAggregateReceipt::from_json(&real)
        .unwrap()
        .before_snapshot;
    let snap = compute_dsr_clean_snapshot(bare, candidate).unwrap().to_triple();
    let text = real.replace(&recorded, &snap);
    let p = run_dir.join("receipt.json");
    std::fs::write(&p, &text).unwrap();
    (p, DsrAggregateReceipt::from_json(&text).unwrap())
}

/// Write the record that makes `git worktree list` report a second checkout at `head`, and return
/// its folder. Nothing is checked out: the folder it names does not exist.
fn record_linked_checkout(git_dir: &Path, head: &str) -> PathBuf {
    let records = git_dir.join("worktrees");
    let one = records.join("linked");
    std::fs::create_dir_all(&one).unwrap();
    for (name, text) in [
        ("HEAD", head),
        ("commondir", "../.."),
        ("gitdir", "/example/linked/.git"),
    ] {
        std::fs::write(one.join(name), format!("{text}\n")).unwrap();
    }
    let listed = git_in(git_dir, &["worktree", "list", "--porcelain"]);
    assert!(listed.contains("worktree /example/linked\n"), "{listed}");
    records
}

fn ok_runner(_export: &Path, _out: &Path, _cmd: &str) -> Result<RunnerOutcome, xtask::dsr::DsrError> {
    Ok(RunnerOutcome {
        exit_code: 0,
        stdout: b"PASS ci\n".to_vec(),
        stderr: Vec::new(),
        containment_evidence: ContainmentEvidence::OsTracedLinux {
            tool: "strace-test-harness".to_owned(),
            allowlist_b3: b3::digest(b"test-allowlist"),
            observed_reads: vec![_export.join("src/lib.rs").to_string_lossy().into_owned()],
            undeclared_paths: Vec::new(),
        },
    })
}

/// BD-603.05: 1,000-case seeded property test proving ANY read-input mutation changes
/// `execution_input_digest` while receipt-only commits preserve it bit-for-bit.
#[test]
fn g_sub_103_digest_property_1000_seeded_cases() {
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let scratch = Scratch::new("digest_prop");
    let (bare, work, base) = make_authority_and_work(scratch.path());
    let policy = QualificationPolicy::default_cooperative("installed-authority-v1");

    // 1. Real git receipt-only commit preserves execution_input_digest bit-for-bit.
    let base_inputs = collect_commit_execution_inputs(
        &bare,
        &base,
        &policy,
        BTreeMap::from([("asupersync".to_owned(), "1".repeat(40))]),
        BTreeMap::from([("fixture_a".to_owned(), b3::digest(b"fix-a"))]),
    )
    .unwrap();
    let base_digest = compute_execution_input_digest(&base_inputs);

    std::fs::create_dir_all(work.join("docs/delivery/dsr")).unwrap();
    std::fs::write(work.join("docs/delivery/dsr/receipt_note.txt"), "receipt-only metadata\n").unwrap();
    git_in(&work, &["add", "docs/delivery/dsr/receipt_note.txt"]);
    git_in(&work, &["commit", "-q", "-m", "receipt-only commit"]);
    let receipt_only_commit = git_in(&work, &["rev-parse", "HEAD"]);
    assert_ne!(receipt_only_commit, base);
    git_in(&work, &["push", "-q", "authority", &format!("{receipt_only_commit}:refs/candidates/rc1")]);

    let receipt_only_inputs = collect_commit_execution_inputs(
        &bare,
        &receipt_only_commit,
        &policy,
        BTreeMap::from([("asupersync".to_owned(), "1".repeat(40))]),
        BTreeMap::from([("fixture_a".to_owned(), b3::digest(b"fix-a"))]),
    )
    .unwrap();
    let receipt_only_digest = compute_execution_input_digest(&receipt_only_inputs);
    assert_eq!(
        base_digest, receipt_only_digest,
        "receipt-only commit changed execution_input_digest"
    );

    // 2. 1,000 seeded single-input mutation & receipt-only cases (deterministic SplitMix64).
    let master_seed: u64 = 0xF00D_0603_0005;
    let mut state = master_seed;
    let mut next_u64 = || -> u64 {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };

    for case_idx in 0..1_000u64 {
        let r = next_u64();
        let kind = r % 9;
        let mut mutated = base_inputs.clone();
        let label: &str;
        let expect_same: bool;
        match kind {
            0 => {
                // Source file byte/blob change
                label = "tree_source_blob";
                expect_same = false;
                mutated.tree_entries.insert(
                    "src/lib.rs".to_owned(),
                    ("100644".to_owned(), format!("{:040x}", r | 1)),
                );
            }
            1 => {
                // Lockfile change
                label = "lockfile_digest";
                expect_same = false;
                mutated
                    .locks
                    .insert("Cargo.lock".to_owned(), b3::digest(&r.to_le_bytes()));
            }
            2 => {
                // .deps/ closure change
                label = "deps_closure";
                expect_same = false;
                mutated
                    .deps_closure
                    .insert("asupersync".to_owned(), format!("{:040x}", r.wrapping_add(7)));
            }
            3 => {
                // Toolchain change
                label = "toolchain";
                expect_same = false;
                mutated.toolchain = format!("nightly-2026-09-{:02}", (r % 28) + 1);
            }
            4 => {
                // Feature change
                label = "features";
                expect_same = false;
                mutated.features.push(format!("feat-{r}"));
            }
            5 => {
                // Fixture change
                label = "fixtures";
                expect_same = false;
                mutated
                    .fixtures
                    .insert("fixture_a".to_owned(), b3::digest(&r.to_be_bytes()));
            }
            6 => {
                // Policy digest change
                label = "policy_digest";
                expect_same = false;
                mutated.policy_digest = b3::digest(&r.to_le_bytes());
            }
            7 => {
                // Command change
                label = "commands";
                expect_same = false;
                mutated.commands.push(format!("cargo xtask extra-{r}"));
            }
            _ => {
                // Receipt-only path (excluded from ExecutionInputs) + feature reorder -> identical!
                label = "receipt_only_invariant";
                expect_same = true;
                mutated.features.reverse();
            }
        }
        let d_mut = compute_execution_input_digest(&mutated);
        if expect_same {
            assert_eq!(
                base_digest, d_mut,
                "seed={master_seed:#x} case={case_idx} input={label}: expected unchanged digest, base={base_digest}, got={d_mut}"
            );
        } else {
            assert_ne!(
                base_digest, d_mut,
                "seed={master_seed:#x} case={case_idx} input={label}: read-input mutation did NOT change digest ({base_digest})"
            );
        }
    }

    let log_line = RunLine::check("BD-603.05", "qualify/digest/1000-seeded-cases", started)
        .input("master_seed", b3::digest(&master_seed.to_le_bytes()))
        .input("base_digest", base_digest)
        .outcome("PASS")
        .render()
        .expect("valid §56.0 log");
    assert!(log_line.contains("\"bead\":\"BD-603.05\""));
}

/// BD-603.02/.03/.04/.06: qualification controls (pre-existing dirt, mutable source, undeclared
/// read, poisoned OUT_DIR, in-tree policy, DSR tree-moved/dry-run/dirty-snapshot join arms).
#[test]
fn g_sub_103_qualify_and_aggregate_planted_and_honest_arms() {
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let scratch = Scratch::new("qualify_arms");
    let (bare, work, base) = make_authority_and_work(scratch.path());
    let policy = QualificationPolicy::default_cooperative("installed-authority-v1");

    // Create candidate commit on detached branch and push to bare authority.
    std::fs::write(work.join("src/lib.rs"), "pub fn answer() -> u32 { 43 }\n").unwrap();
    git_in(&work, &["add", "src/lib.rs"]);
    git_in(&work, &["commit", "-q", "-m", "cand1"]);
    let cand = git_in(&work, &["rev-parse", "HEAD"]);
    git_in(&work, &["push", "-q", "authority", &format!("{cand}:refs/candidates/c1")]);

    // Planted (1): Pre-existing dirty checkout refused before dispatch.
    std::fs::write(work.join("src/untracked.rs"), "// dirty\n").unwrap();
    let out_dirty = scratch.path().join("out_dirty");
    let err = qualify_candidate_with(
        &QualifyConfig {
            repo_root: work.clone(),
            candidate_commit: cand.clone(),
            base_commit: base.clone(),
            out_dir: out_dirty,
            policy: policy.clone(),
            deps_closure: BTreeMap::new(),
            fixtures: BTreeMap::new(),
            work_out_dir_override: None,
            strong_attestation: None,
        },
        ok_runner,
    )
    .expect_err("plant not refused: dirty checkout must fail before dispatch");
    assert_eq!(err.rule, "dsr/dirty-checkout");
    std::fs::rename(
        work.join("src/untracked.rs"),
        scratch.path().join("untracked.rs"),
    )
    .unwrap();

    // Planted (2): Policy stored inside candidate tree is refused (§47.6 rule 6).
    let in_tree_pol = work.join("in_tree_policy.toml");
    std::fs::write(&in_tree_pol, policy.to_canonical_toml()).unwrap();
    assert_eq!(
        QualificationPolicy::load_outside_tree(&in_tree_pol, Some(&work))
            .unwrap_err()
            .rule,
        "dsr/policy-inside-candidate-tree"
    );
    std::fs::rename(&in_tree_pol, scratch.path().join("in_tree_policy.toml")).unwrap();

    // Planted (2b): out_dir inside repo_root is refused BEFORE creating the directory.
    let in_repo_out = work.join("nested_illegal_out_dir");
    let err_out = qualify_candidate_with(
        &QualifyConfig {
            repo_root: work.clone(),
            candidate_commit: cand.clone(),
            base_commit: base.clone(),
            out_dir: in_repo_out.clone(),
            policy: policy.clone(),
            deps_closure: BTreeMap::new(),
            fixtures: BTreeMap::new(),
            work_out_dir_override: None,
            strong_attestation: None,
        },
        ok_runner,
    )
    .expect_err("plant not refused: in-repo out_dir must fail");
    assert_eq!(err_out.rule, "dsr/out-dir-inside-repo");
    assert!(
        !in_repo_out.exists(),
        "refused in-repo out_dir must leave zero directory inside repo"
    );

    // Planted (3): Poisoned non-empty OUT_DIR (stale cache arm, R6X E08) -> qualified=false.
    let poisoned_out = scratch.path().join("poisoned_out_dir");
    std::fs::create_dir_all(&poisoned_out).unwrap();
    std::fs::write(poisoned_out.join("stale_artifact.bin"), b"poison").unwrap();
    let (stale_rec, _) = qualify_candidate_with(
        &QualifyConfig {
            repo_root: work.clone(),
            candidate_commit: cand.clone(),
            base_commit: base.clone(),
            out_dir: scratch.path().join("run_stale"),
            policy: policy.clone(),
            deps_closure: BTreeMap::new(),
            fixtures: BTreeMap::new(),
            work_out_dir_override: Some(poisoned_out),
            strong_attestation: None,
        },
        ok_runner,
    )
    .unwrap();
    assert!(!stale_rec.qualified && !stale_rec.out_dir_fresh);

    // Planted (4): Mutable-source / mutate-then-restore arm — attempting to write to the
    // read-only exported source either fails EACCES (non-root) or, even if chmod+mutated+restored
    // (root), triggers snapshot mismatch (readonly bit / mtime / content) -> qualified=false!
    let (mut_rec, _) = qualify_candidate_with(
        &QualifyConfig {
            repo_root: work.clone(),
            candidate_commit: cand.clone(),
            base_commit: base.clone(),
            out_dir: scratch.path().join("run_mutable"),
            policy: policy.clone(),
            deps_closure: BTreeMap::new(),
            fixtures: BTreeMap::new(),
            work_out_dir_override: None,
            strong_attestation: None,
        },
        |export_dir, _out, _cmd| {
            let p = export_dir.join("src/lib.rs");
            let orig = std::fs::read(&p).unwrap();
            // Simulate a sneaky build script trying mutate-then-restore (even forcing chmod +w).
            #[cfg(unix)]
            if let Ok(meta) = std::fs::metadata(&p) {
                use std::os::unix::fs::PermissionsExt as _;
                let mut perms = meta.permissions();
                perms.set_mode(0o600);
                let _ = std::fs::set_permissions(&p, perms);
            }
            if std::fs::write(&p, b"pub fn answer() -> u32 { 999 }\n").is_err() {
                // Non-root OS blocked mutation directly -> fail the run.
                return Ok(RunnerOutcome {
                    exit_code: 1,
                    stdout: Vec::new(),
                    stderr: b"EACCES blocked mutation".to_vec(),
                    containment_evidence: ContainmentEvidence::CleanExportUnobserved {
                        host_os: std::env::consts::OS.to_owned(),
                        reason: "EACCES blocked mutation in test harness".to_owned(),
                    },
                });
            }
            // Restore exact original bytes! Leaving writable bit/mtime changed MUST still fail!
            let _ = std::fs::write(&p, &orig);
            ok_runner(export_dir, _out, _cmd)
        },
    )
    .unwrap();
    assert!(
        !mut_rec.qualified,
        "plant not refused: mutate-then-restore qualified!"
    );

    // Planted (5): Undeclared sibling read arm -> qualified=false.
    let (undec_rec, _) = qualify_candidate_with(
        &QualifyConfig {
            repo_root: work.clone(),
            candidate_commit: cand.clone(),
            base_commit: base.clone(),
            out_dir: scratch.path().join("run_undeclared"),
            policy: policy.clone(),
            deps_closure: BTreeMap::new(),
            fixtures: BTreeMap::new(),
            work_out_dir_override: None,
            strong_attestation: None,
        },
        |_export, _out, _cmd| {
            Ok(RunnerOutcome {
                exit_code: 0,
                stdout: b"read sibling".to_vec(),
                stderr: Vec::new(),
                containment_evidence: ContainmentEvidence::OsTracedLinux {
                    tool: "strace-test-harness".to_owned(),
                    allowlist_b3: b3::digest(b"test-allowlist"),
                    observed_reads: Vec::new(),
                    undeclared_paths: vec!["/sibling/checkout/Cargo.toml".to_owned()],
                },
            })
        },
    )
    .unwrap();
    assert!(!undec_rec.qualified && undec_rec.undeclared_reads_detected);

    // Honest control: Clean qualification + clean DSR aggregate join PASSES!
    let honest_run_dir = scratch.path().join("run_honest");
    let (honest_rec, honest_q_path) = qualify_candidate_with(
        &QualifyConfig {
            repo_root: work.clone(),
            candidate_commit: cand.clone(),
            base_commit: base.clone(),
            out_dir: honest_run_dir.clone(),
            policy: policy.clone(),
            deps_closure: BTreeMap::new(),
            fixtures: BTreeMap::new(),
            work_out_dir_override: None,
            strong_attestation: None,
        },
        ok_runner,
    )
    .unwrap();
    assert!(honest_rec.qualified);
    assert_eq!(
        QualificationReceipt::from_json(&honest_rec.to_json()).unwrap(),
        honest_rec
    );
    let (honest_dsr_path, honest_dsr) = write_dsr_run_artifacts(&bare, &honest_run_dir, &cand);
    verify_dsr_join(
        &bare,
        &honest_run_dir,
        &honest_q_path,
        &honest_dsr_path,
        &honest_rec,
        &honest_dsr,
    )
    .expect("honest DSR join passes");

    // Planted (6): DSR dry-run (exit 2) is NEVER a pass.
    let mut dry_dsr = honest_dsr.clone();
    dry_dsr.dry_run = true;
    dry_dsr.status = "planned".to_owned();
    assert_eq!(
        verify_dsr_join(&bare, &honest_run_dir, &honest_q_path, &honest_dsr_path, &honest_rec, &dry_dsr)
            .unwrap_err()
            .rule,
        "dsr/dry-run-not-pass"
    );

    // Planted (7): Tree moved during DSR run (before_snapshot != after_snapshot).
    let mut moved_dsr = honest_dsr.clone();
    moved_dsr.after_snapshot = format!("{cand}|{}|{}", "f".repeat(64), "0".repeat(64));
    assert_eq!(
        verify_dsr_join(&bare, &honest_run_dir, &honest_q_path, &honest_dsr_path, &honest_rec, &moved_dsr)
            .unwrap_err()
            .rule,
        "dsr/tree-moved-during-run"
    );

    // Planted (8): Matching candidate HEADs with identical DIRTY snapshots refused (R6 review!).
    let mut identical_dirty_dsr = honest_dsr.clone();
    let forged_dirty_snap = format!("{cand}|{}|{}", "e".repeat(64), "d".repeat(64));
    identical_dirty_dsr.before_snapshot = forged_dirty_snap.clone();
    identical_dirty_dsr.after_snapshot = forged_dirty_snap;
    assert_eq!(
        verify_dsr_join(
            &bare,
            &honest_run_dir,
            &honest_q_path,
            &honest_dsr_path,
            &honest_rec,
            &identical_dirty_dsr
        )
        .unwrap_err()
        .rule,
        "dsr/dirty-snapshot-refused"
    );

    // Planted (8b): Path traversal in DSR config_file refused BEFORE probing outside run_dir.
    let mut trav_dsr = honest_dsr.clone();
    trav_dsr.config_file = "../escape.yaml".to_owned();
    assert_eq!(
        verify_dsr_join(
            &bare,
            &honest_run_dir,
            &honest_q_path,
            &honest_dsr_path,
            &honest_rec,
            &trav_dsr
        )
        .unwrap_err()
        .rule,
        "dsr/run-dir-mismatch"
    );

    // Planted (8c): Mutated toolchain or command list in receipt refused directly by receipt verifier.
    let mut bad_tc = honest_rec.clone();
    bad_tc.toolchain = "nightly-1999-01-01".to_owned();
    assert_eq!(
        xtask::dsr::receipt::verify_qualification_receipt(&bad_tc, &policy, false, None)
            .unwrap_err()
            .rule,
        "dsr/toolchain-mismatch"
    );

    let line = RunLine::check("BD-603.06", "qualify/aggregate/planted-and-honest", started)
        .input("qualification", b3::digest(honest_rec.to_json().as_bytes()))
        .outcome("PASS")
        .render()
        .expect("valid §56.0 log");
    assert!(line.contains("\"bead\":\"BD-603.06\""));
}

/// BD-603.06: `fixtures/dsr_hosted_run` is what the real `dsr quality` 0.2.3 wrote for the repository built here. Its
/// receipt joins only if our field names and our recomputed snapshot are DSR's own. Each altered copy is refused.
#[test]
fn bd_603_06_the_receipt_the_real_dsr_wrote_joins_and_its_altered_copies_do_not() {
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let scratch = Scratch::new("real_dsr");
    let repo = scratch.path().join("candidate");
    std::fs::create_dir_all(repo.join("src")).unwrap();
    git_in(&repo, &["init", "-q", "-b", "main"]);
    for (name, text) in [
        ("Cargo.lock", "# lock v1\nversion = 4\n"),
        ("src/lib.rs", "pub fn answer() -> u32 { 42 }\n"),
        ("src-notes and more.txt", "sorted before src/\n"),
        ("qualify.sh", "#!/bin/sh\necho \"$@\"\n"),
    ] {
        std::fs::write(repo.join(name), text).unwrap();
    }
    std::os::unix::fs::symlink("src/lib.rs", repo.join("link")).unwrap();
    let executable = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    std::fs::set_permissions(repo.join("qualify.sh"), executable).unwrap();
    git_in(&repo, &["add", "."]);
    git_in(&repo, &["commit", "-q", "-m", "candidate"]);
    let head = git_in(&repo, &["rev-parse", "HEAD"]);

    let run_dir = scratch.path().join("run");
    std::fs::create_dir(&run_dir).unwrap();
    let real = include_str!("fixtures/dsr_hosted_run/receipt.json");
    let snapshot = compute_dsr_clean_snapshot(&repo, &head)
        .unwrap()
        .to_triple();
    assert!(
        real.contains(&format!("\"source_before\":\"{snapshot}\"")),
        "DSR recorded another snapshot than {snapshot}"
    );
    let (dsr_path, _) = write_dsr_run_artifacts(&repo, &run_dir, &head);
    assert_eq!(
        std::fs::read_to_string(&dsr_path).unwrap(),
        real,
        "the receipt under test is DSR's, unchanged"
    );

    let (qual, qual_path) = qualify_candidate_with(
        &QualifyConfig {
            repo_root: repo.clone(),
            candidate_commit: head.clone(),
            base_commit: head.clone(),
            out_dir: run_dir.clone(),
            policy: QualificationPolicy::default_cooperative("installed-authority-v1"),
            deps_closure: BTreeMap::new(),
            fixtures: BTreeMap::new(),
            work_out_dir_override: None,
            strong_attestation: None,
        },
        ok_runner,
    )
    .unwrap();
    let join = |text: &str| -> Result<(), xtask::dsr::DsrError> {
        let dsr = DsrAggregateReceipt::from_json(text)?;
        verify_dsr_join(&repo, &run_dir, &qual_path, &dsr_path, &qual, &dsr)
    };
    join(real).expect("the real receipt joins");

    let other_log = format!("\"log_sha256\":\"{}", "0".repeat(64));
    let config_after = format!(
        "\"config_sha256_after\":\"{}",
        &sha256_hex(include_bytes!("fixtures/dsr_hosted_run/checks-config.yaml"))[..8]
    );
    for (from, to, rule) in [
        (
            "\"tool\":\"franken_chemistry\"",
            "\"tool\":\"frankensim\"",
            "dsr/wrong-tool",
        ),
        (
            "\"dry_run\":false",
            "\"dry_run\":true",
            "dsr/dry-run-not-pass",
        ),
        (
            "\"skipped\":false",
            "\"skipped\":true",
            "dsr/aggregate-skipped",
        ),
        (
            "\"source_after\":\"",
            "\"source_after\":\"moved ",
            "dsr/tree-moved-during-run",
        ),
        (
            config_after.as_str(),
            "\"config_sha256_after\":\"00000000",
            "dsr/config-mutated-during-run",
        ),
        (
            "\"status\":\"passed\",\"dry_run\"",
            "\"status\":\"failed\",\"dry_run\"",
            "dsr/aggregate-failed",
        ),
        (
            "\"executed\":true",
            "\"executed\":false",
            "dsr/aggregate-failed",
        ),
        (
            "\"exit_code\":0",
            "\"exit_code\":null",
            "dsr/aggregate-failed",
        ),
        (
            "./qualify.sh dsr-qualify",
            "true",
            "dsr/static-check-missing",
        ),
        (
            "\"log_path\":\"",
            "\"log_path\":\"/elsewhere",
            "dsr/run-dir-mismatch",
        ),
        (
            "\"log_sha256\":\"",
            other_log.as_str(),
            "dsr/check-log-sha-mismatch",
        ),
        ("\"checks\":[{", "\"unread\":[{", "dsr/aggregate-parse"),
    ] {
        let altered = real.replacen(from, to, 1);
        assert_ne!(altered, real, "`{from}` is not in the receipt");
        assert_eq!(join(&altered).unwrap_err().rule, rule, "{from} -> {to}");
    }
    // Evidence altered after the run, with the receipt left alone.
    for (name, rule) in [
        ("check-1.log", "dsr/check-log-sha-mismatch"),
        ("checks-config.yaml", "dsr/config-sha-mismatch"),
    ] {
        let path = run_dir.join(name);
        let kept = std::fs::read(&path).unwrap();
        std::fs::write(&path, [kept.as_slice(), b"# more\n"].concat()).unwrap();
        assert_eq!(join(real).unwrap_err().rule, rule);
        std::fs::write(&path, kept).unwrap();
    }
    join(real).expect("the restored run joins again");

    let line = RunLine::check("BD-603.06", "qualify/aggregate/real-dsr-receipt", started)
        .input("receipt", b3::digest(real.as_bytes()))
        .outcome("PASS")
        .render()
        .expect("valid §56.0 log");
    assert!(line.contains("\"bead\":\"BD-603.06\""));
}

/// BD-603.07 & BD-603.08: Full G-SUB-103 integration arms — failed qualification, stale receipt,
/// concurrent base CAS + retry, GitHub Actions run ID & `.github/workflows/` (AR04), non-bare &
/// checked-out worktrees (clean/dirty/linked), untrusted writer / strong-promotion gate,
/// no-candidate-code marker check, `--check` dry mode, receipt-only commit, and atomic CAS swap.
#[test]
fn g_sub_103_integrate_cas_checkouts_actions_and_trust_root_arms() {
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let scratch = Scratch::new("integrate_arms");
    let (bare, work, base) = make_authority_and_work(scratch.path());
    let policy = QualificationPolicy::default_cooperative("installed-authority-v1");

    // Candidate includes a decoy build.rs / fake verifier that would write a marker if ever run!
    let marker_file = scratch.path().join("CANDIDATE_CODE_RAN.marker");
    std::fs::write(
        work.join("build.rs"),
        format!(
            "fn main() {{ std::fs::write(\"{}\", \"pwned\").unwrap(); }}\n",
            marker_file.display()
        ),
    )
    .unwrap();
    std::fs::write(work.join("src/lib.rs"), "pub fn answer() -> u32 { 44 }\n").unwrap();
    git_in(&work, &["add", "."]);
    git_in(&work, &["commit", "-q", "-m", "cand-marker"]);
    let cand = git_in(&work, &["rev-parse", "HEAD"]);
    git_in(&work, &["push", "-q", "authority", &format!("{cand}:refs/candidates/c1")]);

    let run_dir = scratch.path().join("run_c1");
    let (qual_rec, qual_path) = qualify_candidate_with(
        &QualifyConfig {
            repo_root: work.clone(),
            candidate_commit: cand.clone(),
            base_commit: base.clone(),
            out_dir: run_dir.clone(),
            policy: policy.clone(),
            deps_closure: BTreeMap::new(),
            fixtures: BTreeMap::new(),
            work_out_dir_override: None,
            strong_attestation: None,
        },
        ok_runner,
    )
    .unwrap();
    let (dsr_path, _) = write_dsr_run_artifacts(&bare, &run_dir, &cand);

    let base_cfg = IntegrateConfig {
        bare_repo: bare.clone(),
        target_mode: IntegrationTargetMode::ProtectedBare,
        candidate_commit: cand.clone(),
        expected_base: base.clone(),
        branch: "main".to_owned(),
        receipt_path: qual_path.clone(),
        dsr_receipt_path: Some(dsr_path.clone()),
        policy: policy.clone(),
        check_only: false,
        require_strong_principal: false,
        strong_attestation: None,
        fixtures: BTreeMap::new(),
    };

    // Planted (1): Failed qualification refuses without advancing main.
    let mut bad_q = qual_rec.clone();
    bad_q.qualified = false;
    let bad_q_path = run_dir.join("failed_qual.json");
    std::fs::write(&bad_q_path, bad_q.to_json()).unwrap();
    let mut cfg_fail = base_cfg.clone();
    cfg_fail.receipt_path = bad_q_path;
    cfg_fail.dsr_receipt_path = None;
    assert_eq!(
        integrate_candidate(&cfg_fail).unwrap_err().rule,
        "dsr/qualification-failed"
    );
    assert_eq!(git_in(&bare, &["rev-parse", "refs/heads/main"]), base);

    // Planted (2): Receipt citing a GitHub Actions run ID refuses (AR04).
    let mut ga_q = qual_rec.clone();
    ga_q.github_actions_run_id = Some("gha-run-99999".to_owned());
    let ga_q_path = run_dir.join("ga_qual.json");
    std::fs::write(&ga_q_path, ga_q.to_json()).unwrap();
    let mut cfg_ga = base_cfg.clone();
    cfg_ga.receipt_path = ga_q_path;
    cfg_ga.dsr_receipt_path = None;
    assert_eq!(
        integrate_candidate(&cfg_ga).unwrap_err().rule,
        "dsr/github-actions-forbidden"
    );

    // Planted (3): Untrusted writer (candidate-forged receipt) refuses (§47.6 rule 6).
    let mut forged_q = qual_rec.clone();
    forged_q.writer_authority_id = "candidate-self-forged".to_owned();
    let forged_q_path = run_dir.join("forged_qual.json");
    std::fs::write(&forged_q_path, forged_q.to_json()).unwrap();
    let mut cfg_forged = base_cfg.clone();
    cfg_forged.receipt_path = forged_q_path;
    cfg_forged.dsr_receipt_path = None;
    assert_eq!(
        integrate_candidate(&cfg_forged).unwrap_err().rule,
        "dsr/untrusted-writer"
    );

    // Planted (4): Strong promotion requested before BD-608 passes refuses.
    let mut cfg_strong = base_cfg.clone();
    cfg_strong.require_strong_principal = true;
    assert_eq!(
        integrate_candidate(&cfg_strong).unwrap_err().rule,
        "dsr/strong-principal-unverified"
    );

    // Planted (5): Non-bare target checkout refuses before modifying refs, index, or files.
    let mut cfg_nonbare = base_cfg.clone();
    cfg_nonbare.bare_repo = work.clone();
    assert_eq!(
        integrate_candidate(&cfg_nonbare).unwrap_err().rule,
        "dsr/non-bare-target"
    );

    // Planted (5b): Branch name newline injection into git update-ref --stdin refuses!
    let mut cfg_inj = base_cfg.clone();
    cfg_inj.branch = "main\ndelete refs/heads/main".to_owned();
    assert_eq!(
        integrate_candidate(&cfg_inj).unwrap_err().rule,
        "dsr/invalid-branch"
    );

    // Planted (6): Git reports the same branch for clean and dirty checkouts. Exercise
    // the production parser with a second record without checking out the branch.
    let bare_list = git_in(&bare, &["worktree", "list", "--porcelain"]);
    check_bare_worktree_list("main", &bare_list).unwrap();
    let linked = format!(
        "{bare_list}\n\nworktree /example/other path\nHEAD {base}\nbranch refs/heads/main\n"
    );
    check_bare_worktree_list("main-old", &linked).unwrap();
    for suffix in [
        "",
        "locked maintenance\n",
        "prunable gitdir file points to non-existent location\n",
    ] {
        assert_eq!(
            check_bare_worktree_list("main", &format!("{linked}{suffix}"))
                .unwrap_err()
                .rule,
            "dsr/branch-checked-out"
        );
    }
    // The whole path refuses too, on a listing that Git makes from a recorded checkout.
    let record = record_linked_checkout(&bare, "ref: refs/heads/main");
    assert_eq!(
        integrate_candidate(&base_cfg).unwrap_err().rule,
        "dsr/branch-checked-out"
    );
    std::fs::rename(&record, scratch.path().join("record_of_bare")).unwrap();
    assert_eq!(git_in(&bare, &["rev-parse", "refs/heads/main"]), base);

    // Planted (7): Tracked `.github/workflows/ci.yml` in candidate refuses (AR04).
    std::fs::create_dir_all(work.join(".github/workflows")).unwrap();
    std::fs::write(work.join(".github/workflows/ci.yml"), "name: illegal\n").unwrap();
    git_in(&work, &["add", ".github/workflows/ci.yml"]);
    git_in(&work, &["commit", "-q", "-m", "illegal workflow"]);
    let wf_cand = git_in(&work, &["rev-parse", "HEAD"]);
    git_in(&work, &["push", "-q", "authority", &format!("{wf_cand}:refs/candidates/wf")]);
    let mut cfg_wf = base_cfg.clone();
    cfg_wf.candidate_commit = wf_cand;
    assert_eq!(
        integrate_candidate(&cfg_wf).unwrap_err().rule,
        "dsr/github-workflow-forbidden"
    );

    // Planted (8): Stale receipt (source changed since qualification) refuses!
    git_in(&work, &["checkout", "-q", &cand]);
    std::fs::write(work.join("src/lib.rs"), "pub fn answer() -> u32 { 45 }\n").unwrap();
    git_in(&work, &["add", "src/lib.rs"]);
    git_in(&work, &["commit", "-q", "-m", "changed-after-qual"]);
    let changed_cand = git_in(&work, &["rev-parse", "HEAD"]);
    git_in(&work, &["push", "-q", "authority", &format!("{changed_cand}:refs/candidates/c2")]);
    let mut cfg_stale = base_cfg.clone();
    cfg_stale.candidate_commit = changed_cand;
    cfg_stale.dsr_receipt_path = None;
    assert_eq!(
        integrate_candidate(&cfg_stale).unwrap_err().rule,
        "dsr/stale-receipt"
    );

    // Honest `--check` (§47.6 rule 4): passes eligible candidate without changing refs!
    let mut cfg_check = base_cfg.clone();
    cfg_check.check_only = true;
    let check_out = integrate_candidate(&cfg_check).expect("--check passes eligible candidate");
    assert!(check_out.check_only);
    assert_eq!(git_in(&bare, &["rev-parse", "refs/heads/main"]), base);

    // Honest receipt-only commit keeps unchanged execution_input_digest and passes integration!
    git_in(&work, &["checkout", "-q", &cand]);
    std::fs::create_dir_all(work.join("docs/delivery/dsr")).unwrap();
    std::fs::write(work.join("docs/delivery/dsr/log.txt"), "receipt commit\n").unwrap();
    git_in(&work, &["add", "docs/delivery/dsr/log.txt"]);
    git_in(&work, &["commit", "-q", "-m", "receipt-only"]);
    let rc_cand = git_in(&work, &["rev-parse", "HEAD"]);
    git_in(&work, &["push", "-q", "authority", &format!("{rc_cand}:refs/candidates/rc")]);
    let mut cfg_rc = base_cfg.clone();
    cfg_rc.candidate_commit = rc_cand.clone();
    cfg_rc.dsr_receipt_path = None;
    let swapped = integrate_candidate(&cfg_rc).expect("receipt-only commit integrates cleanly");
    assert_eq!(swapped.new_head, rc_cand);
    assert_eq!(git_in(&bare, &["rev-parse", "refs/heads/main"]), rc_cand);
    assert_eq!(git_in(&bare, &["rev-parse", "refs/fchem/qualified/main"]), rc_cand);

    // Verify ZERO candidate code ran at integration privilege (marker file never created!).
    assert!(
        !marker_file.exists(),
        "DEFECT: candidate build/test code executed during xtask integrate!"
    );

    // Planted (9) + Honest retry: Concurrent base advance makes CAS fail with dsr/cas-base-changed,
    // then integrate_with_retry requalifies on the new base and succeeds atomically!
    let mut cfg_stale_base = base_cfg.clone();
    cfg_stale_base.expected_base = base.clone(); // stale! main already moved to rc_cand
    cfg_stale_base.dsr_receipt_path = None;
    assert_eq!(
        integrate_candidate(&cfg_stale_base).unwrap_err().rule,
        "dsr/cas-base-changed"
    );

    let retry_work = work.clone();
    let retry_bare = bare.clone();
    let retry_policy = policy.clone();
    let retry_scratch = scratch.path().to_path_buf();
    let (retry_outcome, retry_count) = integrate_with_retry(&cfg_stale_base, 2, |new_base| {
        git_in(&retry_work, &["checkout", "-q", new_base]);
        std::fs::write(retry_work.join("src/lib.rs"), "pub fn answer() -> u32 { 46 }\n").unwrap();
        git_in(&retry_work, &["add", "src/lib.rs"]);
        git_in(&retry_work, &["commit", "-q", "-m", "rebased-after-cas"]);
        let new_cand = git_in(&retry_work, &["rev-parse", "HEAD"]);
        git_in(
            &retry_work,
            &["push", "-q", "authority", &format!("{new_cand}:refs/candidates/retry1")],
        );
        let rdir = retry_scratch.join("run_retry");
        let (_, qp) = qualify_candidate_with(
            &QualifyConfig {
                repo_root: retry_work.clone(),
                candidate_commit: new_cand.clone(),
                base_commit: new_base.to_owned(),
                out_dir: rdir.clone(),
                policy: retry_policy.clone(),
                deps_closure: BTreeMap::new(),
                fixtures: BTreeMap::new(),
                work_out_dir_override: None,
                strong_attestation: None,
            },
            ok_runner,
        )?;
        let (dp, _) = write_dsr_run_artifacts(&retry_bare, &rdir, &new_cand);
        Ok((new_cand, qp, Some(dp)))
    })
    .expect("CAS retry after concurrent base change succeeds");
    assert_eq!(retry_count, 1);
    assert_eq!(retry_outcome.old_base, rc_cand);
    assert_eq!(git_in(&bare, &["rev-parse", "refs/heads/main"]), retry_outcome.new_head);
    assert_eq!(
        git_in(&bare, &["rev-parse", "refs/fchem/qualified/main"]),
        retry_outcome.new_head
    );

    // Honest verifier upgrade approved under old root + strong principal attestation check.
    let mut pol_v2 = policy.clone();
    pol_v2.policy_version = 2;
    pol_v2.previous_policy_digest = Some(policy.canonical_digest());
    pol_v2.approved_by_previous_root = true;
    pol_v2.separation_mode = SeparationMode::StrongPrincipal;
    pol_v2.strong_promotion_enabled = true;
    let att = StrongPrincipalAttestation {
        verifier_principal: "uid:1001(fchem-verifier)".to_owned(),
        candidate_principal: "uid:1002(fchem-candidate)".to_owned(),
        principal_test_digest: b3::digest(b"bd-608-os-principal-pass"),
    };
    verify_policy_upgrade(&policy, &pol_v2, Some(&att))
        .expect("approved root upgrade with distinct OS principals passes");

    // Verify CLI dispatch via `xtask::run_cli` (`integrate --check --json`).
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = xtask::run_cli(["integrate", "--help"], &mut out, &mut err);
    assert_eq!(code, 0, "integrate --help failed: {}", String::from_utf8_lossy(&err));
    let (mut out2, mut err2) = (Vec::new(), Vec::new());
    let code2 = xtask::run_cli(["dsr-qualify", "--help"], &mut out2, &mut err2);
    assert_eq!(code2, 0, "dsr-qualify --help failed: {}", String::from_utf8_lossy(&err2));

    let log_line = RunLine::check("BD-603.08", "g-sub-103/all-arms/complete", started)
        .input("old_base", b3::digest(base.as_bytes()))
        .input("new_main", b3::digest(retry_outcome.new_head.as_bytes()))
        .outcome("PASS")
        .render()
        .expect("valid §56.0 log");
    assert!(log_line.contains("\"bead\":\"BD-603.08\""));
}

/// BD-603.14 (unit + symlink/relative-openat arms): `strace -f -y` trace parser catches
/// `openat(dirfd, "../../outside")`, symlink traversal, `openat2`, `newfstatat`, and direct
/// sibling-checkout reads while accepting allowlisted reads and ignoring benign `-1 ENOENT` probes.
#[test]
fn bd_603_14_strace_parser_symlinks_relative_openat_and_allowlist() {
    if scratch_git::ran_in_child() {
        return;
    }
    let scratch = Scratch::new("strace_parser");
    let export_dir = scratch.path().join("export");
    let sub_dir = export_dir.join("crates/sub");
    let out_dir = scratch.path().join("out_dir");
    let outside_dir = scratch.path().join("outside");
    let sibling_dir = scratch.path().join("live_checkout");
    std::fs::create_dir_all(&sub_dir).unwrap();
    std::fs::create_dir_all(&out_dir).unwrap();
    std::fs::create_dir_all(&outside_dir).unwrap();
    std::fs::create_dir_all(&sibling_dir).unwrap();

    let allowed_src = export_dir.join("src_ok.rs");
    std::fs::write(&allowed_src, "pub const OK: u32 = 1;\n").unwrap();
    let outside_sentinel = outside_dir.join("outside_sentinel.txt");
    std::fs::write(&outside_sentinel, "secret-outside\n").unwrap();
    let sibling_file = sibling_dir.join("Cargo.toml");
    std::fs::write(&sibling_file, "[workspace]\n").unwrap();

    #[cfg(unix)]
    let escape_link = {
        let link = export_dir.join("escape_link");
        std::os::unix::fs::symlink(&outside_dir, &link).unwrap();
        link
    };

    let allowlist = TraceAllowlist::for_clean_export(&export_dir, &out_dir, &[]);
    let canon_sub = resolve_path(&sub_dir);
    let canon_sentinel = resolve_path(&outside_sentinel);
    let canon_sibling = resolve_path(&sibling_file);
    let canon_allowed = resolve_path(&allowed_src);

    // 1. Clean trace with allowlisted reads + benign ENOENT parent probe -> PASS + OS-verified.
    let clean_trace = format!(
        "1001 openat(AT_FDCWD, \"src_ok.rs\", O_RDONLY) = 3<{}>\n\
         1001 openat(AT_FDCWD, \"/nonexistent/parent/Cargo.toml\", O_RDONLY) = -1 ENOENT (No such file or directory)\n\
         1001 newfstatat(3<{}>, \"\", {{st_mode=S_IFREG}}, AT_EMPTY_PATH) = 0\n",
        canon_allowed.display(),
        canon_sub.display()
    );
    let clean_ev = analyze_strace_reads(&clean_trace, &export_dir, &allowlist, "strace 6.8");
    assert!(clean_ev.is_os_verified(), "clean trace must be OS-verified: {clean_ev:?}");
    assert!(!clean_ev.undeclared_reads_detected());
    assert!(
        clean_ev
            .observed_reads()
            .contains(&canon_allowed.to_string_lossy().into_owned()),
        "observed_reads should retain canonical allowlisted read"
    );

    // 2. Planted relative openat(dirfd, "../../../outside/outside_sentinel.txt") -> CAUGHT!
    let rel_escape_trace = format!(
        "2001 openat(5<{}>, \"../../../outside/outside_sentinel.txt\", O_RDONLY) = 6\n",
        canon_sub.display()
    );
    let rel_ev = analyze_strace_reads(&rel_escape_trace, &export_dir, &allowlist, "strace 6.8");
    assert!(rel_ev.undeclared_reads_detected());
    assert!(!rel_ev.is_os_verified());
    assert!(
        rel_ev
            .undeclared_paths()
            .contains(&canon_sentinel.to_string_lossy().into_owned()),
        "relative dirfd escape must resolve to canonical sentinel, got: {:?}",
        rel_ev.undeclared_paths()
    );

    // 3. Planted openat2 + newfstatat + direct sibling open -> ALL CAUGHT!
    let mixed_escape = format!(
        "[pid 3001] openat2(5<{}>, \"../../../outside/outside_sentinel.txt\", {{flags=O_RDONLY}}, 24) = 7\n\
         3001 open(\"{}\", O_RDONLY) = 8\n",
        canon_sub.display(),
        sibling_file.display()
    );
    let mixed_ev = analyze_strace_reads(&mixed_escape, &export_dir, &allowlist, "strace 6.8");
    assert!(mixed_ev.undeclared_reads_detected());
    assert!(
        mixed_ev
            .undeclared_paths()
            .contains(&canon_sentinel.to_string_lossy().into_owned())
    );
    assert!(
        mixed_ev
            .undeclared_paths()
            .contains(&canon_sibling.to_string_lossy().into_owned())
    );

    // 4. Planted symlink escape inside export_dir pointing outside -> CAUGHT via canonicalize!
    #[cfg(unix)]
    {
        let _ = escape_link;
        let symlink_trace =
            "4001 openat(AT_FDCWD, \"escape_link/outside_sentinel.txt\", O_RDONLY) = 9\n";
        let sym_ev = analyze_strace_reads(symlink_trace, &export_dir, &allowlist, "strace 6.8");
        assert!(sym_ev.undeclared_reads_detected());
        assert!(
            sym_ev
                .undeclared_paths()
                .contains(&canon_sentinel.to_string_lossy().into_owned()),
            "symlink escape must resolve outside allowlist, got: {:?}",
            sym_ev.undeclared_paths()
        );
    }

    // Resolving an allowed path looks up each directory above it. That is no read, but listing one of them is, and so
    // is looking up a file that no allowed path leads through.
    let above = resolve_path(scratch.path());
    let lookups = format!(
        "5001 newfstatat(AT_FDCWD, \"{0}\", {{st_mode=S_IFDIR}}, AT_SYMLINK_NOFOLLOW) = 0\n\
         5001 readlink(\"{0}\", 0x7ffd, 1023) = -1 EINVAL (Invalid argument)\n",
        above.display()
    );
    let verdict = |trace: &str| analyze_strace_reads(trace, &export_dir, &allowlist, "strace 6.8");
    assert!(
        verdict(&lookups).is_os_verified(),
        "{:?}",
        verdict(&lookups)
    );
    for (call, path) in [
        (
            "openat(AT_FDCWD, \"PATH\", O_RDONLY|O_DIRECTORY) = 3",
            &above,
        ),
        (
            "statx(AT_FDCWD, \"PATH\", 0, STATX_ALL, 0x7ffd) = 0",
            &canon_sentinel,
        ),
    ] {
        let path = path.to_string_lossy().into_owned();
        let trace = format!("{lookups}5001 {}\n", call.replace("PATH", &path));
        assert_eq!(verdict(&trace).undeclared_paths(), [path], "{trace}");
    }

    // A program search tries every `PATH` directory. In one the build user may not enter, each probe is refused with
    // EACCES: nothing is opened or run, so it is no read (BD-603.04: a worker's PATH named root's ~/.cargo/bin and
    // ~/.local/bin, and the honest lane failed on eight such probes). The same file opened or run is a read.
    let tool = outside_dir.join("bin/git");
    let tool_text = tool.to_string_lossy().into_owned();
    let refused = format!(
        "{lookups}6001 execve(\"{tool_text}\", [\"git\", \"rev-parse\"], 0x7ffd /* 12 vars */) = -1 EACCES (Permission denied)\n\
         6001 newfstatat(AT_FDCWD, \"{tool_text}\", 0x7ffd, 0) = -1 EACCES (Permission denied)\n\
         6001 openat(AT_FDCWD, \"{tool_text}\", O_RDONLY|O_CLOEXEC) = -1 EACCES (Permission denied)\n"
    );
    assert!(
        verdict(&refused).is_os_verified(),
        "{:?}",
        verdict(&refused)
    );
    let tool_read = resolve_path(&tool).to_string_lossy().into_owned();
    for granted in [
        format!("6001 execve(\"{tool_text}\", [\"git\"], 0x7ffd /* 12 vars */) = 0\n"),
        format!("6001 openat(AT_FDCWD, \"{tool_text}\", O_RDONLY|O_CLOEXEC) = 3\n"),
    ] {
        let trace = format!("{lookups}{granted}");
        assert_eq!(
            verdict(&trace).undeclared_paths(),
            std::slice::from_ref(&tool_read),
            "{trace}"
        );
    }

    // 5. Receipt verification rejects mismatched bool/evidence and refuses CleanExportUnobserved
    //    for strong-principal hard-containment credit (§46.6).
    let (bare, work, base) = make_authority_and_work(scratch.path());
    let _ = bare;
    let policy = QualificationPolicy::default_cooperative("installed-authority-v1");
    let (rec, _) = qualify_candidate_with(
        &QualifyConfig {
            repo_root: work.clone(),
            candidate_commit: base.clone(),
            base_commit: base.clone(),
            out_dir: scratch.path().join("run_check"),
            policy: policy.clone(),
            deps_closure: BTreeMap::new(),
            fixtures: BTreeMap::new(),
            work_out_dir_override: None,
            strong_attestation: None,
        },
        ok_runner,
    )
    .unwrap();

    let mut tampered = rec.clone();
    tampered.containment_evidence = rel_ev;
    tampered.undeclared_reads_detected = false;
    assert_eq!(
        verify_qualification_receipt(&tampered, &policy, false, None)
            .unwrap_err()
            .rule,
        "dsr/containment-evidence-mismatch"
    );

    let mut strong_policy = policy.clone();
    strong_policy.separation_mode = SeparationMode::StrongPrincipal;
    strong_policy.strong_promotion_enabled = true;
    let att = StrongPrincipalAttestation {
        verifier_principal: "uid:1001(verifier)".to_owned(),
        candidate_principal: "uid:1002(candidate)".to_owned(),
        principal_test_digest: b3::digest(b"bd-608-os-principal"),
    };
    let mut unobserved_rec = rec;
    unobserved_rec.separation_mode = SeparationMode::StrongPrincipal;
    unobserved_rec.policy_digest = strong_policy.canonical_digest();
    unobserved_rec.containment_evidence = ContainmentEvidence::CleanExportUnobserved {
        host_os: "macos".to_owned(),
        reason: "no Linux strace".to_owned(),
    };
    assert_eq!(
        verify_qualification_receipt(&unobserved_rec, &strong_policy, true, Some(&att))
            .unwrap_err()
            .rule,
        "dsr/containment-unobserved"
    );
}

/// A receipt lists the controls its run enforced. It used to copy the policy's list, so any control a policy named was
/// reported as executed.
#[test]
fn bd_603_14_a_control_the_runner_does_not_implement_is_not_reported_as_executed() {
    if scratch_git::ran_in_child() {
        return;
    }
    let scratch = Scratch::new("controls");
    let (_bare, work, base) = make_authority_and_work(scratch.path());
    let qualify = |tag: &str, policy: &QualificationPolicy| {
        qualify_candidate_with(
            &QualifyConfig {
                repo_root: work.clone(),
                candidate_commit: base.clone(),
                base_commit: base.clone(),
                out_dir: scratch.path().join(tag),
                policy: policy.clone(),
                deps_closure: BTreeMap::new(),
                fixtures: BTreeMap::new(),
                work_out_dir_override: None,
                strong_attestation: None,
            },
            ok_runner,
        )
        .unwrap()
        .0
    };
    let policy = QualificationPolicy::default_cooperative("installed-authority-v1");
    let honest = qualify("default", &policy);
    assert_eq!(honest.controls_executed, policy.required_controls);
    verify_qualification_receipt(&honest, &policy, false, None).expect("the default controls are enforced");

    let mut wants_more = policy.clone();
    wants_more.required_controls.push("network-off".to_owned());
    let mut unlocked = policy;
    unlocked.commands = vec!["cargo test".to_owned()];
    for (tag, policy, missing) in [("more", wants_more, "network-off"), ("unlocked", unlocked, "locked-cargo")] {
        let receipt = qualify(tag, &policy);
        assert!(!receipt.controls_executed.iter().any(|c| c == missing), "{tag}: {receipt:?}");
        let refusal = verify_qualification_receipt(&receipt, &policy, false, None).unwrap_err();
        assert_eq!(refusal.rule, "dsr/mandatory-control-missing", "{tag}: {refusal:?}");
    }
}

/// BD-603.14: "no undeclared read" counts only when the whole run was seen, and the calls strace splits, annotates
/// or that execute a program are read like any other.
#[test]
fn bd_603_14_a_missing_or_truncated_trace_earns_no_containment_credit() {
    let scratch = Scratch::new("strace_complete");
    let export_dir = scratch.path().join("export");
    let outside_dir = scratch.path().join("outside");
    let out_dir = scratch.path().join("out_dir");
    for dir in [&export_dir, &outside_dir, &out_dir] {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::write(export_dir.join("in.rs"), "1").unwrap();
    std::fs::write(outside_dir.join("secret"), "2").unwrap();
    let allowlist = TraceAllowlist::for_clean_export(&export_dir, &out_dir, &[]);
    let judge = |trace: std::io::Result<String>| evidence_from_trace(trace, &export_dir, &allowlist, "strace 6.8");
    let secret = resolve_path(&outside_dir.join("secret"));
    let (secret, outside) = (secret.display(), resolve_path(&outside_dir));
    let outside = outside.display();

    let whole = "10 openat(AT_FDCWD, \"in.rs\", O_RDONLY) = 3\n11 openat(AT_FDCWD, \"in.rs\", O_RDONLY) = 3\n\
                 11 +++ exited with 0 +++\n10 +++ exited with 0 +++\n";
    assert!(judge(Ok(whole.to_owned())).is_os_verified());

    let unread = judge(Err(std::io::Error::other("no space left on device")));
    let cut = whole.strip_suffix("10 +++ exited with 0 +++\n").unwrap();
    for (name, evidence) in [
        ("unreadable", unread),
        ("empty", judge(Ok(String::new()))),
        ("cut after one process ended", judge(Ok(cut.to_owned()))),
        ("cut before any ended", judge(Ok("10 openat(AT_FDCWD, \"in.rs\", O_RDONLY) = 3\n".to_owned()))),
    ] {
        assert!(!evidence.is_os_verified(), "{name}: {evidence:?}");
        assert!(matches!(evidence, ContainmentEvidence::CleanExportUnobserved { .. }), "{name}: {evidence:?}");
    }

    // What an incomplete trace does show still convicts, and so does each of these in a complete one.
    for (name, calls) in [
        ("incomplete", format!("10 openat(AT_FDCWD, \"{secret}\", O_RDONLY) = 3\n")),
        ("executed program", format!("10 execve(\"{secret}\", [\"secret\"], 0x7ffd /* 9 vars */) = 0\n")),
        ("statx", format!("10 statx(AT_FDCWD, \"{secret}\", 0, STATX_ALL, {{stx_mask=STATX_ALL}}) = 0\n")),
        ("annotated cwd", format!("10 newfstatat(AT_FDCWD<{outside}>, \"secret\", {{st_mode=S_IFREG}}, 0) = 0\n")),
        (
            "split call",
            format!(
                "10 openat(AT_FDCWD, \"{secret}\", O_RDONLY <unfinished ...>\n\
                 11 openat(AT_FDCWD, \"in.rs\", O_RDONLY) = 3\n10 <... openat resumed>) = 4\n"
            ),
        ),
        ("never resumed", format!("10 openat(AT_FDCWD, \"{secret}\", O_RDONLY <unfinished ...>\n")),
    ] {
        let ending = if name == "incomplete" { "" } else { "11 +++ exited with 0 +++\n10 +++ killed by SIGKILL +++\n" };
        let evidence = judge(Ok(format!("{calls}{ending}")));
        assert_eq!(evidence.undeclared_paths(), [secret.to_string()], "{name}: {evidence:?}");
    }

    // A probe for a file that does not exist reads nothing, even when strace splits the call.
    let probe = "10 openat(AT_FDCWD, \"/nonexistent/Cargo.toml\", O_RDONLY <unfinished ...>\n\
                 11 +++ exited with 0 +++\n10 <... openat resumed>) = -1 ENOENT (No such file or directory)\n\
                 10 +++ exited with 0 +++\n";
    assert!(judge(Ok(probe.to_owned())).is_os_verified());
}

/// BD-603.14 (live Linux `strace -f -y` integration arm): runs `run_command_with_containment`
/// on a planted command reading an outside sentinel vs a clean command reading only inside the
/// clean export. On Linux workers with `strace`, proves real `OsTracedLinux` catches the planted
/// escape and passes the clean run; on hosts without `strace`, proves honest `CleanExportUnobserved`.
#[test]
fn bd_603_14_live_containment_runner_catches_outside_read_and_passes_clean() {
    if scratch_git::ran_in_child() {
        return;
    }
    let scratch = Scratch::new("live_strace");
    let (_bare, work, base) = make_authority_and_work(scratch.path());
    let outside_sentinel = scratch.path().join("outside_sentinel.txt");
    std::fs::write(&outside_sentinel, "FORBIDDEN-OUTSIDE-READ\n").unwrap();
    let canon_sentinel = resolve_path(&outside_sentinel);

    let policy = QualificationPolicy::default_cooperative("installed-authority-v1");
    let cat_bin = if Path::new("/bin/cat").is_file() {
        "/bin/cat"
    } else {
        "/usr/bin/cat"
    };

    // 1. Clean command reading ONLY `src/lib.rs` inside the exported worktree (direct binary,
    //    bypassing any user PATH shell wrappers so TraceAllowlist stays strictly untainted).
    let (clean_rec, _) = qualify_candidate_with(
        &QualifyConfig {
            repo_root: work.clone(),
            candidate_commit: base.clone(),
            base_commit: base.clone(),
            out_dir: scratch.path().join("run_clean_live"),
            policy: policy.clone(),
            deps_closure: BTreeMap::new(),
            fixtures: BTreeMap::new(),
            work_out_dir_override: None,
            strong_attestation: None,
        },
        |export_dir, out_dir, _cmd| {
            run_command_with_containment(export_dir, out_dir, cat_bin, &["src/lib.rs"], &[])
        },
    )
    .unwrap();
    assert!(clean_rec.qualified, "clean export read must qualify: {clean_rec:?}");
    assert_eq!(
        QualificationReceipt::from_json(&clean_rec.to_json()).unwrap(),
        clean_rec
    );

    // 2. Planted escape command reading `outside_sentinel` outside export_dir and out_dir.
    let sentinel_str = outside_sentinel.to_string_lossy().into_owned();
    let (escape_rec, _) = qualify_candidate_with(
        &QualifyConfig {
            repo_root: work.clone(),
            candidate_commit: base.clone(),
            base_commit: base.clone(),
            out_dir: scratch.path().join("run_escape_live"),
            policy: policy.clone(),
            deps_closure: BTreeMap::new(),
            fixtures: BTreeMap::new(),
            work_out_dir_override: None,
            strong_attestation: None,
        },
        |export_dir, out_dir, _cmd| {
            run_command_with_containment(export_dir, out_dir, cat_bin, &[&sentinel_str], &[])
        },
    )
    .unwrap();

    let has_linux_strace = cfg!(target_os = "linux")
        && Command::new("strace")
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success());

    if has_linux_strace {
        assert!(
            clean_rec.containment_evidence.is_os_verified(),
            "Linux with strace MUST emit OsTracedLinux with zero undeclared reads: {:?}",
            clean_rec.containment_evidence
        );
        assert!(
            !escape_rec.qualified && escape_rec.undeclared_reads_detected,
            "Linux strace MUST fail qualification on planted outside read: {escape_rec:?}"
        );
        assert!(
            escape_rec
                .containment_evidence
                .undeclared_paths()
                .contains(&canon_sentinel.to_string_lossy().into_owned()),
            "undeclared_paths must cite canonical sentinel `{}`, got {:?}",
            canon_sentinel.display(),
            escape_rec.containment_evidence.undeclared_paths()
        );
        assert_eq!(
            verify_qualification_receipt(&escape_rec, &policy, false, None)
                .unwrap_err()
                .rule,
            "dsr/undeclared-read-detected"
        );
    } else {
        assert!(
            matches!(
                clean_rec.containment_evidence,
                ContainmentEvidence::CleanExportUnobserved { .. }
            ),
            "non-strace host MUST honestly emit CleanExportUnobserved, never fake OsTracedLinux"
        );
        assert!(!clean_rec.containment_evidence.is_os_verified());
    }
}

/// BD-603.14 (ADR-124 `DirectMainMirrorCas` arms): proves atomic `main` + `master` +
/// `refs/fchem/qualified/main` promotion in a non-bare scratch repo and planted refusals for
/// pre-diverged `main != master`, detached HEAD, dirty worktree, linked worktree, and stale base.
#[test]
fn bd_603_14_direct_main_mirror_cas_honest_and_planted_rejections() {
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let scratch = Scratch::new("direct_mirror");
    let target = scratch.path().join("target_checkout");
    let producer = scratch.path().join("producer");
    std::fs::create_dir_all(&target).unwrap();

    // Initialize non-bare target repo on `main` with identical `master` mirror.
    git_in(&target, &["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(target.join("src")).unwrap();
    std::fs::write(target.join("Cargo.lock"), "# lock v1\nversion = 4\n").unwrap();
    std::fs::write(target.join("src/lib.rs"), "pub fn answer() -> u32 { 42 }\n").unwrap();
    git_in(&target, &["add", "."]);
    git_in(&target, &["commit", "-q", "-m", "base"]);
    let base = git_in(&target, &["rev-parse", "HEAD"]);
    git_in(&target, &["branch", "master", &base]);

    // Build a descendant candidate commit in a separate clone and fetch it into `refs/candidates/c1`
    // so `target`'s `main` and `master` remain at `base`.
    git_in(
        scratch.path(),
        &["clone", "-q", target.to_str().unwrap(), producer.to_str().unwrap()],
    );
    std::fs::write(producer.join("src/lib.rs"), "pub fn answer() -> u32 { 77 }\n").unwrap();
    git_in(&producer, &["add", "src/lib.rs"]);
    git_in(&producer, &["commit", "-q", "-m", "candidate-77"]);
    let cand = git_in(&producer, &["rev-parse", "HEAD"]);
    git_in(
        &target,
        &[
            "fetch",
            "-q",
            producer.to_str().unwrap(),
            &format!("{cand}:refs/candidates/c1"),
        ],
    );

    let policy = QualificationPolicy::default_cooperative("installed-authority-v1");
    let run_dir = scratch.path().join("run_direct_c1");
    let (_qual_rec, qual_path) = qualify_candidate_with(
        &QualifyConfig {
            repo_root: target.clone(),
            candidate_commit: cand.clone(),
            base_commit: base.clone(),
            out_dir: run_dir,
            policy: policy.clone(),
            deps_closure: BTreeMap::new(),
            fixtures: BTreeMap::new(),
            work_out_dir_override: None,
            strong_attestation: None,
        },
        ok_runner,
    )
    .unwrap();

    let base_cfg = IntegrateConfig {
        bare_repo: target.clone(),
        target_mode: IntegrationTargetMode::DirectMainMirrorCas,
        candidate_commit: cand.clone(),
        expected_base: base.clone(),
        branch: "main".to_owned(),
        receipt_path: qual_path.clone(),
        dsr_receipt_path: None,
        policy: policy.clone(),
        check_only: false,
        require_strong_principal: false,
        strong_attestation: None,
        fixtures: BTreeMap::new(),
    };

    // Planted (1): Pre-diverged `main != master` refuses leaving BOTH refs untouched.
    git_in(&target, &["update-ref", "refs/heads/master", &cand]);
    assert_eq!(
        integrate_candidate(&base_cfg).unwrap_err().rule,
        "dsr/mirror-diverged"
    );
    assert_eq!(git_in(&target, &["rev-parse", "refs/heads/main"]), base);
    assert_eq!(git_in(&target, &["rev-parse", "refs/heads/master"]), cand);
    git_in(&target, &["update-ref", "refs/heads/master", &base]);

    // Planted (2): Detached HEAD refuses cleanly.
    git_in(&target, &["checkout", "-q", "--detach", &base]);
    assert_eq!(
        integrate_candidate(&base_cfg).unwrap_err().rule,
        "dsr/detached-head"
    );
    assert_eq!(git_in(&target, &["rev-parse", "refs/heads/main"]), base);
    assert_eq!(git_in(&target, &["rev-parse", "refs/heads/master"]), base);
    git_in(&target, &["checkout", "-q", "main"]);

    // Planted (3): Dirty working tree refuses cleanly without touching refs or dirty file.
    let dirty_path = target.join("dirty_untracked.txt");
    std::fs::write(&dirty_path, "do not overwrite\n").unwrap();
    assert_eq!(
        integrate_candidate(&base_cfg).unwrap_err().rule,
        "dsr/dirty-checkout"
    );
    assert_eq!(git_in(&target, &["rev-parse", "refs/heads/main"]), base);
    assert_eq!(git_in(&target, &["rev-parse", "refs/heads/master"]), base);
    assert_eq!(
        std::fs::read_to_string(&dirty_path).unwrap(),
        "do not overwrite\n"
    );
    std::fs::rename(&dirty_path, scratch.path().join("preserved_dirty.txt")).unwrap();

    // Planted (4): Refuse even a detached second checkout. No linked checkout is created.
    let single = git_in(&target, &["worktree", "list", "--porcelain"]);
    check_direct_worktree_list(&target, &single).unwrap();
    for kind in [
        "detached",
        "branch refs/heads/other",
        "detached\nlocked maintenance",
    ] {
        let linked = format!("{single}\n\nworktree /example/linked\nHEAD {base}\n{kind}\n");
        assert_eq!(
            check_direct_worktree_list(&target, &linked)
                .unwrap_err()
                .rule,
            "dsr/worktrees-forbidden"
        );
    }
    assert_eq!(
        check_direct_worktree_list(&target, "").unwrap_err().rule,
        "dsr/worktrees-forbidden"
    );
    let record = record_linked_checkout(&target.join(".git"), &base);
    assert_eq!(
        integrate_candidate(&base_cfg).unwrap_err().rule,
        "dsr/worktrees-forbidden"
    );
    std::fs::rename(&record, scratch.path().join("record_of_direct")).unwrap();
    assert_eq!(git_in(&target, &["rev-parse", "refs/heads/main"]), base);

    // Planted (5): Stale expected_base (competing commit advanced main+master) refuses cleanly!
    let mut cfg_stale = base_cfg.clone();
    cfg_stale.expected_base = "1".repeat(40);
    assert_eq!(
        integrate_candidate(&cfg_stale).unwrap_err().rule,
        "dsr/cas-base-changed"
    );
    assert_eq!(git_in(&target, &["rev-parse", "refs/heads/main"]), base);
    assert_eq!(git_in(&target, &["rev-parse", "refs/heads/master"]), base);

    // Honest `--check` via CLI (`xtask::run_cli`) passes without advancing refs.
    let (mut cli_out, mut cli_err) = (Vec::new(), Vec::new());
    let code = xtask::run_cli(
        [
            "integrate",
            cand.as_str(),
            "--repo",
            target.to_str().unwrap(),
            "--mode",
            "direct-main-mirror",
            "--receipt",
            qual_path.to_str().unwrap(),
            "--expected-base",
            base.as_str(),
            "--authority-id",
            "installed-authority-v1",
            "--check",
            "--json",
        ],
        &mut cli_out,
        &mut cli_err,
    );
    assert_eq!(
        code,
        0,
        "CLI direct-main-mirror --check failed: {}",
        String::from_utf8_lossy(&cli_err)
    );
    let cli_json = String::from_utf8_lossy(&cli_out);
    assert!(cli_json.contains("\"target_mode\":\"direct-main-mirror\""));
    assert!(cli_json.contains("\"mirror_ref\":\"refs/heads/master\""));
    assert_eq!(git_in(&target, &["rev-parse", "refs/heads/main"]), base);

    // Honest `DirectMainMirrorCas` promotion advances `main`, `master`, `refs/fchem/qualified/main`,
    // and synchronizes the clean working tree to `cand`!
    let promoted = integrate_candidate(&base_cfg).expect("honest direct-main-mirror promotion passes");
    assert_eq!(promoted.target_mode, IntegrationTargetMode::DirectMainMirrorCas);
    assert_eq!(promoted.mirror_ref.as_deref(), Some("refs/heads/master"));
    assert_eq!(promoted.new_head, cand);
    assert_eq!(git_in(&target, &["rev-parse", "refs/heads/main"]), cand);
    assert_eq!(git_in(&target, &["rev-parse", "refs/heads/master"]), cand);
    assert_eq!(git_in(&target, &["rev-parse", "refs/fchem/qualified/main"]), cand);
    assert_eq!(
        std::fs::read_to_string(target.join("src/lib.rs")).unwrap(),
        "pub fn answer() -> u32 { 77 }\n"
    );
    assert!(
        git_in(&target, &["status", "--porcelain"]).is_empty(),
        "working tree must remain clean after read-tree fast-forward"
    );

    // Planted (6): Competing advance after promotion -> reusing old `expected_base` refuses cleanly!
    assert_eq!(
        integrate_candidate(&base_cfg).unwrap_err().rule,
        "dsr/cas-base-changed"
    );

    let log_line = RunLine::check("BD-603.14", "g-sub-103/direct-main-mirror-cas", started)
        .input("base", b3::digest(base.as_bytes()))
        .input("promoted", b3::digest(cand.as_bytes()))
        .outcome("PASS")
        .render()
        .expect("valid §56.0 log");
    assert!(log_line.contains("\"bead\":\"BD-603.14\""));
}

/// A clean checkout of `main` with its `master` mirror, and one qualified candidate it can fast-forward to.
struct Direct {
    scratch: Scratch,
    target: PathBuf,
    base: String,
    candidate: String,
    receipt: QualificationReceipt,
    config: IntegrateConfig,
}

impl Direct {
    fn new(tag: &str, seed: impl Fn(&Path), change: impl Fn(&Path)) -> Self {
        let scratch = Scratch::new(tag);
        let target = scratch.path().join("checkout");
        let producer = scratch.path().join("producer");
        std::fs::create_dir_all(target.join("src")).unwrap();
        git_in(&target, &["init", "-q", "-b", "main"]);
        std::fs::write(target.join("Cargo.lock"), "# lock v1\nversion = 4\n").unwrap();
        std::fs::write(target.join("src/lib.rs"), "pub fn answer() -> u32 { 42 }\n").unwrap();
        seed(&target);
        git_in(&target, &["add", "."]);
        git_in(&target, &["commit", "-q", "-m", "base"]);
        let base = git_in(&target, &["rev-parse", "HEAD"]);
        git_in(&target, &["branch", "master"]);

        git_in(scratch.path(), &["clone", "-q", target.to_str().unwrap(), producer.to_str().unwrap()]);
        std::fs::write(producer.join("src/lib.rs"), "pub fn answer() -> u32 { 77 }\n").unwrap();
        change(&producer);
        git_in(&producer, &["add", "-A", "-f", "."]);
        git_in(&producer, &["commit", "-q", "-m", "candidate"]);
        let candidate = git_in(&producer, &["rev-parse", "HEAD"]);
        let refspec = format!("{candidate}:refs/candidates/c1");
        git_in(&target, &["fetch", "-q", producer.to_str().unwrap(), &refspec]);

        let policy = QualificationPolicy::default_cooperative("installed-authority-v1");
        let (receipt, receipt_path) = qualify_candidate_with(
            &QualifyConfig {
                repo_root: producer,
                candidate_commit: candidate.clone(),
                base_commit: base.clone(),
                out_dir: scratch.path().join("run"),
                policy: policy.clone(),
                deps_closure: BTreeMap::new(),
                fixtures: BTreeMap::new(),
                work_out_dir_override: None,
                strong_attestation: None,
            },
            ok_runner,
        )
        .unwrap();
        let config = IntegrateConfig {
            bare_repo: target.clone(),
            target_mode: IntegrationTargetMode::DirectMainMirrorCas,
            candidate_commit: candidate.clone(),
            expected_base: base.clone(),
            branch: "main".to_owned(),
            receipt_path,
            dsr_receipt_path: None,
            policy,
            check_only: false,
            require_strong_principal: false,
            strong_attestation: None,
            fixtures: BTreeMap::new(),
        };
        Self { scratch, target, base, candidate, receipt, config }
    }

    /// Everything a refusal must leave alone: each ref, HEAD, and what `git status` says.
    fn state(&self) -> [String; 3] {
        [&["for-each-ref"][..], &["symbolic-ref", "HEAD"], &["status", "--porcelain"]]
            .map(|args| git_in(&self.target, args))
    }

    /// The refusal of `config`, after checking that it changed nothing.
    fn refusal(&self, config: &IntegrateConfig) -> xtask::dsr::DsrError {
        let before = self.state();
        let refused = integrate_candidate(config).unwrap_err();
        assert_eq!(self.state(), before, "a refusal changed the checkout: {refused}");
        refused
    }
}

/// The digest under which an installed policy names this test program, which holds the verifier here.
fn running_verifier() -> String {
    b3::digest(&std::fs::read(std::env::current_exe().unwrap()).unwrap())
}

/// The §56.0 line of one arm.
fn print_line(bead: &str, stage: &str, started: Instant, direct: &Direct) {
    let line = RunLine::check(bead, stage, started)
        .input("base", b3::digest(direct.base.as_bytes()))
        .input("candidate", b3::digest(direct.candidate.as_bytes()))
        .outcome("PASS")
        .render()
        .expect("valid §56.0 log");
    println!("{line}");
}

/// BD-603.11: `git read-tree -u` overwrites an ignored file without a word, and it fails while another Git process
/// holds the index lock. Both used to be met after `main` and `master` had moved.
#[test]
fn bd_603_11_a_checkout_that_cannot_follow_refuses_before_any_ref_moves() {
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let write = |dir: &Path, name: &str, text: &str| {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    let direct = Direct::new(
        "cannot_follow",
        |dir| {
            write(dir, ".gitignore", "evidence/\nblob\n*.cfg\n");
            write(dir, "kept/tracked.txt", "tracked\n");
        },
        |dir| {
            write(dir, "evidence/x.txt", "candidate\n");
            write(dir, "blob/inner.txt", "candidate\n");
            std::fs::remove_dir_all(dir.join("kept")).unwrap();
            write(dir, "kept", "a file now\n");
        },
    );
    // A file where the candidate needs a directory, the same path, and a file inside a directory that becomes a file.
    let planted = ["blob", "evidence/x.txt", "kept/local.cfg"];
    for name in planted.iter().chain(&["evidence/other.txt"]) {
        write(&direct.target, name, "only copy\n");
    }
    assert_eq!(git_in(&direct.target, &["status", "--porcelain"]), "", "Git calls this checkout clean");
    for (i, name) in planted.iter().enumerate() {
        for check_only in [true, false] {
            let refused = direct.refusal(&IntegrateConfig { check_only, ..direct.config.clone() });
            assert_eq!(refused.rule, "dsr/ignored-file-in-the-way", "{refused}");
            assert!(refused.detail.ends_with(&format!(": {}", planted[i..].join(", "))), "{refused}");
        }
        let file = direct.target.join(name);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "only copy\n");
        std::fs::rename(file, direct.scratch.path().join(format!("aside-{i}"))).unwrap();
    }

    let mut other_git = Command::new("git")
        .arg("-C")
        .arg(&direct.target)
        .args(["update-index", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let lock = direct.target.join(".git/index.lock");
    while !lock.exists() {
        assert!(started.elapsed().as_secs() < 60, "the other Git process never took the index lock");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let refused = direct.refusal(&direct.config);
    assert_eq!(refused.rule, "dsr/checkout-cannot-follow", "{refused}");
    assert!(refused.detail.contains("index.lock"), "{refused}");
    drop(other_git.stdin.take());
    assert!(other_git.wait().unwrap().success());

    // Nothing in the way: the refs and the files move together, and the ignored file no path needs is left alone.
    integrate_candidate(&direct.config).expect("the checkout can follow");
    for name in ["refs/heads/main", "refs/heads/master", "refs/fchem/qualified/main"] {
        assert_eq!(git_in(&direct.target, &["rev-parse", name]), direct.candidate, "{name}");
    }
    assert_eq!(git_in(&direct.target, &["status", "--porcelain"]), "");
    for (name, text) in [
        ("kept", "a file now\n"),
        ("blob/inner.txt", "candidate\n"),
        ("evidence/x.txt", "candidate\n"),
        ("evidence/other.txt", "only copy\n"),
    ] {
        assert_eq!(std::fs::read_to_string(direct.target.join(name)).unwrap(), text, "{name}");
    }
    print_line("BD-603.11", "g-sub-103/checkout-cannot-follow", started, &direct);
}

/// §47.6 rule 6: no candidate code runs at integration privilege. With `core.hooksPath` set to a tracked directory
/// (§47.6 rule 4), the hook Git runs once the checkout is updated is the candidate's.
#[cfg(unix)]
#[test]
fn bd_603_11_a_candidate_hook_does_not_run_during_the_promotion() {
    use std::os::unix::fs::PermissionsExt;
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let markers = Scratch::new("hook_marker");
    let marker = markers.path().join("ran");
    let direct = Direct::new("hook", |_| {}, |dir| {
        let hook = dir.join(".githooks/post-index-change");
        std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
        std::fs::write(&hook, format!("#!/bin/sh\necho ran >> '{}'\n", marker.display())).unwrap();
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    });
    git_in(&direct.target, &["config", "core.hooksPath", ".githooks"]);
    integrate_candidate(&direct.config).expect("honest promotion");
    assert!(!marker.exists(), "the candidate's hook ran during the promotion");
    // The planted hook is live: an ordinary `git add` in the same checkout runs it.
    std::fs::write(direct.target.join("src/lib.rs"), "pub fn answer() -> u32 { 78 }\n").unwrap();
    git_in(&direct.target, &["add", "src/lib.rs"]);
    assert!(marker.exists(), "the planted hook never runs, so this test would prove nothing");
    print_line("BD-603.11", "g-sub-103/candidate-hook", started, &direct);
}

/// BD-603.11: which repository each flag accepts, and what a receipt must show before `main` may move.
#[test]
fn bd_603_11_mode_policy_and_evidence_table() {
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let direct = Direct::new("table", |_| {}, |_| {});
    let bare = direct.scratch.path().join("authority.git");
    git_in(
        direct.scratch.path(),
        &["clone", "-q", "--mirror", direct.target.to_str().unwrap(), bare.to_str().unwrap()],
    );
    let receipt_path = direct.config.receipt_path.to_str().unwrap();
    let cli = |flag: &str, repo: &Path, extra: &[&str]| {
        let mut args = vec!["integrate", direct.candidate.as_str(), flag, repo.to_str().unwrap()];
        args.extend(["--receipt", receipt_path, "--authority-id", "installed-authority-v1", "--check", "--json"]);
        args.extend(extra);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = xtask::run_cli(args, &mut out, &mut err);
        (code, String::from_utf8([out, err].concat()).unwrap())
    };
    let before = direct.state();
    // The flag picks the mode for its kind of repository (ADR-124 or §47.6), and the wrong kind is refused either way.
    let rows: [(&str, &Path, &[&str], i32, &str); 8] = [
        ("--repo", &direct.target, &[], 0, "\"target_mode\":\"direct-main-mirror\""),
        ("--bare-repo", &bare, &[], 0, "\"target_mode\":\"protected-bare\""),
        ("--repo", &bare, &[], 1, "dsr/bare-target-not-allowed-in-direct-mode"),
        ("--bare-repo", &direct.target, &[], 1, "dsr/non-bare-target"),
        ("--repo", &direct.target, &["--mode", "protected-bare"], 1, "dsr/non-bare-target"),
        ("--repo", &direct.target, &["--mode", "worktree"], 2, "dsr/invalid-target-mode"),
        ("--repo", &direct.target, &["--authority-id", "someone-else"], 1, "dsr/untrusted-writer"),
        ("--repo", &direct.target, &["--require-strong-principal"], 1, "dsr/strong-principal-unverified"),
    ];
    for (flag, repo, extra, code, says) in rows {
        let (got, text) = cli(flag, repo, extra);
        assert_eq!(got, code, "{flag} {extra:?}: {text}");
        assert!(text.contains(says), "{flag} {extra:?}: {text}");
    }

    // A receipt whose list of controls is complete still fails on what the run recorded.
    type Edit = fn(&mut QualificationReceipt);
    let edits: [(&str, Edit); 6] = [
        ("dsr/stale-cache-out-dir", |r| r.out_dir_fresh = false),
        ("dsr/dirty-snapshot-refused", |r| r.dirty_after = true),
        ("dsr/no-commands-executed", |r| r.commands.clear()),
        ("dsr/commands-mismatch", |r| r.commands[0].command = "cargo xtask help".to_owned()),
        ("dsr/mutable-source-detected", |r| r.source_mutated_during_build = true),
        ("dsr/toolchain-mismatch", |r| r.toolchain = "stable".to_owned()),
    ];
    let path = direct.config.receipt_path.with_file_name("edited.json");
    let edited = IntegrateConfig { receipt_path: path.clone(), ..direct.config.clone() };
    for (rule, edit) in edits {
        let mut receipt = direct.receipt.clone();
        edit(&mut receipt);
        assert_eq!(receipt.controls_executed, direct.config.policy.required_controls);
        std::fs::write(&path, receipt.to_json()).unwrap();
        assert_eq!(direct.refusal(&edited).rule, rule);
    }

    // Read evidence: absent, it is refused; honestly unobserved, the outcome says so and strong promotion is refused.
    let without = direct.receipt.to_json().replace("\"containment_evidence\"", "\"evidence\"");
    std::fs::write(&path, without).unwrap();
    let refused = direct.refusal(&edited);
    assert!(refused.rule == "dsr/receipt-parse" && refused.detail.contains("containment_evidence"), "{refused}");
    let mut unobserved = direct.receipt.clone();
    unobserved.containment_evidence = ContainmentEvidence::CleanExportUnobserved {
        host_os: "macos".to_owned(),
        reason: "no read trace on this host".to_owned(),
    };
    std::fs::write(&path, unobserved.to_json()).unwrap();
    for (config, observed) in [(&direct.config, true), (&edited, false)] {
        let checked = integrate_candidate(&IntegrateConfig { check_only: true, ..config.clone() }).unwrap();
        assert_eq!(checked.reads_observed, observed);
        assert!(checked.to_json_line().contains(&format!("\"reads_observed\":{observed}")));
    }
    let mut strong = direct.config.policy.clone();
    strong.separation_mode = SeparationMode::StrongPrincipal;
    strong.strong_promotion_enabled = true;
    unobserved.policy_digest = strong.canonical_digest();
    let attestation = StrongPrincipalAttestation {
        verifier_principal: "uid:1001".to_owned(),
        candidate_principal: "uid:1002".to_owned(),
        principal_test_digest: b3::digest(b"fixture"),
    };
    let refused = verify_qualification_receipt(&unobserved, &strong, true, Some(&attestation)).unwrap_err();
    assert_eq!(refused.rule, "dsr/containment-unobserved");

    // An unknown policy, a changed trust root and a moved base each void the approval.
    let policy = |edit: fn(&mut QualificationPolicy)| {
        let mut policy = direct.config.policy.clone();
        edit(&mut policy);
        direct.refusal(&IntegrateConfig { policy, ..direct.config.clone() }).rule
    };
    assert_eq!(policy(|p| p.schema = "fchem.dsr.policy.v2".to_owned()), "dsr/invalid-policy-schema");
    assert_eq!(policy(|p| p.policy_version = 2), "dsr/policy-digest-mismatch");
    let unknown = direct.config.policy.to_canonical_toml().replace("\"cooperative\"", "\"trusted\"");
    assert_eq!(QualificationPolicy::parse_toml(&unknown).unwrap_err().rule, "dsr/invalid-separation-mode");
    let moved = IntegrateConfig { expected_base: direct.candidate.clone(), ..direct.config.clone() };
    assert_eq!(direct.refusal(&moved).rule, "dsr/cas-base-changed");

    // The receipt is for one set of inputs. A sibling commit with another input cannot use it.
    git_in(&direct.target, &["checkout", "-q", "--detach"]);
    std::fs::write(direct.target.join("src/lib.rs"), "pub fn answer() -> u32 { 78 }\n").unwrap();
    git_in(&direct.target, &["commit", "-q", "-a", "-m", "sibling"]);
    let sibling = git_in(&direct.target, &["rev-parse", "HEAD"]);
    git_in(&direct.target, &["checkout", "-q", "main"]);
    let replay = IntegrateConfig { candidate_commit: sibling, ..direct.config.clone() };
    assert_eq!(direct.refusal(&replay).rule, "dsr/stale-receipt");
    assert_eq!(direct.state(), before, "a row of the table moved a ref");
    assert_eq!(git_in(&bare, &["rev-parse", "refs/heads/main"]), direct.base);
    print_line("BD-603.11", "g-sub-103/mode-policy-evidence", started, &direct);
}

impl Direct {
    /// A second qualified candidate for the same base, with another answer in `src/lib.rs`.
    fn sibling(&self) -> IntegrateConfig {
        let producer = self.scratch.path().join("producer");
        git_in(&producer, &["checkout", "-q", "--detach", &self.base]);
        std::fs::write(producer.join("src/lib.rs"), "pub fn answer() -> u32 { 78 }\n").unwrap();
        git_in(&producer, &["commit", "-q", "-a", "-m", "sibling"]);
        let candidate = git_in(&producer, &["rev-parse", "HEAD"]);
        let refspec = format!("{candidate}:refs/candidates/c2");
        git_in(&self.target, &["fetch", "-q", producer.to_str().unwrap(), &refspec]);
        let (_, receipt_path) = qualify_candidate_with(
            &QualifyConfig {
                repo_root: producer,
                candidate_commit: candidate.clone(),
                base_commit: self.base.clone(),
                out_dir: self.scratch.path().join("run2"),
                policy: self.config.policy.clone(),
                deps_closure: BTreeMap::new(),
                fixtures: BTreeMap::new(),
                work_out_dir_override: None,
                strong_attestation: None,
            },
            ok_runner,
        )
        .unwrap();
        IntegrateConfig { candidate_commit: candidate, receipt_path, ..self.config.clone() }
    }

    /// `main`, its mirror and the qualified ref all name `commit`, and the files are that commit's.
    fn assert_whole_at(&self, commit: &str, when: &str) {
        for name in ["refs/heads/main", "refs/heads/master", "refs/fchem/qualified/main"] {
            assert_eq!(git_in(&self.target, &["rev-parse", name]), commit, "{when}: {name}");
        }
        assert_eq!(git_in(&self.target, &["status", "--porcelain"]), "", "{when}: files");
    }
}

/// The stand-in for `cargo xtask ci --lane merge` in the test below. It passes only with everything the real lane reads,
/// and only while the export, the Git directory and the pinned clone refuse a write.
const LANE_STAND_IN: &str = r#"
use std::{env, fs, process::Command};

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().unwrap();
    out.status.success().then(|| String::from_utf8(out.stdout).unwrap().trim().to_owned())
}

fn main() {
    let var = |name: &str| env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
    let (rev, base, out) = (var("FCHEM_GIT_REV"), var("FCHEM_MERGE_BASE"), var("FCHEM_CI_OUT_ROOT"));
    assert!(!cfg!(from_the_caller), "the caller's compiler flags reached the lane");
    assert!(env::var_os("FCHEM_STRAY").is_none(), "the caller's variables reached the lane");
    // Some machines add their host to the name: `nightly-2026-08-31-x86_64-unknown-linux-gnu` is the same toolchain.
    let toolchain = var("RUSTUP_TOOLCHAIN");
    let host = toolchain.strip_prefix("nightly-2026-08-31").unwrap_or("another one");
    assert!(host.is_empty() || host.starts_with(&format!("-{}-", env::consts::ARCH)), "the toolchain is {toolchain}");
    assert_eq!(git(&["rev-parse", "HEAD"]), Some(rev.clone()), "HEAD is not the candidate");
    assert!(git(&["merge-base", "--is-ancestor", &base, &rev]).is_some(), "no history back to the base");
    assert!(git(&["diff", "--quiet", "HEAD"]).is_some(), "the files are not the candidate's");
    let identity = ["-c", "user.name=lane", "-c", "user.email=lane@example.invalid"];
    let commit = [&identity[..], &["commit", "--allow-empty", "-m", "from the lane"]].concat();
    assert_eq!(git(&commit), None, "the lane could commit");
    let clone = fs::canonicalize(".deps/frankensim").expect("the pinned clone is absent");
    assert!(clone.starts_with(env::current_dir().unwrap().canonicalize().unwrap()), "the clone is a link");
    for path in ["new.txt", ".deps/frankensim/new.txt"] {
        assert!(fs::write(path, "x").is_err(), "the lane could write {path}");
    }
    fs::create_dir_all(format!("{out}/ledger/ci")).unwrap();
    fs::write(format!("{out}/ledger/ci/merge.jsonl"), "{}\n").expect("the lane cannot write its log");
    fs::read(format!("{out}/web/out/index.html")).expect("the site is absent");
    let top = git(&["-C", &out, "rev-parse", "--show-toplevel"]).expect("no work tree");
    assert_eq!(fs::canonicalize(top).unwrap(), fs::canonicalize(".").unwrap(), "any directory is the work tree");
    let temporary = env::temp_dir().join("lane-stand-in.txt");
    fs::write(&temporary, "x").and_then(|()| fs::read(&temporary)).expect("no temporary directory");
}
"#;

/// BD-603.04 and BD-603.11: the command that qualifies the tip of `main` where it is, with the real runner, and the
/// promotion of the commit that files its receipt. Every other test here replaces the runner, so none noticed that the
/// lane had no history, no pinned clones, no site and nowhere to write its log.
#[test]
fn bd_603_04_the_command_gives_the_lane_its_inputs_and_the_receipt_commit_is_promoted() {
    if scratch_git::ran_in_child() {
        return;
    }
    // Cargo merges the config of every parent directory, and the read trace reports each one. A worker's temporary
    // directory is inside the checkout, which has such a config, so the test runs again in the system's.
    let below_a_config = |dir: &Path| {
        dir.ancestors()
            .any(|d| d.join(".cargo/config.toml").is_file())
    };
    if below_a_config(&std::env::temp_dir()) {
        assert!(
            !below_a_config(Path::new("/tmp")),
            "no temporary directory is free of Cargo configs"
        );
        scratch_git::rerun(|cmd| {
            cmd.env("TMPDIR", "/tmp");
        });
        return;
    }
    // Worker jobs name Cargo's build directory relative to the workspace. The qualified command must not inherit that,
    // because its workspace is the read-only export.
    // Nor may it take over what else the caller's environment holds.
    if std::env::var_os("FCHEM_STRAY").is_none() {
        scratch_git::rerun(|cmd| {
            cmd.env("CARGO_BUILD_BUILD_DIR", "{workspace-root}/target")
                .env("RUSTFLAGS", "--cfg from_the_caller")
                .env("FCHEM_STRAY", "1");
        });
        return;
    }
    let started = Instant::now();
    let scratch = Scratch::new("real_runner");
    let target = scratch.path().join("checkout");
    let clone = target.join(".deps/frankensim");
    std::fs::create_dir_all(&clone).unwrap();
    git_in(&clone, &["init", "-q", "-b", "main"]);
    std::fs::write(clone.join("Cargo.toml"), "[workspace]\n").unwrap();
    git_in(&clone, &["add", "."]);
    git_in(&clone, &["commit", "-q", "-m", "pinned"]);
    let pinned = git_in(&clone, &["rev-parse", "HEAD"]);

    git_in(&target, &["init", "-q", "-b", "main"]);
    for (path, text) in [
        (
            "Cargo.toml",
            "[package]\nname = \"xtask\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[workspace]\n"
                .to_owned(),
        ),
        (
            "Cargo.lock",
            "version = 4\n\n[[package]]\nname = \"xtask\"\nversion = \"0.0.0\"\n".to_owned(),
        ),
        (
            ".cargo/config.toml",
            "[alias]\nxtask = \"run --quiet --package xtask --locked --\"\n".to_owned(),
        ),
        (".gitignore", "/.deps/\n/target/\n".to_owned()),
        ("upstream.lock", format!("frankensim_rev\t{pinned}\n")),
        ("src/main.rs", LANE_STAND_IN.to_owned()),
    ] {
        let path = target.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    git_in(&target, &["add", "."]);
    git_in(&target, &["commit", "-q", "-m", "merged earlier"]);
    let base = git_in(&target, &["rev-parse", "HEAD"]);
    std::fs::write(target.join("note.txt"), "the change to qualify\n").unwrap();
    git_in(&target, &["add", "."]);
    git_in(&target, &["commit", "-q", "-m", "tip"]);
    git_in(&target, &["branch", "master"]);
    let tip = git_in(&target, &["rev-parse", "HEAD"]);
    let site = scratch.path().join("site");
    std::fs::create_dir(&site).unwrap();
    std::fs::write(site.join("index.html"), "<main></main>\n").unwrap();

    let state =
        || [&["for-each-ref"][..], &["status", "--porcelain"]].map(|args| git_in(&target, args));
    let before = state();
    let qualify = |run: &str, more: &[&str]| {
        let dir = scratch.path().join(run);
        let mut args = vec![
            "dsr-qualify",
            &tip,
            "--repo",
            target.to_str().unwrap(),
            "--out-dir",
            dir.to_str().unwrap(),
        ];
        args.extend(more);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = xtask::run_cli(args, &mut out, &mut err);
        assert_eq!(state(), before, "{run} changed the checkout");
        (
            code,
            dir,
            String::from_utf8_lossy(&[out, err].concat()).into_owned(),
        )
    };
    let read = |dir: &Path| {
        let receipt = std::fs::read_to_string(dir.join("qualification.json")).unwrap();
        let log = std::fs::read(dir.join("qualification-1.log")).unwrap();
        (QualificationReceipt::from_json(&receipt).unwrap(), log)
    };
    let site_arg = site.to_str().unwrap();

    let (code, honest, said) = qualify("honest", &["--base", &base, "--site", site_arg]);
    let (receipt, log) = read(&honest);
    let log = String::from_utf8_lossy(&log).into_owned();
    assert_eq!(
        code,
        0,
        "{said}\n{log}\nundeclared: {:?}",
        receipt.containment_evidence.undeclared_paths()
    );
    assert_eq!(receipt.deps_closure.get("frankensim"), Some(&pinned));
    assert!(receipt.deps_closure["web/out"].starts_with("b3:"));
    let lane_log = std::fs::read_to_string(honest.join("ledger/ci/merge.jsonl"));
    assert_eq!(lane_log.unwrap(), "{}\n", "the lane's log was not kept");

    // Without the site the lane fails, and the log the receipt names says why.
    let (code, dir, _) = qualify("no_site", &["--base", &base]);
    let (receipt, log) = read(&dir);
    assert!(code == 1 && !receipt.qualified);
    assert_eq!(receipt.commands[0].log_sha256, sha256_hex(&log));
    assert!(String::from_utf8_lossy(&log).contains("the site is absent"));

    // The default base is `main`, which is the candidate here.
    let (code, _, said) = qualify("no_base", &["--site", site_arg]);
    assert!(
        code == 2 && said.contains("pass `--base`"),
        "{code}: {said}"
    );

    // The commit that files the receipt is promoted. One that also changes a source file is not.
    let policy = QualificationPolicy::default_cooperative("fchem-installed-authority-v1");
    let producer = scratch.path().join("producer");
    git_in(
        scratch.path(),
        &[
            "clone",
            "-q",
            target.to_str().unwrap(),
            producer.to_str().unwrap(),
        ],
    );
    std::fs::create_dir_all(producer.join("docs/delivery/dsr")).unwrap();
    std::fs::copy(
        honest.join("qualification.json"),
        producer.join("docs/delivery/dsr/qualification.json"),
    )
    .unwrap();
    for (name, note) in [
        ("with_code", "changed again\n"),
        ("receipt_only", "the change to qualify\n"),
    ] {
        std::fs::write(producer.join("note.txt"), note).unwrap();
        git_in(&producer, &["add", "."]);
        git_in(&producer, &["commit", "-q", "-m", name]);
        let candidate = git_in(&producer, &["rev-parse", "HEAD"]);
        git_in(
            &target,
            &[
                "fetch",
                "-q",
                producer.to_str().unwrap(),
                &format!("{candidate}:refs/candidates/{name}"),
            ],
        );
        let promoted = integrate_candidate(&IntegrateConfig {
            bare_repo: target.clone(),
            target_mode: IntegrationTargetMode::DirectMainMirrorCas,
            candidate_commit: candidate.clone(),
            expected_base: tip.clone(),
            branch: "main".to_owned(),
            receipt_path: honest.join("qualification.json"),
            dsr_receipt_path: None,
            policy: policy.clone(),
            check_only: false,
            require_strong_principal: false,
            strong_attestation: None,
            fixtures: BTreeMap::new(),
        });
        let refs = ["main", "master", "refs/fchem/qualified/main"].map(|r| {
            let out = Command::new("git")
                .arg("-C")
                .arg(&target)
                .args(["rev-parse", "-q", "--verify", r])
                .output()
                .unwrap();
            String::from_utf8(out.stdout).unwrap().trim().to_owned()
        });
        if name == "with_code" {
            assert_eq!(promoted.unwrap_err().rule, "dsr/stale-receipt");
            assert_eq!(refs, [tip.clone(), tip.clone(), String::new()]);
        } else {
            promoted.expect("the commit that files the receipt");
            assert_eq!(refs, [candidate.clone(), candidate.clone(), candidate]);
            assert_eq!(git_in(&target, &["status", "--porcelain"]), "");
        }
    }

    // A clone that is not at its pin, or not there, stops the run before anything is built.
    git_in(&clone, &["commit", "-q", "--allow-empty", "-m", "moved"]);
    let dir = scratch.path().join("moved");
    let args = [
        "dsr-qualify",
        &tip,
        "--repo",
        target.to_str().unwrap(),
        "--base",
        &base,
        "--out-dir",
        dir.to_str().unwrap(),
    ];
    for rule in ["dsr/pinned-clone-moved", "dsr/pinned-clone-missing"] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_ne!(xtask::run_cli(args, &mut out, &mut err), 0);
        let said = String::from_utf8_lossy(&[out, err].concat()).into_owned();
        assert!(said.contains(rule) && !dir.exists(), "{said}");
        if rule == "dsr/pinned-clone-moved" {
            std::fs::rename(&clone, scratch.path().join("taken_away")).unwrap();
        }
    }
    println!(
        "BD-603.04 real runner: {:.1} s",
        started.elapsed().as_secs_f64()
    );
}

/// Stands in for the candidate's `lane_job.py` below: it logs what it was asked and fails without a site.
const JOB_STAND_IN: &str = r#"
import json, pathlib, sys
asked = sys.argv[1:]
log = pathlib.Path(asked[asked.index("--dest") + 1], "ledger/ci/merge.jsonl")
log.parent.mkdir(parents=True)
log.write_text(json.dumps(asked))
sys.exit("--site" not in asked)
"#;

/// BD-603.06: the shim never builds on the owner's Mac, so the lane that DSR hosts there runs as a worker job. The
/// receipt takes the job's exit status and log, and claims no read trace.
#[test]
fn bd_603_06_a_worker_lane_decides_the_receipt_and_earns_no_containment_credit() {
    if scratch_git::ran_in_child() {
        return;
    }
    let scratch = Scratch::new("on_worker");
    let (_bare, work, base) = make_authority_and_work(scratch.path());
    let job = work.join("docs/delivery/records/lane_job.py");
    std::fs::create_dir_all(job.parent().unwrap()).unwrap();
    std::fs::write(&job, JOB_STAND_IN).unwrap();
    git_in(&work, &["add", "."]);
    git_in(&work, &["commit", "-q", "-m", "tip"]);
    let tip = git_in(&work, &["rev-parse", "HEAD"]);
    let site = scratch.path().join("site");
    std::fs::create_dir(&site).unwrap();
    std::fs::write(site.join("index.html"), "<main></main>\n").unwrap();
    let (repo, site) = (work.to_str().unwrap(), site.to_str().unwrap());

    let qualify = |run: &str, more: &[&str]| {
        let dir = scratch.path().join(run);
        let mut args = vec![
            "dsr-qualify",
            &tip,
            "--repo",
            repo,
            "--base",
            &base,
            "--on-worker",
            "--out-dir",
        ];
        args.push(dir.to_str().unwrap());
        args.extend(more);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = xtask::run_cli(args, &mut out, &mut err);
        (
            code,
            dir,
            String::from_utf8_lossy(&[out, err].concat()).into_owned(),
        )
    };
    for (run, more, passes) in [
        ("with_site", &["--site", site][..], true),
        ("without", &[], false),
    ] {
        let (code, dir, said) = qualify(run, more);
        assert_eq!(code, i32::from(!passes), "{run}: {said}");
        let receipt = std::fs::read_to_string(dir.join("qualification.json")).unwrap();
        let receipt = QualificationReceipt::from_json(&receipt).unwrap();
        assert_eq!(
            (receipt.qualified, receipt.commands[0].exit_code),
            (passes, code),
            "{run}"
        );
        assert!(
            !receipt.containment_evidence.is_os_verified(),
            "{run}: {receipt:?}"
        );
        let asked = std::fs::read_to_string(dir.join("ledger/ci/merge.jsonl"))
            .expect("the lane's log was not kept");
        for word in ["remote", &tip, "--base", &base, "--repo", repo]
            .iter()
            .chain(more)
        {
            assert!(
                asked.contains(&format!("\"{word}\"")),
                "{run}: no {word} in {asked}"
            );
        }
    }

    let mut policy = QualificationPolicy::default_cooperative("installed-authority-v1");
    policy.commands.push("cargo test --locked".to_owned());
    policy.verifier_digest = Some(running_verifier());
    let file = scratch.path().join("policy.toml");
    std::fs::write(&file, policy.to_canonical_toml()).unwrap();
    let (code, dir, said) = qualify("two_commands", &["--policy", file.to_str().unwrap()]);
    assert!(
        code == 2 && said.contains("cargo test --locked") && !dir.exists(),
        "{code}: {said}"
    );
}

/// BD-603.12: one receipt earns one promotion, whether it comes back later or from four callers at once.
#[test]
fn bd_603_12_one_receipt_is_accepted_once() {
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let direct = Direct::new("replay", |_| {}, |_| {});
    integrate_candidate(&direct.config).expect("the first use");
    assert_eq!(direct.refusal(&direct.config).rule, "dsr/cas-base-changed");
    // `xtask integrate` takes the current tip as the default base, so a repeated command arrives like this.
    let again = IntegrateConfig { expected_base: direct.candidate.clone(), ..direct.config.clone() };
    for check_only in [true, false] {
        let refused = direct.refusal(&IntegrateConfig { check_only, ..again.clone() });
        assert_eq!(refused.rule, "dsr/already-integrated");
    }
    print_line("BD-603.12", "g-sub-103/receipt-replayed", started, &direct);

    for round in 0..6 {
        let direct = Direct::new("replay_race", |_| {}, |_| {});
        let results = race(&[&direct.config; 4]);
        let accepted = results.iter().filter(|r| r.is_ok()).count();
        assert_eq!(accepted, 1, "round {round}: {results:?}");
        direct.assert_whole_at(&direct.candidate, &format!("round {round}"));
    }
    print_line("BD-603.12", "g-sub-103/receipt-raced", started, &direct);
}

/// Every configuration promoted at the same moment, each from its own thread.
fn race(configs: &[&IntegrateConfig]) -> Vec<Result<(), xtask::dsr::DsrError>> {
    let gate = std::sync::Barrier::new(configs.len());
    std::thread::scope(|s| {
        let threads: Vec<_> = configs
            .iter()
            .map(|&config| {
                let gate = &gate;
                s.spawn(move || {
                    gate.wait();
                    integrate_candidate(config).map(|_| ())
                })
            })
            .collect();
        threads.into_iter().map(|t| t.join().unwrap()).collect()
    })
}

/// BD-603.12: two qualified candidates for one base, promoted at the same moment. One wins whole, one is refused.
#[test]
fn bd_603_12_a_competing_advance_leaves_one_whole_winner() {
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let mut last = None;
    for round in 0..8 {
        let direct = Direct::new("compete", |_| {}, |_| {});
        let sibling = direct.sibling();
        let results = race(&[&direct.config, &sibling]);
        let (winner, loser) = match (&results[0], &results[1]) {
            (Ok(()), Err(_)) => (&direct.candidate, &sibling),
            (Err(_), Ok(())) => (&sibling.candidate_commit, &direct.config),
            both => panic!("round {round}: {both:?}"),
        };
        direct.assert_whole_at(winner, &format!("round {round}"));
        // The loser does not descend from the new tip. Naming that tip as its base would drop the winner's commit.
        let retried = IntegrateConfig { expected_base: winner.clone(), ..loser.clone() };
        assert_eq!(direct.refusal(&retried).rule, "dsr/not-fast-forward", "round {round}");
        last = Some(direct);
    }
    print_line("BD-603.12", "g-sub-103/competing-advance", started, &last.unwrap());
}

/// BD-603.12: other Git processes take the index lock for a moment at any time; even `git status` does. A promotion
/// that meets one is refused before anything moves or finishes whole. It never moves the refs and leaves the files.
#[test]
fn bd_603_12_a_passing_index_lock_never_leaves_the_files_behind() {
    use std::sync::atomic::AtomicBool;
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let (mut whole, mut refused) = (0, 0);
    let mut last = None;
    for round in 0..12 {
        let direct = Direct::new("passing_lock", |_| {}, |_| {});
        let lock = direct.target.join(".git/index.lock");
        let done = AtomicBool::new(false);
        // Failures leave the scope as values: a panic in it would wait for the lock thread, which waits for `done`.
        let verdict: Result<u32, String> = std::thread::scope(|s| {
            s.spawn(|| {
                while !done.load(Ordering::Relaxed) {
                    // Taken the way Git takes it: created only if absent, then removed by its owner.
                    if std::fs::OpenOptions::new().write(true).create_new(true).open(&lock).is_ok() {
                        std::thread::sleep(std::time::Duration::from_millis(15));
                        let _ = std::fs::remove_file(&lock);
                    }
                    std::thread::sleep(std::time::Duration::from_millis(15));
                }
            });
            let mut refusals = 0;
            let verdict = loop {
                match integrate_candidate(&direct.config) {
                    Ok(_) => break Ok(refusals),
                    Err(e) => {
                        let main = std::fs::read_to_string(direct.target.join(".git/refs/heads/main"));
                        let unmoved = main.is_ok_and(|m| m.trim() == direct.base);
                        if e.rule != "dsr/checkout-cannot-follow" || !unmoved {
                            break Err(format!("main unmoved {unmoved}: {e}"));
                        }
                        refusals += 1;
                    }
                }
            };
            done.store(true, Ordering::Relaxed);
            verdict
        });
        refused += verdict.unwrap_or_else(|e| panic!("round {round}: {e}"));
        direct.assert_whole_at(&direct.candidate, &format!("round {round}"));
        whole += 1;
        last = Some(direct);
    }
    println!("{whole} promotions whole, {refused} refused before any ref moved");
    print_line("BD-603.12", "g-sub-103/passing-index-lock", started, &last.unwrap());
}

/// BD-603.12: the command killed at twelve moments. The refs are at the base or at the candidate, never apart, and
/// what remains is either promoted by running the command again or repaired by the command the refusal names.
#[test]
fn bd_603_12_an_interrupted_promotion_is_whole_or_repairable() {
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let refs = ["refs/heads/main", "refs/heads/master"];
    let repair = |direct: &Direct| {
        git_in(&direct.target, &["read-tree", "-u", "-m", &direct.base, &direct.candidate]);
        direct.assert_whole_at(&direct.candidate, "repaired");
    };
    let (mut before, mut after) = (0, 0);
    for step in 0..12u64 {
        let direct = Direct::new("interrupt", |_| {}, |_| {});
        let mut child = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["integrate", &direct.candidate, "--repo"])
            .arg(&direct.target)
            .arg("--receipt")
            .arg(&direct.config.receipt_path)
            .args(["--authority-id", "installed-authority-v1", "--expected-base", &direct.base])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        // The last step lets it finish.
        if step < 11 {
            std::thread::sleep(std::time::Duration::from_millis(step * 12));
            let _ = child.kill();
        }
        child.wait().unwrap();
        // A Git process it had already started ends by itself.
        std::thread::sleep(std::time::Duration::from_millis(300));
        let at = refs.map(|name| git_in(&direct.target, &["rev-parse", name]));
        assert_eq!(at[0], at[1], "step {step}: main and master are apart");
        if at[0] == direct.base {
            before += 1;
            integrate_candidate(&direct.config).unwrap_or_else(|e| panic!("step {step}: {e}"));
            direct.assert_whole_at(&direct.candidate, &format!("step {step}"));
        } else {
            after += 1;
            assert_eq!(at[0], direct.candidate, "step {step}");
            if !git_in(&direct.target, &["status", "--porcelain"]).is_empty() {
                assert_eq!(direct.refusal(&direct.config).rule, "dsr/dirty-checkout", "step {step}");
                repair(&direct);
            }
        }
    }
    assert!(before > 0 && after > 0, "{before} stopped before the refs moved, {after} after");

    // Exactly between the two moves, set up by hand: the refs have moved and the files have not.
    let direct = Direct::new("between", |_| {}, |_| {});
    for name in refs.iter().chain(&["refs/fchem/qualified/main"]) {
        git_in(&direct.target, &["update-ref", name, &direct.candidate]);
    }
    for expected_base in [&direct.base, &direct.candidate] {
        let config = IntegrateConfig { expected_base: expected_base.clone(), ..direct.config.clone() };
        assert_eq!(direct.refusal(&config).rule, "dsr/dirty-checkout");
    }
    repair(&direct);
    print_line("BD-603.12", "g-sub-103/interrupted", started, &direct);
}

#[test]
fn dsr_policy_fail_closed_outside_tree_traversal_prefixes_and_strong_upgrade() {
    if scratch_git::ran_in_child() {
        return;
    }
    let scratch = Scratch::new("policy_fail_closed");
    let policy = QualificationPolicy::default_cooperative("installed-authority-v1");

    // (1) load_outside_tree must fail closed when candidate_root cannot be canonicalized.
    let pol_path = scratch.path().join("policy.toml");
    std::fs::write(&pol_path, policy.to_canonical_toml()).unwrap();
    let missing_root = scratch.path().join("does-not-exist-candidate-root");
    assert_eq!(
        QualificationPolicy::load_outside_tree(&pol_path, Some(&missing_root))
            .expect_err("nonexistent candidate_root must fail closed")
            .rule,
        "dsr/policy-io"
    );

    // (2) is_receipt_only_path must reject traversal, dot segments, leading slashes, and backslashes.
    assert!(policy.is_receipt_only_path("docs/delivery/dsr/run1/receipt.json"));
    for unsafe_path in [
        "docs/delivery/dsr/../../../crates/fchem-admit/src/lib.rs",
        "docs/delivery/dsr/./receipt.json",
        "docs/delivery/dsr//receipt.json",
        "docs/delivery/dsr\\..\\crates\\lib.rs",
        "/docs/delivery/dsr/receipt.json",
    ] {
        assert!(
            !policy.is_receipt_only_path(unsafe_path),
            "unsafe path must not be classified as receipt-only: {unsafe_path}"
        );
    }

    // (3) validate must reject ./, padded whitespace, backslashes, formal/, and web/ prefixes.
    for bad_prefix in [
        "./",
        "docs/delivery/dsr/./",
        " docs/delivery/dsr/",
        "docs\\delivery\\dsr/",
        "formal/",
        "web/",
    ] {
        let mut bad = policy.clone();
        bad.receipt_only_prefixes = vec![bad_prefix.to_owned()];
        assert_eq!(
            bad.validate(None).unwrap_err_or_panic(bad_prefix).rule,
            "dsr/unsafe-receipt-prefix",
            "prefix `{bad_prefix}` must be rejected"
        );
    }

    // (4) verify_policy_upgrade must support strong->strong v2->v3 upgrades with valid attestation,
    // still refuse without attestation, and handle policy_version == u64::MAX without panic.
    let att = StrongPrincipalAttestation {
        verifier_principal: "uid:1001(fchem-verifier)".to_owned(),
        candidate_principal: "uid:1002(fchem-candidate)".to_owned(),
        principal_test_digest: b3::digest(b"bd-608-os-principal-pass"),
    };
    let mut pol_v2 = policy.clone();
    pol_v2.policy_version = 2;
    pol_v2.previous_policy_digest = Some(policy.canonical_digest());
    pol_v2.approved_by_previous_root = true;
    pol_v2.separation_mode = SeparationMode::StrongPrincipal;
    pol_v2.strong_promotion_enabled = true;
    verify_policy_upgrade(&policy, &pol_v2, Some(&att)).expect("v1->v2 strong upgrade");

    let mut pol_v3 = pol_v2.clone();
    pol_v3.policy_version = 3;
    pol_v3.previous_policy_digest = Some(pol_v2.canonical_digest());
    pol_v3.approved_by_previous_root = true;
    verify_policy_upgrade(&pol_v2, &pol_v3, Some(&att))
        .expect("v2->v3 strong-to-strong upgrade must succeed with attestation");
    assert_eq!(
        verify_policy_upgrade(&pol_v2, &pol_v3, None)
            .expect_err("strong-to-strong upgrade without attestation must fail")
            .rule,
        "dsr/strong-principal-unverified"
    );

    let mut pol_max = policy.clone();
    pol_max.policy_version = u64::MAX;
    assert_eq!(
        verify_policy_upgrade(&pol_max, &pol_max, None)
            .expect_err("u64::MAX upgrade must return typed error without overflow")
            .rule,
        "dsr/upgrade-version-invalid"
    );
}

trait UnwrapErrMsg<E> {
    fn unwrap_err_or_panic(self, ctx: &str) -> E;
}

impl<T: std::fmt::Debug, E> UnwrapErrMsg<E> for Result<T, E> {
    fn unwrap_err_or_panic(self, ctx: &str) -> E {
        match self {
            Ok(v) => panic!("expected Err for `{ctx}`, got Ok({v:?})"),
            Err(e) => e,
        }
    }
}

/// BD-603.01: what counts is the policy installed outside the candidate's tree, and its successor only once the old one
/// has approved it. A receipt issued under the old policy does not serve the new one.
#[test]
fn bd_603_01_only_the_installed_policy_or_its_approved_successor_counts() {
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let direct = Direct::new("authority", |_| {}, |_| {});
    let installed = direct.scratch.path().join("authority");
    std::fs::create_dir(&installed).unwrap();
    let install = |name: &str, text: &str| {
        let path = installed.join(name);
        std::fs::write(&path, text).unwrap();
        QualificationPolicy::load_outside_tree(&path, Some(&direct.target))
    };
    let old = install("v1.toml", &direct.config.policy.to_canonical_toml()).unwrap();
    assert_eq!(old, direct.config.policy);
    assert!(!old.strong_promotion_enabled);
    let rule =
        |refused: Result<QualificationPolicy, xtask::dsr::DsrError>| refused.unwrap_err().rule;
    assert_eq!(rule(install("cut.toml", "schema = ")), "dsr/policy-parse");
    let absent = QualificationPolicy::load_outside_tree(&installed.join("none.toml"), None);
    assert_eq!(rule(absent), "dsr/policy-io");

    let changed = |policy: &QualificationPolicy, edit: fn(&mut QualificationPolicy)| {
        let mut policy = policy.clone();
        edit(&mut policy);
        policy
    };
    type Edit = fn(&mut QualificationPolicy);
    let unsound: [(&str, Edit); 6] = [
        ("dsr/invalid-authority", |p| p.authority_id = " ".to_owned()),
        ("dsr/invalid-policy-version", |p| p.policy_version = 0),
        ("dsr/incomplete-policy", |p| p.commands.clear()),
        ("dsr/invalid-verifier-digest", |p| {
            p.verifier_digest = Some("b3:0".to_owned());
        }),
        ("dsr/unsafe-receipt-prefix", |p| {
            p.receipt_only_prefixes.push("crates/".to_owned());
        }),
        ("dsr/mandatory-control-missing", |p| {
            p.required_controls.clear();
        }),
    ];
    for (rule, edit) in unsound {
        assert_eq!(changed(&old, edit).validate(None).unwrap_err().rule, rule);
    }

    let mut new = old.clone();
    new.policy_version = 2;
    new.previous_policy_digest = Some(old.canonical_digest());
    new.approved_by_previous_root = true;
    new.receipt_only_prefixes
        .push("docs/delivery/dsr2/".to_owned());
    let new = install("v2.toml", &new.to_canonical_toml()).unwrap();
    verify_policy_upgrade(&old, &new, None).expect("the approved successor");
    let refused: [(&str, Edit); 3] = [
        ("dsr/upgrade-unapproved", |p| {
            p.approved_by_previous_root = false;
        }),
        ("dsr/upgrade-missing-previous-root", |p| {
            p.previous_policy_digest = None;
        }),
        ("dsr/upgrade-version-invalid", |p| p.policy_version = 3),
    ];
    for (rule, edit) in refused {
        let upgrade = verify_policy_upgrade(&old, &changed(&new, edit), None);
        assert_eq!(upgrade.unwrap_err().rule, rule);
    }

    // The migration: the old receipt is refused under the new policy, and a run under the new one is accepted.
    let after = IntegrateConfig {
        policy: new.clone(),
        check_only: true,
        ..direct.config.clone()
    };
    assert_eq!(direct.refusal(&after).rule, "dsr/policy-digest-mismatch");
    let (_, receipt_path) =
        qualify_candidate_with(&direct.qualification("run_v2", new.clone()), ok_runner).unwrap();
    let accepted = IntegrateConfig {
        receipt_path,
        ..after
    };
    integrate_candidate(&accepted).expect("qualified again under the new policy");

    let line = RunLine::check("BD-603.01", "g-sub-103/authority", started)
        .input("installed_policy", new.canonical_digest())
        .input("previous_policy", old.canonical_digest())
        .render()
        .expect("valid §56.0 log");
    assert!(line.contains("\"policy\":null"), "{line}");
    println!("{line}");
}

/// BD-603.01, the migration of the verifier: an installed policy counts only in the hands of the binary it names. The
/// next binary's policy counts only behind the one that approved it. Both commands are asked by their command line.
#[test]
fn bd_603_01_the_next_verifier_counts_only_with_the_old_roots_approval() {
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let direct = Direct::new("verifier", |_| {}, |_| {});
    let installed = direct.scratch.path().join("authority");
    std::fs::create_dir(&installed).unwrap();
    let install = |name: &str, policy: &QualificationPolicy| {
        let path = installed.join(name);
        std::fs::write(&path, policy.to_canonical_toml()).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let nameless = direct.config.policy.clone();
    let mut old = nameless.clone();
    old.verifier_digest = Some(b3::digest(b"the binary installed before this one"));
    let mut new = old.clone();
    new.policy_version = 2;
    new.previous_policy_digest = Some(old.canonical_digest());
    new.approved_by_previous_root = true;
    new.verifier_digest = Some(running_verifier());
    let mut rushed = new.clone();
    rushed.approved_by_previous_root = false;
    let [nameless, v1, v2, rushed] = [
        ("nameless.toml", &nameless),
        ("v1.toml", &old),
        ("v2.toml", &new),
        ("rushed.toml", &rushed),
    ]
    .map(|(name, policy)| install(name, policy));

    let (_, receipt) =
        qualify_candidate_with(&direct.qualification("run_v2", new.clone()), ok_runner).unwrap();
    let producer = direct.scratch.path().join("producer");
    let commands = [
        vec![
            "dsr-qualify",
            &direct.candidate,
            "--repo",
            producer.to_str().unwrap(),
            "--base",
            &direct.base,
            "--check-only",
        ],
        vec![
            "integrate",
            &direct.candidate,
            "--repo",
            direct.target.to_str().unwrap(),
            "--expected-base",
            &direct.base,
            "--receipt",
            receipt.to_str().unwrap(),
            "--check",
        ],
    ];
    for (policies, refusal) in [
        (vec![&v1, &v2], None),
        (vec![&nameless], Some("dsr/verifier-not-installed")),
        (vec![&v1], Some("dsr/verifier-not-installed")),
        (vec![&v2], Some("dsr/upgrade-missing-previous-root")),
        (vec![&v2, &v1], Some("dsr/upgrade-missing-previous-root")),
        (vec![&v1, &rushed], Some("dsr/upgrade-unapproved")),
    ] {
        for command in &commands {
            let mut args = command.clone();
            for policy in &policies {
                args.extend(["--policy", policy.as_str()]);
            }
            let before = direct.state();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = xtask::run_cli(args, &mut out, &mut err);
            let said = String::from_utf8_lossy(&[out, err].concat()).into_owned();
            assert_eq!(
                direct.state(),
                before,
                "{} changed the checkout",
                command[0]
            );
            match refusal {
                None => assert_eq!(code, 0, "{} {policies:?}: {said}", command[0]),
                Some(rule) => assert!(
                    code == 2 && said.contains(&format!("[{rule}]")),
                    "{} {policies:?}: {code}, {said}",
                    command[0]
                ),
            }
        }
    }

    let line = RunLine::check("BD-603.01", "g-sub-103/verifier-migration", started)
        .input("installed_policy", new.canonical_digest())
        .input("previous_policy", old.canonical_digest())
        .input("verifier", running_verifier())
        .render()
        .expect("valid §56.0 log");
    println!("{line}");
}

/// BD-603.02: the lane sees the commit's own files and no others, whatever lies in the checkout, and a file changed or
/// added on either side of the export withholds the qualification.
#[test]
fn bd_603_02_the_export_is_the_commit_and_nothing_else() {
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let direct = Direct::new(
        "export",
        |target| std::fs::write(target.join(".gitignore"), "/ignored.txt\n").unwrap(),
        |_| {},
    );
    let policy = &direct.config.policy;
    let first = direct.qualification("export_honest", policy.clone());
    let checkout = first.repo_root.clone();
    std::fs::write(checkout.join("ignored.txt"), "not in the commit\n").unwrap();

    let listed = git_in(
        &checkout,
        &["ls-tree", "-r", "--name-only", &direct.candidate],
    );
    let (receipt, _) = qualify_candidate_with(&first, |export, out, command| {
        for name in listed.lines() {
            let committed = git_in(
                &checkout,
                &["show", &format!("{}:{name}", direct.candidate)],
            );
            let exported = std::fs::read_to_string(export.join(name)).unwrap();
            assert_eq!(exported.trim(), committed, "{name}");
        }
        let mut found = 0;
        let mut dirs = vec![export.to_path_buf()];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else {
                    found += 1;
                }
            }
        }
        assert_eq!(
            found,
            listed.lines().count(),
            "the export holds other files"
        );
        ok_runner(export, out, command)
    })
    .unwrap();
    assert!(receipt.qualified);

    let (receipt, _) = qualify_candidate_with(
        &direct.qualification("export_grown", policy.clone()),
        |export, out, command| {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt as _;
                let writable = std::fs::Permissions::from_mode(0o700);
                std::fs::set_permissions(export, writable).unwrap();
            }
            std::fs::write(export.join("extra.rs"), "// from the lane\n").unwrap();
            ok_runner(export, out, command)
        },
    )
    .unwrap();
    assert!(receipt.source_mutated_during_build && !receipt.qualified);

    // The commit is the same one, and the checkout it is taken from is not.
    for (name, text) in [("src/lib.rs", "// changed\n"), ("untracked.rs", "// new\n")] {
        let kept = std::fs::read(checkout.join(name)).ok();
        std::fs::write(checkout.join(name), text).unwrap();
        let config = direct.qualification("export_dirty", policy.clone());
        let refused = qualify_candidate_with(&config, ok_runner).unwrap_err();
        assert_eq!(refused.rule, "dsr/dirty-checkout", "{name}");
        assert!(!config.out_dir.exists(), "{name}");
        match kept {
            Some(bytes) => std::fs::write(checkout.join(name), bytes).unwrap(),
            None => std::fs::rename(checkout.join(name), direct.scratch.path().join(name)).unwrap(),
        }
    }

    // The receipt names the policy's toolchain, so a candidate that asks for another one gets none.
    let pin = checkout.join("rust-toolchain.toml");
    for (channel, rule) in [
        ("nightly-1999-01-01", Some("dsr/toolchain-mismatch")),
        (policy.toolchain.as_str(), None),
    ] {
        std::fs::write(&pin, format!("[toolchain]\nchannel = \"{channel}\"\n")).unwrap();
        git_in(&checkout, &["add", "."]);
        git_in(&checkout, &["commit", "-q", "-m", channel]);
        let config = QualifyConfig {
            candidate_commit: git_in(&checkout, &["rev-parse", "HEAD"]),
            ..direct.qualification(channel, policy.clone())
        };
        let refused = qualify_candidate_with(&config, ok_runner).err();
        assert_eq!(refused.as_ref().map(|e| e.rule), rule, "{refused:?}");
    }
    print_line("BD-603.02", "g-sub-103/export", started, &direct);
}

/// BD-603.03: nothing declares what another machine sends, so a run that connected to one is not hermetic. Before, the
/// read trace did not record connections, and such a run earned the credit.
#[test]
fn bd_603_03_a_connection_to_another_machine_is_an_undeclared_read() {
    let started = Instant::now();
    let scratch = Scratch::new("network");
    let allowlist = TraceAllowlist::for_clean_export(scratch.path(), scratch.path(), &[]);
    let v4 = |address: &str, result: &str| {
        format!(
            "10 connect(3<socket:[9]>, {{sa_family=AF_INET, sin_port=htons(443), \
             sin_addr=inet_addr(\"{address}\")}}, 16) = {result}\n"
        )
    };
    let v6 = |address: &str| {
        format!(
            "10 connect(3<socket:[9]>, {{sa_family=AF_INET6, sin6_port=htons(443), sin6_flowinfo=htonl(0), \
             inet_pton(AF_INET6, \"{address}\", &sin6_addr), sin6_scope_id=0}}, 28) = 0\n"
        )
    };
    let unix =
        "10 connect(3<socket:[9]>, {sa_family=AF_UNIX, sun_path=\"/run/nscd/socket\"}, 110) = 0\n";
    let split = "10 connect(3<socket:[9]>, {sa_family=AF_INET, sin_port=htons(443), \
                 sin_addr=inet_addr(\"192.0.2.1\")}, 16 <unfinished ...>\n\
                 10 <... connect resumed>) = 0\n";
    let unreachable = "-1 ENETUNREACH (Network is unreachable)";
    let cases = [
        (
            "reached",
            v4("192.0.2.1", "0"),
            Some("network:192.0.2.1:443"),
        ),
        (
            "still in progress",
            v4("192.0.2.1", "-1 EINPROGRESS (Operation now in progress)"),
            Some("network:192.0.2.1:443"),
        ),
        (
            "split call",
            split.to_owned(),
            Some("network:192.0.2.1:443"),
        ),
        (
            "version 6",
            v6("2001:db8::1"),
            Some("network:2001:db8::1:443"),
        ),
        (
            "mapped",
            v6("::ffff:192.0.2.1"),
            Some("network:192.0.2.1:443"),
        ),
        ("unreachable", v4("192.0.2.1", unreachable), None),
        ("this machine", v4("127.0.0.53", "0"), None),
        ("this machine, version 6", v6("::1"), None),
        ("this machine, mapped", v6("::ffff:127.0.0.1"), None),
        ("local socket", unix.to_owned(), None),
    ];
    for (name, call, expected) in &cases {
        let trace = format!("{call}10 +++ exited with 0 +++\n");
        let evidence = evidence_from_trace(Ok(trace), scratch.path(), &allowlist, "strace 6.8");
        let found: Vec<&str> = evidence
            .undeclared_paths()
            .iter()
            .map(String::as_str)
            .collect();
        assert_eq!(
            found,
            expected.iter().copied().collect::<Vec<_>>(),
            "{name}"
        );
        assert_eq!(evidence.is_os_verified(), expected.is_none(), "{name}");
    }
    let unread = v4("not an address", "0") + "10 +++ exited with 0 +++\n";
    let evidence = evidence_from_trace(Ok(unread), scratch.path(), &allowlist, "strace 6.8");
    assert!(evidence.undeclared_reads_detected(), "{evidence:?}");

    // The same through a real trace. Connecting a datagram socket sends nothing.
    let (export, out) = (scratch.path().join("export"), scratch.path().join("out"));
    std::fs::create_dir(&export).unwrap();
    std::fs::create_dir(&out).unwrap();
    for (host, expected) in [
        ("192.0.2.1", vec!["network:192.0.2.1:9"]),
        ("127.0.0.1", vec![]),
    ] {
        let script = format!("exec 3<>/dev/udp/{host}/9");
        let run = run_command_with_containment(&export, &out, "/bin/bash", &["-c", &script], &[])
            .unwrap();
        if let ContainmentEvidence::OsTracedLinux {
            undeclared_paths, ..
        } = &run.containment_evidence
        {
            assert_eq!(run.exit_code, 0, "{}", String::from_utf8_lossy(&run.stderr));
            assert_eq!(undeclared_paths, &expected, "{host}");
        } else {
            println!(
                "{host}: no trace on this host: {:?}",
                run.containment_evidence
            );
        }
    }

    let traces: String = cases.iter().map(|(_, call, _)| call.as_str()).collect();
    let line = RunLine::check("BD-603.03", "g-sub-103/network", started)
        .input("traces", b3::digest(traces.as_bytes()))
        .render()
        .expect("valid §56.0 log");
    println!("{line}");
}

/// BD-603.04: a receipt is believed only while each thing it binds is what this repository and the kept output show.
#[test]
fn bd_603_04_a_receipt_with_one_altered_field_is_refused() {
    if scratch_git::ran_in_child() {
        return;
    }
    let started = Instant::now();
    let ignored = |target: &Path| {
        std::fs::write(target.join(".gitignore"), "/out/\n").unwrap();
    };
    let direct = Direct::new("altered", ignored, |_| {});
    let run = direct.config.receipt_path.parent().unwrap();
    let path = run.join("edited.json");
    let edited = IntegrateConfig {
        receipt_path: path.clone(),
        check_only: true,
        ..direct.config.clone()
    };
    let other = b3::digest(b"something else");
    type Edit<'a> = &'a dyn Fn(&mut QualificationReceipt);
    let edits: [(&str, &str, Edit); 17] = [
        ("schema", "dsr/invalid-receipt-schema", &|r| {
            r.schema.push('2')
        }),
        ("commit", "dsr/qualified-commit-mismatch", &|r| {
            r.candidate_commit = r.base_commit.clone()
        }),
        ("unknown commit", "dsr/qualified-commit-mismatch", &|r| {
            r.candidate_commit = "1".repeat(40)
        }),
        ("no commit", "dsr/invalid-object-id", &|r| {
            r.candidate_commit = "main".to_owned()
        }),
        ("tree", "dsr/qualified-commit-mismatch", &|r| {
            r.candidate_tree = "1".repeat(40)
        }),
        ("lock", "dsr/locks-mismatch", &|r| {
            assert!(
                r.locks
                    .insert("Cargo.lock".to_owned(), other.clone())
                    .is_some()
            );
        }),
        ("no locks", "dsr/locks-mismatch", &|r| r.locks.clear()),
        ("clone", "dsr/stale-receipt", &|r| {
            r.deps_closure
                .insert("frankensim".to_owned(), "1".repeat(40));
        }),
        ("inputs", "dsr/stale-receipt", &|r| {
            r.execution_input_digest = other.clone()
        }),
        ("inputs' form", "dsr/invalid-input-digest", &|r| {
            r.execution_input_digest = "b3:1".to_owned()
        }),
        ("toolchain", "dsr/toolchain-mismatch", &|r| {
            r.toolchain = "stable".to_owned()
        }),
        ("features", "dsr/features-mismatch", &|r| r.features.clear()),
        ("policy", "dsr/policy-digest-mismatch", &|r| {
            r.policy_digest = other.clone()
        }),
        ("exit status", "dsr/qualification-failed", &|r| {
            r.commands[0].exit_code = 1
        }),
        ("output", "dsr/command-log-mismatch", &|r| {
            r.commands[0].log_sha256 = "0".repeat(64)
        }),
        ("trace", "dsr/invalid-containment-evidence", &|r| {
            r.containment_evidence = ContainmentEvidence::OsTracedLinux {
                tool: "strace".to_owned(),
                allowlist_b3: "none".to_owned(),
                observed_reads: Vec::new(),
                undeclared_paths: Vec::new(),
            };
        }),
        (
            "undeclared read",
            "dsr/containment-evidence-mismatch",
            &|r| r.undeclared_reads_detected = true,
        ),
    ];
    for (name, rule, edit) in &edits {
        let mut receipt = direct.receipt.clone();
        edit(&mut receipt);
        assert_ne!(receipt, direct.receipt, "{name}");
        std::fs::write(&path, receipt.to_json()).unwrap();
        assert_eq!(direct.refusal(&edited).rule, *rule, "{name}");
    }

    std::fs::write(&path, direct.receipt.to_json()).unwrap();
    integrate_candidate(&edited).expect("the receipt as it was issued");
    let fixtures = BTreeMap::from([("pads".to_owned(), other.clone())]);
    let with_fixture = IntegrateConfig {
        fixtures,
        ..edited.clone()
    };
    assert_eq!(direct.refusal(&with_fixture).rule, "dsr/stale-receipt");
    let nowhere = |name: &str| IntegrateConfig {
        receipt_path: run.join(name),
        ..edited.clone()
    };
    assert_eq!(
        direct.refusal(&nowhere("none.json")).rule,
        "dsr/missing-receipt"
    );

    // The same receipt and output inside the repository. Git ignores the folder, so the checkout stays clean.
    let inside = direct.target.join("out");
    std::fs::create_dir(&inside).unwrap();
    for name in ["edited.json", "qualification-1.log"] {
        std::fs::copy(run.join(name), inside.join(name)).unwrap();
    }
    let within = IntegrateConfig {
        receipt_path: inside.join("edited.json"),
        ..edited.clone()
    };
    assert_eq!(direct.refusal(&within).rule, "dsr/out-dir-inside-repo");

    let log = run.join("qualification-1.log");
    std::fs::write(&log, "PASS ci, said later\n").unwrap();
    assert_eq!(direct.refusal(&edited).rule, "dsr/command-log-mismatch");
    std::fs::rename(&log, run.join("moved.log")).unwrap();
    assert_eq!(direct.refusal(&edited).rule, "dsr/command-log-mismatch");
    print_line("BD-603.04", "g-sub-103/altered-receipt", started, &direct);
}

impl Direct {
    /// The candidate's qualification under `policy`, taken from the checkout that made it.
    fn qualification(&self, run: &str, policy: QualificationPolicy) -> QualifyConfig {
        QualifyConfig {
            repo_root: self.scratch.path().join("producer"),
            candidate_commit: self.candidate.clone(),
            base_commit: self.base.clone(),
            out_dir: self.scratch.path().join(run),
            policy,
            deps_closure: BTreeMap::new(),
            fixtures: BTreeMap::new(),
            work_out_dir_override: None,
            strong_attestation: None,
        }
    }
}
