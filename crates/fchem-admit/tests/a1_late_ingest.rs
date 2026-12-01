//! BD-050.07, A-1 (the G-GYM-09 refusal fixture; M0 arm here, M1 BD-104, M2 BD-157): a measurement acquired before
//! the prediction seal but ingested after it, with a valid checksum and ledger order, is refused
//! FCHEM-CLM-NO-ACQUISITION-COMMITMENT (K-OBS deny-all, OPEN-CLM-01).
//!
//! Green proves: ledger order and a valid checksum never stand in for an independent acquisition commitment, on
//! either evidence kind; the honest controls (an Estimated claim crosses unchanged; K-VER still admits) pass. Green
//! does NOT prove anything about a live acquisition-commitment mechanism (none is approved at M0).

mod support;

use fchem_admit::enclosure::Definition;
use fchem_admit::verifier::evidence::{
    ChainRoot, ChainStep, DatasetGrade, ObservationUse, PredictionSeal, ProvenanceChain, Scoring,
    SpecimenNonce,
};
use fchem_admit::{Admitter, ClaimDigest, DecisionKind, EvidenceRequest, KVerRequest, RefusalCode};
use fchem_elements::molar_mass::MolarMassUnit;
use std::time::Instant;
use support::*;

const BEAD: &str = "BD-050.07";

#[test]
fn a1_late_ingested_pre_seal_measurement_is_refused() {
    let started = Instant::now();
    let mut admitter = Admitter::new();
    // Acquired at t=60 (only the predictor's own notes say so), sealed at t=100, ingested at t=140 with a valid raw
    // checksum and ledger order 17; the nonce is honestly derived from the sealed body after the seal.
    let seal = PredictionSeal {
        sealed_at: 100,
        body: [0xa1; 32],
    };
    let observation = measured("tg.dsc", 321.5, 3);
    let digest_before = ClaimDigest::of(&observation);
    let mut lines = Vec::new();
    for kind in [DecisionKind::KObs, DecisionKind::KPromo] {
        let request = EvidenceRequest {
            kind,
            policy: admitter.policy(),
            proposed: None,
            claim: &observation,
            purpose: ObservationUse::Scoring(Scoring {
                seal,
                ingested_at: 140,
                ledger_seq: 17,
                raw_checksum_ok: true,
                nonce: Some(SpecimenNonce {
                    derived_from: seal.body,
                    issued_at: 120,
                }),
                commitment: None,
            }),
            chain: ProvenanceChain {
                root: ChainRoot::AuthenticatedAcquisition,
                steps: vec![ChainStep::Acquisition, ChainStep::ObservableExtraction],
            },
            grade: DatasetGrade::OriginalRaw,
            regime: "T in [290, 310] K".into(),
            dataset: "a-1-fixture".into(),
            pooled_with: Vec::new(),
            cites: None,
        };
        let refusal = admitter
            .admit_evidence(&request)
            .expect_err("A-1 must refuse");
        assert_eq!(
            refusal.code,
            RefusalCode::NoAcquisitionCommitment,
            "{kind:?}: request {request:?} decision {refusal}"
        );
        assert_eq!(refusal.code.as_str(), "FCHEM-CLM-NO-ACQUISITION-COMMITMENT");
        lines.push(
            Line::check(BEAD, format!("a-1/{}", kind.as_str()), started)
                .input("observation", b3(&observation.encode()))
                .refused(&refusal)
                .colour("Estimated")
                .policy(admitter.policy())
                .extra(
                    "g_gym_09_staging",
                    json_str("M0 here (BD-050.07); M1 BD-104; M2 BD-157"),
                )
                .render(),
        );
    }
    // Honest controls: the Estimated observation crosses unchanged, and K-VER still admits.
    assert_eq!(ClaimDigest::of(&observation), digest_before);
    assert_eq!(
        observation.declared().map(|d| d.colour()),
        Some(estimated("fchem:kver-test", 0.02))
    );
    let water = Definition::MolarMass {
        formula: "H2O".into(),
        unit: MolarMassUnit::GramPerMole,
    };
    let claim = honest("molar-mass.h2o", &water);
    admitter
        .admit_kver(&KVerRequest {
            claim: &claim,
            definition: &water,
            policy: admitter.policy(),
            proposed: None,
        })
        .expect("K-VER honest control admits");
    lines.push(
        Line::check(BEAD, "a-1/honest-controls", started)
            .input("observation", b3(&observation.encode()))
            .input("kver_claim", b3(&claim.encode()))
            .colour("Verified")
            .policy(admitter.policy())
            .render(),
    );
    emit("bd050_07_a1.jsonl", &lines);
}
