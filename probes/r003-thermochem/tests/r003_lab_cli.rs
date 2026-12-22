#![forbid(unsafe_code)]
#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use mini_json::{JsonValue, parse_json};
use std::process::{Command, Output};

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_r003-lab"))
        .args(args)
        .output()
        .expect("run probe")
}
fn record(output: &Output) -> JsonValue {
    let text = std::str::from_utf8(&output.stdout).expect("UTF-8 stdout");
    assert_eq!(
        text.lines().count(),
        1,
        "one JSON result per invocation: {text}"
    );
    parse_json(text).expect("valid JSON")
}
fn field<'a>(value: &'a JsonValue, key: &str) -> &'a JsonValue {
    value.get(key).expect(key)
}
fn assert_refusal(args: &[&str], exit: i32, code: &str) {
    let output = invoke(args);
    assert_eq!(
        output.status.code(),
        Some(exit),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value = record(&output);
    assert_eq!(
        field(&value, "schema").as_str(),
        Some("fchem.cli-envelope.v1")
    );
    assert_eq!(field(&value, "claim_class").as_str(), Some("Refused"));
    assert_eq!(field(field(&value, "refusal"), "code").as_str(), Some(code));
    assert_eq!(field(&value, "admitted").as_bool(), Some(false));
    assert_eq!(field(&value, "writes_to_chemdb").as_bool(), Some(false));
}
#[test]
fn discovery_only_advertises_implemented_commands() {
    let output = invoke(&["--help-json"]);
    assert!(output.status.success());
    let value = record(&output);
    let commands = field(&value, "commands");
    assert!(commands.get("reactor").is_some());
    assert!(commands.get("equilibrate").is_some());
    assert!(commands.get("flash").is_some());
    assert!(commands.get("mix").is_some());
    assert!(commands.get("cure").is_some());
    assert!(commands.get("bz").is_some());
    assert!(commands.get("titrate").is_some());
    assert!(commands.get("peninsula").is_none());
    let schema = invoke(&["--schema"]);
    assert!(schema.status.success());
    parse_json(std::str::from_utf8(&schema.stdout).unwrap()).unwrap();
}
#[test]
fn usage_refusals_are_structured_and_duplicate_inputs_do_not_disappear() {
    for mix in ["H2:1,H2:2", "H2:-1", "H2:NaN", "H2:0", "H2"] {
        assert_refusal(
            &["reactor", "--mix", mix, "--format", "json"],
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        );
    }
    assert_refusal(
        &["reactor", "--mix", "H2:1", "--t-k", "500", "--t-k", "600"],
        1,
        "FCHEM-IO-SCHEMA-INVALID",
    );
    assert_refusal(
        &["reactor", "--mix", "H2:1", "--reactions", "x"],
        1,
        "FCHEM-IO-SCHEMA-INVALID",
    );
    assert_refusal(
        &["equilibrate", "--mix", "H2:1", "--rop"],
        1,
        "FCHEM-IO-SCHEMA-INVALID",
    );
}
#[test]
fn source_support_resource_caps_and_statistical_requests_have_distinct_exits() {
    assert_refusal(
        &["reactor", "--mix", "H2:2,O2:1,N2:7", "--t-k", "6000"],
        2,
        "FCHEM-CLM-OUT-OF-REGIME",
    );
    assert_refusal(
        &[
            "reactor",
            "--mix",
            "H2:2,O2:1,N2:7",
            "--budget-wall-s",
            "3601",
        ],
        3,
        "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
    );
    assert_refusal(
        &[
            "reactor",
            "--mix",
            "H2:2,O2:1,N2:7",
            "--sensitivity",
            "--as-confidence-interval",
        ],
        2,
        "FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL",
    );
}
#[test]
fn reactor_binds_permutation_invariant_inputs_and_closes_amount_rates() {
    let options = [
        "--t-k",
        "1000",
        "--t-end-s",
        "1e-10",
        "--samples",
        "2",
        "--rop",
        "--flux-element",
        "H",
        "--format",
        "json",
    ];
    let mut first = vec!["reactor", "--mix", "H2:2,O2:1,N2:7"];
    first.extend(options);
    let mut second = vec!["reactor", "--mix", "N2:7,H2:2,O2:1"];
    second.extend(options);
    let a = invoke(&first);
    let b = invoke(&second);
    assert!(a.status.success(), "{}", String::from_utf8_lossy(&a.stdout));
    assert!(b.status.success(), "{}", String::from_utf8_lossy(&b.stdout));
    let a = record(&a);
    let b = record(&b);
    assert_eq!(field(&a, "inputs_blake3"), field(&b, "inputs_blake3"));
    assert_eq!(field(&a, "payload"), field(&b, "payload"));
    assert_eq!(field(&a, "claim_class").as_str(), Some("Estimated"));
    let conservation = field(&a, "conservation_residuals");
    let residual = field(field(conservation, "maximum_element_residual"), "value")
        .as_f64()
        .unwrap();
    assert!(residual < 1e-9);
    let payload = field(&a, "payload");
    let analysis = field(payload, "analysis");
    assert!(analysis.as_obj().is_some());
    let pressure = field(field(payload, "state"), "pressure_pa")
        .as_f64()
        .unwrap();
    assert!(pressure > 0.0);
    assert_eq!(
        field(field(payload, "ignition"), "status").as_str(),
        Some("not_observed_by_horizon")
    );
}
#[test]
fn isobaric_history_retains_pressure_and_public_claim_limits() {
    let output = invoke(&[
        "reactor",
        "--mix",
        "H2:2,O2:1,N2:7",
        "--mode",
        "hp",
        "--t-k",
        "1000",
        "--t-end-s",
        "1e-10",
        "--samples",
        "2",
        "--rop",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = record(&output);
    let pressure = field(field(field(&value, "payload"), "state"), "pressure_pa")
        .as_f64()
        .unwrap();
    assert!((pressure / 101325.0 - 1.0).abs() < 1e-10);
    assert_eq!(field(&value, "admitted").as_bool(), Some(false));
    assert!(field(&value, "grants").as_arr().unwrap().is_empty());
}
#[test]
fn equilibrium_uses_upstream_solver_and_preserves_species_amounts() {
    let output = invoke(&[
        "equilibrate",
        "--mech",
        "ohmech",
        "--mix",
        "N2:1,AR:1",
        "--mode",
        "tp",
        "--t-k",
        "500",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = record(&output);
    let state = field(field(&value, "payload"), "state");
    assert!((field(state, "temperature_k").as_f64().unwrap() - 500.0).abs() < 1e-10);
    let species = field(state, "species").as_arr().unwrap();
    for name in ["N2", "AR"] {
        let row = species
            .iter()
            .find(|r| field(r, "species").as_str() == Some(name))
            .unwrap();
        assert!((field(row, "amount_mol").as_f64().unwrap() - 1.0).abs() < 1e-10);
    }
}

#[test]
fn adiabatic_methane_air_equilibrium_keeps_the_cold_feed_enthalpy() {
    let output = invoke(&[
        "equilibrate",
        "--mech",
        "gri30",
        "--mix",
        "CH4:1,O2:2,N2:7.52",
        "--mode",
        "hp",
        "--t-k",
        "300",
        "--p-pa",
        "101325",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = record(&output);
    let payload = field(&value, "payload");
    let state = field(payload, "state");
    let temperature = field(state, "temperature_k").as_f64().unwrap();
    // This broad physical check distinguishes the cold-feed adiabatic flame
    // from a mistakenly preheated feed or a clamped product bracket.
    assert!((2000.0..2500.0).contains(&temperature), "{temperature}");
    assert!((field(state, "pressure_pa").as_f64().unwrap() / 101325.0 - 1.0).abs() < 1e-10);
    let bracket = field(payload, "hp_product_temperature_bracket_k")
        .as_arr()
        .unwrap();
    assert_eq!(bracket[0].as_f64(), Some(1000.0));
    assert_eq!(bracket[1].as_f64(), Some(3000.0));
    let species = field(state, "species").as_arr().unwrap();
    for (name, minimum_fraction) in [("CO2", 0.07), ("H2O", 0.15), ("N2", 0.6)] {
        let row = species
            .iter()
            .find(|row| field(row, "species").as_str() == Some(name))
            .unwrap();
        assert!(field(row, "mole_fraction").as_f64().unwrap() > minimum_fraction);
    }
    let conservation = field(&value, "conservation_residuals");
    let enthalpy = field(conservation, "enthalpy_change");
    let tolerance = field(enthalpy, "tolerance").as_f64().unwrap();
    assert!(field(enthalpy, "value").as_f64().unwrap().abs() <= tolerance);
    assert!(
        field(field(conservation, "maximum_element_residual"), "value")
            .as_f64()
            .unwrap()
            <= 1e-12
    );
    assert_eq!(field(&value, "claim_class").as_str(), Some("Estimated"));
}

#[test]
fn adiabatic_equilibrium_falls_back_to_the_cold_bracket_for_inert_feed() {
    let output = invoke(&[
        "equilibrate",
        "--mech",
        "gri30",
        "--mix",
        "N2:1",
        "--mode",
        "hp",
        "--t-k",
        "300",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = record(&output);
    let payload = field(&value, "payload");
    let temperature = field(field(payload, "state"), "temperature_k")
        .as_f64()
        .unwrap();
    assert!((temperature - 300.0).abs() < 1e-8, "{temperature}");
    let bracket = field(payload, "hp_product_temperature_bracket_k")
        .as_arr()
        .unwrap();
    assert_eq!(bracket[0].as_f64(), Some(300.0));
    let enthalpy = field(field(&value, "conservation_residuals"), "enthalpy_change");
    assert!(
        field(enthalpy, "value").as_f64().unwrap().abs()
            <= field(enthalpy, "tolerance").as_f64().unwrap()
    );
}

#[test]
fn human_output_identifies_estimated_unadmitted_scope() {
    let output = invoke(&[
        "reactor",
        "--mix",
        "N2:1",
        "--t-end-s",
        "1e-10",
        "--samples",
        "1",
        "--format",
        "table",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("Estimated") && text.contains("admitted: false"));
    assert!(text.contains("Endpoint temperature / K"));
}

#[test]
fn selected_sensitivity_runs_the_shared_reactor_and_retains_all_perturbations() {
    let output = invoke(&[
        "reactor",
        "--mix",
        "N2:1",
        "--t-end-s",
        "1e-10",
        "--samples",
        "1",
        "--sensitivity",
        "--reactions",
        "cantera-h2o2-r10",
        "--quantity",
        "temperature_end",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = record(&output);
    let report = field(field(&value, "payload"), "sensitivity");
    assert_eq!(
        field(report, "kind").as_str(),
        Some("local_parametric_sensitivity")
    );
    assert_eq!(field(report, "evaluations").as_f64(), Some(4.0));
    assert_eq!(
        field(report, "statistical_uncertainty").as_bool(),
        Some(false)
    );
    let rows = field(report, "rows").as_arr().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        field(&rows[0], "reaction_id").as_str(),
        Some("cantera-h2o2-r10")
    );
    assert_eq!(field(&rows[0], "status").as_str(), Some("converged"));
    assert_eq!(field(&rows[0], "sensitivity").as_f64(), Some(0.0));
    assert_eq!(field(&rows[0], "perturbations").as_arr().unwrap().len(), 4);
}

fn volume_equilibrium(mode: &str, pressure: &str, entropy: Option<&str>) -> JsonValue {
    let mut args = vec![
        "equilibrate",
        "--mech",
        "gri30",
        "--mix",
        "CH4:1,O2:2,N2:7.52",
        "--mode",
        mode,
        "--t-k",
        "300",
        "--p-pa",
        pressure,
    ];
    if let Some(entropy) = entropy {
        args.extend(["--s-j-k", entropy]);
    }
    let output = invoke(&args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    record(&output)
}

fn finite_field(value: &JsonValue, key: &str) -> f64 {
    let value = field(value, key).as_f64().expect(key);
    assert!(value.is_finite());
    value
}

fn closed_residual(value: &JsonValue, key: &str) {
    let row = field(field(value, "conservation_residuals"), key);
    let tolerance = finite_field(row, "tolerance");
    assert!(tolerance > 0.0);
    assert!(finite_field(row, "value").abs() <= tolerance);
}

#[test]
fn uv_equilibrium_preserves_original_feed_energy_and_derived_volume() {
    let value = volume_equilibrium("uv", "101325", None);
    let payload = field(&value, "payload");
    let state = field(payload, "state");
    let volume = field(payload, "volume_equilibrium");
    let temperature = finite_field(state, "temperature_k");
    let pressure = finite_field(state, "pressure_pa");
    // A rigid chamber heats and pressurizes; an HP call with a renamed label
    // would fail both of these independent physical checks.
    assert!((2500.0..2700.0).contains(&temperature));
    assert!((8.0..10.0).contains(&(pressure / 101325.0)));
    let declared_volume = finite_field(volume, "declared_volume_m3");
    assert!((declared_volume / 0.2589730473515088 - 1.0).abs() < 1e-12);
    assert!((finite_field(state, "volume_m3") / declared_volume - 1.0).abs() <= 1e-11);
    assert!(finite_field(volume, "entropy_j_k") > 2700.0);
    assert!(finite_field(volume, "target_internal_energy_j") < 0.0);
    assert_eq!(field(volume, "target_entropy_j_k"), &JsonValue::Null);
    closed_residual(&value, "internal_energy_residual");
    closed_residual(&value, "relative_volume_residual");
    let conservation = field(&value, "conservation_residuals");
    assert!(conservation.get("entropy_residual").is_none());
    assert_eq!(
        field(field(conservation, "enthalpy_change"), "tolerance"),
        &JsonValue::Null
    );
    assert_eq!(field(&value, "claim_class").as_str(), Some("Estimated"));
    assert_eq!(field(&value, "admitted").as_bool(), Some(false));
}

#[test]
fn sv_equilibrium_reuses_uv_entropy_for_expansion_and_return() {
    let uv = volume_equilibrium("uv", "101325", None);
    let uv_payload = field(&uv, "payload");
    let uv_state = field(uv_payload, "state");
    let uv_volume = field(uv_payload, "volume_equilibrium");
    let entropy = finite_field(uv_volume, "entropy_j_k").to_string();
    // With fixed feed amounts and reference T, halving the declared reference
    // pressure specifies twice the chamber volume. Final pressure is solved.
    let expanded = volume_equilibrium("sv", "50662.5", Some(&entropy));
    let payload = field(&expanded, "payload");
    let state = field(payload, "state");
    let volume = field(payload, "volume_equilibrium");
    assert!(
        (finite_field(volume, "declared_volume_m3")
            / finite_field(uv_volume, "declared_volume_m3")
            - 2.0)
            .abs()
            < 1e-12
    );
    assert!((2200.0..2400.0).contains(&finite_field(state, "temperature_k")));
    assert!(finite_field(state, "temperature_k") < finite_field(uv_state, "temperature_k"));
    assert!(finite_field(state, "pressure_pa") < 0.5 * finite_field(uv_state, "pressure_pa"));
    assert_eq!(
        field(volume, "target_entropy_j_k"),
        field(uv_volume, "entropy_j_k")
    );
    assert_eq!(field(volume, "target_internal_energy_j"), &JsonValue::Null);
    assert!(
        finite_field(volume, "internal_energy_j") < finite_field(uv_volume, "internal_energy_j")
    );
    closed_residual(&expanded, "entropy_residual");
    closed_residual(&expanded, "relative_volume_residual");
    assert!(
        field(&expanded, "conservation_residuals")
            .get("internal_energy_residual")
            .is_none()
    );
    assert_eq!(
        field(
            field(
                field(&expanded, "conservation_residuals"),
                "enthalpy_change"
            ),
            "tolerance"
        ),
        &JsonValue::Null
    );

    let returned = volume_equilibrium("sv", "101325", Some(&entropy));
    let returned_state = field(field(&returned, "payload"), "state");
    assert!(
        (finite_field(returned_state, "temperature_k") / finite_field(uv_state, "temperature_k")
            - 1.0)
            .abs()
            < 1e-8
    );
    assert!(
        (finite_field(returned_state, "pressure_pa") / finite_field(uv_state, "pressure_pa") - 1.0)
            .abs()
            < 1e-8
    );
    assert_ne!(
        field(&expanded, "inputs_blake3"),
        field(&returned, "inputs_blake3")
    );
    closed_residual(&returned, "entropy_residual");
}

#[test]
fn sv_cold_fallback_and_signed_entropy_refusals_are_distinct() {
    let output = invoke(&[
        "equilibrate",
        "--mech",
        "gri30",
        "--mix",
        "N2:1",
        "--mode",
        "sv",
        "--t-k",
        "300",
        "--s-j-k",
        "191.692080774599",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = record(&output);
    let payload = field(&value, "payload");
    let state = field(payload, "state");
    assert!((finite_field(state, "temperature_k") - 300.0).abs() < 1e-8);
    assert!((finite_field(state, "pressure_pa") / 101325.0 - 1.0).abs() < 1e-10);
    let bracket = field(
        field(payload, "volume_equilibrium"),
        "product_temperature_bracket_k",
    )
    .as_arr()
    .unwrap();
    assert_eq!(bracket[0].as_f64(), Some(300.0));
    closed_residual(&value, "entropy_residual");
    closed_residual(&value, "relative_volume_residual");

    assert_refusal(
        &[
            "equilibrate",
            "--mix",
            "N2:1",
            "--mode",
            "sv",
            "--s-j-k",
            "-1e9",
        ],
        2,
        "FCHEM-CLM-OUT-OF-REGIME",
    );
    assert_refusal(
        &[
            "equilibrate",
            "--mix",
            "N2:1",
            "--mode",
            "sv",
            "--s-j-k",
            "NaN",
        ],
        1,
        "FCHEM-IO-SCHEMA-INVALID",
    );
    assert_refusal(
        &["equilibrate", "--mix", "N2:1", "--mode", "sv"],
        1,
        "FCHEM-IO-SCHEMA-INVALID",
    );
    assert_refusal(
        &[
            "equilibrate",
            "--mix",
            "N2:1",
            "--mode",
            "uv",
            "--s-j-k",
            "191",
        ],
        1,
        "FCHEM-IO-SCHEMA-INVALID",
    );
}
