//! BD-050.02: the private `ClaimAdmissionHandle`, bound to a canonical claim digest and re-resolved at every use.
//!
//! Green proves: the digest covers subject and checkpoint, method key, origin (model version and run), value,
//! uncertainty, model evidence, provenance, form and quantity, and no derived or authority field; any one covered
//! change moves exactly its field and refuses FCHEM-CLM-NO-ADMISSION naming it; revocation and an out-of-scope query
//! refuse with their causes; a serialized handle never admits and re-admission after a round trip gives the same
//! decision. Green does NOT prove persistence (receipts are in memory, OPEN-CLM-03) or the verdict and passport
//! boundaries' own wiring (later beads call the same `resolve`).

mod support;

use fchem_admit::enclosure::Definition;
use fchem_admit::{
    Admitter, ClaimDigest, DigestField, KVerRequest, NoAdmissionCause, Query, RefusalCode,
};
use fchem_claim::ChemClaim;
use fchem_elements::molar_mass::MolarMassUnit;
use std::time::Instant;
use support::*;

const BEAD: &str = "BD-050.02";

fn definition(formula: &str) -> Definition {
    Definition::MolarMass {
        formula: formula.into(),
        unit: MolarMassUnit::GramPerMole,
    }
}

fn admit(
    admitter: &mut Admitter,
    claim: &ChemClaim<f64>,
    def: &Definition,
) -> fchem_admit::Admission {
    admitter
        .admit_kver(&KVerRequest::new(claim, def, admitter.policy()))
        .unwrap_or_else(|r| panic!("honest K-VER admission refused: {r}"))
}

/// Unit: the digest names nine covered fields and no rung, authority, grants or dur; admission leaves it unchanged
/// (no self-reference); a change to any covered field changes it and names that field.
#[test]
fn digest_covers_the_named_fields_only() {
    let started = Instant::now();
    let names = DigestField::ALL.map(DigestField::as_str);
    assert_eq!(
        names,
        [
            "subject",
            "key",
            "origin",
            "value",
            "uncertainty",
            "model",
            "provenance",
            "form",
            "quantity"
        ]
    );
    for excluded in ["rung", "authority", "grants", "dur"] {
        assert!(!names.contains(&excluded), "{excluded} is covered");
    }
    let def = definition("CO2");
    let claim = claim_for(&def, None);
    let before = ClaimDigest::of(&claim);
    let mut admitter = Admitter::new();
    let admission = admit(&mut admitter, &claim, &def);
    assert_eq!(
        ClaimDigest::of(&claim),
        before,
        "admitting changes nothing the digest covers"
    );
    assert_eq!(*admission.handle().claim(), before);
    let decoded = ChemClaim::<f64>::decode(&claim.encode()).expect("round trip");
    assert_eq!(
        ClaimDigest::of(&decoded),
        before,
        "the digest is a function of content"
    );
    let mut lines = Vec::new();
    for mutation in Mutation::ALL {
        let other = ClaimDigest::of(&claim_for(&def, Some(mutation)));
        assert_ne!(other, before, "{mutation:?} left the digest unchanged");
        assert_eq!(
            before.first_difference(&other),
            Some(mutation.field()),
            "{mutation:?}"
        );
        for field in DigestField::ALL
            .into_iter()
            .filter(|f| *f != mutation.field())
        {
            assert_eq!(
                before.field(field),
                other.field(field),
                "{mutation:?} moved {field:?}"
            );
        }
        lines.push(
            Line::check(BEAD, format!("digest/{}", mutation.as_str()), started)
                .input("claim", b3(&claim.encode()))
                .extra("field", json_str(mutation.field().as_str()))
                .render(),
        );
    }
    emit("bd050_02_digest.jsonl", &lines);
}

/// Unit: a revoked receipt and an out-of-scope query refuse FCHEM-CLM-NO-ADMISSION naming the cause.
#[test]
fn revocation_and_scope_refuse_with_their_cause() {
    let started = Instant::now();
    let def = definition("NaCl");
    let claim = claim_for(&def, None);
    let mut admitter = Admitter::new();
    let admission = admit(&mut admitter, &claim, &def);
    let handle = admission.handle();
    let query = Query::matching(handle.scope());
    assert!(
        admitter.resolve(handle, &claim, &query).is_ok(),
        "honest use admits"
    );
    let mut lines = Vec::new();
    let bad_queries = [
        ("other-table", query.clone().with("table", "CIAAW-1999@00")),
        (
            "missing-axis",
            Query::new().with("definition", &handle.scope().requires()["definition"]),
        ),
        (
            "other-definition",
            query
                .clone()
                .with("definition", &definition("KCl").id().display()),
        ),
    ];
    for (name, q) in bad_queries {
        let refusal = admitter
            .resolve(handle, &claim, &q)
            .expect_err("out of scope");
        assert_eq!(
            refusal.code,
            RefusalCode::NoAdmission(NoAdmissionCause::OutOfScope),
            "{name}: {refusal}"
        );
        lines.push(
            Line::check(BEAD, format!("scope/{name}"), started)
                .input("claim", b3(&claim.encode()))
                .refused(&refusal)
                .policy(admitter.policy())
                .extra("cause", json_str(NoAdmissionCause::OutOfScope.as_str()))
                .render(),
        );
    }
    // A consumer may spell the same compound differently; its query is in scope (fc-bd-001-j5j7l).
    let respelled = query
        .clone()
        .with("definition", &definition("ClNa").id().display());
    assert!(
        admitter.resolve(handle, &claim, &respelled).is_ok(),
        "ClNa names the admitted NaCl"
    );
    assert!(admitter.revoke(handle.receipt()), "first revocation");
    assert!(
        !admitter.revoke(handle.receipt()),
        "a revoked receipt stays revoked"
    );
    let refusal = admitter
        .resolve(handle, &claim, &query)
        .expect_err("revoked");
    assert_eq!(
        refusal.code,
        RefusalCode::NoAdmission(NoAdmissionCause::Revoked),
        "{refusal}"
    );
    assert!(
        !admitter
            .record(handle.receipt())
            .expect("still recorded")
            .is_active()
    );
    lines.push(
        Line::check(BEAD, "revocation", started)
            .input("claim", b3(&claim.encode()))
            .refused(&refusal)
            .policy(admitter.policy())
            .extra("cause", json_str("revoked"))
            .render(),
    );
    let readmitted = admit(&mut admitter, &claim, &def);
    assert_ne!(
        readmitted.handle().receipt(),
        handle.receipt(),
        "re-admission issues a new receipt"
    );
    assert!(
        admitter
            .resolve(readmitted.handle(), &claim, &query)
            .is_ok()
    );
    emit("bd050_02_revocation_scope.jsonl", &lines);
}

/// Property: a handle admits only on the claim whose digest it binds; any one covered-field mutation refuses
/// FCHEM-CLM-NO-ADMISSION naming that field.
#[test]
fn handle_admits_only_its_bound_claim() {
    let started = Instant::now();
    let master = master_seed(0x0050_0002);
    let mut admitter = Admitter::new();
    for index in 0..CASES {
        let seed = case_seed(master, index);
        let mut rng = Rng::new(seed);
        let def = definition(&random_formula(&mut rng));
        let claim = claim_for(&def, None);
        let admission = admit(&mut admitter, &claim, &def);
        let handle = admission.handle();
        let query = Query::matching(handle.scope());
        let colour = admitter
            .resolve(handle, &claim, &query)
            .unwrap_or_else(|r| panic!("seed {seed}: {r}"));
        assert_eq!(colour.admitted_color(), admission.colour().admitted_color());
        let mutation = Mutation::ALL[rng.index(Mutation::ALL.len())];
        let other = claim_for(&def, Some(mutation));
        match admitter.resolve(handle, &other, &query) {
            Err(r)
                if r.code
                    == RefusalCode::NoAdmission(NoAdmissionCause::ClaimChanged(
                        mutation.field(),
                    )) => {}
            decision => panic!(
                "seed {seed}: digest {} mutated {mutation:?} ({}): {decision:?}",
                ClaimDigest::of(&claim).hex(),
                mutation.field().as_str()
            ),
        }
    }
    let line = Line::check(BEAD, "handle/bound-claim-property", started)
        .seed(master)
        .policy(admitter.policy())
        .extra("cases", CASES.to_string())
        .render();
    emit("bd050_02_bound_property.jsonl", &[line]);
}

/// Property: re-admission after a JSON round trip of the claim gives the same decision, and a serialized handle
/// never admits by itself.
#[test]
fn readmission_after_round_trip_matches_and_frames_never_admit() {
    let started = Instant::now();
    let master = master_seed(0x0050_0003);
    let mut admitter = Admitter::new();
    for index in 0..CASES {
        let seed = case_seed(master, index);
        let mut rng = Rng::new(seed);
        let def = definition(&random_formula(&mut rng));
        let mutation = rng
            .chance(50)
            .then(|| Mutation::ALL[rng.index(Mutation::ALL.len())]);
        let claim = claim_for(&def, mutation);
        let decoded = ChemClaim::<f64>::decode(&claim.encode()).expect("round trip");
        let first = admitter.admit_kver(&KVerRequest::new(&claim, &def, admitter.policy()));
        let second = admitter.admit_kver(&KVerRequest::new(&decoded, &def, admitter.policy()));
        match (&first, &second) {
            (Ok(a), Ok(b)) => {
                assert_eq!(
                    a.colour().admitted_color(),
                    b.colour().admitted_color(),
                    "seed {seed}"
                );
                assert_eq!(a.handle().claim(), b.handle().claim(), "seed {seed}");
                let refusal = admitter.reimport(&a.handle().to_json());
                assert_eq!(
                    refusal.code,
                    RefusalCode::NoAdmission(NoAdmissionCause::Deserialized),
                    "seed {seed}: a serialized handle admitted: {refusal}"
                );
            }
            (Err(a), Err(b)) => assert_eq!(a.code, b.code, "seed {seed}: {mutation:?}"),
            _ => panic!(
                "seed {seed}: {mutation:?} decided differently after a round trip: {first:?} vs {second:?}"
            ),
        }
    }
    let line = Line::check(BEAD, "handle/round-trip-property", started)
        .seed(master)
        .policy(admitter.policy())
        .extra("cases", CASES.to_string())
        .render();
    emit("bd050_02_round_trip_property.jsonl", &[line]);
}
