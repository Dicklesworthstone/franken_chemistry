#![forbid(unsafe_code)]
//! BD-063 (`BD-063.01`, `BD-063.05`, `BD-063.06`): 74-row G-VV CG staging register parity
//! (`29 M0 + 18 M1 + 17 M2 + 10 M3 = 74`, D-013), 29-gate M0 `gate_evidence` record-set
//! verifier, `single-isa` vs `dual-isa` branch handling, `G-RUNG-01` bundle derivation,
//! §56.0 non-journey JSON-lines logging, and 256-case seeded monotonicity property.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use xtask::check_gates::{
    CLAIMS_PATH, EXPECTED_M0, EXPECTED_M1, EXPECTED_M2, EXPECTED_M3, EXPECTED_TOTAL,
    EvidenceRecord, G_RUNG_01_COMPONENTS, GATES_TXT_PATH, GateCheckOptions, GateDisposition,
    IsaBranch, SINGLE_ISA_RECORD, SPEC_GATES_PATH, STAGING_PATH, classify_gate_evidence,
    evaluate_g_rung_01, evaluate_workspace,
};

static CTR: AtomicU64 = AtomicU64::new(0);

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn scratch_ws_opt(label: &str, include_single_isa: bool) -> PathBuf {
    let n = CTR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("fchem_bd063_{label}_{}_{n}", std::process::id()));
    let real = repo_root();
    for rel in [
        STAGING_PATH,
        GATES_TXT_PATH,
        SPEC_GATES_PATH,
        CLAIMS_PATH,
        SINGLE_ISA_RECORD,
    ] {
        if rel == SINGLE_ISA_RECORD && !include_single_isa {
            continue;
        }
        let dst = dir.join(rel);
        std::fs::create_dir_all(dst.parent().unwrap()).unwrap();
        std::fs::copy(real.join(rel), dst).unwrap();
    }
    dir
}

fn scratch_ws(label: &str) -> PathBuf {
    scratch_ws_opt(label, true)
}

/// The frozen wedge-1 keys whose row says `"gate": "green"`, counted from the two JSON files without the tally's code.
fn green_wedge_1_rows(claims: &str) -> usize {
    use xtask::check_chem_claims::wedge_manifest::WEDGE_1_MANIFEST_PATH;
    use xtask::json::{JsonValue, parse_json_strict};
    let manifest = std::fs::read_to_string(repo_root().join(WEDGE_1_MANIFEST_PATH)).unwrap();
    let (claims, manifest) = (
        parse_json_strict(claims).unwrap(),
        parse_json_strict(&manifest).unwrap(),
    );
    let field = |value: &JsonValue, name: &str| value.as_object().unwrap()[name].clone();
    let text = |row: &JsonValue, name: &str| field(row, name).as_str().unwrap().to_owned();
    let green: Vec<String> = field(&claims, "rows")
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| text(row, "gate") == "green")
        .map(|row| {
            ["subject_family", "numerical_image", "qoi"]
                .map(|part| text(row, part))
                .join("/")
        })
        .collect();
    field(&manifest, "claim_keys")
        .as_object()
        .unwrap()
        .keys()
        .filter(|key| green.contains(key))
        .count()
}

fn full_m0_claims_json(m0_ids: &[String], rev: &str, cg5_02_cross: &str, bundle_out: &str) -> String {
    let dig = format!("b3:{}", "a".repeat(64));
    let mut entries = Vec::new();
    for gid in m0_ids {
        let extra = if gid == "G-VV-CG5-02" {
            format!(",\"cross_isa_arm\":\"{cg5_02_cross}\"")
        } else {
            String::new()
        };
        entries.push(format!(
            "\"{gid}\":{{\"commit\":\"{rev}\",\"date\":\"2026-12-05\",\"method\":\"measured\",\"planted_outcome\":\"FAIL\",\"honest_outcome\":\"PASS\",\"artefact_digest\":\"{dig}\",\"outcome\":\"PASS\"{extra}}}"
        ));
    }
    let comps: Vec<String> = G_RUNG_01_COMPONENTS.iter().map(|c| format!("\"{c}\"")).collect();
    entries.push(format!(
        "\"G-RUNG-01\":{{\"outcome\":\"{bundle_out}\",\"components\":[{}],\"round_trip\":{{\"commit\":\"{rev}\",\"date\":\"2026-12-05\",\"method\":\"measured\",\"planted_outcome\":\"FAIL\",\"honest_outcome\":\"PASS\",\"artefact_digest\":\"{dig}\",\"outcome\":\"PASS\"}}}}",
        comps.join(",")
    ));
    format!(
        "{{\"schema\":\"franken-chemistry-claims-v1\",\"owner\":\"fchem-vv\",\"restrictions\":{{\"string-enum-flags\":\"test\"}},\"rows\":[],\"gate_evidence\":{{{}}}}}",
        entries.join(",")
    )
}

#[test]
fn bd_063_honest_workspace_and_full_synthetic_m0_bundle() {
    let started = Instant::now();
    // 1. Real workspace: 74 rows (29+18+17+10), cross-file parity passes, 29/29 M0 gates + G-RUNG-01 CriterionMet.
    let rep = evaluate_workspace(&repo_root(), &GateCheckOptions::default()).expect("eval");
    assert!(rep.is_ok(), "{}", rep.render_text());
    assert_eq!(rep.total_rows, EXPECTED_TOTAL);
    assert_eq!(rep.phase_counts["M0"], EXPECTED_M0);
    assert_eq!(rep.phase_counts["M1"], EXPECTED_M1);
    assert_eq!(rep.phase_counts["M2"], EXPECTED_M2);
    assert_eq!(rep.phase_counts["M3"], EXPECTED_M3);
    assert_eq!(rep.m0_met, EXPECTED_M0);
    assert_eq!(rep.m0_pending, 0);
    assert_eq!(rep.g_rung_01, GateDisposition::CriterionMet);

    // Emit §56.0 non-journey JSON lines: 1 (BD-063.01) + 1 (BD-063.05) + 45 (BD-063.06) + 1 (BD-063.08) = 48 lines.
    let claims_raw = std::fs::read_to_string(repo_root().join(CLAIMS_PATH)).unwrap();
    assert_eq!(
        rep.wedge_1_tally,
        Some((green_wedge_1_rows(&claims_raw), 7))
    );
    let lines = rep.log_lines(started).expect("log_lines");
    assert_eq!(lines.len(), 48);
    assert!(lines[0].contains("\"bead\":\"BD-063.01\"") && lines[0].contains("\"outcome\":\"PASS\""));
    assert!(lines[1].contains("\"bead\":\"BD-063.05\"") && lines[1].contains("\"outcome\":\"PASS\""));
    assert!(lines[2..47].iter().all(|l| l.contains("\"bead\":\"BD-063.06\"") && l.contains("\"outcome\":\"PASS\"")));
    assert!(lines[47].contains("\"bead\":\"BD-063.08\"") && lines[47].contains("\"stage\":\"wedge-1-manifest\"") && lines[47].contains("\"outcome\":\"PASS\""));

    // Real workspace under --strict-m0 on single-isa passes with 29/29 M0 gates + G-RUNG-01 met.
    let strict_real = evaluate_workspace(
        &repo_root(),
        &GateCheckOptions {
            target_rev: None,
            branch: IsaBranch::SingleIsa,
            strict_m0: true,
        },
    )
    .expect("strict eval");
    assert!(strict_real.is_ok(), "{}", strict_real.render_text());

    // Scratch workspace with empty gate_evidence MUST remain 0/29 Pending and fail --strict-m0 honestly.
    let ws_empty = scratch_ws("empty_pending");
    std::fs::write(
        ws_empty.join(CLAIMS_PATH),
        "{\"schema\":\"franken-chemistry-claims-v1\",\"owner\":\"fchem-vv\",\"restrictions\":{\"string-enum-flags\":\"test\"},\"rows\":[]}",
    )
    .unwrap();
    let empty_rep = evaluate_workspace(&ws_empty, &GateCheckOptions::default()).expect("empty eval");
    assert!(empty_rep.is_ok(), "{}", empty_rep.render_text());
    assert_eq!(empty_rep.m0_met, 0);
    assert_eq!(empty_rep.m0_pending, EXPECTED_M0);
    assert_eq!(empty_rep.g_rung_01, GateDisposition::Pending);
    let strict_empty = evaluate_workspace(
        &ws_empty,
        &GateCheckOptions {
            target_rev: None,
            branch: IsaBranch::SingleIsa,
            strict_m0: true,
        },
    )
    .expect("strict empty eval");
    assert!(!strict_empty.is_ok());
    assert_eq!(strict_empty.findings.iter().filter(|f| f.rule == "m0-gate-pending").count(), 29);

    // 2. Full synthetic 29-gate HEAD-bound record set passes --strict-m0 on single-isa & dual-isa.
    let m0_ids: Vec<String> = rep
        .rows
        .iter()
        .filter(|r| r.live_phase == "M0")
        .map(|r| r.id.clone())
        .collect();
    let rev = "a".repeat(40);
    let single_json = full_m0_claims_json(&m0_ids, &rev, "NotApplicable", "PASS");
    // Cross-tool compatibility: `check-chem-claims` Registry::parse MUST accept top-level
    // `gate_evidence` and round-trip render() losslessly.
    let parsed_reg = xtask::check_chem_claims::model::Registry::parse(&single_json)
        .expect("check-chem-claims must accept optional top-level gate_evidence");
    assert_eq!(
        xtask::check_chem_claims::model::Registry::parse(&parsed_reg.render())
            .expect("rendered registry reparses"),
        parsed_reg
    );
    let ws_s = scratch_ws("honest_single_isa");
    std::fs::write(ws_s.join(CLAIMS_PATH), &single_json).unwrap();
    let rs = evaluate_workspace(
        &ws_s,
        &GateCheckOptions {
            target_rev: Some(rev.clone()),
            branch: IsaBranch::SingleIsa,
            strict_m0: true,
        },
    )
    .unwrap();
    assert!(rs.is_ok(), "{}", rs.render_text());
    assert_eq!(rs.m0_met, 29);
    assert_eq!(rs.g_rung_01, GateDisposition::CriterionMet);

    let ws_d = scratch_ws("honest_dual_isa");
    std::fs::write(ws_d.join(CLAIMS_PATH), full_m0_claims_json(&m0_ids, &rev, "PASS", "PASS")).unwrap();
    let rd = evaluate_workspace(
        &ws_d,
        &GateCheckOptions {
            target_rev: Some(rev),
            branch: IsaBranch::DualIsa,
            strict_m0: true,
        },
    )
    .unwrap();
    assert!(rd.is_ok(), "{}", rd.render_text());
    assert_eq!(rd.m0_met, 29);
    assert_eq!(rd.g_rung_01, GateDisposition::CriterionMet);

    // CLI JSON check on real workspace returns 0.
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = xtask::check_gates::run_cli(&["--json".to_owned()], &mut out, &mut err);
    assert_eq!(code, 0, "stderr: {}", String::from_utf8_lossy(&err));
    let j = String::from_utf8(out).unwrap();
    assert!(j.contains("\"verdict\":\"PASS\"") && j.contains("\"total_rows\":74"), "{j}");
}

/// The recorded evidence says 29 of 29 met, whatever commit it was measured at. Strict mode must not turn that into a
/// pass for a tree nobody named, and a named commit with no records must fail.
#[test]
fn bd_063_strict_mode_needs_a_revision() {
    let run = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = xtask::check_gates::run_cli(&args, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    };
    for args in [&["--strict-m0"][..], &["--json", "--strict-m0"]] {
        let (code, out, err) = run(args);
        assert_eq!((code, out.as_str()), (2, ""), "{args:?}");
        assert!(err.contains("--strict-m0 requires --target-rev"), "{err}");
    }
    // Refused either way: Git does not know the commit, or this tree has no Git to ask.
    let zeros = "0".repeat(40);
    let (code, out, err) = run(&["--strict-m0", "--target-rev", &zeros]);
    assert!(
        code == 1 || (code == 2 && err.contains("needs the Git history")),
        "{code}: {out}{err}"
    );
    // Without history nothing shows that a record comes from before the named commit.
    let bare = scratch_ws("no_history");
    let strict = [
        "--workspace-root",
        bare.to_str().unwrap(),
        "--strict-m0",
        "--target-rev",
        &zeros,
    ];
    let (code, out, err) = run(&strict);
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert!(err.contains("needs the Git history"), "{err}");
    // Exact-commit mode reuses nothing, so it needs no history. No record names this commit.
    let (code, out, err) = run(&[&strict[..], &["--require-exact-commit"]].concat());
    assert_eq!(code, 1, "{out}{err}");
    let (code, out, _) = run(&[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("gate records are historical"), "{out}");
}

#[test]
fn bd_063_planted_defects_are_rejected() {
    let base = evaluate_workspace(&repo_root(), &GateCheckOptions::default()).unwrap();
    let m0_ids: Vec<String> = base
        .rows
        .iter()
        .filter(|r| r.live_phase == "M0")
        .map(|r| r.id.clone())
        .collect();
    let rev = "b".repeat(40);
    let stale_rev = "c".repeat(40);

    // 1. Mis-staged row (moving one M0 gate to M1) fails phase count & exit check.
    let ws1 = scratch_ws("mis_staged");
    let st = std::fs::read_to_string(ws1.join(STAGING_PATH)).unwrap();
    std::fs::write(
        ws1.join(STAGING_PATH),
        st.replacen("live_phase = \"M0\"", "live_phase = \"M1\"", 1),
    )
    .unwrap();
    let r1 = evaluate_workspace(&ws1, &GateCheckOptions::default()).unwrap();
    assert!(r1.findings.iter().any(|f| f.rule == "phase-count-mismatch"));

    // 2. Dropped row from g_vv_staging.toml caught by BOTH gates.txt and plan/spec/gates.toml.
    let ws2 = scratch_ws("dropped_row");
    let st2 = std::fs::read_to_string(ws2.join(STAGING_PATH)).unwrap();
    let cut = st2.rfind("[[gate]]").unwrap();
    std::fs::write(ws2.join(STAGING_PATH), &st2[..cut]).unwrap();
    let r2 = evaluate_workspace(&ws2, &GateCheckOptions::default()).unwrap();
    assert!(r2.findings.iter().any(|f| f.rule == "missing-from-staging"));
    assert!(r2.findings.iter().any(|f| f.rule == "missing-vs-plan-spec"));

    // 3. Passing planted arm rejected even in non-strict mode (CGR-06 / KILL-VV-02).
    let ws3 = scratch_ws("planted_pass");
    let j3 = full_m0_claims_json(&m0_ids, &rev, "NotApplicable", "PASS")
        .replacen("\"planted_outcome\":\"FAIL\"", "\"planted_outcome\":\"PASS\"", 1);
    std::fs::write(ws3.join(CLAIMS_PATH), j3).unwrap();
    let r3 = evaluate_workspace(&ws3, &GateCheckOptions::default()).unwrap();
    assert!(r3.findings.iter().any(|f| f.rule == "planted-arm-passed"));

    // 4. Desk check claiming PASS rejected (§50.0).
    let ws4 = scratch_ws("desk_check_pass");
    let j4 = full_m0_claims_json(&m0_ids, &rev, "NotApplicable", "PASS")
        .replacen("\"method\":\"measured\"", "\"method\":\"desk_check\"", 1);
    std::fs::write(ws4.join(CLAIMS_PATH), j4).unwrap();
    let r4 = evaluate_workspace(&ws4, &GateCheckOptions::default()).unwrap();
    assert!(r4.findings.iter().any(|f| f.rule == "desk-check-claimed-pass"));

    // 5. Stale commit drops gate to Pending and fails --strict-m0 + rejects G-RUNG-01 false PASS.
    let ws5 = scratch_ws("stale_commit");
    let j5 = full_m0_claims_json(&m0_ids, &rev, "NotApplicable", "PASS")
        .replacen(&format!("\"commit\":\"{rev}\""), &format!("\"commit\":\"{stale_rev}\""), 1);
    std::fs::write(ws5.join(CLAIMS_PATH), j5).unwrap();
    let r5 = evaluate_workspace(
        &ws5,
        &GateCheckOptions {
            target_rev: Some(rev.clone()),
            branch: IsaBranch::SingleIsa,
            strict_m0: true,
        },
    )
    .unwrap();
    assert!(r5.findings.iter().any(|f| f.rule == "m0-gate-pending"));
    assert!(r5.findings.iter().any(|f| f.rule == "g-rung-01-false-pass"));

    // 6. Dual-ISA branch rejects CG5-02 cross_isa_arm = NotApplicable claiming PASS even in
    // non-strict mode (§54.0 rule 7), while honest outcome=PENDING stays Pending (fails --strict-m0).
    let ws6 = scratch_ws("dual_isa_na");
    std::fs::write(ws6.join(CLAIMS_PATH), full_m0_claims_json(&m0_ids, &rev, "NotApplicable", "PASS")).unwrap();
    let r6 = evaluate_workspace(
        &ws6,
        &GateCheckOptions {
            target_rev: Some(rev.clone()),
            branch: IsaBranch::DualIsa,
            strict_m0: false,
        },
    )
    .unwrap();
    assert!(r6.findings.iter().any(|f| f.gate_id == "G-VV-CG5-02" && f.rule == "false-pass-outcome"));

    let pending_dual = EvidenceRecord {
        commit: rev.clone(),
        date: "2026-12-05".to_owned(),
        method: "measured".to_owned(),
        planted_outcome: "FAIL".to_owned(),
        honest_outcome: "PASS".to_owned(),
        cross_isa_arm: Some("NotApplicable".to_owned()),
        artefact_digest: format!("b3:{}", "a".repeat(64)),
        declared_outcome: "PENDING".to_owned(),
    };
    let (pd_disp, pd_findings) = classify_gate_evidence(
        "G-VV-CG5-02",
        Some(&pending_dual),
        Some(&rev),
        IsaBranch::DualIsa,
        true,
    );
    assert_eq!(pd_disp, GateDisposition::Pending);
    assert!(pd_findings.is_empty());

    // 6b. Stale-commit CG5-02 record carrying FAIL or invalid cross_isa_arm still emits findings.
    let stale_bad_arm = EvidenceRecord {
        commit: stale_rev.clone(),
        cross_isa_arm: Some("FAIL".to_owned()),
        ..pending_dual.clone()
    };
    let (sb_disp, sb_findings) = classify_gate_evidence(
        "G-VV-CG5-02",
        Some(&stale_bad_arm),
        Some(&rev),
        IsaBranch::SingleIsa,
        true,
    );
    assert_eq!(sb_disp, GateDisposition::CriterionNotMet);
    assert!(sb_findings.iter().any(|f| f.rule == "cross-isa-arm-not-met"));

    // 6c. Explicitly declared FAIL on G-RUNG-01 is never silently upgraded to CriterionMet.
    let ws6c = scratch_ws("bundle_declared_fail");
    std::fs::write(ws6c.join(CLAIMS_PATH), full_m0_claims_json(&m0_ids, &rev, "NotApplicable", "FAIL")).unwrap();
    let r6c = evaluate_workspace(
        &ws6c,
        &GateCheckOptions {
            target_rev: Some(rev.clone()),
            branch: IsaBranch::SingleIsa,
            strict_m0: true,
        },
    )
    .unwrap();
    assert_eq!(r6c.g_rung_01, GateDisposition::CriterionNotMet);
    assert!(r6c.findings.iter().any(|f| f.rule == "g-rung-01-not-met"));

    // 7. Single-ISA deferral without docs/delivery/SINGLE_ISA_BRANCH.md fails closed.
    let ws7 = scratch_ws_opt("no_single_isa_doc", false);
    std::fs::write(ws7.join(CLAIMS_PATH), full_m0_claims_json(&m0_ids, &rev, "NotApplicable", "PASS")).unwrap();
    let r7 = evaluate_workspace(
        &ws7,
        &GateCheckOptions {
            target_rev: Some(rev.clone()),
            branch: IsaBranch::SingleIsa,
            strict_m0: false,
        },
    )
    .unwrap();
    assert!(r7.findings.iter().any(|f| f.rule == "missing-single-isa-branch-record"));

    // 8. Pass-2 regressions: unknown gate_evidence key & passing planted arm on an M1 gate rejected.
    let ws8 = scratch_ws("unknown_and_m1_planted");
    let dig = format!("b3:{}", "a".repeat(64));
    let j8 = format!(
        "{{\"schema\":\"franken-chemistry-claims-v1\",\"rows\":[],\"gate_evidence\":{{\
         \"G-VV-BOGUS-99\":{{\"commit\":\"{rev}\",\"date\":\"2026-12-05\",\"method\":\"measured\",\"planted_outcome\":\"FAIL\",\"honest_outcome\":\"PASS\",\"artefact_digest\":\"{dig}\",\"outcome\":\"PASS\"}},\
         \"G-VV-CG1-01\":{{\"commit\":\"{rev}\",\"date\":\"2026-12-05\",\"method\":\"measured\",\"planted_outcome\":\"PASS\",\"honest_outcome\":\"PASS\",\"artefact_digest\":\"{dig}\",\"outcome\":\"PASS\"}}\
         }}}}"
    );
    std::fs::write(ws8.join(CLAIMS_PATH), j8).unwrap();
    let r8 = evaluate_workspace(&ws8, &GateCheckOptions::default()).unwrap();
    assert!(r8.findings.iter().any(|f| f.rule == "unknown-evidence-gate-id"));
    assert!(r8.findings.iter().any(|f| f.gate_id == "G-VV-CG1-01" && f.rule == "planted-arm-passed"));

    // 9. Turn-12 Pass-1 regressions: false-pass when honest arm fails in non-strict mode,
    // whole-gate NotApplicable on CG5-02, title-case "Pending", duplicate/extra/non-string
    // G-RUNG-01 components, and duplicate JSON key rejection via parse_json_strict.
    let ws9 = scratch_ws("false_pass_and_cg5_na");
    let j9 = format!(
        "{{\"schema\":\"franken-chemistry-claims-v1\",\"owner\":\"fchem-vv\",\"restrictions\":{{\"string-enum-flags\":\"test\"}},\"rows\":[],\"gate_evidence\":{{\
         \"G-VV-CG0-01\":{{\"commit\":\"{rev}\",\"date\":\"2026-12-05\",\"method\":\"measured\",\"planted_outcome\":\"FAIL\",\"honest_outcome\":\"FAIL\",\"artefact_digest\":\"{dig}\",\"outcome\":\"PASS\"}},\
         \"G-VV-CG0-03\":{{\"commit\":\"{rev}\",\"date\":\"2026-12-05\",\"method\":\"measured\",\"planted_outcome\":\"FAIL\",\"honest_outcome\":\"PASS\",\"artefact_digest\":\"{dig}\",\"outcome\":\"Pending\"}},\
         \"G-VV-CG5-02\":{{\"commit\":\"{rev}\",\"date\":\"2026-12-05\",\"method\":\"measured\",\"planted_outcome\":\"FAIL\",\"honest_outcome\":\"PASS\",\"cross_isa_arm\":\"NotApplicable\",\"artefact_digest\":\"{dig}\",\"outcome\":\"NotApplicable\"}},\
         \"G-RUNG-01\":{{\"outcome\":\"PENDING\",\"components\":[\"G-VV-CG0-01\",99,\"G-VV-CG0-04\",\"G-VV-CG0-12\",\"G-VV-CG3-01\",\"G-VV-CG3-02\",\"G-VV-CG0-03\"],\"round_trip\":\"bad\"}}\
         }}}}"
    );
    std::fs::write(ws9.join(CLAIMS_PATH), j9).unwrap();
    let r9 = evaluate_workspace(&ws9, &GateCheckOptions::default()).unwrap();
    assert!(r9.findings.iter().any(|f| f.gate_id == "G-VV-CG0-01" && f.rule == "false-pass-outcome"));
    assert_eq!(r9.m0_dispositions["G-VV-CG0-03"], GateDisposition::Pending);
    assert!(r9.findings.iter().any(|f| f.gate_id == "G-VV-CG5-02" && f.rule == "illegal-not-applicable"));
    assert!(r9.findings.iter().any(|f| f.rule == "g-rung-01-bad-component"));
    assert!(r9.findings.iter().any(|f| f.rule == "g-rung-01-extra-component"));
    assert!(r9.findings.iter().any(|f| f.rule == "bad-round-trip-entry"));
    let log9 = r9.log_lines(Instant::now()).unwrap();
    assert!(log9[1].contains("\"bead\":\"BD-063.05\"") && log9[1].contains("\"outcome\":\"FAIL\""));

    let ws10 = scratch_ws("dup_json_key");
    let j10 = format!(
        "{{\"schema\":\"franken-chemistry-claims-v1\",\"owner\":\"fchem-vv\",\"restrictions\":{{\"string-enum-flags\":\"test\"}},\"rows\":[],\"gate_evidence\":{{\
         \"G-VV-CG0-01\":{{\"commit\":\"{rev}\",\"date\":\"2026-12-05\",\"method\":\"measured\",\"planted_outcome\":\"PASS\",\"honest_outcome\":\"PASS\",\"artefact_digest\":\"{dig}\",\"outcome\":\"PASS\"}},\
         \"G-VV-CG0-01\":{{\"commit\":\"{rev}\",\"date\":\"2026-12-05\",\"method\":\"measured\",\"planted_outcome\":\"FAIL\",\"honest_outcome\":\"PASS\",\"artefact_digest\":\"{dig}\",\"outcome\":\"PASS\"}}\
         }}}}"
    );
    std::fs::write(ws10.join(CLAIMS_PATH), j10).unwrap();
    assert!(evaluate_workspace(&ws10, &GateCheckOptions::default()).is_err());

    // 10. Turn-13 Pass-1 regression: explicitly failing desk check surfaces CriterionNotMet (not Pending).
    let failing_desk = EvidenceRecord {
        commit: rev.clone(),
        date: "2026-12-05".to_owned(),
        method: "desk_check".to_owned(),
        planted_outcome: "FAIL".to_owned(),
        honest_outcome: "FAIL".to_owned(),
        cross_isa_arm: None,
        artefact_digest: dig.clone(),
        declared_outcome: "FAIL".to_owned(),
    };
    let (fd_disp, fd_findings) =
        classify_gate_evidence("G-VV-CG0-01", Some(&failing_desk), Some(&rev), IsaBranch::SingleIsa, true);
    assert_eq!(fd_disp, GateDisposition::CriterionNotMet);
    assert!(fd_findings.is_empty());
}

#[test]
fn bd_063_property_256_seeded_evidence_and_bundle_rules() {
    let mut state: u64 = 0x0063_0001_0074;
    let mut next_u64 = || -> u64 {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let head = "d".repeat(40);
    let old = "e".repeat(40);
    let dig = format!("b3:{}", "f".repeat(64));
    for _case in 0..256 {
        let mut map = BTreeMap::new();
        let mut all_met = true;
        let mut any_not_met = false;
        for cid in G_RUNG_01_COMPONENTS {
            let r = next_u64();
            let rec = EvidenceRecord {
                commit: if (r & 1) == 0 { head.clone() } else { old.clone() },
                date: "2026-12-05".to_owned(),
                method: if (r & 2) == 0 { "measured" } else { "desk_check" }.to_owned(),
                planted_outcome: if (r & 4) == 0 { "FAIL" } else { "PASS" }.to_owned(),
                honest_outcome: if (r & 8) == 0 { "PASS" } else { "FAIL" }.to_owned(),
                cross_isa_arm: None,
                artefact_digest: dig.clone(),
                declared_outcome: "PASS".to_owned(),
            };
            let (disp, findings) = classify_gate_evidence(cid, Some(&rec), Some(&head), IsaBranch::SingleIsa, true);
            if rec.planted_outcome == "PASS" {
                assert_ne!(disp, GateDisposition::CriterionMet);
                assert!(findings.iter().any(|f| f.rule == "planted-arm-passed"));
            }
            if rec.method == "desk_check" {
                assert_ne!(disp, GateDisposition::CriterionMet);
            }
            if rec.commit != head {
                assert_ne!(disp, GateDisposition::CriterionMet);
            }
            if disp != GateDisposition::CriterionMet {
                all_met = false;
            }
            if disp == GateDisposition::CriterionNotMet {
                any_not_met = true;
            }
            map.insert(cid.to_owned(), disp);
        }
        let rt = [GateDisposition::CriterionMet, GateDisposition::Pending, GateDisposition::CriterionNotMet]
            [(next_u64() as usize) % 3];
        let bundle = evaluate_g_rung_01(&map, rt);
        if any_not_met || rt == GateDisposition::CriterionNotMet {
            assert_eq!(bundle, GateDisposition::CriterionNotMet);
        } else if all_met && rt == GateDisposition::CriterionMet {
            assert_eq!(bundle, GateDisposition::CriterionMet);
        } else {
            assert_eq!(bundle, GateDisposition::Pending);
        }
    }
}

/// FW-75.10. Emit the actual ordered answers for the independent Python
/// receipt replay. No evidence, record or claim is written by this test.
#[test]
fn fw75_10_exhaustive_rung_and_missing_leaves() {
    use GateDisposition::{CriterionMet as Met, CriterionNotMet as Miss, NotApplicable, Pending};
    use xtask::journey::b3::digest;

    const IDS: [&str; 5] = [
        "G-VV-CG0-01",
        "G-VV-CG0-04",
        "G-VV-CG0-12",
        "G-VV-CG3-01",
        "G-VV-CG3-02",
    ];
    assert_eq!(IDS, G_RUNG_01_COMPONENTS);
    let alphabet = [
        Some(Met),
        Some(Pending),
        Some(Miss),
        Some(NotApplicable),
        None,
    ];
    let run = |states: [Option<GateDisposition>; 6]| {
        let mut map = BTreeMap::from([("G-VV-CG5-01".to_owned(), Miss)]);
        for (id, state) in IDS.into_iter().zip(states) {
            if let Some(value) = state {
                map.insert(id.to_owned(), value);
            }
        }
        evaluate_g_rung_01(&map, states[5].unwrap_or(Pending))
    };

    let mut table = String::with_capacity(4096);
    for radix in [4_usize, 5] {
        let mut counts = [0_usize; 3];
        for i in 0..radix.pow(6) {
            // Lexicographic order, round trip varying fastest. The oracle
            // partitions by the number of complete and disqualifying inputs.
            let mut digits = i;
            let mut states = [None; 6];
            let (mut met, mut failed) = (0, 0);
            for value in states.iter_mut().rev() {
                let digit = digits % radix;
                *value = alphabet[digit];
                digits /= radix;
                met += usize::from(digit == 0);
                failed += usize::from(matches!(digit, 2 | 3));
            }
            let expected = match (met, failed) {
                (6, 0) => Met,
                (_, 0) => Pending,
                _ => Miss,
            };
            let actual = run(states);
            assert_eq!(actual, expected, "{states:?}");
            let slot = match actual {
                Met => 0,
                Pending => 1,
                Miss => 2,
                NotApplicable => panic!("composite inapplicable for {states:?}"),
            };
            counts[slot] += 1;
            if radix == 4 {
                table.push(['M', 'P', 'F'][slot]);
            }

            // A cycle and an adjacent swap generate all permutations. Test
            // both at every word, including mixtures of omissions and misses.
            let mut permuted = states;
            permuted.rotate_left(1);
            assert_eq!(run(permuted), actual, "rotation of {states:?}");
            permuted = states;
            permuted.swap(0, 1);
            assert_eq!(run(permuted), actual, "swap of {states:?}");
        }
        let expected = if radix == 4 {
            [1, 63, 4032]
        } else {
            [1, 728, 14896]
        };
        assert_eq!(counts, expected);
    }
    // Bind the table to the exact production evaluator and test the worker
    // compiled. A stale or partial transcript must not count as a replay.
    println!(
        "FW-75.10 dispositions {} {} {} {table}",
        digest(include_bytes!("../src/check_gates/mod.rs")),
        digest(include_bytes!("bd_063_gate_records.rs")),
        digest(table.as_bytes())
    );
}

/// BD-063.08: Frozen `docs/delivery/wedge-1-manifest.json` (KILL-VV-01 / KILL-WEDGE-06)
/// selection, deterministic digest repeat, exact-integer 50% boundary, planted refusals
/// (empty set, absent key, duplicate key, tampered `keys_blake3`, tampered denominator,
/// non-`"frozen"` value, immutable overwrite refusal), and §56.0 JSON-lines logging.
#[test]
fn bd_063_08_wedge_1_manifest_freeze_tally_and_planted_refusals() {
    use xtask::check_chem_claims::model::{GateState, Registry};
    use xtask::check_chem_claims::wedge_manifest::{
        WEDGE_1_MANIFEST_PATH, freeze_manifest, select_wedge_1_keys, tally_manifest,
    };

    let started = Instant::now();
    let root = repo_root();
    let claims_raw = std::fs::read_to_string(root.join(CLAIMS_PATH)).unwrap();
    let reg = Registry::parse(&claims_raw).unwrap();

    // 1. The committed frozen manifest passes integrity, and its tally follows the registry's rows.
    let committed_raw = std::fs::read_to_string(root.join(WEDGE_1_MANIFEST_PATH)).unwrap();
    let live_tally = tally_manifest(&reg, &committed_raw).expect("committed wedge manifest valid");
    assert_eq!(live_tally.kill_vv_01.denominator, 7);
    let live_green = green_wedge_1_rows(&claims_raw);
    assert_eq!(live_tally.kill_vv_01.green_count, live_green);
    assert_eq!(
        live_tally.kill_vv_01.fired,
        live_green < 4,
        "4 of 7 is the first count at or over one half"
    );
    let mut ungated = reg.clone();
    for row in &mut ungated.rows {
        row.gate = GateState::Ungated;
    }
    let none = tally_manifest(&ungated, &committed_raw).unwrap().kill_vv_01;
    assert_eq!((none.green_count, none.denominator), (0, 7));
    assert!(none.fired);
    assert_eq!(none.test_disposition, "CriterionNotMet");
    assert_eq!(none.scientific_conclusion, "Inconclusive");
    assert_eq!(none.portfolio_action, "Shelve");
    assert!(none.reentry_criterion.is_some());

    // 2. Reproduce the original freeze from 0e423b441d858d523287a32b2accc476eb91f647:fchem-claims.json.
    // The manifest authenticates these exact bytes. The live registry has since acquired new rows.
    let frozen_raw = include_str!("fixtures/wedge-1-at-freeze.json");
    let frozen = Registry::parse(frozen_raw).unwrap();
    let keys = select_wedge_1_keys(&frozen);
    assert_eq!(keys.len(), 7);
    let (json_a, dig_a) = freeze_manifest(&frozen, frozen_raw, &keys, "2026-12-09").unwrap();
    let mut reversed = keys.clone();
    reversed.reverse();
    let (json_b, dig_b) = freeze_manifest(&frozen, frozen_raw, &reversed, "2026-12-09").unwrap();
    assert_eq!(json_a, json_b);
    assert_eq!(dig_a, dig_b);
    assert_eq!(json_a, committed_raw);

    // Both newer PCM rows participate in live selection. Neither can improve the frozen score.
    let mut expected = keys.clone();
    let additions = [
        "formulation/sr0-exact-simplex/pcm-capsule-feed-mass-fraction",
        "pcm-composite/sr0-full-transition/latent-budget-j-per-kg-composite",
    ];
    expected.extend(additions.map(str::to_owned));
    expected.sort();
    assert_eq!(select_wedge_1_keys(&reg), expected);
    let mut expanded = reg.clone();
    for k in additions {
        let row = expanded.rows.iter_mut().find(|r| r.key.to_string() == k).unwrap();
        row.gate = GateState::Green;
    }
    let unchanged = tally_manifest(&expanded, &committed_raw).unwrap();
    assert_eq!(unchanged.kill_vv_01, live_tally.kill_vv_01);

    // 3. Planted refusals: empty key set, absent key, duplicate key, bad date, tampered digest/denom.
    assert!(freeze_manifest(&reg, &claims_raw, &[], "2026-12-05").is_err());
    assert!(
        freeze_manifest(&reg, &claims_raw, &["no-such/row/key".to_owned()], "2026-12-05").is_err()
    );
    let dup = vec![keys[0].clone(), keys[0].clone()];
    assert!(freeze_manifest(&reg, &claims_raw, &dup, "2026-12-05").is_err());
    assert!(freeze_manifest(&reg, &claims_raw, &keys, "2026-02-30").is_err());
    assert!(
        tally_manifest(
            &reg,
            &committed_raw.replacen(&live_tally.keys_blake3, &format!("b3:{}", "0".repeat(64)), 1)
        )
        .is_err()
    );
    assert!(tally_manifest(&reg, &committed_raw.replacen("\"denominator\": 7", "\"denominator\": 6", 1)).is_err());
    assert!(tally_manifest(&reg, &committed_raw.replacen(": \"frozen\"", ": \"mutable\"", 1)).is_err());
    // Reject newline/non-canonical key injection in parse_manifest (blocks keys_digest collision).
    let bad_nl_key = format!(
        "{{\"schema\":\"fchem.wedge-manifest.v1\",\"bead\":\"BD-063.08\",\"kill_id\":\"KILL-VV-01\",\"target_gate\":\"G-WEDGE-01\",\"frozen_on\":\"2026-12-05\",\"selection_rule\":\"x\",\"denominator\":1,\"claims_blake3\":\"{}\",\"keys_blake3\":\"{}\",\"claim_keys\":{{\"a/b/c\\nd/e/f\":\"frozen\"}}}}",
        xtask::journey::b3::digest(claims_raw.as_bytes()),
        xtask::check_chem_claims::wedge_manifest::keys_digest(&["a/b/c\nd/e/f".to_owned()])
    );
    assert!(xtask::check_chem_claims::wedge_manifest::parse_manifest(&bad_nl_key).is_err());

    // 4. Dropped claim row from fchem-claims.json fails both tally_manifest and check-gates.
    let mut shrunk = reg.clone();
    shrunk.rows.retain(|r| r.key.to_string() != keys[0]);
    assert!(tally_manifest(&shrunk, &committed_raw).is_err());
    let ws = scratch_ws("tampered_wedge_manifest");
    std::fs::create_dir_all(ws.join("docs/delivery")).unwrap();
    std::fs::write(
        ws.join(WEDGE_1_MANIFEST_PATH),
        committed_raw.replacen("\"denominator\": 7", "\"denominator\": 9", 1),
    )
    .unwrap();
    let rw = evaluate_workspace(&ws, &GateCheckOptions::default()).unwrap();
    assert!(rw.findings.iter().any(|f| f.area == "wedge-manifest" && f.rule == "invalid-wedge-manifest"));

    // 5. Exact integer >= 50% boundary (3/7 fails, 4/7 passes; 1/2 passes; 1/3 fails).
    let mut reg_mod = reg.clone();
    for (idx, k) in keys.iter().enumerate() {
        let row = reg_mod.rows.iter_mut().find(|r| r.key.to_string() == *k).unwrap();
        row.gate = if idx < 3 { GateState::Green } else { GateState::Ungated };
    }
    let t3 = tally_manifest(&reg_mod, &committed_raw).unwrap();
    assert!(t3.kill_vv_01.fired, "3/7 < 50% must fire KILL-VV-01");
    let fourth = reg_mod.rows.iter_mut().find(|r| r.key.to_string() == keys[3]).unwrap();
    fourth.gate = GateState::Green;
    let t4 = tally_manifest(&reg_mod, &committed_raw).unwrap();
    assert!(!t4.kill_vv_01.fired, "4/7 >= 50% must lift KILL-VV-01");
    assert_eq!(t4.kill_vv_01.test_disposition, "CriterionMet");
    assert_eq!(t4.kill_vv_01.portfolio_action, "Continue");
    assert!(t4.kill_vv_01.reentry_criterion.is_none());

    let (m2, _) = freeze_manifest(&reg_mod, &claims_raw, &keys[0..2], "2026-12-05").unwrap();
    // Only keys[0] is green. Start from no green rows: the live registry may already have some of these keys green.
    let mut reg_half = ungated.clone();
    reg_half.rows.iter_mut().find(|r| r.key.to_string() == keys[0]).unwrap().gate = GateState::Green;
    assert!(!tally_manifest(&reg_half, &m2).unwrap().kill_vv_01.fired, "1/2 == 50% passes");
    let (m3, _) = freeze_manifest(&reg_mod, &claims_raw, &keys[0..3], "2026-12-05").unwrap();
    assert!(tally_manifest(&reg_half, &m3).unwrap().kill_vv_01.fired, "1/3 < 50% fires");

    // 6. CLI enforces --enforce-kill-vv-01 (exit 1 below one half) and refuses mutating frozen file.
    let mut out = Vec::new();
    let mut err = Vec::new();
    let c_enf = xtask::check_chem_claims::check::run_cli(
        &[
            "--workspace-root".to_owned(),
            root.display().to_string(),
            "--claims".to_owned(),
            root.join(CLAIMS_PATH).display().to_string(),
            "--no-base".to_owned(),
            "--wedge-manifest".to_owned(),
            root.join(WEDGE_1_MANIFEST_PATH).display().to_string(),
            "--enforce-kill-vv-01".to_owned(),
        ],
        &mut out,
        &mut err,
    )
    .unwrap();
    assert!(c_enf == 1 || !live_tally.kill_vv_01.fired, "{c_enf}");

    // Forged "gate": "green" on 3/5 rows WITHOUT live receipts MUST still fail --enforce-kill-vv-01!
    let ws_forged = scratch_ws("forged_green_kill_vv_01");
    let forged_path = ws_forged.join("forged-claims.json");
    std::fs::write(&forged_path, reg_mod.render()).unwrap();
    let mut out_f = Vec::new();
    let mut err_f = Vec::new();
    let c_forged = xtask::check_chem_claims::check::run_cli(
        &[
            "--workspace-root".to_owned(),
            root.display().to_string(),
            "--claims".to_owned(),
            forged_path.display().to_string(),
            "--no-base".to_owned(),
            "--wedge-manifest".to_owned(),
            root.join(WEDGE_1_MANIFEST_PATH).display().to_string(),
            "--enforce-kill-vv-01".to_owned(),
            "--json".to_owned(),
        ],
        &mut out_f,
        &mut err_f,
    )
    .unwrap();
    assert_eq!(
        c_forged, 1,
        "forged green rows without live receipts must NEVER lift KILL-VV-01"
    );
    let forged_json = String::from_utf8(out_f).unwrap();
    assert!(
        forged_json.contains("\"kill_vv_01\"")
            && forged_json.contains("\"claims_ok\":false")
            && forged_json.contains("\"claims_check\":"),
        "combined JSON must preserve both tally and claims_check: {forged_json}"
    );

    let mut out2 = Vec::new();
    let mut err2 = Vec::new();
    let overwrite_err = xtask::check_chem_claims::check::run_cli(
        &[
            "--claims".to_owned(),
            root.join(CLAIMS_PATH).display().to_string(),
            "--freeze-wedge-manifest".to_owned(),
            root.join(WEDGE_1_MANIFEST_PATH).display().to_string(),
            "--frozen-on".to_owned(),
            "2026-12-06".to_owned(),
        ],
        &mut out2,
        &mut err2,
    );
    assert!(overwrite_err.is_err(), "cannot overwrite already-frozen manifest with different bytes");

    let line = xtask::journey::run_log::RunLine::check("BD-063.08", "wedge-1-manifest", started)
        .input("fchem_claims", xtask::journey::b3::digest(claims_raw.as_bytes()))
        .input("wedge_1_manifest", live_tally.manifest_blake3)
        .outcome("PASS")
        .render()
        .unwrap();
    assert!(line.contains("\"bead\":\"BD-063.08\"") && line.contains("\"policy\":null"));
}

/// BD-063.07: Run the real G-VV-100 phase evaluator (`xtask::plan::evaluate`) over the real
/// committed `plan/spec/` directory with both `BRANCH-SINGLE-ISA` and `BRANCH-DUAL-ISA` M0
/// manifests (honest + planted Pending/NotApplicable coercion & dead-honest-arm rejections),
/// plus live `check-chem-claims` green at HEAD, emitting §56.0 `BD-063.07` JSON lines.
#[test]
fn bd_063_07_g_vv_100_real_plan_spec_dual_and_single_isa_and_check_chem_claims() {
    use xtask::plan::evaluate::{HostCoverageManifest, PhaseExitStatus, RecordedArm, evaluate_phases};
    use xtask::plan::parse::load_spec_dir;
    use xtask::plan::status::TestDisposition;

    let started = Instant::now();
    let root = repo_root();
    let spec = load_spec_dir(&root.join("plan/spec")).expect("real plan/spec loads");

    let build_m0_arms = |include_cross_isa: bool| -> BTreeMap<String, Vec<RecordedArm>> {
        let mut map = BTreeMap::new();
        for g in spec.gates.iter().filter(|g| g.phase == "M0") {
            let mut arm_names: std::collections::BTreeSet<String> =
                g.required_arms.iter().cloned().collect();
            for c in &g.cross_isa_arms {
                arm_names.insert(c.clone());
            }
            if arm_names.is_empty() {
                arm_names.insert("default".to_owned());
            }
            let mut recs = Vec::new();
            for arm in arm_names {
                let is_cross = g.cross_isa_arms.contains(&arm);
                if is_cross && !include_cross_isa {
                    continue;
                }
                recs.push(RecordedArm {
                    arm,
                    disposition: TestDisposition::CriterionMet,
                    planted_failed: true,
                    honest_passed: true,
                    recorded_measurement: true,
                    claimed_pass_override: None,
                });
            }
            map.insert(g.id.clone(), recs);
        }
        map
    };

    // 1. Honest unrecorded M0 manifest stays Pending (never fabricates PASS from spec alone).
    let empty_m = HostCoverageManifest {
        branch: "BRANCH-SINGLE-ISA".to_owned(),
        host_isas: vec!["x86_64".to_owned()],
        claimed_capabilities: vec!["same-isa".to_owned()],
        recorded_arms: BTreeMap::new(),
    };
    let rep_empty = evaluate_phases(&spec, &empty_m);
    assert!(!rep_empty.has_blocking_violations(), "{rep_empty}");
    let m0_empty = rep_empty.phase("M0").expect("M0 phase");
    assert_eq!(m0_empty.exit_status, PhaseExitStatus::Pending);
    assert!(m0_empty.evaluated_gates.len() >= EXPECTED_M0);
    assert!(m0_empty.deferred_obligations.iter().any(|d| d.gate_id == "G-VV-CG5-02"));

    // 2. Single-ISA measured fixture passes with CG5-02 cross-isa deferred (never cross-isa pass).
    let single_m = HostCoverageManifest {
        branch: "BRANCH-SINGLE-ISA".to_owned(),
        host_isas: vec!["x86_64".to_owned()],
        claimed_capabilities: vec!["same-isa".to_owned()],
        recorded_arms: build_m0_arms(false),
    };
    let rep_single = evaluate_phases(&spec, &single_m);
    assert!(!rep_single.has_blocking_violations(), "{rep_single}");
    let m0_single = rep_single.phase("M0").expect("M0 phase");
    assert!(matches!(
        m0_single.exit_status,
        PhaseExitStatus::Passed | PhaseExitStatus::EngineeringCompleteNoEmpiricalGrant
    ));
    assert!(m0_single.deferred_obligations.iter().any(|d| d.gate_id == "G-VV-CG5-02" && d.arm == "cross-isa"));

    // 3. Dual-ISA measured fixture passes with zero deferred cross-ISA obligations on CG5-02.
    let dual_m = HostCoverageManifest {
        branch: "BRANCH-DUAL-ISA".to_owned(),
        host_isas: vec!["x86_64".to_owned(), "aarch64".to_owned()],
        claimed_capabilities: vec!["same-isa".to_owned(), "cross-isa".to_owned()],
        recorded_arms: build_m0_arms(true),
    };
    let rep_dual = evaluate_phases(&spec, &dual_m);
    assert!(!rep_dual.has_blocking_violations(), "{rep_dual}");
    let m0_dual = rep_dual.phase("M0").expect("M0 phase");
    assert!(matches!(
        m0_dual.exit_status,
        PhaseExitStatus::Passed | PhaseExitStatus::EngineeringCompleteNoEmpiricalGrant
    ));
    assert!(m0_dual.deferred_obligations.iter().all(|d| d.gate_id != "G-VV-CG5-02"));

    // 4. Planted G-VV-100 defects on real plan/spec:
    // (a) cross-isa claimed on single-ISA branch -> blocked
    let mut bad_claim = single_m.clone();
    bad_claim.claimed_capabilities.push("cross-isa".to_owned());
    assert!(evaluate_phases(&spec, &bad_claim).has_blocking_violations());

    // (b) Pending coerced to PASS via claimed_pass_override -> blocked
    let mut bad_coerce = single_m.clone();
    let arm0 = &mut bad_coerce.recorded_arms.get_mut("G-VV-CG0-01").unwrap()[0];
    arm0.disposition = TestDisposition::Pending;
    arm0.claimed_pass_override = Some(true);
    let r_coerce = evaluate_phases(&spec, &bad_coerce);
    assert!(r_coerce.has_blocking_violations());
    assert_eq!(r_coerce.phase("M0").unwrap().exit_status, PhaseExitStatus::Blocked);

    // (c) Dead honest arm counted live -> blocked
    let mut bad_honest = single_m.clone();
    bad_honest.recorded_arms.get_mut("G-VV-CG0-04").unwrap()[0].honest_passed = false;
    assert!(evaluate_phases(&spec, &bad_honest).has_blocking_violations());

    // (d) NotApplicable coerced to PASS on a required arm -> blocked (§54.0 rule 7)
    let mut bad_na = single_m.clone();
    let arm_na = &mut bad_na.recorded_arms.get_mut("G-VV-CG0-01").unwrap()[0];
    arm_na.disposition = TestDisposition::NotApplicable;
    arm_na.claimed_pass_override = Some(true);
    let r_na = evaluate_phases(&spec, &bad_na);
    assert!(r_na.has_blocking_violations());
    assert_eq!(r_na.phase("M0").unwrap().exit_status, PhaseExitStatus::Blocked);

    // 5. Live `check-chem-claims` against committed `fchem-claims.json` exits 0.
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = xtask::check_chem_claims::check::run_cli(
        &[
            "--workspace-root".to_owned(),
            root.display().to_string(),
            "--no-base".to_owned(),
        ],
        &mut out,
        &mut err,
    )
    .expect("check-chem-claims runs");
    assert_eq!(code, 0, "stderr: {}", String::from_utf8_lossy(&err));

    // 6. §56.0 non-journey JSON lines carry bead = BD-063.07 and policy = null.
    let spec_dig = xtask::journey::b3::digest(
        &std::fs::read(root.join(SPEC_GATES_PATH)).unwrap(),
    );
    for stage in ["g-vv-100/single-isa", "g-vv-100/dual-isa", "check-chem-claims"] {
        let line = xtask::journey::run_log::RunLine::check("BD-063.07", stage, started)
            .input("plan_spec_gates", spec_dig.clone())
            .outcome("PASS")
            .render()
            .unwrap();
        assert!(line.contains("\"bead\":\"BD-063.07\"") && line.contains("\"policy\":null"), "{line}");
    }
}
