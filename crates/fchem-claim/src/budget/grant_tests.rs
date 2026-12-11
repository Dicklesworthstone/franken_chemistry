//! `BD-452.06`: Consumer wiring of compiled budgets into anchored contrasts, `grant()` (GR-0,
//! GR-3 contrast bands), and IR-2 simultaneous intervals (`§6.4`, `§6.8` example 3, `§12.3`,
//! `INV-CLM-03`, `NL-01`, `NL-05`).
#![cfg(test)]

use crate::budget::{
    BudgetUnit, CompiledBudget, SensitivityRef, SourceContribution, SourceGraph, SourceNode,
    SourceScope, UncertaintyKind, UncertaintySourceId, compile_anchored_contrast_budget,
    compile_budget,
};
use crate::claim::compose::ContrastLink;
use crate::claim::{
    ChemClaim, ClaimKey, ClaimParts, ClaimSubject, EstimatedDeclaration, MaturityLevel,
    QuantityKind, SubjectRef,
};
use crate::form::{ClaimForm, EditClassId};
use crate::origin::{IngestCapability, ModelSource, OriginClass};
use crate::permission::fixture::{self, ALL_KINDS_POLICY};
use crate::permission::{
    ArmContract, ContrastContract, ContrastPair, ContrastRecord, GrantContext, GrantRequest,
    MagnitudeContract, MeasuredAnchor, OperationGrant, UsePermission, Z_MARGINAL_95, grant,
    order_pair_with_budgets,
};
use crate::refs::{
    CandidateDesignRef, FamilyRef, ObservationRef, ProtocolRef, RunReceiptRef, RungId,
};
use crate::refusal::RefusalCode;
use crate::test_support::{Rng, b3, json_str, master_seed, rfc3339_now};
use fs_evidence::{BoundInterval, Color, Evidence, NumericalCertificate, ProvenanceHash, ValidityDomain};
use std::time::Instant;

const SEED_BD452_06: u64 = 0xBD45_2006_0000_1000;
const CASES_BD452_06: usize = 1_000;

fn sid(name: &str) -> UncertaintySourceId {
    UncertaintySourceId::new(name).expect("valid source id")
}

fn emit_bd452_06_line(stage: &str, inputs: &[(&str, String)], outcome: &str, refusal: Option<&str>, extra: &str, started: Instant) {
    if std::env::var("FCHEM_BD452_EMIT_LOGS").as_deref() != Ok("1") {
        return;
    }
    let git_rev = crate::test_support::git_rev();
    let run = std::env::var("FCHEM_RUN_ID").unwrap_or_else(|_| "fchem-claim-bd452".to_owned());
    let inputs_json: Vec<String> = inputs
        .iter()
        .map(|(k, v)| format!("{}:{}", json_str(k), json_str(v)))
        .collect();
    let ref_json = refusal.map_or_else(|| "null".to_owned(), json_str);
    let line = format!(
        "{{\"ts\":{},\"run\":{},\"bead\":\"BD-452.06\",\"journey\":null,\"stage\":{},\"crate\":\"fchem-claim\",\"git_rev\":{},\"inputs\":{{{}}},\"outcome\":{},\"refusal\":{},\"colour\":null,\"grants\":[],\"policy\":null,\"budget\":{{\"wall_s\":3600,\"rss_mib\":16384,\"cores\":8}},\"elapsed_ms\":{}{extra}}}",
        json_str(&rfc3339_now()),
        json_str(&run),
        json_str(stage),
        json_str(&git_rev),
        inputs_json.join(","),
        json_str(outcome),
        ref_json,
        started.elapsed().as_millis(),
    );
    println!("BD452_LOG_LINE:{line}");
}

fn build_jb_contrast_claim(
    anchor_claim: &ChemClaim<f64>,
    delta_mpa: f64,
    band: BoundInterval,
    sources: Vec<SourceContribution>,
) -> (ChemClaim<f64>, MeasuredAnchor, ContrastRecord, ContrastContract) {
    let proto = ProtocolRef::from_full_bytes([0xA1; 32]);
    let fam = FamilyRef::from_full_bytes([0xB2; 32]);
    let rung = RungId::from_full_bytes([0x15; 32]);
    let anchor = MeasuredAnchor::of(anchor_claim, proto, fam);
    let mut delta_ev = Evidence::exact(delta_mpa, ProvenanceHash(7));
    delta_ev.numerical = NumericalCertificate::estimate(band.lower(), band.upper());
    let mut ev = Evidence::exact(delta_mpa, ProvenanceHash(8));
    ev.numerical = NumericalCertificate::estimate(band.lower(), band.upper());
    let claim = ChemClaim::computed_with_sources(
        ClaimParts {
            key: ClaimKey::new("plateau-modulus.dma").expect("valid key"),
            subject: ClaimSubject {
                subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([0x33; 32])),
                checkpoint: None,
            },
            evidence: ev,
            form: ClaimForm::AnchoredContrast {
                anchor: anchor.anchor(),
                delta: delta_ev,
                band,
                edit_class: EditClassId::ComponentFraction,
            },
            quantity: QuantityKind::Empirical,
            provider_level: MaturityLevel::L2,
        },
        ModelSource::Rung(rung),
        RunReceiptRef::from_full_bytes([0x44; 32]),
        EstimatedDeclaration::new(Color::Estimated {
            estimator: "fchem:sr1b-network-delta-g".to_owned(),
            dispersion: 0.05,
        })
        .expect("Estimated"),
        sources,
    )
    .expect("computed contrast claim with sources");
    let link = ContrastLink {
        protocol: proto,
        rung,
        family: fam,
    };
    let pairs: Vec<ContrastPair> = (0..24)
        .map(|i| {
            let d = 0.25 + 0.01 * (i as f64);
            ContrastPair {
                predicted_delta: d,
                observed_delta: d + 0.01,
            }
        })
        .collect();
    let record = ContrastRecord::new(
        link,
        EditClassId::ComponentFraction,
        anchor.anchor(),
        ValidityDomain::unconstrained().with("nco_oh_delta", -0.2, 0.2),
        pairs,
    )
    .expect("contrast record");
    let arm = ArmContract::new(0.75, 0.05, 20).expect("arm");
    let contract = ContrastContract {
        ordinal: arm,
        magnitude: MagnitudeContract::new(0.10, arm).expect("mag"),
    };
    (claim, anchor, record, contract)
}

/// `BD-452.06`: J-B index contrast (`ΔG = Δν_e·RT` against measured DMA plateau anchor, §6.8 #3),
/// `Unstated` anchor refusal (`GR-0`), IR-2 simultaneous intervals reading compiled budgets, and
/// grant-kind / colour / origin invariance under budget width changes.
#[test]
fn bd_452_06_jb_index_contrast_unstated_anchor_gr0_and_ir2_budget_wiring() {
    let started = Instant::now();
    let mpa = BudgetUnit::parse("MPa").expect("MPa");
    let cap = IngestCapability::issue_for_crate_tests();
    let mut ev_anchor = Evidence::exact(1.80, ProvenanceHash(1));
    ev_anchor.numerical = NumericalCertificate::estimate(1.65, 1.95);
    let anchor_src = SourceContribution::new(
        sid("anchor:dma_plateau_A"),
        SensitivityRef::unit_scale(1.0, mpa.clone()).unwrap(),
        UncertaintyKind::StandardUncertainty,
    );
    let anchor_stated = cap
        .measured_claim_with_sources(
            ClaimParts {
                key: ClaimKey::new("plateau-modulus.dma").unwrap(),
                subject: ClaimSubject {
                    subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([0x11; 32])),
                    checkpoint: None,
                },
                evidence: ev_anchor.clone(),
                form: ClaimForm::Absolute,
                quantity: QuantityKind::Empirical,
                provider_level: MaturityLevel::L4,
            },
            ObservationRef::from_full_bytes([0x22; 32]),
            Some(
                EstimatedDeclaration::new(Color::Estimated {
                    estimator: "fchem:dma-plateau-measured".to_owned(),
                    dispersion: 0.15,
                })
                .unwrap(),
            ),
            vec![anchor_src.clone()],
        )
        .expect("stated measured anchor");

    // Joint source graph for J-B index contrast: shared measured anchor (SD 0.15 MPa) + independent
    // SR1b scatter on A and B (SD 0.03 MPa each) -> anchor cancels cleanly; SD = sqrt(2)*0.03 MPa.
    let mut graph = SourceGraph::new();
    let s_anchor = sid("anchor:dma_plateau_A");
    let s_run_a = sid("sr1b:run_A");
    let s_run_b = sid("sr1b:run_B");
    graph
        .add_source(
            SourceNode::stated(
                s_anchor.clone(),
                SourceScope::Anchor,
                UncertaintyKind::StandardUncertainty,
                mpa.clone(),
                0.15,
            )
            .unwrap(),
        )
        .unwrap();
    graph
        .add_source(
            SourceNode::stated(
                s_run_a.clone(),
                SourceScope::NumericalApproximation,
                UncertaintyKind::StandardUncertainty,
                mpa.clone(),
                0.03,
            )
            .unwrap(),
        )
        .unwrap();
    graph
        .add_source(
            SourceNode::stated(
                s_run_b.clone(),
                SourceScope::NumericalApproximation,
                UncertaintyKind::StandardUncertainty,
                mpa.clone(),
                0.03,
            )
            .unwrap(),
        )
        .unwrap();
    graph
        .add_mutually_independent(&[s_anchor.clone(), s_run_a.clone(), s_run_b.clone()])
        .unwrap();

    let c_anchor = SourceContribution::new(
        s_anchor.clone(),
        SensitivityRef::unit_scale(1.0, mpa.clone()).unwrap(),
        UncertaintyKind::StandardUncertainty,
    );
    let c_run_a = SourceContribution::new(
        s_run_a.clone(),
        SensitivityRef::unit_scale(1.0, mpa.clone()).unwrap(),
        UncertaintyKind::StandardUncertainty,
    );
    let c_run_b = SourceContribution::new(
        s_run_b.clone(),
        SensitivityRef::unit_scale(1.0, mpa.clone()).unwrap(),
        UncertaintyKind::StandardUncertainty,
    );

    let compiled = compile_anchored_contrast_budget(
        &graph,
        &[c_anchor.clone(), c_run_b.clone()],
        &[c_anchor, c_run_a.clone()],
        &[],
        &mpa,
    )
    .expect("compile J-B contrast budget");
    let expected_sd = (2.0_f64 * 0.03_f64 * 0.03_f64).sqrt();
    let got_sd = compiled.standard_sd().expect("standard_sd");
    assert!(
        (got_sd - expected_sd).abs() < 1e-12,
        "shared anchor must cancel: got {got_sd:.12e} expected {expected_sd:.12e}"
    );
    let delta_mpa = 0.28;
    let expected_band = compiled
        .contrast_band(delta_mpa, Z_MARGINAL_95)
        .expect("contrast band");

    let (claim, anchor, record, contract) = build_jb_contrast_claim(
        &anchor_stated,
        delta_mpa,
        // Intentionally different placeholder band on the claim form to prove GR-3 reads `compiled_budget`!
        BoundInterval::try_new(delta_mpa - 10.0, delta_mpa + 10.0).unwrap(),
        vec![c_run_b, c_run_a],
    );
    let ctx = GrantContext::unpinned(ALL_KINDS_POLICY);
    let req = GrantRequest {
        scope: fixture::NETWORK_SCOPE,
        anchor: Some(&anchor),
        contrast_record: Some(&record),
        contrast_contract: Some(&contract),
        compiled_budget: Some(&compiled),
        contrast_coverage_z: Some(Z_MARGINAL_95),
        ..GrantRequest::default()
    };
    let set = grant(&claim, &req, &ctx).expect("GR-3 grant with compiled budget");
    let contrast_grant = set
        .entries()
        .iter()
        .find_map(|e| match e.grant() {
            OperationGrant::ContrastGrant(cg) => Some(cg),
            _ => None,
        })
        .expect("GR-3 ContrastGrant");
    let grant_band = contrast_grant.band().expect("GR-3 band");
    assert_eq!(
        grant_band, expected_band,
        "GR-3 band must equal compiled budget band without recomputing uncertainty"
    );

    // Budget width change NEVER changes grant kind, colour, or origin (INV-CLM-03, NL-01, NL-05).
    let wide_budget = CompiledBudget {
        standard_uncertainty: compiled.standard_uncertainty.clone().map(|mut kb| {
            kb.bound *= 5.0;
            kb
        }),
        ..compiled.clone()
    };
    let set_wide = grant(
        &claim,
        &GrantRequest {
            compiled_budget: Some(&wide_budget),
            ..req
        },
        &ctx,
    )
    .expect("wide budget still grants identical kinds");
    let kinds_orig: Vec<UsePermission> = set.entries().iter().map(|e| e.grant().kind()).collect();
    let kinds_wide: Vec<UsePermission> =
        set_wide.entries().iter().map(|e| e.grant().kind()).collect();
    assert_eq!(kinds_orig, kinds_wide, "budget width must never change grant kinds");
    assert_eq!(claim.origin().class(), OriginClass::Computed);
    assert_eq!(
        claim.declared().expect("declared").colour().name(),
        "estimated"
    );

    // Unstated anchor uncertainty -> absolute value is NoClaim and contrast refuses under GR-0.
    let mut unstated_graph = SourceGraph::new();
    unstated_graph
        .add_source(SourceNode::unstated(
            s_anchor.clone(),
            SourceScope::Anchor,
            UncertaintyKind::StandardUncertainty,
            mpa.clone(),
        ))
        .unwrap();
    unstated_graph
        .add_source(
            SourceNode::stated(
                s_run_a.clone(),
                SourceScope::NumericalApproximation,
                UncertaintyKind::StandardUncertainty,
                mpa.clone(),
                0.03,
            )
            .unwrap(),
        )
        .unwrap();
    let unstated_budget = compile_budget(
        &unstated_graph,
        &[
            SourceContribution::new(
                s_anchor.clone(),
                SensitivityRef::unit_scale(1.0, mpa.clone()).unwrap(),
                UncertaintyKind::StandardUncertainty,
            ),
            SourceContribution::new(
                s_run_a,
                SensitivityRef::unit_scale(1.0, mpa.clone()).unwrap(),
                UncertaintyKind::StandardUncertainty,
            ),
        ],
        &mpa,
    )
    .expect("compile unstated budget yields NoClaim status");
    assert!(unstated_budget.is_no_claim());
    assert_eq!(
        unstated_budget.contrast_band(delta_mpa, Z_MARGINAL_95).unwrap_err().code,
        RefusalCode::UnstatedUncertainty
    );
    let refused_gr0 = grant(
        &claim,
        &GrantRequest {
            compiled_budget: Some(&unstated_budget),
            ..req
        },
        &ctx,
    )
    .expect_err("Unstated anchor budget must refuse under GR-0");
    assert_eq!(refused_gr0.code, RefusalCode::UnstatedUncertainty);

    // Also unstated MeasuredAnchor claim itself refuses GR-0!
    let anchor_unstated = cap.measured_claim(
        ClaimParts {
            key: ClaimKey::new("plateau-modulus.dma").unwrap(),
            subject: ClaimSubject {
                subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([0x12; 32])),
                checkpoint: None,
            },
            evidence: Evidence::exact(1.80, ProvenanceHash(9)),
            form: ClaimForm::Absolute,
            quantity: QuantityKind::Empirical,
            provider_level: MaturityLevel::L4,
        },
        ObservationRef::from_full_bytes([0x23; 32]),
        None,
    );
    let unstated_ma = MeasuredAnchor::of(
        &anchor_unstated,
        ProtocolRef::from_full_bytes([0xA1; 32]),
        FamilyRef::from_full_bytes([0xB2; 32]),
    );
    let refused_anchor = grant(
        &claim,
        &GrantRequest {
            anchor: Some(&unstated_ma),
            compiled_budget: None,
            ..req
        },
        &ctx,
    )
    .expect_err("MeasuredAnchor with Unstated uncertainty must refuse GR-0");
    assert_eq!(refused_anchor.code, RefusalCode::UnstatedUncertainty);

    // IR-2 simultaneous intervals read compiled budgets directly without recomputing uncertainty.
    let claim_a = fixture::ClaimSpec::network().computed();
    let claim_b = {
        let mut s = fixture::ClaimSpec::network();
        s.seed = 2;
        s.computed()
    };
    let pred_a = fixture::prediction(claim_a.id(), 300.0, 99.0, 7);
    let pred_b = fixture::prediction(claim_b.id(), 305.0, 99.0, 7);
    let kelv = BudgetUnit::parse("K").unwrap();
    let mut g_ir2 = SourceGraph::new();
    let s1 = sid("ir2:s1");
    g_ir2
        .add_source(
            SourceNode::stated(
                s1.clone(),
                SourceScope::MeasurementNoise,
                UncertaintyKind::StandardUncertainty,
                kelv.clone(),
                0.5,
            )
            .unwrap(),
        )
        .unwrap();
    let b_tight = compile_budget(
        &g_ir2,
        &[SourceContribution::new(
            s1,
            SensitivityRef::unit_scale(1.0, kelv.clone()).unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &kelv,
    )
    .unwrap();
    // With sigma=0.5 K from compiled budget (ignoring placeholder 99.0), gap 5.0 > 2*2.2414*0.5 = 2.2414 K -> ordered!
    let ord = order_pair_with_budgets(&pred_a, &b_tight, &pred_b, &b_tight)
        .expect("IR-2 must consume compiled budget sigma=0.5 K");
    assert_eq!(ord.higher(), claim_b.id());
    assert_eq!(ord.lower(), claim_a.id());
    // Unstated budget in matching unit (K) refuses IR-2 under GR-0.
    let mut g_unstated_k = SourceGraph::new();
    let s_unk_k = sid("ir2:unstated_k");
    g_unstated_k
        .add_source(SourceNode::unstated(
            s_unk_k.clone(),
            SourceScope::Anchor,
            UncertaintyKind::StandardUncertainty,
            kelv.clone(),
        ))
        .unwrap();
    let unstated_k_budget = compile_budget(
        &g_unstated_k,
        &[SourceContribution::new(
            s_unk_k,
            SensitivityRef::unit_scale(1.0, kelv.clone()).unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &kelv,
    )
    .unwrap();
    assert_eq!(
        order_pair_with_budgets(&pred_a, &unstated_k_budget, &pred_b, &b_tight)
            .unwrap_err()
            .code,
        RefusalCode::UnstatedUncertainty
    );
    // SM-1 B4: IR-2 across mismatched budget output units (K vs mK and MPa vs K) MUST refuse FCHEM-CLM-UNIT-SENSITIVITY.
    assert_eq!(
        order_pair_with_budgets(&pred_a, &unstated_budget, &pred_b, &b_tight)
            .unwrap_err()
            .code,
        RefusalCode::UnitSensitivity
    );
    let mkelv = BudgetUnit::parse("mK").unwrap();
    let mut g_mk = SourceGraph::new();
    let s_mk = sid("ir2:mk");
    g_mk.add_source(
        SourceNode::stated(
            s_mk.clone(),
            SourceScope::MeasurementNoise,
            UncertaintyKind::StandardUncertainty,
            mkelv.clone(),
            500.0,
        )
        .unwrap(),
    )
    .unwrap();
    let b_mk = compile_budget(
        &g_mk,
        &[SourceContribution::new(
            s_mk,
            SensitivityRef::unit_scale(1.0, mkelv.clone()).unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &mkelv,
    )
    .unwrap();
    assert_eq!(
        order_pair_with_budgets(&pred_a, &b_tight, &pred_b, &b_mk)
            .unwrap_err()
            .code,
        RefusalCode::UnitSensitivity
    );

    emit_bd452_06_line(
        "jb-index-contrast-and-ir2-wiring",
        &[("jb_contrast", b3(b"jb-index-contrast-delta-g-and-ir2"))],
        "PASS",
        None,
        &format!(",\"compiled_sd\":{got_sd:.6},\"band_half_width\":{:.6}", expected_band.upper() - delta_mpa),
        started,
    );
    emit_bd452_06_line(
        "unstated-anchor-gr0-refusal",
        &[("unstated_anchor", b3(b"unstated-anchor-noclaim-gr0"))],
        "PASS",
        Some(RefusalCode::UnstatedUncertainty.as_str()),
        "",
        started,
    );
}

/// `BD-452.06` property (`§56.0 rule 3`): over `1,000` seeded random anchored contrasts (shared or
/// independent anchor, random run uncertainties), `grant()`'s GR-3 band equals the compiled budget
/// exactly and the grant kind is independent of budget width.
#[test]
fn bd_452_06_property_contrast_band_equals_compiled_budget_over_1000_cases() {
    let started = Instant::now();
    let seed = master_seed(SEED_BD452_06);
    let mut rng = Rng::new(seed);
    let k = BudgetUnit::parse("K").unwrap();
    let cap = IngestCapability::issue_for_crate_tests();
    let ctx = GrantContext::unpinned(ALL_KINDS_POLICY);

    let mut ev_anchor = Evidence::exact(310.0, ProvenanceHash(10));
    ev_anchor.numerical = NumericalCertificate::estimate(305.0, 315.0);
    let anchor_claim = cap
        .measured_claim_with_sources(
            ClaimParts {
                key: ClaimKey::new("glass-transition.dsc").unwrap(),
                subject: ClaimSubject {
                    subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([0x51; 32])),
                    checkpoint: None,
                },
                evidence: ev_anchor,
                form: ClaimForm::Absolute,
                quantity: QuantityKind::Empirical,
                provider_level: MaturityLevel::L4,
            },
            ObservationRef::from_full_bytes([0x52; 32]),
            Some(
                EstimatedDeclaration::new(Color::Estimated {
                    estimator: "fchem:dsc-anchor".to_owned(),
                    dispersion: 1.0,
                })
                .unwrap(),
            ),
            vec![SourceContribution::new(
                sid("anchor:base"),
                SensitivityRef::unit_scale(1.0, k.clone()).unwrap(),
                UncertaintyKind::StandardUncertainty,
            )],
        )
        .unwrap();

    for case in 0..CASES_BD452_06 {
        let shared = rng.chance(50);
        let sigma_anc = 0.5 + (rng.below(200) as f64) * 0.05;
        let sigma_a = 0.05 + (rng.below(100) as f64) * 0.02;
        let sigma_b = 0.05 + (rng.below(100) as f64) * 0.02;
        let delta = -5.0 + (rng.below(1000) as f64) * 0.01;

        let mut g = SourceGraph::new();
        let sa1 = sid("anc:1");
        let sa2 = sid("anc:2");
        let ra = sid("run:a");
        let rb = sid("run:b");
        g.add_source(SourceNode::stated(sa1.clone(), SourceScope::Anchor, UncertaintyKind::StandardUncertainty, k.clone(), sigma_anc).unwrap()).unwrap();
        g.add_source(SourceNode::stated(ra.clone(), SourceScope::NumericalApproximation, UncertaintyKind::StandardUncertainty, k.clone(), sigma_a).unwrap()).unwrap();
        g.add_source(SourceNode::stated(rb.clone(), SourceScope::NumericalApproximation, UncertaintyKind::StandardUncertainty, k.clone(), sigma_b).unwrap()).unwrap();
        let (run_edited, run_anchor) = if shared {
            g.add_mutually_independent(&[sa1.clone(), ra.clone(), rb.clone()]).unwrap();
            (
                vec![
                    SourceContribution::new(sa1.clone(), SensitivityRef::unit_scale(1.0, k.clone()).unwrap(), UncertaintyKind::StandardUncertainty),
                    SourceContribution::new(rb, SensitivityRef::unit_scale(1.0, k.clone()).unwrap(), UncertaintyKind::StandardUncertainty),
                ],
                vec![
                    SourceContribution::new(sa1, SensitivityRef::unit_scale(1.0, k.clone()).unwrap(), UncertaintyKind::StandardUncertainty),
                    SourceContribution::new(ra, SensitivityRef::unit_scale(1.0, k.clone()).unwrap(), UncertaintyKind::StandardUncertainty),
                ],
            )
        } else {
            g.add_source(SourceNode::stated(sa2.clone(), SourceScope::Anchor, UncertaintyKind::StandardUncertainty, k.clone(), sigma_anc).unwrap()).unwrap();
            g.add_mutually_independent(&[sa1.clone(), sa2.clone(), ra.clone(), rb.clone()]).unwrap();
            (
                vec![
                    SourceContribution::new(sa2, SensitivityRef::unit_scale(1.0, k.clone()).unwrap(), UncertaintyKind::StandardUncertainty),
                    SourceContribution::new(rb, SensitivityRef::unit_scale(1.0, k.clone()).unwrap(), UncertaintyKind::StandardUncertainty),
                ],
                vec![
                    SourceContribution::new(sa1, SensitivityRef::unit_scale(1.0, k.clone()).unwrap(), UncertaintyKind::StandardUncertainty),
                    SourceContribution::new(ra, SensitivityRef::unit_scale(1.0, k.clone()).unwrap(), UncertaintyKind::StandardUncertainty),
                ],
            )
        };

        let budget = compile_anchored_contrast_budget(&g, &run_edited, &run_anchor, &[], &k).unwrap();
        let expected_band = budget.contrast_band(delta, Z_MARGINAL_95).unwrap();
        let (claim, anchor, record, contract) = build_jb_contrast_claim(
            &anchor_claim,
            delta,
            BoundInterval::try_new(delta - 99.0, delta + 99.0).unwrap(),
            run_edited,
        );
        let set = grant(
            &claim,
            &GrantRequest {
                scope: fixture::NETWORK_SCOPE,
                anchor: Some(&anchor),
                contrast_record: Some(&record),
                contrast_contract: Some(&contract),
                compiled_budget: Some(&budget),
                contrast_coverage_z: Some(Z_MARGINAL_95),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap_or_else(|e| panic!("seed={seed} case={case} grant failed: {e}"));
        let cg = set
            .entries()
            .iter()
            .find_map(|e| match e.grant() {
                OperationGrant::ContrastGrant(c) => Some(c),
                _ => None,
            })
            .unwrap_or_else(|| panic!("seed={seed} case={case} missing ContrastGrant"));
        assert_eq!(
            cg.band(),
            Some(expected_band),
            "seed={seed} case={case} shared={shared} band {:?} != compiled {expected_band:?}",
            cg.band()
        );
        // Grant kinds must be identical with or without compiled_budget (budget never upgrades/changes kind).
        let set_no_budget = grant(
            &claim,
            &GrantRequest {
                scope: fixture::NETWORK_SCOPE,
                anchor: Some(&anchor),
                contrast_record: Some(&record),
                contrast_contract: Some(&contract),
                ..GrantRequest::default()
            },
            &ctx,
        )
        .unwrap();
        let k1: Vec<_> = set.entries().iter().map(|e| e.grant().kind()).collect();
        let k2: Vec<_> = set_no_budget.entries().iter().map(|e| e.grant().kind()).collect();
        assert_eq!(k1, k2, "seed={seed} case={case} budget changed grant kinds");
    }

    emit_bd452_06_line(
        "property-contrast-band-1000",
        &[
            ("seed", format!("seed:{seed}")),
            ("cases", b3(format!("cases={CASES_BD452_06}").as_bytes())),
        ],
        "PASS",
        None,
        &format!(",\"case_count\":{CASES_BD452_06}"),
        started,
    );
}
