#![forbid(unsafe_code)]

#[path = "../examples/support/mini_json.rs"]
mod mini_json;
use mini_json::{JsonValue, json_escape, parse_json};
use std::process::{Command, Output};

const CURE: &str = include_str!("../specs/cure-exotherm.json");
const BZ: &str = include_str!("../specs/bz-oscillation.json");

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_r003-lab"))
        .args(args)
        .output()
        .expect("run workbench")
}

fn field<'a>(value: &'a JsonValue, key: &str) -> &'a JsonValue {
    value.get(key).unwrap_or_else(|| panic!("missing {key}"))
}

fn field_mut<'a>(value: &'a mut JsonValue, key: &str) -> &'a mut JsonValue {
    let JsonValue::Obj(entries) = value else {
        panic!("object required")
    };
    &mut entries
        .iter_mut()
        .find(|(name, _)| name == key)
        .expect(key)
        .1
}

fn number(value: &JsonValue, key: &str) -> f64 {
    field(value, key).as_f64().expect(key)
}

fn encode(value: &JsonValue) -> String {
    match value {
        JsonValue::Null => "null".into(),
        JsonValue::Bool(value) => value.to_string(),
        JsonValue::Num(value) => value.to_string(),
        JsonValue::Str(value) => json_escape(value),
        JsonValue::Arr(values) => format!(
            "[{}]",
            values.iter().map(encode).collect::<Vec<_>>().join(",")
        ),
        JsonValue::Obj(entries) => {
            let mut fields = entries.iter().collect::<Vec<_>>();
            fields.sort_by(|a, b| b.0.cmp(&a.0));
            format!(
                "{{{}}}",
                fields
                    .iter()
                    .map(|(key, value)| format!("{}:{}", json_escape(key), encode(value)))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }
    }
}

fn record(output: &Output) -> JsonValue {
    let text = std::str::from_utf8(&output.stdout).expect("UTF-8 stdout");
    assert_eq!(text.lines().count(), 1, "one JSON result: {text}");
    parse_json(text).expect("valid envelope JSON")
}

fn success(args: &[&str]) -> JsonValue {
    let output = invoke(args);
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let result = record(&output);
    assert_eq!(
        field(&result, "schema").as_str(),
        Some("fchem.cli-envelope.v1")
    );
    assert_eq!(field(&result, "claim_class").as_str(), Some("Estimated"));
    assert_eq!(field(&result, "admitted").as_bool(), Some(false));
    assert_eq!(field(&result, "writes_to_chemdb").as_bool(), Some(false));
    assert!(field(&result, "grants").as_arr().unwrap().is_empty());
    for (_, residual) in field(&result, "conservation_residuals").as_obj().unwrap() {
        assert!(number(residual, "value").is_finite());
        assert!(!field(residual, "unit").as_str().unwrap().is_empty());
    }
    result
}

fn refusal(args: &[&str], exit: i32, code: &str) -> JsonValue {
    let output = invoke(args);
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
    value
}

fn analysis(value: &JsonValue) -> &JsonValue {
    field(field(value, "payload"), "analysis")
}

#[test]
fn cure_command_delivers_gel_peak_trajectory_and_independent_energy_audit() {
    let output = success(&["cure", "--spec", CURE]);
    let report = analysis(&output);
    let trajectory = field(report, "trajectory").as_arr().unwrap();
    assert_eq!(trajectory.len(), 401);
    assert_eq!(number(&trajectory[0], "time_s"), 0.0);
    assert_eq!(number(trajectory.last().unwrap(), "time_s"), 1000.0);
    assert!(number(trajectory.last().unwrap(), "conversion") > 0.99);
    let peak = field(report, "temperature_peak");
    assert!(number(peak, "temperature_k") > 430.0);
    assert!(number(field(report, "gel_event"), "time_s") < number(peak, "time_s"));
    let energy = field(report, "energy");
    assert_eq!(number(energy, "initial_remaining_reaction_energy"), 3e8);
    assert!(number(energy, "integrated_heat_to_mold") > 0.0);
    assert!(number(energy, "relative_independent_residual") < 0.01);
    let residual = field(
        field(&output, "conservation_residuals"),
        "independent_energy_residual",
    );
    assert_eq!(
        number(residual, "value"),
        number(energy, "independent_residual")
    );
    assert_eq!(field(residual, "unit").as_str(), Some("J/m^3"));
    assert_eq!(field(residual, "tolerance"), &JsonValue::Null);
    let spec = field(field(&output, "payload"), "specification");
    assert_eq!(
        field(spec, "frankenscipy_rev").as_str(),
        Some("44c93c16bd84d52537acf47c56c698d46f344635")
    );
    assert_eq!(field(field(spec, "solver"), "method").as_str(), Some("BDF"));
}

#[test]
fn cure_canonical_identity_ignores_json_spelling_and_binds_method_and_heat_inventory() {
    let first = success(&["cure", "--spec", CURE]);
    let mut spec = parse_json(CURE).unwrap();
    let reordered = success(&["cure", "--spec", &encode(&spec)]);
    assert_eq!(
        field(&first, "inputs_blake3"),
        field(&reordered, "inputs_blake3")
    );
    *field_mut(field_mut(&mut spec, "solver"), "method") = JsonValue::Str("radau".into());
    let radau = success(&["cure", "--spec", &encode(&spec)]);
    assert_ne!(
        field(&first, "inputs_blake3"),
        field(&radau, "inputs_blake3")
    );
    assert!(
        (number(field(analysis(&first), "temperature_peak"), "temperature_k")
            - number(field(analysis(&radau), "temperature_peak"), "temperature_k"))
        .abs()
            <= 0.1
    );
    *field_mut(
        field_mut(&mut spec, "thermal"),
        "reaction_enthalpy_j_per_kg",
    ) = JsonValue::Num(0.0);
    let zero_heat = success(&["cure", "--spec", &encode(&spec)]);
    assert_ne!(
        field(&radau, "inputs_blake3"),
        field(&zero_heat, "inputs_blake3")
    );
    for row in field(analysis(&zero_heat), "trajectory").as_arr().unwrap() {
        assert_eq!(number(row, "temperature_k"), 330.0);
    }
}

#[test]
fn bz_comparison_exposes_two_real_trajectories_and_resolved_cycles() {
    let output = success(&["bz", "--spec", BZ]);
    let report = analysis(&output);
    assert!(number(report, "relative_period_difference") <= 0.005);
    for method in ["bdf", "radau"] {
        let trajectory = field(report, method);
        assert_eq!(
            field(trajectory, "time_coordinate").as_str(),
            Some("dimensionless-tau")
        );
        let diagnostic = field(trajectory, "diagnostics");
        assert_eq!(
            field(diagnostic, "regime").as_str(),
            Some("sustained-oscillation-observed")
        );
        assert!(number(diagnostic, "stable_cycle_count") >= 5.0);
        assert!(number(diagnostic, "period_tau") > 0.0);
        assert_eq!(
            number(field(trajectory, "trajectory"), "sample_count"),
            2001.0
        );
    }
    assert!(
        field(&output, "conservation_residuals")
            .as_obj()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn bz_convenience_flag_and_discovered_spec_have_identical_scientific_identity() {
    let help = record(&invoke(&["--help-json"]));
    let commands = field(&help, "commands");
    assert!(commands.get("cure").is_some());
    let mut explicit = field(field(commands, "bz"), "default_specification").clone();
    *field_mut(&mut explicit, "f") = JsonValue::Num(0.3);
    let simple = success(&["bz", "--f", "0.3"]);
    let specified = success(&["bz", "--spec", &encode(&explicit)]);
    assert_eq!(
        field(&simple, "inputs_blake3"),
        field(&specified, "inputs_blake3")
    );
    let diagnostic = field(analysis(&simple), "diagnostics");
    assert_eq!(
        field(diagnostic, "regime").as_str(),
        Some("steady-state-approach-observed")
    );
    assert_eq!(field(diagnostic, "period_tau"), &JsonValue::Null);
    let no_initial = {
        let JsonValue::Obj(entries) = &mut explicit else {
            panic!()
        };
        entries.retain(|(key, _)| key != "initial");
        encode(&explicit)
    };
    let omitted = success(&["bz", "--spec", &no_initial]);
    assert_eq!(
        field(&simple, "inputs_blake3"),
        field(&omitted, "inputs_blake3")
    );
}

#[test]
fn schemas_reject_mixed_interfaces_unknown_fields_and_invalid_dimensions() {
    for args in [
        vec!["cure"],
        vec!["bz"],
        vec!["bz", "--f", "1", "--spec", BZ],
        vec!["cure", "--spec", CURE, "--mix", "H2:1"],
        vec!["bz", "--f", "1", "--t-end-s", "100"],
        vec!["bz", "--f", "1", "--f", "3"],
    ] {
        refusal(&args, 1, "FCHEM-IO-SCHEMA-INVALID");
    }
    let mut spec = parse_json(CURE).unwrap();
    *field_mut(field_mut(&mut spec, "solver"), "atol") = JsonValue::Arr(vec![JsonValue::Num(1e-9)]);
    refusal(
        &["cure", "--spec", &encode(&spec)],
        1,
        "FCHEM-IO-INVALID-SPEC",
    );
    let mut spec = parse_json(BZ).unwrap();
    let JsonValue::Obj(entries) = &mut spec else {
        panic!()
    };
    entries.push(("seconds".into(), JsonValue::Num(100.0)));
    refusal(
        &["bz", "--spec", &encode(&spec)],
        1,
        "FCHEM-IO-SCHEMA-INVALID",
    );
}

#[test]
fn physical_domain_and_resource_failures_keep_distinct_exit_codes() {
    let mut spec = parse_json(CURE).unwrap();
    *field_mut(field_mut(&mut spec, "kinetics"), "n") = JsonValue::Num(0.5);
    refusal(
        &["cure", "--spec", &encode(&spec)],
        2,
        "FCHEM-CLM-OUT-OF-REGIME",
    );
    *field_mut(field_mut(&mut spec, "kinetics"), "n") = JsonValue::Num(1.2);
    *field_mut(field_mut(&mut spec, "solver"), "max_rhs_evaluations") = JsonValue::Num(1.0);
    refusal(&["cure", "--spec", &encode(&spec)], 3, "FCHEM-WK-BUDGET");
    *field_mut(field_mut(&mut spec, "solver"), "samples") = JsonValue::Num(3.5);
    refusal(
        &["cure", "--spec", &encode(&spec)],
        1,
        "FCHEM-IO-SCHEMA-INVALID",
    );
}

#[test]
fn insufficient_bz_observation_is_unresolved_and_comparison_refuses() {
    let mut spec = parse_json(BZ).unwrap();
    *field_mut(&mut spec, "end_tau") = JsonValue::Num(0.01);
    *field_mut(&mut spec, "samples") = JsonValue::Num(11.0);
    refusal(
        &["bz", "--spec", &encode(&spec)],
        2,
        "FCHEM-NUM-CROSS-SOLVER",
    );
    *field_mut(&mut spec, "method") = JsonValue::Str("bdf".into());
    let single = success(&["bz", "--spec", &encode(&spec)]);
    let diagnostic = field(analysis(&single), "diagnostics");
    assert_eq!(
        field(diagnostic, "regime").as_str(),
        Some("unresolved-finite-trajectory")
    );
    assert_eq!(field(diagnostic, "period_tau"), &JsonValue::Null);
}
