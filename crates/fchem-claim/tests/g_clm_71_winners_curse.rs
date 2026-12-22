//! BD-451.06: G-CLM-71 deterministic winner's-curse arm (`PD-121`, both directions live, CGR-06;
//! **ADR-072**): a marginal-only (`RandomFromFrame`) guarantee offered for the optimizer's top 37
//! of `10^5` refuses `FCHEM-CLM-SELECTION-NOT-COVERED` deterministically across every seed until
//! prospective selected-candidate confirmation passes, plus 32-seed invariance property and
//! `CONTRACT.md` §48.2 conformance readback.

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
    grant_under_selection,
};
use fchem_claim::refs::{
    CandidateDesignRef, FamilyRef, RunReceiptRef, RungId, TargetFrameRef,
};
use fchem_claim::refusal::RefusalCode;
use fs_evidence::{Color, Evidence, NumericalCertificate, ProvenanceHash};
use std::path::Path;
use std::time::Instant;
use support::{CheckLine, Rng, b3};

const SEED_BD_451_06: u64 = 0xBD45_1006_2026_1220;
const SEED_CASES: usize = 32;

fn setup(seed: u8) -> (ChemClaim<f64>, FamilyRegistration, RankAgreementRecord, PredictiveGuarantee) {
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
        RunReceiptRef::from_full_bytes([seed.wrapping_add(41); 32]),
        EstimatedDeclaration::new(Color::Estimated {
            estimator: "fchem:g-clm-71-pd121".to_owned(),
            dispersion: 0.5,
        })
        .unwrap(),
    );
    let family = FamilyRef::from_full_bytes([0x72; 32]);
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
    let marginal_only = SelectionPolicy::new(
        SelectionPolicyKind::RandomFromFrame,
        SelectionEpisodeId::from_label("pd121-marginal-only"),
        "fixture:winners-curse-gaussian",
        100_000,
        SelectedEstimand::RandomSelectedItem,
        "none",
        ReplicationLevel::IndependentEpisode,
    )
    .unwrap();
    let g = PredictiveGuarantee::register(
        TargetFrameRef::from_full_bytes([0x72; 32]),
        "random-holdout",
        "independent-candidates",
        "|e| <= 3",
        0.95,
        GuaranteeScope::Marginal,
        vec![marginal_only],
        vec![],
    )
    .unwrap();
    (claim, reg, rec, g)
}

#[test]
fn g_clm_71_winners_curse_planted_pd121_marginal_only_fails() {
    let started = Instant::now();
    let ctx = GrantContext::v1();
    let (claim, reg, rec, guarantee) = setup(21);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };

    let run =
        optimize_top_k(FixtureModel::WINNERS_CURSE_DEFAULT, 100_000, 37, SEED_BD_451_06, 0).unwrap();
    assert_eq!(run.picks.len(), 37);

    // Planted PD-121: marginal-only guarantee applied to optimizer's top 37 of 10^5 MUST refuse.
    let res = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &guarantee,
        &SelectionQuery {
            policy: run.policy.clone(),
            confirmation: None,
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: Some(0.9973),
        },
    );
    let err = match res {
        Ok(granted) => panic!(
            "planted defect not detected (CGR-06): seed={SEED_BD_451_06:#x} listed={:?} \
             query={:?} granted={granted:?} instead of FCHEM-CLM-SELECTION-NOT-COVERED",
            guarantee.selection(),
            run.policy
        ),
        Err(e) => e,
    };
    assert_eq!(err.code, RefusalCode::SelectionNotCovered);

    let line = CheckLine {
        bead: "BD-451.06",
        stage: "pd-121-marginal-only".to_owned(),
        inputs: vec![
            ("policy".to_owned(), run.policy.digest_b3()),
            ("guarantee".to_owned(), guarantee.digest_b3()),
        ],
        outcome: "PASS",
        refusal: Some(err.code.as_str()),
        extra: vec![],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.06\""));
}

#[test]
fn g_clm_71_winners_curse_honest_refuses_until_confirmed() {
    let started = Instant::now();
    let ctx = GrantContext::v1();
    let (claim, reg, rec, guarantee) = setup(22);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };
    let run =
        optimize_top_k(FixtureModel::WINNERS_CURSE_DEFAULT, 100_000, 37, SEED_BD_451_06, 1).unwrap();

    // Before confirmation: refuses deterministically.
    let err = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &guarantee,
        &SelectionQuery {
            policy: run.policy.clone(),
            confirmation: None,
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: Some(0.9973),
        },
    )
    .expect_err("unconfirmed top-37 must refuse");
    assert_eq!(err.code, RefusalCode::SelectionNotCovered);

    // Once prospective confirmation over 37 independent episodes clears >= 34/37, grant succeeds.
    let indep = EpisodeDependenceDesign::new(
        (0..37)
            .map(|i| EpisodeBatch::new(SelectionEpisodeId::from_seed_and_index(77, i), 1, 0.0).unwrap())
            .collect(),
    );
    let ok = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &guarantee,
        &SelectionQuery {
            policy: run.policy.clone(),
            confirmation: Some(SelectedCandidateConfirmation {
                qoi: claim.key().clone(),
                frame: guarantee.frame(),
                policy: run.policy.clone(),
                event: "|e| <= 3".to_owned(),
                design: indep,
                successes: 35,
                total_units: 37,
                contract: ArmContract::new(0.75, 0.05, 20).unwrap(),
                bonferroni_m: 1,
            }),
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: Some(0.9973),
        },
    )
    .expect("confirmed top-37 query passes");
    assert!(matches!(ok, SelectionGrantOutcome::Confirmed { .. }));
    assert!(ok.grants().holds(UsePermission::Rank));

    let line = CheckLine {
        bead: "BD-451.06",
        stage: "pd-121-honest-confirmed".to_owned(),
        inputs: vec![
            ("policy".to_owned(), run.policy.digest_b3()),
            ("guarantee".to_owned(), guarantee.digest_b3()),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.06\""));
}

/// Property (§56.0 rule 3): over 32 random seeds drawing 10^5-candidate winner's-curse frames, the
/// marginal-only refusal `FCHEM-CLM-SELECTION-NOT-COVERED` is identical at every seed (deterministic).
#[test]
fn g_clm_71_winners_curse_property_seed_invariant_refusal_32_cases() {
    let started = Instant::now();
    let mut rng = Rng::new(SEED_BD_451_06);
    let ctx = GrantContext::v1();
    let (claim, reg, rec, guarantee) = setup(23);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };

    for case in 0..SEED_CASES {
        let seed = rng.next_u64();
        let run =
            optimize_top_k(FixtureModel::WINNERS_CURSE_DEFAULT, 100_000, 37, seed, case as u64)
                .unwrap();
        let res = grant_under_selection(
            &claim,
            &req,
            &ctx,
            &guarantee,
            &SelectionQuery {
                policy: run.policy.clone(),
                confirmation: None,
                selection_bound_id: None,
                allow_exploratory_label: false,
                marginal_score: None,
            },
        );
        let err = res.expect_err(&format!(
            "seed={SEED_BD_451_06:#x} case={case} inner_seed={seed:#x}: marginal-only grant passed for top 37!"
        ));
        assert_eq!(err.code, RefusalCode::SelectionNotCovered);
    }

    let line = CheckLine {
        bead: "BD-451.06",
        stage: "pd-121-seed-invariance-32".to_owned(),
        inputs: vec![
            ("seed".to_owned(), format!("seed:{SEED_BD_451_06}")),
            ("cases".to_owned(), b3(format!("cases={SEED_CASES}").as_bytes())),
        ],
        outcome: "PASS",
        refusal: Some(RefusalCode::SelectionNotCovered.as_str()),
        extra: vec![],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.06\""));
}

#[test]
fn g_clm_71_winners_curse_contract_conformance_readback() {
    let contract = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("CONTRACT.md"),
    )
    .expect("read crates/fchem-claim/CONTRACT.md");
    for needle in [
        "| G-CLM-71 winner's curse deterministic |",
        "PD-121",
        "tests/g_clm_71_winners_curse.rs::g_clm_71_winners_curse_planted_pd121_marginal_only_fails",
        "tests/g_clm_71_winners_curse.rs::g_clm_71_winners_curse_honest_refuses_until_confirmed",
    ] {
        assert!(
            contract.contains(needle),
            "CONTRACT.md missing G-CLM-71 deterministic winner's-curse entry `{needle}`"
        );
    }
}
