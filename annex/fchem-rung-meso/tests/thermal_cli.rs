//! Standalone thermal command checks against independent closed-form controls.

#[allow(dead_code)]
#[path = "../examples/thermal.rs"]
mod cli;

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn quantity(args: &mut Vec<String>, flag: &str, lo: &str, hi: &str, source: &str) {
    args.extend(words(&[flag, lo, hi, "illustrative", source]));
}

fn conductivity(k1: &str, k2: &str, fraction: &str) -> Vec<String> {
    let mut args = words(&["conductivity"]);
    quantity(&mut args, "--phase1-k", k1, k1, "synthetic phase 1");
    quantity(&mut args, "--phase2-k", k2, k2, "synthetic phase 2");
    quantity(
        &mut args,
        "--phase2-volume-fraction",
        fraction,
        fraction,
        "synthetic volume allocation",
    );
    args
}

fn body(args: &mut Vec<String>, name: &str, k: &str, rho: &str, cp: &str) {
    for (suffix, value) in [("k", k), ("rho", rho), ("cp", cp)] {
        quantity(
            args,
            &format!("--{name}-{suffix}"),
            value,
            value,
            &format!("synthetic {name} {suffix}"),
        );
    }
    args.extend(words(&[
        &format!("--{name}-temperature-domain"),
        "280",
        "320",
    ]));
}

fn contact() -> Vec<String> {
    let mut args = words(&["contact"]);
    body(&mut args, "body1", "4", "1", "1");
    body(&mut args, "body2", "4", "1", "1");
    quantity(&mut args, "--temperature1-k", "310", "310", "hot control");
    quantity(&mut args, "--temperature2-k", "290", "290", "cold control");
    quantity(&mut args, "--time-s", "4", "4", "selected contact time");
    args
}

fn replace_bounds(args: &mut [String], flag: &str, lo: &str, hi: &str) {
    let index = args.iter().position(|arg| arg == flag).unwrap();
    args[index + 1] = lo.into();
    args[index + 2] = hi.into();
}

fn properties(k: &str, rho: &str, cp: &str, label: &str) -> Vec<String> {
    let mut args = words(&["properties"]);
    for (field, value) in [("k", k), ("rho", rho), ("cp", cp)] {
        quantity(
            &mut args,
            &format!("--{field}"),
            value,
            value,
            &format!("{label}/{field}"),
        );
    }
    args.extend(words(&["--temperature-domain", "298.15", "298.15"]));
    args
}

fn success(args: &[String]) -> String {
    let result = cli::execute(args);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(!result.output.contains('\n'));
    assert!(result.output.contains(r#""authority":"unadmitted""#));
    assert!(
        result
            .output
            .contains(r#""model_status":"Estimated","grants":[]"#)
    );
    result.output
}

fn interval(output: &str, key: &str) -> (f64, f64) {
    let start = format!("\"{key}\":{{\"lo\":");
    let tail = output.split_once(&start).unwrap().1;
    let (lo, tail) = tail.split_once(',').unwrap();
    let tail = tail.strip_prefix("\"hi\":").unwrap();
    let (hi, _) = tail.split_once(',').unwrap();
    (lo.parse().unwrap(), hi.parse().unwrap())
}

fn contains(output: &str, key: &str, value: f64) {
    let (lo, hi) = interval(output, key);
    assert!(
        lo <= value && hi >= value,
        "{key}: [{lo}, {hi}] misses {value}"
    );
}

#[test]
fn conductivity_known_answer_preserves_each_continuous_phase() {
    let output = success(&conductivity("1", "4", "1/2"));
    for (name, value) in [
        ("wiener_series", "8/5"),
        ("hashin_shtrikman_lower", "2"),
        ("maxwell_phase1_continuous", "2"),
        ("maxwell_phase2_continuous", "16/7"),
        ("hashin_shtrikman_upper", "16/7"),
        ("wiener_parallel", "5/2"),
    ] {
        assert!(output.contains(&format!(
            "\"{name}\":{{\"lo\":\"{value}\",\"hi\":\"{value}\",\"unit\":\"W/(m K)\"}}"
        )));
    }
    let swapped = success(&conductivity("4", "1", "1/2"));
    assert!(swapped.contains(r#""maxwell_phase1_continuous":{"lo":"16/7","hi":"16/7""#));
    assert!(swapped.contains(r#""maxwell_phase2_continuous":{"lo":"2","hi":"2""#));
    for (k1, k2, fraction, value) in [
        ("1", "4", "0", "1"),
        ("1", "4", "1", "4"),
        ("3", "3", "1/2", "3"),
    ] {
        let pure = success(&conductivity(k1, k2, fraction));
        assert!(pure.contains(&format!(
            "\"hashin_shtrikman_enclosure\":{{\"lo\":\"{value}\",\"hi\":\"{value}\""
        )));
    }
}

#[test]
fn conductivity_intervals_retain_sources_and_exact_support() {
    let mut args = conductivity("1", "4", "1/2");
    replace_bounds(&mut args, "--phase1-k", "1", "2");
    replace_bounds(&mut args, "--phase2-k", "4", "8");
    replace_bounds(&mut args, "--phase2-volume-fraction", "1/4", "3/4");
    let first = args.iter().position(|arg| arg == "--phase1-k").unwrap();
    args[first + 3] = "specification".into();
    args[first + 4] = "synthetic spec \"A\"\nrevision 2".into();
    let output = success(&args);
    assert!(output.contains(r#""origin":"user-declared specification""#));
    assert!(output.contains(r#""source":"synthetic spec \"A\"\nrevision 2""#));
    assert!(
        output
            .contains(r#""phase2_volume_fraction":{"quantity":{"lo":"1/4","hi":"3/4","unit":"1"}"#)
    );
    assert!(output.contains(r#""hashin_shtrikman_enclosure":{"lo":"10/7","hi":"80/13""#));
    assert!(output.contains(r#""enclosure_support":"independent input box""#));
}

#[test]
fn contact_known_answer_reports_signed_heat_and_characteristic_lengths() {
    let output = success(&contact());
    // Equal effusivities 2, diffusivities 4, temperatures 310/290, t=4.
    // Tc=300; q=10/sqrt(pi); Q=80/sqrt(pi); sqrt(alpha*t)=4.
    contains(&output, "body1_effusivity", 2.0);
    contains(&output, "body2_effusivity", 2.0);
    contains(&output, "contact_temperature", 300.0);
    contains(
        &output,
        "heat_flux_into_body2",
        10.0 / core::f64::consts::PI.sqrt(),
    );
    contains(
        &output,
        "cumulative_heat_into_body2",
        80.0 / core::f64::consts::PI.sqrt(),
    );
    contains(&output, "diffusion_length_body1", 4.0);
    contains(&output, "diffusion_length_body2", 4.0);
    assert!(output.contains(r#""body1_diffusivity":{"lo":"4","hi":"4","unit":"m^2/s"}"#));
    assert!(output.contains(
        r#""scope":"ideal semi-infinite constant-sensible-property contact diagnostic""#
    ));
    assert!(output.contains(r#""admitted":false"#));
    assert!(output.contains(
        r#""product_prediction":false,"latent_heat_model":false,"duration_forecast":false"#
    ));
    assert!(output.contains(r#""unit":"W/m^2""#));
    assert!(output.contains(r#""unit":"J/m^2""#));
}

#[test]
fn one_body_preserves_ranges_sources_and_exact_diffusivity() {
    let mut args = properties("1", "2", "4", "control");
    replace_bounds(&mut args, "--k", "1", "4");
    replace_bounds(&mut args, "--rho", "2", "4");
    replace_bounds(&mut args, "--cp", "4", "8");
    let output = success(&args);
    assert!(output.contains(r#""operation":"properties""#));
    assert!(output.contains(r#""admitted":false"#));
    assert!(output.contains(r#""product_prediction":false,"latent_heat_model":false"#));
    assert!(!output.contains("contact_temperature"));
    for field in ["k", "rho", "cp"] {
        assert!(output.contains(&format!(r#""source":"control/{field}""#)));
    }
    assert!(output.contains(r#""diffusivity":{"lo":"1/32","hi":"1/2","unit":"m^2/s"}"#));
    let (lo, hi) = interval(&output, "effusivity");
    assert!(lo <= 8.0_f64.sqrt() && lo > 2.8284);
    assert!(hi >= 128.0_f64.sqrt() && hi < 11.3138);
}

#[test]
fn published_precision_can_reverse_the_ideal_effusivity_order() {
    // Independent exact squares from docs/delivery/FW-50/foam_effusivity.py.
    // Sobolciak et al. (2021), doi:10.3390/polym13121987, Tables 3–4, CC BY 4.0.
    // The third point is a constructed witness, never a measurement.
    let evaluate = |label, k, rho, cp, square: f64, alpha| {
        let output = success(&properties(k, rho, cp, label));
        contains(&output, "effusivity", square.sqrt());
        assert!(output.contains(&format!(
            r#""diffusivity":{{"lo":"{alpha}","hi":"{alpha}","unit":"m^2/s"}}"#
        )));
        interval(&output, "effusivity")
    };
    let bare = evaluate("P1", "0.086", "143", "1310", 805519.0 / 50.0, "43/93665000");
    let wax = evaluate("PW1", "0.066", "84", "2920", 404712.0 / 25.0, "11/40880000");
    let witness = evaluate(
        "PW1-reversal",
        "0.0657",
        "83.6",
        "2920",
        10023849.0 / 625.0,
        "9/33440000",
    );
    assert!(witness.1 < bare.0 && bare.1 < wax.0);
}

#[test]
fn one_body_requires_its_own_valid_sensible_inputs() {
    let mut missing = properties("1", "1", "1", "test");
    missing.truncate(missing.len() - 3);
    let result = cli::execute(&missing);
    assert_eq!(result.exit_code, 2);
    assert!(result.output.contains("--temperature-domain"));
    assert!(result.output.contains("FCHEM-ID-MISSING-AXIS"));
    let mut duplicate = properties("1", "1", "1", "test");
    quantity(&mut duplicate, "--rho", "2", "2", "conflicting");
    for args in [
        duplicate,
        properties("1", "1", "0", "zero capacity"),
        words(&["properties", "--body1-k"]),
        words(&["properties", "rho"]),
        words(&["properties", "--latent-heat"]),
    ] {
        let result = cli::execute(&args);
        assert_eq!(result.exit_code, 2);
        assert!(result.output.contains(r#""schema":"fchem.refusal.v1""#));
    }
}

#[test]
fn contact_plan_sensitivity_controls_match_their_unrounded_interface_temperatures() {
    for (k, effusivity) in [("0.032768", 51.2), ("0.36125", 170.0), ("1.805", 380.0)] {
        let mut args = words(&["contact"]);
        body(&mut args, "body1", "0.5", "1000", "4500");
        body(&mut args, "body2", k, "50", "1600");
        quantity(
            &mut args,
            "--temperature1-k",
            "307.15",
            "307.15",
            "34 C control",
        );
        quantity(
            &mut args,
            "--temperature2-k",
            "295.15",
            "295.15",
            "22 C control",
        );
        quantity(&mut args, "--time-s", "1", "1", "one-second ideal control");
        let output = success(&args);
        contains(&output, "body1_effusivity", 1500.0);
        contains(&output, "body2_effusivity", effusivity);
        let expected = (1500.0 * 307.15 + effusivity * 295.15) / (1500.0 + effusivity);
        contains(&output, "contact_temperature", expected);
        let (lo, hi) = interval(&output, "contact_temperature");
        assert!(hi - lo < 1e-8);
    }
}

#[test]
fn ranged_contact_keeps_all_sources_and_both_heat_directions() {
    let mut args = contact();
    replace_bounds(&mut args, "--temperature1-k", "298", "302");
    replace_bounds(&mut args, "--temperature2-k", "299", "300");
    replace_bounds(&mut args, "--time-s", "1", "4");
    let output = success(&args);
    contains(&output, "contact_temperature", 298.5);
    contains(&output, "contact_temperature", 301.0);
    let (lo, hi) = interval(&output, "heat_flux_into_body2");
    assert!(lo < 0.0 && hi > 0.0);
    contains(&output, "diffusion_length_body1", 2.0);
    contains(&output, "diffusion_length_body1", 4.0);
    for source in [
        "synthetic body1 k",
        "synthetic body1 rho",
        "synthetic body1 cp",
        "synthetic body2 k",
        "synthetic body2 rho",
        "synthetic body2 cp",
        "hot control",
        "cold control",
        "selected contact time",
    ] {
        assert!(output.contains(&format!("\"source\":\"{source}\"")));
    }
    assert!(output.contains(r#""time":{"quantity":{"lo":"1","hi":"4","unit":"s"}"#));
    assert!(output.contains(r#""declared_temperature_domain":{"lo":"280","hi":"320","unit":"K"}"#));

    replace_bounds(&mut args, "--temperature1-k", "300", "300");
    replace_bounds(&mut args, "--temperature2-k", "300", "300");
    let equal = success(&args);
    assert_eq!(interval(&equal, "heat_flux_into_body2"), (0.0, 0.0));
    assert_eq!(interval(&equal, "cumulative_heat_into_body2"), (0.0, 0.0));
}

#[test]
fn invalid_properties_fractions_time_and_temperature_supports_refuse() {
    let mut zero_k = conductivity("0", "4", "1/2");
    let mut zero_time = contact();
    replace_bounds(&mut zero_time, "--time-s", "0", "1");
    let mut invalid_domain = contact();
    replace_bounds(
        &mut invalid_domain,
        "--body1-temperature-domain",
        "300",
        "320",
    );
    let mut negative_cp = contact();
    replace_bounds(&mut negative_cp, "--body2-cp", "-1", "1");
    for args in [
        zero_k.clone(),
        conductivity("1", "4", "1.01"),
        zero_time,
        invalid_domain,
        negative_cp,
    ] {
        let result = cli::execute(&args);
        assert_eq!(result.exit_code, 2);
        assert!(
            result
                .output
                .contains(r#""schema":"fchem.refusal.v1","ok":false"#)
        );
        assert!(result.output.contains("FCHEM-RUNG-OUT-OF-DOMAIN"));
    }
    let i = zero_k.iter().position(|arg| arg == "--phase1-k").unwrap();
    zero_k[i + 1] = "1".into();
    zero_k[i + 2] = "1".into();
    zero_k[i + 3] = "command".into();
    assert_eq!(cli::execute(&zero_k).exit_code, 2);
}

#[test]
fn missing_duplicate_unknown_and_oversized_inputs_are_typed_refusals() {
    let mut missing_domain = contact();
    let index = missing_domain
        .iter()
        .position(|arg| arg == "--body2-temperature-domain")
        .unwrap();
    missing_domain.drain(index..index + 3);
    let missing = cli::execute(&missing_domain);
    assert_eq!(missing.exit_code, 2);
    assert!(missing.output.contains("FCHEM-ID-MISSING-AXIS"));
    assert!(missing.output.contains("--body2-temperature-domain"));

    let mut duplicate = conductivity("1", "4", "1/2");
    quantity(&mut duplicate, "--phase1-k", "1", "1", "duplicate");
    let mut oversized = conductivity("1", "4", "1/2");
    oversized[5] = "x".repeat(2049);
    for args in [
        duplicate,
        oversized,
        words(&["unknown"]),
        words(&["contact", "--unknown"]),
        words(&["conductivity", "--phase1-k", "1"]),
    ] {
        let result = cli::execute(&args);
        assert_eq!(result.exit_code, 2);
        assert!(result.output.contains(r#""code":"FCHEM-"#));
        assert!(result.output.contains(r#""next_actions":["#));
    }
}

#[test]
fn help_states_source_kinds_units_support_and_diagnostic_scope() {
    for args in [
        words(&["--help"]),
        words(&["conductivity", "--help"]),
        words(&["properties", "--help"]),
        words(&["contact", "-h"]),
    ] {
        let result = cli::execute(&args);
        assert_eq!(result.exit_code, 0);
        assert!(
            result
                .output
                .contains(r#""schema":"fchem.thermal.help.v1""#)
        );
        for text in [
            "--phase2-volume-fraction",
            "--temperature-domain LOW HIGH",
            "--body1-temperature-domain",
            "sensible J/(kg K)",
            "strictly positive seconds",
            "specification",
            "measurement",
            "illustrative",
        ] {
            assert!(result.output.contains(text));
        }
    }
}
