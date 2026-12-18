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
use fchem_elements::codec::bound::{BoundStep, DomainId};
use fchem_elements::codec::properties::{BoundProvenance, NumericalSemantics};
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
        .admit_kver(&KVerRequest::new(&claim, &def, admitter.policy()))
        .expect("honest K-VER admission");
    (admitter, admission)
}

#[test]
fn matching_binary64_mass_bounds_must_still_cover_both_exact_endpoints() {
    use fchem_elements::isotope::IsotopicDeclaration;
    use fchem_elements::molar_mass::{f64_at_or_above, f64_at_or_below};

    for def in [
        Definition::MolarMass {
            formula: "H2O".into(),
            unit: MolarMassUnit::GramPerMole,
        },
        Definition::MaterialMolarMass {
            formula: "C4H8[2]H2O2".into(),
            unit: MolarMassUnit::KilogramPerMole,
            declared: IsotopicDeclaration::Undeclared,
        },
    ] {
        let mut admitter = Admitter::new();
        let good = def.recompute().unwrap();
        let low = f64_at_or_below(good.exact.lo()).unwrap().next_up();
        let high = f64_at_or_above(good.exact.hi()).unwrap().next_down();
        assert!(Rational::from_f64_exact(low).unwrap() > good.exact.lo());
        assert!(Rational::from_f64_exact(high).unwrap() < good.exact.hi());
        for (lo, hi) in [(low, good.hi), (good.lo, high)] {
            let mut planted = good.clone();
            planted.lo = lo;
            planted.hi = hi;
            let claim = definitional("mass.planted", (lo + hi) / 2.0, lo, hi);
            // Simulate a common error in the producer and the replay, with a valid interior point.
            Admitter::kver_matches(&claim, &planted).unwrap();
            let refusal = admitter.mint(&claim, &def, planted).unwrap_err();
            assert_eq!(refusal.code, RefusalCode::VerifierDeny);
            assert!(refusal.reason.contains("exact interval"));
            assert!(!refusal.next_actions.is_empty());
            assert!(admitter.store.is_empty() && admitter.issued == 0);
        }
        let claim = honest("mass.honest", &def);
        let mut invalid = good;
        invalid.hi = f64::INFINITY;
        let refusal = admitter.mint(&claim, &def, invalid).unwrap_err();
        assert!(refusal.reason.contains("exact interval"));
        assert!(admitter.store.is_empty() && admitter.issued == 0);
        admitter
            .admit_kver(&KVerRequest::new(&claim, &def, admitter.policy()))
            .expect("outward mass interval");
        assert_eq!((admitter.store.len(), admitter.issued), (1, 1));
    }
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

/// §45.5 rule 5 on K-VER's minting path (BD-050.03's mint; BD-604.02's rule). Planted, each must refuse
/// `FCHEM-CLM-BOUND-UNPROVEN` at the mint with nothing stored or issued: the honest CH4 recomputation re-declared with
/// only an `EmpiricalBenchmark` bound step (an `fs_math::det`-style measured ULP budget claiming an enclosure), with a
/// `DifferentialHighPrecision` step, with an empirical step after its `VerifiedInterval` one, with its bound shown over
/// another domain, and as an `EmpiricalEstimate`. Honest: the recomputation as `Definition::recompute` declares it
/// (`CertifiedEnclosure` / `VerifiedInterval` over its own input domain) mints `Verified`.
///
/// What green does NOT prove: that a declared provenance is true (the rule judges the declaration, not the proof), or
/// that a future family declares its own arithmetic honestly; every family today recomputes with exact rationals
/// (`Proof`) or fs-ivl (`VerifiedInterval`), so these plants reach the mint only through this private step.
#[test]
fn mint_refuses_an_unsound_bound_and_mints_the_declared_one() {
    let started = Instant::now();
    let def = Definition::MolarMass {
        formula: "CH4".into(),
        unit: MolarMassUnit::GramPerMole,
    };
    let claim = honest("molar-mass.ch4", &def);
    let honest_rec = def.recompute().expect("CH4 recomputes");
    let own = honest_rec.bound.domain.clone();
    assert_eq!(
        honest_rec.bound.chain,
        vec![BoundStep {
            provenance: BoundProvenance::VerifiedInterval,
            domain: own.clone(),
        }],
        "molar mass declares one fs-ivl step over its own input domain"
    );
    let step = |provenance, domain: &DomainId| BoundStep {
        provenance,
        domain: domain.clone(),
    };
    let with = |chain: Vec<BoundStep>, semantics: NumericalSemantics| {
        let mut r = honest_rec.clone();
        r.bound.chain = chain;
        r.bound.semantics = semantics;
        r
    };
    let enclosure = NumericalSemantics::CertifiedEnclosure;
    let plants = vec![
        (
            "empirical-benchmark-only",
            with(
                vec![step(BoundProvenance::EmpiricalBenchmark, &own)],
                enclosure,
            ),
        ),
        (
            "differential-high-precision",
            with(
                vec![step(BoundProvenance::DifferentialHighPrecision, &own)],
                enclosure,
            ),
        ),
        (
            "empirical-step-in-chain",
            with(
                vec![
                    step(BoundProvenance::VerifiedInterval, &own),
                    step(BoundProvenance::EmpiricalBenchmark, &own),
                ],
                enclosure,
            ),
        ),
        (
            "other-domain",
            with(
                vec![step(
                    BoundProvenance::VerifiedInterval,
                    &DomainId::new("kver-input:another-definition"),
                )],
                enclosure,
            ),
        ),
        (
            "empirical-estimate",
            with(
                vec![step(BoundProvenance::VerifiedInterval, &own)],
                NumericalSemantics::EmpiricalEstimate,
            ),
        ),
    ];
    let mut lines = Vec::new();
    for (name, planted) in plants {
        let mut admitter = Admitter::new();
        let refusal = admitter
            .mint(&claim, &def, planted)
            .expect_err("an unsound bound never mints Verified");
        assert_eq!(
            refusal.code,
            RefusalCode::BoundUnproven,
            "{name}: {refusal}"
        );
        assert_eq!(refusal.code.as_str(), "FCHEM-CLM-BOUND-UNPROVEN");
        assert!(!refusal.next_actions.is_empty(), "{name}: a repair action");
        assert!(
            admitter.store.is_empty() && admitter.issued == 0,
            "{name}: nothing stored or issued"
        );
        lines.push(
            Line::check(
                "BD-050.03",
                format!("kver/bound-rule/{name}/planted"),
                started,
            )
            .input("claim", b3(&claim.encode()))
            .refused(&refusal)
            .colour("Estimated")
            .policy(admitter.policy())
            .render(),
        );
    }
    let mut admitter = Admitter::new();
    let admission = admitter
        .mint(&claim, &def, honest_rec.clone())
        .expect("the declared VerifiedInterval bound mints");
    assert_eq!(
        admission.colour().admitted_color(),
        &Color::Verified {
            lo: honest_rec.lo,
            hi: honest_rec.hi
        }
    );
    assert_eq!(admitter.store.len(), 1);
    lines.push(
        Line::check(
            "BD-050.03",
            "kver/bound-rule/verified-interval/honest",
            started,
        )
        .input("claim", b3(&claim.encode()))
        .colour("Verified")
        .policy(admitter.policy())
        .render(),
    );
    emit("bd050_03_bound_rule.jsonl", &lines);
}
