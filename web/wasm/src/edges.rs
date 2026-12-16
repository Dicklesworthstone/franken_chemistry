//! Native half of FW-63. The browser tests read the very same rows via Bun.TOML.
use fchem_admit::{MolarMassUnit, enclosure::Definition};
use fchem_formula::{Formula, balance_reaction};
use fchem_formulation::RecipeDecl;
use fchem_formulation::recipe::toml::{self, Value};
use fchem_formulation::recipe::weighed::WeighedBatchInput;
use fchem_molgraph::{StereoState, read_smiles};

#[allow(dead_code)]
#[path = "../../../crates/fchem-molgraph/examples/canonical_smiles.rs"]
mod smiles_cli;

const TABLE: &str = include_str!("../../../crates/fchem-elements/tests/data/edges.toml");

fn array(value: &Value) -> &[Value] {
    let Value::Array(entries) = value else {
        panic!("expected an array in edges.toml")
    };
    entries
}

fn text(value: &Value) -> &str {
    let Value::Str(s) = value else {
        panic!("expected a string in edges.toml")
    };
    s
}

fn rows<const N: usize>(value: &Value) -> Vec<[&str; N]> {
    let entries = array(value);
    assert!(!entries.is_empty());
    entries
        .iter()
        .map(|row| {
            let fields = array(row);
            assert_eq!(fields.len(), N);
            std::array::from_fn(|i| text(&fields[i]))
        })
        .collect()
}

fn check((body, status): (String, u8), field: &str, expected: &str) {
    let refusal = expected.starts_with("FCHEM-");
    assert_eq!(status, if refusal { 2 } else { 0 }, "{body}");
    let key = if refusal { "code" } else { field };
    assert!(body.contains(&format!(r#""{key}":"{expected}""#)), "{body}");
    if refusal {
        assert!(!body.contains(r#""receipt":"#));
    }
}

fn formula_case(input: &str, canonical: &str, outcome: &str) {
    let parsed = Formula::parse(input)
        .map(|f| f.canonical())
        .unwrap_or_else(|e| e.code.as_str().to_owned());
    assert_eq!(parsed, canonical, "{input:?}");
    // crate::formula is the actual formula example's execute function.
    check(crate::formula(&[input.into()]), "canonical", canonical);
    let def = Definition::MolarMass {
        formula: input.into(),
        unit: MolarMassUnit::GramPerMole,
    };
    match def.recompute() {
        Ok(_) => assert_eq!(outcome, "Verified"),
        Err(e) => assert_eq!(e.code.as_str(), outcome),
    }
    check(crate::admit(&format!("formula {input}")), "colour", outcome);
}

/// A row naming the wrong refusal code, the wrong admission colour or the wrong answer fails, so a passing table
/// is not a runner that accepts anything. The corrected row passes.
#[test]
fn planted_rows_with_wrong_expectations_fail() {
    let fails = |input: &str, canonical: &str, outcome: &str| {
        std::panic::catch_unwind(|| formula_case(input, canonical, outcome)).is_err()
    };
    let unknown = "FCHEM-ID-UNKNOWN-ELEMENT";
    assert!(fails("Xx", "FCHEM-NUM-OVERFLOW", unknown));
    assert!(fails("Xx", unknown, "FCHEM-NUM-OVERFLOW"));
    assert!(fails("H2O", "H3O", "Verified"));
    formula_case("Xx", unknown, unknown);
}

#[test]
fn composition_and_mass() {
    let data = toml::parse(TABLE).unwrap();
    for [input, canonical, outcome] in rows(&data["formula"]) {
        formula_case(input, canonical, outcome);
    }
    assert_eq!(array(&data["absent"]).len(), 34);
    for entry in array(&data["absent"]) {
        formula_case(text(entry), text(entry), "FCHEM-ID-UNKNOWN-ELEMENT");
    }
    for [request, outcome] in rows(&data["admission"]) {
        check(crate::admit(&request.replace('|', "\n")), "colour", outcome);
    }
}

#[test]
fn smiles_identity() {
    let data = toml::parse(TABLE).unwrap();
    assert_eq!(array(&data["smiles"]).len(), 26);
    for [input, expected, specified, unspecified] in rows(&data["smiles"]) {
        let result = crate::smiles(input);
        let canonical = smiles_cli::canonicalize(input);
        if expected.starts_with("FCHEM-") {
            assert!(!result.0.contains(r#""molecule_id":"#));
            assert!(canonical.unwrap_err().starts_with(expected));
            let error = read_smiles(input).and_then(|m| m.id()).err().unwrap();
            assert_eq!(error.code.as_str(), expected);
        } else {
            let original = format!(r#""input":{}"#, crate::json_string(input));
            assert!(result.0.contains(&original), "{input:?}");
            let molecule = read_smiles(input).unwrap();
            let id = molecule.id().unwrap();
            assert_eq!(molecule.formula().unwrap().canonical(), expected);
            assert_eq!(read_smiles(&canonical.unwrap()).unwrap().id().unwrap(), id);
            assert!(result.0.contains(&id.to_string()));
            let stereo = molecule.stereo_elements().unwrap();
            for (state, count) in [
                (StereoState::Specified, specified),
                (StereoState::UnspecifiedPossible, unspecified),
            ] {
                assert_eq!(
                    stereo.iter().filter(|s| s.state == state).count(),
                    count.parse::<usize>().unwrap(),
                    "{input}"
                );
            }
        }
        check(result, "formula", expected);
    }
}

#[test]
fn declared_sides() {
    fn parse(side: &str) -> fchem_elements::Result<Vec<Formula>> {
        side.split_whitespace().map(Formula::parse).collect()
    }
    let data = toml::parse(TABLE).unwrap();
    for [lhs, rhs, expected] in rows(&data["balance"]) {
        let args = format!("--balance {lhs} --to {rhs}")
            .split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let answer = crate::formula(&args);
        let library = parse(lhs)
            .and_then(|left| parse(rhs).and_then(|right| balance_reaction(&left, &right)));
        match library {
            Err(e) => {
                assert_eq!(e.code.as_str(), expected);
                check(answer, "code", expected);
            }
            Ok(balanced) => {
                let values: Vec<_> = balanced
                    .reactants()
                    .iter()
                    .chain(balanced.products())
                    .map(|term| term.coefficient().to_string())
                    .collect();
                assert_eq!(values.join(" "), expected);
                assert_eq!(answer.1, 0);
                let reported: Vec<_> = answer
                    .0
                    .split(r#""coefficient":""#)
                    .skip(1)
                    .map(|s| s.split_once('"').unwrap().0)
                    .collect();
                assert_eq!(reported.join(" "), expected);
            }
        }
    }
}

#[test]
fn shared_calibration() {
    let data = toml::parse(TABLE).unwrap();
    for [slots, last, offset, status, individual] in rows(&data["weighing"]) {
        let n = slots.parse::<usize>().unwrap();
        let mut recipe = String::from(
            "schema = \"fchem.recipe.v1\"\nvalues = \"illustrative\"\nentry_basis = \"mass_g\"\nconversions = \"PU-CONV-1\"\nslot = [\n",
        );
        let mut readings = String::new();
        for i in 0..n {
            let smiles = "C".repeat(i + 1);
            recipe.push_str(&format!(
                "{{ name = \"s{i}\", role = \"catalyst\", smiles = \"{smiles}\", amount = \"1\" }},\n"
            ));
            let mass = if i + 1 == n { last } else { "1" };
            readings.push_str(&format!("s{i} = \"{mass}\"\n"));
        }
        recipe.push(']');
        let declaration = RecipeDecl::from_toml(&recipe).unwrap();
        let id = declaration.compile().unwrap().spec.id().display();
        let record = format!(
            r#"schema = "fchem.weighing.v1"
origin = "illustrative"
formulation_id = "{id}"
programmed_total_g = "{n}"
source = "synthetic readings"
calibration_source = "synthetic scale"
scale = ["1", "1"]
offset_g = ["0", "{offset}"]
[indicated_g]
{readings}"#
        );
        let batch = WeighedBatchInput::from_toml(&declaration, &record).unwrap();
        let verdict = batch.feed.match_command().unwrap();
        batch.feed.check_command(&verdict).unwrap();
        assert_eq!(verdict.compatible().is_some(), status == "compatible");
        let result = crate::weighed(&format!(
            "{recipe}\n%%RECORD%%\n{record}\n%%ARGS%%\n--check-command"
        ));
        assert!(result.0.contains(&format!(
            r#""all_slots_individually_compatible":{individual}"#
        )));
        check(result, "status", status);
    }
}
