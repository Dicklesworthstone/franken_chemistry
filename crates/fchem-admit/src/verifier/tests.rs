#![cfg(test)]
//! Unit tests of the private `AdmissionVerifier` implementor, `Gate`: the trait-level boundary no outside code can
//! reach (BD-050.01's verifier; BD-050.07's A-2 verifier arm).
//!
//! Green proves: the gate accepts only an active K-VER receipt it issued, under the current policy and row schema,
//! with the exact `Verified` payload it recorded; a caller-minted `Validated`, a changed payload, a forged node hash,
//! a foreign policy, a wrong row schema and a revoked receipt are rejected, and `AdmittedColor::from_receipt` then
//! refuses. Green does NOT prove anything about receipts outside this process (OPEN-CLM-03: in-memory only).

use super::*;
use crate::test_support::*;
use fchem_elements::molar_mass::MolarMassUnit;
use fs_evidence::{AdmissionRejection, ValidityDomain};
use std::time::Instant;

fn admitted() -> (Admitter, Admission) {
    let mut admitter = Admitter::new();
    let def = Definition::MolarMass {
        formula: "CH4".into(),
        unit: MolarMassUnit::GramPerMole,
    };
    let claim = honest("molar-mass.ch4", &def);
    let admission = admitter
        .admit_kver(&KVerRequest {
            claim: &claim,
            definition: &def,
            policy: admitter.policy(),
            proposed: None,
        })
        .expect("honest K-VER admission");
    (admitter, admission)
}

#[test]
fn gate_accepts_only_its_own_active_kver_receipt() {
    let started = Instant::now();
    let (mut admitter, admission) = admitted();
    let id = admission.handle().receipt();
    let policy = PolicyFingerprint::current();
    let genuine = upstream_receipt(id, policy);
    let colour = admission.colour().admitted_color().clone();
    let gate = Gate {
        store: &admitter.store,
    };
    assert!(gate.verify(&colour, &genuine).accepted(), "the honest pair");

    let minted = Color::Validated {
        regime: ValidityDomain::unconstrained().with("T_K", 290.0, 310.0),
        dataset: "caller-minted".into(),
    };
    let Color::Verified { lo, hi } = colour.clone() else {
        panic!("{colour:?}")
    };
    let foreign = PolicyFingerprint::of("P-FCHEM-ADMIT-2", "loosened");
    let cases: Vec<(&str, Color, AdmissionReceipt)> = vec![
        ("validated-candidate", minted.clone(), genuine),
        (
            "widened-payload",
            Color::Verified {
                lo: lo.next_down(),
                hi,
            },
            genuine,
        ),
        (
            "forged-node",
            colour.clone(),
            upstream_receipt(AdmissionReceiptId::from_full_bytes([7; 32]), policy),
        ),
        (
            "foreign-policy",
            colour.clone(),
            upstream_receipt(id, foreign),
        ),
        (
            "row-schema",
            colour.clone(),
            AdmissionReceipt::from_parts(
                id.content_hash(),
                ROW_SCHEMA_VERSION + 1,
                COLOR_ALGEBRA_VERSION,
                policy.id().content_hash(),
            ),
        ),
    ];
    let mut lines = Vec::new();
    for (name, candidate, receipt) in cases {
        assert!(
            !gate.verify(&candidate, &receipt).accepted(),
            "{name}: accepted"
        );
        let rejection = AdmittedColor::from_receipt(candidate, receipt, &gate).expect_err(name);
        assert!(
            matches!(rejection, AdmissionRejection::Refused { .. }),
            "{name}: {rejection:?}"
        );
        let bead = if name == "validated-candidate" {
            "BD-050.07"
        } else {
            "BD-050.01"
        };
        let stage = if name == "validated-candidate" {
            "a-2/verifier-gate".to_owned()
        } else {
            format!("verifier/gate/{name}")
        };
        lines.push(
            Line::check(bead, stage, started)
                .input("receipt", b3(id.as_bytes()))
                .colour("Estimated")
                .policy(policy)
                .extra("upstream", json_str(&rejection.to_string()))
                .render(),
        );
    }
    assert!(admitter.revoke(id));
    let gate = Gate {
        store: &admitter.store,
    };
    assert!(
        !gate.verify(&colour, &genuine).accepted(),
        "a revoked receipt"
    );
    lines.push(
        Line::check("BD-050.01", "verifier/gate/revoked", started)
            .input("receipt", b3(id.as_bytes()))
            .policy(policy)
            .render(),
    );
    emit("bd050_01_gate.jsonl", &lines);
}

#[test]
fn positive_colour_scan_reads_string_and_tagged_frames() {
    assert_eq!(
        positive_colour_in("{\"colour\":\"Verified\"}"),
        Some("Verified")
    );
    assert_eq!(
        positive_colour_in("{\"color\" : { \"Validated\" : {}}}"),
        Some("Validated")
    );
    assert_eq!(
        positive_colour_in("{\"colour\":\"Estimated\",\"note\":\"Verified\"}"),
        None
    );
    assert_eq!(positive_colour_in("{\"verified\":true}"), None);
}
