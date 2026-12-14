#![forbid(unsafe_code)]
#[allow(dead_code)]
#[path = "../examples/finite_bath_recharge.rs"]
mod cli;

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}
fn quantity(args: &mut Vec<String>, flag: &str, value: &str, source: &str) {
    args.extend(words(&[flag, value, value, "illustrative", source]));
}
fn command() -> Vec<String> {
    let mut args = Vec::new();
    quantity(
        &mut args,
        "--bath-capacity-j-k",
        "3",
        "SYNTHETIC receiver sensible capacity",
    );
    quantity(
        &mut args,
        "--bath-initial-temperature-k",
        "290",
        "SYNTHETIC initial receiver reading",
    );
    args.extend(words(&[
        "--bath-temperature-domain",
        "280",
        "320",
        "--bath-assumption",
        "SYNTHETIC isolated well-mixed receiver; no phase change",
        "--contact-stage",
        "contact",
        "10",
        "10",
        "illustrative",
        "SYNTHETIC contact duration",
        "0.5",
        "0.5",
        "illustrative",
        "SYNTHETIC specimen-to-receiver conductance",
        "--population",
        "--initial-state",
        "fully-remelted",
        "--growth",
        "instantaneous",
    ]));
    quantity(
        &mut args,
        "--heat-capacity-j-k",
        "2",
        "SYNTHETIC specimen sensible capacity",
    );
    quantity(
        &mut args,
        "--initial-temperature-k",
        "300",
        "SYNTHETIC supercooled specimen",
    );
    quantity(
        &mut args,
        "--melting-onset-k",
        "330",
        "SYNTHETIC melting onset",
    );
    quantity(
        &mut args,
        "--relaxation-ratio",
        "0.001",
        "SYNTHETIC fast specimen internal relaxation",
    );
    quantity(
        &mut args,
        "--crystallization-energy-j",
        "5",
        "SYNTHETIC separate crystallization heat",
    );
    args.extend(words(&[
        "--temperature-domain",
        "280",
        "320",
        "--relaxation-limit",
        "0.01",
        "--thermal-assumption",
        "SYNTHETIC constant sensible capacity and common specimen temperature",
        "--energy-allocation",
        "SYNTHETIC all exotherm belongs to one conserved class",
        "--controls",
        "1",
        "0.0000001",
        "0.00000001",
        "0.00000001",
        "0.0000001",
        "1000000",
        "--class",
        "one",
        "1",
        "0.000005",
        "0.000005",
        "illustrative",
        "SYNTHETIC radius",
        "SYNTHETIC intact capsule",
        "--hazard",
        "one",
        "0.000005",
        "300",
        "300",
        "illustrative",
        "SYNTHETIC reference T",
        "10",
        "10",
        "illustrative",
        "SYNTHETIC rate scale",
        "280",
        "320",
        "0.0000001",
        "0.00001",
        "SYNTHETIC exponential hazard",
        "--volume-rate",
        "one",
        "0",
        "0",
        "illustrative",
        "SYNTHETIC inactive control",
        "--surface-rate",
        "one",
        "0",
        "0",
        "illustrative",
        "SYNTHETIC absent surface contribution",
        "--nucleant-rate",
        "one",
        "0",
        "0",
        "illustrative",
        "SYNTHETIC absent nucleant contribution",
    ]));
    args
}
fn at(args: &[String], flag: &str) -> usize {
    args.iter().position(|word| word == flag).unwrap()
}
fn number(output: &str, field: &str) -> f64 {
    let (_, tail) = output.split_once(&format!("\"{field}\":")).unwrap();
    tail.split([',', '}']).next().unwrap().parse().unwrap()
}
fn refused(args: &[String], reason: &str) {
    let out = cli::execute(args);
    assert_eq!(out.exit_code, 2, "{}", out.output);
    assert!(out.output.contains(reason), "{}", out.output);
    assert!(
        !out.output
            .contains("\"schema\":\"fchem.finite-bath-recharge.v1\""),
        "no partial completed history"
    );
}
#[test]
fn receiver_cli_matches_independent_two_body_heat_exchange_and_preserves_sources() {
    let args = command();
    let out = cli::execute(&args);
    assert_eq!(out.exit_code, 0, "{}", out.output);
    let delta = 10.0 * (-0.5_f64 * (1.0 / 2.0 + 1.0 / 3.0) * 10.0).exp();
    let specimen = 294.0 + 0.6 * delta;
    let bath = 294.0 - 0.4 * delta;
    assert!((number(&out.output, "temperature_k") - specimen).abs() < 1e-9);
    assert!((number(&out.output, "bath_temperature_k") - bath).abs() < 1e-9);
    assert!(number(&out.output, "bath_energy_residual_j").abs() < 1e-7);
    assert!(number(&out.output, "joint_energy_residual_j").abs() < 1e-7);
    assert_eq!(
        number(&out.output, "released_crystallization_energy_j"),
        0.0
    );
    assert_eq!(
        number(&out.output, "remaining_crystallization_energy_j"),
        5.0
    );
    for phrase in [
        "SYNTHETIC receiver sensible capacity",
        "SYNTHETIC initial receiver reading",
        "SYNTHETIC separate crystallization heat",
        "SYNTHETIC specimen-to-receiver conductance",
        "\"model_status\":\"Estimated\"",
        "\"admitted\":false",
        "\"grants\":[]",
        "\"physical_uncertainty_enclosure\":false",
    ] {
        assert!(out.output.contains(phrase), "{phrase}: {}", out.output);
    }
    assert!(!out.output.contains('\n'));
    println!(
        "FINITE_BATH_ARGS_JSON=[{}]",
        args.iter()
            .map(|value| cli::bound_pu::design::string(value))
            .collect::<Vec<_>>()
            .join(",")
    );
}
#[test]
fn receiver_cli_adds_latent_heat_to_the_thermal_pair_and_keeps_remaining_inventory() {
    let mut args = command();
    let rate = at(&args, "--volume-rate");
    args[rate + 2] = "1/60".into();
    args[rate + 3] = "1/60".into();
    let out = cli::execute(&args);
    assert_eq!(out.exit_code, 0, "{}", out.output);
    let released = number(&out.output, "released_crystallization_energy_j");
    let remaining = number(&out.output, "remaining_crystallization_energy_j");
    let body = number(&out.output, "sensible_energy_change_j");
    let bath = number(&out.output, "bath_sensible_energy_change_j");
    assert!(released > 0.0 && released < 5.0);
    assert!((released + remaining - 5.0).abs() < 1e-10);
    assert!((body + bath - released).abs() < 1e-7);
}
#[test]
fn receiver_cli_help_and_required_inputs_are_explicit() {
    let help = cli::execute(&words(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert!(help.output.contains("--contact-stage"));
    assert!(help.output.contains("--bath-capacity-j-k"));
    assert!(help.output.contains("same receiver"));
    for (flag, count) in [
        ("--bath-capacity-j-k", 4),
        ("--bath-initial-temperature-k", 4),
        ("--bath-temperature-domain", 2),
        ("--bath-assumption", 1),
        ("--controls", 6),
    ] {
        let mut args = command();
        let index = at(&args, flag);
        args.drain(index..index + count + 1);
        refused(&args, flag);
    }
}
#[test]
fn receiver_cli_refuses_shadow_baths_ambiguous_capacity_and_duplicate_inputs() {
    let mut args = command();
    args.extend(words(&[
        "--stage",
        "reset",
        "10",
        "10",
        "illustrative",
        "duration",
        "290",
        "290",
        "illustrative",
        "unphysical reset",
        "0.5",
        "0.5",
        "illustrative",
        "conductance",
    ]));
    refused(&args, "cannot accept --stage");
    let mut args = command();
    args[2] = "4".into();
    refused(&args, "FCHEM-");
    let mut args = command();
    let delimiter = at(&args, "--population");
    args.splice(
        delimiter..delimiter,
        words(&["--bath-capacity-j-k", "3", "3", "illustrative", "duplicate"]),
    );
    refused(&args, "--bath-capacity-j-k");
    let mut args = command();
    args.splice(0..0, words(&["--bath-replacement", "1"]));
    refused(&args, "unknown finite-bath");
}
#[test]
fn receiver_cli_preserves_option_like_source_text_without_resetting_state() {
    let mut args = command();
    args[4] = "--population".into();
    let out = cli::execute(&args);
    assert_eq!(out.exit_code, 0, "{}", out.output);
    assert!(out.output.contains("\"source\":\"--population\""));
}
#[test]
fn receiver_cli_refuses_a_late_invalid_stage_without_a_completed_prefix() {
    let mut args = command();
    let delimiter = at(&args, "--population");
    args.splice(
        delimiter..delimiter,
        words(&[
            "--contact-stage",
            "bad",
            "10",
            "10",
            "illustrative",
            "later duration",
            "-1",
            "-1",
            "illustrative",
            "unphysical negative conductance",
        ]),
    );
    refused(&args, "FCHEM-");
}
