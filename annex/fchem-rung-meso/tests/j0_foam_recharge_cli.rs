//! The native command dispatcher runs the connected recipe/recharge path.

use fchem_rung_meso::cli::j0_foam_recharge as journey;

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}
fn success(arguments: &[&str]) -> String {
    let result = journey::execute(&words(arguments));
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(!result.output.contains('\n'));
    assert!(
        result
            .output
            .contains(r#""schema":"fchem.foam-recharge.v1""#)
    );
    assert!(result.output.contains(r#""model_status":"Estimated""#));
    assert!(result.output.contains(r#""authority":"unadmitted""#));
    assert!(
        result
            .output
            .contains(r#""evidence_origin":"synthetic","measured_data":false"#)
    );
    assert!(result.output.contains(r#""grants":[]"#));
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
fn encloses(output: &str, field: &str, expected: f64) {
    let (lo, hi) = interval(output, field);
    assert!(
        lo <= expected && expected <= hi,
        "{field} [{lo}, {hi}] misses {expected}"
    );
}
fn fraction(time: f64, small_induction: f64) -> f64 {
    0.5 * -(-time / 60.0).exp_m1() + 0.5 * -(-time / small_induction).exp_m1()
}

#[test]
fn default_runs_recipe_core_dsc_and_both_population_classes_into_available_inventory() {
    let output = success(&[]);
    let recovered = fraction(600.0, 7500.0);
    encloses(&output, "recovered_latent_fraction", recovered);
    encloses(&output, "available_melting_total", 3780.0 * recovered);
    encloses(&output, "available_melting_total", 4560.0 * recovered);
    encloses(
        &output,
        "unrecharged_melting_total",
        3780.0 * (1.0 - recovered),
    );
    encloses(&output, "capacity_balance_residual", 0.0);
    assert!(output.contains(r#""full_melting_total":{"lo":"3780","hi":"4560","unit":"J"}"#));
    assert!(output.contains(r#""formulation_id":"fchem:formulation:"#));
    assert!(output.contains(r#""capsule_id":"fchem:ingredient:"#));
    assert!(output.contains(r#""capsule_slot":"pcm""#));
    assert!(output.contains(r#""name":"large""#));
    assert!(output.contains(r#""name":"small""#));
    assert!(output.contains(r#""melting_reference":{"acquired":false"#));
    assert!(output.contains("no physical DSC measurement was acquired"));
    assert!(output.contains("synthetic temperature-independent hazard"));
    assert!(output.contains("synthetic inert conserved capsule"));
    assert!(output.contains(r#""crystallization_heat":null"#));
    assert!(output.contains(r#""retained_core_reservoirs":null"#));
    assert!(output.contains(r#""physical_recharge_claim":"Indeterminate""#));
    assert!(!output.contains("NaN") && !output.contains("Infinity"));
}

#[test]
fn batch_scale_and_co2_controls_reach_the_same_bound_library_calculation() {
    let default = success(&[]);
    let scaled = success(&["--batch-scale", "5/2"]);
    assert_eq!(
        interval(&default, "recovered_latent_fraction"),
        interval(&scaled, "recovered_latent_fraction")
    );
    assert_eq!(
        interval(&default, "available_melting_per_final_g"),
        interval(&scaled, "available_melting_per_final_g")
    );
    encloses(
        &scaled,
        "available_melting_total",
        9450.0 * fraction(600.0, 7500.0),
    );
    encloses(
        &scaled,
        "available_melting_total",
        11400.0 * fraction(600.0, 7500.0),
    );
    let retained = success(&["--retained-co2", "1", "1"]);
    let escaped = success(&["--retained-co2", "0", "0"]);
    assert_eq!(
        interval(&retained, "available_melting_total"),
        interval(&escaped, "available_melting_total")
    );
    assert!(
        interval(&escaped, "available_melting_per_final_g").1
            > interval(&retained, "available_melting_per_final_g").1
    );
}

#[test]
fn surface_growth_zero_time_and_changed_dsc_controls_are_source_preserving() {
    let surface = success(&["--surface"]);
    encloses(
        &surface,
        "recovered_latent_fraction",
        fraction(600.0, 1500.0),
    );
    let instant = success(&["--time", "60"]);
    let growing = success(&["--time", "60", "--growth-seconds", "30", "30"]);
    assert!(
        interval(&growing, "recovered_latent_fraction").1
            < interval(&instant, "recovered_latent_fraction").0
    );
    assert_eq!(
        interval(&growing, "never_nucleated_latent_fraction"),
        interval(&instant, "never_nucleated_latent_fraction")
    );
    assert!(growing.contains(r#""kind":"linear""#));
    let zero = success(&["--time", "0"]);
    assert_eq!(interval(&zero, "available_melting_total"), (0.0, 0.0));
    let changed = success(&["--enthalpy-j-g-core", "200", "200"]);
    assert!(changed.contains(r#""full_melting_total":{"lo":"4200","hi":"4800""#));
    encloses(
        &changed,
        "available_melting_total",
        4200.0 * fraction(600.0, 7500.0),
    );
    let hash = |text: &str| {
        text.split_once(r#""record_hash":""#)
            .unwrap()
            .1
            .split('"')
            .next()
            .unwrap()
            .to_owned()
    };
    assert_ne!(hash(&success(&[])), hash(&changed));
}

#[test]
fn help_and_invalid_physical_domains_return_one_bounded_json_record() {
    let help = journey::execute(&words(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert!(help.output.contains("fchem.foam-recharge.help.v1"));
    assert!(help.output.contains("synthetic"));
    for arguments in [
        vec!["--time", "-1"],
        vec!["--time", "30001"],
        vec!["--time", "no-number"],
        vec!["--time"],
        vec!["--time", "1", "--time", "2"],
        vec!["--growth-seconds", "0", "1"],
        vec!["--batch-scale", "0"],
        vec!["--batch-scale", "-1"],
        vec!["--retained-co2", "0", "2"],
        vec!["--enthalpy-j-g-core", "-1", "10"],
        vec!["--surface", "--surface"],
        vec!["--unknown\"\nflag"],
    ] {
        let result = journey::execute(&words(&arguments));
        assert_eq!(result.exit_code, 2, "{arguments:?}: {}", result.output);
        assert!(result.output.contains(r#""schema":"fchem.refusal.v1""#));
        assert!(result.output.contains("next_actions"));
        assert!(!result.output.contains('\n'));
    }
    for arguments in [vec!["x".repeat(1025)], vec!["--surface".into(); 33]] {
        let result = journey::execute(&arguments);
        assert_eq!(result.exit_code, 2);
        assert!(result.output.len() < 1000);
    }
}

/// fc-bd-001-wtjog: an enthalpy in J/kg is refused at the ceiling of the record path, and the fix gives the conversion.
#[test]
fn an_enthalpy_in_joules_per_kilogram_is_refused() {
    let refused = journey::execute(&words(&["--enthalpy-j-g-core", "180000", "190000"]));
    assert_eq!(refused.exit_code, 2, "{}", refused.output);
    for text in [
        "FCHEM-RUNG-OUT-OF-DOMAIN",
        "--enthalpy-j-g-core: [180000, 190000] J/g-core exceeds the 3000 J/g-core physical ceiling",
        "J/kg divided by 1000 is J/g",
    ] {
        assert!(refused.output.contains(text), "{text}: {}", refused.output);
    }
    success(&["--enthalpy-j-g-core", "2900", "3000"]);
}
