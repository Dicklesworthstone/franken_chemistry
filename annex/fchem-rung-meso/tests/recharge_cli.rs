#[allow(dead_code)]
#[path = "../examples/recharge.rs"]
mod cli;

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_owned()).collect()
}
fn quantity(args: &mut Vec<String>, flag: &str, low: &str, high: &str, source: &str) {
    args.extend(words(&[flag, low, high, "illustrative", source]));
}
fn fixture() -> Vec<String> {
    let mut args = words(&[
        "--class",
        "large",
        "1/2",
        "0.000005",
        "0.000005",
        "illustrative",
        "synthetic large class",
        "core A shell B nucleant C",
        "0",
        "--class",
        "small",
        "1/2",
        "0.000001",
        "0.000001",
        "illustrative",
        "synthetic small class",
        "core A shell B nucleant C",
        "0",
        "--reference-radius-m",
        "0.000005",
        "--rate-temperature-domain",
        "290",
        "300",
        "--rate-radius-domain",
        "0.000001",
        "0.000005",
        "--growth",
        "instantaneous",
        "--driving-temperature",
        "core",
        "--thermal-temperature-domain",
        "290",
        "300",
        "--thermal-hold-domain",
        "0",
        "30000",
        "--thermal-limits",
        "0.01",
        "0.01",
        "illustrative thermal regime",
    ]);
    quantity(
        &mut args,
        "--volume-rate",
        "1/60",
        "1/60",
        "volume-rate source",
    );
    quantity(&mut args, "--surface-rate", "0", "0", "surface-rate source");
    quantity(
        &mut args,
        "--nucleant-rate",
        "0",
        "0",
        "nucleant-rate source",
    );
    quantity(
        &mut args,
        "--feedback-ratio",
        "0.001",
        "0.002",
        "feedback derivation",
    );
    quantity(
        &mut args,
        "--relaxation-ratio",
        "0.001",
        "0.002",
        "relaxation derivation",
    );
    quantity(
        &mut args,
        "--temperature-k",
        "295",
        "295",
        "hold temperature",
    );
    quantity(&mut args, "--time-s", "600", "600", "selected hold");
    quantity(
        &mut args,
        "--latent-capacity-j",
        "1000",
        "1000",
        "initial latent capacity",
    );
    args
}
fn replace(args: &mut [String], flag: &str, low: &str, high: &str) {
    let index = args.iter().position(|s| s == flag).unwrap();
    args[index + 1] = low.into();
    args[index + 2] = high.into();
}
fn success(args: &[String]) -> String {
    let outcome = cli::execute(args);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert!(!outcome.output.contains('\n'));
    assert!(outcome.output.contains(r#""authority":"unadmitted""#));
    assert!(
        outcome
            .output
            .contains(r#""model_status":"Estimated","grants":[]"#)
    );
    outcome.output
}
fn interval(output: &str, name: &str) -> (f64, f64) {
    let marker = format!(r#""{name}":{{"lo":"#);
    let tail = output.split_once(&marker).unwrap().1;
    let (lo, tail) = tail.split_once(',').unwrap();
    let tail = tail.strip_prefix(r#""hi":"#).unwrap();
    let (hi, _) = tail.split_once(',').unwrap();
    (lo.parse().unwrap(), hi.parse().unwrap())
}

#[test]
fn recharge_command_reports_population_sources_tail_and_latent_ledger() {
    let output = success(&fixture());
    let (lo, hi) = interval(&output, "recovered_latent_fraction");
    let expected = 0.5 * (1.0 - (-10.0_f64).exp()) + 0.5 * (1.0 - (-0.08_f64).exp());
    assert!(lo <= expected && hi >= expected);
    assert!(hi - lo < 1e-10);
    for source in [
        "synthetic large class",
        "synthetic small class",
        "volume-rate source",
        "surface-rate source",
        "nucleant-rate source",
        "feedback derivation",
        "relaxation derivation",
        "initial latent capacity",
    ] {
        assert!(output.contains(source), "missing source {source}");
    }
    for key in [
        "survival",
        "crystallized_fraction",
        "uncrystallized_fraction",
        "released",
        "unrecovered",
        "closure_residual",
        "quenched_mean",
        "annealed_mean",
    ] {
        assert!(output.contains(&format!("\"{key}\":")));
    }
    assert!(output.contains(r#""retained_core_reservoirs":null"#));
    assert!(output.contains(r#""integrity_status":"unidentified""#));
    assert!(output.contains(r#""physical_recharge_claim":"Indeterminate""#));
}

#[test]
fn finite_growth_is_applied_after_nucleation_and_keeps_its_domain() {
    let mut args = fixture();
    let index = args.iter().position(|v| v == "--growth").unwrap();
    args.splice(
        index + 1..index + 2,
        words(&[
            "linear",
            "30",
            "30",
            "illustrative",
            "growth source",
            "290",
            "300",
        ]),
    );
    replace(&mut args, "--time-s", "60", "60");
    let output = success(&args);
    assert!(output.contains("growth source"));
    let (lo, hi) = interval(&output, "recovered_latent_fraction");
    assert!(lo > 0.25 && hi < 0.27);
    let growth = args.iter().position(|v| v == "--growth").unwrap();
    args[growth + 6] = "296".into();
    let refused = cli::execute(&args);
    assert_eq!(refused.exit_code, 2);
    assert!(refused.output.contains("FCHEM-RUNG-OUT-OF-DOMAIN"));
}

#[test]
fn recharge_refuses_thermal_feedback_relaxation_and_extrapolation() {
    for (flag, lo, hi) in [
        ("--feedback-ratio", "0", "5"),
        ("--relaxation-ratio", "0", "1"),
        ("--temperature-k", "289", "295"),
        ("--time-s", "0", "30001"),
    ] {
        let mut args = fixture();
        replace(&mut args, flag, lo, hi);
        let outcome = cli::execute(&args);
        assert_eq!(outcome.exit_code, 2, "{flag}: {}", outcome.output);
        assert!(outcome.output.contains("FCHEM-RUNG-OUT-OF-DOMAIN"));
        assert!(outcome.output.contains("next_actions"));
        assert!(!outcome.output.contains("recovered_latent_fraction"));
    }
}

#[test]
fn help_is_json_and_missing_duplicate_or_unsupported_arguments_refuse() {
    let help = cli::execute(&words(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert!(help.output.contains("fchem.recharge.help.v1"));
    for args in [vec![], words(&["--unknown"]), words(&["--class", "name"])] {
        let result = cli::execute(&args);
        assert_eq!(result.exit_code, 2);
        assert!(result.output.contains("fchem.refusal.v1"));
        assert!(!result.output.contains('\n'));
    }
    let mut args = fixture();
    args.extend(words(&["--driving-temperature", "matrix"]));
    assert_eq!(cli::execute(&args).exit_code, 2);
    let mut args = fixture();
    let index = args
        .iter()
        .position(|v| v == "--driving-temperature")
        .unwrap();
    args[index + 1] = "ambient".into();
    assert_eq!(cli::execute(&args).exit_code, 2);
}

#[test]
fn cli_escapes_sources_and_does_not_relabel_illustrations_as_measurements() {
    let mut args = fixture();
    let index = args.iter().position(|v| v == "--volume-rate").unwrap();
    args[index + 4] = "source \"κ\"\nrevision\\2".into();
    let output = success(&args);
    assert!(!output.contains('\n'));
    assert!(output.contains(r#"source \"κ\"\nrevision\\2"#));
    assert!(output.contains(r#""origin":"illustrative""#));
    assert!(!output.contains(r#""origin":"measurement""#));
}

#[test]
fn nonclosed_or_duplicate_classes_refuse_without_renormalizing() {
    let mut args = fixture();
    args[2] = "3/4".into();
    let result = cli::execute(&args);
    assert_eq!(result.exit_code, 2);
    assert!(result.output.contains("sum exactly to one"));
    let mut args = fixture();
    let second = args
        .iter()
        .enumerate()
        .filter(|(_, v)| v.as_str() == "--class")
        .nth(1)
        .unwrap()
        .0;
    args[second + 1] = "large".into();
    assert_eq!(cli::execute(&args).exit_code, 2);
}
