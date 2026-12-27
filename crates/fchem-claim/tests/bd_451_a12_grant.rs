//! BD-451.03: Admission clause A12's check in `grant_under_selection()` (`INV-CLM-72`, **ADR-072**,
//! `OPEN-CLM-70`, `OPEN-CLM-02`): unit tests per policy (`RandomFromFrame`, `PreNamed`,
//! `OptimizerSelected`), exploratory label holding `PriorUse` only with truthful marginal score,
//! route (b) refusal under OPEN-CLM-70, `FCHEM-CLM-NO-IMPLICATION` on unsupported request, and
//! 256-case coverage and monotonicity properties.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::claim::{
    ChemClaim, ClaimKey, ClaimParts, EstimatedDeclaration, MaturityLevel, QuantityKind,
};
use fchem_claim::form::{ClaimForm, ClaimSubject, SubjectRef};
use fchem_claim::origin::ModelSource;
use fchem_claim::permission::{
    ArmContract, EXPLORATORY_SELECTION_LABEL, EndpointRequirement, EpisodeBatch,
    EpisodeDependenceDesign, FamilyRegistration, GrantContext, GrantMacaroon, GrantRequest,
    GuaranteeRegistry, GuaranteeScope, MacaroonRequest, PredictiveGuarantee, RankAgreementRecord,
    ReplicationLevel, ScoredPair, SelectedCandidateConfirmation, SelectedEstimand,
    SelectionEpisodeId, SelectionGrantOutcome, SelectionPolicy, SelectionPolicyKind,
    SelectionQuery, UsePermission, UseRequest, grant, grant_under_selection,
};
use fchem_claim::refs::{
    CandidateDesignRef, FamilyRef, RunReceiptRef, RungId, TargetFrameRef,
};
use fchem_claim::refusal::RefusalCode;
use fs_evidence::{Color, Evidence, NumericalCertificate, ProvenanceHash};
use std::time::Instant;
use support::{CheckLine, Rng, b3};

const SEED_BD_451_03_COV: u64 = 0xBD45_1003_2026_1220;
const SEED_BD_451_03_MONO: u64 = 0xBD45_1003_A202_6122;
const PROP_CASES: usize = 256;

fn sample_claim(seed: u8) -> ChemClaim<f64> {
    sample_claim_at(seed, MaturityLevel::L2)
}

fn sample_claim_at(seed: u8, provider_level: MaturityLevel) -> ChemClaim<f64> {
    let mut ev = Evidence::exact(360.0 + f64::from(seed), ProvenanceHash(u64::from(seed)));
    ev.numerical = NumericalCertificate::estimate(359.0, 361.0);
    ev.model.in_domain = true;
    ChemClaim::computed(
        ClaimParts {
            key: ClaimKey::new("glass_transition.sr1a-gc").unwrap(),
            subject: ClaimSubject {
                subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([seed; 32])),
                checkpoint: None,
            },
            evidence: ev,
            form: ClaimForm::Absolute,
            quantity: QuantityKind::Empirical,
            provider_level,
        },
        ModelSource::Rung(RungId::from_full_bytes([0x14; 32])),
        RunReceiptRef::from_full_bytes([seed.wrapping_add(19); 32]),
        EstimatedDeclaration::new(Color::Estimated {
            estimator: "fchem:bd451-a12".to_owned(),
            dispersion: 0.5,
        })
        .unwrap(),
    )
}

fn rank_fixture(family: FamilyRef) -> (FamilyRegistration, RankAgreementRecord) {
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
    (reg, rec)
}

fn make_guarantee(policies: Vec<SelectionPolicy>) -> PredictiveGuarantee {
    PredictiveGuarantee::register(
        TargetFrameRef::from_full_bytes([0x63; 32]),
        "iid-holdout",
        "specimen-lot",
        "|y - y_hat| <= 3",
        0.95,
        GuaranteeScope::Marginal,
        policies,
        vec![],
    )
    .unwrap()
}

fn policy_of(kind: SelectionPolicyKind, ep: u64, m: u64, est: SelectedEstimand) -> SelectionPolicy {
    SelectionPolicy::new(
        kind,
        SelectionEpisodeId::from_seed_and_index(303, ep),
        "frame-v1",
        m,
        est,
        "none",
        ReplicationLevel::IndependentEpisode,
    )
    .unwrap()
}

#[test]
fn bd_451_03_unit_each_policy_exploratory_label_open_clm_70_and_no_implication() {
    let started = Instant::now();
    let ctx = GrantContext::v1();
    let family = FamilyRef::from_full_bytes([0x43; 32]);
    let (reg, rec) = rank_fixture(family);
    let claim = sample_claim(3);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };

    let p_rand = policy_of(SelectionPolicyKind::RandomFromFrame, 1, 100, SelectedEstimand::RandomSelectedItem);
    let p_pre = policy_of(
        SelectionPolicyKind::PreNamed {
            candidate_tag: "pre-alpha".to_owned(),
        },
        2,
        100,
        SelectedEstimand::TopRankedItem,
    );
    let p_opt = policy_of(
        SelectionPolicyKind::OptimizerSelected {
            policy: "top-20-greedy".to_owned(),
        },
        3,
        20,
        SelectedEstimand::AllItemsInBatch,
    );

    // 1. Each of the 3 policies is accepted ONLY under a guarantee listing it with exact episode/M/estimand,
    // and refused FCHEM-CLM-SELECTION-NOT-COVERED otherwise.
    for (p_listed, p_mismatch) in [
        (
            p_rand.clone(),
            policy_of(SelectionPolicyKind::RandomFromFrame, 1, 500, SelectedEstimand::RandomSelectedItem),
        ),
        (
            p_pre.clone(),
            policy_of(
                SelectionPolicyKind::PreNamed {
                    candidate_tag: "pre-beta".to_owned(),
                },
                2,
                100,
                SelectedEstimand::TopRankedItem,
            ),
        ),
        (
            p_opt.clone(),
            policy_of(
                SelectionPolicyKind::OptimizerSelected {
                    policy: "top-20-greedy".to_owned(),
                },
                3,
                10_000,
                SelectedEstimand::AllItemsInBatch,
            ),
        ),
    ] {
        let g = make_guarantee(vec![p_listed.clone()]);
        let ok = grant_under_selection(
            &claim,
            &req,
            &ctx,
            &g,
            &SelectionQuery {
                policy: p_listed.clone(),
                confirmation: None,
                selection_bound_id: None,
                allow_exploratory_label: false,
                marginal_score: Some(0.997),
            },
        )
        .expect("listed policy must pass A12");
        assert!(matches!(ok, SelectionGrantOutcome::Covered { .. }));
        assert!(ok.grants().holds(UsePermission::Rank));

        let err = grant_under_selection(
            &claim,
            &req,
            &ctx,
            &g,
            &SelectionQuery {
                policy: p_mismatch,
                confirmation: None,
                selection_bound_id: None,
                allow_exploratory_label: false,
                marginal_score: Some(0.997),
            },
        )
        .expect_err("unlisted policy / M / episode must refuse");
        assert_eq!(err.code, RefusalCode::SelectionNotCovered);
    }

    // 2. Exploratory label (route c): uncovered optimizer-selected query with label holds PriorUse ONLY
    // and preserves truthful marginal score; without label it refuses.
    let g_marginal_only = make_guarantee(vec![p_rand.clone()]);
    let exp = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &g_marginal_only,
        &SelectionQuery {
            policy: p_opt.clone(),
            confirmation: None,
            selection_bound_id: None,
            allow_exploratory_label: true,
            marginal_score: Some(0.9973),
        },
    )
    .expect("exploratory label fallback succeeds");
    match &exp {
        SelectionGrantOutcome::Exploratory {
            label,
            marginal_score,
            grants,
            ..
        } => {
            assert_eq!(*label, EXPLORATORY_SELECTION_LABEL);
            assert_eq!(*marginal_score, Some(0.9973));
            assert!(grants.holds(UsePermission::SeedPrior));
            assert!(!grants.holds(UsePermission::Rank));
            assert!(!grants.holds(UsePermission::AnchoredDelta));
            assert!(!grants.holds(UsePermission::AbsoluteThreshold));
            assert_eq!(grants.kinds(), vec![UsePermission::SeedPrior]);
        }
        other => panic!("expected Exploratory fallback, got {other:?}"),
    }

    let err_no_label = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &g_marginal_only,
        &SelectionQuery {
            policy: p_opt.clone(),
            confirmation: None,
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: Some(0.9973),
        },
    )
    .expect_err("uncovered optimizer query without label must refuse");
    assert_eq!(err_no_label.code, RefusalCode::SelectionNotCovered);

    // 3. Route (b) refuses while OPEN-CLM-70 registers no selection-aware bound.
    let err_bound = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &g_marginal_only,
        &SelectionQuery {
            policy: p_opt.clone(),
            confirmation: None,
            selection_bound_id: Some("unregistered-conformal-selection-v0".to_owned()),
            allow_exploratory_label: true,
            marginal_score: Some(0.9973),
        },
    )
    .expect_err("route (b) must refuse under OPEN-CLM-70 default");
    assert_eq!(err_bound.code, RefusalCode::SelectionNotCovered);

    // 4. Route (a): 36 successes over 37 independent episodes of an earlier run of the same frozen policy pass
    // (OPEN-CLM-02), and yield a new guarantee that lists the confirmed policy (§27.3).
    let episodes = |n: u64, picks: u32| {
        EpisodeDependenceDesign::new(
            (0..n)
                .map(|i| {
                    let id = SelectionEpisodeId::from_seed_and_index(9, i);
                    EpisodeBatch::new(id, picks, 0.0).unwrap()
                })
                .collect(),
        )
    };
    let earlier_run = SelectionPolicy {
        episode_id: SelectionEpisodeId::from_seed_and_index(303, 99),
        ..p_opt.clone()
    };
    let conf_ok = SelectedCandidateConfirmation {
        qoi: claim.key().clone(),
        frame: g_marginal_only.frame(),
        policy: earlier_run,
        event: "|y - y_hat| <= 3".to_owned(),
        design: episodes(37, 1),
        successes: 36,
        total_units: 37,
        contract: ArmContract::new(0.75, 0.05, 20).unwrap(),
        bonferroni_m: 1,
    };
    let ask = |confirmation: SelectedCandidateConfirmation| {
        grant_under_selection(
            &claim,
            &req,
            &ctx,
            &g_marginal_only,
            &SelectionQuery {
                policy: p_opt.clone(),
                confirmation: Some(confirmation),
                selection_bound_id: None,
                allow_exploratory_label: false,
                marginal_score: Some(0.9973),
            },
        )
    };
    let confirmed = ask(conf_ok.clone()).expect("valid route (a) confirmation passes");
    let SelectionGrantOutcome::Confirmed {
        guarantee: new_guarantee,
        marginal_score,
        grants,
    } = &confirmed
    else {
        panic!("expected Confirmed, got {confirmed:?}");
    };
    assert!(grants.holds(UsePermission::Rank));
    assert_eq!(*marginal_score, Some(0.9973), "the marginal score is reported beside it");
    assert_eq!(new_guarantee.selection(), std::slice::from_ref(&p_opt));
    assert_eq!(new_guarantee.level().to_bits(), 0.75_f64.to_bits(), "p0, not the marginal level");
    assert_ne!(new_guarantee.id(), g_marginal_only.id());
    let mut registry = GuaranteeRegistry::new();
    registry.insert(g_marginal_only.clone());
    assert!(
        registry.resolve_empirical_grants(grants).is_err(),
        "the grants must bind the confirmed guarantee, not the marginal one"
    );
    registry.insert((**new_guarantee).clone());
    assert!(registry.resolve_empirical_grants(grants).is_ok());

    // The same record refuses when its units are not its episodes, and for any other quantity, frame or frozen policy
    // (fc-bd-451-gpa.12).
    let few = SelectedCandidateConfirmation {
        design: episodes(20, 1),
        ..conf_ok.clone()
    };
    let many_picks = SelectedCandidateConfirmation {
        design: episodes(20, 5),
        successes: 100,
        total_units: 100,
        ..conf_ok.clone()
    };
    for (what, planted) in [("20 episodes offered as 37 units", few), ("100 picks from 20 episodes", many_picks)] {
        let err = ask(planted).expect_err(what);
        assert_eq!(err.code, RefusalCode::InsufficientClusters, "{what}");
    }
    type Plant = fn(&mut SelectedCandidateConfirmation);
    let others: [(&str, Plant); 8] = [
        ("quantity", |c| c.qoi = ClaimKey::new("density.sr1a-gc").unwrap()),
        ("frame", |c| c.frame = TargetFrameRef::from_full_bytes([0x64; 32])),
        ("optimizer", |c| {
            c.policy.kind = SelectionPolicyKind::OptimizerSelected {
                policy: "top-20-ucb".to_owned(),
            }
        }),
        ("frame law", |c| c.policy.frame_law = "frame-v2".to_owned()),
        ("pool size", |c| c.policy.pool_size_m = 10_000),
        ("estimand", |c| c.policy.estimand = SelectedEstimand::TopRankedItem),
        ("revealed information", |c| c.policy.revealed_info = "first batch".to_owned()),
        ("replication level", |c| {
            c.policy.replication_level = ReplicationLevel::within_episode(0.9).unwrap()
        }),
    ];
    for (what, edit) in others {
        let mut planted = conf_ok.clone();
        edit(&mut planted);
        let err = ask(planted).expect_err(what);
        assert_eq!(err.code, RefusalCode::SelectionNotCovered, "{what}");
        assert!(err.reason.contains("was made for another"), "{what}: {}", err.reason);
    }

    // 5. Request for an unheld kind allowed by the policy row (`AnchoredDelta` under `sr2.cellular`,
    // without a contrast record) refuses FCHEM-CLM-NO-IMPLICATION (BD-450 rule, unchanged).
    let cell_req = GrantRequest {
        scope: "sr2.cellular",
        ..GrantRequest::default()
    };
    let cell_grant = grant_under_selection(
        &claim,
        &cell_req,
        &ctx,
        &g_marginal_only,
        &SelectionQuery {
            policy: p_rand.clone(),
            confirmation: None,
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: None,
        },
    )
    .expect("sr2.cellular SeedPrior grant passes");
    let ep_req = EndpointRequirement::accepting(&[
        UsePermission::SeedPrior,
        UsePermission::AnchoredDelta,
    ]);
    let at = std::collections::BTreeMap::new();
    let err_no_imp = cell_grant
        .grants()
        .authorize(
            claim.id(),
            &UseRequest::AnchoredDelta {
                edit_class: fchem_claim::form::EditClassId::ComponentSlotChoice,
                anchor: fchem_claim::refs::AnchorRef::from_full_bytes([0x63; 32]),
                at: &at,
            },
            &ep_req,
        )
        .expect_err("unheld AnchoredDelta allowed by policy row must refuse FCHEM-CLM-NO-IMPLICATION");
    assert_eq!(err_no_imp.code, RefusalCode::NoImplication);

    let line = CheckLine {
        bead: "BD-451.03",
        stage: "a12-policy-unit".to_owned(),
        inputs: vec![
            ("guarantee".to_owned(), g_marginal_only.digest_b3()),
            ("selection_policy".to_owned(), p_opt.digest_b3()),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.03\""));
}

fn draw_random_policy(rng: &mut Rng) -> SelectionPolicy {
    let kind = match rng.below(3) {
        0 => SelectionPolicyKind::RandomFromFrame,
        1 => SelectionPolicyKind::PreNamed {
            candidate_tag: format!("tag-{}", rng.below(6)),
        },
        _ => SelectionPolicyKind::OptimizerSelected {
            policy: format!("opt-{}", rng.below(6)),
        },
    };
    let ep = SelectionEpisodeId::from_seed_and_index(17, rng.below(6));
    let m = [20u64, 100, 1_000, 10_000][(rng.below(4)) as usize];
    let est = SelectedEstimand::ALL[(rng.below(4)) as usize];
    SelectionPolicy::new(
        kind,
        ep,
        format!("law-{}", rng.below(3)),
        m,
        est,
        "none",
        ReplicationLevel::IndependentEpisode,
    )
    .unwrap()
}

/// Property 1 (Coverage; §56.0 rule 3): over 256 seeded guarantees and queries across the 3 policy
/// variants, a grant NEVER applies when the query's policy, episode scope, or pool size is not listed.
#[test]
fn bd_451_03_property_coverage_unlisted_policy_always_refuses_256_cases() {
    let started = Instant::now();
    let mut rng = Rng::new(SEED_BD_451_03_COV);
    let ctx = GrantContext::v1();
    let family = FamilyRef::from_full_bytes([0x44; 32]);
    let (reg, rec) = rank_fixture(family);
    let claim = sample_claim(4);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };

    for case in 0..PROP_CASES {
        let n_listed = 1 + (rng.below(4) as usize);
        let listed: Vec<SelectionPolicy> = (0..n_listed).map(|_| draw_random_policy(&mut rng)).collect();
        let g = make_guarantee(listed.clone());
        let query_pol = if rng.below(2) == 0 {
            listed[(rng.below(n_listed as u64)) as usize].clone()
        } else {
            draw_random_policy(&mut rng)
        };
        let is_covered = listed.iter().any(|p| p == &query_pol);

        let res = grant_under_selection(
            &claim,
            &req,
            &ctx,
            &g,
            &SelectionQuery {
                policy: query_pol.clone(),
                confirmation: None,
                selection_bound_id: None,
                allow_exploratory_label: false,
                marginal_score: None,
            },
        );
        if is_covered {
            assert!(
                matches!(res, Ok(SelectionGrantOutcome::Covered { .. })),
                "seed={SEED_BD_451_03_COV:#x} case={case}: listed policy refused: {res:?}\nlisted={listed:?}\nquery={query_pol:?}"
            );
        } else {
            let err = res.expect_err(&format!(
                "seed={SEED_BD_451_03_COV:#x} case={case}: UNLISTED policy was granted!\nlisted={listed:?}\nquery={query_pol:?}"
            ));
            assert_eq!(err.code, RefusalCode::SelectionNotCovered);
        }
    }

    let line = CheckLine {
        bead: "BD-451.03",
        stage: "a12-coverage-property-256".to_owned(),
        inputs: vec![
            ("seed".to_owned(), format!("seed:{SEED_BD_451_03_COV}")),
            ("cases".to_owned(), b3(format!("cases={PROP_CASES}").as_bytes())),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.03\""));
}

/// Property 2 (Monotonicity; §56.0 rule 3): over 256 seeded guarantees and queries, removing a
/// policy from a guarantee NEVER adds a grant.
#[test]
fn bd_451_03_property_monotonicity_removing_policy_never_adds_grant_256_cases() {
    let started = Instant::now();
    let mut rng = Rng::new(SEED_BD_451_03_MONO);
    let ctx = GrantContext::v1();
    let family = FamilyRef::from_full_bytes([0x45; 32]);
    let (reg, rec) = rank_fixture(family);
    let claim = sample_claim(5);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };

    for case in 0..PROP_CASES {
        let n_listed = 1 + (rng.below(4) as usize);
        let listed: Vec<SelectionPolicy> = (0..n_listed).map(|_| draw_random_policy(&mut rng)).collect();
        let g_full = make_guarantee(listed.clone());
        let drop_idx = (rng.below(n_listed as u64)) as usize;
        let g_smaller = g_full.without_policy(&listed[drop_idx]).unwrap();

        let query_pol = if rng.below(2) == 0 {
            listed[(rng.below(n_listed as u64)) as usize].clone()
        } else {
            draw_random_policy(&mut rng)
        };
        let q = SelectionQuery {
            policy: query_pol.clone(),
            confirmation: None,
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: None,
        };
        let full_res = grant_under_selection(&claim, &req, &ctx, &g_full, &q);
        let smaller_res = grant_under_selection(&claim, &req, &ctx, &g_smaller, &q);
        let full_kinds = full_res.map(|o| o.grants().kinds()).unwrap_or_default();
        let smaller_kinds = smaller_res.map(|o| o.grants().kinds()).unwrap_or_default();

        for k in &smaller_kinds {
            assert!(
                full_kinds.contains(k),
                "seed={SEED_BD_451_03_MONO:#x} case={case}: removing policy added grant {k:?} (full={full_kinds:?}, smaller={smaller_kinds:?})"
            );
        }
    }

    let line = CheckLine {
        bead: "BD-451.03",
        stage: "a12-monotonicity-property-256".to_owned(),
        inputs: vec![
            ("seed".to_owned(), format!("seed:{SEED_BD_451_03_MONO}")),
            ("cases".to_owned(), b3(format!("cases={PROP_CASES}").as_bytes())),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.03\""));
}

/// FW-68.04: exercise `GrantMacaroon::mint_from_grant_set` and `SelectionGrantOutcome::exploratory_label`
/// on real covered and exploratory grant outcomes, verifying honest bindings and planted refusals.
#[test]
fn fw_68_04_mint_from_grant_set_and_exploratory_label_honest_and_planted() {
    let ctx = GrantContext::v1();
    let family = FamilyRef::from_full_bytes([0x68; 32]);
    let (reg, rec) = rank_fixture(family);
    let claim = sample_claim(68);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };
    let p_rand = policy_of(SelectionPolicyKind::RandomFromFrame, 1, 100, SelectedEstimand::RandomSelectedItem);
    let p_opt = policy_of(
        SelectionPolicyKind::OptimizerSelected { policy: "top-10".to_owned() },
        2,
        10,
        SelectedEstimand::TopRankedItem,
    );
    let guarantee = make_guarantee(vec![p_rand.clone()]);

    // 1. Covered outcome: exploratory_label() is None; macaroon minted from GrantSet authorizes Rank only.
    let covered = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &guarantee,
        &SelectionQuery {
            policy: p_rand,
            confirmation: None,
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: Some(0.95),
        },
    )
    .expect("covered query passes");
    assert_eq!(covered.exploratory_label(), None);

    let root_key = [0x68_u8; 32];
    let tok = GrantMacaroon::mint_from_grant_set(covered.grants(), &root_key, 260.0, 340.0)
        .expect("mint macaroon from GrantSet");
    let ask = |permission: UsePermission, temp_k: f64| MacaroonRequest {
        claim: covered.grants().claim(),
        policy_fingerprint: covered.grants().policy_fingerprint(),
        permission,
        temp_k,
        subject: None,
    };
    tok.verify(&root_key, &ask(UsePermission::Rank, 300.0))
        .expect("granted Rank within temperature window verifies");

    // Planted wrong outputs on covered macaroon must refuse:
    // (a) ungranted AnchoredDelta permission
    assert_eq!(
        tok.verify(&root_key, &ask(UsePermission::AnchoredDelta, 300.0))
            .unwrap_err()
            .code,
        RefusalCode::PermissionExceeded
    );
    // (b) temperature outside minted window
    assert_eq!(
        tok.verify(&root_key, &ask(UsePermission::Rank, 360.0))
            .unwrap_err()
            .code,
        RefusalCode::PermissionExceeded
    );
    // (c) inverted root window refused at mint time
    assert_eq!(
        GrantMacaroon::mint_from_grant_set(covered.grants(), &root_key, 350.0, 250.0)
            .unwrap_err()
            .code,
        RefusalCode::PermissionExceeded
    );

    // 2. Exploratory outcome: exploratory_label() returns the exact §6.4 label; macaroon holds SeedPrior only.
    let exploratory = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &guarantee,
        &SelectionQuery {
            policy: p_opt,
            confirmation: None,
            selection_bound_id: None,
            allow_exploratory_label: true,
            marginal_score: Some(0.95),
        },
    )
    .expect("exploratory query passes with label");
    assert_eq!(exploratory.exploratory_label(), Some(EXPLORATORY_SELECTION_LABEL));
    assert_ne!(exploratory.exploratory_label(), None);

    let exp_tok = GrantMacaroon::mint_from_grant_set(exploratory.grants(), &root_key, 260.0, 340.0)
        .expect("mint macaroon from exploratory GrantSet");
    exp_tok
        .verify(&root_key, &ask(UsePermission::SeedPrior, 300.0))
        .expect("exploratory SeedPrior verifies");
    // Planted promotion: exploratory macaroon must NOT authorize Rank.
    assert_eq!(
        exp_tok.verify(&root_key, &ask(UsePermission::Rank, 300.0))
            .unwrap_err()
            .code,
        RefusalCode::PermissionExceeded
    );
}

/// fc-bd-451-gpa.12: the exploratory label adds no permission. GR-1 withholds `PriorUse` from a provider below L2, and
/// the label leaves it withheld for the same reason.
#[test]
fn bd_451_03_exploratory_label_never_adds_a_withheld_prior_use() {
    let ctx = GrantContext::v1();
    let claim = sample_claim_at(6, MaturityLevel::L1);
    let req = GrantRequest {
        scope: "sr1a.gc",
        ..GrantRequest::default()
    };
    let bare = grant(&claim, &req, &ctx).expect("a provider below L2 holds an empty grant set");
    assert!(bare.kinds().is_empty(), "{:?}", bare.kinds());

    let query = policy_of(
        SelectionPolicyKind::OptimizerSelected {
            policy: "top-20-greedy".to_owned(),
        },
        3,
        20,
        SelectedEstimand::AllItemsInBatch,
    );
    let labelled = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &make_guarantee(vec![]),
        &SelectionQuery {
            policy: query,
            confirmation: None,
            selection_bound_id: None,
            allow_exploratory_label: true,
            marginal_score: Some(0.9973),
        },
    )
    .expect("the label itself is still printed");
    assert_eq!(labelled.exploratory_label(), Some(EXPLORATORY_SELECTION_LABEL));
    assert!(labelled.grants().kinds().is_empty(), "{:?}", labelled.grants().kinds());
    assert!(
        labelled.grants().withheld().iter().any(|w| w.kind() == UsePermission::SeedPrior),
        "the reason PriorUse is withheld must survive the label"
    );
}

#[test]
fn frozen_pipeline_digest_separates_delimiter_containing_component_fields() {
    use fchem_claim::permission::{FrozenPipelineSpec, PipelineComponent, PipelineComponentKind};

    let p1 = FrozenPipelineSpec::new(vec![
        PipelineComponent::new(PipelineComponentKind::Provider, "a\tb", "c", [0x11; 32]).unwrap(),
    ])
    .unwrap();
    let p2 = FrozenPipelineSpec::new(vec![
        PipelineComponent::new(PipelineComponentKind::Provider, "a", "b\tc", [0x11; 32]).unwrap(),
    ])
    .unwrap();
    assert_ne!(
        p1.pipeline_digest(),
        p2.pipeline_digest(),
        "tab-injected id/version must produce distinct canonical pipeline_digest values"
    );
}
