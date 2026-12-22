//! BD-124.04: The real month-4 count over the workspace's MVC-0 `data/chemdb/` partition,
//! verified deterministic across two runs, checked via the `fchem-pack tripwire-count` CLI, and
//! logged as one §56.0 JSON-lines line (`bead = "BD-124.04"`, `journey = null`, `stage = "month4-mvc0-data-chemdb"`).

#![forbid(unsafe_code)]

mod support;

use fchem_packs::manifest::tripwire::{
    ESTIMATED_CEILING_STATEMENT, KillFireKind, PortfolioAction, ScientificConclusion,
    TestDisposition, TripwireManifest, UnmeasuredReason, count_tripwire, evaluate_tripwire,
    validate_tripwire_evaluation,
};
use std::path::Path;
use std::process::Command;
use std::time::Instant;
use support::{Line, json_str};

fn workspace_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
}

fn run_month4_once() -> (String, usize, usize, String) {
    let started = Instant::now();
    let manifest = TripwireManifest::scan_workspace_chemdb(workspace_root())
        .expect("scan live workspace data/chemdb/");
    // Confirm the live sealed corpus packs were actually read (non-vacuous).
    assert!(
        manifest.pcm_benchmarks.len() >= 2,
        "expected >= 2 raw PCM packs in data/chemdb/, found {}",
        manifest.pcm_benchmarks.len()
    );
    assert!(
        !manifest.formulations.is_empty(),
        "expected formulation rows in data/chemdb/"
    );

    let counts = count_tripwire(&manifest);
    let eval = evaluate_tripwire(Some(counts.clone()), UnmeasuredReason::NoManifest);
    validate_tripwire_evaluation(&eval).expect("valid month-4 rule-7 evaluation");

    // Both packs name a KD2 Pro or Hot Disk instrument; neither reports a contact or effusivity property.
    assert!(
        manifest
            .pcm_benchmarks
            .iter()
            .all(|p| p.has_dsc && !p.has_contact_or_effusivity)
    );

    // Fail-closed month-4 status: no two-key pair is committed for any claim of the 4 sealed packs in
    // data/chemdb/ (and only 2 raw PCM packs exist < 5),
    // so PM-3 fires KILL-DATA-03 & KILL-WEDGE-09 (MEASURED-MISS, CriterionNotMet, Inconclusive, Shelve)
    // and PM-6 sets RISK-06 proxy-transfer warning.
    assert_eq!(counts.admitted_pcm_benchmarks, 0);
    assert_eq!(counts.matched_formulation_pairs, 0);
    assert!(eval.pm3_fired && eval.pm6_fired && eval.risk_06_proxy_transfer_warning);
    assert_eq!(eval.g_data_18.test_disposition, TestDisposition::CriterionNotMet);
    assert_eq!(eval.kill_data_03.fire_kind, KillFireKind::MeasuredMiss);
    assert_eq!(eval.kill_wedge_09.fire_kind, KillFireKind::MeasuredMiss);
    assert_eq!(eval.kill_data_03.status.scientific_conclusion, ScientificConclusion::Inconclusive);
    assert_eq!(eval.kill_data_03.status.portfolio_action, PortfolioAction::Shelve);
    assert_eq!(eval.kill_data_03.status, eval.kill_wedge_09.status);

    let line = Line::check("BD-124.04", "month4-mvc0-data-chemdb", started)
        .input("mvc0_manifest", counts.manifest_digest_b3.clone())
        .extra("admitted_pcm_benchmarks", counts.admitted_pcm_benchmarks.to_string())
        .extra("matched_formulation_pairs", counts.matched_formulation_pairs.to_string())
        .extra("g_data_18", json_str(eval.g_data_18.test_disposition.as_str()))
        .extra("pm3_fired", eval.pm3_fired.to_string())
        .extra("pm6_fired", eval.pm6_fired.to_string())
        .extra("kill_data_03", json_str(eval.kill_data_03.fire_kind.as_str()))
        .extra("kill_wedge_09", json_str(eval.kill_wedge_09.fire_kind.as_str()))
        .extra("risk_06_proxy_warning", eval.risk_06_proxy_transfer_warning.to_string())
        .extra("estimated_ceiling", json_str(ESTIMATED_CEILING_STATEMENT))
        .render();
    assert!(line.contains("\"bead\":\"BD-124.04\""));
    assert!(line.contains("\"journey\":null"));
    assert!(line.contains("\"stage\":\"month4-mvc0-data-chemdb\""));
    (
        line,
        counts.admitted_pcm_benchmarks,
        counts.matched_formulation_pairs,
        counts.manifest_digest_b3,
    )
}

fn strip_volatile(line: &str) -> String {
    let mut out = line.to_owned();
    for key in ["\"ts\":\"", "\"run\":\"", "\"elapsed_ms\":", "\"budget\":{"] {
        if let Some(pos) = out.find(key) {
            let after = &out[pos + key.len()..];
            let end_rel = if key.ends_with('"') {
                after.find('"').map(|i| i + 1)
            } else if key.ends_with('{') {
                after.find('}').map(|i| i + 1)
            } else {
                after.find([',', '}'])
            };
            if let Some(er) = end_rel {
                let end = pos + key.len() + er;
                out.replace_range(pos..end, &format!("{key}*"));
            }
        }
    }
    out
}

#[test]
fn bd_124_04_month4_count_over_real_mvc0_manifest_is_deterministic_and_cli_matches() {
    let (line1, a1, b1, digest1) = run_month4_once();
    let (line2, a2, b2, digest2) = run_month4_once();
    assert_eq!((a1, b1, &digest1), (a2, b2, &digest2));
    assert_eq!(strip_volatile(&line1), strip_volatile(&line2));

    // Confirm the `fchem-pack tripwire-count --root <ws>` CLI produces the exact same digest and counts.
    let bin = env!("CARGO_BIN_EXE_fchem-pack");
    let out = Command::new(bin)
        .args(["tripwire-count", "--root"])
        .arg(workspace_root())
        .output()
        .expect("run fchem-pack tripwire-count");
    assert!(
        out.status.success(),
        "fchem-pack tripwire-count failed: stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains(&format!("manifest_digest\t{digest1}")), "stdout:\n{stdout}");
    assert!(stdout.contains("admitted_pcm_benchmarks\t0"), "stdout:\n{stdout}");
    assert!(stdout.contains("matched_formulation_pairs\t0"), "stdout:\n{stdout}");
    assert!(stdout.contains("g_data_18\tCriterionNotMet"), "stdout:\n{stdout}");
    assert!(stdout.contains("kill_data_03\tMEASURED-MISS\tCriterionNotMet\tInconclusive\tShelve"), "stdout:\n{stdout}");
    assert!(stdout.contains("kill_wedge_09\tMEASURED-MISS\tCriterionNotMet\tInconclusive\tShelve"), "stdout:\n{stdout}");
    assert!(stdout.contains("risk_06_proxy_warning\ttrue"), "stdout:\n{stdout}");
    assert!(stdout.contains("Estimated ceiling in force"), "stdout:\n{stdout}");
}
