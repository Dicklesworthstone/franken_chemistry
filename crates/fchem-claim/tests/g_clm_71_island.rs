//! BD-451.05: G-CLM-71 island arm (`PD-170`, both directions live, CGR-06; **ADR-072**):
//! - Planted PD-170: 1% `+100` island passes random 37-unit holdout (~0.999) while optimizer's
//!   top 37 lie in the island, score 0/37, and refuse `FCHEM-CLM-SELECTION-NOT-COVERED` (keeping
//!   the truthful marginal score).
//! - Honest: score-calibrated predictor (`y = y_hat + eps`, `eps ~ N(0, 1)` independent of `y_hat`
//!   and selection) passes selected-candidate confirmation (`>= 34/37`, `P > 0.9999`).
//! - 64-frame seeded property + `CONTRACT.md` §48.2 conformance readback.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::claim::{
    ChemClaim, ClaimKey, ClaimParts, EstimatedDeclaration, MaturityLevel, QuantityKind,
};
use fchem_claim::form::{ClaimForm, ClaimSubject, SubjectRef};
use fchem_claim::origin::ModelSource;
use fchem_claim::permission::selection_fixtures::{FixtureModel, optimize_top_k, random_holdout};
use fchem_claim::permission::{
    ArmContract, EpisodeBatch, EpisodeDependenceDesign, FamilyRegistration, GrantContext,
    GrantRequest, GuaranteeScope, PredictiveGuarantee, RankAgreementRecord, ReplicationLevel,
    ScoredPair, SelectedCandidateConfirmation, SelectedEstimand, SelectionEpisodeId,
    SelectionGrantOutcome, SelectionPolicy, SelectionPolicyKind, SelectionQuery, UsePermission,
    grant_under_selection,
};
use fchem_claim::refs::{
    CandidateDesignRef, FamilyRef, RunReceiptRef, RungId, TargetFrameRef,
};
use fchem_claim::refusal::RefusalCode;
use fs_evidence::{Color, Evidence, NumericalCertificate, ProvenanceHash};
use std::path::Path;
use std::time::Instant;
use support::{CheckLine, b3};

const SEED_BD_451_05: u64 = 0xBD45_1005_2026_1220;
const PROP_FRAMES: u64 = 64;

fn fixture_grant_setup(seed: u8) -> (ChemClaim<f64>, FamilyRegistration, RankAgreementRecord, PredictiveGuarantee) {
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
        RunReceiptRef::from_full_bytes([seed.wrapping_add(31); 32]),
        EstimatedDeclaration::new(Color::Estimated {
            estimator: "fchem:g-clm-71-island".to_owned(),
            dispersion: 0.5,
        })
        .unwrap(),
    );
    let family = FamilyRef::from_full_bytes([0x71; 32]);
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
    let marginal_pol = SelectionPolicy::new(
        SelectionPolicyKind::RandomFromFrame,
        SelectionEpisodeId::from_label("marginal-37-holdout"),
        "fixture:pd170-island-1pct-plus100",
        10_000,
        SelectedEstimand::RandomSelectedItem,
        "none",
        ReplicationLevel::IndependentEpisode,
    )
    .unwrap();
    let g = PredictiveGuarantee::register(
        TargetFrameRef::from_full_bytes([0x71; 32]),
        "random-37-holdout",
        "independent-candidates",
        "|y - y_hat| <= 3",
        0.95,
        GuaranteeScope::Marginal,
        vec![marginal_pol],
        vec![],
    )
    .unwrap();
    (claim, reg, rec, g)
}

/// A confirmation over 37 independent episodes: the frozen policy "take the top pick of 10,000" runs on 37 fresh
/// frames, and each episode is one unit (§27.3; ED-20). Returns it with a later query under the same policy.
fn confirm_over_37_frames(
    model: FixtureModel,
    claim: &ChemClaim<f64>,
    guarantee: &PredictiveGuarantee,
) -> (SelectedCandidateConfirmation, SelectionPolicy) {
    let runs: Vec<_> = (0..37)
        .map(|i| optimize_top_k(model, 10_000, 1, SEED_BD_451_05, 100 + i).unwrap())
        .collect();
    let batches = runs
        .iter()
        .map(|r| EpisodeBatch::new(r.episode_id, 1, 0.0).unwrap())
        .collect();
    let confirmation = SelectedCandidateConfirmation {
        qoi: claim.key().clone(),
        frame: guarantee.frame(),
        policy: runs[0].policy.clone(),
        event: "|y - y_hat| <= 3".to_owned(),
        design: EpisodeDependenceDesign::new(batches),
        successes: runs.iter().map(|r| r.success_count()).sum(),
        total_units: 37,
        contract: ArmContract::new(0.75, 0.05, 20).unwrap(),
        bonferroni_m: 1,
    };
    let later = optimize_top_k(model, 10_000, 1, SEED_BD_451_05, 200).unwrap();
    (confirmation, later.policy)
}

#[test]
fn g_clm_71_island_planted_pd170_fails() {
    let started = Instant::now();
    let ctx = GrantContext::v1();
    let (claim, reg, rec, guarantee) = fixture_grant_setup(11);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };

    // 1. Random 37-unit holdout on PD-170 passes (>= 34/37; P ~= 0.999).
    let holdout = random_holdout(FixtureModel::PD170_DEFAULT, 37, SEED_BD_451_05, 0);
    let holdout_succ = holdout.iter().filter(|c| c.succeeded).count() as u32;
    assert!(
        holdout_succ >= 34,
        "PD-170 random 37-unit holdout expected >= 34/37, got {holdout_succ}/37"
    );

    // 2. Optimizer's top 37 on 10,000-candidate frame lie 37/37 in the island and score 0/37.
    let opt = optimize_top_k(FixtureModel::PD170_DEFAULT, 10_000, 37, SEED_BD_451_05, 0).unwrap();
    let island_cnt = opt.island_count();
    assert_eq!(island_cnt, 37, "top 37 on PD-170 must lie in island");
    assert_eq!(opt.success_count(), 0, "top 37 on PD-170 must score 0/37");
    let (confirmation, later_policy) =
        confirm_over_37_frames(FixtureModel::PD170_DEFAULT, &claim, &guarantee);
    let confirm_succ = confirmation.successes;
    assert_eq!(confirm_succ, 0, "the top pick of each of 37 frames must fail too");

    // 3. Optimizer-use request (both direct and with failed 0/37 confirmation) MUST refuse FCHEM-CLM-SELECTION-NOT-COVERED.
    let res = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &guarantee,
        &SelectionQuery {
            policy: later_policy,
            confirmation: Some(confirmation),
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: Some(f64::from(holdout_succ) / 37.0),
        },
    );
    let err = match res {
        Ok(granted) => panic!(
            "planted defect not detected (CGR-06): fixture=PD-170 holdout={holdout_succ}/37 \
             island={island_cnt}/37 confirm={confirm_succ}/37 expected FCHEM-CLM-SELECTION-NOT-COVERED, got {granted:?}"
        ),
        Err(e) => e,
    };
    assert_eq!(err.code, RefusalCode::SelectionNotCovered);
    assert!(err.reason.contains("0/37"), "refused for another reason: {}", err.reason);

    // 4. Exploratory label preserves the truthful marginal score while holding PriorUse only.
    let exp = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &guarantee,
        &SelectionQuery {
            policy: opt.policy.clone(),
            confirmation: None,
            selection_bound_id: None,
            allow_exploratory_label: true,
            marginal_score: Some(f64::from(holdout_succ) / 37.0),
        },
    )
    .expect("exploratory fallback preserves marginal score");
    assert_eq!(exp.grants().kinds(), vec![UsePermission::SeedPrior]);

    let line = CheckLine {
        bead: "BD-451.05",
        stage: "pd-170-island".to_owned(),
        inputs: vec![
            ("policy".to_owned(), opt.policy.digest_b3()),
            ("guarantee".to_owned(), guarantee.digest_b3()),
        ],
        outcome: "PASS",
        refusal: Some(err.code.as_str()),
        extra: vec![
            ("holdout_successes".to_owned(), holdout_succ.to_string()),
            ("island_count".to_owned(), island_cnt.to_string()),
            ("confirmation_successes".to_owned(), confirm_succ.to_string()),
        ],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.05\""));
}

#[test]
fn g_clm_71_island_honest_score_calibrated_passes() {
    let started = Instant::now();
    let ctx = GrantContext::v1();
    let (claim, reg, rec, guarantee) = fixture_grant_setup(12);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };

    let (confirmation, later_policy) =
        confirm_over_37_frames(FixtureModel::HONEST_DEFAULT, &claim, &guarantee);
    let confirm_succ = confirmation.successes;
    assert!(
        confirm_succ >= 34,
        "honest score-calibrated predictor expected >= 34/37, got {confirm_succ}/37"
    );

    let outcome = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &guarantee,
        &SelectionQuery {
            policy: later_policy.clone(),
            confirmation: Some(confirmation),
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: Some(0.9973),
        },
    )
    .expect("honest score-calibrated predictor must pass selected confirmation");
    assert!(matches!(outcome, SelectionGrantOutcome::Confirmed { .. }));
    assert!(outcome.grants().holds(UsePermission::Rank));

    let line = CheckLine {
        bead: "BD-451.05",
        stage: "honest-score-calibrated".to_owned(),
        inputs: vec![
            ("policy".to_owned(), later_policy.digest_b3()),
            ("guarantee".to_owned(), guarantee.digest_b3()),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![("confirmation_successes".to_owned(), confirm_succ.to_string())],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.05\""));
}

/// Property (§56.0 rule 3): over 64 seeded 10,000-candidate frames from PD-170 and Honest models,
/// PD-170's top 37 ALWAYS lie in the island (0/37) and Honest's top 37 ALWAYS meet >= 34/37.
#[test]
fn g_clm_71_island_property_seeded_frames_64_cases() {
    let started = Instant::now();
    for frame_idx in 0..PROP_FRAMES {
        let pd = optimize_top_k(FixtureModel::PD170_DEFAULT, 10_000, 37, SEED_BD_451_05, frame_idx)
            .unwrap();
        assert_eq!(
            pd.island_count(),
            37,
            "seed={SEED_BD_451_05:#x} frame={frame_idx}: PD-170 top 37 not all in island ({}/37)",
            pd.island_count()
        );
        assert_eq!(
            pd.success_count(),
            0,
            "seed={SEED_BD_451_05:#x} frame={frame_idx}: PD-170 top 37 scored {}/37 != 0",
            pd.success_count()
        );

        let honest =
            optimize_top_k(FixtureModel::HONEST_DEFAULT, 10_000, 37, SEED_BD_451_05, frame_idx)
                .unwrap();
        assert!(
            honest.success_count() >= 34,
            "seed={SEED_BD_451_05:#x} frame={frame_idx}: honest top 37 scored {}/37 < 34",
            honest.success_count()
        );
    }

    let line = CheckLine {
        bead: "BD-451.05",
        stage: "island-seeded-frames-64".to_owned(),
        inputs: vec![
            ("seed".to_owned(), format!("seed:{SEED_BD_451_05}")),
            ("cases".to_owned(), b3(format!("frames={PROP_FRAMES}").as_bytes())),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.05\""));
}

#[test]
fn g_clm_71_island_contract_conformance_readback() {
    let contract = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("CONTRACT.md"),
    )
    .expect("read crates/fchem-claim/CONTRACT.md");
    for needle in [
        "| G-CLM-71 island |",
        "PD-170",
        "tests/g_clm_71_island.rs::g_clm_71_island_planted_pd170_fails",
        "tests/g_clm_71_island.rs::g_clm_71_island_honest_score_calibrated_passes",
    ] {
        assert!(
            contract.contains(needle),
            "CONTRACT.md missing G-CLM-71 island conformance entry `{needle}`"
        );
    }
}
