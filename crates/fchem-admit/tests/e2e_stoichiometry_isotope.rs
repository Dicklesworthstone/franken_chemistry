//! BD-551.06: e2e check `J0-network` (J-B-01) / stoichiometry prints the table version and predicate for the K-VER
//! index and the molar masses, as §56.0 JSON lines (G-ID-92).
//!
//! The index comes from BD-050.08's shared fixture `data/journeys/j-b-01-network/fixtures/kver_stoichiometry.toml`
//! (nominal and datasheet-range variants); the molar masses from this bead's fixture `tests/fixtures/
//! j_b_01_molar_masses.toml` (the journey's triol and HDI trimer stand-ins, and the G-ID-92 butanediol pair). Each
//! molar mass gives two lines: the `fchem-elements` claim (`isotope::molar_mass_claim`; no colour before admission)
//! and the `fchem-admit` K-VER admission (colour `Verified`); each index gives one `fchem-admit` line. Every line names
//! the table version, the predicate and the input claims, and passes G-ID-92's JSON-line check.
//!
//! Green proves: every quantity is admitted `Verified` through K-VER with a receipt naming table version (and
//! nuclide table for the labelled one), predicate and inputs; every printed line carries them and the pack hash among
//! its inputs; a line stripped of its table is caught; a rerun gives identical lines apart from `ts`, `run` and
//! `elapsed_ms`. Green does NOT prove: BD-065's stage itself (fchem-vv runs it), that the fixture structures are the
//! journey's real ingredients (they are stand-ins), or any batch value: each is exact only given its stated inputs.

mod support;

use fchem_admit::admit::render::{Surface, check_no_batch_value, conditional_clause};
use fchem_admit::enclosure::{Definition, PuQuantity};
use fchem_admit::{Admitter, KVerRequest};
use fchem_elements::isotope::{AtomKey, IsotopicDeclaration, LabelledCounts, molar_mass_claim};
use fchem_elements::molar_mass::MolarMassUnit;
use fchem_elements::nuclide::{NUCLIDE_PACK_TEXT, NuclideMassTable};
use fchem_elements::table::{AtomicWeightTable, PACK_TEXT};
use fchem_elements::{Element, Rational, RationalInterval};
use fchem_formulation::{
    AcidConvention, IsocyanateIndex, NcoContent, OhNumber, PolyolInput, PuRecipe, QuantityInput,
};
use std::collections::BTreeMap;
use std::time::Instant;
use support::*;

const BEAD: &str = "BD-551.06";
const INDEX_FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/journeys/j-b-01-network/fixtures/kver_stoichiometry.toml"
);
const MASS_FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/j_b_01_molar_masses.toml"
);

/// The fixtures' flat TOML subset: `[a.b]` headers and `key = "s" | true | false | ["lo", "hi"]` lines.
fn parse(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut section = String::new();
    for raw in text.lines() {
        let line = raw.split(" #").next().unwrap_or("").trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(header) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = format!("{header}.");
            continue;
        }
        let (k, v) = line
            .split_once('=')
            .unwrap_or_else(|| panic!("fixture line {raw:?}"));
        out.insert(
            format!("{section}{}", k.trim()),
            v.trim().trim_matches('"').to_owned(),
        );
    }
    out
}

fn r(text: &str) -> Rational {
    text.trim()
        .trim_matches('"')
        .parse()
        .unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn get<'a>(map: &'a BTreeMap<String, String>, key: &str) -> &'a str {
    map.get(key)
        .unwrap_or_else(|| panic!("fixture lacks {key}"))
}

/// The input for `base` at its nominal (a point) or over its `["lo", "hi"]` range, as a datasheet specification.
fn spec(map: &BTreeMap<String, String>, base: &str, range: bool) -> QuantityInput {
    let bounds = if range {
        let raw = get(map, &format!("{base}_range"));
        let inner = raw.trim_start_matches('[').trim_end_matches(']');
        let (lo, hi) = inner.split_once(',').expect("a two-element range");
        RationalInterval::new(r(lo), r(hi)).expect("ordered range")
    } else {
        RationalInterval::point(r(get(map, &format!("{base}_nominal"))))
    };
    QuantityInput::specified(bounds, format!("J-B-01 fixture {base}")).unwrap()
}

fn recipe(map: &BTreeMap<String, String>, range: bool) -> PuRecipe {
    let polyol = |id: &str| PolyolInput {
        name: id.to_owned(),
        mass_g: r(get(map, &format!("polyol.{id}.mass_g"))),
        oh_number: OhNumber::new(spec(map, &format!("polyol.{id}.oh_number"), range)).unwrap(),
    };
    assert_eq!(get(map, "count_water"), "true", "the fixture counts water");
    PuRecipe {
        polyols: vec![
            polyol("illustrative-ester-diol"),
            polyol("illustrative-triol"),
        ],
        additional_active_h: Vec::new(),
        acids: Vec::new(),
        acid_convention: AcidConvention::ExcludeDeclared,
        water_g: Some(QuantityInput::command(r(get(map, "water_g")))),
        nco_content: NcoContent::new(spec(
            map,
            "isocyanate.illustrative-hdi-trimer.nco_pct",
            range,
        ))
        .unwrap(),
        target_index: IsocyanateIndex::new(r(get(map, "target_index"))).unwrap(),
    }
}

fn declared(text: &str) -> IsotopicDeclaration {
    match text {
        "Undeclared" => IsotopicDeclaration::Undeclared,
        "NormalTerrestrial" => IsotopicDeclaration::NormalTerrestrial,
        other => {
            let list = other
                .strip_prefix("Modified:")
                .unwrap_or_else(|| panic!("declared {other:?}"));
            IsotopicDeclaration::modified(list.split(',').map(|s| Element::parse(s).unwrap()))
        }
    }
}

fn inputs_json(inputs: &[fchem_admit::enclosure::InputClaim]) -> String {
    let items: Vec<String> = inputs
        .iter()
        .map(|i| {
            format!(
                "{{\"name\":{},\"kind\":{},\"source\":{},\"value\":{}}}",
                json_str(&i.name),
                json_str(&i.kind),
                json_str(&i.source),
                json_str(&i.value)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

/// `"crate":"fchem-admit"` in a support line becomes the crate whose public operation produced it.
fn produced_by(line: String, krate: &str) -> String {
    line.replacen(
        "\"crate\":\"fchem-admit\"",
        &format!("\"crate\":{}", json_str(krate)),
        1,
    )
}

fn strip(line: &str) -> String {
    let mut v = line.to_owned();
    for key in ["\"ts\":", "\"run\":", "\"elapsed_ms\":"] {
        let at = v.find(key).expect("field");
        let end = v[at..].find(',').map_or(v.len(), |e| at + e);
        v.replace_range(at..end, key);
    }
    v
}

/// One run over both fixtures: (stable lines, full lines).
fn run_once(index_text: &str, mass_text: &str) -> (Vec<String>, Vec<String>) {
    let started = Instant::now();
    let pack = AtomicWeightTable::pinned().unwrap();
    let nuclides = NuclideMassTable::pinned().unwrap();
    let index_map = parse(index_text);
    let mass_map = parse(mass_text);
    for (map, owner) in [(&index_map, "BD-050.08"), (&mass_map, BEAD)] {
        assert_eq!(get(map, "journey_id"), "J-B-01");
        assert_eq!(get(map, "stage"), "stoichiometry");
        assert_eq!(get(map, "owner_bead"), owner);
    }
    let mut admitter = Admitter::new();
    let mut full = Vec::new();
    let journey_line = |stage_started: Instant| {
        let mut line = Line::check(BEAD, "stoichiometry", stage_started);
        line.journey = Some("J-B-01");
        line.outcome = "Evaluated";
        line.budget = J_B_01;
        line
    };

    // Molar masses: the fchem-elements claim, then the fchem-admit K-VER admission.
    let ingredients: Vec<String> = mass_map
        .keys()
        .filter_map(|k| {
            k.strip_prefix("molar_mass.")?
                .strip_suffix(".formula")
                .map(str::to_owned)
        })
        .collect();
    assert_eq!(ingredients.len(), 4, "{ingredients:?}");
    for ingredient in &ingredients {
        let formula = get(&mass_map, &format!("molar_mass.{ingredient}.formula"));
        let declaration = declared(get(&mass_map, &format!("molar_mass.{ingredient}.declared")));
        let parsed = fchem_formula::Formula::parse(formula).unwrap();
        let counts: LabelledCounts = parsed
            .atoms()
            .iter()
            .map(|(a, n)| {
                (
                    AtomKey {
                        element: a.element,
                        mass_number: a.isotope,
                    },
                    *n,
                )
            })
            .collect();
        let claim = molar_mass_claim(
            pack,
            nuclides,
            &counts,
            &declaration,
            MolarMassUnit::GramPerMole,
        )
        .unwrap_or_else(|e| panic!("molar mass {ingredient} {formula}: {e}"));
        let labelled = claim.is_isotope_specific();
        let mut elements_line = journey_line(started)
            .input("pack", b3(PACK_TEXT.as_bytes()))
            .input("fixture", b3(mass_text.as_bytes()))
            .extra("quantity", json_str(&format!("molar_mass/{ingredient}")))
            .extra("formula", json_str(formula))
            .extra(
                "exact_g_per_mol",
                json_str(&claim.enclosure.exact().to_string()),
            )
            .extra("table", json_str(&claim.pack.table.display()))
            .extra("predicate", json_str(claim.pack.predicate.kind.as_str()))
            .extra(
                "predicate_source",
                json_str(&claim.pack.predicate.provenance.source_id),
            )
            .extra("conditions", json_str(&claim.conditions()));
        if labelled {
            elements_line = elements_line.input("nuclides", b3(NUCLIDE_PACK_TEXT.as_bytes()));
        }
        full.push(produced_by(elements_line.render(), "fchem-elements"));

        let def = Definition::MaterialMolarMass {
            formula: formula.to_owned(),
            unit: MolarMassUnit::GramPerMole,
            declared: declaration,
        };
        let recomputed = def.recompute().unwrap();
        assert_eq!(
            recomputed.exact,
            claim.enclosure.exact(),
            "{ingredient}: K-VER recomputes the claim"
        );
        let honest_claim = honest(&format!("j-b-01.molar-mass.{ingredient}"), &def);
        let admission = admitter
            .admit_kver(&KVerRequest::new(&honest_claim, &def, admitter.policy()))
            .unwrap_or_else(|e| panic!("molar mass {ingredient}: {e}"));
        let record = admitter.record(admission.handle().receipt()).unwrap();
        let p = record.proposition();
        let table = p
            .table
            .as_ref()
            .unwrap_or_else(|| panic!("{ingredient}: receipt lacks a table version"));
        assert_eq!(table.digest, pack.digest().to_hex());
        assert_eq!(p.applicability.as_ref(), Some(pack.predicate()));
        assert_eq!(p.nuclide_table.is_some(), labelled, "{ingredient}");
        let mut admit_line = journey_line(started)
            .input("pack", b3(PACK_TEXT.as_bytes()))
            .input("fixture", b3(mass_text.as_bytes()))
            .input("definition", b3(def.id().as_bytes()))
            .colour("Verified")
            .policy(admitter.policy())
            .extra("quantity", json_str(&format!("molar_mass/{ingredient}")))
            .extra(
                "enclosure",
                format!("[{:e},{:e}]", recomputed.lo, recomputed.hi),
            )
            .extra("receipt", json_str(&record.id().display()))
            .extra("table", json_str(&table.display()))
            .extra("predicate", json_str(&p.predicate))
            .extra("conditional", json_str(&conditional_clause(p)))
            .extra("input_claims", inputs_json(&p.inputs));
        if let Some(n) = &p.nuclide_table {
            admit_line = admit_line
                .input("nuclides", b3(NUCLIDE_PACK_TEXT.as_bytes()))
                .extra("nuclide_table", json_str(&n.display()));
        }
        full.push(admit_line.render());
    }

    // The K-VER index at the nominals and over the datasheet ranges, for the §31.5 dose counting water.
    for range in [false, true] {
        let variant = if range { "range" } else { "nominal" };
        let def = Definition::PuStoichiometry {
            recipe: Box::new(recipe(&index_map, range)),
            quantity: PuQuantity::Index {
                isocyanate_mass_g: r(get(&index_map, "dose_counting_water_g")),
            },
        };
        let recomputed = def.recompute().unwrap();
        let claim = honest(&format!("j-b-01.nco-oh-index.{variant}"), &def);
        let admission = admitter
            .admit_kver(&KVerRequest::new(&claim, &def, admitter.policy()))
            .unwrap_or_else(|e| panic!("index {variant}: {e}"));
        let record = admitter.record(admission.handle().receipt()).unwrap();
        let p = record.proposition();
        let table = p
            .table
            .as_ref()
            .unwrap_or_else(|| panic!("index {variant}: receipt lacks a table version"));
        assert_eq!(table.id, "PU-CONV-1");
        assert!(
            !p.predicate.is_empty() && !p.inputs.is_empty(),
            "index {variant}: {p:?}"
        );
        full.push(
            journey_line(started)
                .input("fixture", b3(index_text.as_bytes()))
                .input("pack", b3(PACK_TEXT.as_bytes()))
                .input("definition", b3(def.id().as_bytes()))
                .colour("Verified")
                .policy(admitter.policy())
                .extra("quantity", json_str(&format!("nco_oh_index/{variant}")))
                .extra("exact", json_str(&recomputed.exact.to_string()))
                .extra(
                    "enclosure",
                    format!("[{:e},{:e}]", recomputed.lo, recomputed.hi),
                )
                .extra("receipt", json_str(&record.id().display()))
                .extra("table", json_str(&table.display()))
                .extra("predicate", json_str(&p.predicate))
                .extra("conditional", json_str(&conditional_clause(p)))
                .extra("input_claims", inputs_json(&p.inputs))
                .render(),
        );
    }

    // Every printed line names table version, predicate and inputs (pack hash among them) and passes G-ID-92.
    for line in &full {
        for field in ["\"table\":\"", "\"predicate\":\"", "\"pack\":\"b3:"] {
            assert!(
                line.contains(field),
                "a printed quantity lacks {field}: {line}"
            );
        }
        assert_eq!(
            check_no_batch_value(Surface::JsonLine, line),
            Ok(()),
            "{line}"
        );
        assert!(
            line.contains("\"journey\":\"J-B-01\"") && line.contains("\"stage\":\"stoichiometry\"")
        );
        assert!(line.contains("\"grants\":[]"));
    }
    // Planted: a Verified line without its table is caught.
    let admitted = full
        .iter()
        .find(|l| l.contains("\"colour\":\"Verified\""))
        .unwrap();
    let at = admitted.find(",\"table\":").unwrap();
    let end = admitted[at + 1..]
        .find(",\"")
        .map_or(admitted.len(), |e| at + 1 + e);
    let stripped = format!("{}{}", &admitted[..at], &admitted[end..]);
    assert!(
        check_no_batch_value(Surface::JsonLine, &stripped).is_err(),
        "{stripped}"
    );

    (full.iter().map(|l| strip(l)).collect(), full)
}

#[test]
fn j0_network_stoichiometry_prints_table_version_and_predicate_for_every_kver_value() {
    let index_text = std::fs::read_to_string(INDEX_FIXTURE).expect("BD-050.08's fixture");
    let mass_text = std::fs::read_to_string(MASS_FIXTURE).expect("BD-551.06's fixture");
    let (first, lines) = run_once(&index_text, &mass_text);
    let (second, _) = run_once(&index_text, &mass_text);
    assert_eq!(
        first, second,
        "a rerun changed a record beyond ts, run and elapsed_ms"
    );
    assert_eq!(lines.len(), 4 * 2 + 2);
    let elements = lines
        .iter()
        .filter(|l| l.contains("\"crate\":\"fchem-elements\""))
        .count();
    assert_eq!(elements, 4, "one fchem-elements line per molar mass");
    emit("bd551_06_e2e_stoichiometry_isotope.jsonl", &lines);
}
