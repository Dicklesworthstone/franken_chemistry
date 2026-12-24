use fchem_rung_meso::cli::recharge_history as cli;

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_owned()).collect()
}
fn success(arguments: &[&str]) -> String {
    let result = cli::execute(&words(arguments));
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(!result.output.contains('\n'));
    assert!(
        result
            .output
            .contains(r#""schema":"fchem.recharge-history.v1""#)
    );
    assert!(result.output.contains(
        r#""authority":"unadmitted","admitted":false,"model_status":"Estimated","grants":[]"#
    ));
    result.output
}
fn interval(output: &str, field: &str) -> (f64, f64) {
    let marker = format!(r#""{field}":{{"lo":"#);
    let tail = output.split_once(&marker).unwrap().1;
    let (lo, tail) = tail.split_once(',').unwrap();
    let (hi, _) = tail
        .strip_prefix(r#""hi":"#)
        .unwrap()
        .split_once(',')
        .unwrap();
    (lo.parse().unwrap(), hi.parse().unwrap())
}
fn encloses(output: &str, field: &str, value: f64) {
    let (lo, hi) = interval(output, field);
    assert!(
        lo <= value && value <= hi,
        "{field}: [{lo}, {hi}] misses {value}"
    );
}
fn final_record(output: &str) -> &str {
    output.split_once(r#""final":{"#).unwrap().1
}

#[test]
fn default_history_preserves_chronology_sources_unknown_integrity_and_growth_memory() {
    let output = success(&[]);
    for text in [
        r#""label":"warm""#,
        r#""label":"cool""#,
        r#""elapsed_s":"120""#,
        "synthetic warm-stage temperature, timing and reference hazard",
        "synthetic cool-stage temperature, timing and reference hazard",
        "synthetic fixed growth duration across the entire history",
        "synthetic fast relaxation at each prescribed boundary",
        "initially fully remelted; no later remelt",
        r#""physical_recharge_claim":"Indeterminate""#,
        r#""cycle_correlation":"unidentified""#,
        r#""retained_core_reservoirs":null"#,
    ] {
        assert!(output.contains(text), "missing {text}");
    }
    assert!(output.find(r#""label":"warm""#).unwrap() < output.find(r#""label":"cool""#).unwrap());
    assert!(output.contains(r#""cumulative_hazard":{"lo":"5/2","hi":"5/2""#));
    assert!(output.contains(r#""cumulative_hazard":{"lo":"1/50","hi":"1/50""#));
    let instant = success(&["--instantaneous"]);
    let expected = 0.5 * -(-2.5_f64).exp_m1() + 0.5 * -(-0.02_f64).exp_m1();
    encloses(
        final_record(&instant),
        "recovered_latent_fraction",
        expected,
    );
    assert!(interval(final_record(&output), "recovered_latent_fraction").1 < expected);
    assert_eq!(
        interval(final_record(&output), "never_nucleated_latent_fraction"),
        interval(final_record(&instant), "never_nucleated_latent_fraction")
    );
}

#[test]
fn explicit_stages_replace_defaults_and_retain_exact_durations_and_escaped_sources() {
    let output = success(&[
        "--stage",
        "z_first",
        "1/2",
        "295",
        "295",
        "1",
        "1",
        "first \"quoted\" source",
        "--stage",
        "a_second",
        "3/2",
        "294",
        "294",
        "0",
        "0",
        "second source",
        "--growth-seconds",
        "1",
        "1",
        "same growth law across both stages",
        "--latent-capacity-j",
        "900",
        "1100",
        "independent initial capacity",
    ]);
    assert!(!output.contains("synthetic warm-stage"));
    assert!(
        output.find(r#""label":"z_first""#).unwrap()
            < output.find(r#""label":"a_second""#).unwrap()
    );
    assert!(output.contains(r#""quantity":{"lo":"1/2","hi":"1/2","unit":"s"}"#));
    assert!(output.contains(r#"first \"quoted\" source"#));
    assert!(output.contains(r#""elapsed_s":"2""#));
    assert!(output.contains("independent initial capacity"));
    // All first-stage nuclei have finished growth despite zero second-stage rate.
    let expected = 0.5 * -(-0.5_f64).exp_m1() + 0.5 * -(-0.004_f64).exp_m1();
    encloses(final_record(&output), "recovered_latent_fraction", expected);
    encloses(&output, "closure_residual", 0.0);
}

#[test]
fn surface_history_changes_size_scaling_but_preserves_cumulative_time_and_capacity() {
    let output = success(&["--instantaneous", "--surface"]);
    assert!(output.contains(r#""cumulative_hazard":{"lo":"1/10","hi":"1/10""#));
    encloses(
        final_record(&output),
        "recovered_latent_fraction",
        0.5 * -(-2.5_f64).exp_m1() + 0.5 * -(-0.1_f64).exp_m1(),
    );
    assert!(output.contains(r#""initial_latent_capacity":{"quantity":{"lo":"1000","hi":"1000""#));
    assert!(output.contains(r#""elapsed_s":"120""#));
}

#[test]
fn invalid_history_refuses_before_emitting_any_success_record() {
    for arguments in [
        vec!["--stage", "a", "0", "295", "295", "1", "1", "source"],
        vec!["--stage", "a", "1", "295", "301", "1", "1", "source"],
        vec!["--stage", "a", "30001", "295", "295", "1", "1", "source"],
        vec!["--stage", "a", "1", "295", "295", "-1", "1", "source"],
        vec!["--stage", "a", "1", "295", "295", "1", "1", ""],
        vec![
            "--stage",
            "a",
            "1",
            "295",
            "295",
            "1",
            "1",
            "first",
            "--stage",
            "a",
            "1",
            "295",
            "295",
            "1",
            "1",
            "duplicate",
        ],
        vec!["--growth-seconds", "0", "0", "source"],
        vec!["--instantaneous", "--growth-seconds", "30", "30", "source"],
        vec!["--stage-growth", "unknown", "30", "30", "source"],
        vec!["--stage-growth", "warm", "0", "0", "source"],
        vec![
            "--instantaneous",
            "--stage-growth",
            "cool",
            "30",
            "30",
            "source",
        ],
        vec!["--surface", "--surface"],
        vec!["--stage", "truncated"],
        vec!["--unknown"],
    ] {
        let result = cli::execute(&words(&arguments));
        assert_ne!(result.exit_code, 0, "accepted {arguments:?}");
        assert!(
            result
                .output
                .starts_with(r#"{"schema":"fchem.refusal.v1","ok":false"#),
            "{}",
            result.output
        );
        assert!(!result.output.contains("fchem.recharge-history.v1"));
        assert!(!result.output.contains('\n'));
    }
}

#[test]
fn stage_and_argument_limits_and_help_remain_bounded_json() {
    let mut args = Vec::new();
    for i in 0..65 {
        args.extend(words(&[
            "--stage",
            &i.to_string(),
            "1",
            "295",
            "295",
            "0",
            "0",
            "source",
        ]));
    }
    let refusal = cli::execute(&args);
    assert_ne!(refusal.exit_code, 0);
    assert!(refusal.output.contains("64 history stages"));
    for args in [vec!["x".repeat(2049)], vec!["x".to_owned(); 4097]] {
        let result = cli::execute(&args);
        assert_ne!(result.exit_code, 0);
        assert!(!result.output.contains('\n'));
    }
    let help = cli::execute(&words(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert!(help.output.contains("fchem.recharge-history.help.v1"));
    assert!(!help.output.contains('\n'));
}

#[test]
fn stage_growth_option_changes_recharge_but_preserves_nucleation_and_chronology() {
    let baseline = success(&[]);
    let faster = success(&["--stage-growth", "cool", "10", "10", "cold-stage control"]);
    assert!(faster.contains("cold-stage control"));
    let recovered = "recovered_latent_fraction";
    assert!(
        interval(final_record(&faster), recovered).0
            > interval(final_record(&baseline), recovered).1
    );
    let survival = "never_nucleated_latent_fraction";
    assert_eq!(
        interval(final_record(&faster), survival),
        interval(final_record(&baseline), survival)
    );
}

/// A stage temperature typed in °C is refused as one, and the fix gives it in kelvin. A stage just outside the
/// 290–300 K domain keeps its domain refusal.
#[test]
fn a_stage_temperature_in_celsius_is_refused_and_named() {
    let stage = |t: &str| words(&["--stage", "hold", "60", t, t, "1/60", "1/60", "synthetic"]);
    let kelvin = cli::execute(&stage("295"));
    assert_eq!(kelvin.exit_code, 0, "{}", kelvin.output);
    let celsius = cli::execute(&stage("22"));
    assert_eq!(celsius.exit_code, 2, "{}", celsius.output);
    for text in [
        "FCHEM-RUNG-OUT-OF-DOMAIN",
        "--stage: 22 K lies wholly below 150 K",
        "22 °C is 295.15 K",
    ] {
        assert!(celsius.output.contains(text), "{text}: {}", celsius.output);
    }
    let warm = cli::execute(&stage("310"));
    assert_eq!(warm.exit_code, 2, "{}", warm.output);
    assert!(!warm.output.contains("°C"), "{}", warm.output);
}
