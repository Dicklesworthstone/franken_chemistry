//! BD-041.03: `IngredientRef`, `SpecRevisionRef`, `LotReceipt`, `IngredientCard` and `FCHEM-ID-UNKNOWN-COMPOSITION`.
//!
//! What green does NOT prove: that any grade's hidden composition is what an ensemble member says (IW-06 members are
//! ledger hypotheses and are refused as resolved compositions); that a datasheet is authentic (its hash is only an
//! identity); or that licence placement is right (BD-052 computes tiers; this crate records the stated one).

mod support;

use fchem_elements::codec::{self, Canonical, Decoder, Encoder};
use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::formulation::{
    CompositionOffer, CompositionUse, FunctionalGroup, IngredientCard, IngredientKind,
    IngredientRef, LicenseTier, LotReceipt, OpaqueGrade, ResolvedComposition, Role, SemanticValue,
    SpecRevisionRef, Supplier, require_resolved,
};
use fchem_formulation::*;
use fchem_molgraph::read_smiles;
use fchem_polymer::{
    Architecture, EndGroup, EndGroups, MolarMass, Moments, Mwd, MwdBasis, MwdForm,
    ParametricFamily, PolymerSpec, RepeatUnit, SiteType,
};
use fs_blake3::{ContentHash, hash_bytes};
use std::collections::BTreeSet;
use std::time::Instant;
use support::{Log, q};

fn molecule(smiles: &str) -> IngredientRef {
    IngredientRef::Molecule(read_smiles(smiles).unwrap().id().unwrap())
}

fn typed(psmiles: &str, types: &[SiteType]) -> (fchem_molgraph::Molecule, Vec<(usize, SiteType)>) {
    let molecule = read_smiles(psmiles).unwrap();
    let sites = molecule.graph().attachment_sites();
    (
        molecule,
        sites.into_iter().zip(types.iter().copied()).collect(),
    )
}

/// Poly(ethylene oxide), linear, H/OH-capped, Mn 2000, Mw 2200 (the fchem-polymer test fixture).
fn peo(mn: &str) -> IngredientRef {
    let (unit, unit_sites) = typed("*CCO*", &[SiteType::Lt, SiteType::Gt]);
    let (h, h_sites) = typed("*[H]", &[SiteType::Lt]);
    let (oh, oh_sites) = typed("*O", &[SiteType::Gt]);
    let spec = PolymerSpec::new(
        vec![RepeatUnit::new(unit, unit_sites).unwrap()],
        Architecture::Linear,
        EndGroups::Stated(vec![
            EndGroup::new(h, h_sites).unwrap(),
            EndGroup::new(oh, oh_sites).unwrap(),
        ]),
        Mwd::new(
            MwdBasis::Number,
            MwdForm::Parametric {
                family: ParametricFamily::SchulzZimm,
                moments: Moments::MnMw {
                    mn: MolarMass::exact(q(mn)),
                    mw: MolarMass::exact(q(mn).checked_mul(q("1.1")).unwrap()),
                },
            },
        )
        .unwrap(),
    )
    .unwrap();
    IngredientRef::Polymer(spec.id())
}

fn doc(text: &str) -> ContentHash {
    hash_bytes(text.as_bytes())
}

fn grade_with(
    supplier: Supplier,
    grade: &str,
    doc_text: &str,
    revision: &str,
    tier: LicenseTier,
) -> OpaqueGrade {
    OpaqueGrade::new(
        supplier,
        grade,
        SpecRevisionRef::new(doc(doc_text), revision, tier).unwrap(),
    )
    .unwrap()
}

fn grade() -> OpaqueGrade {
    grade_with(
        Supplier::NOT_NAMED_BY_SPEC,
        "ILLUSTRATIVE-ESTER-DIOL",
        "datasheet r1",
        "r1",
        LicenseTier::AttributedFactsBounded,
    )
}

fn capsule(core: IngredientRef, shell: IngredientRef) -> IngredientRef {
    IngredientRef::pcm_subassembly(core, shell, I::new(q("0.8"), q("0.9")).unwrap()).unwrap()
}

fn every_case() -> Vec<IngredientRef> {
    let named = Supplier::named("Illustrative Supplier").unwrap();
    vec![
        molecule("O"),
        molecule("CCO"),
        peo("2000"),
        peo("2100"),
        IngredientRef::OpaqueGrade(grade()),
        IngredientRef::OpaqueGrade(grade_with(
            named,
            "ILLUSTRATIVE-ESTER-DIOL",
            "datasheet r1",
            "r1",
            LicenseTier::AttributedFactsBounded,
        )),
        IngredientRef::OpaqueGrade(grade_with(
            Supplier::NOT_NAMED_BY_SPEC,
            "ILLUSTRATIVE-ESTER-DIOL-B",
            "datasheet r1",
            "r1",
            LicenseTier::AttributedFactsBounded,
        )),
        IngredientRef::OpaqueGrade(grade_with(
            Supplier::NOT_NAMED_BY_SPEC,
            "ILLUSTRATIVE-ESTER-DIOL",
            "datasheet r2",
            "r1",
            LicenseTier::AttributedFactsBounded,
        )),
        IngredientRef::OpaqueGrade(grade_with(
            Supplier::NOT_NAMED_BY_SPEC,
            "ILLUSTRATIVE-ESTER-DIOL",
            "datasheet r1",
            "r2",
            LicenseTier::AttributedFactsBounded,
        )),
        IngredientRef::OpaqueGrade(grade_with(
            Supplier::NOT_NAMED_BY_SPEC,
            "ILLUSTRATIVE-ESTER-DIOL",
            "datasheet r1",
            "r1",
            LicenseTier::OpenRedistributable,
        )),
        capsule(molecule("CCCCCCCCCCCCCCCCCC"), peo("2000")),
        capsule(peo("2000"), molecule("CCCCCCCCCCCCCCCCCC")),
        IngredientRef::pcm_subassembly(
            molecule("CCCCCCCCCCCCCCCCCC"),
            peo("2000"),
            I::new(q("0.8"), q("0.95")).unwrap(),
        )
        .unwrap(),
        capsule(
            molecule("CCCCCCCCCCCCCCCCCC"),
            IngredientRef::OpaqueGrade(grade()),
        ),
    ]
}

#[test]
fn ingredient_ids_distinguish_every_case_and_hashed_field() {
    let started = Instant::now();
    let mut log = Log::new("ingredient_ids.jsonl", "BD-041.03");
    let cases = every_case();
    let ids: BTreeSet<_> = cases.iter().map(IngredientRef::id).collect();
    assert_eq!(
        ids.len(),
        cases.len(),
        "every case and every hashed field changes the id"
    );
    for (a, b) in cases.iter().zip(every_case()) {
        assert_eq!(a.id(), b.id(), "rebuilt from the same inputs, same id");
        assert!(a.display().starts_with("fchem:ingredient:"));
    }
    let cases_named: BTreeSet<&str> = cases.iter().map(IngredientRef::case).collect();
    assert_eq!(
        cases_named,
        BTreeSet::from(["molecule", "polymer", "pcm-subassembly", "opaque-grade"])
    );
    log.case(
        "formulation/ingredient/ids",
        "every_case",
        true,
        None,
        &format!("{} distinct ids", ids.len()),
        started,
    );
    log.emit();
}

#[test]
fn a_new_datasheet_revision_is_a_new_ingredient() {
    let r1 = IngredientRef::OpaqueGrade(grade());
    let r2 = IngredientRef::OpaqueGrade(grade_with(
        Supplier::NOT_NAMED_BY_SPEC,
        "ILLUSTRATIVE-ESTER-DIOL",
        "datasheet r2",
        "r2",
        LicenseTier::AttributedFactsBounded,
    ));
    assert_ne!(r1.id(), r2.id());
}

#[test]
fn ingredient_ref_codec_round_trips_every_case() {
    assert_eq!(<IngredientRef as Canonical>::VERSION, 2);
    for case in every_case() {
        let bytes = codec::encode(&case);
        assert_eq!(
            codec::decode::<IngredientRef>(&bytes).unwrap(),
            case,
            "{}",
            case.case()
        );
    }
}

/// A forged ingredient record: an arbitrary case byte followed by raw payload bytes.
struct Forged(u8, Vec<u8>);

impl Canonical for Forged {
    type Kind = IngredientKind;
    const VERSION: u32 = 2;
    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.0);
        encoder.raw(&self.1);
    }
    fn decode_fields(_: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        unreachable!("only encoded")
    }
}

#[test]
fn forged_ingredient_encodings_refuse() {
    // Honest control: the real molecule encoding is the case byte followed by its 32-byte hash field.
    let water = molecule("O");
    assert!(codec::decode::<IngredientRef>(&codec::encode(&water)).is_ok());
    for (tag, payload) in [(9u8, vec![]), (0u8, vec![]), (1u8, vec![0u8; 3])] {
        let refused = codec::decode::<IngredientRef>(&codec::encode(&Forged(tag, payload.clone())))
            .unwrap_err();
        assert_eq!(
            refused.code.as_str(),
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "tag {tag} payload {payload:?}: {refused}"
        );
    }
}

#[test]
fn an_opaque_grade_is_first_class_but_refuses_composition_dependent_operations() {
    let started = Instant::now();
    let mut log = Log::new("ingredient_unknown_composition.jsonl", "BD-041.03");
    let opaque = IngredientRef::OpaqueGrade(grade());
    // Identity, cards and datasheet lookups stay legal with the structure hidden.
    let oh = OhNumber::new(
        QuantityInput::illustrative(I::new(q("108"), q("116")).unwrap(), "datasheet r1")
            .unwrap()
            .with_nominal(q("112"))
            .unwrap(),
    )
    .unwrap();
    let card = IngredientCard::new(
        opaque.clone(),
        BTreeSet::from([Role::Polyol]),
        vec![SemanticValue::OhNumber(oh.clone())],
        LicenseTier::AttributedFactsBounded,
    )
    .unwrap();
    assert_eq!(card.oh_number(), Some(&oh));
    assert!(card.groups().contains_key(&FunctionalGroup::Hydroxyl));
    for purpose in [
        CompositionUse::ElementBalance,
        CompositionUse::GroupContribution,
        CompositionUse::CompositionClosure,
    ] {
        let refused = opaque.resolved_composition(purpose).unwrap_err();
        assert_eq!(refused.code.as_str(), "FCHEM-ID-UNKNOWN-COMPOSITION");
        assert!(
            !refused.needed.is_empty(),
            "the refusal names what is needed"
        );
        assert!(
            refused.needed[0].contains("ILLUSTRATIVE-ESTER-DIOL")
                && refused.needed[0].contains("r1")
        );
        log.case(
            &format!("formulation/ingredient/unknown-composition/{purpose:?}"),
            opaque.display().as_str(),
            true,
            Some(refused.code.as_str()),
            "opaque grade refused",
            started,
        );
    }
    // A capsule whose shell is opaque is not resolved either.
    let opaque_shell = capsule(molecule("CCCCCCCCCCCCCCCCCC"), opaque.clone());
    assert_eq!(
        opaque_shell
            .resolved_composition(CompositionUse::ElementBalance)
            .unwrap_err()
            .code
            .as_str(),
        "FCHEM-ID-UNKNOWN-COMPOSITION"
    );
    // Honest controls: molecules, polymers and capsules of them resolve.
    assert!(matches!(
        molecule("O").resolved_composition(CompositionUse::ElementBalance),
        Ok(ResolvedComposition::Molecule(_))
    ));
    assert!(matches!(
        peo("2000").resolved_composition(CompositionUse::GroupContribution),
        Ok(ResolvedComposition::Polymer(_))
    ));
    assert!(matches!(
        capsule(molecule("CCCCCCCCCCCCCCCCCC"), peo("2000"))
            .resolved_composition(CompositionUse::CompositionClosure),
        Ok(ResolvedComposition::Subassembly { .. })
    ));
    log.emit();
}

#[test]
fn an_ensemble_member_is_an_unverified_composition() {
    let member = CompositionOffer::EnsembleMember {
        grade: grade(),
        member: peo("2000"),
    };
    let refused = require_resolved(&member, CompositionUse::GroupContribution).unwrap_err();
    assert_eq!(refused.code.as_str(), "FCHEM-ID-UNKNOWN-COMPOSITION");
    assert!(refused.reason.contains("ledger hypothesis"));
    assert!(!refused.needed.is_empty());
    assert!(
        require_resolved(
            &CompositionOffer::Ingredient(peo("2000")),
            CompositionUse::GroupContribution
        )
        .is_ok()
    );
}

#[test]
fn blank_labels_refuse_missing_axis() {
    for refused in [
        SpecRevisionRef::new(doc("x"), "  ", LicenseTier::OpenRedistributable).unwrap_err(),
        Supplier::named("").unwrap_err(),
        OpaqueGrade::new(
            Supplier::NOT_NAMED_BY_SPEC,
            " ",
            SpecRevisionRef::new(doc("x"), "r1", LicenseTier::OpenRedistributable).unwrap(),
        )
        .unwrap_err(),
        LotReceipt::new(molecule("O"), "", None).unwrap_err(),
    ] {
        assert_eq!(refused.code.as_str(), "FCHEM-ID-MISSING-AXIS", "{refused}");
    }
    assert_ne!(
        Supplier::NOT_NAMED_BY_SPEC,
        Supplier::named("not named").unwrap()
    );
    let lot = LotReceipt::new(
        IngredientRef::OpaqueGrade(grade()),
        "L-0001",
        Some(doc("coa")),
    )
    .unwrap();
    assert_eq!((lot.lot(), lot.coa()), ("L-0001", Some(doc("coa"))));
}

#[test]
fn licence_tiers_keep_their_tags_and_names() {
    let expected = [
        (1, "T-OPEN"),
        (2, "T-SHAREALIKE"),
        (3, "T-FACTS"),
        (4, "T-QUARANTINE"),
    ];
    for (tier, (tag, name)) in LicenseTier::ALL.into_iter().zip(expected) {
        assert_eq!((tier.tag(), tier.display_name()), (tag, name));
        assert_eq!(LicenseTier::from_display_name(name), Some(tier));
    }
    assert_eq!(LicenseTier::from_display_name("t-open"), None);
}

#[test]
fn card_groups_are_exact_equivalents_per_kilogram() {
    let input = |lo: &str, hi: &str| {
        QuantityInput::illustrative(I::new(q(lo), q(hi)).unwrap(), "t").unwrap()
    };
    let card = IngredientCard::new(
        molecule("OCCNCCO"),
        BTreeSet::from([Role::Crosslinker]),
        vec![
            SemanticValue::EquivalentWeight(
                EquivalentWeight::new(input("35.0466", "35.0467")).unwrap(),
            ),
            SemanticValue::AcidNumber(AcidNumber::new(input("0", "1")).unwrap()),
        ],
        LicenseTier::OpenRedistributable,
    )
    .unwrap();
    let active_h = card.groups()[&FunctionalGroup::ActiveHydrogen];
    assert_eq!(
        active_h,
        I::new(
            R::integer(1000).checked_div(q("35.0467")).unwrap(),
            R::integer(1000).checked_div(q("35.0466")).unwrap()
        )
        .unwrap()
    );
    assert_eq!(
        card.groups()[&FunctionalGroup::Carboxyl],
        I::new(q("0"), q("1").checked_div(q("56.105")).unwrap()).unwrap()
    );
    let iso = IngredientCard::new(
        IngredientRef::OpaqueGrade(grade()),
        BTreeSet::from([Role::Isocyanate]),
        vec![SemanticValue::NcoContent(
            NcoContent::new(QuantityInput::command(q("21.8"))).unwrap(),
        )],
        LicenseTier::AttributedFactsBounded,
    )
    .unwrap();
    assert_eq!(
        iso.groups()[&FunctionalGroup::Isocyanate],
        I::point(q("218").checked_div(q("42.017")).unwrap())
    );
    // Planted: an empty role set and a kind stated twice.
    assert!(
        IngredientCard::new(
            molecule("O"),
            BTreeSet::new(),
            vec![],
            LicenseTier::OpenRedistributable
        )
        .is_err()
    );
    let twice = IngredientCard::new(
        molecule("O"),
        BTreeSet::from([Role::Water]),
        vec![
            SemanticValue::AcidNumber(AcidNumber::new(input("0", "1")).unwrap()),
            SemanticValue::AcidNumber(AcidNumber::new(input("0", "2")).unwrap()),
        ],
        LicenseTier::OpenRedistributable,
    );
    assert_eq!(
        twice.unwrap_err().code.as_str(),
        "FCHEM-ID-COMPOSITION-UNCLOSED"
    );
}

#[test]
fn capsule_bounds_and_nesting_are_checked() {
    let core = molecule("CCCCCCCCCCCCCCCCCC");
    let refused = IngredientRef::pcm_subassembly(
        core.clone(),
        peo("2000"),
        I::new(q("0.8"), q("1.2")).unwrap(),
    )
    .unwrap_err();
    assert_eq!(refused.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    let mut nested = core.clone();
    for _ in 0..fchem_formulation::formulation::MAX_NESTING {
        nested = capsule(nested, peo("2000"));
    }
    assert!(
        IngredientRef::pcm_subassembly(nested, peo("2000"), I::new(q("0.8"), q("0.9")).unwrap())
            .is_err()
    );
}

/// BD-067: the `matrix` role is appended with tag 12, so every earlier role keeps its tag (and every earlier
/// `FormulationId` its bytes), and a two-slot PCM composite (capsule + matrix, 3/10 and 7/10 on a declared mass-fraction
/// basis) closes exactly. Green does NOT prove the role's physics: it is a slot label, and the composite's behaviour is
/// the worker's (§38.8 stage 6, M1).
#[test]
fn the_matrix_role_is_appended_and_a_capsule_matrix_composite_closes() {
    let names = [
        "polyol",
        "isocyanate",
        "extender",
        "crosslinker",
        "catalyst",
        "plasticizer",
        "water",
        "surfactant",
        "solvent",
        "pcm_capsule",
        "filler",
        "matrix",
    ];
    assert_eq!(Role::ALL.len(), names.len());
    for (index, (role, name)) in Role::ALL.into_iter().zip(names).enumerate() {
        assert_eq!(usize::from(role.tag()), index + 1, "{name}");
        assert_eq!(role.name(), name);
        assert_eq!(Role::from_name(name), Some(role));
    }
    let core = molecule("CCCCCCCCCCCCCCCCCC");
    let shell = IngredientRef::OpaqueGrade(grade());
    let pad = IngredientRef::OpaqueGrade(grade_with(
        Supplier::NOT_NAMED_BY_SPEC,
        "SYNTHETIC-MATRIX-PAD",
        "synthetic matrix card",
        "known-answer-profile",
        LicenseTier::OpenRedistributable,
    ));
    let slots = [
        (
            "matrix".to_owned(),
            Slot::new(pad, Role::Matrix, None, None).unwrap(),
        ),
        (
            "pcm".to_owned(),
            Slot::new(capsule(core, shell), Role::PcmCapsule, None, None).unwrap(),
        ),
    ];
    let amounts = [
        ("matrix".to_owned(), q("7/10")),
        ("pcm".to_owned(), q("3/10")),
    ];
    let spec = FormulationSpec::from_amounts(
        slots.iter().cloned().collect(),
        amounts.iter().cloned().collect(),
        BasisDecl::MassFraction,
    )
    .unwrap();
    let feed = spec.basis("feed").expect("a feed basis");
    assert_eq!(feed.fractions()["pcm"], q("3/10"));
    assert_eq!(feed.fractions()["matrix"], q("7/10"));
    let again = FormulationSpec::from_amounts(
        slots.into_iter().rev().collect(),
        amounts.into_iter().rev().collect(),
        BasisDecl::MassFraction,
    )
    .unwrap();
    assert_eq!(
        spec.id(),
        again.id(),
        "slot order never changes the FormulationId"
    );
}
