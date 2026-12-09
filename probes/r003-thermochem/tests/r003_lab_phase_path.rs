#![forbid(unsafe_code)]

#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use mini_json::{JsonValue, json_escape, parse_json};
use std::process::Command;

const FIXTURE: &str = include_str!("../specs/flash-retrograde-path.json");

fn field<'a>(value: &'a JsonValue, key: &str) -> &'a JsonValue {
    value.get(key).unwrap_or_else(|| panic!("missing {key}"))
}
fn field_mut<'a>(value: &'a mut JsonValue, key: &str) -> &'a mut JsonValue {
    let JsonValue::Obj(fields) = value else {
        panic!("expected object")
    };
    &mut fields
        .iter_mut()
        .find(|(name, _)| name == key)
        .expect(key)
        .1
}
fn number(value: &JsonValue, key: &str) -> f64 {
    field(value, key).as_f64().expect(key)
}
fn array<'a>(value: &'a JsonValue, key: &str) -> &'a [JsonValue] {
    field(value, key).as_arr().expect(key)
}
fn encode(value: &JsonValue) -> String {
    match value {
        JsonValue::Null => "null".into(),
        JsonValue::Bool(v) => v.to_string(),
        JsonValue::Num(v) => v.to_string(),
        JsonValue::Str(v) => json_escape(v),
        JsonValue::Arr(v) => format!("[{}]", v.iter().map(encode).collect::<Vec<_>>().join(",")),
        JsonValue::Obj(v) => format!(
            "{{{}}}",
            v.iter()
                .map(|(k, v)| format!("{}:{}", json_escape(k), encode(v)))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}
fn run(spec: &str, expected_exit: i32) -> JsonValue {
    let output = Command::new(env!("CARGO_BIN_EXE_r003-lab"))
        .args(["flash", "--spec", spec])
        .output()
        .expect("run flash");
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(expected_exit), "{stdout}");
    assert_eq!(stdout.lines().count(), 1);
    parse_json(stdout).unwrap()
}
fn report(result: &JsonValue) -> &JsonValue {
    field(field(result, "payload"), "analysis")
}
fn success(spec: &str) -> JsonValue {
    let result = run(spec, 0);
    assert_eq!(field(&result, "claim_class").as_str(), Some("Estimated"));
    assert_eq!(field(&result, "admitted").as_bool(), Some(false));
    assert_eq!(field(&result, "writes_to_chemdb").as_bool(), Some(false));
    assert!(array(&result, "grants").is_empty());
    let audit = field(report(&result), "audit");
    let residuals = field(&result, "conservation_residuals");
    for name in [
        "maximum_material_residual",
        "maximum_simplex_residual",
        "maximum_tpd_recompute_residual",
        "maximum_log_fugacity_residual",
        "maximum_relative_fugacity_residual",
        "maximum_rachford_rice_residual",
    ] {
        if let Some(value) = field(audit, name).as_f64() {
            let outer = field(residuals, name);
            assert!(value.is_finite() && value.abs() <= 1e-10);
            assert_eq!(number(outer, "value"), value);
            assert_eq!(number(outer, "tolerance"), 1e-10);
            assert_eq!(field(outer, "unit").as_str(), Some("1"));
        } else {
            assert!(residuals.get(name).is_none());
        }
    }
    result
}
fn refusal(spec: &JsonValue, exit: i32, code: &str) {
    let result = run(&encode(spec), exit);
    assert_eq!(field(&result, "claim_class").as_str(), Some("Refused"));
    assert_eq!(
        field(field(&result, "refusal"), "code").as_str(),
        Some(code)
    );
    assert_eq!(field(&result, "payload"), &JsonValue::Null);
}
fn point(report: &JsonValue, pressure: f64) -> &JsonValue {
    array(report, "points")
        .iter()
        .find(|p| number(p, "pressure_pa") == pressure)
        .expect("pressure sample")
}

#[test]
fn pressure_path_exposes_actual_dropout_turns_brackets_and_audited_equilibria() {
    let result = success(&format!(
        "@{}/specs/flash-retrograde-path.json",
        env!("CARGO_MANIFEST_DIR")
    ));
    let report = report(&result);
    assert_eq!(
        field(report, "schema").as_str(),
        Some("fchem.peng-robinson-pressure-path.v1")
    );
    assert_eq!(number(report, "requested_points"), 12.0);
    assert_eq!(array(report, "transition_brackets").len(), 2);
    assert!(!array(report, "dropout_witnesses").is_empty());
    let requested = array(report, "points")
        .iter()
        .filter(|p| field(p, "requested_index") != &JsonValue::Null)
        .count();
    assert_eq!(requested, 12);
    for (pressure, expected) in [
        (6550000.0, 0.1439919639178564),
        (6500000.0, 0.14479614106542527),
        (6450000.0, 0.14268039540294852),
    ] {
        let state = point(report, pressure);
        assert_eq!(number(state, "phase_count"), 2.0);
        assert!((number(state, "liquid_fraction_mol") - expected).abs() < 1e-9);
        let equilibrium = field(state, "equilibrium");
        let vapor_fraction = number(equilibrium, "vapor_fraction_mol");
        assert!((number(state, "liquid_fraction_mol") + vapor_fraction - 1.0).abs() < 1e-14);
    }
    for pressure in [7000000.0, 5000000.0] {
        let state = point(report, pressure);
        assert_eq!(
            field(state, "status").as_str(),
            Some("homogeneous_screened")
        );
        assert_eq!(field(state, "liquid_fraction_mol"), &JsonValue::Null);
    }
    for witness in array(report, "dropout_witnesses") {
        let pressures = array(witness, "pressures_pa");
        let fractions = array(witness, "liquid_fractions");
        assert!(
            pressures
                .windows(2)
                .all(|w| w[0].as_f64().unwrap() > w[1].as_f64().unwrap())
        );
        assert!(fractions[1].as_f64().unwrap() > fractions[0].as_f64().unwrap() + 1e-8);
        assert!(fractions[1].as_f64().unwrap() > fractions[2].as_f64().unwrap() + 1e-8);
        for (position, index) in array(witness, "point_indices").iter().enumerate() {
            let p = &array(report, "points")[index.as_f64().unwrap() as usize];
            assert_eq!(field(p, "pressure_pa"), &pressures[position]);
            assert_eq!(field(p, "liquid_fraction_mol"), &fractions[position]);
        }
    }
    assert!(
        field(report, "dropout_interpretation")
            .as_str()
            .unwrap()
            .contains("neither the mixture critical temperature")
    );
}

#[test]
fn canonical_path_identity_preserves_component_axes_defaults_and_source_binding() {
    let baseline = success(FIXTURE);
    let mut spec = parse_json(FIXTURE).unwrap();
    let JsonValue::Arr(components) = field_mut(&mut spec, "components") else {
        panic!()
    };
    components.reverse();
    let JsonValue::Arr(matrix) = field_mut(&mut spec, "binary_interaction") else {
        panic!()
    };
    matrix.reverse();
    for row in matrix {
        let JsonValue::Arr(row) = row else { panic!() };
        row.reverse();
    }
    let JsonValue::Obj(path) = field_mut(&mut spec, "pressure_path") else {
        panic!()
    };
    path.retain(|(name, _)| name != "controls");
    let reordered = success(&encode(&spec));
    assert_eq!(
        field(&baseline, "inputs_blake3"),
        field(&reordered, "inputs_blake3")
    );
    assert_eq!(field(&baseline, "payload"), field(&reordered, "payload"));
    *field_mut(&mut spec, "parameter_source") =
        JsonValue::Str("A different explicit caller source for the same numerical fixture".into());
    let source = success(&encode(&spec));
    assert_ne!(
        field(&baseline, "inputs_blake3"),
        field(&source, "inputs_blake3")
    );
    let mut spec = parse_json(FIXTURE).unwrap();
    *field_mut(
        field_mut(field_mut(&mut spec, "pressure_path"), "controls"),
        "boundary_refinements",
    ) = JsonValue::Num(0.0);
    let coarse = success(&encode(&spec));
    assert_ne!(
        field(&baseline, "inputs_blake3"),
        field(&coarse, "inputs_blake3")
    );
    assert_eq!(number(report(&coarse), "evaluations"), 12.0);
}

#[test]
fn pressure_order_is_explicit_and_reversing_it_preserves_equilibrium_queries() {
    let decreasing = success(FIXTURE);
    let mut spec = parse_json(FIXTURE).unwrap();
    *field_mut(&mut spec, "pressure_pa") = JsonValue::Num(5000000.0);
    let JsonValue::Arr(pressures) =
        field_mut(field_mut(&mut spec, "pressure_path"), "pressures_pa")
    else {
        panic!()
    };
    pressures.reverse();
    let increasing = success(&encode(&spec));
    assert_ne!(
        field(&decreasing, "inputs_blake3"),
        field(&increasing, "inputs_blake3")
    );
    assert_eq!(
        field(report(&increasing), "direction").as_str(),
        Some("increasing_pressure")
    );
    for pressure in [7000000.0, 6700000.0, 6500000.0, 6000000.0, 5000000.0] {
        assert_eq!(
            field(point(report(&decreasing), pressure), "equilibrium"),
            field(point(report(&increasing), pressure), "equilibrium")
        );
    }
    assert!(!array(report(&increasing), "dropout_witnesses").is_empty());
}

#[test]
fn single_phase_path_keeps_phase_amounts_unassigned_and_does_not_invent_dropout() {
    let mut spec = parse_json(FIXTURE).unwrap();
    *field_mut(&mut spec, "temperature_k") = JsonValue::Num(400.0);
    *field_mut(&mut spec, "temperature_range_k") = parse_json("[400,400]").unwrap();
    let result = success(&encode(&spec));
    let report = report(&result);
    assert_eq!(number(report, "unresolved_points"), 0.0);
    assert!(array(report, "transition_brackets").is_empty());
    assert!(array(report, "dropout_witnesses").is_empty());
    for p in array(report, "points") {
        assert_eq!(number(p, "phase_count"), 1.0);
        assert_eq!(field(p, "liquid_fraction_mol"), &JsonValue::Null);
    }
    assert!(
        field(&result, "conservation_residuals")
            .get("maximum_log_fugacity_residual")
            .is_none()
    );
}

#[test]
fn unresolved_pure_coexistence_remains_visible_and_interrupts_path_inference() {
    let mut spec = parse_json(FIXTURE).unwrap();
    let mut methane = array(&spec, "components")[0].clone();
    *field_mut(&mut methane, "mole_fraction") = JsonValue::Num(1.0);
    *field_mut(&mut spec, "components") = JsonValue::Arr(vec![methane]);
    *field_mut(&mut spec, "binary_interaction") = parse_json("[[0]]").unwrap();
    *field_mut(&mut spec, "temperature_k") = JsonValue::Num(150.0);
    *field_mut(&mut spec, "temperature_range_k") = parse_json("[150,150]").unwrap();
    *field_mut(&mut spec, "pressure_pa") = JsonValue::Num(1200000.0);
    *field_mut(&mut spec, "pressure_range_pa") = parse_json("[900000,1200000]").unwrap();
    *field_mut(field_mut(&mut spec, "pressure_path"), "pressures_pa") =
        parse_json("[1200000,1047062.5323165611,900000]").unwrap();
    let result = success(&encode(&spec));
    let report = report(&result);
    assert_eq!(
        field(report, "sampling_status").as_str(),
        Some("partial_unresolved")
    );
    assert_eq!(number(report, "unresolved_points"), 1.0);
    assert_eq!(number(report, "resolved_points"), 2.0);
    let p = point(report, 1047062.5323165611);
    assert_eq!(field(p, "status").as_str(), Some("unresolved"));
    assert_eq!(
        field(field(p, "refusal"), "code").as_str(),
        Some("FCHEM-PHASE-PT-UNDERDETERMINED")
    );
    assert_eq!(field(p, "equilibrium"), &JsonValue::Null);
    assert_eq!(field(p, "liquid_fraction_mol"), &JsonValue::Null);
    assert!(array(report, "dropout_witnesses").is_empty());
    assert!(array(report, "transition_brackets").is_empty());
}

#[test]
fn malformed_paths_unsupported_pressures_and_exhausted_work_are_typed_refusals() {
    let mut spec = parse_json(FIXTURE).unwrap();
    let JsonValue::Obj(path) = field_mut(&mut spec, "pressure_path") else {
        panic!()
    };
    path.push(("assume_homogeneous".into(), JsonValue::Bool(true)));
    refusal(&spec, 1, "FCHEM-IO-SCHEMA-INVALID");
    let mut spec = parse_json(FIXTURE).unwrap();
    *field_mut(field_mut(&mut spec, "pressure_path"), "pressures_pa") =
        parse_json("[7000000,6500000,6800000]").unwrap();
    refusal(&spec, 1, "FCHEM-IO-SCHEMA-INVALID");
    let mut spec = parse_json(FIXTURE).unwrap();
    *field_mut(field_mut(&mut spec, "pressure_path"), "pressures_pa") =
        parse_json("[7000000,6000000,4000000]").unwrap();
    refusal(&spec, 2, "FCHEM-CLM-OUT-OF-REGIME");
    let mut spec = parse_json(FIXTURE).unwrap();
    *field_mut(
        field_mut(field_mut(&mut spec, "pressure_path"), "controls"),
        "max_evaluations",
    ) = JsonValue::Num(1.0);
    refusal(&spec, 3, "FCHEM-WK-BUDGET");
    let mut spec = parse_json(FIXTURE).unwrap();
    *field_mut(&mut spec, "pressure_pa") = JsonValue::Num(6000000.0);
    refusal(&spec, 1, "FCHEM-IO-SCHEMA-INVALID");
}
