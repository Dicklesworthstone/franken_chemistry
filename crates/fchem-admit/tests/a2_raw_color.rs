//! BD-050.07, A-2 (G-CLM-02's fchem-admit arm): a caller-minted `Color::Validated` is rejected
//! FCHEM-CLM-RAW-COLOR at every fchem-admit boundary: the K-VER request, the K-OBS and K-PROMO requests, and a
//! re-imported frame (string and externally tagged forms). The verifier gate's own arm is a unit test in
//! `src/verifier/tests.rs`; `EstimatedDeclaration`'s is fchem-claim's.
//!
//! Green proves: no positive colour supplied by a caller crosses any of these boundaries, and the honest controls
//! (an Estimated proposal or declaration crosses unchanged; K-VER still admits) pass. Green does NOT prove boundaries
//! outside this crate (verdict, passport, MCP), which later beads own.

mod support;

use fchem_admit::enclosure::Definition;
use fchem_admit::verifier::evidence::{
    ChainRoot, ChainStep, DatasetGrade, ObservationUse, ProvenanceChain,
};
use fchem_admit::{Admitter, DecisionKind, EvidenceRequest, KVerRequest, RefusalCode};
use fchem_claim::EstimatedDeclaration;
use fchem_elements::molar_mass::MolarMassUnit;
use fs_evidence::{Color, ValidityDomain};
use std::time::Instant;
use support::*;

const BEAD: &str = "BD-050.07";

#[test]
fn a2_caller_minted_validated_is_rejected_at_every_boundary() {
    let started = Instant::now();
    let mut admitter = Admitter::new();
    let raw = RefusalCode::Claim(fchem_claim::RefusalCode::RawColor);
    let minted = Color::Validated {
        regime: ValidityDomain::unconstrained().with("T_K", 290.0, 310.0),
        dataset: "caller-minted".into(),
    };
    let water = Definition::MolarMass {
        formula: "H2O".into(),
        unit: MolarMassUnit::GramPerMole,
    };
    let claim = honest("molar-mass.h2o", &water);
    let observation = measured("tg.dsc", 320.0, 1);
    let mut decisions = Vec::new();

    let kver = admitter.admit_kver(&KVerRequest {
        claim: &claim,
        definition: &water,
        policy: admitter.policy(),
        proposed: Some(&minted),
    });
    decisions.push(("k-ver", kver.map(|_| ())));
    for kind in [DecisionKind::KObs, DecisionKind::KPromo] {
        let request = EvidenceRequest {
            kind,
            policy: admitter.policy(),
            proposed: Some(&minted),
            claim: &observation,
            purpose: ObservationUse::Reference,
            chain: ProvenanceChain {
                root: ChainRoot::AuthenticatedAcquisition,
                steps: vec![ChainStep::Acquisition],
            },
            grade: DatasetGrade::OriginalRaw,
            regime: "fixture".into(),
            dataset: "fixture".into(),
            pooled_with: Vec::new(),
            cites: None,
        };
        decisions.push((
            if kind == DecisionKind::KObs {
                "k-obs"
            } else {
                "k-promo"
            },
            admitter.admit_evidence(&request).map(|_| ()),
        ));
    }
    for (name, frame) in [
        (
            "reimport-string",
            "{\"claim\":\"fchem:claim:00\",\"colour\": \"Validated(T in [290, 310] K)\"}"
                .to_owned(),
        ),
        (
            "reimport-tagged",
            "{\"color\":{\"Validated\":{\"dataset\":\"caller-minted\"}}}".to_owned(),
        ),
    ] {
        decisions.push((name, Err(admitter.reimport(&frame))));
    }
    let mut lines = Vec::new();
    for (boundary, decision) in &decisions {
        let refusal = decision
            .as_ref()
            .err()
            .unwrap_or_else(|| panic!("{boundary}: the minted colour crossed"));
        assert_eq!(refusal.code, raw, "{boundary}: {refusal}");
        assert_eq!(refusal.code.as_str(), "FCHEM-CLM-RAW-COLOR");
        lines.push(
            Line::check(BEAD, format!("a-2/{boundary}"), started)
                .input("claim", b3(&claim.encode()))
                .refused(refusal)
                .colour("Estimated")
                .policy(admitter.policy())
                .render(),
        );
    }
    assert_eq!(decisions.len(), 5);
    // fchem-claim's declaration boundary rejects it too (its code, reused here).
    let declared = EstimatedDeclaration::new(minted.clone()).expect_err("declaration boundary");
    assert_eq!(declared.code, fchem_claim::RefusalCode::RawColor);

    // Honest controls: an Estimated proposal crosses (K-VER still admits), the claim's declaration is unchanged, and
    // an Estimated colour in a frame is not RAW-COLOR.
    let proposal = estimated("fchem:caller", 0.1);
    let before = claim.encode();
    let admission = admitter
        .admit_kver(&KVerRequest {
            claim: &claim,
            definition: &water,
            policy: admitter.policy(),
            proposed: Some(&proposal),
        })
        .expect("an Estimated proposal crosses");
    assert!(matches!(
        admission.colour().admitted_color(),
        Color::Verified { .. }
    ));
    assert_eq!(claim.encode(), before, "the claim crossed unchanged");
    let frame = admitter.reimport("{\"colour\":\"Estimated\",\"dispersion\":0.1}");
    assert_ne!(
        frame.code, raw,
        "an Estimated frame is not a raw positive colour"
    );
    lines.push(
        Line::check(BEAD, "a-2/honest-controls", started)
            .input("claim", b3(&claim.encode()))
            .colour("Verified")
            .policy(admitter.policy())
            .render(),
    );
    emit("bd050_07_a2.jsonl", &lines);
}
