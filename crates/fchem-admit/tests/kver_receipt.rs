//! BD-551.04: K-VER receipts record the atomic-weight table version, hash and predicate (and, for an isotope-labelled
//! formula, the nuclide table); a K-VER index over measured OH/NCO inputs keeps the input claims; an Unstated input
//! gives no claim; the one rendering helper always conditions the value.
//!
//! Green proves: K-VER molar-mass receipts for an ordinary, a labelled and a declared fully-labelled formula carry the
//! pinned pack's edition, digest and predicate (kind, CIAAW wording, locator), the labelled ones the nuclide table and
//! a scope a query must state; an index over measured OH numbers and NCO content lists each as a `measurement` input
//! claim; an unsourced measurement or an undeclared water input refuses `FCHEM-CLM-UNSTATED-UNCERTAINTY` and stores no
//! receipt; `render` prints table version, predicate and input claims for every K-VER value and passes G-ID-92's
//! receipt check; over 1,000 seeded formulas admitted through K-VER, every receipt's table hash is the loaded pack's.
//! Green does NOT prove: that a measured OH number is right (it keeps its own source and uncertainty), or anything
//! about a batch: every value is conditional on its stated inputs (G-ID-92).

mod support;

use fchem_admit::admit::render::{Surface, check_no_batch_value, conditional_clause, render};
use fchem_admit::enclosure::{Definition, PuQuantity, Semantics};
use fchem_admit::{Admitter, KVerRequest, NoAdmissionCause, Query, RefusalCode};
use fchem_elements::isotope::IsotopicDeclaration;
use fchem_elements::molar_mass::MolarMassUnit;
use fchem_elements::nuclide::NuclideMassTable;
use fchem_elements::table::{Applicability, AtomicWeightTable};
use fchem_elements::{Element, Rational, RationalInterval};
use fchem_formulation::{
    AcidConvention, IsocyanateIndex, NcoContent, OhNumber, PolyolInput, PuRecipe, QuantityInput,
};
use std::time::Instant;
use support::*;

const BEAD: &str = "BD-551.04";

fn r(text: &str) -> Rational {
    text.parse().expect("decimal")
}

fn el(symbol: &str) -> Element {
    Element::parse(symbol).unwrap()
}

/// The §31.5 coating with measured OH numbers and NCO content (illustrative values labelled so; ranges as a
/// measurement's stated interval), counting 0.06 g water.
fn measured_coating(water: Option<QuantityInput>) -> PuRecipe {
    let measured = |lo: &str, hi: &str, what: &str| {
        QuantityInput::measured(
            RationalInterval::new(r(lo), r(hi)).unwrap(),
            format!("illustrative titration record {what} (not a real lot)"),
        )
        .expect("a sourced measurement")
    };
    PuRecipe {
        polyols: vec![
            PolyolInput {
                name: "polyester_diol".into(),
                mass_g: r("70"),
                oh_number: OhNumber::new(measured("110", "114", "OH-1")).unwrap(),
            },
            PolyolInput {
                name: "triol".into(),
                mass_g: r("10"),
                oh_number: OhNumber::new(measured("326", "334", "OH-2")).unwrap(),
            },
        ],
        additional_active_h: Vec::new(),
        acids: Vec::new(),
        acid_convention: AcidConvention::ExcludeDeclared,
        water_g: water,
        nco_content: NcoContent::new(measured("21.6", "22.0", "NCO-1")).unwrap(),
        target_index: IsocyanateIndex::new(r("105")).unwrap(),
    }
}

pub fn index_definition() -> Definition {
    Definition::PuStoichiometry {
        recipe: Box::new(measured_coating(Some(QuantityInput::command(r("0.06"))))),
        quantity: PuQuantity::Index {
            isocyanate_mass_g: r("41.53"),
        },
    }
}

fn admit(admitter: &mut Admitter, key: &str, def: &Definition) -> fchem_admit::Admission {
    let claim = honest(key, def);
    admitter
        .admit_kver(&KVerRequest::new(&claim, def, admitter.policy()))
        .unwrap_or_else(|e| panic!("{key}: {e}"))
}

/// Unit: a K-VER molar-mass receipt names table version, hash and predicate; a labelled formula's receipt also names
/// the nuclide table, and its scope makes a consuming query state it.
#[test]
fn a_kver_molar_mass_receipt_names_table_version_hash_and_predicate() {
    let started = Instant::now();
    let pack = AtomicWeightTable::pinned().unwrap();
    let nuclides = NuclideMassTable::pinned().unwrap();
    let mut admitter = Admitter::new();
    let cases = [
        (
            "ordinary",
            Definition::MolarMass {
                formula: "C4H10O2".into(),
                unit: MolarMassUnit::GramPerMole,
            },
            false,
        ),
        (
            "labelled",
            Definition::MolarMass {
                formula: "C4H8[2]H2O2".into(),
                unit: MolarMassUnit::GramPerMole,
            },
            true,
        ),
        (
            "declared-modified-with-isotope-data",
            Definition::MaterialMolarMass {
                formula: "C4[1]H8[2]H2O2".into(),
                unit: MolarMassUnit::KilogramPerMole,
                declared: IsotopicDeclaration::modified([el("H")]),
            },
            true,
        ),
        (
            "declared-normal",
            Definition::MaterialMolarMass {
                formula: "C4H10O2".into(),
                unit: MolarMassUnit::GramPerMole,
                declared: IsotopicDeclaration::NormalTerrestrial,
            },
            false,
        ),
    ];
    let mut lines = Vec::new();
    for (case, def, labelled) in &cases {
        let admission = admit(&mut admitter, &format!("bd551.{case}"), def);
        let record = admitter.record(admission.handle().receipt()).unwrap();
        let p = record.proposition();
        let table = p.table.as_ref().expect("a molar mass names its table");
        assert_eq!(table.id, pack.edition(), "{case}");
        assert_eq!(table.digest, pack.digest().to_hex(), "{case}");
        let predicate = p.applicability.as_ref().expect("the predicate");
        assert_eq!(predicate, pack.predicate(), "{case}");
        assert_eq!(predicate.kind, Applicability::NormalTerrestrial);
        assert!(
            p.predicate.contains(pack.applicability()),
            "{case}: {}",
            p.predicate
        );
        assert_eq!(
            def.recompute().unwrap().semantics,
            Semantics::CertifiedEnclosure
        );
        let scope = admission.handle().scope().requires();
        assert_eq!(scope["table"], table.display(), "{case}");
        if *labelled {
            let n = p.nuclide_table.as_ref().expect("the nuclide table");
            assert_eq!(n.id, nuclides.edition());
            assert_eq!(n.digest, nuclides.digest().to_hex());
            assert!(
                p.predicate.starts_with("isotope-specified: ") && p.predicate.contains("[2]H x2"),
                "{case}: {}",
                p.predicate
            );
            assert_eq!(scope["nuclide_table"], n.display(), "{case}");
            // A query that does not state the nuclide table is outside the admitted scope.
            let claim = honest(&format!("bd551.{case}"), def);
            let partial = Query::new()
                .with("definition", &scope["definition"])
                .with("table", &scope["table"]);
            let refusal = admitter
                .resolve(admission.handle(), &claim, &partial)
                .unwrap_err();
            assert_eq!(
                refusal.code,
                RefusalCode::NoAdmission(NoAdmissionCause::OutOfScope),
                "{case}"
            );
            assert!(
                admitter
                    .resolve(
                        admission.handle(),
                        &claim,
                        &Query::matching(admission.handle().scope())
                    )
                    .is_ok()
            );
        } else {
            assert!(p.nuclide_table.is_none(), "{case}");
            assert!(!scope.contains_key("nuclide_table"), "{case}");
            assert_eq!(p.predicate, pack.applicability(), "{case}");
        }
        if let Definition::MaterialMolarMass { declared, .. } = def {
            assert!(
                p.inputs
                    .iter()
                    .any(|i| i.kind == "declaration" && i.value == declared.label()),
                "{case}: the declaration is an input claim: {:?}",
                p.inputs
            );
        }
        // Labels survive the receipt: the formula input claim re-parses to the same labelled formula.
        let formula = &p
            .inputs
            .iter()
            .find(|i| i.name == "formula")
            .unwrap()
            .source;
        let (Definition::MolarMass { formula: given, .. }
        | Definition::MaterialMolarMass { formula: given, .. }) = def
        else {
            unreachable!()
        };
        assert_eq!(
            fchem_formula::Formula::parse(formula).unwrap(),
            fchem_formula::Formula::parse(given).unwrap(),
            "{case}: labels survive the receipt's formula claim"
        );
        lines.push(
            Line::check(BEAD, format!("kver-receipt/{case}"), started)
                .input("definition", b3(def.id().as_bytes()))
                .colour("Verified")
                .policy(admitter.policy())
                .extra("table", json_str(&table.display()))
                .extra("predicate", json_str(&p.predicate))
                .extra(
                    "nuclide_table",
                    p.nuclide_table
                        .as_ref()
                        .map_or("null".to_owned(), |n| json_str(&n.display())),
                )
                .render(),
        );
    }
    emit("bd551_04_molar_mass_receipts.jsonl", &lines);
}

/// Unit: a K-VER index receipt lists its measured OH and NCO input claims with their own kind and source; an Unstated
/// input gives no claim (a typed refusal, nothing stored: weakest wins).
#[test]
fn a_kver_index_receipt_keeps_its_oh_nco_input_claims_and_an_unstated_input_gives_no_claim() {
    let started = Instant::now();
    let mut lines = Vec::new();

    // Unstated inputs first, on a fresh admitter: nothing may be stored.
    let mut admitter = Admitter::new();
    let unsourced =
        QuantityInput::measured(RationalInterval::new(r("110"), r("114")).unwrap(), "  ")
            .unwrap_err();
    assert_eq!(unsourced.code.as_str(), "FCHEM-CLM-UNSTATED-UNCERTAINTY");
    let no_water = Definition::PuStoichiometry {
        recipe: Box::new(measured_coating(None)),
        quantity: PuQuantity::Index {
            isocyanate_mass_g: r("41.53"),
        },
    };
    let claim = definitional("bd551.index.no-water", 105.0, 104.0, 106.0);
    let refusal = admitter
        .admit_kver(&KVerRequest::new(&claim, &no_water, admitter.policy()))
        .unwrap_err();
    assert_eq!(refusal.code.as_str(), "FCHEM-CLM-UNSTATED-UNCERTAINTY");
    lines.push(
        Line::check(BEAD, "kver-receipt/index-unstated-water", started)
            .input("definition", b3(no_water.id().as_bytes()))
            .refused(&refusal)
            .colour("Estimated")
            .policy(admitter.policy())
            .render(),
    );

    // The honest index: the first receipt this admitter ever stores (so the refusal stored none).
    let def = index_definition();
    let admission = admit(&mut admitter, "bd551.index", &def);
    let record = admitter.record(admission.handle().receipt()).unwrap();
    assert_eq!(
        record.sequence(),
        1,
        "the Unstated request stored a receipt"
    );
    let p = record.proposition();
    let table = p.table.as_ref().expect("PU-CONV-1");
    assert_eq!(table.id, "PU-CONV-1");
    for polyol in ["polyester_diol", "triol"] {
        let input = p
            .inputs
            .iter()
            .find(|i| i.name == format!("{polyol}.oh_number"))
            .unwrap_or_else(|| panic!("{polyol}'s OH number is an input claim: {:?}", p.inputs));
        assert_eq!(input.kind, "measurement", "{polyol}");
        assert!(
            input.source.contains("titration record"),
            "{polyol}: {input:?}"
        );
        assert!(
            input.value.contains('/') || input.value.contains('['),
            "{input:?}"
        );
    }
    let nco = p
        .inputs
        .iter()
        .find(|i| i.name.contains("nco"))
        .unwrap_or_else(|| panic!("the NCO content is an input claim: {:?}", p.inputs));
    assert_eq!(nco.kind, "measurement");
    assert!(
        p.inputs
            .iter()
            .any(|i| i.name == "isocyanate_dose" && i.kind == "command")
    );
    // Measured intervals make the index an interval: an enclosure, not an exact value (PD-483).
    let recomputed = def.recompute().unwrap();
    assert_eq!(recomputed.semantics, Semantics::CertifiedEnclosure);
    assert!(recomputed.exact.lo() < recomputed.exact.hi());
    lines.push(
        Line::check(BEAD, "kver-receipt/index-measured-inputs", started)
            .input("definition", b3(def.id().as_bytes()))
            .colour("Verified")
            .policy(admitter.policy())
            .extra("table", json_str(&table.display()))
            .extra("inputs_n", p.inputs.len().to_string())
            .extra("exact", json_str(&recomputed.exact.to_string()))
            .render(),
    );
    emit("bd551_04_index_receipts.jsonl", &lines);
}

/// Unit: the rendering helper prints every K-VER molar mass and index with table version, predicate and input claims,
/// and each rendering passes G-ID-92's receipt check.
#[test]
fn the_rendering_helper_conditions_every_kver_value() {
    let started = Instant::now();
    let mut admitter = Admitter::new();
    let defs = [
        (
            "molar-mass",
            Definition::MolarMass {
                formula: "C2H6O".into(),
                unit: MolarMassUnit::GramPerMole,
            },
        ),
        (
            "labelled-molar-mass",
            Definition::MolarMass {
                formula: "C2[2]H6O".into(),
                unit: MolarMassUnit::GramPerMole,
            },
        ),
        ("index", index_definition()),
    ];
    let mut lines = Vec::new();
    for (case, def) in &defs {
        let admission = admit(&mut admitter, &format!("bd551.render.{case}"), def);
        let record = admitter.record(admission.handle().receipt()).unwrap();
        let p = record.proposition();
        let text = render(record);
        assert!(text.starts_with("Verified ["), "{case}: {text}");
        assert!(text.contains(&conditional_clause(p)), "{case}");
        assert!(
            text.contains(&format!(
                "conditional on table {}",
                p.table.as_ref().unwrap().display()
            )),
            "{case}: {text}"
        );
        assert!(
            text.contains(&format!("; predicate {}", p.predicate)),
            "{case}"
        );
        for input in &p.inputs {
            assert!(
                text.contains(&input.name),
                "{case}: input {} missing",
                input.name
            );
        }
        if let Some(n) = &p.nuclide_table {
            assert!(
                text.contains(&format!("; nuclide table {}", n.display())),
                "{case}"
            );
        }
        assert_eq!(
            check_no_batch_value(Surface::Receipt, &text),
            Ok(()),
            "{case}: {text}"
        );
        lines.push(
            Line::check(BEAD, format!("kver-receipt/render/{case}"), started)
                .input("definition", b3(def.id().as_bytes()))
                .colour("Verified")
                .policy(admitter.policy())
                .extra("rendering", json_str(&text))
                .render(),
        );
    }
    emit("bd551_04_render.jsonl", &lines);
}

/// Property: over 1,000 seeded random formulas over the rowed elements (some with one isotope-labelled atom), each
/// admitted through K-VER, the receipt's table hash equals the loaded pack's, its predicate is the pack's, and a
/// labelled formula's receipt names the loaded nuclide table. A failing case prints its seed and the receipt.
#[test]
fn every_kver_receipt_names_the_loaded_pack_for_random_formulas() {
    let started = Instant::now();
    let master = master_seed(0x0551_0004);
    let mut rng = Rng::new(master);
    let pack = AtomicWeightTable::pinned().unwrap();
    let nuclides = NuclideMassTable::pinned().unwrap();
    let rowed: Vec<(Element, u16)> = nuclides
        .masses()
        .map(|m| (m.label.element, m.label.mass_number))
        .collect();
    let mut admitter = Admitter::new();
    const CASES: u64 = 1_000;
    let mut labelled_cases = 0u64;
    for case in 0..CASES {
        let mut formula = String::new();
        for symbol in ["C", "H", "N", "O"] {
            if rng.chance(75) {
                formula.push_str(&format!("{symbol}{}", 1 + rng.below(20)));
            }
        }
        if formula.is_empty() {
            formula.push_str("CH4");
        }
        if rng.chance(50) {
            let (e, a) = rowed[rng.index(rowed.len())];
            formula.push_str(&format!("[{a}]{e}"));
            labelled_cases += 1;
        }
        let def = Definition::MolarMass {
            formula: formula.clone(),
            unit: MolarMassUnit::GramPerMole,
        };
        let admission = admit(&mut admitter, &format!("bd551.prop.{case}"), &def);
        let record = admitter.record(admission.handle().receipt()).unwrap();
        let p = record.proposition();
        let fail = || format!("seed {master} case {case} {formula}: receipt {p:?}");
        let table = p.table.as_ref().unwrap_or_else(|| panic!("{}", fail()));
        assert_eq!(table.digest, pack.digest().to_hex(), "{}", fail());
        assert_eq!(table.id, pack.edition(), "{}", fail());
        assert_eq!(
            p.applicability.as_ref(),
            Some(pack.predicate()),
            "{}",
            fail()
        );
        let labelled = formula.contains('[');
        assert_eq!(p.nuclide_table.is_some(), labelled, "{}", fail());
        if let Some(n) = &p.nuclide_table {
            assert_eq!(n.digest, nuclides.digest().to_hex(), "{}", fail());
        }
    }
    emit(
        "bd551_04_property.jsonl",
        &[
            Line::check(BEAD, "kver-receipt/table-hash-property", started)
                .seed(master)
                .policy(admitter.policy())
                .extra("cases", CASES.to_string())
                .extra("labelled_cases", labelled_cases.to_string())
                .render(),
        ],
    );
}
