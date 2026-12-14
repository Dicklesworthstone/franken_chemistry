#![forbid(unsafe_code)]
//! BD-553.04 & BD-553.05: G-DATA-94 Portable Evidence Bundle v1 resolution arm and deterministic
//! digest-stability property (§0.6, §50.1 G-DATA-94, CGR-06).
//!
//! - Planted arm (`g_data_94_planted_head_ref_and_silent_head_substitution_fail`):
//!   (a) committed fixture `xtask/tests/fixtures/bundle/` naming literal `"HEAD"` MUST fail;
//!   (b) scratch two-commit repo where recorded commit 1 / blob 1 disagrees with `HEAD`'s blob 2
//!   while `resolved_blake3 == BLAKE3(HEAD blob 2)` MUST fail (proving `bundle-check` never
//!   silently substitutes `HEAD`);
//!   (c) tampered `raw_output_blake3` MUST fail.
//! - Honest arm (`g_data_94_honest_committed_bundle_passes_and_digests_are_stable`):
//!   evaluates committed `planning/evidence-bundle/v1/` twice consecutively, asserting both runs
//!   pass, all `Unavailable` entries are explicitly listed, and every `Resolved` entry yields
//!   identical `(resolved_blake3, raw_output_blake3)` digests across re-runs.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use xtask::bundle::check::{EntryVerdict, evaluate_bundle};
use xtask::journey::b3;
use xtask::journey::run_log::RunLine;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits directly under workspace root")
        .to_path_buf()
}

fn git_in(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .env_remove("GIT_ALTERNATE_OBJECT_DIRECTORIES")
        .env_remove("GIT_COMMON_DIR")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "fchem-test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_NAME", "fchem-test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
        .env("GIT_AUTHOR_DATE", "2026-12-05T00:00:00Z")
        .env("GIT_COMMITTER_DATE", "2026-12-05T00:00:00Z")
        .output()
        .expect("spawn git");
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

#[test]
fn g_data_94_planted_head_ref_and_silent_head_substitution_fail() {
    let started = Instant::now();
    let root = repo_root();

    // Planted (a): fixture locator naming literal "HEAD" must fail with bundle/head-ref-forbidden.
    let head_fixture = root.join("xtask/tests/fixtures/bundle");
    let raw_bytes = std::fs::read(head_fixture.join("raw/HEAD-PLANT.txt")).expect("read fixture raw");
    let raw_b3 = b3::digest(&raw_bytes);
    let rep_a = evaluate_bundle(&root, &head_fixture);
    assert!(
        !rep_a.is_ok(),
        "HEAD resolution not detected: literal HEAD fixture passed bundle-check: {rep_a}"
    );
    assert!(
        rep_a.entries.iter().any(|e| matches!(
            &e.verdict,
            EntryVerdict::Failed { rule, .. } if rule == "bundle/head-ref-forbidden"
        )),
        "expected bundle/head-ref-forbidden for literal HEAD fixture, got: {rep_a}"
    );

    // Planted (b): scratch two-commit repo where recorded ids point to commit 1 (blob A),
    // HEAD points to commit 2 (blob B), and entry's expected resolved_blake3 == BLAKE3(blob B).
    // A broken resolver that silently substitutes HEAD would pass; honest bundle-check MUST fail!
    let base = std::env::temp_dir().join(format!(
        "fchem_g_data_94_head_plant_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("bundle/entries")).unwrap();
    std::fs::create_dir_all(base.join("bundle/raw")).unwrap();

    git_in(&base, &["init", "-q", "-b", "main"]);
    std::fs::write(base.join("claim.txt"), "recorded-commit-1-value\n").unwrap();
    git_in(&base, &["add", "claim.txt"]);
    git_in(&base, &["commit", "-q", "-m", "c1"]);
    let c1 = git_in(&base, &["rev-parse", "HEAD"]);
    let t1 = git_in(&base, &["rev-parse", "HEAD^{tree}"]);
    let b1 = git_in(&base, &["rev-parse", "HEAD:claim.txt"]);

    // Advance HEAD to commit 2 with different content.
    let head_content = b"moved-head-commit-2-value\n";
    std::fs::write(base.join("claim.txt"), head_content).unwrap();
    git_in(&base, &["add", "claim.txt"]);
    git_in(&base, &["commit", "-q", "-m", "c2"]);
    let head_b3 = b3::digest(head_content);

    let raw_out = b"claimed head output\n";
    std::fs::write(base.join("bundle/raw/SILENT-HEAD.txt"), raw_out).unwrap();
    let raw_out_b3 = b3::digest(raw_out);

    let idx = format!(
        "schema = \"fchem.evidence-bundle.index.v1\"\n\
         plan_commit = \"{c1}\"\nplan_tree = \"{t1}\"\nplan_blob = \"{b1}\"\n\
         plan_blake3 = \"{head_b3}\"\nitems_count = 1\ncases_count = 0\n\n\
         [[item]]\nid = \"SILENT-HEAD\"\nkind = \"claim\"\nentry = \"entries/SILENT-HEAD.toml\"\n"
    );
    std::fs::write(base.join("bundle/INDEX.toml"), idx).unwrap();

    // Entry records c1/t1/b1, but expects HEAD's digest!
    let entry_b = format!(
        "schema = \"fchem.evidence-bundle.entry.v1\"\n\
         id = \"SILENT-HEAD\"\nkind = \"claim\"\nstatus = \"Resolved\"\n\
         disposition = \"FACT\"\nunavailable_reason = \"\"\n\
         [rights]\nrights_record = \"project-owned\"\nexcerpt_permitted = true\nquarantine_bytes_included = false\n\
         [locator]\ncommit = \"{c1}\"\ntree = \"{t1}\"\nblob = \"{b1}\"\n\
         path = \"claim.txt\"\nline_start = 1\nline_end = 1\nresolved_blake3 = \"{head_b3}\"\n\
         [output]\nraw_output_path = \"raw/SILENT-HEAD.txt\"\nraw_output_blake3 = \"{raw_out_b3}\"\n"
    );
    std::fs::write(base.join("bundle/entries/SILENT-HEAD.toml"), entry_b).unwrap();

    let rep_b = evaluate_bundle(&base, &base.join("bundle"));
    assert!(
        !rep_b.is_ok(),
        "HEAD resolution not detected: silent HEAD-digest substitution passed bundle-check: {rep_b}"
    );
    assert!(
        rep_b.entries.iter().any(|e| matches!(
            &e.verdict,
            EntryVerdict::Failed { rule, .. } if rule == "bundle/digest-mismatch"
        )),
        "expected bundle/digest-mismatch on silent HEAD substitution, got: {rep_b}"
    );

    // Planted (c): tampered raw output digest fails with bundle/raw-digest-mismatch.
    let c1_b3 = b3::digest(b"recorded-commit-1-value\n");
    let entry_c = format!(
        "schema = \"fchem.evidence-bundle.entry.v1\"\n\
         id = \"SILENT-HEAD\"\nkind = \"claim\"\nstatus = \"Resolved\"\n\
         disposition = \"FACT\"\nunavailable_reason = \"\"\n\
         [rights]\nrights_record = \"project-owned\"\nexcerpt_permitted = true\nquarantine_bytes_included = false\n\
         [locator]\ncommit = \"{c1}\"\ntree = \"{t1}\"\nblob = \"{b1}\"\n\
         path = \"claim.txt\"\nline_start = 1\nline_end = 1\nresolved_blake3 = \"{c1_b3}\"\n\
         [output]\nraw_output_path = \"raw/SILENT-HEAD.txt\"\nraw_output_blake3 = \"b3:{}\"\n",
        "0".repeat(64)
    );
    std::fs::write(base.join("bundle/entries/SILENT-HEAD.toml"), entry_c).unwrap();
    let rep_c = evaluate_bundle(&base, &base.join("bundle"));
    assert!(!rep_c.is_ok(), "corrupted raw_output_blake3 must fail");
    assert!(
        rep_c.entries.iter().any(|e| matches!(
            &e.verdict,
            EntryVerdict::Failed { rule, .. } if rule == "bundle/raw-digest-mismatch"
        )),
        "expected bundle/raw-digest-mismatch, got: {rep_c}"
    );

    let log_line = RunLine::check("BD-553.05", "g-data-94/resolution/planted", started)
        .input("head_fixture_raw", raw_b3)
        .input("silent_head_digest", head_b3)
        .outcome("PASS")
        .render()
        .expect("valid §56.0 log line");
    assert!(log_line.contains("\"bead\":\"BD-553.05\""));

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn g_data_94_honest_committed_bundle_passes_and_digests_are_stable() {
    let started = Instant::now();
    let root = repo_root();
    let bundle_dir = root.join("planning/evidence-bundle/v1");

    // 1. Self-contained honest control in a scratch two-commit git repo (always runs on every
    //    host including .git-less rch workers): verifies recorded-id resolution (ignoring HEAD
    //    and dirty worktree), authorized git-bundle resolution, Unavailable reporting, CLI JSON,
    //    and deterministic digest stability across two consecutive runs.
    let base = std::env::temp_dir().join(format!(
        "fchem_g_data_94_honest_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("bundle/entries")).unwrap();
    std::fs::create_dir_all(base.join("bundle/raw")).unwrap();

    git_in(&base, &["init", "-q", "-b", "main"]);
    std::fs::write(base.join("obs.txt"), "row1\nrow2\nrow3\n").unwrap();
    git_in(&base, &["add", "obs.txt"]);
    git_in(&base, &["commit", "-q", "-m", "c1"]);
    let c1 = git_in(&base, &["rev-parse", "HEAD"]);
    let t1 = git_in(&base, &["rev-parse", "HEAD^{tree}"]);
    let b1 = git_in(&base, &["rev-parse", "HEAD:obs.txt"]);

    // Export an authorized git bundle of c1 before moving HEAD.
    let auth_bundle = base.join("bundle/authorized.bundle");
    git_in(&base, &["bundle", "create", auth_bundle.to_str().unwrap(), "main"]);
    let auth_bundle_b3 = b3::digest(&std::fs::read(&auth_bundle).unwrap());

    // Advance HEAD and dirty the working tree so any HEAD/worktree leak would break digests.
    std::fs::write(base.join("obs.txt"), "HEAD_CHANGED\n").unwrap();
    git_in(&base, &["add", "obs.txt"]);
    git_in(&base, &["commit", "-q", "-m", "c2"]);
    std::fs::write(base.join("obs.txt"), "DIRTY_WORKTREE\n").unwrap();

    let span_b3 = b3::digest(b"row2\n");
    let full_b3 = b3::digest(b"row1\nrow2\nrow3\n");
    std::fs::write(base.join("bundle/raw/R1.txt"), b"ok-r1\n").unwrap();
    std::fs::write(base.join("bundle/raw/R2.txt"), b"ok-r2\n").unwrap();
    std::fs::write(base.join("bundle/raw/U1.txt"), b"unavail-u1\n").unwrap();
    let r1_raw_b3 = b3::digest(b"ok-r1\n");
    let r2_raw_b3 = b3::digest(b"ok-r2\n");
    let u1_raw_b3 = b3::digest(b"unavail-u1\n");

    let scratch_index = format!(
        "schema = \"fchem.evidence-bundle.index.v1\"\n\
         plan_commit = \"{c1}\"\nplan_tree = \"{t1}\"\nplan_blob = \"{b1}\"\n\
         plan_blake3 = \"{full_b3}\"\nitems_count = 3\ncases_count = 0\n\n\
         [[item]]\nid = \"R1\"\nkind = \"claim\"\nentry = \"entries/R1.toml\"\n\n\
         [[item]]\nid = \"R2\"\nkind = \"claim\"\nentry = \"entries/R2.toml\"\n\n\
         [[item]]\nid = \"U1\"\nkind = \"evidence\"\nentry = \"entries/U1.toml\"\n"
    );
    std::fs::write(base.join("bundle/INDEX.toml"), scratch_index).unwrap();
    std::fs::write(
        base.join("bundle/entries/R1.toml"),
        format!(
            "schema = \"fchem.evidence-bundle.entry.v1\"\nid = \"R1\"\nkind = \"claim\"\n\
             status = \"Resolved\"\ndisposition = \"FACT\"\nunavailable_reason = \"\"\n\
             [rights]\nrights_record = \"project-owned\"\nexcerpt_permitted = true\nquarantine_bytes_included = false\n\
             [locator]\ncommit = \"{c1}\"\ntree = \"{t1}\"\nblob = \"{b1}\"\n\
             path = \"obs.txt\"\nline_start = 2\nline_end = 2\nresolved_blake3 = \"{span_b3}\"\n\
             [output]\nraw_output_path = \"raw/R1.txt\"\nraw_output_blake3 = \"{r1_raw_b3}\"\n"
        ),
    )
    .unwrap();
    std::fs::write(
        base.join("bundle/entries/R2.toml"),
        format!(
            "schema = \"fchem.evidence-bundle.entry.v1\"\nid = \"R2\"\nkind = \"claim\"\n\
             status = \"Resolved\"\ndisposition = \"DESIGN\"\nunavailable_reason = \"\"\n\
             [rights]\nrights_record = \"project-owned\"\nexcerpt_permitted = true\nquarantine_bytes_included = false\n\
             [locator]\ncommit = \"{c1}\"\ntree = \"{t1}\"\nblob = \"{b1}\"\n\
             path = \"obs.txt\"\nline_start = 0\nline_end = 0\n\
             git_bundle = \"authorized.bundle\"\ngit_bundle_blake3 = \"{auth_bundle_b3}\"\n\
             resolved_blake3 = \"{full_b3}\"\n\
             [output]\nraw_output_path = \"raw/R2.txt\"\nraw_output_blake3 = \"{r2_raw_b3}\"\n"
        ),
    )
    .unwrap();
    std::fs::write(
        base.join("bundle/entries/U1.toml"),
        format!(
            "schema = \"fchem.evidence-bundle.entry.v1\"\nid = \"U1\"\nkind = \"evidence\"\n\
             status = \"Unavailable\"\ndisposition = \"FACT\"\nunavailable_reason = \"upstream bundle absent\"\n\
             [rights]\nrights_record = \"project-owned\"\nexcerpt_permitted = true\nquarantine_bytes_included = false\n\
             [locator]\ncommit = \"\"\ntree = \"\"\nblob = \"\"\npath = \"\"\nline_start = 0\nline_end = 0\nresolved_blake3 = \"\"\n\
             [output]\nraw_output_path = \"raw/U1.txt\"\nraw_output_blake3 = \"{u1_raw_b3}\"\n"
        ),
    )
    .unwrap();

    let s1 = evaluate_bundle(&base, &base.join("bundle"));
    assert!(s1.is_ok(), "scratch honest bundle failed run 1:\n{s1}");
    let s2 = evaluate_bundle(&base, &base.join("bundle"));
    assert!(s2.is_ok(), "scratch honest bundle failed run 2:\n{s2}");
    assert_eq!(s1.resolved_count, 2);
    assert_eq!(s1.unavailable_count, 1);
    assert_eq!(s1.resolved_digests(), s2.resolved_digests());

    // CLI smoke test through xtask::run_cli on the scratch honest bundle.
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = xtask::run_cli(
        [
            "bundle-check",
            "--repo-root",
            base.to_str().unwrap(),
            "--bundle",
            base.join("bundle").to_str().unwrap(),
            "--json",
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(
        code,
        0,
        "xtask bundle-check CLI failed: {}",
        String::from_utf8_lossy(&err)
    );
    let stdout = String::from_utf8(out).expect("utf-8 json");
    assert!(stdout.contains("\"ok\":true"), "unexpected json: {stdout}");

    // CI supplies a separate Git inventory. R1 must read it, R2 must
    // unbundle into an independent bare repository, even under GIT_WORK_TREE.
    let export = base.join("export");
    std::fs::create_dir(&export).unwrap();
    let before = git_in(&base, &["rev-parse", "HEAD"]);
    let check = |inventory: &str| {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(&export)
            .env("GIT_DIR", inventory)
            .env("GIT_WORK_TREE", ".")
            .env_remove("GIT_INDEX_FILE")
            .args(["bundle-check", "--repo-root", ".", "--bundle"])
            .arg(base.join("bundle"))
            .arg("--json")
            .output()
            .unwrap()
    };
    let supplied = check("../.git");
    assert!(supplied.status.success(), "{supplied:?}");
    let json = String::from_utf8(supplied.stdout).unwrap();
    assert!(json.contains("\"resolved\":2"), "{json}");
    let missing = check("missing-inventory");
    assert!(!missing.status.success());
    let json = String::from_utf8(missing.stdout).unwrap();
    assert!(json.contains("bundle/unknown-object-id"), "{json}");
    assert!(json.contains("\"resolved\":1"), "{json}");
    assert!(!export.join("missing-inventory").exists());
    assert_eq!(git_in(&base, &["rev-parse", "HEAD"]), before);
    let _ = std::fs::remove_dir_all(&base);

    // 2. Committed planning/evidence-bundle/v1/ check:
    //    - With a checkout or an explicit Git inventory, every Resolved entry must
    //      resolve against recorded commit/tree/blob IDs and match across two consecutive runs.
    //    - With neither source of objects, bundle-check MUST fail closed with
    //      bundle/unknown-object-id on Resolved entries (proving it never reads working-tree files),
    //      while index structure and all 29 Unavailable entries + raw digests still validate cleanly.
    let run1 = evaluate_bundle(&root, &bundle_dir);
    assert!(
        run1.index_errors.is_empty(),
        "committed INDEX.toml has errors: {:?}",
        run1.index_errors
    );
    assert_eq!(
        run1.entries.len(),
        47,
        "expected 43 E/C items + 4 G-DATA-94 cases"
    );

    if root.join(".git").exists() || std::env::var_os("GIT_DIR").is_some() {
        assert!(
            run1.is_ok(),
            "committed planning/evidence-bundle/v1/ failed bundle-check (run 1):\n{run1}"
        );
        let run2 = evaluate_bundle(&root, &bundle_dir);
        assert!(
            run2.is_ok(),
            "committed planning/evidence-bundle/v1/ failed bundle-check (run 2):\n{run2}"
        );
        assert!(
            run1.resolved_count >= 18,
            "expected resolved entries >= 18, got {}",
            run1.resolved_count
        );
        assert!(
            run1.unavailable_count > 0,
            "expected honest Unavailable entries to be listed"
        );
        assert_eq!(run1.failed_count, 0);

        // Deterministic per-entry digest stability property (BD-553.04).
        let d1 = run1.resolved_digests();
        let d2 = run2.resolved_digests();
        assert_eq!(d1.len(), d2.len(), "resolved entry count drifted between runs");
        for (id, pair1) in &d1 {
            let pair2 = d2
                .get(id)
                .unwrap_or_else(|| panic!("resolved entry `{id}` vanished on run 2"));
            assert_eq!(
                pair1, pair2,
                "digest instability on entry `{id}`: run1={pair1:?}, run2={pair2:?}"
            );
        }
    } else {
        // Remote .git-less worker: verify fail-closed refusal (never falls back to working tree!)
        // and verify all 29 Unavailable entries + raw digests still passed cleanly.
        assert_eq!(
            run1.unavailable_count, 29,
            "expected 29 Unavailable entries on .git-less worker, got: {run1}"
        );
        assert_eq!(
            run1.failed_count, 18,
            "expected 18 Resolved entries to refuse without .git (never read working tree): {run1}"
        );
        for e in &run1.entries {
            if let EntryVerdict::Failed { rule, .. } = &e.verdict {
                assert_eq!(
                    rule, "bundle/unknown-object-id",
                    "unexpected failure on .git-less worker for {}: {e:?}",
                    e.id
                );
            }
        }
    }

    let index_bytes = std::fs::read(bundle_dir.join("INDEX.toml")).expect("read INDEX.toml");
    let log_line = RunLine::check("BD-553.05", "g-data-94/resolution/honest", started)
        .input("index_toml", b3::digest(&index_bytes))
        .outcome("PASS")
        .render()
        .expect("valid §56.0 log line");
    assert!(log_line.contains("\"bead\":\"BD-553.05\""));
}
