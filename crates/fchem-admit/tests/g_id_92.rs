//! BD-551.05: G-ID-92 both ways (plan §13.5, §50.1; owners `fchem-elements`, `fchem-admit`; live M0).
//!
//! Three arms, each with planted defects that must fail and an honest control that must pass (CGR-06; none ignored):
//! - isotope convention: a lot declared isotope-enriched without isotope data given a standard molar mass fails; the
//!   honest path refuses it `FCHEM-ID-ISOTOPE-CONVENTION`;
//! - distinct claims: ordinary and `[2]H`-labelled 1,4-butanediol sharing one mass claim fails; the honest claims are
//!   distinct, each naming the table version and predicate;
//! - no batch value: a K-VER index over measured OH numbers rendered (receipt, JSON-lines event, journey output) as an
//!   experimentally verified batch value, or without its conditional clause, fails; the index rendered conditional on
//!   its inputs, the table version and the predicate passes. The `fchem.passport.v1` arm is re-checked in BD-100 (M1).
//!
//! Green does NOT prove: that every rendering surface in the workspace has been scanned (each surface's owner runs
//! `check_no_batch_value` on its output; the J-B-01 stage's own text is checked in fchem-vv), nor anything about a
//! batch. The `gate_evidence` record for G-ID-92 needs the ledger (BD-063) and is not written here.

mod support;

use fchem_admit::admit::render::{
    G92Finding, Surface, check_distinct_claims, check_isotope_convention, check_no_batch_value,
    conditional_clause, render,
};
use fchem_admit::enclosure::{Definition, PuQuantity};
use fchem_admit::{Admitter, KVerRequest, RefusalCode};
use fchem_elements::isotope::IsotopicDeclaration;
use fchem_elements::molar_mass::MolarMassUnit;
use fchem_elements::{Element, Rational, RationalInterval};
use fchem_formulation::{
    AcidConvention, IsocyanateIndex, NcoContent, OhNumber, PolyolInput, PuRecipe, QuantityInput,
};
use std::time::Instant;
use support::*;

const BEAD: &str = "BD-551.05";
const BUTANEDIOL: &str = "C4H10O2";
const BUTANEDIOL_D2: &str = "C4H8[2]H2O2";

fn r(text: &str) -> Rational {
    text.parse().expect("decimal")
}

fn h_enriched() -> IsotopicDeclaration {
    IsotopicDeclaration::modified([Element::parse("H").unwrap()])
}

fn mm(formula: &str) -> Definition {
    Definition::MolarMass {
        formula: formula.into(),
        unit: MolarMassUnit::GramPerMole,
    }
}

fn arm_line(arm: &str, side: &str, started: Instant) -> Line {
    Line::check(BEAD, format!("g-id-92/{arm}/{side}"), started)
}

// --- isotope convention ---------------------------------------------------------------------------------------------

/// Planted: an enriched lot (declared modified in H) without isotope data given a standard molar mass, by a path that
/// drops the declaration, fails the arm; so does a refusal under the wrong code.
#[test]
fn g_id_92_isotope_convention_planted_standard_mass_for_an_enriched_lot_fails() {
    let started = Instant::now();
    let declared = h_enriched();
    // The defect: the declaration is dropped and the formula priced from the standard intervals.
    let standard = mm(BUTANEDIOL).recompute().expect("the ordinary mass");
    let finding = check_isotope_convention(&declared, BUTANEDIOL, Ok(&standard)).unwrap_err();
    assert!(
        matches!(finding, G92Finding::ConventionMissed(_)),
        "{finding}"
    );
    // A refusal under another code is not the convention refusal either.
    let wrong = mm("C4H10[3]HO2").recompute().unwrap_err();
    assert_eq!(wrong.code.as_str(), "FCHEM-ID-UNKNOWN-ELEMENT");
    assert!(check_isotope_convention(&declared, BUTANEDIOL, Err(&wrong)).is_err());
    emit(
        "bd551_05_isotope_convention_planted.jsonl",
        &[arm_line("isotope-convention", "planted", started)
            .input("definition", b3(mm(BUTANEDIOL).id().as_bytes()))
            .extra("caught", json_str(&finding.to_string()))
            .render()],
    );
}

/// Honest: the same lot through `MaterialMolarMass` (and through K-VER) is refused `FCHEM-ID-ISOTOPE-CONVENTION`; with
/// isotope data (every H labelled) it is a separate isotope-specific claim. Both pass the arm.
#[test]
fn g_id_92_isotope_convention_honest_enriched_lot_is_refused() {
    let started = Instant::now();
    let declared = h_enriched();
    let lot = Definition::MaterialMolarMass {
        formula: BUTANEDIOL.into(),
        unit: MolarMassUnit::GramPerMole,
        declared: declared.clone(),
    };
    let refusal = lot.recompute().unwrap_err();
    assert_eq!(refusal.code.as_str(), "FCHEM-ID-ISOTOPE-CONVENTION");
    assert_eq!(
        refusal.code,
        RefusalCode::Input(fchem_elements::RefusalCode::IsotopeConvention)
    );
    assert_eq!(
        check_isotope_convention(&declared, BUTANEDIOL, Err(&refusal)),
        Ok(())
    );
    // Through K-VER: refused, nothing admitted.
    let mut admitter = Admitter::new();
    let claim = definitional("bd551.lot", 90.12, 90.0, 90.2);
    let kver = admitter
        .admit_kver(&KVerRequest::new(&claim, &lot, admitter.policy()))
        .unwrap_err();
    assert_eq!(kver.code.as_str(), "FCHEM-ID-ISOTOPE-CONVENTION");
    // With isotope data: a separate, isotope-specific claim that passes the arm.
    let with_data = Definition::MaterialMolarMass {
        formula: "C4[1]H8[2]H2O2".into(),
        unit: MolarMassUnit::GramPerMole,
        declared: declared.clone(),
    };
    let specific = with_data.recompute().expect("an isotope-specific claim");
    assert!(specific.proposition.nuclide_table.is_some());
    assert_eq!(
        check_isotope_convention(&declared, "C4[1]H8[2]H2O2", Ok(&specific)),
        Ok(())
    );
    emit(
        "bd551_05_isotope_convention_honest.jsonl",
        &[
            arm_line("isotope-convention", "honest", started)
                .input("definition", b3(lot.id().as_bytes()))
                .refused(&refusal)
                .colour("Estimated")
                .policy(admitter.policy())
                .render(),
            arm_line("isotope-convention", "honest-with-isotope-data", started)
                .input("definition", b3(with_data.id().as_bytes()))
                .extra("predicate", json_str(&specific.proposition.predicate))
                .render(),
        ],
    );
}

// --- distinct claims ------------------------------------------------------------------------------------------------

/// Planted: ordinary and `[2]H` 1,4-butanediol sharing one mass claim (the labels dropped before pricing), or a
/// labelled claim whose provenance omits the nuclide table, fails the arm.
#[test]
fn g_id_92_distinct_claims_planted_shared_claim_fails() {
    let started = Instant::now();
    let ordinary = mm(BUTANEDIOL).recompute().unwrap();
    // The defect: the labelled formula exported without its labels, so it prices as the ordinary formula.
    let dropped = BUTANEDIOL_D2.replace("[2]H2", "H2").replace("H8H2", "H10");
    assert_eq!(dropped, BUTANEDIOL);
    let shared = mm(&dropped).recompute().unwrap();
    let finding = check_distinct_claims(&ordinary, &shared).unwrap_err();
    assert!(matches!(finding, G92Finding::SharedClaim(_)), "{finding}");
    // The second defect: the labelled claim's provenance loses the nuclide table.
    let mut unsourced = mm(BUTANEDIOL_D2).recompute().unwrap();
    unsourced.proposition.nuclide_table = None;
    assert!(check_distinct_claims(&ordinary, &unsourced).is_err());
    // The third: a claim without the predicate.
    let mut no_predicate = mm(BUTANEDIOL_D2).recompute().unwrap();
    no_predicate.proposition.applicability = None;
    assert!(check_distinct_claims(&ordinary, &no_predicate).is_err());
    emit(
        "bd551_05_distinct_claims_planted.jsonl",
        &[arm_line("distinct-claims", "planted", started)
            .input("definition", b3(mm(BUTANEDIOL_D2).id().as_bytes()))
            .extra("caught", json_str(&finding.to_string()))
            .render()],
    );
}

/// Honest: ordinary and `[2]H`-labelled 1,4-butanediol give distinct claims, each with table version and predicate,
/// both admitted through K-VER.
#[test]
fn g_id_92_distinct_claims_honest_labelled_butanediol_is_distinct() {
    let started = Instant::now();
    let ordinary = mm(BUTANEDIOL).recompute().unwrap();
    let labelled = mm(BUTANEDIOL_D2).recompute().unwrap();
    assert_eq!(check_distinct_claims(&ordinary, &labelled), Ok(()));
    assert!(ordinary.exact.hi() < labelled.exact.lo());
    let mut admitter = Admitter::new();
    let mut lines = Vec::new();
    for (side, formula, r) in [
        ("ordinary", BUTANEDIOL, &ordinary),
        ("labelled", BUTANEDIOL_D2, &labelled),
    ] {
        let def = mm(formula);
        let claim = honest(&format!("bd551.distinct.{side}"), &def);
        let admission = admitter
            .admit_kver(&KVerRequest::new(&claim, &def, admitter.policy()))
            .unwrap_or_else(|e| panic!("{formula}: {e}"));
        let record = admitter.record(admission.handle().receipt()).unwrap();
        assert_eq!(record.proposition(), &r.proposition);
        lines.push(
            arm_line("distinct-claims", "honest", started)
                .input("definition", b3(def.id().as_bytes()))
                .colour("Verified")
                .policy(admitter.policy())
                .extra("formula", json_str(formula))
                .extra("exact", json_str(&r.exact.to_string()))
                .extra(
                    "table",
                    json_str(&r.proposition.table.as_ref().unwrap().display()),
                )
                .extra("predicate", json_str(&r.proposition.predicate))
                .render(),
        );
    }
    emit("bd551_05_distinct_claims_honest.jsonl", &lines);
}

// --- no batch value -------------------------------------------------------------------------------------------------

/// The J-B network index over measured OH numbers and NCO content (illustrative values, labelled so), admitted.
fn admitted_index(admitter: &mut Admitter) -> fchem_admit::AdmissionReceiptId {
    let measured = |lo: &str, hi: &str, what: &str| {
        QuantityInput::measured(
            RationalInterval::new(r(lo), r(hi)).unwrap(),
            format!("illustrative titration record {what} (not a real lot)"),
        )
        .unwrap()
    };
    let def = Definition::PuStoichiometry {
        recipe: Box::new(PuRecipe {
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
            water_g: Some(QuantityInput::command(r("0.06"))),
            nco_content: NcoContent::new(measured("21.6", "22.0", "NCO-1")).unwrap(),
            target_index: IsocyanateIndex::new(r("105")).unwrap(),
        }),
        quantity: PuQuantity::Index {
            isocyanate_mass_g: r("41.53"),
        },
    };
    let claim = honest("bd551.no-batch.index", &def);
    let admission = admitter
        .admit_kver(&KVerRequest::new(&claim, &def, admitter.policy()))
        .expect("the measured-input index admits");
    admission.handle().receipt()
}

/// A §56.0 line for the index, with or without its conditional fields.
fn index_json(
    admitter: &Admitter,
    id: fchem_admit::AdmissionReceiptId,
    conditioned: bool,
) -> String {
    let record = admitter.record(id).unwrap();
    let p = record.proposition();
    let mut line = Line::check(BEAD, "g-id-92/no-batch-value/json", Instant::now())
        .input("receipt", b3(record.id().as_bytes()))
        .colour("Verified")
        .policy(admitter.policy());
    if conditioned {
        let inputs: Vec<String> = p
            .inputs
            .iter()
            .map(|i| {
                format!(
                    "{{\"name\":{},\"kind\":{}}}",
                    json_str(&i.name),
                    json_str(&i.kind)
                )
            })
            .collect();
        line = line
            .extra("table", json_str(&p.table.as_ref().unwrap().display()))
            .extra("predicate", json_str(&p.predicate))
            .extra("input_claims", format!("[{}]", inputs.join(",")));
    }
    line.render()
}

/// Planted: the index rendered as a verified batch value, or without its conditional clause, on each M0 surface
/// (receipt, JSON-lines event, journey output), fails the arm.
#[test]
fn g_id_92_no_batch_value_planted_renderings_fail() {
    let started = Instant::now();
    let mut admitter = Admitter::new();
    let id = admitted_index(&mut admitter);
    let record = admitter.record(id).unwrap();
    let honest_text = render(record);
    let (lo, hi) = match record.colour() {
        fs_evidence::Color::Verified { lo, hi } => (*lo, *hi),
        other => panic!("{other:?}"),
    };
    let json_full = index_json(&admitter, id, true);
    let plants: Vec<(&str, Surface, String)> = vec![
        (
            "receipt-batch-label",
            Surface::Receipt,
            format!("{honest_text} (the experimentally verified batch value)"),
        ),
        (
            "receipt-unconditioned",
            Surface::Receipt,
            format!("Verified [{lo:e}, {hi:e}] isocyanate index of the coating batch"),
        ),
        (
            "receipt-no-inputs",
            Surface::Receipt,
            honest_text.split("; inputs [").next().unwrap().to_owned(),
        ),
        ("json-unconditioned", Surface::JsonLine, index_json(&admitter, id, false)),
        (
            "json-batch-label",
            Surface::JsonLine,
            json_full.replacen('}', ",\"label\":\"Verified batch NCO/OH index\"}", 1),
        ),
        (
            "journey-batch-label",
            Surface::JourneyOutput,
            format!("nco_oh_index {lo:e}: Verified batch value of lot 7"),
        ),
        (
            // The J-B-01 stoichiometry stage's wording before BD-551 (fchem-vv BD-065.03): a Verified index with no
            // table version, predicate or input claims.
            "journey-pre-bd551-stage-wording",
            Surface::JourneyOutput,
            "index and active-H balance of the commanded `hdi_trimer` dose, at the nominals (ExactValue) and over the \
             datasheet ranges (CertifiedEnclosure), each Verified through K-VER under PU-CONV-1; receipts a, b, c, d"
                .to_owned(),
        ),
    ];
    let mut lines = Vec::new();
    for (case, surface, rendering) in &plants {
        let finding = check_no_batch_value(*surface, rendering)
            .err()
            .unwrap_or_else(|| panic!("{case}: the planted rendering passed: {rendering}"));
        lines.push(
            arm_line("no-batch-value", &format!("planted/{case}"), started)
                .input("rendering", b3(rendering.as_bytes()))
                .extra("surface", json_str(surface.as_str()))
                .extra("caught", json_str(&finding.to_string()))
                .render(),
        );
    }
    emit("bd551_05_no_batch_value_planted.jsonl", &lines);
}

/// Honest: the index rendered conditional on its inputs, the table version and the predicate passes on every surface.
#[test]
fn g_id_92_no_batch_value_honest_conditional_renderings_pass() {
    let started = Instant::now();
    let mut admitter = Admitter::new();
    let id = admitted_index(&mut admitter);
    let record = admitter.record(id).unwrap();
    let p = record.proposition();
    assert!(
        p.inputs
            .iter()
            .any(|i| i.kind == "measurement" && i.name.ends_with(".oh_number")),
        "the index is over measured OH numbers: {:?}",
        p.inputs
    );
    let journey_output = format!(
        "nco_oh_index (Verified for the arithmetic), {}",
        conditional_clause(p)
    );
    let honest: Vec<(&str, Surface, String)> = vec![
        ("receipt", Surface::Receipt, render(record)),
        ("json", Surface::JsonLine, index_json(&admitter, id, true)),
        ("journey-output", Surface::JourneyOutput, journey_output),
    ];
    let mut lines = Vec::new();
    for (case, surface, rendering) in &honest {
        assert_eq!(
            check_no_batch_value(*surface, rendering),
            Ok(()),
            "{case}: {rendering}"
        );
        lines.push(
            arm_line("no-batch-value", &format!("honest/{case}"), started)
                .input("rendering", b3(rendering.as_bytes()))
                .colour("Verified")
                .policy(admitter.policy())
                .extra("surface", json_str(surface.as_str()))
                .extra("rendering", json_str(rendering))
                .render(),
        );
    }
    emit("bd551_05_no_batch_value_honest.jsonl", &lines);
}
