//! BD-043.07: `IngredientRef` identity records over the four cases, opaque grades included (§30.2 kind `ingredient`;
//! §31.1 `OpaqueGrade { supplier, grade, spec: SpecRevisionRef { doc_hash, revision, tier } }`).
//!
//! Green proves: every case has a 32-byte `fchem:ingredient:` id; encode -> decode -> encode is byte-identical for all
//! four cases and both supplier forms; each opaque-grade field (supplier, grade, doc hash, revision, tier) enters the
//! id; the blank-field constructors refuse `FCHEM-ID-MISSING-AXIS`; bytes the encoder could not write (an unknown case
//! or tier byte, a blank grade) refuse on decode; a molecule resolves, an opaque grade refuses
//! `FCHEM-ID-UNKNOWN-COMPOSITION`, and a polymer spec or capsule subassembly refuses `FCHEM-ID-MISSING-AXIS` (no §30.2
//! structure kind; fail-closed). The types are BD-041.03's owner types (`fchem-formulation`), re-exported here.
//! Green does NOT prove: that any stated doc hash is the hash of a real datasheet, or the owners' own tests (they run in
//! `fchem-formulation`).

mod support;

use fchem_elements::codec::{self, Encoder, Id};
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::FormulationCode;
use fchem_molgraph::MoleculeId;
use fchem_polymer::PolymerSpecId;
use fchem_registry::{
    IngredientKind, IngredientRef, LicenseTier, OpaqueGrade, ResolveStructure, SpecRevisionRef,
    Supplier,
};
use fs_blake3::ContentHash;
use std::time::Instant;
use support::{LogLine, b3};

const BEAD: &str = "BD-043.07";

fn spec(byte: u8, revision: &str, tier: LicenseTier) -> SpecRevisionRef {
    SpecRevisionRef::new(ContentHash([byte; 32]), revision, tier).expect("honest spec")
}

fn grade(supplier: Supplier, name: &str, spec: SpecRevisionRef) -> IngredientRef {
    IngredientRef::OpaqueGrade(OpaqueGrade::new(supplier, name, spec).expect("honest grade"))
}

fn base() -> IngredientRef {
    grade(
        Supplier::NOT_NAMED_BY_SPEC,
        "grade-a",
        spec(7, "rev-1", LicenseTier::AttributedFactsBounded),
    )
}

fn all_cases() -> Vec<IngredientRef> {
    vec![
        IngredientRef::Molecule(MoleculeId::from_full_bytes([1; 32])),
        IngredientRef::Polymer(PolymerSpecId::from_full_bytes([1; 32])),
        IngredientRef::pcm_subassembly(
            IngredientRef::Molecule(MoleculeId::from_full_bytes([1; 32])),
            base(),
            RationalInterval::point(Rational::new(4, 5).expect("4/5")),
        )
        .expect("honest capsule"),
        base(),
        grade(
            Supplier::named("a-supplier").expect("named"),
            "grade-a",
            spec(7, "rev-1", LicenseTier::AttributedFactsBounded),
        ),
    ]
}

#[test]
fn ingredient_ref_ids_round_trip_and_every_field_enters_the_identity() {
    let started = Instant::now();
    let cases = all_cases();
    let ids: Vec<Id<IngredientKind>> = cases.iter().map(IngredientRef::id).collect();
    for (case, id) in cases.iter().zip(&ids) {
        assert!(case.display().starts_with("fchem:ingredient:"));
        assert_eq!(case.display().len(), "fchem:ingredient:".len() + 64);
        assert_eq!(id.as_bytes().len(), 32);
        let bytes = codec::encode(case);
        let back: IngredientRef = codec::decode(&bytes).expect("decode");
        assert_eq!(&back, case);
        assert_eq!(codec::encode(&back), bytes, "re-encode differs");
    }
    // One 32-byte source under two cases, a capsule of it, and the two supplier forms: five distinct ids.
    let mut sorted = ids.clone();
    sorted.sort_by_key(|id| *id.as_bytes());
    sorted.dedup_by_key(|id| *id.as_bytes());
    assert_eq!(sorted.len(), ids.len(), "two cases share an id");

    let variants = [
        grade(
            Supplier::named("a-supplier").expect("named"),
            "grade-a",
            spec(7, "rev-1", LicenseTier::AttributedFactsBounded),
        ),
        grade(
            Supplier::NOT_NAMED_BY_SPEC,
            "grade-b",
            spec(7, "rev-1", LicenseTier::AttributedFactsBounded),
        ),
        grade(
            Supplier::NOT_NAMED_BY_SPEC,
            "grade-a",
            spec(8, "rev-1", LicenseTier::AttributedFactsBounded),
        ),
        grade(
            Supplier::NOT_NAMED_BY_SPEC,
            "grade-a",
            spec(7, "rev-2", LicenseTier::AttributedFactsBounded),
        ),
        grade(
            Supplier::NOT_NAMED_BY_SPEC,
            "grade-a",
            spec(7, "rev-1", LicenseTier::OpenRedistributable),
        ),
    ];
    for (field, variant) in ["supplier", "grade", "doc_hash", "revision", "tier"]
        .iter()
        .zip(&variants)
    {
        assert_ne!(variant.id(), base().id(), "{field} does not enter the id");
    }
    for tier in LicenseTier::ALL {
        assert_eq!(
            LicenseTier::from_display_name(tier.display_name()),
            Some(tier)
        );
    }
    for planted in ["t-open", "T-OPEN ", "OpenRedistributable", ""] {
        assert_eq!(LicenseTier::from_display_name(planted), None, "{planted:?}");
    }
    let line = LogLine::check(BEAD, "registry/ingredient/identity-round-trip", started)
        .input("cases", b3(format!("{cases:?}").as_bytes()))
        .extra("cases", ids.len().to_string())
        .render();
    support::emit("bd-043-07-ingredient-identity.jsonl", &[line]);
}

#[test]
fn ingredient_ref_planted_blank_fields_and_malformed_bytes_refuse() {
    let started = Instant::now();
    let tier = LicenseTier::OpenRedistributable;
    let refusals = [
        SpecRevisionRef::new(ContentHash([7; 32]), " ", tier).expect_err("blank revision"),
        Supplier::named("").expect_err("blank supplier"),
        OpaqueGrade::new(Supplier::NOT_NAMED_BY_SPEC, "\t", spec(7, "rev-1", tier))
            .expect_err("blank grade"),
    ];
    for refusal in &refusals {
        assert_eq!(
            refusal.code,
            FormulationCode::Core(fchem_elements::RefusalCode::MissingAxis),
            "{refusal}"
        );
        assert_eq!(refusal.code.as_str(), "FCHEM-ID-MISSING-AXIS");
        assert!(
            !refusal.next_actions.is_empty(),
            "a refusal names its repair"
        );
    }

    // The last framed field of an opaque grade is its tier byte; the first after the domain tag is the case byte.
    let honest = codec::encode(&base());
    let mut bad_tier = honest.clone();
    *bad_tier.last_mut().expect("bytes") = 9;
    let case_at = 8 + codec::domain_tag::<IngredientRef>().len() + 8;
    assert_eq!(honest[case_at], 4, "opaque-grade case byte");
    let mut bad_case = honest.clone();
    bad_case[case_at] = 5;
    let mut blank_grade = Encoder::new();
    blank_grade.str_field(&codec::domain_tag::<IngredientRef>());
    blank_grade.field(&4u8);
    blank_grade.field(&None::<String>);
    blank_grade.str_field(" ");
    let mut blank_grade_bytes = blank_grade.finish();
    let tail = codec::encode(&base());
    // Reuse the honest doc-hash, revision and tier fields (the last 8+32, 8+5 and 8+1 bytes).
    blank_grade_bytes.extend_from_slice(&tail[tail.len() - (40 + 13 + 9)..]);
    for (name, bytes) in [
        ("tier byte 9", &bad_tier),
        ("case byte 5", &bad_case),
        ("blank grade", &blank_grade_bytes),
    ] {
        let err = codec::decode::<IngredientRef>(bytes).expect_err(name);
        assert_eq!(
            err.code.as_str(),
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "{name}: {err:?}"
        );
    }
    assert!(
        codec::decode::<IngredientRef>(&honest).is_ok(),
        "honest control"
    );

    // Structure resolution: a molecule resolves; an opaque grade refuses UNKNOWN-COMPOSITION; a polymer spec and a
    // capsule subassembly refuse MISSING-AXIS (§30.2 names no structure kind for them; fail-closed).
    for case in all_cases() {
        match (&case, case.resolve()) {
            (IngredientRef::Molecule(_), Ok(s)) => assert_eq!(s.kind().as_str(), "molecule"),
            (IngredientRef::OpaqueGrade(_), Err(r)) => {
                assert_eq!(r.code.as_str(), "FCHEM-ID-UNKNOWN-COMPOSITION")
            }
            (IngredientRef::Polymer(_) | IngredientRef::PcmSubassembly { .. }, Err(r)) => {
                assert_eq!(r.code.as_str(), "FCHEM-ID-MISSING-AXIS", "{}", case.case())
            }
            (_, outcome) => panic!("{}: unexpected resolution {outcome:?}", case.case()),
        }
    }
    let mut line = LogLine::check(
        BEAD,
        "registry/ingredient/planted-blank-and-malformed",
        started,
    )
    .input("honest", b3(&honest))
    .extra("planted", "6".to_owned());
    line.refusal = Some("FCHEM-ID-MISSING-AXIS".to_owned());
    support::emit("bd-043-07-ingredient-planted.jsonl", &[line.render()]);
}
