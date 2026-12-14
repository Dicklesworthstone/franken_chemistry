#![forbid(unsafe_code)]
//! INV-SUB-13, CGR-07, and INV-WEDGE-01 integration tests and real CLI gate arms
//! (BD-022.01–BD-022.06).
//!
//! Every planted arm MUST fail naming its rule; every honest control MUST pass. No test is
//! `#[ignore]`d (CGR-06).
//!
//! What green does NOT prove:
//! - Passing these tests does NOT author other crates' `CONTRACT.md` files (their own row beads
//!   BD-028, BD-031, ...), implement the typed §45.5 property types in `fchem-elements` (BD-604),
//!   wire CI (BD-027), or plant CGR-07's gate-id non-deletion half (`PD-58`, BD-060).
//! - Fixture tests build ephemeral git repositories and fixture crates strictly under
//!   `CARGO_TARGET_TMPDIR` so they never mutate the real workspace.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "ci_support/scratch_git.rs"]
mod scratch_git;

use xtask::check_contracts::{
    CONTRACT_SECTIONS, CONTRACT_TEMPLATE, ContractRuleKind, FRANKENSIM_CONTRACT_SPAN,
    FRANKENSIM_PIN_REV, parse_contract,
};
use xtask::check_layers::LayerRuleKind;
use xtask::json::{JsonValue, parse_json};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits directly under workspace root")
        .to_path_buf()
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("contracts")
        .join(name)
}

fn committed_schedule_path() -> PathBuf {
    repo_root().join("registries").join("schedule.toml")
}

fn run_xtask(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .output()
        .expect("failed to execute xtask binary")
}

fn git_in(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "xtask-test")
        .env("GIT_AUTHOR_EMAIL", "xtask-test@local")
        .env("GIT_COMMITTER_NAME", "xtask-test")
        .env("GIT_COMMITTER_EMAIL", "xtask-test@local")
        .output()
        .expect("failed to execute git");
    assert!(
        out.status.success(),
        "git {:?} in {} failed: stdout={}, stderr={}",
        args,
        dir.display(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn write_single_crate_workspace(ws: &Path, crate_name: &str, contract_md: &str) -> PathBuf {
    let crate_dir = ws.join("crates").join(crate_name);
    std::fs::create_dir_all(crate_dir.join("src")).unwrap();
    let manifest = crate_dir.join("Cargo.toml");
    std::fs::write(
        &manifest,
        format!("[package]\nname = \"{crate_name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"),
    )
    .unwrap();
    std::fs::write(
        crate_dir.join("src/lib.rs"),
        "pub fn ok() -> bool { true }\n",
    )
    .unwrap();
    std::fs::write(crate_dir.join("CONTRACT.md"), contract_md).unwrap();

    let meta_path = ws.join("metadata.json");
    std::fs::write(
        &meta_path,
        format!(
            "{{\"workspace_root\":\"{}\",\"workspace_members\":[\"{crate_name} 0.1.0\"],\"packages\":[{{\"id\":\"{crate_name} 0.1.0\",\"name\":\"{crate_name}\",\"manifest_path\":\"{}\",\"dependencies\":[]}}],\"resolve\":null}}",
            ws.display(),
            manifest.display()
        ),
    )
    .unwrap();
    meta_path
}

#[test]
fn bd_022_01_template_span_check_matches_pinned_contract_sections_verbatim() {
    let parsed = parse_contract(CONTRACT_TEMPLATE);
    assert_eq!(parsed.headings.len(), 10);
    for (idx, &expected) in CONTRACT_SECTIONS.iter().enumerate() {
        assert_eq!(
            parsed.headings[idx], expected,
            "heading {idx} mismatch: template={:?} vs pinned={expected:?}",
            parsed.headings[idx]
        );
    }
    assert!(CONTRACT_TEMPLATE.contains(FRANKENSIM_PIN_REV));
    assert!(CONTRACT_TEMPLATE.contains(FRANKENSIM_CONTRACT_SPAN));
}

#[test]
fn inv_sub_13_arm1_missing_heading_fails_and_filled_template_passes() {
    if scratch_git::ran_in_child() {
        return;
    }
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd_022_arm1_missing_{}", std::process::id()));
    let honest_md = std::fs::read_to_string(fixture("honest_contract.md")).unwrap();
    let planted_md = std::fs::read_to_string(fixture("planted_missing_heading.md")).unwrap();

    let honest_ws = tmp.join("honest");
    let honest_meta = write_single_crate_workspace(&honest_ws, "fchem-elements", &honest_md);
    // Its own git root with no commit: the shrink base is not-run (as on a worker without `.git`), never read from
    // the outer repository that holds `CARGO_TARGET_TMPDIR`, which would now be refused as a nested root.
    git_in(&honest_ws, &["init", "-q"]);
    let out_honest = run_xtask(&[
        "check-contracts",
        "--workspace-root",
        honest_ws.to_str().unwrap(),
        "--metadata",
        honest_meta.to_str().unwrap(),
    ]);
    assert!(
        out_honest.status.success(),
        "honest filled template must pass; stderr={}",
        String::from_utf8_lossy(&out_honest.stderr)
    );

    let planted_ws = tmp.join("planted");
    let planted_meta = write_single_crate_workspace(&planted_ws, "fchem-elements", &planted_md);
    git_in(&planted_ws, &["init", "-q"]);
    let out_planted = run_xtask(&[
        "check-contracts",
        "--workspace-root",
        planted_ws.to_str().unwrap(),
        "--metadata",
        planted_meta.to_str().unwrap(),
    ]);
    assert_eq!(
        out_planted.status.code(),
        Some(1),
        "plant not detected: missing heading must fail check-contracts; stdout={}, stderr={}",
        String::from_utf8_lossy(&out_planted.stdout),
        String::from_utf8_lossy(&out_planted.stderr)
    );
    let stderr = String::from_utf8_lossy(&out_planted.stderr);
    assert!(stderr.contains(ContractRuleKind::MissingHeading.code()));
    assert!(stderr.contains("## Error model"));
}

#[test]
fn inv_sub_13_arm2_renamed_determinism_heading_fails_and_exact_strings_pass() {
    if scratch_git::ran_in_child() {
        return;
    }
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd_022_arm2_renamed_{}", std::process::id()));
    let planted_md = std::fs::read_to_string(fixture("planted_renamed_determinism.md")).unwrap();
    let honest_md = std::fs::read_to_string(fixture("honest_contract.md")).unwrap();

    let planted_ws = tmp.join("planted");
    let planted_meta = write_single_crate_workspace(&planted_ws, "fchem-elements", &planted_md);
    // Its own git root with no commit: the shrink base is not-run (as on a worker without `.git`), never read from
    // the outer repository that holds `CARGO_TARGET_TMPDIR`, which would now be refused as a nested root.
    git_in(&planted_ws, &["init", "-q"]);
    let out_planted = run_xtask(&[
        "check-contracts",
        "--workspace-root",
        planted_ws.to_str().unwrap(),
        "--metadata",
        planted_meta.to_str().unwrap(),
    ]);
    assert_eq!(
        out_planted.status.code(),
        Some(1),
        "plant not detected: renamed `## Determinism class` must fail check-contracts; stdout={}, stderr={}",
        String::from_utf8_lossy(&out_planted.stdout),
        String::from_utf8_lossy(&out_planted.stderr)
    );
    let stderr = String::from_utf8_lossy(&out_planted.stderr);
    assert!(stderr.contains(ContractRuleKind::RenamedHeading.code()));
    assert!(stderr.contains("## Determinism class"));

    let honest_ws = tmp.join("honest");
    let honest_meta = write_single_crate_workspace(&honest_ws, "fchem-elements", &honest_md);
    git_in(&honest_ws, &["init", "-q"]);
    let out_honest = run_xtask(&[
        "check-contracts",
        "--workspace-root",
        honest_ws.to_str().unwrap(),
        "--metadata",
        honest_meta.to_str().unwrap(),
        "--json",
    ]);
    assert!(out_honest.status.success());
    let parsed = parse_json(String::from_utf8_lossy(&out_honest.stdout).trim()).unwrap();
    assert_eq!(parsed.as_object().unwrap()["ok"], JsonValue::Bool(true));
}

#[test]
fn cgr_07_arm3_real_git_shrink_unmoved_fails_and_moved_cut_passes() {
    if scratch_git::ran_in_child() {
        return;
    }
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd_022_arm3_shrink_{}", std::process::id()));
    let honest_base = std::fs::read_to_string(fixture("honest_contract.md")).unwrap();

    // Add a substantial multi-line invariant block so cutting it drops both section and file < 80%.
    let movable_lines: String = (1..=35)
        .map(|i| {
            format!("- Invariant clause {i:02}: checked rational conservation holds verbatim.\n")
        })
        .collect();
    let full_contract = honest_base.replace(
        "- Contract text stays above 80% of HEAD unless moved to a linked part file.\n",
        &format!(
            "- Contract text stays above 80% of HEAD unless moved to a linked part file.\n{movable_lines}"
        ),
    );

    // 1. Planted repo: cut below 80% in working tree WITHOUT moving text -> must fail!
    let planted_repo = tmp.join("planted_git");
    let planted_meta =
        write_single_crate_workspace(&planted_repo, "fchem-elements", &full_contract);
    git_in(&planted_repo, &["init", "-q"]);
    git_in(&planted_repo, &["add", "crates/fchem-elements/CONTRACT.md"]);
    git_in(&planted_repo, &["commit", "-q", "-m", "base contract"]);

    // Now overwrite working tree CONTRACT.md with `movable_lines` deleted (unmoved < 80% cut).
    std::fs::write(
        planted_repo.join("crates/fchem-elements/CONTRACT.md"),
        &honest_base,
    )
    .unwrap();

    let out_planted = run_xtask(&[
        "check-contracts",
        "--workspace-root",
        planted_repo.to_str().unwrap(),
        "--metadata",
        planted_meta.to_str().unwrap(),
        "--contract-base",
        "HEAD",
    ]);
    assert_eq!(
        out_planted.status.code(),
        Some(1),
        "plant not detected: unmoved contract shrink < 80% must fail CGR-07; stdout={}, stderr={}",
        String::from_utf8_lossy(&out_planted.stdout),
        String::from_utf8_lossy(&out_planted.stderr)
    );
    let stderr = String::from_utf8_lossy(&out_planted.stderr);
    assert!(
        stderr.contains(ContractRuleKind::FileShrink.code())
            || stderr.contains(ContractRuleKind::SectionShrink.code()),
        "shrink failure must name CGR-07 shrink rule: {stderr}"
    );

    // 2. Honest control repo: same cut below 80% with removed lines moved into linked `contracts/part-01.md` -> passes!
    let honest_repo = tmp.join("honest_git");
    let honest_meta = write_single_crate_workspace(&honest_repo, "fchem-elements", &full_contract);
    git_in(&honest_repo, &["init", "-q"]);
    git_in(&honest_repo, &["add", "crates/fchem-elements/CONTRACT.md"]);
    git_in(&honest_repo, &["commit", "-q", "-m", "base contract"]);

    let index_with_link = honest_base.replace(
        "- Contract text stays above 80% of HEAD unless moved to a linked part file.\n",
        "- Contract text stays above 80% of HEAD unless moved to a linked part file.\n- Extended invariant details moved to [contracts/part-01.md](contracts/part-01.md).\n",
    );
    std::fs::create_dir_all(honest_repo.join("crates/fchem-elements/contracts")).unwrap();
    std::fs::write(
        honest_repo.join("crates/fchem-elements/CONTRACT.md"),
        &index_with_link,
    )
    .unwrap();
    std::fs::write(
        honest_repo.join("crates/fchem-elements/contracts/part-01.md"),
        &movable_lines,
    )
    .unwrap();

    let out_honest = run_xtask(&[
        "check-contracts",
        "--workspace-root",
        honest_repo.to_str().unwrap(),
        "--metadata",
        honest_meta.to_str().unwrap(),
        "--contract-base",
        "HEAD",
    ]);
    assert!(
        out_honest.status.success(),
        "honest moved contract cut must pass CGR-07; stderr={}",
        String::from_utf8_lossy(&out_honest.stderr)
    );
}

#[test]
fn cgr_07_shrink_base_is_refused_below_the_git_root_and_read_with_git_dir() {
    if scratch_git::ran_in_child() {
        return;
    }
    // An exported copy of the repository under its own `target/` (the observed case): there `git ls-tree` lists only
    // the export's part of the tree, so the shrink check compared 0 base files and passed.
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd_022_nested_root_{}", std::process::id()));
    let honest_base = std::fs::read_to_string(fixture("honest_contract.md")).unwrap();
    let movable_lines: String = (1..=35)
        .map(|i| {
            format!("- Invariant clause {i:02}: checked rational conservation holds verbatim.\n")
        })
        .collect();
    let full_contract = honest_base.replace(
        "- Contract text stays above 80% of HEAD unless moved to a linked part file.\n",
        &format!(
            "- Contract text stays above 80% of HEAD unless moved to a linked part file.\n{movable_lines}"
        ),
    );
    let repo = tmp.join("repo");
    write_single_crate_workspace(&repo, "fchem-elements", &full_contract);
    git_in(&repo, &["init", "-q"]);
    git_in(&repo, &["add", "crates/fchem-elements/CONTRACT.md"]);
    git_in(&repo, &["commit", "-q", "-m", "base contract"]);
    // The export cuts the contract below 80 % without moving the text.
    let export = repo.join("target").join("export");
    let meta = write_single_crate_workspace(&export, "fchem-elements", &honest_base);
    let args = [
        "check-contracts",
        "--workspace-root",
        export.to_str().unwrap(),
        "--metadata",
        meta.to_str().unwrap(),
        "--contract-base",
        "HEAD",
    ];
    let nested = run_xtask(&args);
    let stderr = String::from_utf8_lossy(&nested.stderr);
    assert_eq!(
        nested.status.code(),
        Some(2),
        "a nested root must be refused, never compare 0 base files; stdout={}, stderr={stderr}",
        String::from_utf8_lossy(&nested.stdout)
    );
    assert!(
        stderr.contains("is `target/export/` below its git root"),
        "{stderr}"
    );
    // Naming the export as the work tree reads the committed contract: the unmoved cut fails CGR-07.
    let run_named = || {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(args)
            .env("GIT_DIR", repo.join(".git"))
            .env("GIT_WORK_TREE", &export)
            .output()
            .expect("failed to execute xtask binary")
    };
    let named = run_named();
    let stderr = String::from_utf8_lossy(&named.stderr);
    assert_eq!(named.status.code(), Some(1), "stderr={stderr}");
    assert!(
        stderr.contains(ContractRuleKind::FileShrink.code())
            || stderr.contains(ContractRuleKind::SectionShrink.code()),
        "shrink failure must name CGR-07 shrink rule: {stderr}"
    );
    // The full contract passes, having compared its one base file.
    std::fs::write(
        export.join("crates/fchem-elements/CONTRACT.md"),
        &full_contract,
    )
    .unwrap();
    let honest = run_named();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&honest.stdout),
        String::from_utf8_lossy(&honest.stderr)
    );
    assert!(honest.status.success(), "{text}");
    assert!(
        text.contains("shrink check compared 1 base file(s)"),
        "{text}"
    );
}

#[test]
fn inv_wedge_01_arm4_layers_upward_gym_and_journeys_fail_while_downward_passes() {
    let sched = committed_schedule_path();
    let honest = fixture("layers_honest.json");
    let planted_upward = fixture("layers_planted_upward.json");
    let planted_core_gym = fixture("layers_planted_core_gym.json");

    // 1. Honest control: downward + same-layer acyclic + non-core CLI->gym + UTIL->row-26 + CI->none.
    let out_honest = run_xtask(&[
        "check-layers",
        "--schedule",
        sched.to_str().unwrap(),
        "--metadata",
        honest.to_str().unwrap(),
        "--no-source-scan",
    ]);
    assert!(
        out_honest.status.success(),
        "honest downward/same-layer graph must pass check-layers; stderr={}",
        String::from_utf8_lossy(&out_honest.stderr)
    );

    // 2. Planted: upward layer edge L0 -> L1 fails.
    let out_up = run_xtask(&[
        "check-layers",
        "--schedule",
        sched.to_str().unwrap(),
        "--metadata",
        planted_upward.to_str().unwrap(),
        "--no-source-scan",
    ]);
    assert_eq!(
        out_up.status.code(),
        Some(1),
        "plant not detected: upward layer edge must fail check-layers; stderr={}",
        String::from_utf8_lossy(&out_up.stderr)
    );
    let stderr_up = String::from_utf8_lossy(&out_up.stderr);
    assert!(stderr_up.contains(LayerRuleKind::UpwardEdge.code()));
    assert!(stderr_up.contains("fchem-elements") && stderr_up.contains("fchem-formula"));

    // 3. Planted: core crate depending on gym crate fails INV-WEDGE-01.
    let out_gym = run_xtask(&[
        "check-layers",
        "--schedule",
        sched.to_str().unwrap(),
        "--metadata",
        planted_core_gym.to_str().unwrap(),
        "--no-source-scan",
    ]);
    assert_eq!(
        out_gym.status.code(),
        Some(1),
        "plant not detected: core crate on gym crate must fail INV-WEDGE-01; stderr={}",
        String::from_utf8_lossy(&out_gym.stderr)
    );
    assert!(
        String::from_utf8_lossy(&out_gym.stderr).contains(LayerRuleKind::CoreDependsOnGym.code())
    );

    // 4. Planted: core crate reading `data/journeys/` via `include_str!` fails INV-WEDGE-01.
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd_022_arm4_journeys_{}", std::process::id()));
    let crate_dir = tmp.join("crates/fchem-formula");
    std::fs::create_dir_all(crate_dir.join("src")).unwrap();
    let manifest = crate_dir.join("Cargo.toml");
    std::fs::write(
        &manifest,
        "[package]\nname = \"fchem-formula\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    std::fs::write(
        crate_dir.join("src/lib.rs"),
        "pub const LEAKED: &str = include_str!(\"../../data/journeys/j-b-01-network/recipe.toml\");\n",
    )
    .unwrap();
    let j_meta = tmp.join("journeys_meta.json");
    std::fs::write(
        &j_meta,
        format!(
            "{{\"workspace_root\":\"{}\",\"workspace_members\":[\"fchem-formula 0.1.0\"],\"packages\":[{{\"id\":\"fchem-formula 0.1.0\",\"name\":\"fchem-formula\",\"manifest_path\":\"{}\",\"dependencies\":[]}}],\"resolve\":null}}",
            tmp.display(),
            manifest.display()
        ),
    )
    .unwrap();

    let out_j = run_xtask(&[
        "check-layers",
        "--schedule",
        sched.to_str().unwrap(),
        "--metadata",
        j_meta.to_str().unwrap(),
    ]);
    assert_eq!(
        out_j.status.code(),
        Some(1),
        "plant not detected: core crate reading data/journeys/ must fail INV-WEDGE-01; stderr={}",
        String::from_utf8_lossy(&out_j.stderr)
    );
    assert!(
        String::from_utf8_lossy(&out_j.stderr).contains(LayerRuleKind::CoreReadsJourneys.code())
    );
}

#[test]
fn live_workspace_checks_and_contract_audit() {
    let root = repo_root();

    // 1. Live `check-schedule` must pass.
    let out_sched = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(&root)
        .args(["check-schedule"])
        .output()
        .expect("run live check-schedule");
    eprintln!(
        "=== LIVE check-schedule (code={:?}) ===\n{}{}",
        out_sched.status.code(),
        String::from_utf8_lossy(&out_sched.stdout),
        String::from_utf8_lossy(&out_sched.stderr)
    );
    assert!(out_sched.status.success(), "live check-schedule must pass");

    // 2. Live `loc` must pass and print non-test LOC + costs beside LOC.
    let out_loc = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(&root)
        .args(["loc", "--eval-date", "2026-11-30", "--no-git-churn"])
        .output()
        .expect("run live loc");
    eprintln!(
        "=== LIVE loc (code={:?}) ===\n{}{}",
        out_loc.status.code(),
        String::from_utf8_lossy(&out_loc.stdout),
        String::from_utf8_lossy(&out_loc.stderr)
    );
    assert!(out_loc.status.success(), "live xtask loc must pass");

    // 3. Live `check-scope` must pass.
    let out_scope = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(&root)
        .args(["check-scope"])
        .output()
        .expect("run live check-scope");
    eprintln!(
        "=== LIVE check-scope (code={:?}) ===\n{}{}",
        out_scope.status.code(),
        String::from_utf8_lossy(&out_scope.stdout),
        String::from_utf8_lossy(&out_scope.stderr)
    );
    assert!(out_scope.status.success(), "live check-scope must pass");

    // 4. Live `check-layers` must pass.
    let out_layers = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(&root)
        .args(["check-layers"])
        .output()
        .expect("run live check-layers");
    eprintln!(
        "=== LIVE check-layers (code={:?}) ===\n{}{}",
        out_layers.status.code(),
        String::from_utf8_lossy(&out_layers.stdout),
        String::from_utf8_lossy(&out_layers.stderr)
    );
    assert!(out_layers.status.success(), "live check-layers must pass");

    // 5. Live `check-contracts`: inspect every existing crate's CONTRACT.md and verify `xtask` itself has 0 findings.
    let out_contracts = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(&root)
        .args(["check-contracts", "--json"])
        .output()
        .expect("run live check-contracts");
    let raw_json = String::from_utf8_lossy(&out_contracts.stdout);
    eprintln!(
        "=== LIVE check-contracts (code={:?}) ===\nstdout={raw_json}\nstderr={}",
        out_contracts.status.code(),
        String::from_utf8_lossy(&out_contracts.stderr)
    );
    let parsed = parse_json(raw_json.trim()).expect("live check-contracts --json parses");
    let findings = parsed.as_object().unwrap()["findings"].as_array().unwrap();
    let xtask_findings: Vec<_> = findings
        .iter()
        .filter(|f| f.as_object().unwrap()["crate"].as_str() == Some("xtask"))
        .collect();
    assert!(
        xtask_findings.is_empty(),
        "xtask/CONTRACT.md must have zero check-contracts findings, got: {xtask_findings:?}"
    );
}
