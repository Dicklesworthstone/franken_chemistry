#![forbid(unsafe_code)]

#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use mini_json::{JsonValue, json_escape, parse_json};
use std::process::{Command, Output};

const FIXTURE: &str = include_str!("../specs/flash-methane-ethane.json");

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_r003-lab"))
        .args(args)
        .output()
        .expect("run r003-lab")
}

fn record(output: &Output) -> JsonValue {
    let text = std::str::from_utf8(&output.stdout).expect("UTF-8 stdout");
    assert_eq!(text.lines().count(), 1, "one envelope: {text}");
    parse_json(text).expect("valid JSON envelope")
}

fn field<'a>(value: &'a JsonValue, name: &str) -> &'a JsonValue {
    value.get(name).unwrap_or_else(|| panic!("missing {name}"))
}

fn field_mut<'a>(value: &'a mut JsonValue, name: &str) -> &'a mut JsonValue {
    let JsonValue::Obj(fields) = value else {
        panic!("object required")
    };
    &mut fields
        .iter_mut()
        .find(|(key, _)| key == name)
        .expect(name)
        .1
}

fn number(value: &JsonValue, name: &str) -> f64 {
    field(value, name).as_f64().expect(name)
}

fn encode(value: &JsonValue) -> String {
    match value {
        JsonValue::Null => "null".into(),
        JsonValue::Bool(v) => v.to_string(),
        JsonValue::Num(v) => v.to_string(),
        JsonValue::Str(v) => json_escape(v),
        JsonValue::Arr(v) => format!("[{}]", v.iter().map(encode).collect::<Vec<_>>().join(",")),
        JsonValue::Obj(v) => {
            let mut fields = v.iter().collect::<Vec<_>>();
            fields.sort_by(|a, b| a.0.cmp(&b.0));
            format!(
                "{{{}}}",
                fields
                    .into_iter()
                    .map(|(k, v)| format!("{}:{}", json_escape(k), encode(v)))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }
    }
}

fn no_admission(value: &JsonValue) {
    assert_eq!(field(value, "admitted").as_bool(), Some(false));
    assert_eq!(field(value, "writes_to_chemdb").as_bool(), Some(false));
    assert!(field(value, "grants").as_arr().unwrap().is_empty());
}

fn success(spec: &str) -> JsonValue {
    let output = invoke(&["flash", "--spec", spec]);
    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let value = record(&output);
    assert_eq!(field(&value, "claim_class").as_str(), Some("Estimated"));
    no_admission(&value);
    let audit = field(analysis(&value), "audit");
    let residuals = field(&value, "conservation_residuals");
    let mut expected_count = 0;
    for key in [
        "maximum_material_residual",
        "maximum_simplex_residual",
        "maximum_tpd_recompute_residual",
        "maximum_log_fugacity_residual",
        "maximum_relative_fugacity_residual",
        "rachford_rice_residual",
    ] {
        if let Some(expected) = field(audit, key).as_f64() {
            expected_count += 1;
            let record = field(residuals, key);
            assert_eq!(number(record, "value"), expected);
            assert_eq!(field(record, "unit").as_str(), Some("1"));
            assert_eq!(number(record, "tolerance"), 1e-10);
            assert_eq!(record.as_obj().unwrap().len(), 3);
        } else {
            assert!(residuals.get(key).is_none());
        }
    }
    assert_eq!(residuals.as_obj().unwrap().len(), expected_count);
    value
}

fn refusal(spec: &str, exit: i32, code: &str) {
    let output = invoke(&["flash", "--spec", spec]);
    assert_eq!(
        output.status.code(),
        Some(exit),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = record(&output);
    assert_eq!(field(&value, "claim_class").as_str(), Some("Refused"));
    assert_eq!(field(field(&value, "refusal"), "code").as_str(), Some(code));
    assert_eq!(field(&value, "payload"), &JsonValue::Null);
    no_admission(&value);
}

fn analysis(value: &JsonValue) -> &JsonValue {
    field(field(value, "payload"), "analysis")
}

fn component_mut(value: &mut JsonValue, index: usize) -> &mut JsonValue {
    let JsonValue::Arr(components) = field_mut(value, "components") else {
        panic!("components array")
    };
    &mut components[index]
}

fn state(value: &mut JsonValue, t: f64, p: f64) {
    *field_mut(value, "temperature_k") = JsonValue::Num(t);
    *field_mut(value, "pressure_pa") = JsonValue::Num(p);
    *field_mut(value, "temperature_range_k") =
        JsonValue::Arr(vec![JsonValue::Num(t), JsonValue::Num(t)]);
    *field_mut(value, "pressure_range_pa") =
        JsonValue::Arr(vec![JsonValue::Num(p), JsonValue::Num(p)]);
}

fn pure(t: f64, p: f64) -> JsonValue {
    let mut spec = parse_json(FIXTURE).unwrap();
    let mut methane = field(&spec, "components").as_arr().unwrap()[0].clone();
    *field_mut(&mut methane, "mole_fraction") = JsonValue::Num(1.0);
    *field_mut(&mut spec, "components") = JsonValue::Arr(vec![methane]);
    *field_mut(&mut spec, "binary_interaction") =
        JsonValue::Arr(vec![JsonValue::Arr(vec![JsonValue::Num(0.0)])]);
    state(&mut spec, t, p);
    spec
}

fn permuted(spec: &JsonValue, order: &[usize]) -> JsonValue {
    let mut out = spec.clone();
    let components = field(spec, "components").as_arr().unwrap();
    let rows = field(spec, "binary_interaction").as_arr().unwrap();
    *field_mut(&mut out, "components") =
        JsonValue::Arr(order.iter().map(|i| components[*i].clone()).collect());
    *field_mut(&mut out, "binary_interaction") = JsonValue::Arr(
        order
            .iter()
            .map(|i| {
                let row = rows[*i].as_arr().unwrap();
                JsonValue::Arr(order.iter().map(|j| row[*j].clone()).collect())
            })
            .collect(),
    );
    out
}

#[test]
fn actual_flash_command_returns_audited_two_phase_inventory() {
    let value = success(FIXTURE);
    let result = analysis(&value);
    assert_eq!(number(result, "phase_count"), 2.0);
    assert_eq!(field(result, "phase_status").as_str(), Some("two_phase"));
    assert!((number(result, "vapor_fraction_mol") - 0.302_585_915_664_206_8).abs() < 2e-8);
    assert_eq!(field(result, "homogeneous"), &JsonValue::Null);
    let ids = field(result, "component_ids").as_arr().unwrap();
    let methane = ids.iter().position(|v| v.as_str() == Some("CH4")).unwrap();
    let x = field(field(result, "liquid"), "mole_fractions")
        .as_arr()
        .unwrap();
    let y = field(field(result, "vapor"), "mole_fractions")
        .as_arr()
        .unwrap();
    assert!((x[methane].as_f64().unwrap() - 0.364_782_477_310_312_44).abs() < 2e-8);
    assert!((y[methane].as_f64().unwrap() - 0.811_655_631_974_075_9).abs() < 2e-8);
    let beta = number(result, "vapor_fraction_mol");
    for i in 0..2 {
        assert!(
            ((1.0 - beta) * x[i].as_f64().unwrap() + beta * y[i].as_f64().unwrap() - 0.5).abs()
                < 1e-10
        );
    }
    let audit = field(result, "audit");
    for key in [
        "maximum_material_residual",
        "maximum_simplex_residual",
        "maximum_log_fugacity_residual",
        "maximum_relative_fugacity_residual",
        "rachford_rice_residual",
        "maximum_tpd_recompute_residual",
    ] {
        assert!(number(audit, key).abs() < 1e-10, "{key}");
    }
    assert!(number(audit, "gibbs_change_over_rt") < 0.0);
    assert!(number(audit, "phase_separation_inf") > 1e-6);
    assert_eq!(field(result, "class").as_str(), Some("Estimated"));
    assert_eq!(field(result, "admitted").as_bool(), Some(false));
    assert!(field(result, "grants").as_arr().unwrap().is_empty());
    let stability = field(result, "stability");
    assert_eq!(
        field(stability, "global_minimum_certified").as_bool(),
        Some(false)
    );
    assert!(
        field(stability, "instability_witness_seed")
            .as_str()
            .is_some()
    );
}

#[test]
fn file_inline_and_permuted_components_have_the_same_bound_identity() {
    let path = format!(
        "@{}/specs/flash-methane-ethane.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let from_file = success(&path);
    let original = parse_json(FIXTURE).unwrap();
    let swapped = success(&encode(&permuted(&original, &[1, 0])));
    assert_eq!(
        field(&from_file, "inputs_blake3"),
        field(&swapped, "inputs_blake3")
    );
    assert_eq!(field(&from_file, "payload"), field(&swapped, "payload"));
    let mut ternary = original;
    // Exact pinned PR CO2 fixture and its CH4/CO2 kij=0.09; the other
    // interaction pairs are explicitly zero for this permutation regression.
    let co2 = parse_json(r#"{"id":"CO2","mole_fraction":0.2,"critical_temperature_k":304.1282,"critical_pressure_pa":7377300,"acentric_factor":0.22394,"molar_mass_kg_mol":0.0440095}"#).unwrap();
    *field_mut(component_mut(&mut ternary, 0), "mole_fraction") = JsonValue::Num(0.45);
    *field_mut(component_mut(&mut ternary, 1), "mole_fraction") = JsonValue::Num(0.35);
    let JsonValue::Arr(components) = field_mut(&mut ternary, "components") else {
        panic!()
    };
    components.push(co2);
    *field_mut(&mut ternary, "binary_interaction") =
        parse_json("[[0,0,0.09],[0,0,0],[0.09,0,0]]").unwrap();
    state(&mut ternary, 400.0, 1e5);
    let a = success(&encode(&ternary));
    let b = success(&encode(&permuted(&ternary, &[2, 0, 1])));
    assert_eq!(field(&a, "inputs_blake3"), field(&b, "inputs_blake3"));
    assert_eq!(field(&a, "payload"), field(&b, "payload"));
}

#[test]
fn changed_parameter_source_and_explicit_constants_change_query_identity() {
    let baseline = success(FIXTURE);
    let mut source = parse_json(FIXTURE).unwrap();
    *field_mut(&mut source, "parameter_source") =
        JsonValue::Str("A different caller-owned parameter declaration".into());
    let changed_source = success(&encode(&source));
    assert_ne!(
        field(&baseline, "inputs_blake3"),
        field(&changed_source, "inputs_blake3")
    );
    assert_eq!(
        field(analysis(&baseline), "audit"),
        field(analysis(&changed_source), "audit")
    );
    let mut constant = parse_json(FIXTURE).unwrap();
    *field_mut(component_mut(&mut constant, 0), "molar_mass_kg_mol") = JsonValue::Num(0.016_05);
    let changed_constant = success(&encode(&constant));
    assert_ne!(
        field(&baseline, "inputs_blake3"),
        field(&changed_constant, "inputs_blake3")
    );
    assert_ne!(
        number(
            field(analysis(&baseline), "liquid"),
            "mass_density_kg_per_m3"
        ),
        number(
            field(analysis(&changed_constant), "liquid"),
            "mass_density_kg_per_m3"
        )
    );
}

#[test]
fn supercritical_homogeneous_cli_result_keeps_phase_amount_undefined() {
    let value = success(&encode(&pure(300.0, 1e7)));
    let result = analysis(&value);
    assert_eq!(number(result, "phase_count"), 1.0);
    assert_eq!(
        field(result, "phase_status").as_str(),
        Some("homogeneous_screened")
    );
    assert_eq!(field(result, "vapor_fraction_mol"), &JsonValue::Null);
    assert_eq!(field(result, "liquid"), &JsonValue::Null);
    assert_eq!(field(result, "vapor"), &JsonValue::Null);
    assert_eq!(
        field(field(result, "stability"), "instability_witness_seed"),
        &JsonValue::Null
    );
    assert_eq!(
        field(field(result, "work"), "flash_iterations"),
        &JsonValue::Null
    );
    assert_eq!(
        field(field(result, "audit"), "maximum_log_fugacity_residual"),
        &JsonValue::Null
    );
    assert_eq!(
        field(field(result, "homogeneous"), "mole_fractions")
            .as_arr()
            .unwrap(),
        &[JsonValue::Num(1.0)]
    );
}

#[test]
fn out_of_domain_simplex_and_asymmetric_parameters_are_physical_refusals() {
    let mut cases = Vec::new();
    let mut value = parse_json(FIXTURE).unwrap();
    *field_mut(&mut value, "temperature_k") = JsonValue::Num(500.0);
    cases.push(value);
    let mut value = parse_json(FIXTURE).unwrap();
    *field_mut(&mut value, "pressure_pa") = JsonValue::Num(1e9);
    cases.push(value);
    let mut value = parse_json(FIXTURE).unwrap();
    *field_mut(&mut value, "pressure_range_pa") = parse_json("[4000000,3000000]").unwrap();
    cases.push(value);
    let mut value = parse_json(FIXTURE).unwrap();
    *field_mut(component_mut(&mut value, 0), "mole_fraction") = JsonValue::Num(0.6);
    cases.push(value);
    let mut value = parse_json(FIXTURE).unwrap();
    *field_mut(component_mut(&mut value, 0), "critical_temperature_k") = JsonValue::Num(0.0);
    cases.push(value);
    let mut value = parse_json(FIXTURE).unwrap();
    *field_mut(&mut value, "binary_interaction") = parse_json("[[0,0.1],[0,0]]").unwrap();
    cases.push(value);
    for case in cases {
        refusal(&encode(&case), 2, "FCHEM-CLM-OUT-OF-REGIME");
    }
}

#[test]
fn unknown_fields_missing_parameters_and_nested_shape_errors_are_usage_refusals() {
    let mut cases = vec!["[]".to_owned(), "{}".to_owned(), "{broken".to_owned()];
    let mut value = parse_json(FIXTURE).unwrap();
    let JsonValue::Obj(fields) = &mut value else {
        panic!()
    };
    fields.push(("assume_stable".into(), JsonValue::Bool(true)));
    cases.push(encode(&value));
    let mut value = parse_json(FIXTURE).unwrap();
    let JsonValue::Obj(fields) = component_mut(&mut value, 0) else {
        panic!()
    };
    fields.retain(|(key, _)| key != "critical_pressure_pa");
    cases.push(encode(&value));
    let mut value = parse_json(FIXTURE).unwrap();
    let JsonValue::Obj(fields) = component_mut(&mut value, 0) else {
        panic!()
    };
    fields.push(("guess_critical_constants".into(), JsonValue::Bool(true)));
    cases.push(encode(&value));
    let mut value = parse_json(FIXTURE).unwrap();
    *field_mut(&mut value, "binary_interaction") = parse_json("[[0,0],[0]]").unwrap();
    cases.push(encode(&value));
    let mut value = parse_json(FIXTURE).unwrap();
    *field_mut(&mut value, "binary_interaction") = parse_json("[0,0,0,0]").unwrap();
    cases.push(encode(&value));
    let mut value = parse_json(FIXTURE).unwrap();
    *field_mut(&mut value, "schema") = JsonValue::Str("r003.flash.v999".into());
    cases.push(encode(&value));
    let mut value = parse_json(FIXTURE).unwrap();
    *field_mut(&mut value, "parameter_source") = JsonValue::Str(String::new());
    cases.push(encode(&value));
    for case in cases {
        refusal(&case, 1, "FCHEM-IO-SCHEMA-INVALID");
    }
}

#[test]
fn pure_coexistence_cannot_be_misreported_as_a_homogeneous_success() {
    let spec = pure(150.0, 1_047_062.532_316_561_1);
    refusal(&encode(&spec), 2, "FCHEM-PHASE-PT-UNDERDETERMINED");
}

#[test]
fn discovery_and_table_expose_parameters_compositions_and_phase_status() {
    let help_output = invoke(&["--help-json"]);
    assert!(help_output.status.success());
    let help = record(&help_output);
    let flash = field(field(&help, "commands"), "flash");
    assert_eq!(field(flash, "schema").as_str(), Some("r003.flash.v1"));
    let output = invoke(&["flash", "--spec", FIXTURE, "--format", "table"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let table = String::from_utf8(output.stdout).unwrap();
    for expected in [
        "Estimated",
        "Peng–Robinson",
        "Phase status",
        "two_phase",
        "Vapor molar fraction",
        "liquid mole fractions",
        "vapor mole fractions",
        "CH4",
        "C2H6",
        "caller declaration",
    ] {
        assert!(
            table.contains(expected),
            "table missing {expected}: {table}"
        );
    }
}
