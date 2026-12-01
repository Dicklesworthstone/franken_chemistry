//! BD-050.01: the verifier's three kinds, the P-FCHEM-ADMIT-1 fingerprint, K-OBS and K-PROMO deny-all.
//!
//! Green proves: K-OBS and K-PROMO refuse every request at M0 with a typed code; a request under another policy
//! fingerprint refuses FCHEM-CLM-POLICY-MISMATCH on every kind while the honest fingerprint passes the policy check;
//! the fingerprint is the BLAKE3 identity of the checked-in policy text. Green does NOT prove that K-OBS or K-PROMO
//! would admit correctly once live (no ReceiptStore or acquisition commitment exists at M0), nor that no other crate
//! implements `AdmissionVerifier` (tests/inv_clm_02.rs).

mod support;

use fchem_admit::enclosure::Definition;
use fchem_admit::verifier::evidence::{
    AcquisitionCommitment, ChainRoot, ChainStep, CommitmentAuthor, DatasetGrade, ObservationUse,
    PredictionSeal, ProvenanceChain, Scoring, SpecimenNonce,
};
use fchem_admit::{
    Admitter, DecisionKind, EvidenceRequest, KVerRequest, POLICY_ID, PolicyFingerprint, RefusalCode,
};
use fchem_elements::molar_mass::MolarMassUnit;
use fs_evidence::{Color, ValidityDomain};
use std::time::Instant;
use support::*;

const BEAD: &str = "BD-050.01";

fn water() -> Definition {
    Definition::MolarMass {
        formula: "H2O".into(),
        unit: MolarMassUnit::GramPerMole,
    }
}

fn clean_chain() -> ProvenanceChain {
    ProvenanceChain {
        root: ChainRoot::AuthenticatedAcquisition,
        steps: vec![
            ChainStep::Acquisition,
            ChainStep::InstrumentCorrection,
            ChainStep::ObservableExtraction,
        ],
    }
}

fn request<'a>(
    kind: DecisionKind,
    claim: &'a fchem_claim::ChemClaim<f64>,
    policy: PolicyFingerprint,
) -> EvidenceRequest<'a, f64> {
    EvidenceRequest {
        kind,
        policy,
        proposed: None,
        claim,
        purpose: ObservationUse::Reference,
        chain: clean_chain(),
        grade: DatasetGrade::OriginalRaw,
        regime: "T in [290, 310] K".into(),
        dataset: "fixture-dataset".into(),
        pooled_with: Vec::new(),
        cites: None,
    }
}

fn other_policy() -> PolicyFingerprint {
    PolicyFingerprint::of("P-FCHEM-ADMIT-2", "a loosened policy")
}

/// Unit: K-OBS and K-PROMO requests refuse FCHEM-CLM-VERIFIER-DENY, even for a clean measured reference.
#[test]
fn kobs_and_kpromo_deny_every_request() {
    let started = Instant::now();
    let admitter = Admitter::new();
    let observation = measured("tg.dsc", 320.0, 1);
    let mut lines = Vec::new();
    for kind in [DecisionKind::KObs, DecisionKind::KPromo] {
        let refusal = admitter
            .admit_evidence(&request(kind, &observation, admitter.policy()))
            .expect_err("deny-all at M0");
        assert_eq!(
            refusal.code,
            RefusalCode::VerifierDeny,
            "{kind:?}: {refusal}"
        );
        assert!(refusal.reason.contains("OPEN-CLM-01"), "{refusal}");
        lines.push(
            Line::check(BEAD, format!("verifier/{}", kind.as_str()), started)
                .input("claim", b3(&observation.encode()))
                .refused(&refusal)
                .colour("Estimated")
                .policy(admitter.policy())
                .render(),
        );
    }
    emit("bd050_01_deny.jsonl", &lines);
}

/// Unit: another fingerprint refuses FCHEM-CLM-POLICY-MISMATCH on all three kinds; the honest one passes the check.
#[test]
fn fingerprint_mismatch_refuses_and_honest_fingerprint_passes() {
    let started = Instant::now();
    let mut admitter = Admitter::new();
    let claim = honest("molar-mass.h2o", &water());
    let definition = water();
    let mut kver = KVerRequest {
        claim: &claim,
        definition: &definition,
        policy: other_policy(),
        proposed: None,
    };
    let refusal = admitter.admit_kver(&kver).expect_err("foreign policy");
    assert_eq!(refusal.code, RefusalCode::PolicyMismatch, "{refusal}");
    let observation = measured("tg.dsc", 320.0, 1);
    for kind in [DecisionKind::KObs, DecisionKind::KPromo] {
        let refusal = admitter
            .admit_evidence(&request(kind, &observation, other_policy()))
            .expect_err("mismatch");
        assert_eq!(
            refusal.code,
            RefusalCode::PolicyMismatch,
            "{kind:?}: {refusal}"
        );
        let honest = admitter
            .admit_evidence(&request(kind, &observation, admitter.policy()))
            .expect_err("deny-all");
        assert_ne!(
            honest.code,
            RefusalCode::PolicyMismatch,
            "the honest fingerprint passes the policy check"
        );
    }
    kver.policy = admitter.policy();
    let admission = admitter
        .admit_kver(&kver)
        .expect("the honest fingerprint passes and K-VER admits");
    assert_eq!(
        admission.colour().receipt().policy_fingerprint(),
        admitter.policy().id().content_hash()
    );
    let line = Line::check(BEAD, "verifier/policy", started)
        .input(
            "policy_text",
            b3(fchem_admit::policy::POLICY_TEXT.as_bytes()),
        )
        .refused(&refusal)
        .policy(admitter.policy())
        .render();
    emit("bd050_01_policy.jsonl", &[line]);
}

/// The fingerprint is the BLAKE3 identity of the checked-in text under its id; one changed byte moves it.
#[test]
fn fingerprint_hashes_the_checked_in_policy_text() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/policy/P-FCHEM-ADMIT-1.md"
    ))
    .expect("policy text");
    assert_eq!(text, fchem_admit::policy::POLICY_TEXT);
    assert_eq!(
        PolicyFingerprint::current(),
        PolicyFingerprint::of(POLICY_ID, &text)
    );
    assert_ne!(
        PolicyFingerprint::current(),
        PolicyFingerprint::of(POLICY_ID, &text.replacen("A10", "A11", 1))
    );
    assert_ne!(
        PolicyFingerprint::current(),
        PolicyFingerprint::of("P-FCHEM-ADMIT-2", &text)
    );
    for clause in [
        "A1 ", "A2 ", "A3 ", "A4 ", "A5 ", "A6 ", "A7 ", "A8 ", "A9 ", "A10 ", "A11 ", "A12 ",
        "A13 ",
    ] {
        assert!(
            text.contains(&format!("| {clause}")),
            "policy text lacks clause {clause}"
        );
    }
    assert_eq!(
        DecisionKind::ALL.map(DecisionKind::as_str),
        ["K-VER", "K-OBS", "K-PROMO"]
    );
}

/// Property: over seeded random K-OBS and K-PROMO requests, every decision is a typed deny.
#[test]
fn every_kobs_and_kpromo_request_is_denied() {
    let started = Instant::now();
    let master = master_seed(0x0050_0001);
    let mut admitter = Admitter::new();
    let anchor = honest("molar-mass.h2o", &water());
    let definition = water();
    let cited = admitter
        .admit_kver(&KVerRequest {
            claim: &anchor,
            definition: &definition,
            policy: admitter.policy(),
            proposed: None,
        })
        .expect("K-VER admits")
        .handle()
        .receipt();
    let allowed = [
        "FCHEM-CLM-VERIFIER-DENY",
        "FCHEM-CLM-POLICY-MISMATCH",
        "FCHEM-CLM-RAW-COLOR",
        "FCHEM-CLM-RUN-DERIVED-ANCHOR",
        "FCHEM-CLM-MISSING-ANCHOR",
        "FCHEM-CLM-SYNTHETIC-PROVENANCE",
        "FCHEM-CLM-VVREG-CAP",
        "FCHEM-ID-POOLED-METHOD",
        "FCHEM-CLM-SEAL-AFTER-ACQUISITION",
        "FCHEM-CLM-NONCE-PRESEAL",
        "FCHEM-CLM-NO-ACQUISITION-COMMITMENT",
    ];
    let mut counts = std::collections::BTreeMap::new();
    for index in 0..CASES {
        let seed = case_seed(master, index);
        let mut rng = Rng::new(seed);
        let claim = match rng.below(4) {
            0 => measured(
                if rng.chance(50) { "tg.dsc" } else { "tg.dma" },
                300.0 + rng.below(50) as f64,
                1,
            ),
            1 => model_output("tg.gc", 310.0),
            2 => anchor.clone(),
            _ => claim_for(
                &water(),
                Some(Mutation::ALL[rng.index(Mutation::ALL.len())]),
            ),
        };
        let proposed = match rng.below(4) {
            0 => Some(Color::Validated {
                regime: ValidityDomain::unconstrained().with("T_K", 290.0, 310.0),
                dataset: "forged".into(),
            }),
            1 => Some(Color::Verified { lo: 1.0, hi: 2.0 }),
            2 => Some(estimated("fchem:caller", 0.1)),
            _ => None,
        };
        let steps = [
            ChainStep::Acquisition,
            ChainStep::InstrumentCorrection,
            ChainStep::ObservableExtraction,
            ChainStep::ConstitutiveFit,
            ChainStep::LatentStateInference,
            ChainStep::ForwardPrediction,
        ];
        let roots = [
            ChainRoot::AuthenticatedAcquisition,
            ChainRoot::RunReceipt,
            ChainRoot::VirtualSpecimen,
            ChainRoot::ShadowWorld,
        ];
        let grades = [
            DatasetGrade::OriginalRaw,
            DatasetGrade::Digitized,
            DatasetGrade::LiteratureCompilation,
            DatasetGrade::Unknown,
        ];
        let body = rng.bytes32();
        let seal = PredictionSeal {
            sealed_at: 100,
            body,
        };
        let purpose = match rng.below(4) {
            0 => ObservationUse::Reference,
            1 => ObservationUse::Anchor,
            2 => ObservationUse::Holdout,
            _ => ObservationUse::Scoring(Scoring {
                seal,
                ingested_at: 100 + rng.below(50),
                ledger_seq: rng.below(1000),
                raw_checksum_ok: rng.chance(80),
                nonce: rng.chance(50).then(|| SpecimenNonce {
                    derived_from: if rng.chance(50) { body } else { rng.bytes32() },
                    issued_at: 50 + rng.below(100),
                }),
                commitment: rng.chance(50).then(|| AcquisitionCommitment {
                    author: if rng.chance(50) {
                        CommitmentAuthor::Independent
                    } else {
                        CommitmentAuthor::Predictor
                    },
                    acquired_at: 50 + rng.below(100),
                }),
            }),
        };
        let kind = if rng.chance(50) {
            DecisionKind::KObs
        } else {
            DecisionKind::KPromo
        };
        let req = EvidenceRequest {
            kind,
            policy: if rng.chance(80) {
                admitter.policy()
            } else {
                other_policy()
            },
            proposed: proposed.as_ref(),
            claim: &claim,
            purpose,
            chain: ProvenanceChain {
                root: if rng.chance(70) {
                    roots[0]
                } else {
                    roots[rng.index(roots.len())]
                },
                steps: (0..1 + rng.below(4))
                    .map(|_| {
                        if rng.chance(70) {
                            steps[rng.index(3)]
                        } else {
                            steps[rng.index(steps.len())]
                        }
                    })
                    .collect(),
            },
            grade: if rng.chance(70) {
                grades[0]
            } else {
                grades[rng.index(grades.len())]
            },
            regime: "fixture".into(),
            dataset: "fixture".into(),
            pooled_with: if rng.chance(30) {
                vec![key("tg.dma")]
            } else {
                Vec::new()
            },
            cites: rng.chance(50).then_some(cited),
        };
        match admitter.admit_evidence(&req) {
            Ok(_) => panic!("seed {seed}: {kind:?} admitted at M0: {req:?}"),
            Err(refusal) => {
                assert!(
                    allowed.contains(&refusal.code.as_str()),
                    "seed {seed}: untyped deny {refusal} for {req:?}"
                );
                *counts.entry(refusal.code.as_str()).or_insert(0u64) += 1;
            }
        }
    }
    assert!(
        counts.contains_key("FCHEM-CLM-VERIFIER-DENY"),
        "the generator reaches the final deny: {counts:?}"
    );
    let counts_json: Vec<String> = counts
        .iter()
        .map(|(k, v)| format!("{}:{v}", json_str(k)))
        .collect();
    let line = Line::check(BEAD, "verifier/deny-all-property", started)
        .seed(master)
        .policy(admitter.policy())
        .extra("cases", CASES.to_string())
        .extra("codes", format!("{{{}}}", counts_json.join(",")))
        .render();
    emit("bd050_01_property.jsonl", &[line]);
}
