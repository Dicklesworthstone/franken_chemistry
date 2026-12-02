#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/j0_thermal.rs"]
mod cli;

use cli::fixture::{FoamSettings, words};

fn success(values: &[&str]) -> String {
    let result = cli::execute(&words(values));
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(!result.output.contains('\n'));
    result.output
}

#[test]
fn native_default_preserves_the_same_typed_foam_and_separates_observation() {
    let fixture = cli::fixture::build().unwrap();
    let settings = FoamSettings {
        point: Some(("4".parse().unwrap(), "0.85".parse().unwrap())),
        ..FoamSettings::default()
    };
    let baseline = fixture.compile(&settings).unwrap();
    assert_eq!(
        baseline.composition.formulation_id(),
        fixture.recipe.id().unwrap()
    );
    let output = success(&[]);
    assert!(output.contains(&format!(r#""foam":{}"#, baseline.output)));
    assert!(output.contains(r#""schema":"fchem.foam-thermal.v1","ok":true"#));
    assert!(output.contains(r#""ideal_contact":{"status":"estimated"#));
    assert!(output.contains(r#""observed_contact":{"status":"refused"#));
    assert!(output.contains("FCHEM-PROT-SCALE-SEPARATION"));
    assert!(output.contains(r#""authority":"unadmitted","model_status":"Estimated","grants":[]"#));
    assert!(output.contains(r#""core_mass_g":"51/4""#));
    assert!(output.contains(r#""latent_budget":null"#));
}

#[test]
fn supports_ranged_inputs_full_retention_and_exact_article_selection() {
    let output = success(&[
        "--specs",
        "ranged",
        "--retained-co2",
        "1",
        "--article-point",
        "0",
        "17/20",
        "--bulk-k",
        "0.03",
        "0.04",
        "--bulk-rho",
        "45",
        "55",
        "--bulk-cp",
        "1400",
        "1600",
        "--foam-temperature",
        "294",
        "296",
        "--counterface-temperature",
        "306",
        "308",
        "--time",
        "1",
        "2",
        "--temperature-domain",
        "280",
        "330",
        "--specimen",
        "foam \"A\"",
        "--counterface",
        "surface\nB",
    ]);
    assert!(output.contains(r#""escaped_co2_g":"0","capsule_core_share":"17/20""#));
    assert!(output.contains(r#""final_mass_g":"5155716453450817/31374455730100""#));
    assert!(output.contains(r#""specimen":"foam \"A\""#));
    assert!(output.contains(r#""counterface":"surface\nB""#));
    assert!(output.contains(r#""lo":"3/100","hi":"1/25","unit":"W/(m K)""#));
    assert!(output.contains(r#""ideal_contact":{"status":"estimated"#));
}

#[test]
fn impossible_article_and_invalid_property_are_top_level_refusals() {
    for values in [
        vec!["--retained-co2", "1"],
        vec!["--article-point", "4", "19/20"],
        vec!["--bulk-rho", "0"],
        vec!["--bulk-k", "-1/100"],
        vec!["--temperature-domain", "320", "280"],
    ] {
        let result = cli::execute(&words(&values));
        assert_eq!(result.exit_code, 2, "{}", result.output);
        assert!(result.output.contains(r#""ok":false"#));
        assert!(!result.output.contains(r#""ok":true"#));
    }
}

#[test]
fn observed_scope_is_all_or_none_and_never_promotes_authority() {
    let partial = cli::execute(&words(&[
        "--observed-contact-window",
        "0",
        "10",
        "synthetic test window",
    ]));
    assert_eq!(partial.exit_code, 2);
    assert!(partial.output.contains("FCHEM-PROT-SCALE-SEPARATION"));
    let output = success(&[
        "--observed-contact-window",
        "0",
        "10",
        "synthetic test window",
        "--observed-foam-temperature-domain",
        "290",
        "300",
        "--observed-counterface-temperature-domain",
        "305",
        "310",
    ]);
    assert!(output.contains(r#""observed_contact":{"status":"estimated","admitted":false"#));
    assert!(output.contains(r#""cumulative_heat_into_foam":{"status":"estimated"#));
    assert!(output.contains(r#""source":"synthetic test window"#));
    assert!(!output.contains(r#""admitted":true"#));
}

#[test]
fn query_refusals_preserve_foam_record_and_zero_time_never_becomes_a_prediction() {
    let output = success(&["--time", "0"]);
    assert!(output.contains(r#""ideal_contact":{"status":"refused"#));
    assert!(output.contains(r#""observed_contact":{"status":"refused"#));
    assert!(output.contains(r#""foam":{"schema":"fchem.foam.v1","ok":true"#));
    let args = cli::Options::parse(&words(&[]))
        .unwrap()
        .thermal_arguments(&cli::fixture::build().unwrap())
        .unwrap();
    assert_eq!(cli::thermal_cli::execute(&args).output, success(&[]));
}

#[test]
fn wrapper_input_errors_and_help_are_bounded_json() {
    for values in [
        vec!["--bulk-k", "1", "2", "3"],
        vec!["--time"],
        vec!["--article-point", "4"],
        vec!["--specs", "nominal", "--specs", "ranged"],
        vec!["--unknown"],
    ] {
        let result = cli::execute(&words(&values));
        assert_eq!(result.exit_code, 2, "{}", result.output);
        assert!(!result.output.contains('\n'));
    }
    let help = success(&["--help"]);
    assert!(help.contains("fchem.j0-thermal.help.v1"));
    assert!(help.contains("--observed-contact-window"));
}
