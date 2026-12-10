//! BD-605.06 (G-SUB-105): pin integrity, shared-rev across workspaces/admission/probes,
//! and read-only `xtask upstream-audit` planted and honest arms.

use std::collections::{BTreeMap, BTreeSet};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::check_stack_lock::eval::{Rule, evaluate, evaluate_with_integrity};
use xtask::check_stack_lock::integrity::{
    canonical_toml_payload, hash_deps_clone_dir, hash_normal_build_inputs, load_crate_build_inputs,
};
use xtask::check_stack_lock::shared_rev::{
    discover_admission_and_active_probes, is_probe_retired, shared_rev_scope_key,
};
use xtask::check_stack_lock::{StackLockInput, WorkspaceLockInput, parse_stack_manifest};
use xtask::check_substrate::meta::SubMeta;
use xtask::upstream_audit::bead::{CandidateChange, create_qualification_bead_with};
use xtask::upstream_audit::classify::DiffClass;
use xtask::upstream_audit::diff::{PublicItemDigest, V0Digests};
use xtask::upstream_audit::fetch::{
    parse_constellation_lock, snapshot_locks, stage_constellation_siblings, verify_locks_unchanged,
};
use xtask::upstream_audit::{AuditOpts, run_audit};

struct ScratchDir(PathBuf);

impl ScratchDir {
    fn as_path(&self) -> &Path {
        self.0.as_path()
    }
}

impl std::ops::Deref for ScratchDir {
    type Target = Path;
    fn deref(&self) -> &Path {
        self.0.as_path()
    }
}

impl AsRef<Path> for ScratchDir {
    fn as_ref(&self) -> &Path {
        self.0.as_path()
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch_dir(label: &str) -> ScratchDir {
    let dir = std::env::temp_dir().join(format!("fchem_gsub105_{label}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    ScratchDir(dir)
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(["-C"])
        .arg(dir)
        .args(args)
        .env("GIT_AUTHOR_NAME", "fchem-test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_NAME", "fchem-test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
        .output()
        .expect("git spawn");
    assert!(
        out.status.success(),
        "git {:?} in {} failed: {}",
        args,
        dir.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn init_sample_repo(repo_dir: &Path, lib_body: &str) -> String {
    std::fs::create_dir_all(repo_dir.join("crates/fs-qty/src")).unwrap();
    std::fs::write(
        repo_dir.join("crates/fs-qty/Cargo.toml"),
        "[package]\nname = \"fs-qty\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde = { version = \"1\", default-features = false }\n\n[features]\ndefault = [\"z\", \"a\"]\n",
    )
    .unwrap();
    std::fs::write(repo_dir.join("crates/fs-qty/src/lib.rs"), lib_body).unwrap();
    git(repo_dir, &["init", "--quiet"]);
    git(repo_dir, &["add", "."]);
    git(repo_dir, &["commit", "--quiet", "-m", "initial"]);
    git(repo_dir, &["rev-parse", "HEAD"])
}

fn empty_meta(ws: &str) -> SubMeta {
    let raw = format!(
        r#"{{"workspace_root":"/repo","target_directory":"/repo/target","packages":[{{"id":"{ws}#0.1.0","name":"fchem-elements","version":"0.1.0","source":null,"manifest_path":"/repo/Cargo.toml","dependencies":[],"targets":[{{"name":"fchem-elements","kind":["lib"],"src_path":"/repo/src/lib.rs"}}]}}],"workspace_members":["{ws}#0.1.0"],"resolve":{{"nodes":[{{"id":"{ws}#0.1.0","deps":[]}}]}}}}"#
    );
    SubMeta::parse(&raw).unwrap()
}

fn lock_with_frankensim_and_asupersync(fsim_rev: &str, asu_rev: &str) -> Vec<u8> {
    format!(
        r#"version = 4

[[package]]
name = "fs-qty"
version = "0.1.0"
source = "git+https://github.com/Dicklesworthstone/frankensim?rev={fsim_rev}#{fsim_rev}"

[[package]]
name = "asupersync"
version = "0.7.0"
source = "git+https://github.com/Dicklesworthstone/asupersync?rev={asu_rev}#{asu_rev}"
"#
    )
    .into_bytes()
}

fn stack_toml_for(
    fsim_rev: &str,
    asu_rev: &str,
    deps_b3: Option<&str>,
    nb_b3: Option<&str>,
) -> String {
    let deps_line = deps_b3
        .map(|h| format!("deps_clone_blake3 = \"{h}\"\n"))
        .unwrap_or_default();
    let nb_line = nb_b3
        .map(|h| format!("normal_build_inputs_blake3 = \"{h}\"\n"))
        .unwrap_or_default();
    format!(
        r#"schema_version = 1
taken_on = "2026-12-03"
toolchain = "nightly-2026-08-31"

[[foundation]]
id = "FD-01"
name = "frankensim"
crates = ["fs-qty"]
posture = "consume"
tier = "A"
workspaces = ["main", "worker"]
source = "git+https://github.com/Dicklesworthstone/frankensim"
rev = "{fsim_rev}"
{deps_line}{nb_line}confined_to = ["fchem-elements"]
worker_confined_to = ["fchem-fsim-worker"]

[[foundation]]
id = "FD-16"
name = "asupersync"
crates = ["asupersync"]
posture = "consume"
tier = "runtime"
workspaces = ["main", "worker"]
source = "git+https://github.com/Dicklesworthstone/asupersync"
rev = "{asu_rev}"
confined_to = ["fchem-runtime"]
worker_confined_to = ["fchem-fsim-worker"]

[[foundation]]
id = "FD-28"
name = "asupersync"
crates = ["asupersync"]
posture = "consume"
tier = "mcp"
workspaces = ["mcp"]
source = "git+https://github.com/Dicklesworthstone/asupersync"
rev = "cccccccccccccccccccccccccccccccccccccccc"
confined_to = ["fchem-mcp"]

[production_gate]
forbidden_packages = ["tokio"]
"#
    )
}

fn write_fake_br(dir: &Path, should_fail: bool) -> (PathBuf, PathBuf) {
    let log_file = dir.join("br_calls.log");
    let script = dir.join(if should_fail { "br-fail" } else { "br-ok" });
    let body = if should_fail {
        "#!/bin/sh\necho 'simulated tracker write refused' >&2\nexit 1\n".to_owned()
    } else {
        format!(
            "#!/bin/sh\nprintf 'RUST_LOG=%s ARGS=%s\\n' \"$RUST_LOG\" \"$*\" >> \"{}\"\necho '{{\"id\":\"fc-qual-001\"}}'\n",
            log_file.display()
        )
    };
    std::fs::write(&script, body).unwrap();
    let mut perms = std::fs::metadata(&script).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&script, perms).unwrap();
    (script, log_file)
}

/// G-SUB-105(a) honest & planted: untouched `.deps/` clone passes; one-byte local edit or
/// untracked file fails `Rule::Integrity`.
#[test]
fn g_sub_105_arm_a_integrity_one_byte_edit_fails_and_untouched_passes() {
    let root = scratch_dir("arm_a");
    let clone_dir = root.join(".deps/frankensim");
    let rev = init_sample_repo(&clone_dir, "pub fn qty() -> u64 { 1 }\n");
    let asu_rev = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    let deps_b3 = hash_deps_clone_dir(&clone_dir).unwrap();
    let ci = load_crate_build_inputs("fs-qty", &clone_dir.join("crates/fs-qty")).unwrap();
    assert!(
        !canonical_toml_payload(
            &std::fs::read_to_string(clone_dir.join("crates/fs-qty/Cargo.toml")).unwrap(),
            "fs-qty"
        )
        .unwrap()
        .is_empty()
    );
    let nb_b3 = hash_normal_build_inputs(&[ci]);

    let stack_text = stack_toml_for(&rev, asu_rev, Some(&deps_b3), Some(&nb_b3));
    let lock = lock_with_frankensim_and_asupersync(&rev, asu_rev);
    let mut deps_heads = BTreeMap::new();
    deps_heads.insert("frankensim".into(), rev.clone());
    let input = StackLockInput {
        stack_text: Ok(stack_text),
        base_stack_text: None,
        bump_pr: false,
        upstream_lock: Some(format!(
            "fchem.upstream-lock.v2\nfrankensim_rev\t{rev}\nclone\tfrankensim\tb3:{deps_b3}\n"
        )),
        workspaces: vec![WorkspaceLockInput {
            name: "main".into(),
            meta: Ok(empty_meta("main")),
            lock_before: Some(lock.clone()),
            lock_after: Some(lock),
            base_lock: None,
            deps_heads,
        }],
    };

    // Honest control: untouched clone passes.
    let honest = evaluate_with_integrity(&input, Some(root.as_path()));
    assert!(
        honest.is_ok(),
        "untouched clone must pass: {:?}",
        honest.findings
    );

    // Planted 1: one-byte edit in `.deps/frankensim/crates/fs-qty/src/lib.rs` fails.
    std::fs::write(
        clone_dir.join("crates/fs-qty/src/lib.rs"),
        "pub fn qty() -> u64 { 2 }\n",
    )
    .unwrap();
    let planted_edit = evaluate_with_integrity(&input, Some(root.as_path()));
    assert!(
        planted_edit
            .findings
            .iter()
            .any(|f| f.rule == Rule::Integrity && f.detail.contains("deps_clone_blake3")),
        "one-byte edit must trip deps_clone_blake3: {:?}",
        planted_edit.findings
    );
    assert!(
        planted_edit
            .findings
            .iter()
            .any(|f| f.rule == Rule::Integrity && f.detail.contains("normal_build_inputs_blake3")),
        "one-byte edit must trip normal_build_inputs_blake3: {:?}",
        planted_edit.findings
    );
    assert!(
        planted_edit
            .findings
            .iter()
            .any(|f| f.rule == Rule::Integrity && f.detail.contains("dirty working tree")),
        "one-byte edit must trip dirty working tree: {:?}",
        planted_edit.findings
    );

    // Restore tracked file and plant an untracked file only.
    std::fs::write(
        clone_dir.join("crates/fs-qty/src/lib.rs"),
        "pub fn qty() -> u64 { 1 }\n",
    )
    .unwrap();
    std::fs::write(clone_dir.join("stray.txt"), "untracked\n").unwrap();
    let planted_untracked = evaluate_with_integrity(&input, Some(root.as_path()));
    assert!(
        planted_untracked
            .findings
            .iter()
            .any(|f| f.rule == Rule::Integrity && f.detail.contains("dirty working tree")),
        "untracked file in .deps/ must fail: {:?}",
        planted_untracked.findings
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// G-SUB-105(c) shared-rev & admission/probe locks: worker-only bump, stale `a-star-check`,
/// and stale active `probes/r002-tierb` fail; all bumped together and isolated MCP FD-28 pass.
#[test]
fn g_sub_105_arm_c_shared_rev_worker_admission_and_probe_locks() {
    let old_fsim = "1111111111111111111111111111111111111111";
    let new_fsim = "2222222222222222222222222222222222222222";
    let asu_main = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let asu_mcp = "cccccccccccccccccccccccccccccccccccccccc";

    let stack_new = stack_toml_for(new_fsim, asu_main, None, None);
    let ws = |name: &str, fsim: &str, asu: &str| WorkspaceLockInput {
        name: name.into(),
        meta: Ok(empty_meta(name)),
        lock_before: Some(lock_with_frankensim_and_asupersync(fsim, asu)),
        lock_after: Some(lock_with_frankensim_and_asupersync(fsim, asu)),
        base_lock: None,
        deps_heads: BTreeMap::new(),
    };

    // Honest: main, worker, smoke:a-star-check, probe:r002-tierb all bumped together; mcp uses FD-28.
    let honest = evaluate(&StackLockInput {
        stack_text: Ok(stack_new.clone()),
        base_stack_text: None,
        bump_pr: true,
        upstream_lock: None,
        workspaces: vec![
            ws("main", new_fsim, asu_main),
            ws("worker", new_fsim, asu_main),
            ws("smoke:a-star-check", new_fsim, asu_main),
            ws("probe:r002-tierb", new_fsim, asu_main),
            WorkspaceLockInput {
                name: "mcp".into(),
                meta: Ok(empty_meta("mcp")),
                lock_before: Some(
                    format!(
                        "version = 4\n[[package]]\nname = \"asupersync\"\nversion = \"0.6.2\"\nsource = \"git+https://github.com/Dicklesworthstone/asupersync?rev={asu_mcp}#{asu_mcp}\"\n"
                    )
                    .into_bytes(),
                ),
                lock_after: Some(
                    format!(
                        "version = 4\n[[package]]\nname = \"asupersync\"\nversion = \"0.6.2\"\nsource = \"git+https://github.com/Dicklesworthstone/asupersync?rev={asu_mcp}#{asu_mcp}\"\n"
                    )
                    .into_bytes(),
                ),
                base_lock: None,
                deps_heads: BTreeMap::new(),
            },
        ],
    });
    assert!(
        honest.is_ok(),
        "aligned workspaces + FD-28 mcp must pass: {:?}",
        honest.findings
    );

    // Planted 1: worker-only bump fails.
    let worker_drift = evaluate(&StackLockInput {
        stack_text: Ok(stack_new.clone()),
        base_stack_text: None,
        bump_pr: true,
        upstream_lock: None,
        workspaces: vec![
            ws("main", new_fsim, asu_main),
            ws("worker", old_fsim, asu_main),
        ],
    });
    assert!(
        worker_drift
            .findings
            .iter()
            .any(|f| f.rule == Rule::SharedRevDrift),
        "worker-only drift must fail: {:?}",
        worker_drift.findings
    );

    // Planted 2: stale tests/admission-smoke/a-star-check/Cargo.lock fails.
    let stale_smoke = evaluate(&StackLockInput {
        stack_text: Ok(stack_new.clone()),
        base_stack_text: None,
        bump_pr: true,
        upstream_lock: None,
        workspaces: vec![
            ws("main", new_fsim, asu_main),
            ws("smoke:a-star-check", old_fsim, asu_main),
        ],
    });
    assert!(
        stale_smoke
            .findings
            .iter()
            .any(|f| f.rule == Rule::SharedRevDrift || f.rule == Rule::LockRevMismatch),
        "stale admission-smoke lock must fail: {:?}",
        stale_smoke.findings
    );

    // Planted 3: stale active probes/r002-tierb/Cargo.lock fails.
    let stale_probe = evaluate(&StackLockInput {
        stack_text: Ok(stack_new),
        base_stack_text: None,
        bump_pr: true,
        upstream_lock: None,
        workspaces: vec![
            ws("main", new_fsim, asu_main),
            ws("probe:r002-tierb", old_fsim, asu_main),
        ],
    });
    assert!(
        stale_probe
            .findings
            .iter()
            .any(|f| f.rule == Rule::SharedRevDrift || f.rule == Rule::LockRevMismatch),
        "stale active probe lock must fail: {:?}",
        stale_probe.findings
    );

    // Probe discovery respects retirement record and refuses Unavailable-only retirement.
    let root = scratch_dir("probe_disc");
    std::fs::create_dir_all(root.join("tests/admission-smoke/a-star-check")).unwrap();
    std::fs::write(
        root.join("tests/admission-smoke/Cargo.toml"),
        "[package]\nname=\"s\"\n",
    )
    .unwrap();
    std::fs::write(
        root.join("tests/admission-smoke/a-star-check/Cargo.toml"),
        "[package]\nname=\"a\"\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("probes/r002-tierb")).unwrap();
    std::fs::write(
        root.join("probes/r002-tierb/Cargo.toml"),
        "[package]\nname=\"p\"\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("docs/delivery/probe-retirement")).unwrap();
    std::fs::write(
        root.join("docs/delivery/probe-retirement/r002-tierb.toml"),
        "retired = true\nstatus = \"Unavailable\"\n",
    )
    .unwrap();
    assert!(!is_probe_retired(&root, "r002-tierb"));
    let active_names: Vec<String> = discover_admission_and_active_probes(&root)
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    assert_eq!(
        active_names,
        vec!["probe:r002-tierb", "smoke:a-star-check", "smoke:admission"]
    );
    std::fs::write(
        root.join("docs/delivery/probe-retirement/r002-tierb.toml"),
        "retired = true\nstatus = \"archived\"\n",
    )
    .unwrap();
    assert!(is_probe_retired(&root, "r002-tierb"));
    let retired_names: Vec<String> = discover_admission_and_active_probes(&root)
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    assert_eq!(retired_names, vec!["smoke:a-star-check", "smoke:admission"]);
    let _ = std::fs::remove_dir_all(&root);
}

/// G-SUB-105(b) audit arms + 50-case seeded lock-immutability property:
/// upstream V0 public-item change triggers `br create` in scratch tracker with every lock
/// byte-identical; no change creates no bead; failing `br create` fails audit cleanly.
#[test]
fn g_sub_105_arm_b_readonly_audit_opens_bead_on_v0_change_and_keeps_locks_immutable() {
    let root = scratch_dir("arm_b");
    let upstream = root.join("upstream-frankensim");
    let pinned_rev = init_sample_repo(&upstream, "pub fn qty() -> u64 { 1 }\n");
    let asu_rev = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    let candidate_root = root.join("workspace");
    std::fs::create_dir_all(&candidate_root).unwrap();
    std::fs::write(
        candidate_root.join("franken-stack.lock"),
        stack_toml_for(&pinned_rev, asu_rev, None, None),
    )
    .unwrap();
    std::fs::write(
        candidate_root.join("Cargo.lock"),
        lock_with_frankensim_and_asupersync(&pinned_rev, asu_rev),
    )
    .unwrap();
    std::fs::write(
        candidate_root.join("upstream.lock"),
        format!("fchem.upstream-lock.v2\nfrankensim_rev\t{pinned_rev}\n"),
    )
    .unwrap();

    let mut base_digests = V0Digests::default();
    base_digests.insert(PublicItemDigest {
        crate_name: "fs-qty".into(),
        item_path: "fs_qty::qty".into(),
        kind: "function".into(),
        signature_digest: "b3:1111".into(),
    });
    let base_tsv = root.join("v0_baseline.tsv");
    std::fs::write(&base_tsv, base_digests.render_tsv()).unwrap();

    let (br_ok, br_log) = write_fake_br(&root, false);
    let scratch_clones = root.join("scratch-clones");
    let tracker = root.join("scratch-tracker");
    std::fs::create_dir_all(&tracker).unwrap();

    // Honest control: no upstream change -> no bead created, all locks byte-identical.
    let locks_before = snapshot_locks(&candidate_root);
    let mut projects = BTreeMap::new();
    projects.insert("frankensim".into(), upstream.to_string_lossy().into_owned());
    let no_change = run_audit(&AuditOpts {
        repo_root: candidate_root.clone(),
        baseline_tsv: Some(base_tsv.clone()),
        candidate_tsv: Some(base_tsv.clone()),
        projects: projects.clone(),
        scratch_root: Some(scratch_clones.clone()),
        beads_dir: Some(tracker.clone()),
        br_bin: Some(br_ok.clone()),
        ..AuditOpts::default()
    });
    assert!(no_change.is_ok(), "honest audit failed: {no_change:?}");
    assert_eq!(no_change.projects[0].created_beads.len(), 0);
    assert!(!br_log.exists(), "no bead should be created when unchanged");
    assert!(verify_locks_unchanged(&locks_before, &snapshot_locks(&candidate_root)).is_ok());

    // Planted upstream commit: V0 public-item change opens one bead in scratch tracker,
    // names crate/item/classes/both full 40-hex revs, and leaves all locks byte-identical.
    std::fs::write(
        upstream.join("crates/fs-qty/src/lib.rs"),
        "pub fn qty() -> i128 { 2 }\n",
    )
    .unwrap();
    git(&upstream, &["add", "."]);
    git(
        &upstream,
        &["commit", "--quiet", "-m", "change public return type"],
    );
    let new_rev = git(&upstream, &["rev-parse", "HEAD"]);
    assert_ne!(pinned_rev, new_rev);

    let mut cand_digests = V0Digests::default();
    cand_digests.insert(PublicItemDigest {
        crate_name: "fs-qty".into(),
        item_path: "fs_qty::qty".into(),
        kind: "function".into(),
        signature_digest: "b3:2222".into(),
    });
    let cand_tsv = root.join("v0_candidate.tsv");
    std::fs::write(&cand_tsv, cand_digests.render_tsv()).unwrap();

    let mut numerical = BTreeSet::new();
    numerical.insert("fs-qty".to_owned());
    let changed = run_audit(&AuditOpts {
        repo_root: candidate_root.clone(),
        baseline_tsv: Some(base_tsv.clone()),
        candidate_tsv: Some(cand_tsv.clone()),
        projects: projects.clone(),
        scratch_root: Some(scratch_clones.clone()),
        beads_dir: Some(tracker.clone()),
        br_bin: Some(br_ok.clone()),
        numerical_crates: numerical,
        out_report: Some(root.join("report/audit.json")),
        ..AuditOpts::default()
    });
    assert!(
        changed.is_ok(),
        "audit on upstream change failed: {changed:?}"
    );
    assert_eq!(changed.projects[0].created_beads.len(), 1);
    assert!(changed.projects[0].classes.contains(&DiffClass::Api));
    assert!(changed.projects[0].classes.contains(&DiffClass::Numerical));
    let call_log = std::fs::read_to_string(&br_log).unwrap();
    assert!(call_log.contains("RUST_LOG=error"));
    assert!(call_log.contains("--lock-timeout 60000"));
    assert!(call_log.contains("fs-qty"));
    assert!(call_log.contains("fs_qty::qty"));
    assert!(call_log.contains(&pinned_rev));
    assert!(call_log.contains(&new_rev));
    assert!(verify_locks_unchanged(&locks_before, &snapshot_locks(&candidate_root)).is_ok());

    // Failing `br create` must fail the audit naming the change (never dropped silently).
    let (br_fail, _) = write_fake_br(&root, true);
    let fail_res = create_qualification_bead_with(
        Some(&br_fail),
        &tracker,
        &CandidateChange {
            crate_name: "fs-qty".into(),
            item_path: "fs_qty::qty".into(),
            change_kind: "changed function".into(),
            classes: [DiffClass::Api].into_iter().collect(),
            pinned_rev: pinned_rev.clone(),
            observed_rev: new_rev.clone(),
        },
    );
    let err = fail_res.unwrap_err();
    assert!(
        err.contains("fs-qty") && err.contains("fs_qty::qty"),
        "failing br create must name the change: {err}"
    );

    // Seeded 50-case lock-immutability property (BD-605.03): mix of unchanged, changed,
    // and unreachable remotes leaves every lock byte-identical across all 50 cases.
    let mut seed: u64 = 0xBD60_5003;
    for case in 0..50u64 {
        seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mode = seed % 3;
        let mut p_map = BTreeMap::new();
        let cand_opt = match mode {
            0 => {
                p_map.insert("frankensim".into(), upstream.to_string_lossy().into_owned());
                Some(base_tsv.clone())
            }
            1 => {
                p_map.insert("frankensim".into(), upstream.to_string_lossy().into_owned());
                Some(cand_tsv.clone())
            }
            _ => {
                p_map.insert(
                    "frankensim".into(),
                    format!("file:///nonexistent/fchem_case_{case}.git"),
                );
                Some(base_tsv.clone())
            }
        };
        let v = run_audit(&AuditOpts {
            repo_root: candidate_root.clone(),
            baseline_tsv: Some(base_tsv.clone()),
            candidate_tsv: cand_opt,
            projects: p_map,
            scratch_root: Some(scratch_clones.clone()),
            beads_dir: Some(tracker.clone()),
            br_bin: Some(br_ok.clone()),
            ..AuditOpts::default()
        });
        assert!(
            v.lock_violations.is_empty(),
            "case {case} seed {seed}: lock mutated: {:?}",
            v.lock_violations
        );
        assert!(
            verify_locks_unchanged(&locks_before, &snapshot_locks(&candidate_root)).is_ok(),
            "case {case} seed {seed}: workspace locks changed"
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// Regression suite covering multi-pin repo audits (FD-16 + FD-28), shared multi-project V0
/// baseline scoping, lock-path refusal on `--out-report`, non-git sibling clones in `.deps/`,
/// unreachable-pin diff fail-closed, and `adapters/mcp` scope normalization.
#[test]
fn g_sub_105_hardening_regressions() {
    let root = scratch_dir("hardening");

    // 1. Non-git directory under `.deps/<sibling>` listed in `upstream.lock` must fail closed.
    let fake_sibling = root.join(".deps/frankensim");
    std::fs::create_dir_all(&fake_sibling).unwrap();
    let fake_rev = "1111111111111111111111111111111111111111";
    let asu_rev = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let lock = lock_with_frankensim_and_asupersync(fake_rev, asu_rev);
    let non_git_verdict = evaluate_with_integrity(
        &StackLockInput {
            stack_text: Ok(stack_toml_for(fake_rev, asu_rev, None, None)),
            base_stack_text: None,
            bump_pr: false,
            upstream_lock: Some(
                "fchem.upstream-lock.v2\nclone\tfrankensim\tb3:deadbeef\n".to_owned(),
            ),
            workspaces: vec![WorkspaceLockInput {
                name: "main".into(),
                meta: Ok(empty_meta("main")),
                lock_before: Some(lock.clone()),
                lock_after: Some(lock),
                base_lock: None,
                deps_heads: BTreeMap::new(),
            }],
        },
        Some(root.as_path()),
    );
    assert!(
        non_git_verdict
            .findings
            .iter()
            .any(|f| f.rule == Rule::Integrity && f.subject == "upstream.lock:frankensim"),
        "non-git .deps/ sibling dir must fail upstream.lock integrity: {:?}",
        non_git_verdict.findings
    );

    // 2. `adapters/mcp` and `mcp` produce identical `shared_rev_scope_key`.
    let m1 = parse_stack_manifest(&stack_toml_for(fake_rev, asu_rev, None, None)).unwrap();
    let m2 = parse_stack_manifest(
        &stack_toml_for(fake_rev, asu_rev, None, None)
            .replace("workspaces = [\"mcp\"]", "workspaces = [\"adapters/mcp\"]"),
    )
    .unwrap();
    assert_eq!(
        shared_rev_scope_key("mcp", "asupersync", "asupersync", &m1.rows),
        shared_rev_scope_key("adapters/mcp", "asupersync", "asupersync", &m2.rows)
    );

    // 3. Multi-project baseline TSV + multi-pin `asupersync` + `--out-report` lock-file refusal.
    let upstream_fsim = root.join("up-fsim");
    let fsim_rev = init_sample_repo(&upstream_fsim, "pub fn qty() -> u64 { 1 }\n");
    let upstream_asu = root.join("up-asu");
    let asu_rev_1 = init_sample_repo(&upstream_asu, "pub fn cx() -> u64 { 1 }\n");
    std::fs::write(
        upstream_asu.join("crates/fs-qty/src/lib.rs"),
        "pub fn cx() -> u64 { 2 }\n",
    )
    .unwrap();
    git(&upstream_asu, &["add", "."]);
    git(&upstream_asu, &["commit", "--quiet", "-m", "second pin"]);
    let asu_rev_2 = git(&upstream_asu, &["rev-parse", "HEAD"]);

    let ws_root = root.join("ws");
    std::fs::create_dir_all(&ws_root).unwrap();
    let stack_text = stack_toml_for(&fsim_rev, &asu_rev_1, None, None)
        .replace("cccccccccccccccccccccccccccccccccccccccc", &asu_rev_2);
    std::fs::write(ws_root.join("franken-stack.lock"), &stack_text).unwrap();
    std::fs::write(
        ws_root.join("Cargo.lock"),
        lock_with_frankensim_and_asupersync(&fsim_rev, &asu_rev_1),
    )
    .unwrap();

    // Shared baseline containing BOTH `fs-qty` and `asupersync`.
    let mut shared_base = V0Digests::default();
    shared_base.insert(PublicItemDigest {
        crate_name: "fs-qty".into(),
        item_path: "fs_qty::qty".into(),
        kind: "function".into(),
        signature_digest: "b3:aaaa".into(),
    });
    shared_base.insert(PublicItemDigest {
        crate_name: "asupersync".into(),
        item_path: "asupersync::Cx".into(),
        kind: "struct".into(),
        signature_digest: "b3:bbbb".into(),
    });
    let shared_base_tsv = root.join("shared_base.tsv");
    std::fs::write(&shared_base_tsv, shared_base.render_tsv()).unwrap();

    // Candidate TSV containing ONLY `fs-qty` (identical to baseline).
    let mut fsim_only = V0Digests::default();
    fsim_only.insert(PublicItemDigest {
        crate_name: "fs-qty".into(),
        item_path: "fs_qty::qty".into(),
        kind: "function".into(),
        signature_digest: "b3:aaaa".into(),
    });
    let fsim_only_tsv = root.join("fsim_only.tsv");
    std::fs::write(&fsim_only_tsv, fsim_only.render_tsv()).unwrap();

    let (br_ok, br_log) = write_fake_br(&root, false);
    let locks_before = snapshot_locks(&ws_root);

    // Auditing `frankensim` against shared multi-project baseline must NOT report `asupersync` as removed.
    let mut fsim_proj = BTreeMap::new();
    fsim_proj.insert(
        "frankensim".into(),
        upstream_fsim.to_string_lossy().into_owned(),
    );
    let scoped_verdict = run_audit(&AuditOpts {
        repo_root: ws_root.clone(),
        baseline_tsv: Some(shared_base_tsv.clone()),
        candidate_tsv: Some(fsim_only_tsv),
        projects: fsim_proj,
        scratch_root: Some(root.join("scratch-a")),
        beads_dir: Some(root.join("tracker")),
        br_bin: Some(br_ok.clone()),
        ..AuditOpts::default()
    });
    assert!(scoped_verdict.is_ok(), "{scoped_verdict:?}");
    assert!(
        scoped_verdict.projects[0].v0_diff.is_empty(),
        "unrelated project crate must not appear as removed: {:?}",
        scoped_verdict.projects[0].v0_diff
    );
    assert!(!br_log.exists());

    // Auditing `asupersync` (which has two distinct pins: FD-16 and FD-28) must produce two project
    // entries rather than silently dropping FD-28, and refusing `--out-report franken-stack.lock`
    // must leave all locks untouched.
    let mut asu_proj = BTreeMap::new();
    asu_proj.insert(
        "asupersync".into(),
        upstream_asu.to_string_lossy().into_owned(),
    );
    let multi_pin = run_audit(&AuditOpts {
        repo_root: ws_root.clone(),
        projects: asu_proj,
        scratch_root: Some(root.join("scratch-b")),
        out_report: Some(ws_root.join("franken-stack.lock")),
        br_bin: Some(br_ok),
        ..AuditOpts::default()
    });
    assert_eq!(
        multi_pin.projects.len(),
        2,
        "both distinct pinned revisions (FD-16 + FD-28) must be audited: {:?}",
        multi_pin.projects
    );
    let audited_pins: BTreeSet<String> = multi_pin
        .projects
        .iter()
        .map(|p| p.pinned_rev.clone())
        .collect();
    assert!(audited_pins.contains(&asu_rev_1));
    assert!(audited_pins.contains(&asu_rev_2));
    assert!(
        multi_pin
            .errors
            .iter()
            .any(|e| e.contains("overwriting lock file")),
        "out_report targeting franken-stack.lock must be refused: {:?}",
        multi_pin.errors
    );
    assert!(verify_locks_unchanged(&locks_before, &snapshot_locks(&ws_root)).is_ok());

    // 4. Unreachable pinned rev (rebased/shallow history) records error AND fails closed to ALL classes.
    let ws_rebased = root.join("ws-rebased");
    std::fs::create_dir_all(&ws_rebased).unwrap();
    let orphan_rev = "deadbeefdeadbeefdeadbeefdeadbeefdeadbeef";
    std::fs::write(
        ws_rebased.join("franken-stack.lock"),
        stack_toml_for(orphan_rev, &asu_rev_1, None, None),
    )
    .unwrap();
    let mut rebased_proj = BTreeMap::new();
    rebased_proj.insert(
        "frankensim".into(),
        upstream_fsim.to_string_lossy().into_owned(),
    );
    let rebased = run_audit(&AuditOpts {
        repo_root: ws_rebased,
        projects: rebased_proj,
        scratch_root: Some(root.join("scratch-c")),
        ..AuditOpts::default()
    });
    assert!(
        rebased.errors.iter().any(|e| e.contains("git diff failed")),
        "unreachable pinned rev must record git diff failure: {:?}",
        rebased.errors
    );
    assert_eq!(
        rebased.projects[0].classes,
        DiffClass::ALL.into_iter().collect::<BTreeSet<_>>(),
        "failed git diff on changed commit must fail closed to all five classes"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn g_sub_105_constellation_sibling_staging_and_v0_crate_scoping() {
    let root = scratch_dir("constellation");

    // 1. Fixture sibling repository staged strictly into `<scratch_parent>/<lib>` at exact pin.
    let sibling_origin = root.join("origin-sibling");
    let sib_rev_1 = init_sample_repo(&sibling_origin, "pub fn sib() -> u64 { 1 }\n");
    std::fs::write(
        sibling_origin.join("crates/fs-qty/src/lib.rs"),
        "pub fn sib() -> u64 { 2 }\n",
    )
    .unwrap();
    git(&sibling_origin, &["add", "."]);
    git(&sibling_origin, &["commit", "--quiet", "-m", "advance"]);

    let scratch_parent = root.join("scratch-parent");
    let scratch_fsim = scratch_parent.join("fchem-frankensim");
    std::fs::create_dir_all(&scratch_fsim).unwrap();
    std::fs::write(
        scratch_fsim.join("constellation.lock"),
        format!(
            "{{\"schema\":\"frankensim-constellation-lock-v2\",\"libraries\":[{{\"lib\":\"mock-sibling\",\"git_head\":\"{sib_rev_1}\",\"remote\":\"{}\"}}]}}",
            sibling_origin.display()
        ),
    )
    .unwrap();

    let staged = stage_constellation_siblings(&scratch_fsim).expect("stage sibling");
    assert_eq!(staged, vec!["mock-sibling".to_owned()]);
    let staged_dir = scratch_parent.join("mock-sibling");
    assert_eq!(git(&staged_dir, &["rev-parse", "HEAD"]), sib_rev_1);

    // Idempotent second call keeps exact HEAD.
    let staged_again = stage_constellation_siblings(&scratch_fsim).expect("idempotent stage");
    assert_eq!(staged_again, vec!["mock-sibling".to_owned()]);

    // 2. Planted: path traversal or `.deps` sibling names and `.deps` scratch root fail closed.
    let bad_traversal = parse_constellation_lock(&format!(
        "{{\"libraries\":[{{\"lib\":\"../escape\",\"git_head\":\"{sib_rev_1}\",\"remote\":\"https://example.invalid/x.git\"}}]}}"
    ));
    assert!(bad_traversal.is_err(), "traversal sibling name must fail");
    let bad_deps_name = parse_constellation_lock(&format!(
        "{{\"libraries\":[{{\"lib\":\".deps\",\"git_head\":\"{sib_rev_1}\",\"remote\":\"https://example.invalid/x.git\"}}]}}"
    ));
    assert!(bad_deps_name.is_err(), "`.deps` sibling name must fail");
    let deps_scratch = root.join(".deps/fchem-frankensim");
    std::fs::create_dir_all(&deps_scratch).unwrap();
    assert!(
        stage_constellation_siblings(&deps_scratch).is_err(),
        "staging inside `.deps/` must fail closed"
    );

    // 3. V0 crate scoping: a project with 0 crates in `v0_baseline.tsv` skips rustdoc cleanly
    // (no spurious v0_added items or rustdoc failures) while preserving lock immutability.
    let upstream_asu = root.join("up-asu-unbaselined");
    let asu_rev_1 = init_sample_repo(&upstream_asu, "pub fn cx() -> u64 { 1 }\n");
    std::fs::write(
        upstream_asu.join("crates/fs-qty/src/lib.rs"),
        "pub fn cx() -> u64 { 2 }\n",
    )
    .unwrap();
    git(&upstream_asu, &["add", "."]);
    git(&upstream_asu, &["commit", "--quiet", "-m", "v2"]);
    let asu_rev_2 = git(&upstream_asu, &["rev-parse", "HEAD"]);
    assert_ne!(asu_rev_1, asu_rev_2);

    let ws_root = root.join("ws-scoping");
    std::fs::create_dir_all(&ws_root).unwrap();
    let fsim_rev = "1111111111111111111111111111111111111111";
    std::fs::write(
        ws_root.join("franken-stack.lock"),
        stack_toml_for(fsim_rev, &asu_rev_1, None, None)
            .replace("cccccccccccccccccccccccccccccccccccccccc", &asu_rev_2),
    )
    .unwrap();
    std::fs::write(
        ws_root.join("Cargo.lock"),
        lock_with_frankensim_and_asupersync(fsim_rev, &asu_rev_1),
    )
    .unwrap();

    // Baseline contains ONLY `fs-qty`, NOT `asupersync`.
    let mut base_digests = V0Digests::default();
    base_digests.insert(PublicItemDigest {
        crate_name: "fs-qty".into(),
        item_path: "fs_qty::qty".into(),
        kind: "function".into(),
        signature_digest: "b3:1111".into(),
    });
    assert_eq!(base_digests.crate_names(), vec!["fs-qty".to_owned()]);
    let base_tsv = root.join("v0_fs_qty_only.tsv");
    std::fs::write(&base_tsv, base_digests.render_tsv()).unwrap();

    let locks_before = snapshot_locks(&ws_root);
    let mut asu_proj = BTreeMap::new();
    asu_proj.insert(
        "asupersync".into(),
        upstream_asu.to_string_lossy().into_owned(),
    );
    let verdict = run_audit(&AuditOpts {
        repo_root: ws_root.clone(),
        baseline_tsv: Some(base_tsv),
        projects: asu_proj,
        scratch_root: Some(root.join("scratch-unbaselined")),
        ..AuditOpts::default()
    });
    assert!(
        verdict.is_ok(),
        "unbaselined project must skip rustdoc cleanly: {:?}",
        verdict.errors
    );
    assert!(verdict.projects.iter().all(|p| p.v0_diff.is_empty()));
    assert!(verify_locks_unchanged(&locks_before, &snapshot_locks(&ws_root)).is_ok());

    let _ = std::fs::remove_dir_all(&root);
}
