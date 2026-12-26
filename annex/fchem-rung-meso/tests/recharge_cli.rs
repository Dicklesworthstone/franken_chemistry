use fchem_rung_meso::cli::recharge as cli;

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

/// 17 to 27 °C is 290.15 to 300.15 K. No result depends on the temperature, only on whether it lies in the domains, so
/// the answer would look the same.
#[test]
fn temperatures_in_celsius_are_refused_and_named() {
    let refused = |args: &[String], flag: &str, fix: &str| {
        let outcome = cli::execute(args);
        assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
        for text in ["FCHEM-RUNG-OUT-OF-DOMAIN", &format!("{flag}: "), fix] {
            assert!(outcome.output.contains(text), "{text}: {}", outcome.output);
        }
    };
    let domains = ["--rate-temperature-domain", "--thermal-temperature-domain"];
    for flag in domains {
        let mut args = fixture();
        replace(&mut args, flag, "17", "27");
        refused(&args, flag, "17 to 27 °C is 290.15 to 300.15 K");
    }
    let mut args = fixture();
    replace(&mut args, "--temperature-k", "22", "22");
    refused(&args, "--temperature-k", "22 °C is 295.15 K");
    let mut args = fixture();
    let growth = args.iter().position(|v| v == "--growth").unwrap();
    args.splice(
        growth + 1..growth + 2,
        words(&["linear", "1", "1", "illustrative", "growth", "17", "27"]),
    );
    refused(&args, "--growth linear", "17 to 27 °C is");
    // The coldest range that is taken.
    let mut args = fixture();
    for flag in domains {
        replace(&mut args, flag, "100", "150");
    }
    replace(&mut args, "--temperature-k", "150", "150");
    success(&args);
}

/// A class of 5 µm beside a reference in metres would crystallize 10^18 times as fast: a full recharge, from a slip.
#[test]
fn radii_in_micrometres_are_refused_and_named() {
    let class = |args: &mut [String], metres: &str| {
        let at = args.iter().position(|v| v == "--class").unwrap();
        assert_eq!(args[at + 3..at + 5], ["0.000005", "0.000005"]);
        args[at + 3..at + 5].fill(metres.into());
    };
    let refused = |args: &[String], flag: &str| {
        let outcome = cli::execute(args);
        assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
        for text in [
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            &format!("{flag}: a radius of 5 m is too large"),
            "5 µm is 0.000005 m, and 5 mm is 0.005 m",
        ] {
            assert!(outcome.output.contains(text), "{text}: {}", outcome.output);
        }
    };
    let mut args = fixture();
    replace(&mut args, "--rate-radius-domain", "0.000001", "5");
    refused(&args, "--rate-radius-domain");
    let mut args = fixture();
    class(&mut args, "5");
    refused(&args, "--class");
    let mut args = fixture();
    let at = args
        .iter()
        .position(|v| v == "--reference-radius-m")
        .unwrap();
    args[at + 1] = "5".into();
    refused(&args, "--reference-radius-m");
    // The largest that is taken.
    let mut args = fixture();
    class(&mut args, "0.01");
    replace(&mut args, "--rate-radius-domain", "0.000001", "0.01");
    success(&args);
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

/// fc-bd-001-bjr4l: a temperature, radius or hold outside its declared domain was refused as "the entire temperature
/// support must lie within its declared domain", without the value, the domain or which of the domains it was.
#[test]
fn a_value_outside_its_declared_domain_is_named_with_the_domain() {
    // An option and the two ends of its new range.
    type Change = (&'static str, &'static str, &'static str);
    let cases: [(&[Change], &str); 4] = [
        (
            &[("--temperature-k", "310", "310")],
            "the thermal-limit temperature of 310 K extends outside its declared domain of 290 to 300 K",
        ),
        (
            &[
                ("--rate-temperature-domain", "290", "296"),
                ("--temperature-k", "295", "298"),
            ],
            "the rate-card temperature of 295 to 298 K extends outside its declared domain of 290 to 296 K",
        ),
        (
            &[("--time-s", "0", "30001")],
            "the hold duration of 0 to 30001 s extends outside its declared domain of 0 to 30000 s",
        ),
        (
            &[("--rate-radius-domain", "0.000002", "0.000005")],
            "the capsule radius of 0.000001 m extends outside its declared domain of 0.000002 to 0.000005 m",
        ),
    ];
    for (changes, said) in cases {
        let mut args = fixture();
        for (flag, low, high) in changes {
            replace(&mut args, flag, low, high);
        }
        let outcome = cli::execute(&args);
        assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
        assert!(
            outcome.output.contains("FCHEM-RUNG-OUT-OF-DOMAIN"),
            "{}",
            outcome.output
        );
        assert!(outcome.output.contains(said), "{said}: {}", outcome.output);
    }
}

/// fc-bd-001-4d3ld: the feedback-ratio refusal names the typed value, the declared limit and
/// `fchem meso coupled-recharge`.
#[test]
fn latent_feedback_ratio_refusal_names_value_limit_and_coupled_command() {
    let feedback_action = "Use `fchem meso coupled-recharge` to calculate how the heat of freezing warms the capsules, use a coupled capsule/matrix thermal provider, or measure the ratios at this specimen mass, shell resistance and operating boundary.";

    let mut args = fixture();
    replace(&mut args, "--feedback-ratio", "0", "0.011");
    let outcome = cli::execute(&args);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    assert!(
        outcome
            .output
            .contains(r#""code":"FCHEM-RUNG-OUT-OF-DOMAIN""#),
        "{}",
        outcome.output
    );
    assert!(
        outcome.output.contains(
            r#""reason":"the latent-feedback ratio of 0 to 0.011 exceeds its declared limit of 0.01""#
        ),
        "{}",
        outcome.output
    );
    assert!(
        outcome
            .output
            .contains(&format!(r#""next_actions":["{feedback_action}"]"#)),
        "{}",
        outcome.output
    );

    let mut args = fixture();
    replace(&mut args, "--feedback-ratio", "0.011", "0.011");
    let outcome = cli::execute(&args);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    assert!(
        outcome.output.contains(
            r#""reason":"the latent-feedback ratio of 0.011 exceeds its declared limit of 0.01""#
        ),
        "{}",
        outcome.output
    );
}

/// fc-bd-001-4d3ld: the relaxation-ratio refusal names the typed value and the declared limit.
#[test]
fn thermal_relaxation_ratio_refusal_names_value_and_limit() {
    let relaxation_action = "Use a coupled capsule/matrix thermal provider or measure the ratios at this specimen mass, shell resistance and operating boundary.";

    let mut args = fixture();
    replace(&mut args, "--relaxation-ratio", "0", "0.011");
    let outcome = cli::execute(&args);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    assert!(
        outcome
            .output
            .contains(r#""code":"FCHEM-RUNG-OUT-OF-DOMAIN""#),
        "{}",
        outcome.output
    );
    assert!(
        outcome.output.contains(
            r#""reason":"the thermal-relaxation ratio of 0 to 0.011 exceeds its declared limit of 0.01""#
        ),
        "{}",
        outcome.output
    );
    assert!(
        outcome
            .output
            .contains(&format!(r#""next_actions":["{relaxation_action}"]"#)),
        "{}",
        outcome.output
    );
}

/// fc-bd-001-4d3ld: the reference-radius refusal names the typed value and the declared radius domain.
#[test]
fn reference_radius_refusal_names_value_and_domain() {
    let radius_action = "Use a rate card whose reference and queried capsule radii are supported.";

    let mut args = fixture();
    let at = args
        .iter()
        .position(|v| v == "--reference-radius-m")
        .unwrap();
    args[at + 1] = "0.0000055".into();
    let outcome = cli::execute(&args);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    assert!(
        outcome
            .output
            .contains(r#""code":"FCHEM-RUNG-OUT-OF-DOMAIN""#),
        "{}",
        outcome.output
    );
    assert!(
        outcome.output.contains(
            r#""reason":"the reference radius of 0.0000055 m is outside the rate card's declared radius domain of 0.000001 to 0.000005 m""#
        ),
        "{}",
        outcome.output
    );
    assert!(
        outcome
            .output
            .contains(&format!(r#""next_actions":["{radius_action}"]"#)),
        "{}",
        outcome.output
    );

    let mut args = fixture();
    replace(&mut args, "--rate-radius-domain", "0.000005", "0.000005");
    let at = args
        .iter()
        .position(|v| v == "--reference-radius-m")
        .unwrap();
    args[at + 1] = "0.0000055".into();
    let outcome = cli::execute(&args);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    assert!(
        outcome.output.contains(
            r#""reason":"the reference radius of 0.0000055 m is outside the rate card's declared radius domain of 0.000005 m""#
        ),
        "{}",
        outcome.output
    );
}

#[test]
fn thermal_ratios_and_reference_radius_at_their_limits_are_answered() {
    for (flag, lo, hi) in [
        ("--feedback-ratio", "0", "0.01"),
        ("--feedback-ratio", "0.01", "0.01"),
        ("--relaxation-ratio", "0", "0.01"),
        ("--relaxation-ratio", "0.01", "0.01"),
    ] {
        let mut args = fixture();
        replace(&mut args, flag, lo, hi);
        success(&args);
    }
    for radius in ["0.000001", "0.000005"] {
        let mut args = fixture();
        let at = args
            .iter()
            .position(|v| v == "--reference-radius-m")
            .unwrap();
        args[at + 1] = radius.into();
        success(&args);
    }
}
