//! BD-124.01 & BD-124.02: G-DATA-18 Month-4 tripwire counter (`PM-3`, `PM-6`), fail-closed audit
//! and licence filtering, R1P-095 matched-formulation-pair rules, 1,000-case reprint property,
//! §54.0 rule 3 & rule 7 dispositions (`KILL-DATA-03` + `KILL-WEDGE-09` as one event, `RISK-06`),
//! and 1,000-case random-count disposition property.

#![forbid(unsafe_code)]

mod support;

use fchem_packs::licence::LicenseTier;
use fchem_packs::manifest::tripwire::{
    AuditStatus, CurationStatus, ESTIMATED_CEILING_STATEMENT, FormulationItem, ItemOrigin,
    KillFireKind, PcmBenchmarkItem, PortfolioAction, ScientificConclusion, TestDisposition,
    TripwireCounts, TripwireManifest, UnmeasuredReason, count_tripwire, evaluate_tripwire,
    validate_tripwire_evaluation,
};
use fchem_packs::manifest::{TargetClass, UncertaintyStatus};
use fchem_packs::pack::PackId;
use std::time::Instant;
use support::{Line, Rng, b3};

const SEED_BD_124_01: u64 = 0xBD12_4001_2026_1220;
const SEED_BD_124_02: u64 = 0xBD12_4002_2026_1220;
const PROP_CASES: usize = 1_000;

fn admitted_pcm(id: &str, event: &str) -> PcmBenchmarkItem {
    PcmBenchmarkItem {
        item_id: id.to_owned(),
        pack_id: PackId::parse(&format!("fchem-pcm-{id}")).unwrap(),
        measurement_event_id: event.to_owned(),
        tier: LicenseTier::AttributedFactsBounded,
        origin: ItemOrigin::Measured,
        curation: CurationStatus::AdmittedTwoKey {
            resolution_id: format!("res-{id}"),
        },
        audit: AuditStatus::Audited {
            target_class: TargetClass::IndependentEndpoint,
            dependence_group: format!("grp-{event}"),
        },
        has_dsc: true,
        has_contact_or_effusivity: true,
    }
}

fn admitted_form(
    id: &str,
    formulation: &str,
    event: &str,
    family: &str,
    protocol: &str,
) -> FormulationItem {
    FormulationItem {
        item_id: id.to_owned(),
        formulation_id: formulation.to_owned(),
        pack_id: PackId::parse(&format!("fchem-{family}-{id}")).unwrap(),
        measurement_event_id: event.to_owned(),
        polymer_family: family.to_owned(),
        protocol_key: protocol.to_owned(),
        tier: LicenseTier::AttributedFactsBounded,
        origin: ItemOrigin::Measured,
        curation: CurationStatus::AdmittedTwoKey {
            resolution_id: format!("res-{id}"),
        },
        audit: AuditStatus::Audited {
            target_class: TargetClass::IndependentEndpoint,
            dependence_group: format!("grp-{event}"),
        },
        uncertainty: UncertaintyStatus::Stated,
    }
}

#[test]
fn bd_124_01_unit_pcm_and_matched_formulation_counter_rules() {
    let started = Instant::now();

    // 1. 4 admitted benchmarks -> (a)=4 (<5 fails); 5 -> (a)=5 (passes).
    let mut m4 = TripwireManifest::new("four-pcm");
    for i in 1..=4 {
        m4.pcm_benchmarks
            .push(admitted_pcm(&format!("b{i}"), &format!("ev-{i}")));
    }
    // Add excluded items that MUST NOT increment count (a):
    // - lacking contact/effusivity
    let mut no_eff = admitted_pcm("noeff", "ev-noeff");
    no_eff.has_contact_or_effusivity = false;
    m4.pcm_benchmarks.push(no_eff);
    // - quarantined
    let mut quar = admitted_pcm("quar", "ev-quar");
    quar.tier = LicenseTier::QuarantinedNoRedistribute;
    m4.pcm_benchmarks.push(quar);
    // - duplicate reprint sharing ev-1
    m4.pcm_benchmarks.push(admitted_pcm("reprint1", "ev-1"));
    // - unaudited (§34.1 fail-closed)
    let mut unaud = admitted_pcm("unaud", "ev-unaud");
    unaud.audit = AuditStatus::Unaudited;
    m4.pcm_benchmarks.push(unaud);
    // - synthetic oracle (NL-01)
    let mut synth = admitted_pcm("synth", "ev-synth");
    synth.origin = ItemOrigin::SyntheticOracle;
    m4.pcm_benchmarks.push(synth);
    // - unadmitted (no two-key curation)
    let mut uncur = admitted_pcm("uncur", "ev-uncur");
    uncur.curation = CurationStatus::Unadmitted;
    m4.pcm_benchmarks.push(uncur);

    let c4 = count_tripwire(&m4);
    assert_eq!(c4.admitted_pcm_benchmarks, 4, "excluded={:?}", c4.excluded);
    assert_eq!(c4.matched_formulation_pairs, 0);

    let mut m5 = m4.clone();
    m5.pcm_benchmarks.push(admitted_pcm("b5", "ev-5"));
    let c5 = count_tripwire(&m5);
    assert_eq!(c5.admitted_pcm_benchmarks, 5);

    // 2. Canonical round-trip of TripwireManifest.
    let enc = m5.encode();
    let dec = TripwireManifest::decode(&enc).expect("manifest decode");
    assert_eq!(dec.encode(), enc);

    // 3. Matched formulation-level pair rules (R1P-095):
    // 0 -> 0; 1 valid pair (2 formulations, same family, same protocol, stated uncertainty) -> 1.
    let mut mp = TripwireManifest::new("matched-pairs");
    assert_eq!(count_tripwire(&mp).matched_formulation_pairs, 0);
    mp.formulations
        .push(admitted_form("f1", "PU-A", "fev-1", "pu", "PROT-DMA-01"));
    mp.formulations
        .push(admitted_form("f2", "PU-B", "fev-2", "pu", "PROT-DMA-01"));
    assert_eq!(count_tripwire(&mp).matched_formulation_pairs, 1);

    // Pair across two polymer families -> 0.
    let mut diff_fam = TripwireManifest::new("diff-fam");
    diff_fam
        .formulations
        .push(admitted_form("f1", "PU-A", "fev-1", "pu", "PROT-DMA-01"));
    diff_fam
        .formulations
        .push(admitted_form("f2", "PE-B", "fev-2", "pe", "PROT-DMA-01"));
    assert_eq!(count_tripwire(&diff_fam).matched_formulation_pairs, 0);

    // Pair under two protocol keys -> 0.
    let mut diff_proto = TripwireManifest::new("diff-proto");
    diff_proto
        .formulations
        .push(admitted_form("f1", "PU-A", "fev-1", "pu", "PROT-DMA-01"));
    diff_proto
        .formulations
        .push(admitted_form("f2", "PU-B", "fev-2", "pu", "PROT-DSC-01"));
    assert_eq!(count_tripwire(&diff_proto).matched_formulation_pairs, 0);

    // Member lacking stated uncertainty -> 0.
    let mut unstated = TripwireManifest::new("unstated");
    unstated
        .formulations
        .push(admitted_form("f1", "PU-A", "fev-1", "pu", "PROT-DMA-01"));
    let mut f2_u = admitted_form("f2", "PU-B", "fev-2", "pu", "PROT-DMA-01");
    f2_u.uncertainty = UncertaintyStatus::Unstated;
    unstated.formulations.push(f2_u);
    assert_eq!(count_tripwire(&unstated).matched_formulation_pairs, 0);

    // Member quarantined or unadmitted or unaudited -> 0.
    for defect in ["quarantined", "unadmitted", "unaudited"] {
        let mut bad = TripwireManifest::new(defect);
        bad.formulations
            .push(admitted_form("f1", "PU-A", "fev-1", "pu", "PROT-DMA-01"));
        let mut f2 = admitted_form("f2", "PU-B", "fev-2", "pu", "PROT-DMA-01");
        match defect {
            "quarantined" => f2.tier = LicenseTier::QuarantinedNoRedistribute,
            "unadmitted" => f2.curation = CurationStatus::Unadmitted,
            _ => f2.audit = AuditStatus::Unaudited,
        }
        bad.formulations.push(f2);
        assert_eq!(
            count_tripwire(&bad).matched_formulation_pairs,
            0,
            "defect {defect} must contribute zero matched pairs"
        );
    }

    let line = Line::check("BD-124.01", "tripwire-counter-unit", started)
        .input("manifest", c5.manifest_digest_b3)
        .extra("pcm_count", c5.admitted_pcm_benchmarks.to_string())
        .extra("matched_pairs", "1".to_owned())
        .render();
    assert!(line.contains("\"bead\":\"BD-124.01\""));
}

/// Property (§56.0 rule 3): seeded generator draws 1,000 fixture MVC-0 manifests (mix of admitted,
/// quarantined, unaudited, and synthetic items) and appends 1..=3 reprints of admitted benchmarks
/// sharing their measurement event; count (a) NEVER changes.
#[test]
fn bd_124_01_property_adding_reprints_never_changes_count_a_1000_cases() {
    let started = Instant::now();
    let mut rng = Rng::new(SEED_BD_124_01);

    for case in 0..PROP_CASES {
        let mut manifest = TripwireManifest::new(format!("prop-{case}"));
        let n_items = 2 + (rng.below(10) as usize);
        let mut admitted_events = Vec::new();

        for i in 0..n_items {
            let mut item = admitted_pcm(&format!("c{case}i{i}"), &format!("ev-{case}-{i}"));
            match rng.below(5) {
                0 => {
                    admitted_events.push(item.measurement_event_id.clone());
                }
                1 => item.tier = LicenseTier::QuarantinedNoRedistribute,
                2 => item.audit = AuditStatus::Unaudited,
                3 => item.origin = ItemOrigin::SyntheticOracle,
                _ => item.has_contact_or_effusivity = false,
            }
            manifest.pcm_benchmarks.push(item);
        }
        if admitted_events.is_empty() {
            let item = admitted_pcm(&format!("c{case}base"), &format!("ev-{case}-base"));
            admitted_events.push(item.measurement_event_id.clone());
            manifest.pcm_benchmarks.push(item);
        }

        let before = count_tripwire(&manifest);
        let n_reprints = 1 + (rng.below(3) as usize);
        let mut with_reprints = manifest.clone();
        for r in 0..n_reprints {
            let ev = &admitted_events[(rng.below(admitted_events.len() as u64)) as usize];
            with_reprints
                .pcm_benchmarks
                .push(admitted_pcm(&format!("c{case}rep{r}"), ev));
        }
        let after = count_tripwire(&with_reprints);
        assert_eq!(
            before.admitted_pcm_benchmarks,
            after.admitted_pcm_benchmarks,
            "seed={SEED_BD_124_01:#x} case={case}: reprint changed count (a) from {} to {}",
            before.admitted_pcm_benchmarks,
            after.admitted_pcm_benchmarks
        );
    }

    let line = Line::check("BD-124.01", "reprint-invariance-property-1000", started)
        .seed(SEED_BD_124_01)
        .input("cases", b3(format!("cases={PROP_CASES}").as_bytes()))
        .render();
    assert!(line.contains("\"bead\":\"BD-124.01\""));
}

fn synthetic_counts(a: usize, b: usize) -> TripwireCounts {
    TripwireCounts {
        manifest_name: format!("synth-a{a}-b{b}"),
        manifest_digest_b3: b3(format!("a={a};b={b}").as_bytes()),
        admitted_pcm_benchmarks: a,
        counted_pcm_events: (0..a).map(|i| format!("ev-{i}")).collect(),
        matched_formulation_pairs: b,
        excluded: vec![],
    }
}

#[test]
fn bd_124_02_unit_dispositions_kill_linkage_unmeasured_and_rule7_rejections() {
    let started = Instant::now();

    // 1. (a)=5, (b)=1 -> G-DATA-18 CriterionMet, both kills NOT-FIRED (CriterionMet, Inconclusive, Continue), no RISK-06.
    let e51 = evaluate_tripwire(Some(synthetic_counts(5, 1)), UnmeasuredReason::NoManifest);
    validate_tripwire_evaluation(&e51).expect("valid e51");
    assert_eq!(e51.g_data_18.test_disposition, TestDisposition::CriterionMet);
    assert!(!e51.pm3_fired && !e51.pm6_fired && !e51.risk_06_proxy_transfer_warning);
    assert_eq!(e51.kill_data_03.fire_kind, KillFireKind::NotFired);
    assert_eq!(e51.kill_wedge_09.fire_kind, KillFireKind::NotFired);
    assert_eq!(e51.kill_data_03.status.portfolio_action, PortfolioAction::Continue);
    assert_eq!(e51.kill_data_03.status, e51.kill_wedge_09.status);

    // 2. (a)=4, (b)=1 -> MEASURED-MISS on both kills as one event (CriterionNotMet, Inconclusive, Shelve), no RISK-06.
    let e41 = evaluate_tripwire(Some(synthetic_counts(4, 1)), UnmeasuredReason::NoManifest);
    validate_tripwire_evaluation(&e41).expect("valid e41");
    assert_eq!(e41.g_data_18.test_disposition, TestDisposition::CriterionNotMet);
    assert!(e41.pm3_fired && !e41.pm6_fired && !e41.risk_06_proxy_transfer_warning);
    assert_eq!(e41.kill_data_03.fire_kind, KillFireKind::MeasuredMiss);
    assert_eq!(e41.kill_wedge_09.fire_kind, KillFireKind::MeasuredMiss);
    assert_eq!(e41.kill_data_03.status.test_disposition, TestDisposition::CriterionNotMet);
    assert_eq!(e41.kill_data_03.status.scientific_conclusion, ScientificConclusion::Inconclusive);
    assert_eq!(e41.kill_data_03.status.portfolio_action, PortfolioAction::Shelve);
    assert_eq!(e41.kill_data_03.status, e41.kill_wedge_09.status);
    assert!(e41.kill_wedge_09.fallback_text.contains("F-E2 unscored"));
    assert!(e41.kill_wedge_09.fallback_text.contains("capped at tooling correctness"));

    // 3. (a)=5, (b)=0 -> G-DATA-18 CriterionNotMet, both kills NOT-FIRED, RISK-06 warning SET.
    let e50 = evaluate_tripwire(Some(synthetic_counts(5, 0)), UnmeasuredReason::NoManifest);
    validate_tripwire_evaluation(&e50).expect("valid e50");
    assert_eq!(e50.g_data_18.test_disposition, TestDisposition::CriterionNotMet);
    assert!(!e50.pm3_fired && e50.pm6_fired && e50.risk_06_proxy_transfer_warning);
    assert_eq!(e50.kill_data_03.fire_kind, KillFireKind::NotFired);
    assert_eq!(e50.kill_wedge_09.fire_kind, KillFireKind::NotFired);

    // 4. No count by month 4 -> G-DATA-18 Pending (NEVER CriterionMet), kills UNMEASURED-KILLED with Unavailable/OperationallyBlocked.
    for (reason, expected_disp) in [
        (UnmeasuredReason::NoManifest, TestDisposition::Unavailable),
        (UnmeasuredReason::CountBlocked, TestDisposition::OperationallyBlocked),
    ] {
        let eu = evaluate_tripwire(None, reason);
        validate_tripwire_evaluation(&eu).expect("valid unmeasured");
        assert_eq!(eu.g_data_18.test_disposition, TestDisposition::Pending);
        assert_ne!(eu.g_data_18.test_disposition, TestDisposition::CriterionMet);
        assert_eq!(eu.kill_data_03.fire_kind, KillFireKind::UnmeasuredKilled);
        assert_eq!(eu.kill_data_03.status.test_disposition, expected_disp);
        assert_eq!(eu.kill_data_03.status, eu.kill_wedge_09.status);
        assert_eq!(eu.estimated_ceiling, ESTIMATED_CEILING_STATEMENT);
    }

    // 5. Rule-7 invalid records MUST be rejected:
    // (i) fired kill with Continue
    let mut bad_cont = e41.clone();
    bad_cont.kill_data_03.status.portfolio_action = PortfolioAction::Continue;
    bad_cont.kill_wedge_09.status.portfolio_action = PortfolioAction::Continue;
    assert!(validate_tripwire_evaluation(&bad_cont).is_err());

    // (ii) fired kill with empty fallback text
    let mut bad_empty = e41.clone();
    bad_empty.kill_data_03.fallback_text.clear();
    assert!(validate_tripwire_evaluation(&bad_empty).is_err());

    // (iii) kill with Disproven
    let mut bad_disp = e41.clone();
    bad_disp.kill_data_03.status.scientific_conclusion = ScientificConclusion::Disproven;
    bad_disp.kill_wedge_09.status.scientific_conclusion = ScientificConclusion::Disproven;
    assert!(validate_tripwire_evaluation(&bad_disp).is_err());

    // (iv) two kills carrying different values
    let mut bad_split = e41.clone();
    bad_split.kill_wedge_09.fire_kind = KillFireKind::NotFired;
    assert!(validate_tripwire_evaluation(&bad_split).is_err());

    // (v) unmeasured kill carrying Pending
    let mut bad_pend = evaluate_tripwire(None, UnmeasuredReason::NoManifest);
    bad_pend.kill_data_03.status.test_disposition = TestDisposition::Pending;
    bad_pend.kill_wedge_09.status.test_disposition = TestDisposition::Pending;
    assert!(validate_tripwire_evaluation(&bad_pend).is_err());

    let line = Line::check("BD-124.02", "dispositions-unit", started)
        .input("fixture", b3(b"bd124-02-dispositions"))
        .render();
    assert!(line.contains("\"bead\":\"BD-124.02\""));
}

/// Property (§56.0 rule 3): seeded generator draws 1,000 count pairs `(a, b)` in `0..=20` plus a
/// 10% share of "no count" cases; verifies kills fire iff `a < 5` (or unrun), `RISK-06` fires iff
/// `b == 0` (or unrun), and every evaluation passes `validate_tripwire_evaluation`.
#[test]
fn bd_124_02_property_random_counts_and_unrun_dispositions_1000_cases() {
    let started = Instant::now();
    let mut rng = Rng::new(SEED_BD_124_02);

    for case in 0..PROP_CASES {
        let is_unrun = rng.below(10) == 0;
        if is_unrun {
            let reason = if rng.below(2) == 0 {
                UnmeasuredReason::NoManifest
            } else {
                UnmeasuredReason::CountBlocked
            };
            let eval = evaluate_tripwire(None, reason);
            validate_tripwire_evaluation(&eval)
                .unwrap_or_else(|e| panic!("seed={SEED_BD_124_02:#x} case={case} unrun invalid: {e}"));
            assert_eq!(eval.g_data_18.test_disposition, TestDisposition::Pending);
            assert_eq!(eval.kill_data_03.fire_kind, KillFireKind::UnmeasuredKilled);
            assert_eq!(eval.kill_wedge_09.fire_kind, KillFireKind::UnmeasuredKilled);
            assert!(eval.risk_06_proxy_transfer_warning);
        } else {
            let a = rng.below(21) as usize;
            let b = rng.below(21) as usize;
            let eval = evaluate_tripwire(Some(synthetic_counts(a, b)), UnmeasuredReason::NoManifest);
            validate_tripwire_evaluation(&eval)
                .unwrap_or_else(|e| panic!("seed={SEED_BD_124_02:#x} case={case} a={a} b={b} invalid: {e}"));
            assert_eq!(
                eval.pm3_fired,
                a < 5,
                "seed={SEED_BD_124_02:#x} case={case} a={a} b={b}: PM-3 mismatch"
            );
            assert_eq!(
                eval.kill_data_03.fire_kind == KillFireKind::MeasuredMiss,
                a < 5
            );
            assert_eq!(eval.kill_data_03.status, eval.kill_wedge_09.status);
            assert_eq!(
                eval.risk_06_proxy_transfer_warning,
                b == 0,
                "seed={SEED_BD_124_02:#x} case={case} a={a} b={b}: RISK-06 mismatch"
            );
            assert_eq!(
                eval.g_data_18.test_disposition == TestDisposition::CriterionMet,
                a >= 5 && b >= 1
            );
        }
    }

    let line = Line::check("BD-124.02", "dispositions-property-1000", started)
        .seed(SEED_BD_124_02)
        .input("cases", b3(format!("cases={PROP_CASES}").as_bytes()))
        .render();
    assert!(line.contains("\"bead\":\"BD-124.02\""));
}
