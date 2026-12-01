//! BD-050.08: e2e check `J0-network`/stoichiometry. The J-B network's equivalent balance and exact index are admitted
//! `Verified` through K-VER from the bead-owned fixture, with complete receipts, as §56.0 journey lines.
//!
//! Green proves: from `data/journeys/j-b-01-network/fixtures/kver_stoichiometry.toml`, the active-hydrogen
//! equivalent balance, the required NCO equivalents, the B-side mass at index 105 and the index for the §31.5 doses
//! are admitted `Verified` for both the nominal and the datasheet-range inputs; the nominal values reproduce §31.5
//! (41.53 g; index 105 counting water, 101.6 ignoring it); every interval brackets its nominal; every receipt names a
//! table version, a predicate and input claims; a rerun gives identical lines apart from `ts`, `run` and
//! `elapsed_ms`. Green does NOT prove the stage itself (BD-065 owns `fchem-formulation`'s stoichiometry stage and
//! reruns this fixture), nor that any value is an experimentally verified batch property: each is exact only given
//! its stated inputs, which keep their own kind and source (G-ID-92, BD-551).

mod support;

use fchem_admit::enclosure::{Definition, PuQuantity};
use fchem_admit::{Admitter, KVerRequest};
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::{
    AcidConvention, IsocyanateIndex, NcoContent, OhNumber, PolyolInput, PuRecipe, QuantityInput,
};
use fs_evidence::Color;
use std::collections::BTreeMap;
use std::time::Instant;
use support::*;

const BEAD: &str = "BD-050.08";
const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/journeys/j-b-01-network/fixtures/kver_stoichiometry.toml"
);

#[derive(Debug)]
enum Value {
    Str(String),
    Pair(String, String),
    Bool(bool),
}

/// The fixture's flat TOML subset: `[a.b]` headers and `key = "s" | true | false | ["lo", "hi"]` lines.
fn parse(text: &str) -> BTreeMap<String, Value> {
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
        let v = v.trim();
        let unquote = |s: &str| s.trim().trim_matches('"').to_owned();
        let value = if let Some(list) = v.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let (lo, hi) = list.split_once(',').expect("a two-element range");
            Value::Pair(unquote(lo), unquote(hi))
        } else if v == "true" || v == "false" {
            Value::Bool(v == "true")
        } else {
            Value::Str(unquote(v))
        };
        out.insert(format!("{section}{}", k.trim()), value);
    }
    out
}

fn r(text: &str) -> Rational {
    text.parse().unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn get<'a>(map: &'a BTreeMap<String, Value>, key: &str) -> &'a Value {
    map.get(key)
        .unwrap_or_else(|| panic!("fixture lacks {key}"))
}

fn s(map: &BTreeMap<String, Value>, key: &str) -> Rational {
    match get(map, key) {
        Value::Str(v) => r(v),
        other => panic!("{key}: {other:?}"),
    }
}

/// The input for `key` in the nominal (point) or range variant, as a datasheet specification.
fn spec(map: &BTreeMap<String, Value>, base: &str, range: bool) -> QuantityInput {
    let bounds = if range {
        match get(map, &format!("{base}_range")) {
            Value::Pair(lo, hi) => RationalInterval::new(r(lo), r(hi)).expect("ordered range"),
            other => panic!("{base}_range: {other:?}"),
        }
    } else {
        RationalInterval::point(s(map, &format!("{base}_nominal")))
    };
    QuantityInput::specified(bounds, format!("J-B-01 fixture {base}"))
        .unwrap_or_else(|e| panic!("{base}: {e}"))
}

fn recipe(map: &BTreeMap<String, Value>, range: bool) -> PuRecipe {
    let polyol = |id: &str| PolyolInput {
        name: id.to_owned(),
        mass_g: s(map, &format!("polyol.{id}.mass_g")),
        oh_number: OhNumber::new(spec(map, &format!("polyol.{id}.oh_number"), range))
            .expect("OH number"),
    };
    assert!(
        matches!(get(map, "count_water"), Value::Bool(true)),
        "the fixture counts water"
    );
    PuRecipe {
        polyols: vec![
            polyol("illustrative-ester-diol"),
            polyol("illustrative-triol"),
        ],
        additional_active_h: Vec::new(),
        acids: Vec::new(),
        acid_convention: AcidConvention::ExcludeDeclared,
        water_g: Some(QuantityInput::command(s(map, "water_g"))),
        nco_content: NcoContent::new(spec(
            map,
            "isocyanate.illustrative-hdi-trimer.nco_pct",
            range,
        ))
        .expect("NCO"),
        target_index: IsocyanateIndex::new(s(map, "target_index")).expect("index"),
    }
}

fn f(x: Rational) -> f64 {
    x.numerator() as f64 / x.denominator() as f64
}

/// One run over the fixture: the journey lines with `ts`, `run` and `elapsed_ms` stripped, and the full lines.
fn run_once(text: &str) -> (Vec<String>, Vec<String>) {
    let started = Instant::now();
    let map = parse(text);
    for (k, v) in [
        ("journey_id", "J-B-01"),
        ("stage", "stoichiometry"),
        ("owner_bead", BEAD),
        ("conversions", "PU-CONV-1"),
    ] {
        assert!(
            matches!(get(&map, k), Value::Str(x) if x == v),
            "fixture {k}"
        );
    }
    let mut admitter = Admitter::new();
    let quantities = [
        ("exact_equivalents_balance", PuQuantity::ActiveHEquivalents),
        (
            "required_nco_equivalents",
            PuQuantity::RequiredNcoEquivalents,
        ),
        ("isocyanate_mass_g", PuQuantity::IsocyanateMass),
        (
            "nco_oh_index/counting-water",
            PuQuantity::Index {
                isocyanate_mass_g: s(&map, "dose_counting_water_g"),
            },
        ),
        (
            "nco_oh_index/ignoring-water",
            PuQuantity::Index {
                isocyanate_mass_g: s(&map, "dose_ignoring_water_g"),
            },
        ),
    ];
    let mut nominal: BTreeMap<&str, RationalInterval> = BTreeMap::new();
    let (mut full, mut stable) = (Vec::new(), Vec::new());
    for range in [false, true] {
        let variant = if range { "range" } else { "nominal" };
        for (name, quantity) in quantities {
            let def = Definition::PuStoichiometry {
                recipe: Box::new(recipe(&map, range)),
                quantity,
            };
            let recomputed = def
                .recompute()
                .unwrap_or_else(|e| panic!("{variant} {name}: {e}"));
            let claim = honest(
                &format!("j-b-01.{}", name.replace('/', ".").replace('_', "-")),
                &def,
            );
            let request = KVerRequest {
                claim: &claim,
                definition: &def,
                policy: admitter.policy(),
                proposed: None,
            };
            let admission = admitter.admit_kver(&request).unwrap_or_else(|e| {
                panic!("{variant} {name}: inputs {def:?}, recomputed {recomputed:?}: {e}")
            });
            assert_eq!(
                admission.colour().admitted_color(),
                &Color::Verified {
                    lo: recomputed.lo,
                    hi: recomputed.hi
                },
                "{variant} {name}: admitted with a colour other than Verified"
            );
            let record = admitter
                .record(admission.handle().receipt())
                .expect("receipt");
            let p = record.proposition();
            let table = p
                .table
                .as_ref()
                .unwrap_or_else(|| panic!("{variant} {name}: receipt lacks a table version"));
            assert_eq!(table.id, "PU-CONV-1");
            assert!(
                !p.predicate.is_empty(),
                "{variant} {name}: receipt lacks a predicate"
            );
            assert!(
                !p.inputs.is_empty(),
                "{variant} {name}: receipt lacks input claims"
            );
            assert!(
                p.inputs.iter().any(|i| i.kind == "specification"),
                "inputs keep their kind: {:?}",
                p.inputs
            );
            if range {
                let point = nominal[name];
                assert!(
                    recomputed.exact.lo() <= point.lo() && point.hi() <= recomputed.exact.hi(),
                    "{name}: the datasheet interval {} does not bracket the nominal {point}",
                    recomputed.exact
                );
            } else {
                nominal.insert(name, recomputed.exact);
            }
            let inputs_json: Vec<String> = p
                .inputs
                .iter()
                .map(|i| {
                    format!(
                        "{{\"name\":{},\"kind\":{},\"value\":{}}}",
                        json_str(&i.name),
                        json_str(&i.kind),
                        json_str(&i.value)
                    )
                })
                .collect();
            let mut line = Line::check(BEAD, "stoichiometry", started);
            line.journey = Some("J-B-01");
            line.outcome = "Evaluated";
            line.budget = J_B_01;
            let line = line
                .input("fixture", b3(text.as_bytes()))
                .input("definition", b3(def.id().as_bytes()))
                .colour("Verified")
                .policy(admitter.policy())
                .extra("quantity", json_str(name))
                .extra("variant", json_str(variant))
                .extra("exact", json_str(&recomputed.exact.to_string()))
                .extra(
                    "enclosure",
                    format!("[{:e},{:e}]", recomputed.lo, recomputed.hi),
                )
                .extra("receipt", json_str(&record.id().display()))
                .extra("table", json_str(&table.display()))
                .extra("predicate", json_str(&p.predicate))
                .extra("input_claims", format!("[{}]", inputs_json.join(",")))
                .render();
            let strip = |l: &str| {
                let mut v = l.to_owned();
                for key in ["\"ts\":", "\"run\":", "\"elapsed_ms\":"] {
                    let at = v.find(key).expect("field");
                    let end = v[at..].find(',').map_or(v.len(), |e| at + e);
                    v.replace_range(at..end, key);
                }
                v
            };
            stable.push(strip(&line));
            full.push(line);
        }
    }
    // §31.5 nominal reproduction (exact rationals; the table's printed values are rounded).
    let mass = nominal["isocyanate_mass_g"];
    assert!(
        (f(mass.lo()) - 41.53).abs() < 0.005,
        "B mass at index 105 counting water: {mass}"
    );
    let index = nominal["nco_oh_index/counting-water"];
    assert!(
        (f(index.lo()) - 105.0).abs() < 0.02,
        "index at 41.53 g: {index}"
    );
    let dry = nominal["nco_oh_index/ignoring-water"];
    assert!(
        (f(dry.lo()) - 101.6).abs() < 0.05,
        "true index at 40.18 g: {dry}"
    );
    (stable, full)
}

#[test]
fn j0_network_stoichiometry_is_admitted_verified_through_kver() {
    let text = std::fs::read_to_string(FIXTURE).expect("the BD-050.08 fixture");
    let (first, lines) = run_once(&text);
    let (second, _) = run_once(&text);
    assert_eq!(
        first, second,
        "a rerun changed a record beyond ts, run and elapsed_ms"
    );
    assert_eq!(lines.len(), 10);
    emit("bd050_08_e2e_stoichiometry.jsonl", &lines);
}
