#![forbid(unsafe_code)]

#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use mini_json::{JsonValue, json_escape, parse_json};
use std::process::Command;

const NRTL: &str = include_str!("../specs/mix-nrtl-lle.json");
const UNIQUAC: &str = include_str!("../specs/mix-uniquac-lle.json");
const VLE: &str = include_str!("../specs/mix-nrtl-azeotrope.json");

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
        .args(["mix", "--spec", spec])
        .output()
        .expect("run mix");
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(expected_exit), "{stdout}");
    assert_eq!(stdout.lines().count(), 1, "one envelope");
    parse_json(stdout).unwrap()
}
fn success(spec: &str) -> JsonValue {
    let result = run(spec, 0);
    assert_eq!(field(&result, "claim_class").as_str(), Some("Estimated"));
    assert_eq!(field(&result, "admitted").as_bool(), Some(false));
    assert_eq!(field(&result, "writes_to_chemdb").as_bool(), Some(false));
    assert!(array(&result, "grants").is_empty());
    for (_, residual) in field(&result, "conservation_residuals").as_obj().unwrap() {
        assert!(number(residual, "value").is_finite());
        assert_eq!(field(residual, "unit").as_str(), Some("1"));
        assert!(number(residual, "tolerance") > 0.0);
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
fn phase(result: &JsonValue) -> &JsonValue {
    field(field(result, "payload"), "phase_analysis")
}
fn set_feed(spec: &mut JsonValue, x: f64) {
    let JsonValue::Arr(components) = field_mut(spec, "components") else {
        panic!()
    };
    *field_mut(&mut components[0], "mole_fraction") = JsonValue::Num(x);
    *field_mut(&mut components[1], "mole_fraction") = JsonValue::Num(1.0 - x);
}
fn swap_components(spec: &mut JsonValue) {
    let JsonValue::Arr(components) = field_mut(spec, "components") else {
        panic!()
    };
    components.reverse();
    let model = field_mut(spec, "model");
    for key in ["a", "b_k", "alpha"] {
        if model.get(key).is_some() {
            let JsonValue::Arr(rows) = field_mut(model, key) else {
                panic!()
            };
            rows.reverse();
            for row in rows {
                let JsonValue::Arr(values) = row else {
                    panic!()
                };
                values.reverse();
            }
        }
    }
    for key in ["r", "q", "q_prime"] {
        if model.get(key).is_some() {
            let JsonValue::Arr(values) = field_mut(model, key) else {
                panic!()
            };
            values.reverse();
        }
    }
    let analysis = field_mut(spec, "phase_analysis");
    if analysis.get("vapor_pressures").is_some() {
        let JsonValue::Arr(laws) = field_mut(analysis, "vapor_pressures") else {
            panic!()
        };
        laws.reverse();
    }
}

#[test]
fn asymmetric_liquids_expose_audited_phase_amounts_through_the_command() {
    for template in [NRTL, UNIQUAC] {
        let result = success(template);
        let report = phase(&result);
        assert_eq!(
            field(report, "schema").as_str(),
            Some("fchem.binary-lle.v1")
        );
        assert_eq!(array(report, "phases").len(), 2);
        assert_eq!(array(report, "tie_lines").len(), 1);
        assert_eq!(array(report, "spinodal_points").len(), 2);
        assert!(number(report, "gibbs_change_over_rt") < -1e-4);
        let mut reconstructed = [0.0; 2];
        let mut fractions = 0.0;
        for p in array(report, "phases") {
            let f = number(p, "fraction_of_total_moles");
            assert!(f > 0.0 && f < 1.0);
            fractions += f;
            for (i, x) in array(p, "mole_fractions").iter().enumerate() {
                reconstructed[i] += f * x.as_f64().unwrap();
            }
        }
        assert!((fractions - 1.0).abs() < 1e-14);
        assert!(reconstructed.iter().all(|x| (x - 0.5).abs() < 1e-14));
        for key in [
            "material_balance_residual",
            "chemical_potential_residual_over_rt",
            "common_tangent_residual_over_rt",
        ] {
            let value = number(report, key);
            assert!(value.abs() <= 1e-10);
            let envelope = field(
                field(&result, "conservation_residuals"),
                &format!("lle_{key}"),
            );
            assert_eq!(number(envelope, "value"), value);
            assert_eq!(number(envelope, "tolerance"), 1e-10);
        }
        assert!(
            field(report, "stability_evidence")
                .as_str()
                .unwrap()
                .contains("no global-minimum certificate")
        );
    }
}

#[test]
fn canonical_identity_binds_models_laws_and_work_controls_without_axis_ambiguity() {
    for (template, file) in [
        (NRTL, "mix-nrtl-lle.json"),
        (UNIQUAC, "mix-uniquac-lle.json"),
        (VLE, "mix-nrtl-azeotrope.json"),
    ] {
        let baseline = success(&format!("@{}/specs/{file}", env!("CARGO_MANIFEST_DIR")));
        let mut spec = parse_json(template).unwrap();
        swap_components(&mut spec);
        let swapped = success(&encode(&spec));
        assert_eq!(
            field(&baseline, "inputs_blake3"),
            field(&swapped, "inputs_blake3")
        );
        assert_eq!(field(&baseline, "payload"), field(&swapped, "payload"));
    }
    let baseline = success(NRTL);
    let mut spec = parse_json(NRTL).unwrap();
    let JsonValue::Obj(fields) = field_mut(&mut spec, "phase_analysis") else {
        panic!()
    };
    fields.retain(|(name, _)| name != "controls");
    let defaults = success(&encode(&spec));
    assert_eq!(
        field(&baseline, "inputs_blake3"),
        field(&defaults, "inputs_blake3")
    );
    let mut spec = parse_json(NRTL).unwrap();
    *field_mut(
        field_mut(field_mut(&mut spec, "phase_analysis"), "controls"),
        "max_evaluations",
    ) = JsonValue::Num(60000.0);
    let changed = success(&encode(&spec));
    assert_ne!(
        field(&baseline, "inputs_blake3"),
        field(&changed, "inputs_blake3")
    );
    let baseline = success(VLE);
    let mut spec = parse_json(VLE).unwrap();
    let JsonValue::Arr(laws) = field_mut(field_mut(&mut spec, "phase_analysis"), "vapor_pressures")
    else {
        panic!()
    };
    *field_mut(&mut laws[0], "source") =
        JsonValue::Str("Another explicit synthetic source declaration".into());
    let changed = success(&encode(&spec));
    assert_ne!(
        field(&baseline, "inputs_blake3"),
        field(&changed, "inputs_blake3")
    );
    assert_eq!(
        array(phase(&baseline), "azeotropes"),
        array(phase(&changed), "azeotropes")
    );
}

#[test]
fn locally_stable_metastable_feed_splits_and_pure_feed_does_not_invent_equilibrium_residuals() {
    let baseline = success(NRTL);
    let report = phase(&baseline);
    let binodal = number(&array(report, "tie_lines")[0], "lower_x");
    let spinodal = array(report, "spinodal_points")[0].as_f64().unwrap();
    let mut spec = parse_json(NRTL).unwrap();
    set_feed(&mut spec, 0.5 * (binodal + spinodal));
    let result = success(&encode(&spec));
    assert_eq!(
        field(phase(&result), "feed_classification").as_str(),
        Some("metastable_feed")
    );
    assert_eq!(array(phase(&result), "phases").len(), 2);
    assert!(number(phase(&result), "gibbs_change_over_rt") < 0.0);
    for x in [0.0, 1.0] {
        set_feed(&mut spec, x);
        let result = success(&encode(&spec));
        assert_eq!(
            field(phase(&result), "feed_classification").as_str(),
            Some("pure_endpoint")
        );
        assert_eq!(array(phase(&result), "phases").len(), 1);
        assert_eq!(array(phase(&result), "tie_lines").len(), 1);
        assert_eq!(number(phase(&result), "gibbs_change_over_rt"), 0.0);
        assert_eq!(
            field(phase(&result), "chemical_potential_residual_over_rt"),
            &JsonValue::Null
        );
        assert!(
            field(&result, "conservation_residuals")
                .get("lle_chemical_potential_residual_over_rt")
                .is_none()
        );
    }
}

#[test]
fn synthetic_azeotrope_has_actual_bubble_dew_pairs_and_equal_phase_compositions() {
    let result = success(VLE);
    let report = phase(&result);
    assert_eq!(array(report, "points").len(), 101);
    assert!(array(report, "excluded_azeotropes").is_empty());
    let roots = array(report, "azeotropes");
    assert_eq!(roots.len(), 1);
    let equilibrium = field(&roots[0], "equilibrium");
    let x = array(equilibrium, "liquid_mole_fractions")[0]
        .as_f64()
        .unwrap();
    let y = array(equilibrium, "vapor_mole_fractions")[0]
        .as_f64()
        .unwrap();
    assert!((x - 0.5).abs() < 1e-10 && (y - x).abs() < 1e-10);
    let exact_pressure = 10000.0_f64 * 0.25_f64.exp();
    assert!((number(equilibrium, "pressure_pa") / exact_pressure - 1.0).abs() < 1e-12);
    for p in array(report, "points") {
        let state = field(p, "equilibrium");
        assert_ne!(state, &JsonValue::Null);
        let sum = array(state, "vapor_mole_fractions")
            .iter()
            .map(|x| x.as_f64().unwrap())
            .sum::<f64>();
        assert!((sum - 1.0).abs() < 1e-12);
        assert!(number(state, "pressure_pa") >= 9999.999999);
    }
    let pressure = field(
        field(&result, "conservation_residuals"),
        "vle_maximum_log_fugacity_residual",
    );
    assert!(number(pressure, "value") < 1e-10);
    assert_eq!(number(pressure, "tolerance"), 1e-10);
}

#[test]
fn demixing_branches_and_heterogeneous_azeotropic_candidates_are_explicitly_excluded() {
    let mut spec = parse_json(VLE).unwrap();
    *field_mut(field_mut(&mut spec, "model"), "a") = parse_json("[[0,1.5],[1.5,0]]").unwrap();
    *field_mut(field_mut(&mut spec, "phase_analysis"), "pressure_range_pa") =
        parse_json("[1000,100000]").unwrap();
    let result = success(&encode(&spec));
    let report = phase(&result);
    assert!(array(report, "azeotropes").is_empty());
    assert_eq!(array(report, "excluded_azeotropes").len(), 1);
    assert_eq!(array(report, "points").len(), 101);
    assert_eq!(
        field(&array(report, "points")[50], "equilibrium"),
        &JsonValue::Null
    );
    assert_eq!(
        field(&array(report, "points")[50], "liquid_stability").as_str(),
        Some("two_liquid_region")
    );
    assert!(
        field(&result, "conservation_residuals")
            .get("vle_maximum_azeotrope_composition_residual")
            .is_none()
    );
}

#[test]
fn phase_schema_domain_budget_and_degeneracy_failures_keep_typed_refusals() {
    let mut spec = parse_json(NRTL).unwrap();
    let JsonValue::Obj(fields) = field_mut(&mut spec, "phase_analysis") else {
        panic!()
    };
    fields.push(("assume_stable".into(), JsonValue::Bool(true)));
    refusal(&spec, 1, "FCHEM-IO-SCHEMA-INVALID");
    let mut spec = parse_json(NRTL).unwrap();
    *field_mut(
        field_mut(field_mut(&mut spec, "phase_analysis"), "controls"),
        "max_evaluations",
    ) = JsonValue::Num(1.0);
    refusal(&spec, 3, "FCHEM-WK-BUDGET");
    let mut spec = parse_json(VLE).unwrap();
    *field_mut(field_mut(&mut spec, "phase_analysis"), "pressure_range_pa") =
        parse_json("[1,2]").unwrap();
    refusal(&spec, 2, "FCHEM-CLM-OUT-OF-REGIME");
    let mut spec = parse_json(VLE).unwrap();
    *field_mut(field_mut(&mut spec, "model"), "a") = parse_json("[[0,0],[0,0]]").unwrap();
    refusal(&spec, 2, "FCHEM-PHASE-NONISOLATED-AZEOTROPE");
    let mut spec = parse_json(VLE).unwrap();
    let JsonValue::Arr(laws) = field_mut(field_mut(&mut spec, "phase_analysis"), "vapor_pressures")
    else {
        panic!()
    };
    *field_mut(&mut laws[1], "species") = JsonValue::Str("A".into());
    refusal(&spec, 2, "FCHEM-ID-COMPOSITION-UNCLOSED");
}
