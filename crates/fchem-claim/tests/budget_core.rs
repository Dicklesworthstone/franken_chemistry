//! `BD-452.01`, `BD-452.02`, `BD-452.03`, and `BD-452.04` core unit & property verification suite
//! for `fchem-claim::budget` (**ADR-073**, **INV-CLM-73**, `G-CLM-73`).

#![forbid(unsafe_code)]

mod support;

use fchem_claim::budget::{
    BudgetUnit, DerivedTerm, SensitivityRef, SourceContribution, SourceGraph, SourceNode,
    SourceScope, UncertaintyKind, UncertaintySourceId, compile_budget, compile_derived,
    conjunction_bound,
};
use fchem_claim::claim::{
    ChemClaim, ClaimKey, ClaimParts, ClaimSubject, EstimatedDeclaration, MaturityLevel,
    QuantityKind, SubjectRef,
};
use fchem_claim::form::ClaimForm;
use fchem_claim::origin::ModelSource;
use fchem_claim::refs::{CandidateDesignRef, RunReceiptRef, RungId};
use fchem_claim::refusal::RefusalCode;
use fs_evidence::{Color, Evidence, NumericalCertificate, ProvenanceHash};
use std::collections::BTreeSet;
use std::time::Instant;
use support::{CheckLine, Rng, b3, json_str, master_seed, maybe_emit_bd452_log_line};

const SEED_452_01: u64 = 0xBD45_2001_0000_1000;
const SEED_452_03: u64 = 0xBD45_2003_0000_1000;
const CASES_1000: usize = 1_000;

fn sid(name: &str) -> UncertaintySourceId {
    UncertaintySourceId::new(name).expect("valid UncertaintySourceId")
}

fn emit_line(line: CheckLine) {
    maybe_emit_bd452_log_line(&line.render());
}

/// `BD-452.01`: Each `UncertaintyKind` round-trips through serialization; `ChemClaim.sources`
/// survives claim encode/decode round-trip; a claim carrying uncertainty with no sources is
/// rejected at construction.
#[test]
fn bd_452_01_kinds_and_claim_sources_round_trip_and_empty_rejected() {
    let started = Instant::now();
    for kind in UncertaintyKind::ALL {
        let bytes = kind.encode();
        let back = UncertaintyKind::decode(&bytes).expect("decode UncertaintyKind");
        assert_eq!(back, kind);
    }

    let k = BudgetUnit::parse("K").unwrap();
    let contributions = vec![
        SourceContribution::new(
            sid("anchor:dsc-ref-01"),
            SensitivityRef::unit_scale(1.0, k.clone()).unwrap(),
            UncertaintyKind::StandardUncertainty,
        ),
        SourceContribution::new(
            sid("num:interval-enclosure"),
            SensitivityRef::unit_scale(0.5, k.clone()).unwrap(),
            UncertaintyKind::DeterministicEnclosure,
        ),
        SourceContribution::new(
            sid("pred:sr1b-spread"),
            SensitivityRef::unit_scale(1.0, k.clone()).unwrap(),
            UncertaintyKind::PredictiveSpread,
        ),
        SourceContribution::new(
            sid("disc:model-fit-v1"),
            SensitivityRef::unit_scale(1.0, k.clone()).unwrap(),
            UncertaintyKind::DiscrepancySet,
        ),
    ];
    for c in &contributions {
        let back = SourceContribution::decode(&c.encode()).expect("decode SourceContribution");
        assert_eq!(&back, c);
    }

    let mut ev = Evidence::exact(300.0, ProvenanceHash(1));
    ev.numerical = NumericalCertificate::estimate(295.0, 305.0);
    let parts = ClaimParts {
        key: ClaimKey::new("glass-transition.dsc").unwrap(),
        subject: ClaimSubject {
            subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([0x11; 32])),
            checkpoint: None,
        },
        evidence: ev,
        form: ClaimForm::Absolute,
        quantity: QuantityKind::Empirical,
        provider_level: MaturityLevel::L2,
    };
    let declared = EstimatedDeclaration::new(Color::Estimated {
        estimator: "fchem:gc-tg".to_owned(),
        dispersion: 2.5,
    })
    .unwrap();
    let by = ModelSource::Rung(RungId::from_full_bytes([0x22; 32]));
    let run = RunReceiptRef::from_full_bytes([0x33; 32]);

    // A claim with finite uncertainty and empty `sources` MUST be rejected at construction.
    let err = ChemClaim::computed_with_sources(
        parts.clone(),
        by.clone(),
        run,
        declared.clone(),
        Vec::new(),
    )
    .expect_err("claim with uncertainty and no sources must refuse");
    assert_eq!(err.code, RefusalCode::UnstatedUncertainty);

    // Honest claim with all 4 UncertaintyKinds survives encode/decode round-trip intact.
    let claim = ChemClaim::computed_with_sources(parts, by, run, declared, contributions.clone())
        .expect("computed claim with explicit sources");
    assert_eq!(claim.sources(), contributions.as_slice());
    let decoded = ChemClaim::<f64>::decode(&claim.encode()).expect("decode claim with sources");
    assert_eq!(decoded, claim);
    assert_eq!(decoded.sources(), contributions.as_slice());
    // Replacing sources with empty on a claim with uncertainty also refuses.
    assert_eq!(
        claim.with_sources(Vec::new()).unwrap_err().code,
        RefusalCode::UnstatedUncertainty
    );

    emit_line(CheckLine {
        bead: "BD-452.01",
        stage: "sources-round-trip-and-empty-rejection".to_owned(),
        inputs: vec![("claim".to_owned(), b3(&decoded.encode()))],
        outcome: "PASS",
        refusal: None,
        extra: vec![("kinds_tested".to_owned(), "4".to_owned())],
        started,
    });
}

/// `BD-452.01` property (`§56.0 rule 3`): over `1,000` seeded random claims with source lists over
/// all four `UncertaintyKind`s, every source id in `ChemClaim.sources` resolves to one named source.
#[test]
fn bd_452_01_property_source_resolution_over_1000_seeded_claims() {
    let started = Instant::now();
    let seed = master_seed(SEED_452_01);
    let mut rng = Rng::new(seed);
    let k = BudgetUnit::parse("K").unwrap();

    for case in 0..CASES_1000 {
        let count = 1 + (rng.below(6) as usize);
        let mut graph = SourceGraph::new();
        let mut contribs = Vec::with_capacity(count);
        for idx in 0..count {
            let id = sid(&format!("src:case{case}:s{idx}"));
            let kind = UncertaintyKind::ALL[(rng.below(4)) as usize];
            let scope = SourceScope::ALL[(rng.below(SourceScope::ALL.len() as u64)) as usize];
            let mag = 0.05 + (rng.below(500) as f64) * 0.01;
            let sens = -2.0 + (rng.below(400) as f64) * 0.01;
            graph
                .add_source(SourceNode::stated(id.clone(), scope, kind, k.clone(), mag).unwrap())
                .unwrap();
            contribs.push(SourceContribution::new(
                id,
                SensitivityRef::unit_scale(sens, k.clone()).unwrap(),
                kind,
            ));
        }
        let mut ev = Evidence::exact(300.0, ProvenanceHash(case as u64));
        ev.numerical = NumericalCertificate::estimate(298.0, 302.0);
        let claim = ChemClaim::computed_with_sources(
            ClaimParts {
                key: ClaimKey::new("glass-transition.dsc").unwrap(),
                subject: ClaimSubject {
                    subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([
                        (case % 251) as u8;
                        32
                    ])),
                    checkpoint: None,
                },
                evidence: ev,
                form: ClaimForm::Absolute,
                quantity: QuantityKind::Empirical,
                provider_level: MaturityLevel::L2,
            },
            ModelSource::Rung(RungId::from_full_bytes([1; 32])),
            RunReceiptRef::from_full_bytes([2; 32]),
            EstimatedDeclaration::new(Color::Estimated {
                estimator: "fchem:prop-test".to_owned(),
                dispersion: 1.0,
            })
            .unwrap(),
            contribs,
        )
        .unwrap_or_else(|e| panic!("seed={seed} case={case} claim build failed: {e}"));

        let decoded = ChemClaim::<f64>::decode(&claim.encode())
            .unwrap_or_else(|e| panic!("seed={seed} case={case} decode failed: {e}"));
        let mut seen = BTreeSet::new();
        for c in decoded.sources() {
            assert!(
                graph.node(&c.source).is_some(),
                "seed={seed} case={case} source `{}` unresolved in graph",
                c.source.as_str()
            );
            assert!(
                seen.insert(c.source.clone()),
                "seed={seed} case={case} duplicate source `{}`",
                c.source.as_str()
            );
        }
    }

    emit_line(CheckLine {
        bead: "BD-452.01",
        stage: "property-source-resolution-1000".to_owned(),
        inputs: vec![
            ("seed".to_owned(), format!("seed:{seed}")),
            ("cases".to_owned(), b3(format!("cases={CASES_1000}").as_bytes())),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![("case_count".to_owned(), CASES_1000.to_string())],
        started,
    });
}

/// `BD-452.02` (`INV-CLM-73`): Exact §6.7 unit cases:
/// - Shared anchor: `SD(â) = 10.01 K`, `SD(â − ĉ) = 0.71 K` (cancels when graph shows sharing);
/// - Independent anchors: `SD(â − ĉ) = 14.16 K`;
/// - Correlation `ρ = −0.5` between two terms of SD `2` in a difference: `3.46` true vs `2.83`
///   RSS vs `4.00` conservative (and `4.00` under unknown dependence);
/// - Joint samples block yields exact sample covariance;
/// - Four uncertainty kinds kept strictly apart;
/// - Multi-path source counted once; §25.3 conjunction never tightens.
#[test]
fn bd_452_02_inv_clm_73_section_6_7_cases_kinds_apart_and_multi_path_once() {
    let started = Instant::now();
    let k = BudgetUnit::parse("K").unwrap();
    let s1 = SensitivityRef::unit_scale(1.0, k.clone()).unwrap();

    // 1. Shared anchor: â = a + b, ĉ = c + b, σ_b = 10 K, σ_a = σ_c = 0.5 K.
    let mut g_shared = SourceGraph::new();
    let (sa, sb, sc) = (sid("noise:a"), sid("anchor:b"), sid("noise:c"));
    g_shared.add_source(SourceNode::stated(sa.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 0.5).unwrap()).unwrap();
    g_shared.add_source(SourceNode::stated(sb.clone(), SourceScope::Anchor, UncertaintyKind::StandardUncertainty, k.clone(), 10.0).unwrap()).unwrap();
    g_shared.add_source(SourceNode::stated(sc.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 0.5).unwrap()).unwrap();
    g_shared.add_mutually_independent(&[sa.clone(), sb.clone(), sc.clone()]).unwrap();

    let a_hat = vec![
        SourceContribution::new(sa.clone(), s1.clone(), UncertaintyKind::StandardUncertainty),
        SourceContribution::new(sb.clone(), s1.clone(), UncertaintyKind::StandardUncertainty),
    ];
    let c_hat = vec![
        SourceContribution::new(sc.clone(), s1.clone(), UncertaintyKind::StandardUncertainty),
        SourceContribution::new(sb, s1.clone(), UncertaintyKind::StandardUncertainty),
    ];
    let b_a_hat = compile_budget(&g_shared, &a_hat, &k).unwrap();
    let sd_a_hat = b_a_hat.standard_sd().unwrap();
    assert!((sd_a_hat - 100.25_f64.sqrt()).abs() < 1e-12 && (sd_a_hat - 10.01).abs() < 0.005);

    let b_diff_shared = compile_derived(
        &g_shared,
        &[
            DerivedTerm::new("a_hat", 1.0, a_hat),
            DerivedTerm::new("c_hat", -1.0, c_hat),
        ],
        &k,
    )
    .unwrap();
    let sd_shared = b_diff_shared.standard_sd().unwrap();
    assert!((sd_shared - 0.5_f64.sqrt()).abs() < 1e-12 && (sd_shared - 0.71).abs() < 0.005);

    // 2. Independent anchors: b1 (10 K) and b2 (10 K) do NOT cancel -> 14.16 K.
    let mut g_indep = SourceGraph::new();
    let (sb1, sb2) = (sid("anchor:b1"), sid("anchor:b2"));
    g_indep.add_source(SourceNode::stated(sa.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 0.5).unwrap()).unwrap();
    g_indep.add_source(SourceNode::stated(sc.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 0.5).unwrap()).unwrap();
    g_indep.add_source(SourceNode::stated(sb1.clone(), SourceScope::Anchor, UncertaintyKind::StandardUncertainty, k.clone(), 10.0).unwrap()).unwrap();
    g_indep.add_source(SourceNode::stated(sb2.clone(), SourceScope::Anchor, UncertaintyKind::StandardUncertainty, k.clone(), 10.0).unwrap()).unwrap();
    g_indep.add_mutually_independent(&[sa.clone(), sc.clone(), sb1.clone(), sb2.clone()]).unwrap();
    let b_diff_indep = compile_derived(
        &g_indep,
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
                    SourceContribution::new(sb2, s1.clone(), UncertaintyKind::StandardUncertainty),
                ],
            ),
        ],
        &k,
    )
    .unwrap();
    let sd_indep = b_diff_indep.standard_sd().unwrap();
    assert!((sd_indep - 200.5_f64.sqrt()).abs() < 1e-12 && (sd_indep - 14.16).abs() < 0.005);

    // 3. Negative correlation ρ = -0.5 between two SD=2 terms in a difference: 3.46 vs 2.83 vs 4.00.
    let mut g_neg = SourceGraph::new();
    let (sx, sy) = (sid("term:x"), sid("term:y"));
    g_neg.add_source(SourceNode::stated(sx.clone(), SourceScope::SharedFit, UncertaintyKind::StandardUncertainty, k.clone(), 2.0).unwrap()).unwrap();
    g_neg.add_source(SourceNode::stated(sy.clone(), SourceScope::SharedFit, UncertaintyKind::StandardUncertainty, k.clone(), 2.0).unwrap()).unwrap();
    let diff_terms = [
        DerivedTerm::new("x", 1.0, vec![SourceContribution::new(sx.clone(), s1.clone(), UncertaintyKind::StandardUncertainty)]),
        DerivedTerm::new("y", -1.0, vec![SourceContribution::new(sy.clone(), s1.clone(), UncertaintyKind::StandardUncertainty)]),
    ];
    // Unknown dependence -> exact conservative bound 4.00!
    let b_unknown = compile_derived(&g_neg, &diff_terms, &k).unwrap();
    let sd_unknown = b_unknown.standard_sd().unwrap();
    assert!((sd_unknown - 4.0).abs() < 1e-12, "unknown dependence must give 4.00, got {sd_unknown}");
    // Known ρ = -0.5 -> true SD sqrt(12) = 3.4641...
    let mut g_corr = g_neg.clone();
    g_corr.add_correlation_block(vec![sx.clone(), sy.clone()], vec![vec![1.0, -0.5], vec![-0.5, 1.0]]).unwrap();
    let sd_corr = compile_derived(&g_corr, &diff_terms, &k).unwrap().standard_sd().unwrap();
    assert!((sd_corr - 12.0_f64.sqrt()).abs() < 1e-12 && (sd_corr - 3.46).abs() < 0.005);
    // Explicitly declared independent ρ = 0 -> RSS sqrt(8) = 2.8284...
    let mut g_rss = g_neg;
    g_rss.add_independent_pair(sx.clone(), sy.clone()).unwrap();
    let sd_rss = compile_derived(&g_rss, &diff_terms, &k).unwrap().standard_sd().unwrap();
    assert!((sd_rss - 8.0_f64.sqrt()).abs() < 1e-12 && (sd_rss - 2.83).abs() < 0.005);

    // 4. JointSamples block reproduces exact sample correlation (anti-correlated draws -> ρ = -1).
    let mut g_js = SourceGraph::new();
    g_js.add_source(SourceNode::stated(sx.clone(), SourceScope::SharedFit, UncertaintyKind::StandardUncertainty, k.clone(), 2.0).unwrap()).unwrap();
    g_js.add_source(SourceNode::stated(sy.clone(), SourceScope::SharedFit, UncertaintyKind::StandardUncertainty, k.clone(), 2.0).unwrap()).unwrap();
    g_js.add_joint_samples(
        vec![sx, sy],
        vec![vec![-1.0, 1.0], vec![1.0, -1.0], vec![-2.0, 2.0], vec![2.0, -2.0]],
    )
    .unwrap();
    let sd_js = compile_derived(&g_js, &diff_terms, &k).unwrap().standard_sd().unwrap();
    assert!((sd_js - 4.0).abs() < 1e-12, "perfectly anti-correlated difference has SD 4.0, got {sd_js}");

    // 5. Kinds kept strictly apart: enclosure (1.5 K) and standard uncertainty (2.0 K) NEVER summed.
    let mut g_kinds = SourceGraph::new();
    let (se, su) = (sid("enc:bound"), sid("std:noise"));
    g_kinds.add_source(SourceNode::stated(se.clone(), SourceScope::NumericalApproximation, UncertaintyKind::DeterministicEnclosure, k.clone(), 1.5).unwrap()).unwrap();
    g_kinds.add_source(SourceNode::stated(su.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 2.0).unwrap()).unwrap();
    let b_kinds = compile_budget(
        &g_kinds,
        &[
            SourceContribution::new(se, s1.clone(), UncertaintyKind::DeterministicEnclosure),
            SourceContribution::new(su, s1.clone(), UncertaintyKind::StandardUncertainty),
        ],
        &k,
    )
    .unwrap();
    assert!((b_kinds.enclosure_half_width().unwrap() - 1.5).abs() < 1e-12);
    assert!((b_kinds.standard_sd().unwrap() - 2.0).abs() < 1e-12);
    assert!(b_kinds.predictive_sd().is_none());
    assert!(b_kinds.discrepancy_bound().is_none());

    // 6. A source reachable by two DAG paths (weights 0.6 and 0.4) is counted ONCE (net 1.0 * 3.0 = 3.0 K).
    let mut g_dag = SourceGraph::new();
    let sp = sid("lot:polyol-batch-7");
    g_dag.add_source(SourceNode::stated(sp.clone(), SourceScope::IngredientLot, UncertaintyKind::StandardUncertainty, k.clone(), 3.0).unwrap()).unwrap();
    let b_dag = compile_derived(
        &g_dag,
        &[
            DerivedTerm::new("path1", 0.6, vec![SourceContribution::new(sp.clone(), s1.clone(), UncertaintyKind::StandardUncertainty)]),
            DerivedTerm::new("path2", 0.4, vec![SourceContribution::new(sp, s1, UncertaintyKind::StandardUncertainty)]),
        ],
        &k,
    )
    .unwrap();
    assert!((b_dag.standard_sd().unwrap() - 3.0).abs() < 1e-12);
    assert_eq!(b_dag.contributions.len(), 1);
    assert!((conjunction_bound(2.0, 3.5) - 3.5).abs() < 1e-12);

    emit_line(CheckLine {
        bead: "BD-452.02",
        stage: "section-6-7-unit-cases".to_owned(),
        inputs: vec![("cases".to_owned(), b3(b"shared=0.71;a_hat=10.01;indep=14.16;neg05=3.46;rss=2.83;cons=4.00"))],
        outcome: "PASS",
        refusal: None,
        extra: vec![
            ("sd_a_hat".to_owned(), format!("{sd_a_hat:.6}")),
            ("sd_shared".to_owned(), format!("{sd_shared:.6}")),
            ("sd_indep".to_owned(), format!("{sd_indep:.6}")),
            ("sd_corr_neg05".to_owned(), format!("{sd_corr:.6}")),
            ("sd_rss".to_owned(), format!("{sd_rss:.6}")),
            ("sd_unknown_conservative".to_owned(), format!("{sd_unknown:.6}")),
        ],
        started,
    });
}

/// `BD-452.03` (`PD-174`): Fitted discrepancy (`SD = 2.39` from model `2.0` + reference `1.31`)
/// re-adding reference noise `1.31` (`2.73`) refuses `FCHEM-CLM-SOURCE-DOUBLE-COUNT` naming BOTH
/// contributions; honest `2.39` stands; duplicate source in one budget refuses the same code;
/// plus `1,000`-case seeded property over random graphs with a contained source re-added.
#[test]
fn bd_452_03_pd174_double_count_refuses_and_1000_seeded_property() {
    let started = Instant::now();
    let k = BudgetUnit::parse("K").unwrap();
    let s1 = SensitivityRef::unit_scale(1.0, k.clone()).unwrap();

    let mut g = SourceGraph::new();
    let s_ref = sid("ref:calorimetry-noise");
    let s_disc = sid("disc:fitted-on-noisy-refs");
    let fitted_sd = (2.0_f64 * 2.0 + 1.31_f64 * 1.31).sqrt(); // 2.390837... (~2.39)
    let readded_sd = (fitted_sd * fitted_sd + 1.31_f64 * 1.31).sqrt(); // 2.726206... (~2.73)
    assert!((fitted_sd - 2.39).abs() < 0.005);
    assert!((readded_sd - 2.73).abs() < 0.005);

    g.add_source(SourceNode::stated(s_ref.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 1.31).unwrap()).unwrap();
    g.add_source(
        SourceNode::stated(s_disc.clone(), SourceScope::ModelDiscrepancy, UncertaintyKind::DiscrepancySet, k.clone(), fitted_sd)
            .unwrap()
            .with_contained([s_ref.clone()])
            .unwrap(),
    )
    .unwrap();

    // Honest: fitted 2.39 alone stands.
    let honest = compile_budget(
        &g,
        &[SourceContribution::new(s_disc.clone(), s1.clone(), UncertaintyKind::DiscrepancySet)],
        &k,
    )
    .expect("honest fitted discrepancy 2.39 stands");
    assert!((honest.discrepancy_bound().unwrap() - fitted_sd).abs() < 1e-12);

    // Planted PD-174: re-adding contained reference noise 1.31 refuses FCHEM-CLM-SOURCE-DOUBLE-COUNT naming both.
    let err = compile_budget(
        &g,
        &[
            SourceContribution::new(s_disc.clone(), s1.clone(), UncertaintyKind::DiscrepancySet),
            SourceContribution::new(s_ref.clone(), s1.clone(), UncertaintyKind::StandardUncertainty),
        ],
        &k,
    )
    .expect_err("PD-174 re-added reference noise must refuse");
    assert_eq!(err.code, RefusalCode::SourceDoubleCount);
    assert!(
        err.reason.contains(s_disc.as_str()) && err.reason.contains(s_ref.as_str()),
        "refusal must name both contributions, got: {}",
        err.reason
    );

    // Listing any source twice in one budget refuses the same code.
    let dup_err = compile_budget(
        &g,
        &[
            SourceContribution::new(s_ref.clone(), s1.clone(), UncertaintyKind::StandardUncertainty),
            SourceContribution::new(s_ref, s1.clone(), UncertaintyKind::StandardUncertainty),
        ],
        &k,
    )
    .expect_err("duplicate source in one budget must refuse");
    assert_eq!(dup_err.code, RefusalCode::SourceDoubleCount);

    // 1,000-case seeded property: random graphs with a fitted discrepancy and one contained source re-added ALWAYS refuse.
    let seed = master_seed(SEED_452_03);
    let mut rng = Rng::new(seed);
    for case in 0..CASES_1000 {
        let mut rg = SourceGraph::new();
        let n_refs = 1 + (rng.below(4) as usize);
        let mut ref_ids = Vec::with_capacity(n_refs);
        for r in 0..n_refs {
            let rid = sid(&format!("r{case}_{r}"));
            let u = 0.1 + (rng.below(200) as f64) * 0.02;
            rg.add_source(SourceNode::stated(rid.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), u).unwrap()).unwrap();
            ref_ids.push(rid);
        }
        let did = sid(&format!("disc_{case}"));
        let du = 0.5 + (rng.below(300) as f64) * 0.02;
        rg.add_source(
            SourceNode::stated(did.clone(), SourceScope::ModelDiscrepancy, UncertaintyKind::DiscrepancySet, k.clone(), du)
                .unwrap()
                .with_contained(ref_ids.clone())
                .unwrap(),
        )
        .unwrap();
        let picked = &ref_ids[(rng.below(n_refs as u64)) as usize];
        let res = compile_budget(
            &rg,
            &[
                SourceContribution::new(did.clone(), s1.clone(), UncertaintyKind::DiscrepancySet),
                SourceContribution::new(picked.clone(), s1.clone(), UncertaintyKind::StandardUncertainty),
            ],
            &k,
        );
        match res {
            Ok(b) => panic!("seed={seed} case={case} contained source `{}` re-added beside `{}` was accepted: {b:?}", picked.as_str(), did.as_str()),
            Err(r) => assert_eq!(r.code, RefusalCode::SourceDoubleCount, "seed={seed} case={case}"),
        }
    }

    emit_line(CheckLine {
        bead: "BD-452.03",
        stage: "pd174-double-count-and-1000-property".to_owned(),
        inputs: vec![
            ("seed".to_owned(), format!("seed:{seed}")),
            ("cases".to_owned(), b3(format!("cases={CASES_1000};fitted={fitted_sd:.6}").as_bytes())),
        ],
        outcome: "PASS",
        refusal: Some(RefusalCode::SourceDoubleCount.as_str()),
        extra: vec![("case_count".to_owned(), CASES_1000.to_string())],
        started,
    });
}

/// `BD-452.04`: Units and sensitivities checked through `fs-qty` before arithmetic; wrong unit or
/// unmatched unit rescale refuses `FCHEM-CLM-UNIT-SENSITIVITY`, never coerced; consistent pair passes.
#[test]
fn bd_452_04_fs_qty_unit_sensitivity_refuses_mis_scaled_never_coerced() {
    let started = Instant::now();
    let k = BudgetUnit::parse("K").unwrap();
    let mk = BudgetUnit::parse("mK").unwrap();
    let pa = BudgetUnit::parse("Pa").unwrap();

    let mut g_k = SourceGraph::new();
    let s = sid("sensor:t0");
    g_k.add_source(SourceNode::stated(s.clone(), SourceScope::Calibration, UncertaintyKind::StandardUncertainty, k.clone(), 2.0).unwrap()).unwrap();

    // Consistent pair (K and K/K) passes.
    let ok = compile_budget(
        &g_k,
        &[SourceContribution::new(
            s.clone(),
            SensitivityRef::with_declared_unit(1.0, "K/K", k.clone(), k.clone()).unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &k,
    )
    .expect("consistent K and K/K passes");
    assert!((ok.standard_sd().unwrap() - 2.0).abs() < 1e-12);

    // Wrong sensitivity dimension (Pa/K for output K and input K) refuses FCHEM-CLM-UNIT-SENSITIVITY.
    let wrong_dim = compile_budget(
        &g_k,
        &[SourceContribution::new(
            s.clone(),
            SensitivityRef::with_declared_unit(1.0, "Pa/K", k.clone(), k.clone()).unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &k,
    )
    .expect_err("wrong sensitivity unit Pa/K must refuse");
    assert_eq!(wrong_dim.code, RefusalCode::UnitSensitivity);

    // Wrong output unit (Pa vs K) refuses FCHEM-CLM-UNIT-SENSITIVITY.
    let wrong_out = compile_budget(
        &g_k,
        &[SourceContribution::new(
            s.clone(),
            SensitivityRef::new(1.0, pa, k.clone()).unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &k,
    )
    .expect_err("output unit mismatch must refuse");
    assert_eq!(wrong_out.code, RefusalCode::UnitSensitivity);

    // Unmatched unit rescale: source rescaled to mK (2000 mK) while sensitivity still claims K/K
    // MUST refuse FCHEM-CLM-UNIT-SENSITIVITY (NEVER silently coerced!).
    let mut g_mk = SourceGraph::new();
    g_mk.add_source(SourceNode::stated(s.clone(), SourceScope::Calibration, UncertaintyKind::StandardUncertainty, mk.clone(), 2000.0).unwrap()).unwrap();
    let unmatched = compile_budget(
        &g_mk,
        &[SourceContribution::new(
            s.clone(),
            SensitivityRef::new(1.0, k.clone(), k.clone()).unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &k,
    )
    .expect_err("unmatched unit rescale (mK source with K/K sensitivity) must refuse");
    assert_eq!(unmatched.code, RefusalCode::UnitSensitivity);

    // Matched unit rescale: 2000 mK with 0.001 K/mK passes and yields exact 2.0 K!
    let matched = compile_budget(
        &g_mk,
        &[SourceContribution::new(
            s.clone(),
            SensitivityRef::new(0.001, k.clone(), mk.clone()).unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &k,
    )
    .expect("matched unit rescale passes");
    assert!((matched.standard_sd().unwrap() - 2.0).abs() < 1e-12);

    // SM-1 B1: `with_declared_unit` MUST verify exact rational SI scale (not just dims)!
    // Declared "K/K" (scale 1/1) against (K, mK) (expected scale 1000/1) MUST refuse.
    let scale_mismatch_1 = compile_budget(
        &g_mk,
        &[SourceContribution::new(
            s.clone(),
            SensitivityRef::with_declared_unit(1.0, "K/K", k.clone(), mk.clone()).unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &k,
    )
    .expect_err("declared K/K against (K, mK) must refuse FCHEM-CLM-UNIT-SENSITIVITY");
    assert_eq!(scale_mismatch_1.code, RefusalCode::UnitSensitivity);
    // Declared "K/mK" (scale 1000/1) against (K, K) (expected scale 1/1) MUST refuse.
    let scale_mismatch_2 = compile_budget(
        &g_k,
        &[SourceContribution::new(
            s.clone(),
            SensitivityRef::with_declared_unit(1.0, "K/mK", k.clone(), k.clone()).unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &k,
    )
    .expect_err("declared K/mK against (K, K) must refuse FCHEM-CLM-UNIT-SENSITIVITY");
    assert_eq!(scale_mismatch_2.code, RefusalCode::UnitSensitivity);
    // Honest declared "K/mK" against (K, mK) passes cleanly and round-trips through codec.
    let honest_decl = SensitivityRef::with_declared_unit(0.001, "K/mK", k.clone(), mk).unwrap();
    let honest_contrib = SourceContribution::new(
        s,
        honest_decl,
        UncertaintyKind::StandardUncertainty,
    );
    let enc_bytes = honest_contrib.encode();
    let decoded_honest = SourceContribution::decode(&enc_bytes)
        .expect("honest declared K/mK (scale 1000/1) round-trips through canonical codec");
    assert_eq!(decoded_honest, honest_contrib);
    // SM-1 Audit #2 Obs 1: unreduced rational scale (2000/2 instead of 1000/1) fails closed at decode.
    let enc_pair = |num: i128, den: i128| {
        let mut e = fchem_elements::codec::Encoder::new();
        for b in num.to_le_bytes() {
            e.field(&b);
        }
        for b in den.to_le_bytes() {
            e.field(&b);
        }
        e.finish()
    };
    let mut raw_sens_enc = fchem_elements::codec::Encoder::new();
    fchem_elements::codec::Field::encode_payload(&honest_contrib.sensitivity, &mut raw_sens_enc);
    let mut raw_sens_bytes = raw_sens_enc.finish();
    let good_tail = enc_pair(1000, 1);
    let bad_tail = enc_pair(2000, 2);
    assert!(
        raw_sens_bytes.ends_with(&good_tail),
        "SensitivityRef payload must end with canonical reduced scale (1000/1)"
    );
    raw_sens_bytes.truncate(raw_sens_bytes.len() - good_tail.len());
    raw_sens_bytes.extend_from_slice(&bad_tail);
    let mut bad_dec = fchem_elements::codec::Decoder::new(&raw_sens_bytes);
    let unreduced_err =
        <SensitivityRef as fchem_elements::codec::Field>::decode_payload(&mut bad_dec);
    assert!(
        unreduced_err.is_err(),
        "unreduced sensitivity scale 2000/2 must fail closed on wire decode"
    );
    let honest_decl_ok = compile_budget(&g_mk, &[decoded_honest], &k)
        .expect("honest declared K/mK against (K, mK) passes");
    assert!((honest_decl_ok.standard_sd().unwrap() - 2.0).abs() < 1e-12);

    // SM-1 B3 + N5 + B2-1: malformed/truncated unit expressions and i32::MIN exponents MUST fail closed;
    // "1/K" parses cleanly without panic or wraparound hang.
    for bad in [
        "K^",
        "K/",
        "K*",
        "K//s",
        "/",
        "*",
        "()",
        "K()",
        "K m",
        "(K/)",
        "K^-",
        "K^-2147483648",
        "K-2147483648",
        "1/K^-2147483648",
        "K^0",
        "K^13",
        "1/",
        "(K)^2",
    ] {
        let err = BudgetUnit::parse(bad)
            .expect_err(&format!("malformed unit `{bad}` must fail closed"));
        assert_eq!(err.code, RefusalCode::UnitSensitivity, "bad unit `{bad}`");
    }
    let inv_k = BudgetUnit::parse("1/K").expect("1/K parses as K^-1");
    assert!(inv_k.exact_unit_eq(&BudgetUnit::parse("K^-1").unwrap()));

    emit_line(CheckLine {
        bead: "BD-452.04",
        stage: "fs-qty-unit-sensitivity-check".to_owned(),
        inputs: vec![("units".to_owned(), b3(b"K;mK;Pa/K;K/mK;1/K"))],
        outcome: "PASS",
        refusal: Some(RefusalCode::UnitSensitivity.as_str()),
        extra: vec![("consistent_unit".to_owned(), json_str("K/K"))],
        started,
    });
}

/// SM-1 hardening regressions (`B2`, `B5`, `N3`, `N4`):
/// - `contrast_band` refuses non-standard (`DiscrepancySet`-only) and empty budgets instead of
///   fabricating zero width, while preserving exact `0.0` for analytically cancelled shared
///   `StandardUncertainty` sources;
/// - `SourceGraph::add_source` rolls back atomically on containment cycle refusal;
/// - `SourceGraph::add_mutually_independent` is atomic on overlap conflict;
/// - `JointSamples` with a degenerate zero-variance column leaves pair dependence conservative;
/// - two distinct fitted discrepancies sharing a contained source refuse `FCHEM-CLM-SOURCE-DOUBLE-COUNT`.
#[test]
fn bd_452_sm1_hardening_contrast_band_atomic_graph_and_shared_container_pd174() {
    let k = BudgetUnit::parse("K").unwrap();
    let s1 = SensitivityRef::unit_scale(1.0, k.clone()).unwrap();

    // B2: DiscrepancySet-only and empty budgets MUST refuse `contrast_band` (never fabricate [delta, delta]!).
    let mut g_disc = SourceGraph::new();
    let s_d = sid("disc:only");
    g_disc
        .add_source(
            SourceNode::stated(
                s_d.clone(),
                SourceScope::ModelDiscrepancy,
                UncertaintyKind::DiscrepancySet,
                k.clone(),
                2.39,
            )
            .unwrap(),
        )
        .unwrap();
    let b_disc = compile_budget(
        &g_disc,
        &[SourceContribution::new(s_d, s1.clone(), UncertaintyKind::DiscrepancySet)],
        &k,
    )
    .unwrap();
    assert_eq!(
        b_disc.contrast_band(0.5, 1.96).unwrap_err().code,
        RefusalCode::UnstatedUncertainty
    );
    let b_empty = compile_budget(&g_disc, &[], &k).unwrap();
    assert_eq!(
        b_empty.contrast_band(0.5, 1.96).unwrap_err().code,
        RefusalCode::UnstatedUncertainty
    );
    // Analytically cancelled shared StandardUncertainty STILL produces Some(0.0) and valid [delta, delta].
    let mut g_cancel = SourceGraph::new();
    let s_shared = sid("anchor:exact-shared");
    g_cancel
        .add_source(
            SourceNode::stated(
                s_shared.clone(),
                SourceScope::Anchor,
                UncertaintyKind::StandardUncertainty,
                k.clone(),
                10.0,
            )
            .unwrap(),
        )
        .unwrap();
    let b_cancel = compile_derived(
        &g_cancel,
        &[
            DerivedTerm::new("a", 1.0, vec![SourceContribution::new(s_shared.clone(), s1.clone(), UncertaintyKind::StandardUncertainty)]),
            DerivedTerm::new("b", -1.0, vec![SourceContribution::new(s_shared, s1.clone(), UncertaintyKind::StandardUncertainty)]),
        ],
        &k,
    )
    .unwrap();
    let cancel_band = b_cancel.contrast_band(1.25, 1.96).expect("cancelled StandardUncertainty band");
    assert_eq!(cancel_band.lower(), 1.25);
    assert_eq!(cancel_band.upper(), 1.25);

    // B5: Atomic rollback on containment cycle in `SourceGraph::add_source`.
    let mut g_cyc = SourceGraph::new();
    let (sa, sb, sc) = (sid("cyc:a"), sid("cyc:b"), sid("cyc:c"));
    g_cyc
        .add_source(
            SourceNode::stated(sa.clone(), SourceScope::ModelDiscrepancy, UncertaintyKind::DiscrepancySet, k.clone(), 1.0)
                .unwrap()
                .with_contained([sb.clone()])
                .unwrap(),
        )
        .unwrap();
    let cyc_err = g_cyc
        .add_source(
            SourceNode::stated(sb.clone(), SourceScope::ModelDiscrepancy, UncertaintyKind::DiscrepancySet, k.clone(), 1.0)
                .unwrap()
                .with_contained([sa.clone()])
                .unwrap(),
        )
        .expect_err("cyclic containment must refuse");
    assert_eq!(cyc_err.code, RefusalCode::SourceDoubleCount);
    assert!(g_cyc.node(&sb).is_none(), "refused cyclic node must be rolled back");
    g_cyc
        .add_source(SourceNode::stated(sc.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 0.5).unwrap())
        .expect("subsequent valid insert must succeed after rollback");

    // N3a: `add_mutually_independent` atomic on overlap conflict.
    let mut g_ind = SourceGraph::new();
    let (i1, i2, i3) = (sid("i1"), sid("i2"), sid("i3"));
    g_ind.add_independent_pair(i2.clone(), i3.clone()).unwrap();
    let n_before = g_ind.blocks().len();
    assert!(g_ind.add_mutually_independent(&[i1, i2, i3]).is_err());
    assert_eq!(g_ind.blocks().len(), n_before, "failed add_mutually_independent must not partially mutate");

    // N3b: `JointSamples` zero-variance column leaves dependence conservative (never ρ=0).
    let mut g_deg = SourceGraph::new();
    let (dx, dy) = (sid("deg:x"), sid("deg:y"));
    g_deg.add_source(SourceNode::stated(dx.clone(), SourceScope::SharedFit, UncertaintyKind::StandardUncertainty, k.clone(), 2.0).unwrap()).unwrap();
    g_deg.add_source(SourceNode::stated(dy.clone(), SourceScope::SharedFit, UncertaintyKind::StandardUncertainty, k.clone(), 2.0).unwrap()).unwrap();
    g_deg
        .add_joint_samples(vec![dx.clone(), dy.clone()], vec![vec![1.0, 2.0], vec![1.0, 4.0]])
        .unwrap();
    let deg_sd = compile_budget(
        &g_deg,
        &[
            SourceContribution::new(dx, s1.clone(), UncertaintyKind::StandardUncertainty),
            SourceContribution::new(dy, s1.clone(), UncertaintyKind::StandardUncertainty),
        ],
        &k,
    )
    .unwrap()
    .standard_sd()
    .unwrap();
    assert!((deg_sd - 4.0).abs() < 1e-12, "zero-variance sample column must stay conservative 4.0, got {deg_sd}");

    // N4: Two distinct fitted discrepancies sharing one contained source refuse FCHEM-CLM-SOURCE-DOUBLE-COUNT.
    let mut g_sh = SourceGraph::new();
    let (r_shared, d1, d2) = (sid("ref:shared"), sid("disc:m1"), sid("disc:m2"));
    g_sh.add_source(SourceNode::stated(r_shared.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, k.clone(), 1.0).unwrap()).unwrap();
    g_sh.add_source(SourceNode::stated(d1.clone(), SourceScope::ModelDiscrepancy, UncertaintyKind::DiscrepancySet, k.clone(), 2.0).unwrap().with_contained([r_shared.clone()]).unwrap()).unwrap();
    g_sh.add_source(SourceNode::stated(d2.clone(), SourceScope::ModelDiscrepancy, UncertaintyKind::DiscrepancySet, k.clone(), 2.5).unwrap().with_contained([r_shared]).unwrap()).unwrap();
    let shared_err = compile_budget(
        &g_sh,
        &[
            SourceContribution::new(d1, s1.clone(), UncertaintyKind::DiscrepancySet),
            SourceContribution::new(d2, s1.clone(), UncertaintyKind::DiscrepancySet),
        ],
        &k,
    )
    .expect_err("two discrepancies sharing a contained source must refuse double-count");
    assert_eq!(shared_err.code, RefusalCode::SourceDoubleCount);

    // SM-1 Audit #2 Obs 3: extreme-magnitude hypot scaling prevents inf-inf=NaN -> 0.0 and
    // refuses true f64 overflow cleanly instead of returning inf or silent 0.0.
    let mut g_big = SourceGraph::new();
    let (b1, b2) = (sid("big:1"), sid("big:2"));
    g_big.add_source(SourceNode::stated(b1.clone(), SourceScope::SharedFit, UncertaintyKind::StandardUncertainty, k.clone(), 1e200).unwrap()).unwrap();
    g_big.add_source(SourceNode::stated(b2.clone(), SourceScope::SharedFit, UncertaintyKind::StandardUncertainty, k.clone(), 1e200).unwrap()).unwrap();
    g_big
        .add_correlation_block(
            vec![b1.clone(), b2.clone()],
            vec![vec![1.0, -0.5], vec![-0.5, 1.0]],
        )
        .unwrap();
    let big_sd = compile_budget(
        &g_big,
        &[
            SourceContribution::new(b1, s1.clone(), UncertaintyKind::StandardUncertainty),
            SourceContribution::new(b2, s1.clone(), UncertaintyKind::StandardUncertainty),
        ],
        &k,
    )
    .expect("1e200 correlated pair compiles cleanly via hypot scaling")
    .standard_sd()
    .unwrap();
    assert!((big_sd - 1e200).abs() / 1e200 < 1e-12, "expected 1e200, got {big_sd}");

    let mut g_ovf = SourceGraph::new();
    let (o1, o2) = (sid("ovf:1"), sid("ovf:2"));
    g_ovf.add_source(SourceNode::stated(o1.clone(), SourceScope::SharedFit, UncertaintyKind::StandardUncertainty, k.clone(), 1e308).unwrap()).unwrap();
    g_ovf.add_source(SourceNode::stated(o2.clone(), SourceScope::SharedFit, UncertaintyKind::StandardUncertainty, k.clone(), 1e308).unwrap()).unwrap();
    let ovf_err = compile_budget(
        &g_ovf,
        &[
            SourceContribution::new(o1, s1.clone(), UncertaintyKind::StandardUncertainty),
            SourceContribution::new(o2, s1, UncertaintyKind::StandardUncertainty),
        ],
        &k,
    )
    .expect_err("true f64 overflow (1e308 + 1e308) must refuse rather than produce inf or 0.0");
    assert_eq!(ovf_err.code, RefusalCode::UnstatedUncertainty);
}
