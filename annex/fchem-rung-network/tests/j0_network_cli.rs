#[allow(dead_code)]
#[path = "../examples/j0_network.rs"]
mod cli;

use fchem_elements::Rational;
use fchem_formulation::bound_pu::compile_bound_pu;

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[test]
fn native_fixture_uses_typed_recipe_identity_and_exact_water_aware_dose() {
    let prepared = cli::prepare(&[]).unwrap();
    let start = prepared
        .network_arguments
        .iter()
        .position(|arg| arg == "--bound-pu")
        .unwrap()
        + 1;
    let (mass, binding, design_arguments) =
        cli::network::bound_pu::parse_binding(&prepared.network_arguments[start..]).unwrap();
    let (recipe, _) = cli::network::bound_pu::design::parse(design_arguments).unwrap();
    assert_eq!(recipe.id().unwrap(), prepared.formulation_id);
    let bound = compile_bound_pu(&recipe, mass, &binding).unwrap();
    assert_eq!(bound.formulation().id().unwrap(), prepared.formulation_id);
    // Independent reduced fractions for the historical synthetic fixture.
    assert_eq!(
        bound.supplied_isocyanate_mass_g(),
        "16131030069/673821050".parse::<Rational>().unwrap()
    );
    assert_eq!(mass, "194127352769/1347642100".parse::<Rational>().unwrap());
    assert_eq!(
        bound.commanded_water_mass_g(),
        "3/50".parse::<Rational>().unwrap()
    );
    assert_eq!(
        bound
            .binding()
            .residual_water_g
            .as_ref()
            .unwrap()
            .bounds()
            .lo(),
        Rational::ZERO
    );
}

#[test]
fn functionality_choice_changes_the_recipe_binding_and_executes_the_requested_network() {
    let b2 = cli::prepare(&[]).unwrap();
    let args = words(&["--isocyanate-functionality", "3"]);
    let b3 = cli::prepare(&args).unwrap();
    assert_ne!(b2.formulation_id, b3.formulation_id);
    let output = cli::execute(&args);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert!(output.output.contains("synthetic-B3-EW111.1"));
    assert!(
        output
            .output
            .contains(r#""number_average":"3","group_average":"3""#)
    );
    assert!(
        output
            .output
            .contains(r#""model_status":"Estimated","grants":[]"#)
    );
}

#[test]
fn native_entrypoint_retains_conversion_point_and_scission_supports_in_one_json_line() {
    let output = cli::execute(&words(&["--conversion", "0.95", "1", "--point", "1"]));
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert!(!output.output.contains('\n'));
    assert!(
        output
            .output
            .contains(r#""schema":"fchem.network.v1","ok":true"#)
    );
    assert!(
        output
            .output
            .contains(r#""conversion_a":{"quantity":{"lo":"19/20","hi":"1""#)
    );
    assert!(output.output.contains(r#""point":{"conversion_a":"1""#));

    let scission = cli::execute(&words(&["--conversion", "1", "--scission", "0.05", "0.1"]));
    assert_eq!(scission.exit_code, 0, "{}", scission.output);
    assert!(!scission.output.contains('\n'));
    assert!(
        scission
            .output
            .contains(r#""occupied_bond_probability_a":{"lo":"9/10","hi":"19/20","unit":"1"}"#)
    );
    assert!(
        scission
            .output
            .contains(r#""surviving_network":{"regime":"crosses-gel""#)
    );
    assert!(scission.output.contains(r#""service_time":null"#));
}

#[test]
fn malformed_options_and_out_of_support_states_return_typed_refusals() {
    for args in [
        words(&["--conversion"]),
        words(&["--conversion", "0.8", "0.9", "1"]),
        words(&["--scission", "0", "0.1", "0.2"]),
        words(&["--conversion", "0.95", "--conversion", "1"]),
        words(&["--isocyanate-functionality", "4"]),
        words(&["--point", "1"]),
        words(&["--conversion", "1.1"]),
        words(&["--scission", "-0.1"]),
        words(&["--unknown"]),
    ] {
        let output = cli::execute(&args);
        assert_eq!(output.exit_code, 2, "{args:?}: {}", output.output);
        assert!(!output.output.contains('\n'));
        assert!(output.output.contains(r#""schema":"fchem.refusal.v1""#));
    }
    let help = cli::execute(&words(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert!(help.output.contains("fchem.j0-network.help.v1"));
    for flag in [
        "--conversion",
        "--point",
        "--isocyanate-functionality",
        "--scission",
    ] {
        assert!(help.output.contains(flag));
    }
}
