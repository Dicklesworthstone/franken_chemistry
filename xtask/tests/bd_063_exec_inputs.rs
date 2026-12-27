#![forbid(unsafe_code)]
//! BD-063.10 / BD-063.11: Constructive Verifying-Trace `fchem-exec-input-v1` soundness tests:
//! - Live `registries/gate_inputs.toml` covers all 29 M0 gates + G-RUNG-01 + SR0 battery gates.
//! - Unrelated-tree changes (e.g. `docs/lab-notebook/tmp.md`) and other-gate `gate_evidence` edits
//!   preserve `fchem-exec-input-v1` bit-identically.
//! - Planted 1-byte mutation to a transitive source, tolerance threshold, or `Cargo.lock` flips the
//!   dependent gate back to `Pending` under `--strict-m0`.
//! - Planted undeclared `observed_reads` entry and host-ISA (`aarch64` vs `x86_64`) mismatch reject reuse.
//! - `--require-exact-commit` disables reuse unconditionally.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use xtask::check_chem_claims::receipts::{
    GATE_INPUTS_PATH, GateInputs, Receipt, compute_digests, parse_gate_inputs, render_receipt,
};
use xtask::check_gates::exec_inputs::{
    ExecInputReusePolicy, dump_exec_inputs_json, load_gate_inputs, undeclared_build_inputs,
    verify_reusable_receipt,
};
use xtask::json::{JsonValue, parse_json};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn unique_tmp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("exec_inputs_{tag}_{}_{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write_f(root: &Path, rel: &str, body: &str) {
    let p = root.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).expect("mkdir");
    }
    fs::write(p, body).expect("write");
}

#[test]
fn live_gate_inputs_registry_covers_all_m0_and_sr0_gates_and_dumps_json() {
    let root = repo_root();
    let decls = load_gate_inputs(&root)
        .expect("parse gate_inputs.toml")
        .expect("gate_inputs.toml must exist");
    for required in [
        "G-VV-CG0-01",
        "G-VV-CG0-04",
        "G-VV-CG5-01",
        "G-VV-CG5-02",
        "G-VV-CGR-08",
        "G-DATA-15",
        "G-ID-92",
        "G-RUNG-01",
    ] {
        assert!(decls.contains_key(required), "missing gate `{required}` in {GATE_INPUTS_PATH}");
    }
    assert!(decls.len() >= 33, "expected >= 33 declared gates, got {}", decls.len());

    let dumped = dump_exec_inputs_json(&root).expect("dump_exec_inputs_json");
    let parsed = parse_json(&dumped).expect("valid json");
    let obj = parsed.as_object().expect("obj");
    assert_eq!(
        obj.get("digest_version").and_then(JsonValue::as_str),
        Some("fchem-exec-input-v1")
    );
    let gates = obj.get("gates").and_then(JsonValue::as_object).expect("gates map");
    assert_eq!(gates.len(), decls.len());
}

#[test]
fn every_live_gate_declares_everything_it_compiles_and_an_omission_is_caught() {
    let root = repo_root();
    let decls = load_gate_inputs(&root).expect("parse").expect("present");
    for (gate, decl) in &decls {
        let missing = undeclared_build_inputs(&root, decl).expect("closure");
        assert!(missing.is_empty(), "{gate} compiles undeclared inputs: {missing:?}");
    }
    // A dependency, a dev-dependency, an embedded file and a checker's own tests, each dropped from a live gate.
    for (gate, dropped, reported) in [
        ("G-VV-CG0-04", "crates/fchem-molgraph/", "crates/fchem-molgraph/"),
        ("G-VV-CG0-01", "crates/fchem-xcheck/", "crates/fchem-xcheck/"),
        ("G-VV-CG1-02", "data/chemreg/phase_vocabulary.toml", "data/chemreg/phase_vocabulary.toml"),
        ("G-VV-CGR-08", "registries/schedule.toml", "registries/schedule.toml"),
    ] {
        let mut decl = decls[gate].clone();
        let before = decl.inputs.len();
        decl.inputs.retain(|(_, p)| p != dropped);
        assert!(decl.inputs.len() < before, "{gate} does not declare {dropped}");
        let missing = undeclared_build_inputs(&root, &decl).expect("closure");
        assert!(missing.contains(reported), "{gate} without {dropped}: {missing:?}");
    }
    let mut narrow = decls["G-VV-CGR-08"].clone();
    for (_, p) in &mut narrow.inputs {
        if p == "xtask/" {
            *p = "xtask/src/ratchet/".to_owned();
        }
    }
    assert!(undeclared_build_inputs(&root, &narrow).expect("closure").contains("xtask/"));
}

#[test]
fn a_gate_that_omits_a_dependency_cannot_reuse_its_receipt() {
    let ws = unique_tmp_dir("omitted_dependency");
    let (old_rev, new_rev) = ("1".repeat(40), "2".repeat(40));
    write_f(&ws, "Cargo.toml", "[workspace]\nmembers = [\"crates/alpha\", \"crates/beta\"]\n");
    write_f(&ws, "crates/alpha/Cargo.toml", "[package]\nname = \"alpha\"\n[dependencies]\nbeta = { path = \"../beta\" }\n");
    write_f(&ws, "crates/alpha/src/lib.rs", "pub fn f() -> u32 { beta::B }\n");
    write_f(&ws, "crates/beta/Cargo.toml", "[package]\nname = \"beta\"\n");
    write_f(&ws, "crates/beta/src/lib.rs", "pub const B: u32 = 1;\n");
    let declare = |inputs: &str| {
        parse_gate_inputs(&format!(
            "schema = \"fchem-gate-inputs-v1\"\n[[gate]]\nid = \"G-ALPHA\"\ninputs = [{inputs}]\n"
        ))
        .expect("declaration")
    };
    let check = |decls: &BTreeMap<String, xtask::check_chem_claims::receipts::GateInputs>| {
        let receipt = Receipt {
            gate: "G-ALPHA".to_owned(),
            row: "alpha".to_owned(),
            revision: Some(old_rev.clone()),
            digests: compute_digests(&ws, &decls["G-ALPHA"]).expect("digests"),
            observed_reads: BTreeSet::from(["crates/alpha/src/lib.rs".to_owned()]),
            env: BTreeMap::new(),
            planted: "FAIL".to_owned(),
            honest: "PASS".to_owned(),
            tested_subject: None,
            target_subject: None,
            oc_envelope: None,
        };
        write_f(&ws, "docs/alpha.json", &render_receipt(&receipt));
        verify_reusable_receipt(&ws, "G-ALPHA", "receipt:docs/alpha.json", &new_rev, decls, &ExecInputReusePolicy::default())
    };
    let refused = check(&declare("\"source:crates/alpha/\"")).expect_err("an undeclared dependency must refuse reuse");
    assert!(refused.contains("crates/beta/"), "{refused}");
    assert_eq!(check(&declare("\"source:crates/alpha/\", \"source:crates/beta/\"")), Ok(true));
}

const CLAIMS: &str = concat!(
    "{\n  \"schema\": \"franken-chemistry-claims-v1\",\n  \"owner\": \"fchem-vv\",\n",
    "  \"restrictions\": {\n    \"string-enum-flags\": \"yes/no\"\n  },\n",
    "  \"rows\": [],\n",
    "  \"gate_evidence\": {\n    \"G-VV-CG0-04\": {\"outcome\": \"PASS\"}\n  }\n}\n"
);

/// A small workspace with one declared gate, and a reusable receipt for it recorded at `old_rev`.
fn workspace_with_receipt(ws: &Path, old_rev: &str) -> (BTreeMap<String, GateInputs>, Receipt) {
    write_f(ws, "Cargo.lock", "version = 4\n");
    write_f(
        ws,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/fchem-elements\"]\n",
    );
    write_f(
        ws,
        "crates/fchem-elements/Cargo.toml",
        "[package]\nname = \"fchem-elements\"\n",
    );
    write_f(
        ws,
        "crates/fchem-elements/src/lib.rs",
        "pub const X: u32 = 1;\n",
    );
    write_f(
        ws,
        "crates/fchem-vv/fchem-gate-tolerances.toml",
        "tol = 1\n",
    );
    write_f(ws, "fchem-claims.json", CLAIMS);
    let gi_toml = concat!(
        "schema = \"fchem-gate-inputs-v1\"\n\n",
        "[[gate]]\n",
        "id = \"G-VV-CG0-01\"\n",
        "inputs = [\n",
        "  \"pin:Cargo.lock\",\n",
        "  \"source:crates/fchem-elements/\",\n",
        "  \"policy:fchem-claims.json\",\n",
        "  \"tolerance:crates/fchem-vv/fchem-gate-tolerances.toml\",\n",
        "]\n",
        "env = { isa = \"x86_64\", host_class = \"rch-linux\" }\n",
    );
    write_f(ws, GATE_INPUTS_PATH, gi_toml);

    let decls = parse_gate_inputs(gi_toml).expect("parse decls");
    let digests = compute_digests(ws, &decls["G-VV-CG0-01"]).expect("digests");

    let mut env = BTreeMap::new();
    env.insert("isa".to_owned(), "x86_64".to_owned());
    env.insert("host_class".to_owned(), "rch-linux".to_owned());
    let mut obs = BTreeSet::new();
    obs.insert("crates/fchem-elements/src/lib.rs".to_owned());
    obs.insert("Cargo.lock".to_owned());

    let receipt = Receipt {
        gate: "G-VV-CG0-01".to_owned(),
        row: "formula/balance/stoich".to_owned(),
        revision: Some(old_rev.to_owned()),
        digests,
        observed_reads: obs,
        env,
        planted: "FAIL".to_owned(),
        honest: "PASS".to_owned(),
        tested_subject: None,
        target_subject: None,
        oc_envelope: None,
    };
    write_f(
        ws,
        "docs/delivery/receipts/cg0_01.json",
        &render_receipt(&receipt),
    );
    (decls, receipt)
}

/// BD-603.04: the merge lane runs in an export that has no `.git`, with its history named by `GIT_DIR`. There a receipt
/// from a commit outside that history was reused without a look at it. The check reads the process environment, so it
/// runs in a child of this test.
#[test]
fn an_export_refuses_a_receipt_from_outside_its_history() {
    const WS: &str = "FCHEM_TEST_EXPORT";
    const TARGET: &str = "FCHEM_TEST_TARGET";
    const TEST: &str = "an_export_refuses_a_receipt_from_outside_its_history";
    if let (Some(ws), Ok(target)) = (std::env::var_os(WS), std::env::var(TARGET)) {
        let ws = PathBuf::from(ws);
        let decls = load_gate_inputs(&ws)
            .expect("gate inputs")
            .expect("declared");
        let policy = ExecInputReusePolicy {
            verify_git_ancestor: true,
            ..ExecInputReusePolicy::default()
        };
        for (receipt, reused) in [("ancestor", true), ("unrelated", false)] {
            let path = format!("receipt:docs/delivery/receipts/{receipt}.json");
            let verdict =
                verify_reusable_receipt(&ws, "G-VV-CG0-01", &path, &target, &decls, &policy);
            assert_eq!(verdict, Ok(reused), "{receipt}");
        }
        return;
    }

    let ws = unique_tmp_dir("export");
    let history = unique_tmp_dir("export_history").join("git");
    // Only revision objects are needed. No checkout, index, author config,
    // hooks, or commits to a branch (including in the test harness).
    fs::create_dir_all(history.join("objects")).unwrap();
    fs::create_dir_all(history.join("refs")).unwrap();
    write_f(&history, "HEAD", "ref: refs/heads/export\n");
    let revision = |name: &str, parent: &str| {
        let who = "export <t@example.invalid> 1000000000 +0000";
        let text = format!(
            "tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904\n{parent}author {who}\ncommitter {who}\n\n{name}\n"
        );
        write_f(&history, name, &text);
        let out = Command::new("git")
            .args(["hash-object", "-w", "-t", "commit", name])
            .current_dir(&history)
            .env("GIT_DIR", &history)
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_OBJECT_DIRECTORY")
            .output()
            .expect("hash history fixture");
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    let ancestor = revision("ancestor", "");
    let candidate = revision("candidate", &format!("parent {ancestor}\n"));
    let unrelated = revision("unrelated", "");

    let (_, receipt) = workspace_with_receipt(&ws, &ancestor);
    for (name, revision) in [("ancestor", &ancestor), ("unrelated", &unrelated)] {
        let mut receipt = receipt.clone();
        receipt.revision = Some(revision.clone());
        write_f(
            &ws,
            &format!("docs/delivery/receipts/{name}.json"),
            &render_receipt(&receipt),
        );
    }
    let child = Command::new(std::env::current_exe().expect("test binary"))
        .args(["--exact", TEST, "--format", "pretty"])
        .env(WS, &ws)
        .env(TARGET, &candidate)
        .env("GIT_DIR", &history)
        .env("GIT_WORK_TREE", &ws)
        .output()
        .expect("run the child");
    let said = String::from_utf8_lossy(&child.stdout);
    assert!(
        child.status.success() && said.contains(&format!("test {TEST} ... ok")),
        "{said}\n{}",
        String::from_utf8_lossy(&child.stderr)
    );
}

#[test]
fn constructive_trace_reuse_invalidation_noncircularity_and_isa_mismatch() {
    let ws = unique_tmp_dir("trace_reuse");
    let old_rev = "1111111111111111111111111111111111111111";
    let new_rev = "2222222222222222222222222222222222222222";
    let (decls, receipt) = workspace_with_receipt(&ws, old_rev);
    let digests = receipt.digests.clone();

    let policy = ExecInputReusePolicy::default();

    // 1. Honest reuse across unrelated commit + unrelated docs/lab-notebook edit
    write_f(&ws, "docs/lab-notebook/new_entry.md", "unrelated note\n");
    assert!(
        verify_reusable_receipt(&ws, "G-VV-CG0-01", "receipt:docs/delivery/receipts/cg0_01.json", new_rev, &decls, &policy)
            .expect("reuse check"),
        "unrelated lab-notebook file must preserve fchem-exec-input-v1 reuse"
    );

    // 2. Non-circularity: updating another gate's gate_evidence in fchem-claims.json keeps digests bit-identical
    let claims_other_gate = CLAIMS.replace("\"G-VV-CG0-04\"", "\"G-VV-CG0-09\"");
    write_f(&ws, "fchem-claims.json", &claims_other_gate);
    assert_eq!(
        compute_digests(&ws, &decls["G-VV-CG0-01"]).expect("digests after gate_evidence edit"),
        digests,
        "editing top-level gate_evidence must leave fchem-exec-input-v1 bit-identical"
    );
    assert!(
        verify_reusable_receipt(&ws, "G-VV-CG0-01", "receipt:docs/delivery/receipts/cg0_01.json", new_rev, &decls, &policy)
            .expect("reuse after gate_evidence edit")
    );

    // 3. `--require-exact-commit` disables reuse
    let exact_policy = ExecInputReusePolicy {
        require_exact_commit: true,
        ..ExecInputReusePolicy::default()
    };
    assert!(
        !verify_reusable_receipt(&ws, "G-VV-CG0-01", "receipt:docs/delivery/receipts/cg0_01.json", new_rev, &decls, &exact_policy)
            .expect("exact commit check")
    );

    // 4. Planted undeclared observed read outside gate_inputs.toml -> rejected for reuse
    let mut bad_obs_rc = receipt.clone();
    bad_obs_rc.observed_reads.insert("crates/undeclared/src/lib.rs".to_owned());
    write_f(&ws, "docs/delivery/receipts/bad_obs.json", &render_receipt(&bad_obs_rc));
    assert!(
        !verify_reusable_receipt(&ws, "G-VV-CG0-01", "receipt:docs/delivery/receipts/bad_obs.json", new_rev, &decls, &policy)
            .expect("undeclared read check")
    );

    // 5. Planted host-ISA mismatch (aarch64 receipt vs x86_64 env) -> rejected for reuse
    let mut arm_rc = receipt.clone();
    arm_rc.env.insert("isa".to_owned(), "aarch64".to_owned());
    write_f(&ws, "docs/delivery/receipts/arm_rc.json", &render_receipt(&arm_rc));
    assert!(
        !verify_reusable_receipt(&ws, "G-VV-CG0-01", "receipt:docs/delivery/receipts/arm_rc.json", new_rev, &decls, &policy)
            .expect("isa mismatch check")
    );

    // 6. Planted 1-byte mutation to tolerance file invalidates reuse immediately
    write_f(&ws, "crates/fchem-vv/fchem-gate-tolerances.toml", "tol = 2\n");
    assert!(
        !verify_reusable_receipt(&ws, "G-VV-CG0-01", "receipt:docs/delivery/receipts/cg0_01.json", new_rev, &decls, &policy)
            .expect("tolerance invalidation")
    );
    write_f(&ws, "crates/fchem-vv/fchem-gate-tolerances.toml", "tol = 1\n");

    // 7. Planted 1-byte mutation to transitive crate `fchem-elements/src/lib.rs` invalidates reuse
    write_f(&ws, "crates/fchem-elements/src/lib.rs", "pub const X: u32 = 2;\n");
    assert!(
        !verify_reusable_receipt(&ws, "G-VV-CG0-01", "receipt:docs/delivery/receipts/cg0_01.json", new_rev, &decls, &policy)
            .expect("source invalidation")
    );
}

#[test]
fn rust_and_python_exec_input_digests_match_byte_for_byte_and_logs_validate() {
    let root = repo_root();

    // 1. Verify registries/non_deletion.toml covers registries/gate_inputs.toml
    let inv_text = fs::read_to_string(root.join(xtask::ratchet::non_deletion::INVENTORY))
        .expect("read non_deletion.toml");
    let inv = xtask::ratchet::non_deletion::parse_inventory(&inv_text)
        .expect("parse non_deletion.toml");
    assert!(
        inv.keys().any(|pat| xtask::ratchet::non_deletion::covers(pat, GATE_INPUTS_PATH)),
        "registries/non_deletion.toml MUST cover {GATE_INPUTS_PATH}"
    );

    // 2. Compare Rust `dump_exec_inputs_json` vs Python `verify_index.py --dump-exec-inputs` byte-for-byte
    let rust_json = dump_exec_inputs_json(&root).expect("rust dump_exec_inputs_json");
    let py_out = std::process::Command::new("python3")
        .args([
            "-I",
            root.join("docs/delivery/records/verify_index.py")
                .to_str()
                .expect("utf8"),
            "--dump-exec-inputs",
            "--repo-root",
            root.to_str().expect("utf8"),
        ])
        .output()
        .expect("run verify_index.py --dump-exec-inputs");
    assert!(
        py_out.status.success(),
        "verify_index.py --dump-exec-inputs failed: {}",
        String::from_utf8_lossy(&py_out.stderr)
    );
    let py_json = String::from_utf8(py_out.stdout).expect("utf8");
    assert_eq!(
        rust_json.trim(),
        py_json.trim(),
        "Rust and Python fchem-exec-input-v1 digests MUST match byte-for-byte across all 34 gates"
    );

    // 3. Validate all 7 emitted §56.0 bridge delivery logs via real `xtask::journey::log::validate_jsonl`
    for rel in [
        "docs/delivery/BD-027/bridge_2026_12_19.jsonl",
        "docs/delivery/BD-063/bd_063_10_exec_inputs.jsonl",
        "docs/delivery/BD-074/bd_074_07_08_hygiene.jsonl",
        "docs/delivery/BD-122/bd_122_10_11_partition.jsonl",
        "docs/delivery/BD-561/bd_561_09_verify_sent.jsonl",
        "docs/delivery/FW-71/log.jsonl",
        "docs/delivery/FW-72/log.jsonl",
    ] {
        let p = root.join(rel);
        if p.is_file() {
            let raw = fs::read_to_string(&p).expect("read jsonl");
            let verdict = xtask::journey::log::validate_jsonl(rel, &raw);
            assert!(
                verdict.is_ok(),
                "§56.0 check-log failed for {rel}: {verdict}"
            );
        }
    }
}

#[test]
fn cone_isolation_1byte_mutations_invalidate_only_dependent_gates() {
    let ws = unique_tmp_dir("cone_isolation");
    let old_rev = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let new_rev = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    write_f(&ws, "Cargo.lock", "version = 4\n");
    write_f(&ws, "Cargo.toml", "[workspace]\nmembers = [\"crates/alpha\", \"crates/beta\"]\n");
    write_f(&ws, "crates/alpha/Cargo.toml", "[package]\nname = \"alpha\"\n");
    write_f(&ws, "crates/beta/Cargo.toml", "[package]\nname = \"beta\"\n");
    write_f(&ws, "crates/alpha/src/lib.rs", "pub const A: u32 = 1;\n");
    write_f(&ws, "crates/beta/src/lib.rs", "pub const B: u32 = 1;\n");
    write_f(&ws, "registries/alpha.toml", "v = 1\n");
    write_f(&ws, "registries/beta.toml", "v = 1\n");
    write_f(&ws, "xtask/src/alpha_chk.rs", "pub fn chk_a() {}\n");
    write_f(&ws, "xtask/src/beta_chk.rs", "pub fn chk_b() {}\n");

    let gi_toml = concat!(
        "schema = \"fchem-gate-inputs-v1\"\n\n",
        "[[gate]]\n",
        "id = \"G-ALPHA\"\n",
        "inputs = [\n",
        "  \"pin:Cargo.lock\",\n",
        "  \"source:crates/alpha/\",\n",
        "  \"source:xtask/src/alpha_chk.rs\",\n",
        "  \"policy:registries/alpha.toml\",\n",
        "]\n",
        "env = { isa = \"x86_64\", host_class = \"rch-linux\" }\n\n",
        "[[gate]]\n",
        "id = \"G-BETA\"\n",
        "inputs = [\n",
        "  \"pin:Cargo.lock\",\n",
        "  \"source:crates/beta/\",\n",
        "  \"source:xtask/src/beta_chk.rs\",\n",
        "  \"policy:registries/beta.toml\",\n",
        "]\n",
        "env = { isa = \"x86_64\", host_class = \"rch-linux\" }\n",
    );
    write_f(&ws, GATE_INPUTS_PATH, gi_toml);
    let decls = parse_gate_inputs(gi_toml).expect("parse decls");

    let mut env = BTreeMap::new();
    env.insert("isa".to_owned(), "x86_64".to_owned());
    env.insert("host_class".to_owned(), "rch-linux".to_owned());

    for (gid, src, chk, reg, out_path) in [
        ("G-ALPHA", "crates/alpha/src/lib.rs", "xtask/src/alpha_chk.rs", "registries/alpha.toml", "docs/delivery/receipts/alpha.json"),
        ("G-BETA", "crates/beta/src/lib.rs", "xtask/src/beta_chk.rs", "registries/beta.toml", "docs/delivery/receipts/beta.json"),
    ] {
        let mut obs = BTreeSet::new();
        obs.insert("Cargo.lock".to_owned());
        obs.insert(src.to_owned());
        obs.insert(chk.to_owned());
        obs.insert(reg.to_owned());
        let rc = Receipt {
            gate: gid.to_owned(),
            row: gid.to_owned(),
            revision: Some(old_rev.to_owned()),
            digests: compute_digests(&ws, &decls[gid]).expect("digests"),
            observed_reads: obs,
            env: env.clone(),
            planted: "FAIL".to_owned(),
            honest: "PASS".to_owned(),
            tested_subject: None,
            target_subject: None,
            oc_envelope: None,
        };
        write_f(&ws, out_path, &render_receipt(&rc));
    }

    let policy = ExecInputReusePolicy::default();
    let check = |gid: &str, path: &str| {
        verify_reusable_receipt(&ws, gid, &format!("receipt:{path}"), new_rev, &decls, &policy)
            .expect("verify")
    };

    // Baseline: both reusable
    assert!(check("G-ALPHA", "docs/delivery/receipts/alpha.json"));
    assert!(check("G-BETA", "docs/delivery/receipts/beta.json"));

    // (a) 1-byte mutation to transitive crate alpha/src/lib.rs -> ONLY G-ALPHA flips!
    write_f(&ws, "crates/alpha/src/lib.rs", "pub const A: u32 = 2;\n");
    assert!(!check("G-ALPHA", "docs/delivery/receipts/alpha.json"));
    assert!(check("G-BETA", "docs/delivery/receipts/beta.json"));
    write_f(&ws, "crates/alpha/src/lib.rs", "pub const A: u32 = 1;\n");

    // (b) 1-byte mutation to pinned registry alpha.toml -> ONLY G-ALPHA flips!
    write_f(&ws, "registries/alpha.toml", "v = 2\n");
    assert!(!check("G-ALPHA", "docs/delivery/receipts/alpha.json"));
    assert!(check("G-BETA", "docs/delivery/receipts/beta.json"));
    write_f(&ws, "registries/alpha.toml", "v = 1\n");

    // (c) 1-byte mutation to xtask checker source alpha_chk.rs -> ONLY G-ALPHA flips!
    write_f(&ws, "xtask/src/alpha_chk.rs", "pub fn chk_a() { let _ = 1; }\n");
    assert!(!check("G-ALPHA", "docs/delivery/receipts/alpha.json"));
    assert!(check("G-BETA", "docs/delivery/receipts/beta.json"));
    write_f(&ws, "xtask/src/alpha_chk.rs", "pub fn chk_a() {}\n");

    // (d) 1-byte mutation to shared Cargo.lock -> BOTH G-ALPHA and G-BETA flip!
    write_f(&ws, "Cargo.lock", "version = 5\n");
    assert!(!check("G-ALPHA", "docs/delivery/receipts/alpha.json"));
    assert!(!check("G-BETA", "docs/delivery/receipts/beta.json"));
}

#[test]
fn fw75_11_exact_commit_gate_receipt_checks_body_digests_artefact_hash_and_row_scope() {
    use xtask::check_gates::{
        CLAIMS_PATH, G_RUNG_01_COMPONENTS, GATES_TXT_PATH, GateCheckOptions, GateDisposition,
        IsaBranch, SINGLE_ISA_RECORD, SPEC_GATES_PATH, STAGING_PATH, evaluate_workspace_with_reuse,
    };
    use xtask::journey::b3;

    let real = repo_root();
    let ws = unique_tmp_dir("fw75_11_exact_body");
    let store = unique_tmp_dir("fw75_11_store");
    for rel in [STAGING_PATH, GATES_TXT_PATH, SPEC_GATES_PATH, SINGLE_ISA_RECORD] {
        let dst = ws.join(rel);
        fs::create_dir_all(dst.parent().unwrap()).unwrap();
        fs::copy(real.join(rel), dst).unwrap();
    }
    write_f(&ws, "Cargo.lock", "version = 4\n");
    write_f(&ws, "Cargo.toml", "[workspace]\nmembers = [\"crates/fchem-elements\"]\n");
    write_f(&ws, "crates/fchem-elements/Cargo.toml", "[package]\nname = \"fchem-elements\"\n");
    write_f(&ws, "crates/fchem-elements/src/lib.rs", "pub const X: u32 = 1;\n");
    let gi_toml = concat!(
        "schema = \"fchem-gate-inputs-v1\"\n\n",
        "[[gate]]\n",
        "id = \"G-VV-CG0-04\"\n",
        "inputs = [\"pin:Cargo.lock\", \"source:crates/fchem-elements/\"]\n",
        "env = { isa = \"x86_64\", host_class = \"rch-linux\" }\n\n",
        "[[gate]]\n",
        "id = \"G-RUNG-01\"\n",
        "inputs = [\"pin:Cargo.lock\", \"source:crates/fchem-elements/\"]\n",
        "env = { isa = \"x86_64\", host_class = \"rch-linux\" }\n",
    );
    write_f(&ws, GATE_INPUTS_PATH, gi_toml);
    let decls = parse_gate_inputs(gi_toml).expect("parse decls");

    let rev = "1".repeat(40);
    let old_rev = "2".repeat(40);
    let put_store = |rc: &Receipt| -> (String, String) {
        let raw = render_receipt(rc);
        let dig = b3::digest(raw.as_bytes());
        let hex = dig.strip_prefix("b3:").expect("b3 prefix");
        fs::write(store.join(hex), raw.as_bytes()).expect("write store body");
        (dig.clone(), format!("ledger:{dig}"))
    };
    let make_rc = |gate: &str, row: &str, commit: &str| -> Receipt {
        Receipt {
            gate: gate.to_owned(),
            row: row.to_owned(),
            revision: Some(commit.to_owned()),
            digests: compute_digests(&ws, &decls[gate]).expect("digests"),
            observed_reads: BTreeSet::from(["crates/fchem-elements/src/lib.rs".to_owned(), "Cargo.lock".to_owned()]),
            env: BTreeMap::from([("isa".to_owned(), "x86_64".to_owned()), ("host_class".to_owned(), "rch-linux".to_owned())]),
            planted: "FAIL".to_owned(),
            honest: "PASS".to_owned(),
            tested_subject: None,
            target_subject: None,
            oc_envelope: None,
        }
    };

    // Collect the 29 M0 gate IDs from the real staging register.
    let base_m0: Vec<String> = evaluate_workspace_with_reuse(
        &real,
        &GateCheckOptions::default(),
        &ExecInputReusePolicy::default(),
    )
    .expect("real eval")
    .rows
    .into_iter()
    .filter(|r| r.live_phase == "M0")
    .map(|r| r.id)
    .collect();
    assert_eq!(base_m0.len(), 29);

    let write_claims = |cg04_commit: &str, cg04_dig: &str, cg04_lr: &str, rt_dig: &str, rt_lr: &str| {
        let dummy_dig = format!("b3:{}", "a".repeat(64));
        let mut entries = Vec::new();
        for gid in &base_m0 {
            if gid == "G-VV-CG0-04" {
                entries.push(format!(
                    "\"{gid}\":{{\"commit\":\"{cg04_commit}\",\"date\":\"2026-12-23\",\"method\":\"measured\",\"planted_outcome\":\"FAIL\",\"honest_outcome\":\"PASS\",\"artefact_digest\":\"{cg04_dig}\",\"last_run\":\"{cg04_lr}\",\"outcome\":\"PASS\"}}"
                ));
            } else {
                let extra = if gid == "G-VV-CG5-02" {
                    ",\"cross_isa_arm\":\"NotApplicable\""
                } else {
                    ""
                };
                entries.push(format!(
                    "\"{gid}\":{{\"commit\":\"{rev}\",\"date\":\"2026-12-23\",\"method\":\"measured\",\"planted_outcome\":\"FAIL\",\"honest_outcome\":\"PASS\",\"artefact_digest\":\"{dummy_dig}\",\"outcome\":\"PASS\"{extra}}}"
                ));
            }
        }
        let comps: Vec<String> = G_RUNG_01_COMPONENTS.iter().map(|c| format!("\"{c}\"")).collect();
        entries.push(format!(
            "\"G-RUNG-01\":{{\"outcome\":\"PASS\",\"components\":[{}],\"round_trip\":{{\"commit\":\"{rev}\",\"date\":\"2026-12-23\",\"method\":\"measured\",\"planted_outcome\":\"FAIL\",\"honest_outcome\":\"PASS\",\"artefact_digest\":\"{rt_dig}\",\"last_run\":\"{rt_lr}\",\"outcome\":\"PASS\"}}}}",
            comps.join(",")
        ));
        let body = format!(
            "{{\"schema\":\"franken-chemistry-claims-v1\",\"owner\":\"fchem-vv\",\"restrictions\":{{\"string-enum-flags\":\"test\"}},\"rows\":[],\"gate_evidence\":{{{}}}}}",
            entries.join(",")
        );
        write_f(&ws, CLAIMS_PATH, &body);
    };

    let (ok_cg04_dig, ok_cg04_lr) = put_store(&make_rc("G-VV-CG0-04", "G-VV-CG0-04", &rev));
    let (ok_rt_dig, ok_rt_lr) = put_store(&make_rc("G-RUNG-01", "G-RUNG-01", &rev));

    let opts = GateCheckOptions {
        target_rev: Some(rev.clone()),
        branch: IsaBranch::SingleIsa,
        strict_m0: true,
    };
    let exact_pol = ExecInputReusePolicy {
        require_exact_commit: true,
        receipt_store: Some(store.clone()),
        verify_git_ancestor: false,
    };
    let reuse_pol = ExecInputReusePolicy {
        require_exact_commit: false,
        receipt_store: Some(store.clone()),
        verify_git_ancestor: false,
    };

    // Honest control: valid out-of-tree ledger:b3 receipts pass in BOTH exact and reuse modes.
    write_claims(&rev, &ok_cg04_dig, &ok_cg04_lr, &ok_rt_dig, &ok_rt_lr);
    for pol in [&exact_pol, &reuse_pol] {
        let rep = evaluate_workspace_with_reuse(&ws, &opts, pol).expect("honest eval");
        assert!(rep.is_ok(), "honest failed: {}", rep.render_text());
        assert_eq!(rep.m0_met, 29);
        assert_eq!(rep.g_rung_01, GateDisposition::CriterionMet);
    }

    // Plant 1: matching SHA on a corrupted dependency digest (re-hashed so artefact_digest matches body!).
    let mut bad_digest_rc = make_rc("G-VV-CG0-04", "G-VV-CG0-04", &rev);
    bad_digest_rc
        .digests
        .insert("dependency".to_owned(), format!("b3:{}", "f".repeat(64)));
    let (p1_dig, p1_lr) = put_store(&bad_digest_rc);
    write_claims(&rev, &p1_dig, &p1_lr, &ok_rt_dig, &ok_rt_lr);
    for pol in [&exact_pol, &reuse_pol] {
        let rep = evaluate_workspace_with_reuse(&ws, &opts, pol).expect("plant1 eval");
        assert!(!rep.is_ok(), "Plant 1 must fail even with matching commit SHA");
        assert_eq!(rep.m0_met, 28, "Plant 1 must not count tampered gate as met");
        assert_eq!(rep.m0_not_met, 1);
        assert!(
            rep.findings.iter().any(|f| {
                f.rule == "invalid-gate-receipt"
                    && f.gate_id == "G-VV-CG0-04"
                    && f.detail.contains("dependency")
            }),
            "{:?}",
            rep.findings
        );
    }

    // Plant 2: swapped quantity-row receipt (gate == G-VV-CG0-04, row == composition-closure, valid digests & SHA!).
    let swapped_rc = make_rc("G-VV-CG0-04", "composition-closure", &rev);
    let (p2_dig, p2_lr) = put_store(&swapped_rc);
    write_claims(&rev, &p2_dig, &p2_lr, &ok_rt_dig, &ok_rt_lr);
    for pol in [&exact_pol, &reuse_pol] {
        let rep = evaluate_workspace_with_reuse(&ws, &opts, pol).expect("plant2 eval");
        assert!(!rep.is_ok(), "Plant 2 must reject swapped quantity-row receipt");
        assert_eq!(rep.m0_met, 28);
        assert_eq!(rep.m0_not_met, 1);
        assert!(
            rep.findings.iter().any(|f| {
                f.rule == "invalid-gate-receipt"
                    && f.gate_id == "G-VV-CG0-04"
                    && f.detail.contains("swapped gate/quantity receipt")
            }),
            "{:?}",
            rep.findings
        );
    }

    // Plant 3: recorded artefact_digest differs from receipt body bytes at last_run.
    write_claims(&rev, &format!("b3:{}", "9".repeat(64)), &ok_cg04_lr, &ok_rt_dig, &ok_rt_lr);
    let rep3 = evaluate_workspace_with_reuse(&ws, &opts, &exact_pol).expect("plant3 eval");
    assert!(!rep3.is_ok());
    assert_eq!(rep3.m0_met, 28);
    assert!(
        rep3.findings
            .iter()
            .any(|f| f.rule == "invalid-gate-receipt" && f.detail.contains("body digest")),
        "{:?}",
        rep3.findings
    );

    // Plant 4: G-RUNG-01 round_trip swapped row refuses and blocks G-RUNG-01 bundle.
    let swapped_rt = make_rc("G-RUNG-01", "some-quantity-row", &rev);
    let (p4_dig, p4_lr) = put_store(&swapped_rt);
    write_claims(&rev, &ok_cg04_dig, &ok_cg04_lr, &p4_dig, &p4_lr);
    let rep4 = evaluate_workspace_with_reuse(&ws, &opts, &exact_pol).expect("plant4 eval");
    assert!(!rep4.is_ok());
    assert_eq!(rep4.g_rung_01, GateDisposition::CriterionNotMet);
    assert!(
        rep4.findings
            .iter()
            .any(|f| f.rule == "invalid-gate-receipt" && f.gate_id == "G-RUNG-01"),
        "{:?}",
        rep4.findings
    );

    // Plant 5: --require-exact-commit forbids carry of an older-commit receipt while reuse allows it.
    let (old_dig, old_lr) = put_store(&make_rc("G-VV-CG0-04", "G-VV-CG0-04", &old_rev));
    write_claims(&old_rev, &old_dig, &old_lr, &ok_rt_dig, &ok_rt_lr);
    let rep_exact_old = evaluate_workspace_with_reuse(&ws, &opts, &exact_pol).expect("exact old");
    assert!(!rep_exact_old.is_ok());
    assert_eq!(rep_exact_old.m0_pending, 1);
    let rep_reuse_old = evaluate_workspace_with_reuse(&ws, &opts, &reuse_pol).expect("reuse old");
    assert!(rep_reuse_old.is_ok(), "{}", rep_reuse_old.render_text());
    assert_eq!(rep_reuse_old.m0_met, 29);

    // FW-75.09: the exit report needs receipt status separately from the final disposition.
    let cg = "G-VV-CG0-04";
    let trip = "G-RUNG-01/round-trip";
    let pending = &rep_exact_old.leaves[cg];
    assert_eq!(pending.disposition, GateDisposition::Pending);
    assert_eq!(pending.receipt, "stale");
    assert!(pending.reason.contains("exact commit"));
    assert_eq!(rep_exact_old.g_rung_01, GateDisposition::Pending);
    assert_eq!(rep_reuse_old.leaves[cg].receipt, "carried");
    assert_eq!(rep_reuse_old.leaves[trip].receipt, "exact");
    assert_eq!(rep_reuse_old.leaves.len(), 30);
    let rendered = rep_reuse_old.render_json();
    let doc = xtask::json::parse_json_strict(&rendered).unwrap();
    let obj = doc.as_object().unwrap();
    assert_eq!(obj["target_rev"].as_str(), Some(rev.as_str()));
    assert_eq!(obj["receipt_store"].as_str(), store.to_str());
    let leaves = obj["leaves"].as_object().unwrap();
    assert_eq!(leaves[cg].as_object().unwrap()["receipt"].as_str(), Some("carried"));
    assert_eq!(leaves[trip].as_object().unwrap()["disposition"].as_str(), Some("CriterionMet"));
    assert_eq!(rep3.leaves[cg].receipt, "invalid");
    assert_eq!(rep4.leaves[trip].receipt, "invalid");

    // Change this leaf alone. The nested round trip's bytes and date stay fixed.
    let mut wrong = make_rc(cg, cg, &old_rev);
    wrong.digests.insert("dependency".into(), format!("b3:{}", "e".repeat(64)));
    let (wrong_dig, wrong_lr) = put_store(&wrong);
    write_claims(&old_rev, &wrong_dig, &wrong_lr, &ok_rt_dig, &ok_rt_lr);
    let stale = evaluate_workspace_with_reuse(&ws, &opts, &reuse_pol).unwrap();
    assert_eq!(stale.leaves[cg].receipt, "stale");
    assert!(stale.leaves[cg].reason.contains("dependency"));
    assert_eq!(stale.leaves[trip], rep_reuse_old.leaves[trip]);
    assert_eq!(stale.g_rung_01, GateDisposition::Pending);
    for (planted, honest) in [("PASS", "PASS"), ("FAIL", "FAIL")] {
        let mut failed = make_rc(cg, cg, &old_rev);
        failed.planted = planted.into();
        failed.honest = honest.into();
        let (dig, lr) = put_store(&failed);
        write_claims(&old_rev, &dig, &lr, &ok_rt_dig, &ok_rt_lr);
        let report = evaluate_workspace_with_reuse(&ws, &opts, &reuse_pol).unwrap();
        assert_eq!(report.leaves[cg].receipt, "invalid");
        assert_eq!(report.g_rung_01, GateDisposition::CriterionNotMet);
    }

    write_claims(&rev, &ok_cg04_dig, &ok_cg04_lr, &ok_rt_dig, &ok_rt_lr);
    let complete = fs::read_to_string(ws.join(CLAIMS_PATH)).unwrap();
    for key in [cg, trip] {
        let lr = if key == cg { &ok_cg04_lr } else { &ok_rt_lr };
        let missing = complete.replace(&format!(",\"last_run\":\"{lr}\""), "");
        assert_ne!(complete, missing);
        write_f(&ws, CLAIMS_PATH, &missing);
        let result = evaluate_workspace_with_reuse(&ws, &opts, &exact_pol).unwrap();
        assert_eq!(result.leaves[key].receipt, "missing");
        assert_eq!(result.g_rung_01, GateDisposition::Pending);
    }
    for (from, to) in [
        ("\"components\":[", "\"components\":[\"G-VV-CG0-04\","),
        ("\"components\":[", "\"components\":[\"G-VV-CG3-04\","),
        ("\"round_trip\":", "\"honest_outcome\":\"FAIL\",\"round_trip\":"),
        ("\"outcome\":\"PASS\",\"components\"", "\"outcome\":\"FAIL\",\"components\""),
    ] {
        let malformed = complete.replace(from, to);
        assert_ne!(complete, malformed);
        write_f(&ws, CLAIMS_PATH, &malformed);
        let result = evaluate_workspace_with_reuse(&ws, &opts, &reuse_pol).unwrap();
        assert_eq!(result.leaves[trip].receipt, "exact");
        assert_eq!(result.g_rung_01, GateDisposition::CriterionNotMet);
    }
}
