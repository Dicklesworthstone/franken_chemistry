//! `BD-452.07`: `G-CLM-73` shared-anchor and independent-anchors arms in both directions
//! (`§6.7`, `§6.9`, `§47.5 CGR-06`, `§48.2`, `§50.2`).
//!
//! - Shared anchor (`â = a + b, ĉ = c + b`, `σ_b = 10 K`, `σ_a = σ_c = 0.5 K`):
//!   - Planted `anchor-as-independent`: fails the `0.71 K` check (`SD = 10.01 K` / `14.16 K`).
//!   - Honest: `SD(â − ĉ) = 0.71 K` where the graph shows `b` shared.
//! - Independent anchors (`b1, b2`, `10 K` each):
//!   - Planted `independent-cancelled`: cancels two independent anchors (`0.71 K`), fails `14.16 K`.
//!   - Honest: `SD(â − ĉ) = 14.16 K`.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::budget::{
    BudgetUnit, DerivedTerm, SensitivityRef, SourceContribution, SourceGraph, SourceNode,
    SourceScope, UncertaintyKind, UncertaintySourceId, compile_derived,
};
use std::time::Instant;
use support::{CheckLine, b3, maybe_emit_bd452_log_line};

fn sid(name: &str) -> UncertaintySourceId {
    UncertaintySourceId::new(name).expect("valid source id")
}

/// Planted `anchor-as-independent` arm (`G-CLM-73`, `BD-452.07`): drops the shared anchor edge
/// so the reused anchor does not cancel, producing `SD(â) = 10.01 K` / `SD(diff) = 14.16 K` and
/// failing the `0.71 K` shared-anchor criterion.
#[test]
fn g_clm_73_shared_anchor_planted_anchor_as_independent_fails() {
    let started = Instant::now();
    let k = BudgetUnit::parse("K").unwrap();
    let s1 = SensitivityRef::unit_scale(1.0, k.clone()).unwrap();

    // Planted graph edit: drops the shared anchor edge (retaining one uncancelled 10 K anchor on
    // the contrast, matching §6.9's 10.01 K figure, and splitting into two giving 14.16 K).
    let mut g_dropped = SourceGraph::new();
    let (sa, sb, sc) = (sid("noise:a"), sid("anchor:b_uncancelled"), sid("noise:c"));
    g_dropped.add_source(SourceNode::stated(sa.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 0.5).unwrap()).unwrap();
    g_dropped.add_source(SourceNode::stated(sb.clone(), SourceScope::Anchor, UncertaintyKind::StandardUncertainty, k.clone(), 10.0).unwrap()).unwrap();
    g_dropped.add_source(SourceNode::stated(sc.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 0.5).unwrap()).unwrap();
    g_dropped.add_mutually_independent(&[sa.clone(), sb.clone(), sc.clone()]).unwrap();

    // Single uncancelled anchor (10 K) + 0.5 K -> 10.0125 K (~10.01 K).
    let sd_single_uncancelled = compile_derived(
        &g_dropped,
        &[DerivedTerm::new(
            "a_hat_uncancelled",
            1.0,
            vec![
                SourceContribution::new(sa, s1.clone(), UncertaintyKind::StandardUncertainty),
                SourceContribution::new(sb, s1, UncertaintyKind::StandardUncertainty),
            ],
        )],
        &k,
    )
    .unwrap()
    .standard_sd()
    .unwrap();

    let expected_shared = 0.5_f64.sqrt(); // 0.7071 K (~0.71 K)
    if (sd_single_uncancelled - expected_shared).abs() <= 0.01 {
        panic!(
            "planted defect not detected (CGR-06): anchor-as-independent passed 0.71 K check with SD={sd_single_uncancelled:.4} K"
        );
    }
    assert!(
        (sd_single_uncancelled - 10.01).abs() < 0.01,
        "expected ~10.01 K for uncancelled anchor, got {sd_single_uncancelled:.4} K"
    );

    maybe_emit_bd452_log_line(
        &CheckLine {
            bead: "BD-452.07",
            stage: "g-clm-73/shared-anchor/planted-anchor-as-independent".to_owned(),
            inputs: vec![("fixture".to_owned(), b3(b"anchor-as-independent;sigma_b=10;sigma_n=0.5"))],
            outcome: "FAIL",
            refusal: None,
            extra: vec![
                ("computed_sd_k".to_owned(), format!("{sd_single_uncancelled:.6}")),
                ("expected_shared_sd_k".to_owned(), format!("{expected_shared:.6}")),
            ],
            started,
        }
        .render(),
    );
}

/// Honest shared-anchor control (`G-CLM-73`, `BD-452.07`): where the graph shows anchor `b` shared
/// across `â = a + b` and `ĉ = c + b`, the anchor cancels analytically and `SD(â − ĉ) = 0.71 K`.
#[test]
fn g_clm_73_shared_anchor_honest_cancels_to_0_71_k() {
    let started = Instant::now();
    let k = BudgetUnit::parse("K").unwrap();
    let s1 = SensitivityRef::unit_scale(1.0, k.clone()).unwrap();

    let mut g = SourceGraph::new();
    let (sa, sb, sc) = (sid("noise:a"), sid("anchor:b"), sid("noise:c"));
    g.add_source(SourceNode::stated(sa.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 0.5).unwrap()).unwrap();
    g.add_source(SourceNode::stated(sb.clone(), SourceScope::Anchor, UncertaintyKind::StandardUncertainty, k.clone(), 10.0).unwrap()).unwrap();
    g.add_source(SourceNode::stated(sc.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 0.5).unwrap()).unwrap();
    g.add_mutually_independent(&[sa.clone(), sb.clone(), sc.clone()]).unwrap();

    let sd = compile_derived(
        &g,
        &[
            DerivedTerm::new(
                "a_hat",
                1.0,
                vec![
                    SourceContribution::new(sa, s1.clone(), UncertaintyKind::StandardUncertainty),
                    SourceContribution::new(sb.clone(), s1.clone(), UncertaintyKind::StandardUncertainty),
                ],
            ),
            DerivedTerm::new(
                "c_hat",
                -1.0,
                vec![
                    SourceContribution::new(sc, s1.clone(), UncertaintyKind::StandardUncertainty),
                    SourceContribution::new(sb, s1, UncertaintyKind::StandardUncertainty),
                ],
            ),
        ],
        &k,
    )
    .unwrap()
    .standard_sd()
    .unwrap();
    let expected = 0.5_f64.sqrt();
    assert!(
        (sd - expected).abs() < 1e-12,
        "shared-anchor honest control failed: got {sd:.6} K expected {expected:.6} K (~0.71 K)"
    );

    maybe_emit_bd452_log_line(
        &CheckLine {
            bead: "BD-452.07",
            stage: "g-clm-73/shared-anchor/honest".to_owned(),
            inputs: vec![("fixture".to_owned(), b3(b"shared-anchor-honest;sigma_b=10;sigma_n=0.5"))],
            outcome: "PASS",
            refusal: None,
            extra: vec![("computed_sd_k".to_owned(), format!("{sd:.6}"))],
            started,
        }
        .render(),
    );
}

/// Planted `independent-cancelled` arm (`G-CLM-73`, `BD-452.07`): erroneously cancelling two
/// independent anchors yields `0.71 K`, failing the `14.16 K` check.
#[test]
fn g_clm_73_independent_anchors_planted_cancelled_fails() {
    let started = Instant::now();
    let k = BudgetUnit::parse("K").unwrap();
    let s1 = SensitivityRef::unit_scale(1.0, k.clone()).unwrap();

    // Planted bug: conflates two distinct independent anchors into one shared id so they cancel.
    let mut g_conflated = SourceGraph::new();
    let (sa, s_fake_shared, sc) = (sid("noise:a"), sid("anchor:conflated"), sid("noise:c"));
    g_conflated.add_source(SourceNode::stated(sa.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 0.5).unwrap()).unwrap();
    g_conflated.add_source(SourceNode::stated(s_fake_shared.clone(), SourceScope::Anchor, UncertaintyKind::StandardUncertainty, k.clone(), 10.0).unwrap()).unwrap();
    g_conflated.add_source(SourceNode::stated(sc.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 0.5).unwrap()).unwrap();
    g_conflated.add_mutually_independent(&[sa.clone(), s_fake_shared.clone(), sc.clone()]).unwrap();

    let sd_planted = compile_derived(
        &g_conflated,
        &[
            DerivedTerm::new(
                "a_hat",
                1.0,
                vec![
                    SourceContribution::new(sa, s1.clone(), UncertaintyKind::StandardUncertainty),
                    SourceContribution::new(s_fake_shared.clone(), s1.clone(), UncertaintyKind::StandardUncertainty),
                ],
            ),
            DerivedTerm::new(
                "c_hat",
                -1.0,
                vec![
                    SourceContribution::new(sc, s1.clone(), UncertaintyKind::StandardUncertainty),
                    SourceContribution::new(s_fake_shared, s1, UncertaintyKind::StandardUncertainty),
                ],
            ),
        ],
        &k,
    )
    .unwrap()
    .standard_sd()
    .unwrap();
    let expected_indep = 200.5_f64.sqrt(); // 14.1598 K (~14.16 K)
    if (sd_planted - expected_indep).abs() <= 0.05 {
        panic!(
            "planted defect not detected (CGR-06): independent-cancelled passed 14.16 K check with SD={sd_planted:.4} K"
        );
    }

    maybe_emit_bd452_log_line(
        &CheckLine {
            bead: "BD-452.07",
            stage: "g-clm-73/independent-anchors/planted-independent-cancelled".to_owned(),
            inputs: vec![("fixture".to_owned(), b3(b"independent-cancelled;sigma_b1=10;sigma_b2=10"))],
            outcome: "FAIL",
            refusal: None,
            extra: vec![
                ("computed_sd_k".to_owned(), format!("{sd_planted:.6}")),
                ("expected_indep_sd_k".to_owned(), format!("{expected_indep:.6}")),
            ],
            started,
        }
        .render(),
    );
}

/// Honest independent-anchors control (`G-CLM-73`, `BD-452.07`): two independent `10 K` anchors
/// plus `0.5 K` noise each yield `SD = 14.16 K` (`sqrt(2*10^2 + 2*0.5^2)`).
#[test]
fn g_clm_73_independent_anchors_honest_stays_14_16_k() {
    let started = Instant::now();
    let k = BudgetUnit::parse("K").unwrap();
    let s1 = SensitivityRef::unit_scale(1.0, k.clone()).unwrap();

    let mut g = SourceGraph::new();
    let (sa, sb1, sc, sb2) = (sid("noise:a"), sid("anchor:b1"), sid("noise:c"), sid("anchor:b2"));
    g.add_source(SourceNode::stated(sa.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 0.5).unwrap()).unwrap();
    g.add_source(SourceNode::stated(sb1.clone(), SourceScope::Anchor, UncertaintyKind::StandardUncertainty, k.clone(), 10.0).unwrap()).unwrap();
    g.add_source(SourceNode::stated(sc.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 0.5).unwrap()).unwrap();
    g.add_source(SourceNode::stated(sb2.clone(), SourceScope::Anchor, UncertaintyKind::StandardUncertainty, k.clone(), 10.0).unwrap()).unwrap();
    g.add_mutually_independent(&[sa.clone(), sb1.clone(), sc.clone(), sb2.clone()]).unwrap();

    let sd = compile_derived(
        &g,
        &[
            DerivedTerm::new(
                "a_hat",
                1.0,
                vec![
                    SourceContribution::new(sa, s1.clone(), UncertaintyKind::StandardUncertainty),
                    SourceContribution::new(sb1, s1.clone(), UncertaintyKind::StandardUncertainty),
                ],
            ),
            DerivedTerm::new(
                "c_hat",
                -1.0,
                vec![
                    SourceContribution::new(sc, s1.clone(), UncertaintyKind::StandardUncertainty),
                    SourceContribution::new(sb2, s1, UncertaintyKind::StandardUncertainty),
                ],
            ),
        ],
        &k,
    )
    .unwrap()
    .standard_sd()
    .unwrap();
    let expected = 200.5_f64.sqrt();
    assert!(
        (sd - expected).abs() < 1e-12,
        "independent-anchors honest control failed: got {sd:.6} K expected {expected:.6} K (~14.16 K)"
    );

    maybe_emit_bd452_log_line(
        &CheckLine {
            bead: "BD-452.07",
            stage: "g-clm-73/independent-anchors/honest".to_owned(),
            inputs: vec![("fixture".to_owned(), b3(b"independent-anchors-honest;sigma_b1=10;sigma_b2=10"))],
            outcome: "PASS",
            refusal: None,
            extra: vec![("computed_sd_k".to_owned(), format!("{sd:.6}"))],
            started,
        }
        .render(),
    );
}
