//! BD-451.01: `PredictiveGuarantee` in `fchem-claim`, bound by `PredictiveGuaranteeRef` into every
//! empirical grant (`INV-CLM-72`, **ADR-072**), Passport scope rendering (diagnostics never widen
//! `Marginal`), and 256-case seeded `GrantSet`-resolution property.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::claim::{
    ChemClaim, ClaimKey, ClaimParts, EstimatedDeclaration, MaturityLevel, QuantityKind,
};
use fchem_claim::form::{ClaimForm, ClaimSubject, SubjectRef};
use fchem_claim::origin::ModelSource;
use fchem_claim::permission::{
    ArmContract, FamilyRegistration, GrantContext, GrantRequest, GuaranteeRegistry,
    GuaranteeScope, PredictiveGuarantee, RankAgreementRecord, ReplicationLevel, ScoredPair,
    SelectedEstimand, SelectionEpisodeId, SelectionPolicy, SelectionPolicyKind, SelectionQuery,
    SupportDiagnostic, UsePermission, grant, grant_under_selection, is_empirical_grant,
};
use fchem_claim::refs::{
    CandidateDesignRef, FamilyRef, RunReceiptRef, RungId, TargetFrameRef,
};
use fchem_claim::refusal::RefusalCode;
use fs_evidence::{Color, Evidence, NumericalCertificate, ProvenanceHash};
use std::path::Path;
use std::time::Instant;
use support::{CheckLine, Rng, b3};

const SEED_BD_451_01: u64 = 0xBD45_1001_2026_1220;
const PROP_CASES: usize = 256;

fn sample_claim(seed: u8) -> ChemClaim<f64> {
    let mut ev = Evidence::exact(350.0 + f64::from(seed), ProvenanceHash(u64::from(seed)));
    ev.numerical = NumericalCertificate::estimate(349.0, 351.0);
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
            provider_level: MaturityLevel::L2,
        },
        ModelSource::Rung(RungId::from_full_bytes([0x14; 32])),
        RunReceiptRef::from_full_bytes([seed.wrapping_add(11); 32]),
        EstimatedDeclaration::new(Color::Estimated {
            estimator: "fchem:bd451-unit".to_owned(),
            dispersion: 0.5,
        })
        .unwrap(),
    )
}

fn passing_rank_record(family: FamilyRef) -> (FamilyRegistration, RankAgreementRecord) {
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

fn random_policy(ep_idx: u64, m: u64) -> SelectionPolicy {
    SelectionPolicy::new(
        SelectionPolicyKind::RandomFromFrame,
        SelectionEpisodeId::from_seed_and_index(101, ep_idx),
        "admitted-frame-v1",
        m,
        SelectedEstimand::RandomSelectedItem,
        "none",
        ReplicationLevel::IndependentEpisode,
    )
    .unwrap()
}

#[test]
fn bd_451_01_unit_guarantee_binding_passport_scope_and_adr_072_citation() {
    let started = Instant::now();
    let ctx = GrantContext::v1();
    let family = FamilyRef::from_full_bytes([0x41; 32]);
    let frame = TargetFrameRef::from_full_bytes([0x51; 32]);
    let (reg, rec) = passing_rank_record(family);
    let claim = sample_claim(1);
    let req = GrantRequest {
        scope: "sr1a.gc",
        family: Some(&reg),
        rank_record: Some(&rec),
        ..GrantRequest::default()
    };

    // 1. Bare M0 `grant()` leaves guarantee empty, so `GuaranteeRegistry::resolve_empirical_grants`
    // refuses INV-CLM-72 (`FCHEM-CLM-SELECTION-NOT-COVERED`); `grant_under_selection` binds every empirical grant.
    let unbound = grant(&claim, &req, &ctx).expect("M0 grant");
    assert!(unbound.holds(UsePermission::Rank));
    let mut registry = GuaranteeRegistry::new();
    let err_unbound = registry
        .resolve_empirical_grants(&unbound)
        .expect_err("empirical grant without PredictiveGuaranteeRef must refuse INV-CLM-72");
    assert_eq!(err_unbound.code, RefusalCode::SelectionNotCovered);

    // 2. Passport prints `Marginal` for Marginal scope even when ALL three support diagnostics are attached.
    let pol = random_policy(0, 500);
    let g_marginal_with_diags = PredictiveGuarantee::register(
        frame,
        "iid-holdout",
        "specimen-lot",
        "|y - y_hat| <= 3",
        0.95,
        GuaranteeScope::Marginal,
        vec![pol.clone()],
        vec![
            SupportDiagnostic::LocalSupport {
                summary: "dense kNN neighborhood (k=25)".to_owned(),
            },
            SupportDiagnostic::ExtrapolationDistance {
                metric: "mahalanobis".to_owned(),
                value: 0.12,
            },
            SupportDiagnostic::ErrorConcentration {
                summary: "uniform across quartiles".to_owned(),
                fraction: 0.25,
            },
        ],
    )
    .expect("valid Marginal guarantee");
    assert_eq!(
        g_marginal_with_diags.passport_scope(),
        "Marginal",
        "support diagnostics MUST NEVER widen Passport scope beyond Marginal (§6.4)"
    );

    // 3. Declared GroupConditional and PointwiseUnder print their declared scopes.
    let g_group = PredictiveGuarantee::register(
        frame,
        "stratified-holdout",
        "polyol-family",
        "|y - y_hat| <= 3",
        0.95,
        GuaranteeScope::GroupConditional {
            groups: vec!["polyester".to_owned(), "polyether".to_owned()],
        },
        vec![pol.clone()],
        vec![],
    )
    .expect("valid GroupConditional guarantee");
    assert_eq!(
        g_group.passport_scope(),
        "GroupConditional(polyester, polyether)"
    );

    let g_point = PredictiveGuarantee::register(
        frame,
        "analytical",
        "exact-domain",
        "|y - y_hat| <= eps",
        0.99,
        GuaranteeScope::PointwiseUnder {
            assumptions: vec!["affine-ideal-network".to_owned()],
        },
        vec![pol.clone()],
        vec![],
    )
    .expect("valid PointwiseUnder guarantee");
    assert_eq!(
        g_point.passport_scope(),
        "PointwiseUnder(affine-ideal-network)"
    );

    // 4. Bound grants resolve cleanly via GuaranteeRegistry.
    registry.insert(g_marginal_with_diags.clone());
    let outcome = grant_under_selection(
        &claim,
        &req,
        &ctx,
        &g_marginal_with_diags,
        &SelectionQuery {
            policy: pol,
            confirmation: None,
            selection_bound_id: None,
            allow_exploratory_label: false,
            marginal_score: Some(0.997),
        },
    )
    .expect("covered query passes");
    let resolved = registry
        .resolve_empirical_grants(outcome.grants())
        .expect("all empirical grants resolve");
    assert!(!resolved.is_empty());
    assert!(resolved.iter().all(|g| g.id() == g_marginal_with_diags.id()));

    // 5. ADR-072 is cited as the decision record in the guarantee module source.
    let src = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/permission/guarantee.rs"),
    )
    .expect("read src/permission/guarantee.rs");
    assert!(
        src.contains("ADR-072"),
        "guarantee module must cite ADR-072 as its decision record"
    );

    let line = CheckLine {
        bead: "BD-451.01",
        stage: "guarantee-binding-unit".to_owned(),
        inputs: vec![
            ("guarantee".to_owned(), g_marginal_with_diags.digest_b3()),
            ("policy".to_owned(), b3(ctx.fingerprint().unwrap().as_bytes())),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.01\""));
}

/// Property (§56.0 rule 3): generator draws 256 seeded guarantees (random scope variant and listed
/// policies) and `GrantSet`s of empirical grants over them; every empirical grant resolves to
/// exactly one registered `PredictiveGuarantee`.
#[test]
fn bd_451_01_property_every_empirical_grant_resolves_to_one_guarantee_256_cases() {
    let started = Instant::now();
    let mut rng = Rng::new(SEED_BD_451_01);
    let ctx = GrantContext::v1();
    let family = FamilyRef::from_full_bytes([0x42; 32]);
    let (reg, rec) = passing_rank_record(family);

    for case in 0..PROP_CASES {
        let frame = TargetFrameRef::from_full_bytes(rng.bytes32());
        let scope = match rng.below(3) {
            0 => GuaranteeScope::Marginal,
            1 => GuaranteeScope::GroupConditional {
                groups: vec![format!("grp-{}", rng.below(8))],
            },
            _ => GuaranteeScope::PointwiseUnder {
                assumptions: vec![format!("asm-{}", rng.below(8))],
            },
        };
        let n_pol = 1 + (rng.below(4) as usize);
        let policies: Vec<SelectionPolicy> = (0..n_pol)
            .map(|j| random_policy((case as u64) * 8 + (j as u64), 20 + rng.below(500)))
            .collect();
        let level = 0.80 + (rng.below(19) as f64) * 0.01;
        let g = PredictiveGuarantee::register(
            frame,
            format!("sampling-{case}"),
            format!("grouping-{case}"),
            "|err| <= 3",
            level,
            scope.clone(),
            policies.clone(),
            vec![SupportDiagnostic::LocalSupport {
                summary: format!("diag-{case}"),
            }],
        )
        .expect("valid random guarantee");

        if matches!(scope, GuaranteeScope::Marginal) {
            assert_eq!(
                g.passport_scope(),
                "Marginal",
                "seed={SEED_BD_451_01:#x} case={case}: diagnostics widened Marginal scope"
            );
        }

        let mut registry = GuaranteeRegistry::new();
        registry.insert(g.clone());

        let claim = sample_claim((case as u8).wrapping_add(1));
        let req = GrantRequest {
            scope: "sr1a.gc",
            family: Some(&reg),
            rank_record: Some(&rec),
            ..GrantRequest::default()
        };
        let chosen = policies[(rng.below(n_pol as u64)) as usize].clone();
        let outcome = grant_under_selection(
            &claim,
            &req,
            &ctx,
            &g,
            &SelectionQuery {
                policy: chosen,
                confirmation: None,
                selection_bound_id: None,
                allow_exploratory_label: false,
                marginal_score: None,
            },
        )
        .expect("listed policy must be granted");

        let grants = outcome.grants();
        let emp_count = grants
            .entries()
            .iter()
            .filter(|e| is_empirical_grant(e))
            .count();
        assert!(emp_count >= 1, "seed={SEED_BD_451_01:#x} case={case}: expected empirical Rank grant");
        let resolved = registry.resolve_empirical_grants(grants).unwrap_or_else(|e| {
            panic!(
                "seed={SEED_BD_451_01:#x} case={case}: empirical grant {:?} failed to resolve to guarantee {:?}: {e}",
                grants.entries(),
                g.id()
            )
        });
        assert_eq!(resolved.len(), emp_count);
        for rg in resolved {
            assert_eq!(
                rg.id(),
                g.id(),
                "seed={SEED_BD_451_01:#x} case={case}: grant resolved to wrong guarantee"
            );
        }
    }

    let line = CheckLine {
        bead: "BD-451.01",
        stage: "grant-set-resolution-property-256".to_owned(),
        inputs: vec![
            ("seed".to_owned(), format!("seed:{SEED_BD_451_01}")),
            ("cases".to_owned(), b3(format!("cases={PROP_CASES}").as_bytes())),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.01\""));
}

/// fc-bd-451-gpa.12: two different guarantees never share an id. Before the fix, groups were joined with commas and the
/// diagnostics were left out.
#[test]
fn bd_451_01_different_guarantees_have_different_ids() {
    let register = |sampling: &str, scope: GuaranteeScope, diagnostics: Vec<SupportDiagnostic>| {
        PredictiveGuarantee::register(
            TargetFrameRef::from_full_bytes([0x52; 32]),
            sampling,
            "specimen-lot",
            "|y - y_hat| <= 3",
            0.95,
            scope,
            vec![random_policy(0, 500)],
            diagnostics,
        )
    };
    let groups = |g: &[&str]| GuaranteeScope::GroupConditional {
        groups: g.iter().map(|s| (*s).to_owned()).collect(),
    };
    let assumptions = |a: &[&str]| GuaranteeScope::PointwiseUnder {
        assumptions: a.iter().map(|s| (*s).to_owned()).collect(),
    };
    let distance = |value: f64| SupportDiagnostic::ExtrapolationDistance {
        metric: "mahalanobis".to_owned(),
        value,
    };
    let ids: std::collections::BTreeSet<_> = [
        register("iid", GuaranteeScope::Marginal, vec![]),
        register("iid", GuaranteeScope::Marginal, vec![distance(0.1)]),
        register("iid", GuaranteeScope::Marginal, vec![distance(0.2)]),
        register("iid", groups(&["a,b"]), vec![]),
        register("iid", groups(&["a", "b"]), vec![]),
        register("iid", assumptions(&["a,b"]), vec![]),
        register("iid", assumptions(&["a", "b"]), vec![]),
    ]
    .into_iter()
    .map(|g| g.expect("each is a valid guarantee").id())
    .collect();
    assert_eq!(ids.len(), 7, "two guarantees share an id");

    for (what, refused) in [
        ("a line break", register("iid\ngrouping\tforged", GuaranteeScope::Marginal, vec![])),
        ("a tab in a group", register("iid", groups(&["a\tb"]), vec![])),
        ("a repeated group", register("iid", groups(&["a", "a"]), vec![])),
    ] {
        assert_eq!(refused.expect_err(what).code, RefusalCode::Codec(fchem_elements::RefusalCode::CompositionUnclosed), "{what}");
    }
}
