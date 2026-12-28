//! BD-050.03: K-VER mints `Verified` only from enclosures it recomputes.
//!
//! Green proves: an honest claim in each of the four families (molar mass, exact ratio, element and charge balance,
//! unit conversion) admits with exactly the recomputed `Verified{lo,hi}`; a widened, narrowed or shifted caller
//! interval, a model output (even an Enclosure), a measurement, a calibrated or fitted output, an empirical quantity
//! and a non-Absolute form refuse FCHEM-CLM-VERIFIER-DENY; an undefinable input keeps its own FCHEM-ID code; each
//! receipt records table version, predicate and input claims. Green does NOT prove the pinned atomic-weight table's
//! values (fchem-elements' gates) or that any admitted value is an experimentally verified batch property (it is a
//! conditional proposition; G-ID-92 is BD-551's).

mod support;

use fchem_admit::enclosure::{Definition, Family, PuQuantity, Semantics};
use fchem_admit::{Admitter, KVerRequest, RefusalCode};
use fchem_claim::claim::{MaturityLevel, QuantityKind};
use fchem_claim::origin::{FitterVersion, ModelSource};
use fchem_claim::refs::{CalibrationSplitRef, StudyId};
use fchem_claim::{ChemClaim, ClaimForm, ClaimParts};
use fchem_elements::Element;
use fchem_elements::isotope::IsotopicDeclaration;
use fchem_elements::molar_mass::MolarMassUnit;
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::{
    AcidConvention, IsocyanateIndex, NcoContent, OhNumber, PolyolInput, PuRecipe, QuantityInput,
};
use fs_evidence::{Color, Evidence, NumericalCertificate, ProvenanceHash};
use std::collections::BTreeMap;
use std::time::Instant;
use support::*;

const BEAD: &str = "BD-050.03";

fn r(text: &str) -> Rational {
    text.parse().expect("decimal")
}

fn mm(formula: &str, unit: MolarMassUnit) -> Definition {
    Definition::MolarMass {
        formula: formula.into(),
        unit,
    }
}

/// Unit: a definition id names the composition in each kind that holds a formula, and still tells apart everything
/// that changes the quantity. A text that is no formula keeps an id of its own.
#[test]
fn a_definition_id_names_the_composition_and_not_its_spelling() {
    let g = MolarMassUnit::GramPerMole;
    let material = |formula: &str, element: &str| Definition::MaterialMolarMass {
        formula: formula.into(),
        unit: g,
        declared: IsotopicDeclaration::modified([Element::parse(element).unwrap()]),
    };
    let reaction = |water: &str, coefficient: &str| Definition::ReactionBalance {
        terms: vec![
            ("H2".into(), r("-2")),
            ("O2".into(), r("-1")),
            (water.into(), r(coefficient)),
        ],
    };
    for (text, same) in [
        ("H2O", "OH2"),
        ("H2O", "HOH"),
        ("C2H6O", "CH3CH2OH"),
        ("CuSO4\u{b7}5H2O", "CuSO9H10"),
        ("[2]H2O", "O[2]H2"),
        ("NH4+", "H4N+"),
    ] {
        assert_eq!(mm(text, g).id(), mm(same, g).id(), "{text} and {same}");
        assert_eq!(
            material(text, "H").id(),
            material(same, "H").id(),
            "{text} and {same}"
        );
        assert_eq!(
            reaction(text, "2").id(),
            reaction(same, "2").id(),
            "{text} and {same}"
        );
    }
    let water = mm("H2O", g).id();
    let others = [
        mm("H2O2", g),
        mm("[2]H2O", g),
        mm("H2O+", g),
        mm("H2O", MolarMassUnit::KilogramPerMole),
        material("H2O", "H"),
        material("H2O", "O"),
        reaction("H2O", "2"),
        reaction("H2O", "1"),
        mm("H2O ", g),
        mm("H2Q", g),
        mm("h2o", g),
        mm("", g),
    ];
    for (i, other) in others.iter().enumerate() {
        assert_ne!(other.id(), water, "{other:?}");
        for later in &others[i + 1..] {
            assert_ne!(other.id(), later.id(), "{other:?} and {later:?}");
        }
    }
    for text in ["H2O ", "H2Q", "h2o", ""] {
        assert!(
            mm(text, g).recompute().is_err(),
            "{text:?} is not a formula"
        );
    }
}

/// The §31.5 coating at nominal inputs (OH 112 and 330, NCO 21.8 %, 0.06 g water, index 105).
pub fn coating() -> PuRecipe {
    let spec = |v: &str| {
        QuantityInput::specified(RationalInterval::point(r(v)), "§31.5 nominal").expect("input")
    };
    PuRecipe {
        polyols: vec![
            PolyolInput {
                name: "polyester_diol".into(),
                mass_g: r("70"),
                oh_number: OhNumber::new(spec("112")).unwrap(),
            },
            PolyolInput {
                name: "triol".into(),
                mass_g: r("10"),
                oh_number: OhNumber::new(spec("330")).unwrap(),
            },
        ],
        additional_active_h: Vec::new(),
        acids: Vec::new(),
        acid_convention: AcidConvention::ExcludeDeclared,
        water_g: Some(QuantityInput::command(r("0.06"))),
        nco_content: NcoContent::new(spec("21.8")).unwrap(),
        target_index: IsocyanateIndex::new(r("105")).unwrap(),
    }
}

/// One honest definition per family (and both exact-ratio routes).
fn families() -> Vec<(&'static str, Definition)> {
    let masses: BTreeMap<String, Rational> =
        [("polyester_diol", "70"), ("triol", "10"), ("water", "0.06")]
            .map(|(k, v)| (k.to_owned(), r(v)))
            .into();
    vec![
        ("molar-mass/h2o-g", mm("H2O", MolarMassUnit::GramPerMole)),
        (
            "molar-mass/glucose-kg",
            mm("C6H12O6", MolarMassUnit::KilogramPerMole),
        ),
        (
            "exact-ratio/simplex",
            Definition::SimplexFraction {
                masses,
                slot: "polyester_diol".into(),
            },
        ),
        (
            "exact-ratio/pu-active-h",
            Definition::PuStoichiometry {
                recipe: Box::new(coating()),
                quantity: PuQuantity::ActiveHEquivalents,
            },
        ),
        (
            "balance/water-formation",
            Definition::ReactionBalance {
                terms: vec![
                    ("H2".into(), r("-2")),
                    ("O2".into(), r("-1")),
                    ("H2O".into(), r("2")),
                ],
            },
        ),
        (
            "balance/charge",
            Definition::ReactionBalance {
                terms: vec![
                    ("NH4+".into(), r("-1")),
                    ("OH-".into(), r("-1")),
                    ("NH3".into(), r("1")),
                    ("H2O".into(), r("1")),
                ],
            },
        ),
        (
            "unit-conversion/point",
            Definition::MassUnitConversion {
                value: RationalInterval::point(r("18.015")),
                from: MolarMassUnit::GramPerMole,
                to: MolarMassUnit::KilogramPerMole,
            },
        ),
        (
            "unit-conversion/interval",
            Definition::MassUnitConversion {
                value: RationalInterval::new(r("0.018014"), r("0.018016")).unwrap(),
                from: MolarMassUnit::KilogramPerMole,
                to: MolarMassUnit::GramPerMole,
            },
        ),
    ]
}

fn request<'a>(
    admitter: &Admitter,
    claim: &'a ChemClaim<f64>,
    def: &'a Definition,
) -> KVerRequest<'a, f64> {
    KVerRequest::new(claim, def, admitter.policy())
}

/// Unit: an honest claim in every family admits with exactly the recomputed `Verified{lo,hi}`, and the receipt
/// carries table version, predicate and input claims.
#[test]
fn honest_claims_in_all_four_families_admit() {
    let started = Instant::now();
    let mut admitter = Admitter::new();
    let mut lines = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (stage, def) in families() {
        let recomputed = def.recompute().unwrap_or_else(|e| panic!("{stage}: {e}"));
        assert!(recomputed.lo <= recomputed.hi);
        let claim = honest("kver.value", &def);
        let admission = admitter
            .admit_kver(&request(&admitter, &claim, &def))
            .unwrap_or_else(|e| panic!("{stage}: {e}"));
        match admission.colour().admitted_color() {
            Color::Verified { lo, hi } => {
                assert_eq!(
                    (lo.to_bits(), hi.to_bits()),
                    (recomputed.lo.to_bits(), recomputed.hi.to_bits()),
                    "{stage}"
                );
            }
            other => panic!("{stage}: admitted {other:?}"),
        }
        let record = admitter
            .record(admission.handle().receipt())
            .expect("receipt");
        let p = record.proposition();
        assert_eq!(p.definition, def.id(), "{stage}");
        assert!(
            !p.predicate.is_empty() && !p.inputs.is_empty(),
            "{stage}: {p:?}"
        );
        match def.family() {
            Family::MolarMass => {
                let table = p.table.as_ref().expect("molar mass records its table");
                let pinned = fchem_elements::table::AtomicWeightTable::pinned().unwrap();
                assert_eq!(table.id, pinned.edition());
                assert_eq!(table.digest, pinned.digest().to_hex());
                assert_eq!(
                    p.predicate,
                    pinned.applicability(),
                    "the normal-material predicate"
                );
                assert_eq!(recomputed.semantics, Semantics::CertifiedEnclosure);
            }
            Family::Balance => assert_eq!((recomputed.lo, recomputed.hi), (0.0, 0.0)),
            Family::ExactRatio | Family::UnitConversion => {}
        }
        seen.insert(def.family());
        lines.push(
            Line::check(BEAD, format!("kver/{stage}"), started)
                .input("definition", b3(def.id().as_bytes()))
                .colour("Verified")
                .policy(admitter.policy())
                .extra("semantics", json_str(recomputed.semantics.as_str()))
                .extra(
                    "table",
                    p.table
                        .as_ref()
                        .map_or("null".to_owned(), |t| json_str(&t.display())),
                )
                .extra("inputs_n", p.inputs.len().to_string())
                .render(),
        );
    }
    assert_eq!(seen.len(), 4, "all four K-VER families ran: {seen:?}");
    emit("bd050_03_families.jsonl", &lines);
}

/// Unit (BD-065.03 R7; §45.5 rule 3, PD-483): a PU stoichiometry recomputation is `ExactValue` (bound provenance
/// `Proof`) only at point inputs; over a datasheet OH-number range it is an exact rational interval, which is
/// `CertifiedEnclosure` (`VerifiedInterval`), never `ExactValue`. Both still admit as `Verified` with exactly the
/// recomputed interval. Green does NOT prove the ranges are a supplier's (they are the §31.5 illustrative ones).
#[test]
fn pu_semantics_are_exact_at_points_and_an_enclosure_over_ranges() {
    let started = Instant::now();
    let mut admitter = Admitter::new();
    let mut ranged = coating();
    ranged.polyols[0].oh_number = OhNumber::new(
        QuantityInput::specified(
            RationalInterval::new(r("108"), r("116")).unwrap(),
            "§31.5 datasheet range",
        )
        .expect("input"),
    )
    .unwrap();
    let mut lines = Vec::new();
    for (case, recipe, want, provenance) in [
        ("point", coating(), Semantics::ExactValue, "Proof"),
        (
            "range",
            ranged,
            Semantics::CertifiedEnclosure,
            "VerifiedInterval",
        ),
    ] {
        for quantity in [
            PuQuantity::ActiveHEquivalents,
            PuQuantity::Index {
                isocyanate_mass_g: r("41.53"),
            },
        ] {
            let def = Definition::PuStoichiometry {
                recipe: Box::new(recipe.clone()),
                quantity,
            };
            let recomputed = def
                .recompute()
                .unwrap_or_else(|e| panic!("{case} {quantity:?}: {e}"));
            assert_eq!(
                recomputed.exact.lo() == recomputed.exact.hi(),
                case == "point",
                "{case} {quantity:?}: the recomputation is a point only at point inputs"
            );
            assert_eq!(recomputed.semantics, want, "{case} {quantity:?}");
            assert_eq!(recomputed.semantics.bound_provenance(), provenance);
            let claim = honest("kver.value", &def);
            let admission = admitter
                .admit_kver(&request(&admitter, &claim, &def))
                .unwrap_or_else(|e| panic!("{case} {quantity:?}: {e}"));
            match admission.colour().admitted_color() {
                Color::Verified { lo, hi } => assert_eq!(
                    (lo.to_bits(), hi.to_bits()),
                    (recomputed.lo.to_bits(), recomputed.hi.to_bits()),
                    "{case} {quantity:?}"
                ),
                other => panic!("{case} {quantity:?}: admitted {other:?}"),
            }
            lines.push(
                Line::check("BD-065.03", format!("kver/pu-semantics/{case}"), started)
                    .input("definition", b3(def.id().as_bytes()))
                    .colour("Verified")
                    .policy(admitter.policy())
                    .extra("semantics", json_str(recomputed.semantics.as_str()))
                    .extra("bound_provenance", json_str(provenance))
                    .render(),
            );
        }
    }
    emit("bd065_03_pu_semantics.jsonl", &lines);
}

fn with_numerical(
    claim_value: f64,
    numerical: NumericalCertificate,
    cards: &[&str],
) -> ChemClaim<f64> {
    let mut evidence = Evidence::exact(claim_value, ProvenanceHash(7));
    evidence.numerical = numerical;
    evidence.model.cards = cards.iter().map(|c| (*c).to_owned()).collect();
    ChemClaim::computed(
        ClaimParts {
            key: key("kver.value"),
            subject: subject(1),
            evidence,
            form: ClaimForm::Absolute,
            quantity: QuantityKind::Definitional,
            provider_level: MaturityLevel::L2,
        },
        rung(2),
        run(3),
        declared(0.0),
    )
}

fn parts(value: f64, lo: f64, hi: f64, quantity: QuantityKind, form: ClaimForm) -> ClaimParts<f64> {
    ClaimParts {
        key: key("kver.value"),
        subject: subject(1),
        evidence: Evidence::enclosed(value, lo, hi, ProvenanceHash(7)),
        form,
        quantity,
        provider_level: MaturityLevel::L2,
    }
}

/// Unit: every refusal arm, each asserting its exact code.
#[test]
fn caller_intervals_models_and_measurements_are_refused() {
    let started = Instant::now();
    let mut admitter = Admitter::new();
    let def = mm("H2O", MolarMassUnit::GramPerMole);
    let rc = def.recompute().unwrap();
    let (lo, hi) = (rc.lo, rc.hi);
    let deny = RefusalCode::VerifierDeny;
    let unclosed = RefusalCode::Input(fchem_elements::RefusalCode::CompositionUnclosed);
    let flory = fs_evidence::color_of(
        &NumericalCertificate::enclosure(0.57, 0.58),
        &fs_evidence::ModelEvidence {
            cards: vec!["fchem:flory-stockmayer".into()],
            ..fs_evidence::ModelEvidence::none()
        },
    );
    assert!(
        matches!(flory, Color::Estimated { .. }),
        "a model Enclosure stays Estimated: {flory:?}"
    );
    let cases: Vec<(&str, ChemClaim<f64>, Definition, RefusalCode)> = vec![
        (
            "reversed-endpoints",
            // The convenience constructor sorts its arguments. Preserve the
            // caller's order to exercise K-VER on an actually inverted claim.
            with_numerical(
                lo,
                NumericalCertificate {
                    lo: hi,
                    hi: lo,
                    ..NumericalCertificate::enclosure(lo, hi)
                },
                &[],
            ),
            def.clone(),
            deny,
        ),
        (
            "widened",
            definitional("kver.value", lo, lo.next_down(), hi),
            def.clone(),
            deny,
        ),
        (
            "narrowed",
            definitional("kver.value", hi, lo.next_up(), hi),
            def.clone(),
            deny,
        ),
        (
            "shifted",
            definitional("kver.value", lo + 1.0, lo + 1.0, hi + 1.0),
            def.clone(),
            deny,
        ),
        (
            "value-outside",
            definitional("kver.value", hi.next_up(), lo, hi),
            def.clone(),
            deny,
        ),
        (
            "other-definition",
            honest("kver.value", &mm("H2O2", MolarMassUnit::GramPerMole)),
            def.clone(),
            deny,
        ),
        (
            "model-enclosure-flory-stockmayer",
            with_numerical(
                0.577,
                NumericalCertificate::enclosure(0.57, 0.58),
                &["fchem:flory-stockmayer"],
            ),
            def.clone(),
            deny,
        ),
        (
            "model-cards-on-exact-interval",
            with_numerical(
                lo,
                NumericalCertificate::enclosure(lo, hi),
                &["fchem:gc-model"],
            ),
            def.clone(),
            deny,
        ),
        (
            "estimate-certificate",
            with_numerical(lo, NumericalCertificate::estimate(lo, hi), &[]),
            def.clone(),
            deny,
        ),
        (
            "measured",
            measured("molar-mass.h2o", lo, 1),
            def.clone(),
            deny,
        ),
        (
            "calibrated",
            ChemClaim::calibrated(
                parts(lo, lo, hi, QuantityKind::Definitional, ClaimForm::Absolute),
                rung(2),
                run(3),
                CalibrationSplitRef::from_full_bytes([4; 32]),
                declared(0.0),
            ),
            def.clone(),
            deny,
        ),
        (
            "fitter-output",
            ChemClaim::computed(
                parts(lo, lo, hi, QuantityKind::Definitional, ClaimForm::Absolute),
                ModelSource::Fitter {
                    study: StudyId::from_full_bytes([5; 32]),
                    version: FitterVersion(1),
                },
                run(3),
                declared(0.0),
            ),
            def.clone(),
            deny,
        ),
        (
            "empirical",
            ChemClaim::computed(
                parts(lo, lo, hi, QuantityKind::Empirical, ClaimForm::Absolute),
                rung(2),
                run(3),
                declared(0.0),
            ),
            def.clone(),
            deny,
        ),
        (
            "prior-form",
            ChemClaim::computed(
                parts(lo, lo, hi, QuantityKind::Definitional, ClaimForm::Prior),
                rung(2),
                run(3),
                declared(0.0),
            ),
            def.clone(),
            deny,
        ),
        (
            "charged-formula",
            definitional("kver.value", lo, lo, hi),
            mm("NH4+", MolarMassUnit::GramPerMole),
            unclosed,
        ),
        (
            "unbalanced",
            definitional("kver.value", 0.0, 0.0, 0.0),
            Definition::ReactionBalance {
                terms: vec![
                    ("H2".into(), r("-1")),
                    ("O2".into(), r("-1")),
                    ("H2O".into(), r("1")),
                ],
            },
            unclosed,
        ),
    ];
    let mut lines = Vec::new();
    for (stage, claim, definition, code) in cases {
        let refusal = admitter
            .admit_kver(&request(&admitter, &claim, &definition))
            .err()
            .unwrap_or_else(|| panic!("{stage}: admitted"));
        assert_eq!(refusal.code, code, "{stage}: {refusal}");
        assert!(!refusal.next_actions.is_empty(), "{stage}: no repair");
        lines.push(
            Line::check(BEAD, format!("kver/refuse/{stage}"), started)
                .input("claim", b3(&claim.encode()))
                .refused(&refusal)
                .colour("Estimated")
                .policy(admitter.policy())
                .render(),
        );
    }
    emit("bd050_03_refusals.jsonl", &lines);
}

/// Property: over random formulas and caller intervals (exact, widened or narrowed by 1-3 ulps on either side),
/// K-VER admits exactly the recomputed interval, the recomputed enclosure contains the caller's value whenever it
/// admits, and any differing interval refuses FCHEM-CLM-VERIFIER-DENY.
#[test]
fn only_the_recomputed_interval_admits() {
    let started = Instant::now();
    let master = master_seed(0x0050_0003_0001);
    let mut admitter = Admitter::new();
    let (mut admitted, mut refused) = (0u64, 0u64);
    for index in 0..CASES {
        let seed = case_seed(master, index);
        let mut rng = Rng::new(seed);
        let formula = random_formula(&mut rng);
        let unit = if rng.chance(50) {
            MolarMassUnit::GramPerMole
        } else {
            MolarMassUnit::KilogramPerMole
        };
        let def = mm(&formula, unit);
        let rc = def
            .recompute()
            .unwrap_or_else(|e| panic!("seed {seed}: {formula}: {e}"));
        let step = |x: f64, n: u64, up: bool| {
            (0..n).fold(x, |v, _| if up { v.next_up() } else { v.next_down() })
        };
        let (lo, hi, exact) = match rng.below(3) {
            0 => (rc.lo, rc.hi, true),
            1 => (
                step(rc.lo, 1 + rng.below(3), false),
                step(rc.hi, rng.below(3), true),
                false,
            ),
            _ => {
                let n = 1 + rng.below(3);
                if rng.chance(50) {
                    (step(rc.lo, n, true), rc.hi, false)
                } else {
                    (rc.lo, step(rc.hi, n, false), false)
                }
            }
        };
        let value = if rng.chance(50) {
            lo
        } else {
            lo + (hi - lo) / 2.0
        };
        let claim = definitional("kver.value", value, lo, hi);
        match admitter.admit_kver(&request(&admitter, &claim, &def)) {
            Ok(admission) => {
                assert!(
                    exact,
                    "seed {seed}: {formula} admitted a caller interval [{lo:e}, {hi:e}] != [{:e}, {:e}]",
                    rc.lo, rc.hi
                );
                assert!(
                    rc.lo <= value && value <= rc.hi,
                    "seed {seed}: value outside"
                );
                assert_eq!(
                    admission.colour().admitted_color(),
                    &Color::Verified {
                        lo: rc.lo,
                        hi: rc.hi
                    },
                    "seed {seed}: {formula}"
                );
                admitted += 1;
            }
            Err(refusal) => {
                assert!(
                    !exact,
                    "seed {seed}: {formula} honest interval refused: {refusal}"
                );
                assert_eq!(
                    refusal.code,
                    RefusalCode::VerifierDeny,
                    "seed {seed}: {refusal}"
                );
                refused += 1;
            }
        }
    }
    assert!(
        admitted > 0 && refused > 0,
        "both arms ran: {admitted} admitted, {refused} refused"
    );
    let line = Line::check(BEAD, "kver/recomputed-interval-property", started)
        .seed(master)
        .policy(admitter.policy())
        .extra("cases", CASES.to_string())
        .extra("admitted", admitted.to_string())
        .extra("refused", refused.to_string())
        .render();
    emit("bd050_03_property.jsonl", &[line]);
}

#[test]
fn pu_index_refuses_negative_and_zero_isocyanate_mass() {
    let mut admitter = Admitter::new();
    for bad_mass in [r("-41.53"), Rational::ZERO] {
        let def = Definition::PuStoichiometry {
            recipe: Box::new(coating()),
            quantity: PuQuantity::Index {
                isocyanate_mass_g: bad_mass,
            },
        };
        let err = def
            .recompute()
            .expect_err("non-positive isocyanate dose must not recompute");
        assert_eq!(
            err.code,
            RefusalCode::Input(fchem_elements::RefusalCode::CompositionUnclosed),
            "bad_mass={bad_mass}: {err}"
        );
        let claim = definitional("kver.pu_index", -100.0, -100.0, 0.0);
        let admit_err = admitter
            .admit_kver(&request(&admitter, &claim, &def))
            .expect_err("non-positive isocyanate dose must not admit as Verified");
        assert_eq!(
            admit_err.code,
            RefusalCode::Input(fchem_elements::RefusalCode::CompositionUnclosed),
            "bad_mass={bad_mass}: {admit_err}"
        );
    }
}
