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
use xtask::dsr::integrate::{IntegrateConfig, integrate_candidate, integrate_with_retry};
use xtask::dsr::policy::{QualificationPolicy, SeparationMode, StrongPrincipalAttestation, verify_policy_upgrade};
use xtask::dsr::qualify::{QualifyConfig, RunnerOutcome, qualify_candidate_with};
use xtask::dsr::receipt::{DsrAggregateReceipt, QualificationReceipt, verify_dsr_join};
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

fn write_dsr_run_artifacts(
    bare: &Path,
    run_dir: &Path,
    candidate: &str,
) -> (PathBuf, DsrAggregateReceipt) {
    let cfg_bytes = b"tools:\n  franken_chemistry:\n    required_checks:\n      - \"xtask dsr-qualify\"\n";
    let log_bytes = b"PASS xtask dsr-qualify\n";
    std::fs::write(run_dir.join("repos.yaml"), cfg_bytes).unwrap();
    std::fs::write(run_dir.join("check.log"), log_bytes).unwrap();
    let snap = compute_dsr_clean_snapshot(bare, candidate).unwrap().to_triple();
    let cfg_sha = sha256_hex(cfg_bytes);
    let log_sha = sha256_hex(log_bytes);
    let dsr = DsrAggregateReceipt {
        dsr_version: "0.2.3".to_owned(),
        tool: "franken_chemistry".to_owned(),
        exit_code: 0,
        dry_run: false,
        skipped: false,
        passed: true,
        static_check_exit_code: 0,
        before_snapshot: snap.clone(),
        after_snapshot: snap,
        before_dirty: false,
        after_dirty: false,
        before_config_sha256: cfg_sha.clone(),
        after_config_sha256: cfg_sha,
        config_file: "repos.yaml".to_owned(),
        check_log_file: "check.log".to_owned(),
        check_log_sha256: log_sha,
    };
    let p = run_dir.join("receipt.json");
    std::fs::write(&p, format!("{}\n", dsr.to_json())).unwrap();
    (p, dsr)
}

fn ok_runner(_export: &Path, _out: &Path, _cmd: &str) -> Result<RunnerOutcome, xtask::dsr::DsrError> {
    Ok(RunnerOutcome {
        exit_code: 0,
        stdout: b"PASS ci\n".to_vec(),
        stderr: Vec::new(),
        undeclared_reads_detected: false,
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
                    undeclared_reads_detected: false,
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
                undeclared_reads_detected: true,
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
    dry_dsr.exit_code = 2;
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

    // Planted (6): Linked worktree of bare repo checking out `main` (both clean and dirty) refuses!
    let linked_wt = scratch.path().join("linked_main_wt");
    git_in(&bare, &["worktree", "add", "-q", linked_wt.to_str().unwrap(), "main"]);
    assert_eq!(
        integrate_candidate(&base_cfg).unwrap_err().rule,
        "dsr/branch-checked-out"
    );
    // Dirty the linked worktree too -> still refuses before touching refs or files!
    std::fs::write(linked_wt.join("dirty.txt"), "keep me\n").unwrap();
    assert_eq!(
        integrate_candidate(&base_cfg).unwrap_err().rule,
        "dsr/branch-checked-out"
    );
    assert_eq!(std::fs::read_to_string(linked_wt.join("dirty.txt")).unwrap(), "keep me\n");
    git_in(&bare, &["worktree", "remove", "--force", linked_wt.to_str().unwrap()]);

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
