#![forbid(unsafe_code)]

#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use mini_json::{JsonValue, json_escape, parse_json};
use std::process::{Command, Output};

const NRTL: &str = include_str!("../specs/mix-nrtl.json");
const UNIQUAC: &str = include_str!("../specs/mix-uniquac.json");
const REGULAR: &str = include_str!("../specs/mix-regular.json");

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
        panic!("object required");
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

fn success(spec: &str) -> JsonValue {
    let output = invoke(&["mix", "--spec", spec]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = record(&output);
    assert_eq!(field(&value, "claim_class").as_str(), Some("Estimated"));
    assert_eq!(field(&value, "admitted").as_bool(), Some(false));
    assert_eq!(field(&value, "writes_to_chemdb").as_bool(), Some(false));
    assert!(field(&value, "grants").as_arr().unwrap().is_empty());
    // Frozen envelope residuals are scalar records, not nested scientific
    // reports. The complete report remains in payload.analysis.
    for (_, residual) in field(&value, "conservation_residuals").as_obj().unwrap() {
        assert!(number(residual, "value").is_finite());
        assert_eq!(field(residual, "unit").as_str(), Some("1"));
        assert!(number(residual, "tolerance").is_finite());
        assert!(number(residual, "tolerance") > 0.0);
    }
    value
}

fn refusal(spec: &str, exit: i32, code: &str) {
    let output = invoke(&["mix", "--spec", spec]);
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
}

fn analysis(value: &JsonValue) -> &JsonValue {
    field(field(value, "payload"), "analysis")
}

fn permuted(template: &str, order: &[usize]) -> String {
    let mut spec = parse_json(template).unwrap();
    let components = field(&spec, "components").as_arr().unwrap().to_vec();
    *field_mut(&mut spec, "components") =
        JsonValue::Arr(order.iter().map(|i| components[*i].clone()).collect());
    let model = field_mut(&mut spec, "model");
    for key in ["a", "b_k", "alpha"] {
        if let Some(value) = model.get(key) {
            let rows = value.as_arr().unwrap().to_vec();
            let reordered = order
                .iter()
                .map(|i| {
                    let row = rows[*i].as_arr().unwrap();
                    JsonValue::Arr(order.iter().map(|j| row[*j].clone()).collect())
                })
                .collect();
            *field_mut(model, key) = JsonValue::Arr(reordered);
        }
    }
    for key in ["r", "q", "q_prime"] {
        if let Some(value) = model.get(key) {
            let vector = value.as_arr().unwrap().to_vec();
            *field_mut(model, key) =
                JsonValue::Arr(order.iter().map(|i| vector[*i].clone()).collect());
        }
    }
    encode(&spec)
}

#[test]
fn nrtl_and_uniquac_expose_audited_properties_without_claiming_global_lle() {
    for (spec, model) in [(NRTL, "nrtl"), (UNIQUAC, "uniquac")] {
        let value = success(spec);
        let payload = field(&value, "payload");
        assert!(
            field(payload, "parameter_source")
                .as_str()
                .unwrap()
                .contains("Synthetic")
        );
        assert!(
            field(payload, "parameter_authority")
                .as_str()
                .unwrap()
                .contains("not independently validated")
        );
        let analysis = analysis(&value);
        assert_eq!(field(analysis, "model").as_str(), Some(model));
        assert_eq!(number(analysis, "temperature_k"), 310.0);
        assert_eq!(field(analysis, "species").as_arr().unwrap().len(), 3);
        let p = field(analysis, "homogeneous_feed_properties");
        assert!(number(p, "excess_gibbs_j_mol").abs() > 1.0);
        assert!(number(p, "excess_enthalpy_j_mol").abs() > 1.0);
        let gamma = field(p, "gamma").as_arr().unwrap();
        assert_eq!(gamma.len(), 3);
        assert!(gamma.iter().all(|v| v.as_f64().unwrap() > 0.0));
        assert_eq!(
            field(p, "d_ln_gamma_dx_row_major").as_arr().unwrap().len(),
            9
        );
        let audits = field(analysis, "thermodynamic_audits");
        for name in [
            "euler_normalized_residual",
            "gibbs_duhem_max_normalized_residual",
            "gibbs_helmholtz_normalized_residual",
        ] {
            assert!(number(audits, name).abs() < 1e-12);
            let residual = field(field(&value, "conservation_residuals"), name);
            assert_eq!(number(residual, "value"), number(audits, name));
            assert_eq!(
                number(residual, "tolerance"),
                number(audits, "analytic_normalized_tolerance")
            );
        }
        assert_eq!(
            field(field(audits, "finite_difference_gibbs_helmholtz"), "status").as_str(),
            Some("consistent")
        );
        assert_eq!(
            field(analysis, "regular_solution_equilibrium"),
            &JsonValue::Null
        );
    }
}

#[test]
fn regular_solution_emits_actual_phase_inventory_and_ideal_control_stays_homogeneous() {
    let value = success(REGULAR);
    let equilibrium = field(analysis(&value), "regular_solution_equilibrium");
    let phases = field(equilibrium, "phases").as_arr().unwrap();
    assert_eq!(phases.len(), 2);
    assert_eq!(
        field(equilibrium, "feed_stability").as_str(),
        Some("spinodal")
    );
    let mut recovered = [0.0; 2];
    let mut amount = 0.0;
    for phase in phases {
        let fraction = number(phase, "fraction_of_total_moles");
        let x = field(phase, "mole_fractions").as_arr().unwrap();
        assert!(fraction > 0.0 && fraction < 1.0);
        amount += fraction;
        for i in 0..2 {
            recovered[i] += fraction * x[i].as_f64().unwrap();
        }
    }
    assert!((amount - 1.0).abs() < 1e-14);
    assert!(recovered.iter().all(|x| (x - 0.5).abs() < 1e-14));
    assert!(number(equilibrium, "material_balance_residual") < 1e-14);
    assert!(number(equilibrium, "chemical_potential_residual_over_rt").abs() < 1e-12);
    assert!(number(equilibrium, "common_tangent_residual_over_rt").abs() < 1e-12);
    assert!(number(equilibrium, "gibbs_change_j_mol") < 0.0);
    let gap = field(equilibrium, "coexistence");
    let lower = field(gap, "lower_mole_fractions").as_arr().unwrap()[0]
        .as_f64()
        .unwrap();
    let upper = field(gap, "upper_mole_fractions").as_arr().unwrap()[0]
        .as_f64()
        .unwrap();
    assert!(lower < 0.1 && upper > 0.9 && upper - lower > 1e-6);
    for (outer, inner) in [
        (
            "regular_material_balance_residual",
            "material_balance_residual",
        ),
        (
            "regular_chemical_potential_residual_over_rt",
            "chemical_potential_residual_over_rt",
        ),
        (
            "regular_common_tangent_residual_over_rt",
            "common_tangent_residual_over_rt",
        ),
    ] {
        assert_eq!(
            number(
                field(field(&value, "conservation_residuals"), outer),
                "value"
            ),
            number(equilibrium, inner)
        );
    }

    let mut ideal = parse_json(REGULAR).unwrap();
    let model = field_mut(&mut ideal, "model");
    *field_mut(model, "chi_constant") = JsonValue::Num(0.0);
    *field_mut(model, "chi_inverse_k") = JsonValue::Num(0.0);
    let ideal_value = success(&encode(&ideal));
    let homogeneous = field(analysis(&ideal_value), "regular_solution_equilibrium");
    assert_eq!(field(homogeneous, "phases").as_arr().unwrap().len(), 1);
    assert_eq!(field(homogeneous, "coexistence"), &JsonValue::Null);
    assert_eq!(number(homogeneous, "gibbs_change_j_mol"), 0.0);
}

#[test]
fn file_and_permuted_component_specs_share_identity_including_both_axes_and_geometry() {
    for (template, file, order) in [
        (NRTL, "mix-nrtl.json", vec![2, 0, 1]),
        (UNIQUAC, "mix-uniquac.json", vec![2, 0, 1]),
        (REGULAR, "mix-regular.json", vec![1, 0]),
    ] {
        let from_file = success(&format!("@{}/specs/{file}", env!("CARGO_MANIFEST_DIR")));
        let reordered = success(&permuted(template, &order));
        assert_eq!(
            field(&from_file, "inputs_blake3"),
            field(&reordered, "inputs_blake3")
        );
        assert_eq!(field(&from_file, "payload"), field(&reordered, "payload"));
        assert_eq!(
            field(&from_file, "conservation_residuals"),
            field(&reordered, "conservation_residuals")
        );
        let canonical_parameters = field(
            field(field(&from_file, "payload"), "specification"),
            "parameters",
        );
        let controls = field(canonical_parameters, "solver_controls");
        assert_eq!(number(controls, "maximum_components"), 16.0);
        assert_eq!(
            number(controls, "regular_coexistence_maximum_iterations"),
            128.0
        );
        assert_eq!(number(controls, "finite_difference_relative_step"), 1e-4);
        assert_eq!(number(controls, "finite_difference_fine_scale"), 0.5);
        assert_eq!(
            encode(controls),
            encode(field(analysis(&from_file), "solver_controls"))
        );
    }
}

#[test]
fn changing_parameters_temperature_or_source_changes_query_identity() {
    let baseline = success(NRTL);
    let mut changed = parse_json(NRTL).unwrap();
    *field_mut(&mut changed, "temperature_k") = JsonValue::Num(320.0);
    let temperature = success(&encode(&changed));
    assert_ne!(
        field(&baseline, "inputs_blake3"),
        field(&temperature, "inputs_blake3")
    );
    let mut changed = parse_json(NRTL).unwrap();
    *field_mut(&mut changed, "parameter_source") =
        JsonValue::Str("A different synthetic caller declaration; no empirical data.".into());
    let source = success(&encode(&changed));
    assert_ne!(
        field(&baseline, "inputs_blake3"),
        field(&source, "inputs_blake3")
    );
    assert_eq!(analysis(&baseline), analysis(&source));
    let mut changed = parse_json(NRTL).unwrap();
    let JsonValue::Arr(rows) = field_mut(field_mut(&mut changed, "model"), "a") else {
        panic!();
    };
    let JsonValue::Arr(row) = &mut rows[0] else {
        panic!();
    };
    row[1] = JsonValue::Num(0.6);
    let parameter = success(&encode(&changed));
    assert_ne!(
        field(&baseline, "inputs_blake3"),
        field(&parameter, "inputs_blake3")
    );
    assert_ne!(
        field(analysis(&baseline), "homogeneous_feed_properties"),
        field(analysis(&parameter), "homogeneous_feed_properties")
    );
}

#[test]
fn invalid_composition_or_model_domain_is_a_physical_refusal() {
    let mut cases = Vec::new();
    let mut value = parse_json(NRTL).unwrap();
    *field_mut(&mut value, "temperature_k") = JsonValue::Num(500.0);
    cases.push(value);
    let mut value = parse_json(NRTL).unwrap();
    let JsonValue::Arr(components) = field_mut(&mut value, "components") else {
        panic!();
    };
    *field_mut(&mut components[0], "mole_fraction") = JsonValue::Num(0.4);
    cases.push(value);
    let mut value = parse_json(NRTL).unwrap();
    let JsonValue::Arr(components) = field_mut(&mut value, "components") else {
        panic!();
    };
    *field_mut(&mut components[0], "mole_fraction") = JsonValue::Num(-0.2);
    cases.push(value);
    let mut value = parse_json(NRTL).unwrap();
    let JsonValue::Arr(components) = field_mut(&mut value, "components") else {
        panic!();
    };
    *field_mut(&mut components[1], "id") = JsonValue::Str("A".into());
    cases.push(value);
    let mut value = parse_json(UNIQUAC).unwrap();
    let JsonValue::Arr(r) = field_mut(field_mut(&mut value, "model"), "r") else {
        panic!();
    };
    r[0] = JsonValue::Num(0.0);
    cases.push(value);
    for value in cases {
        refusal(&encode(&value), 2, "FCHEM-CLM-OUT-OF-REGIME");
    }
}

#[test]
fn malformed_specs_unknown_fields_and_matrix_shapes_are_usage_errors() {
    let mut cases = vec!["[]".to_owned(), "{}".to_owned(), "{broken".to_owned()];
    let mut value = parse_json(NRTL).unwrap();
    *field_mut(&mut value, "schema") = JsonValue::Str("r003.mix.v999".into());
    cases.push(encode(&value));
    let mut value = parse_json(NRTL).unwrap();
    let JsonValue::Obj(fields) = &mut value else {
        panic!();
    };
    fields.push(("assert_globally_stable".into(), JsonValue::Bool(true)));
    cases.push(encode(&value));
    let mut value = parse_json(NRTL).unwrap();
    let JsonValue::Obj(fields) = field_mut(&mut value, "model") else {
        panic!();
    };
    fields.push(("unknown_parameter".into(), JsonValue::Num(0.0)));
    cases.push(encode(&value));
    let mut value = parse_json(NRTL).unwrap();
    *field_mut(field_mut(&mut value, "model"), "a") =
        JsonValue::Arr(vec![JsonValue::Arr(vec![JsonValue::Num(0.0)])]);
    cases.push(encode(&value));
    let mut value = parse_json(UNIQUAC).unwrap();
    *field_mut(field_mut(&mut value, "model"), "q") = JsonValue::Arr(vec![JsonValue::Num(1.0)]);
    cases.push(encode(&value));
    let mut value = parse_json(NRTL).unwrap();
    *field_mut(&mut value, "parameter_source") = JsonValue::Str(String::new());
    cases.push(encode(&value));
    let mut value = parse_json(NRTL).unwrap();
    let JsonValue::Arr(components) = field_mut(&mut value, "components") else {
        panic!();
    };
    let JsonValue::Obj(fields) = &mut components[0] else {
        panic!();
    };
    fields.push(("charge".into(), JsonValue::Num(0.0)));
    cases.push(encode(&value));
    for value in cases {
        refusal(&value, 1, "FCHEM-IO-SCHEMA-INVALID");
    }
}

#[test]
fn domain_endpoint_keeps_analytic_audits_and_discloses_missing_temperature_difference() {
    let mut spec = parse_json(NRTL).unwrap();
    *field_mut(&mut spec, "temperature_k") = JsonValue::Num(280.0);
    let value = success(&encode(&spec));
    let audits = field(analysis(&value), "thermodynamic_audits");
    assert!(number(audits, "gibbs_helmholtz_normalized_residual").abs() < 1e-12);
    let finite_difference = field(audits, "finite_difference_gibbs_helmholtz");
    assert!(
        field(finite_difference, "status")
            .as_str()
            .unwrap()
            .starts_with("unavailable")
    );
    assert_eq!(field(finite_difference, "coarse_step_k"), &JsonValue::Null);
}

#[test]
fn discovery_and_tables_show_activity_and_phase_results() {
    let help = record(&invoke(&["--help-json"]));
    assert!(field(&help, "commands").get("mix").is_some());
    for (spec, expected) in [
        (NRTL, "Activity coefficient"),
        (UNIQUAC, "Activity coefficient"),
        (REGULAR, "Phase 1 molar fraction"),
    ] {
        let output = invoke(&["mix", "--spec", spec, "--format", "table"]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        let table = String::from_utf8(output.stdout).unwrap();
        assert!(table.contains("Estimated"));
        assert!(table.contains("Excess Gibbs energy"));
        assert!(table.contains(expected));
        assert!(table.contains("Synthetic"));
    }
}
