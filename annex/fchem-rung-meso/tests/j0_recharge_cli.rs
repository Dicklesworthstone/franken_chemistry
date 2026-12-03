//! Native journey dispatch exercised against independent population controls.

#[allow(dead_code)]
#[path = "../examples/j0_recharge.rs"]
mod journey;

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn success(arguments: &[&str]) -> String {
    let result = journey::execute(&words(arguments));
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(!result.output.contains('\n'));
    assert!(result.output.starts_with('{') && result.output.ends_with('}'));
    assert!(result.output.contains(r#""schema":"fchem.recharge.v1""#));
    assert!(result.output.contains(r#""authority":"unadmitted""#));
    assert!(
        result
            .output
            .contains(r#""model_status":"Estimated","grants":[]"#)
    );
    result.output
}

fn interval(output: &str, name: &str) -> (f64, f64) {
    let marker = format!(r#""{name}":{{"lo":"#);
    let tail = output.split_once(&marker).unwrap().1;
    let (lo, tail) = tail.split_once(',').unwrap();
    let tail = tail.strip_prefix(r#""hi":"#).unwrap();
    let (hi, _) = tail.split_once(',').unwrap();
    (lo.parse().unwrap(), hi.parse().unwrap())
}

fn encloses(output: &str, name: &str, expected: f64) {
    let (lo, hi) = interval(output, name);
    assert!(
        lo <= expected && hi >= expected,
        "{name} [{lo}, {hi}] misses {expected}"
    );
}

fn mean_instantaneous(time: f64, small_induction_time: f64) -> f64 {
    0.5 * (-(-time / 60.0).exp_m1()) + 0.5 * (-(-time / small_induction_time).exp_m1())
}

#[test]
fn default_journey_preserves_the_two_populations_sources_and_separate_states() {
    let output = success(&[]);
    let expected = mean_instantaneous(600.0, 7500.0);
    encloses(&output, "recovered_latent_fraction", expected);
    encloses(&output, "uncrystallized_latent_fraction", 1.0 - expected);
    encloses(&output, "released", 1000.0 * expected);
    encloses(&output, "unrecovered", 1000.0 * (1.0 - expected));
    encloses(&output, "closure_residual", 0.0);
    assert_eq!(
        output.matches(r#""latent_capacity_share":"1/2""#).count(),
        2
    );
    assert!(output.contains(r#""name":"large""#));
    assert!(output.contains(r#""name":"small""#));
    assert!(output.contains(r#""retained_core_reservoirs":null"#));
    assert!(output.contains(r#""integrity_status":"unidentified""#));
    assert!(output.contains(r#""physical_recharge_claim":"Indeterminate""#));
    assert!(output.contains(r#""cycle_correlation":"unidentified""#));
    assert!(!output.contains(r#""origin":"measurement""#));
    assert!(!output.contains(r#""origin":"user-declared specification""#));
    for source in [
        "synthetic size class",
        "same core and shell; no nucleant; cycle_index=0; initially fully remelted",
        "synthetic rate at 5 micrometers",
        "synthetic absent nucleant contribution",
        "illustrative low-loading latent feedback",
        "illustrative fast core shell matrix equilibration",
        "illustrative small-ratio tolerances, not admission",
        "synthetic isothermal hold",
        "selected illustrative hold",
        "synthetic initial latent capacity",
    ] {
        assert!(output.contains(source), "missing source {source}");
    }
}

#[test]
fn surface_option_changes_small_capsule_scaling_and_recharge_without_changing_capacity() {
    let volume = success(&[]);
    let surface = success(&["--surface"]);
    encloses(
        &surface,
        "recovered_latent_fraction",
        mean_instantaneous(600.0, 1500.0),
    );
    assert!(volume.contains(r#""hazard":{"lo":"1/7500","hi":"1/7500""#));
    assert!(surface.contains(r#""hazard":{"lo":"1/1500","hi":"1/1500""#));
    assert!(surface.contains(r#""initial_capacity":{"quantity":{"lo":"1000","hi":"1000""#));
    let (_, volume_hi) = interval(&volume, "recovered_latent_fraction");
    let (surface_lo, _) = interval(&surface, "recovered_latent_fraction");
    assert!(surface_lo > volume_hi + 0.12);
}

#[test]
fn finite_growth_changes_crystallization_but_preserves_nucleation_survival() {
    let instantaneous = success(&["--time", "60"]);
    let finite = success(&["--time=60", "--growth-seconds=30"]);
    let each = |rate: f64| 1.0 + (-rate * 30.0).exp() * (-rate * 30.0).exp_m1() / (rate * 30.0);
    let expected = 0.5 * each(1.0 / 60.0) + 0.5 * each(1.0 / 7500.0);
    encloses(&finite, "recovered_latent_fraction", expected);
    assert!(finite.contains(r#""kind":"linear""#));
    assert!(finite.contains("synthetic finite growth"));
    assert_eq!(
        interval(&finite, "never_nucleated_latent_fraction"),
        interval(&instantaneous, "never_nucleated_latent_fraction")
    );
    assert!(
        interval(&finite, "recovered_latent_fraction").1
            < interval(&instantaneous, "recovered_latent_fraction").0
    );
    assert_eq!(finite, success(&["--growth-seconds", "30", "--time", "60"]));
    let combined = success(&["--surface", "--growth-seconds", "30", "--time", "60"]);
    encloses(
        &combined,
        "recovered_latent_fraction",
        0.5 * each(1.0 / 60.0) + 0.5 * each(1.0 / 1500.0),
    );
}

#[test]
fn exact_hold_values_and_declared_endpoints_reach_the_population_unchanged() {
    let half_second = success(&["--time", "1/2"]);
    assert!(half_second.contains(r#""hold":{"quantity":{"lo":"1/2","hi":"1/2","unit":"s"}"#));
    encloses(
        &half_second,
        "recovered_latent_fraction",
        mean_instantaneous(0.5, 7500.0),
    );
    encloses(&success(&["--time", "0"]), "recovered_latent_fraction", 0.0);
    encloses(
        &success(&["--time", "30000"]),
        "recovered_latent_fraction",
        mean_instantaneous(30000.0, 7500.0),
    );
    let seven_hours = success(&["--time", "25200"]);
    encloses(
        &seven_hours,
        "recovered_latent_fraction",
        mean_instantaneous(25200.0, 7500.0),
    );
    assert!(interval(&seven_hours, "recovered_latent_fraction").0 > 0.98);
}

#[test]
fn invalid_physical_queries_propagate_typed_refusals_without_partial_results() {
    for arguments in [
        vec!["--time", "30001"],
        vec!["--time", "60001/2"],
        vec!["--time", "-1"],
        vec!["--growth-seconds", "0"],
        vec!["--growth-seconds", "-30"],
    ] {
        let result = journey::execute(&words(&arguments));
        assert_eq!(result.exit_code, 2, "{}", result.output);
        assert!(result.output.contains("FCHEM-RUNG-OUT-OF-DOMAIN"));
        assert!(result.output.contains(r#""schema":"fchem.refusal.v1""#));
        assert!(result.output.contains("next_actions"));
        assert!(!result.output.contains("recovered_latent_fraction"));
        assert!(!result.output.contains('\n'));
    }
}

#[test]
fn malformed_duplicate_or_unsupported_options_cannot_rewrite_the_fixture() {
    for arguments in [
        vec!["--time"],
        vec!["--growth-seconds"],
        vec!["--time="],
        vec!["--time", "NaN"],
        vec!["--surface=false"],
        vec!["--surface", "--surface"],
        vec!["--time", "60", "--time=600"],
        vec!["--growth-seconds", "30", "--growth-seconds=60"],
        vec!["--volume-rate", "1000"],
        vec!["--help", "--time", "60"],
    ] {
        let result = journey::execute(&words(&arguments));
        assert_eq!(result.exit_code, 2, "{arguments:?}: {}", result.output);
        assert!(result.output.contains(r#""schema":"fchem.refusal.v1""#));
        assert!(!result.output.contains("recovered_latent_fraction"));
    }
}

#[test]
fn intake_limits_apply_before_dispatch_and_help_is_one_json_record() {
    for arguments in [
        vec!["--surface".to_owned(); 4097],
        vec!["--time".to_owned(), "1".repeat(2049)],
        vec!["x".repeat(1024); 257],
    ] {
        let result = journey::execute(&arguments);
        assert_eq!(result.exit_code, 2);
        assert!(result.output.contains("input envelope"));
        assert!(!result.output.contains("recovered_latent_fraction"));
        assert!(!result.output.contains('\n'));
    }
    for flag in ["--help", "-h"] {
        let help = journey::execute(&words(&[flag]));
        assert_eq!(help.exit_code, 0);
        assert!(!help.output.contains('\n'));
        assert!(
            help.output
                .contains(r#""schema":"fchem.recharge.journey.help.v1""#)
        );
        assert!(help.output.contains("--surface"));
        assert!(help.output.contains("--growth-seconds"));
        assert!(help.output.contains("--time"));
        assert!(help.output.contains(r#""authority":"unadmitted""#));
    }
}
