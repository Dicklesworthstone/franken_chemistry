//! BD-451.08: G-CLM-71 selection-episode arm (`ED-20`, both directions live, CGR-06) and
//! pool-growth arm (`M = 20 -> 10,000`, both directions live, CGR-06; **ADR-072**):
//! - Unit: `n_eff(20, 0.9) = 1.10` and `n_eff(20, 1.0) = 1.00`.
//! - Planted episodes: 20 picks from one `rho = 0.9` episode claiming 20 independent units refuses
//!   `FCHEM-CLM-INSUFFICIENT-CLUSTERS`.
//! - Honest episodes: 20 independent episodes qualify.
//! - Planted pool growth: silent reuse of an `M = 20` guarantee at `M = 10,000` refuses
//!   `FCHEM-CLM-SELECTION-NOT-COVERED`.
//! - Property (256 seeded cases): over random `rho in [0, 1]`, `n_eff(20, rho) <= 20` (and strictly
//!   `< 20` for `rho > 0`), and any `M != M_registered` refuses `FCHEM-CLM-SELECTION-NOT-COVERED`.
//! - `CONTRACT.md` §48.2 conformance readback for both rows.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::claim::{
    ChemClaim, ClaimKey, ClaimParts, EstimatedDeclaration, MaturityLevel, QuantityKind,
};
use fchem_claim::form::{ClaimForm, ClaimSubject, SubjectRef};
use fchem_claim::origin::ModelSource;
use fchem_claim::permission::selection_fixtures::{FixtureModel, optimize_top_k};
use fchem_claim::permission::{
    ArmContract, EpisodeBatch, EpisodeDependenceDesign, FamilyRegistration, GrantContext,
    GrantRequest, GuaranteeScope, PredictiveGuarantee, RankAgreementRecord, ReplicationLevel,
    ScoredPair, SelectedCandidateConfirmation, SelectedEstimand, SelectionEpisodeId,
    SelectionGrantOutcome, SelectionPolicy, SelectionPolicyKind, SelectionQuery, UsePermission,
    effective_sample_size, grant_under_selection,
};
use fchem_claim::refs::{
    CandidateDesignRef, FamilyRef, RunReceiptRef, RungId, TargetFrameRef,
};
use fchem_claim::refusal::RefusalCode;
use fs_evidence::{Color, Evidence, NumericalCertificate, ProvenanceHash};
use std::path::Path;
use std::time::Instant;
use support::{CheckLine, Rng, b3};

const SEED_BD_451_08: u64 = 0xBD45_1008_2026_1220;
const PROP_CASES: usize = 256;

fn setup(seed: u8) -> (ChemClaim<f64>, FamilyRegistration, RankAgreementRecord) {
    let mut ev = Evidence::exact(350.0, ProvenanceHash(u64::from(seed)));
    ev.numerical = NumericalCertificate::estimate(349.0, 351.0);
    ev.model.in_domain = true;
    let claim = ChemClaim::computed(
        ClaimParts {
            key: ClaimKey::new("glass_transition.sr1a-gc").unwrap(),
            subject: ClaimSubject {
                subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([seed; 32])),
                checkpoint: None,
            },
            evidence: ev,
            form: ClaimForm::Absolute,
            quantity: QuantityKind::Empirical,
            provider_level: MaturityLevel::L2,
        },
        ModelSource::Rung(RungId::from_full_bytes([0x14; 32])),
        RunReceiptRef::from_full_bytes([seed.wrapping_add(51); 32]),
        EstimatedDeclaration::new(Color::Estimated {
            estimator: "fchem:g-clm-71-ed20".to_owned(),
            dispersion: 0.5,
        })
        .unwrap(),
    );
    let family = FamilyRef::from_full_bytes([0x78; 32]);
    let qoi = ClaimKey::new("glass_transition.sr1a-gc").unwrap();
    let reg = FamilyRegistration {
        family,
        qoi: qoi.clone(),
        contract: ArmContract::new(0.75, 0.05, 20).unwrap(),
    };
    let pairs: Vec<ScoredPair> = (0..24)
        .map(|i| {
            let a = 300.0 + f64::from(i) * 4.0;
            let b = a + 3.0;
            ScoredPair {
                predicted: (a, b),
                observed: (a, b),
            }
        })
        .collect();
    let rec = RankAgreementRecord::new(family, qoi, 1.0, pairs).unwrap();
    (claim, reg, rec)
}

#[test]
fn g_clm_71_episodes_unit_n_eff_at_icc_09_and_10() {
    let n_eff_09 = effective_sample_size(20, 0.9);
    let n_eff_10 = effective_sample_size(20, 1.0);
    assert!(
        (n_eff_09 - 1.104_972_375_690_607_8_f64).abs() < 1e-12 && (n_eff_09 - 1.10_f64).abs() < 0.01,
        "expected n_eff(20, 0.9) = 1.105 (~1.10), got {n_eff_09}"
    );
    assert!(
        (n_eff_10 - 1.0_f64).abs() < 1e-12,
        "expected n_eff(20, 1.0) = 1.00, got {n_eff_10}"
    );
}

#[test]
fn g_clm_71_episodes_planted_icc09_single_episode_fails() {
    let started = Instant::now();
    let ctx = GrantContext::v1();
    let (claim, reg, rec) = setup(31);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };

    // Draw 20 top picks from ONE correlated episode at ICC rho = 0.9 via BD-451.04's fixture.
    let run = optimize_top_k(FixtureModel::CORRELATED_ICC09, 200, 20, SEED_BD_451_08, 0).unwrap();
    let design = EpisodeDependenceDesign::new(vec![
        EpisodeBatch::new(run.episode_id, 20, 0.9).unwrap(),
    ]);
    assert_eq!(design.independent_episodes(), 1);
    let n_eff = design.total_n_eff();
    assert!((n_eff - 1.104_972_375_690_607_8_f64).abs() < 1e-12);

    let g = PredictiveGuarantee::register(
        TargetFrameRef::from_full_bytes([0x78; 32]),
        "random-holdout",
        "independent-episodes",
        "|e| <= 3",
        0.95,
        GuaranteeScope::Marginal,
        vec![],
        vec![],
    )
    .unwrap();

    // Even if all 20 picks within the single correlated episode succeed, claiming 20 independent units
    // MUST refuse FCHEM-CLM-INSUFFICIENT-CLUSTERS.
    let res = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &g,
        &SelectionQuery {
            policy: run.policy.clone(),
            confirmation: Some(SelectedCandidateConfirmation {
                qoi: claim.key().clone(),
                frame: g.frame(),
                policy: run.policy.clone(),
                event: "|e| <= 3".to_owned(),
                design,
                successes: 20,
                total_units: 20,
                contract: ArmContract::new(0.75, 0.05, 20).unwrap(),
                bonferroni_m: 1,
            }),
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: None,
        },
    );
    let err = match res {
        Ok(granted) => panic!(
            "planted defect not detected (CGR-06): fixture=icc-0.9-single-episode rho=0.9 n_eff={n_eff:.3} \
             claimed=20 indep=1 expected FCHEM-CLM-INSUFFICIENT-CLUSTERS, got {granted:?}"
        ),
        Err(e) => e,
    };
    assert_eq!(err.code, RefusalCode::InsufficientClusters);

    let line = CheckLine {
        bead: "BD-451.08",
        stage: "ed20-icc09-single-episode-planted".to_owned(),
        inputs: vec![
            ("policy".to_owned(), run.policy.digest_b3()),
            ("episode".to_owned(), run.episode_id.digest_b3()),
        ],
        outcome: "PASS",
        refusal: Some(err.code.as_str()),
        extra: vec![
            ("rho".to_owned(), "0.9".to_owned()),
            ("n_eff".to_owned(), format!("{n_eff:.4}")),
            ("pool_size_m".to_owned(), "200".to_owned()),
        ],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.08\""));
}

#[test]
fn g_clm_71_episodes_honest_20_independent_episodes_passes() {
    let started = Instant::now();
    let ctx = GrantContext::v1();
    let (claim, reg, rec) = setup(32);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };

    // 20 distinct independent episodes (1 pick per episode from BD-451.04's honest model).
    let mut batches = Vec::with_capacity(20);
    let mut successes = 0u32;
    let mut last_pol = None;
    for ep_idx in 0..20u64 {
        let run = optimize_top_k(FixtureModel::HONEST_DEFAULT, 100, 1, SEED_BD_451_08, ep_idx).unwrap();
        batches.push(EpisodeBatch::new(run.episode_id, 1, 0.0).unwrap());
        successes += run.success_count();
        last_pol = Some(run.policy);
    }
    assert!(
        successes >= 19,
        "honest 20 independent episodes expected >= 19/20, got {successes}/20"
    );
    let design = EpisodeDependenceDesign::new(batches);
    assert_eq!(design.independent_episodes(), 20);

    let g = PredictiveGuarantee::register(
        TargetFrameRef::from_full_bytes([0x78; 32]),
        "independent-episodes",
        "episode-level",
        "|e| <= 3",
        0.95,
        GuaranteeScope::Marginal,
        vec![],
        vec![],
    )
    .unwrap();
    let pol = last_pol.unwrap();
    let ok = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &g,
        &SelectionQuery {
            policy: pol.clone(),
            confirmation: Some(SelectedCandidateConfirmation {
                qoi: claim.key().clone(),
                frame: g.frame(),
                policy: pol.clone(),
                event: "|e| <= 3".to_owned(),
                design,
                successes,
                total_units: 20,
                contract: ArmContract::new(0.75, 0.05, 20).unwrap(),
                bonferroni_m: 1,
            }),
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: None,
        },
    )
    .expect("20 independent episodes must qualify");
    assert!(matches!(ok, SelectionGrantOutcome::Confirmed { .. }));
    assert!(ok.grants().holds(UsePermission::Rank));

    let line = CheckLine {
        bead: "BD-451.08",
        stage: "ed20-20-independent-episodes-honest".to_owned(),
        inputs: vec![("policy".to_owned(), pol.digest_b3())],
        outcome: "PASS",
        refusal: None,
        extra: vec![
            ("rho".to_owned(), "0.0".to_owned()),
            ("n_eff".to_owned(), "20.0".to_owned()),
            ("pool_size_m".to_owned(), "100".to_owned()),
        ],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.08\""));
}

#[test]
fn g_clm_71_pool_growth_planted_m20_reused_at_m10000_fails() {
    let started = Instant::now();
    let ctx = GrantContext::v1();
    let (claim, reg, rec) = setup(33);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };

    let ep = SelectionEpisodeId::from_label("pool-growth-episode");
    let pol_m20 = SelectionPolicy::new(
        SelectionPolicyKind::OptimizerSelected {
            policy: "top-1-max-yhat".to_owned(),
        },
        ep,
        "iid-std-normal",
        20,
        SelectedEstimand::TopRankedItem,
        "pool-scores-revealed",
        ReplicationLevel::IndependentEpisode,
    )
    .unwrap();
    let pol_m10000 = SelectionPolicy::new(
        SelectionPolicyKind::OptimizerSelected {
            policy: "top-1-max-yhat".to_owned(),
        },
        ep,
        "iid-std-normal",
        10_000,
        SelectedEstimand::TopRankedItem,
        "pool-scores-revealed",
        ReplicationLevel::IndependentEpisode,
    )
    .unwrap();

    let g_m20 = PredictiveGuarantee::register(
        TargetFrameRef::from_full_bytes([0x79; 32]),
        "pool-m20-confirmation",
        "independent-episodes",
        "|e| <= 3",
        0.95,
        GuaranteeScope::Marginal,
        vec![pol_m20],
        vec![],
    )
    .unwrap();

    let res = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &g_m20,
        &SelectionQuery {
            policy: pol_m10000.clone(),
            confirmation: None,
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: None,
        },
    );
    let err = match res {
        Ok(granted) => panic!(
            "planted defect not detected (CGR-06): fixture=pool-growth M_registered=20 M_queried=10000 \
             expected FCHEM-CLM-SELECTION-NOT-COVERED, got {granted:?}"
        ),
        Err(e) => e,
    };
    assert_eq!(err.code, RefusalCode::SelectionNotCovered);

    let line = CheckLine {
        bead: "BD-451.08",
        stage: "pool-growth-m20-to-m10000-planted".to_owned(),
        inputs: vec![
            ("guarantee".to_owned(), g_m20.digest_b3()),
            ("policy".to_owned(), pol_m10000.digest_b3()),
        ],
        outcome: "PASS",
        refusal: Some(err.code.as_str()),
        extra: vec![
            ("m_registered".to_owned(), "20".to_owned()),
            ("m_queried".to_owned(), "10000".to_owned()),
        ],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.08\""));
}

#[test]
fn g_clm_71_pool_growth_honest_matching_m_passes_and_growth_refuses() {
    let started = Instant::now();
    let ctx = GrantContext::v1();
    let (claim, reg, rec) = setup(34);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };

    let ep = SelectionEpisodeId::from_label("pool-growth-honest");
    let pol_m20 = SelectionPolicy::new(
        SelectionPolicyKind::OptimizerSelected {
            policy: "top-1-max-yhat".to_owned(),
        },
        ep,
        "iid-std-normal",
        20,
        SelectedEstimand::TopRankedItem,
        "pool-scores-revealed",
        ReplicationLevel::IndependentEpisode,
    )
    .unwrap();
    let pol_m10000 = SelectionPolicy::new(
        SelectionPolicyKind::OptimizerSelected {
            policy: "top-1-max-yhat".to_owned(),
        },
        ep,
        "iid-std-normal",
        10_000,
        SelectedEstimand::TopRankedItem,
        "pool-scores-revealed",
        ReplicationLevel::IndependentEpisode,
    )
    .unwrap();
    let g_m20 = PredictiveGuarantee::register(
        TargetFrameRef::from_full_bytes([0x79; 32]),
        "pool-m20-confirmation",
        "independent-episodes",
        "|e| <= 3",
        0.95,
        GuaranteeScope::Marginal,
        vec![pol_m20.clone()],
        vec![],
    )
    .unwrap();

    // Matching M = 20 succeeds.
    let ok = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &g_m20,
        &SelectionQuery {
            policy: pol_m20.clone(),
            confirmation: None,
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: None,
        },
    )
    .expect("matching M=20 must pass");
    assert!(ok.grants().holds(UsePermission::Rank));

    // Growing M to 10,000 refuses FCHEM-CLM-SELECTION-NOT-COVERED.
    let err = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &g_m20,
        &SelectionQuery {
            policy: pol_m10000,
            confirmation: None,
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: None,
        },
    )
    .expect_err("growing pool from M=20 to M=10,000 must refuse");
    assert_eq!(err.code, RefusalCode::SelectionNotCovered);

    let line = CheckLine {
        bead: "BD-451.08",
        stage: "pool-growth-honest".to_owned(),
        inputs: vec![
            ("guarantee".to_owned(), g_m20.digest_b3()),
            ("policy".to_owned(), pol_m20.digest_b3()),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![("m_registered".to_owned(), "20".to_owned())],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.08\""));
}

/// Property (§56.0 rule 3): over 256 seeded draws of `rho in [0, 1]` and perturbed pool sizes `M`,
/// `n_eff(20, rho)` never exceeds the 20 independent-episode count, and any `M != M_registered`
/// refuses `FCHEM-CLM-SELECTION-NOT-COVERED`.
#[test]
fn g_clm_71_episodes_property_rho_n_eff_bound_and_pool_m_sensitivity_256_cases() {
    let started = Instant::now();
    let mut rng = Rng::new(SEED_BD_451_08);
    let ctx = GrantContext::v1();
    let (claim, reg, rec) = setup(35);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };

    for case in 0..PROP_CASES {
        let rho = (rng.below(10_001) as f64) / 10_000.0;
        let n_eff = effective_sample_size(20, rho);
        assert!(
            (1.0 - 1e-12..=20.0 + 1e-12).contains(&n_eff),
            "seed={SEED_BD_451_08:#x} case={case} rho={rho}: n_eff={n_eff} out of [1, 20]"
        );
        if rho > 0.0 {
            assert!(
                n_eff < 20.0,
                "seed={SEED_BD_451_08:#x} case={case} rho={rho}: positive ICC must strictly reduce n_eff"
            );
        }

        let m_reg = 10 + rng.below(500);
        let mut m_query = 10 + rng.below(20_000);
        if m_query == m_reg {
            m_query += 1;
        }
        let ep = SelectionEpisodeId::from_seed_and_index(SEED_BD_451_08, case as u64);
        let pol_reg = SelectionPolicy::new(
            SelectionPolicyKind::OptimizerSelected {
                policy: "top-k".to_owned(),
            },
            ep,
            "law",
            m_reg,
            SelectedEstimand::TopRankedItem,
            "scores",
            ReplicationLevel::IndependentEpisode,
        )
        .unwrap();
        let pol_q = SelectionPolicy::new(
            SelectionPolicyKind::OptimizerSelected {
                policy: "top-k".to_owned(),
            },
            ep,
            "law",
            m_query,
            SelectedEstimand::TopRankedItem,
            "scores",
            ReplicationLevel::IndependentEpisode,
        )
        .unwrap();
        let g = PredictiveGuarantee::register(
            TargetFrameRef::from_full_bytes([0x7a; 32]),
            "sampling",
            "grouping",
            "event",
            0.95,
            GuaranteeScope::Marginal,
            vec![pol_reg],
            vec![],
        )
        .unwrap();
        let err = grant_under_selection(
            &claim,
            &req,
            &ctx,
            &g,
            &SelectionQuery {
                policy: pol_q,
                confirmation: None,
                selection_bound_id: None,
                allow_exploratory_label: false,
                marginal_score: None,
            },
        )
        .expect_err(&format!(
            "seed={SEED_BD_451_08:#x} case={case} m_reg={m_reg} m_query={m_query}: mismatched M was granted!"
        ));
        assert_eq!(err.code, RefusalCode::SelectionNotCovered);
    }

    let line = CheckLine {
        bead: "BD-451.08",
        stage: "episodes-and-pool-growth-property-256".to_owned(),
        inputs: vec![
            ("seed".to_owned(), format!("seed:{SEED_BD_451_08}")),
            ("cases".to_owned(), b3(format!("cases={PROP_CASES}").as_bytes())),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.08\""));
}

#[test]
fn g_clm_71_episodes_contract_conformance_readback() {
    let contract = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("CONTRACT.md"),
    )
    .expect("read crates/fchem-claim/CONTRACT.md");
    for needle in [
        "| G-CLM-71 selection episodes |",
        "tests/g_clm_71_episodes.rs::g_clm_71_episodes_planted_icc09_single_episode_fails",
        "tests/g_clm_71_episodes.rs::g_clm_71_episodes_honest_20_independent_episodes_passes",
        "| G-CLM-71 pool growth |",
        "tests/g_clm_71_episodes.rs::g_clm_71_pool_growth_planted_m20_reused_at_m10000_fails",
        "tests/g_clm_71_episodes.rs::g_clm_71_pool_growth_honest_matching_m_passes_and_growth_refuses",
    ] {
        assert!(
            contract.contains(needle),
            "CONTRACT.md missing G-CLM-71 episode/pool-growth conformance entry `{needle}`"
        );
    }
}
