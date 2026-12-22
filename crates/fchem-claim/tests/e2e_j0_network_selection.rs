//! BD-451.09: E2e integration test over `data/journeys/j-b-01-network/` (`J0-network` / `network`,
//! journey `J-B-01`): scores the stage's candidate inputs with a fixture scoring model (standing in
//! for `fchem-rung-network` until `BD-116` / `BD-142`; R1P-087), lets the fixture optimizer pick a
//! shortlist, ranks it through `grant_under_selection()`, verifies every uncovered optimizer pick
//! carries `"Estimated, exploratory: selection not covered"` with `PriorUse` ONLY, and logs
//! deterministic §56.0 JSON-lines (`journey = "J-B-01"`, `stage = "network"`, `crate = "fchem-claim"`).
//!
//! Hand-off: live-network execution is recorded with G-CLM-71's M1 arm at `BD-142` (no journey
//! receipt written here; `G-SUB-06`, `ADR-118`).

#![forbid(unsafe_code)]

mod support;

use fchem_claim::claim::{
    ChemClaim, ClaimKey, ClaimParts, EstimatedDeclaration, MaturityLevel, QuantityKind,
};
use fchem_claim::form::{ClaimForm, ClaimSubject, SubjectRef};
use fchem_claim::origin::ModelSource;
use fchem_claim::permission::selection_fixtures::{FixtureModel, optimize_top_k};
use fchem_claim::permission::{
    ArmContract, EXPLORATORY_SELECTION_LABEL, FamilyRegistration, GrantContext, GrantRequest,
    GuaranteeScope, PredictiveGuarantee, RankAgreementRecord, ReplicationLevel, ScoredPair,
    SelectedEstimand, SelectionEpisodeId, SelectionGrantOutcome, SelectionPolicy,
    SelectionPolicyKind, SelectionQuery, UsePermission, grant_under_selection,
};
use fchem_claim::refs::{
    CandidateDesignRef, FamilyRef, RunReceiptRef, RungId, TargetFrameRef,
};
use fs_evidence::{Color, Evidence, NumericalCertificate, ProvenanceHash};
use std::path::Path;
use std::time::Instant;
use support::{BudgetJourneyLine, b3, json_str};

const SEED_BD_451_09: u64 = 0xBD45_1009_2026_1220;

fn run_j0_network_shortlist() -> Vec<String> {
    let started = Instant::now();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let journey_toml = std::fs::read_to_string(
        repo_root.join("data/journeys/j-b-01-network/journey.toml"),
    )
    .expect("read data/journeys/j-b-01-network/journey.toml");
    let anchors_toml = std::fs::read_to_string(
        repo_root.join("data/journeys/j-b-01-network/anchors_ccby.toml"),
    )
    .expect("read data/journeys/j-b-01-network/anchors_ccby.toml");
    assert!(journey_toml.contains("id = \"J-B-01\""));
    assert!(journey_toml.contains("name = \"network\""));
    assert!(anchors_toml.contains("fchem-pu-polym13081255"));

    let journey_b3 = b3(format!("{journey_toml}\n---\n{anchors_toml}").as_bytes());
    let ctx = GrantContext::v1();
    let family = FamilyRef::from_full_bytes([0x81; 32]);
    let qoi = ClaimKey::new("crosslink_density_effective.sr1b-network").unwrap();
    let reg = FamilyRegistration {
        family,
        qoi: qoi.clone(),
        contract: ArmContract::new(0.75, 0.05, 20).unwrap(),
    };
    let pairs: Vec<ScoredPair> = (0..24)
        .map(|i| {
            let a = 400.0 + f64::from(i) * 5.0;
            let b = a + 4.0;
            ScoredPair {
                predicted: (a, b),
                observed: (a, b),
            }
        })
        .collect();
    let rec = RankAgreementRecord::new(family, qoi.clone(), 1.0, pairs).unwrap();

    // Marginal-only guarantee (random holdout over the stage's candidate frame); does NOT cover
    // optimizer selection.
    let marginal_pol = SelectionPolicy::new(
        SelectionPolicyKind::RandomFromFrame,
        SelectionEpisodeId::from_label("j-b-01-network-marginal-holdout"),
        "fixture:j-b-01-network-pool",
        1_000,
        SelectedEstimand::RandomSelectedItem,
        "none",
        ReplicationLevel::IndependentEpisode,
    )
    .unwrap();
    let guarantee = PredictiveGuarantee::register(
        TargetFrameRef::from_full_bytes([0x81; 32]),
        "random-holdout",
        "j-b-01-network-candidates",
        "|nu_e - nu_e_hat| <= 3",
        0.95,
        GuaranteeScope::Marginal,
        vec![marginal_pol],
        vec![],
    )
    .unwrap();

    // Fixture scoring model + fixture optimizer picks a top-5 shortlist over the stage's candidate pool.
    let opt = optimize_top_k(FixtureModel::PD170_DEFAULT, 1_000, 5, SEED_BD_451_09, 0)
        .expect("fixture optimizer shortlist");
    assert_eq!(opt.picks.len(), 5);

    let mut lines = Vec::with_capacity(opt.picks.len());
    for (rank, pick) in opt.picks.iter().enumerate() {
        let mut ev = Evidence::exact(pick.y_hat, ProvenanceHash(pick.index as u64));
        ev.numerical = NumericalCertificate::estimate(pick.y_hat - 1.0, pick.y_hat + 1.0);
        ev.model.in_domain = true;
        let claim = ChemClaim::computed(
            ClaimParts {
                key: qoi.clone(),
                subject: ClaimSubject {
                    subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes(
                        [(rank as u8) + 1; 32],
                    )),
                    checkpoint: None,
                },
                evidence: ev,
                form: ClaimForm::Absolute,
                quantity: QuantityKind::Empirical,
                provider_level: MaturityLevel::L2,
            },
            ModelSource::Rung(RungId::from_full_bytes([0x15; 32])),
            RunReceiptRef::from_full_bytes([(rank as u8) + 60; 32]),
            EstimatedDeclaration::new(Color::Estimated {
                estimator: "fchem:fixture-network-scorer".to_owned(),
                dispersion: 0.5,
            })
            .unwrap(),
        );
        let req = GrantRequest {
            scope: "sr1b.network",
            family: Some(&reg),
            rank_record: Some(&rec),
            ..GrantRequest::default()
        };
        let outcome = grant_under_selection(
            &claim,
            &req,
            &ctx,
            &guarantee,
            &SelectionQuery {
                policy: opt.policy.clone(),
                confirmation: None,
                selection_bound_id: None,
                allow_exploratory_label: true,
                marginal_score: Some(0.997),
            },
        )
        .expect("uncovered shortlist pick falls back to exploratory PriorUse");

        match &outcome {
            SelectionGrantOutcome::Exploratory {
                label,
                marginal_score,
                grants,
                ..
            } => {
                assert_eq!(*label, EXPLORATORY_SELECTION_LABEL);
                assert_eq!(*marginal_score, Some(0.997));
                assert_eq!(
                    grants.kinds(),
                    vec![UsePermission::SeedPrior],
                    "pick rank={rank} idx={} policy={:?} must hold PriorUse ONLY, got {:?}",
                    pick.index,
                    opt.policy,
                    grants.kinds()
                );
            }
            other => panic!(
                "pick rank={rank} idx={} policy={:?} expected Exploratory(PriorUse), got {other:?}",
                pick.index, opt.policy
            ),
        }

        let line = BudgetJourneyLine {
            bead: "BD-451.09",
            journey: "J-B-01",
            stage: "network",
            inputs: vec![
                ("journey_spec".to_owned(), journey_b3.clone()),
                ("selection_policy".to_owned(), opt.policy.digest_b3()),
                ("episode".to_owned(), opt.episode_id.digest_b3()),
                ("guarantee".to_owned(), guarantee.digest_b3()),
            ],
            outcome: "Evaluated",
            refusal: None,
            colour: Some("Estimated"),
            extra: vec![
                ("rank".to_owned(), rank.to_string()),
                ("candidate_index".to_owned(), pick.index.to_string()),
                ("selection_label".to_owned(), json_str(EXPLORATORY_SELECTION_LABEL)),
                ("episode_digest".to_owned(), json_str(&opt.episode_id.digest_b3())),
                ("selection_policy_digest".to_owned(), json_str(&opt.policy.digest_b3())),
                ("grants_held".to_owned(), json_str("PriorUse")),
                ("handoff".to_owned(), json_str("BD-142 live-network run")),
            ],
            started,
        }
        .render();
        assert!(line.contains("\"bead\":\"BD-451.09\""));
        assert!(line.contains("\"journey\":\"J-B-01\""));
        assert!(line.contains("\"stage\":\"network\""));
        assert!(line.contains("exploratory: selection not covered"));
        lines.push(line);
    }
    lines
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
fn bd_451_09_e2e_j0_network_shortlist_exploratory_and_deterministic() {
    let run1 = run_j0_network_shortlist();
    let run2 = run_j0_network_shortlist();
    assert_eq!(run1.len(), 5);
    assert_eq!(run1.len(), run2.len());
    for (i, (a, b)) in run1.iter().zip(run2.iter()).enumerate() {
        assert_eq!(
            strip_volatile(a),
            strip_volatile(b),
            "J0-network shortlist row {i} differed between deterministic runs"
        );
    }
}
