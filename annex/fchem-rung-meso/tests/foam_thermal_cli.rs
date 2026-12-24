#![forbid(unsafe_code)]

//! Full CLI controls on the synthetic §31.6 recipe and its separate DSC budget.

use fchem_rung_meso::cli::foam_thermal as cli;

use base_foam::bound_pu::design;
use cli::foam as base_foam;
use fchem_formulation::FormulationId;

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn recipe() -> Vec<String> {
    let mut args = words(&["--basis", "pphp", "--reference", "a", "--reference", "b"]);
    for (name, mass, role) in [
        ("a", "70", "polyol"),
        ("b", "30", "polyol"),
        ("water", "1.8", "water"),
        ("deoa", "0.5", "crosslinker"),
        ("surf", "1", "surfactant"),
        ("cat", "0.3", "catalyst"),
        ("iso", "45.7285", "isocyanate"),
    ] {
        if role == "water" {
            args.extend(words(&[
                "--molecule-slot",
                name,
                mass,
                role,
                "batch",
                "feed",
                "O",
            ]));
            continue;
        }
        args.extend(words(&[
            "--slot",
            name,
            mass,
            role,
            "batch",
            "feed",
            "fixture",
            name,
            "illustrative",
            &"ab".repeat(32),
            "T-QUARANTINE",
        ]));
    }
    args.extend(words(&[
        "--pcm-slot",
        "mpcm",
        "15",
        "pcm-capsule",
        "batch",
        "feed",
        "0.8",
        "0.9",
        "grade",
        "fixture",
        "core",
        "illustrative",
        &"cd".repeat(32),
        "T-QUARANTINE",
        "grade",
        "fixture",
        "shell",
        "illustrative",
        &"de".repeat(32),
        "T-QUARANTINE",
        "--whole-feed",
        "--foam",
        "feed",
        "60",
        "101325",
    ]));
    args
}

fn foam_command() -> (String, Vec<String>) {
    let recipe = recipe();
    let id = design::parse(&recipe).unwrap().0.id().display();
    let mut args = words(&[
        "--core-dsc",
        "J/g-core",
        "180",
        "200",
        "synthetic DSC control",
        "test scan 7",
        &"ef".repeat(32),
        "T-QUARANTINE",
        "melting",
        "10",
        "2",
        "synthetic second heating",
        "grade",
        "fixture",
        "core",
        "illustrative",
        &"cd".repeat(32),
        "T-QUARANTINE",
        "--dsc-point-j-g-core",
        "190",
        "--water-reaction",
        "exhaust-limiting-reagent",
        "--loss-model",
        "co2-only",
        "--retained-co2-fraction",
        "0",
        "0",
        "illustrative",
        "synthetic retention premise",
        "--point",
        "4",
        "0.85",
        "--bound-pu",
        "--expect-formulation",
        &id,
        "--batch-g",
        "164.3285",
        "--index",
        "90",
        "--acid-convention",
        "exclude",
        "--nco",
        "iso",
        "31",
        "31",
        "illustrative",
        "synthetic pMDI assay",
        "--oh",
        "a",
        "56",
        "56",
        "illustrative",
        "synthetic triol assay",
        "--oh",
        "b",
        "170",
        "170",
        "illustrative",
        "synthetic visco-polyol assay",
        "--active-h",
        "deoa",
        "5257/150",
        "5257/150",
        "illustrative",
        "synthetic three-site equivalent weight",
        "--exclude",
        "cat",
        "no active hydrogen assumed",
        "--exclude",
        "surf",
        "no active hydrogen assumed",
        "--exclude",
        "mpcm",
        "intact inert capsules assumed",
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "dry except commanded water",
        "--design",
    ]);
    args.extend(recipe);
    (id, args)
}

fn thermal_command(id: &str, foam: Vec<String>) -> Vec<String> {
    let mut args = words(&[
        "--thermal-expect-formulation",
        id,
        "--article-point",
        "4",
        "0.85",
        "--specimen",
        "synthetic foam/state-A",
        "--bulk-k",
        "0.04",
        "0.04",
        "illustrative",
        "synthetic effective bulk conductivity",
        "--bulk-rho",
        "50",
        "50",
        "illustrative",
        "synthetic effective bulk density",
        "--bulk-cp",
        "1500",
        "1500",
        "illustrative",
        "synthetic sensible heat only",
        "--bulk-temperature-domain",
        "280",
        "330",
        "--foam",
    ]);
    args.extend(foam);
    args
}

fn command() -> Vec<String> {
    let (id, foam) = foam_command();
    thermal_command(&id, foam)
}

#[test]
fn a_specific_heat_in_grams_is_refused_for_the_foam_and_for_the_counterface() {
    for (flag, kilograms) in [("--bulk-cp", "1500"), ("--counterface-cp", "4500")] {
        let mut args = prepend(command(), contact_options("1"));
        let at = args.iter().position(|word| word == flag).unwrap();
        assert_eq!(args[at + 1..at + 3], [kilograms, kilograms]);
        assert_eq!(cli::execute(&args).exit_code, 0);
        let grams = kilograms.replace("500", ".5");
        args[at + 1..at + 3].fill(grams.clone());
        let refused = cli::execute(&args);
        assert_eq!(refused.exit_code, 2, "{}", refused.output);
        for text in [
            format!("{flag}: "),
            format!("{grams} J/(g K) is {kilograms} J/(kg K)"),
        ] {
            assert!(refused.output.contains(&text), "{text}: {}", refused.output);
        }
    }
}

/// fc-bd-001-qgt0g: a foam's density in g/cm³ or its conductivity in mW/(m K) is refused for the bulk, which is a foam.
/// Values at the edge of what a PU foam can be are answered, and the counterface may still conduct like a metal.
#[test]
fn a_foam_density_in_grams_or_a_conductivity_in_milliwatts_is_refused() {
    for (flag, kept, typed, fix) in [
        ("--bulk-rho", "1.5", "0.05", "0.05 g/cm³ is 50 kg/m³"),
        ("--bulk-k", "0.9", "40", "40 mW/(m K) is 0.04 W/(m K)"),
    ] {
        let mut args = prepend(command(), contact_options("1"));
        replace(&mut args, flag, 1, kept);
        replace(&mut args, flag, 2, kept);
        let answered = cli::execute(&args);
        assert_eq!(answered.exit_code, 0, "{}", answered.output);
        replace(&mut args, flag, 1, typed);
        replace(&mut args, flag, 2, typed);
        let refused = cli::execute(&args);
        assert_eq!(refused.exit_code, 2, "{}", refused.output);
        for text in ["FCHEM-RUNG-OUT-OF-DOMAIN", &format!("{flag}: "), fix] {
            assert!(refused.output.contains(text), "{text}: {}", refused.output);
        }
    }
    let mut args = prepend(command(), contact_options("1"));
    replace(&mut args, "--counterface-k", 1, "237");
    replace(&mut args, "--counterface-k", 2, "237");
    replace(&mut args, "--counterface-rho", 1, "2700");
    replace(&mut args, "--counterface-rho", 2, "2700");
    replace(&mut args, "--counterface-cp", 1, "900");
    replace(&mut args, "--counterface-cp", 2, "900");
    let metal = cli::execute(&args);
    assert_eq!(metal.exit_code, 0, "{}", metal.output);
}

#[test]
fn contact_temperatures_in_celsius_are_refused_and_named() {
    for (flag, celsius, fix) in [
        ("--foam-temperature-k", "22", "22 °C is 295.15 K"),
        ("--counterface-temperature-k", "34", "34 °C is 307.15 K"),
    ] {
        let mut args = prepend(command(), contact_options("1"));
        assert_eq!(cli::execute(&args).exit_code, 0);
        replace(&mut args, flag, 1, celsius);
        replace(&mut args, flag, 2, celsius);
        let refused = cli::execute(&args);
        assert_eq!(refused.exit_code, 2, "{}", refused.output);
        for text in ["FCHEM-RUNG-OUT-OF-DOMAIN", &format!("{flag}: "), fix] {
            assert!(refused.output.contains(text), "{text}: {}", refused.output);
        }
    }
}

fn prepend(mut arguments: Vec<String>, mut options: Vec<String>) -> Vec<String> {
    options.append(&mut arguments);
    options
}

fn contact_options(time: &str) -> Vec<String> {
    words(&[
        "--counterface",
        "synthetic counterface/state-A",
        "--counterface-k",
        "0.5",
        "0.5",
        "illustrative",
        "synthetic counterface conductivity",
        "--counterface-rho",
        "1000",
        "1000",
        "illustrative",
        "synthetic counterface density",
        "--counterface-cp",
        "4500",
        "4500",
        "illustrative",
        "synthetic counterface sensible heat",
        "--counterface-temperature-domain",
        "280",
        "330",
        "--foam-temperature-k",
        "295.15",
        "295.15",
        "illustrative",
        "declared initial foam temperature",
        "--counterface-temperature-k",
        "307.15",
        "307.15",
        "illustrative",
        "declared initial counterface temperature",
        "--contact-time-s",
        time,
        time,
        "illustrative",
        "declared contact-time query",
    ])
}

fn observation_options() -> Vec<String> {
    words(&[
        "--observed-contact-window",
        "10",
        "100",
        "synthetic test-only transient scope",
        "--observed-foam-temperature-domain",
        "290",
        "300",
        "--observed-counterface-temperature-domain",
        "305",
        "315",
    ])
}

fn replace(arguments: &mut [String], flag: &str, field: usize, value: &str) {
    let index = arguments.iter().position(|arg| arg == flag).unwrap();
    arguments[index + field] = value.into();
}

fn success(arguments: &[String]) -> String {
    let result = cli::execute(arguments);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(!result.output.contains('\n'), "one JSON record is required");
    result.output
}

#[test]
fn preserves_the_full_bound_recipe_and_dsc_budget_beside_bulk_sensible_properties() {
    let (id, foam) = foam_command();
    let original = base_foam::execute(&foam);
    assert_eq!(original.exit_code, 0, "{}", original.output);
    let output = success(&thermal_command(&id, foam));
    assert!(output.contains(r#""schema":"fchem.foam-thermal.v1","ok":true"#));
    assert!(output.contains(&format!(r#""foam":{}"#, original.output)));
    assert!(output.contains(r#""property_basis":"effective bulk foam""#));
    assert!(output.contains(r#""selected_article":{"#));
    assert!(output.contains(r#""final_mass_g":"320657/2000""#));
    assert!(output.contains(r#""core_mass_g":"51/4""#));
    assert!(output.contains(r#""implied_bulk_volume":{"quantity":{"lo":"320657/100000000","hi":"320657/100000000","unit":"m^3"}"#));
    assert!(output.contains(
        r#""sensible_specific_heat":{"quantity":{"lo":"1500","hi":"1500","unit":"J/(kg K)"}"#
    ));
    assert!(output.contains(r#""source":"synthetic sensible heat only""#));
    assert!(output.contains(r#""observable":"full-transition latent energy magnitude""#));
    assert!(output.contains(r#""source":"synthetic DSC control""#));
    assert!(output.contains(r#""total_batch_j":"4845/2""#));
    assert!(output.contains(r#""ideal_contact":{"status":"absent""#));
    assert!(output.contains(r#""observed_contact":{"status":"absent""#));
    // Without a second body, too, the answer says how the density was read.
    let end = output.rsplit_once(r#""assumptions":["temperatures in K and densities in kg/m^3; "#);
    assert!(end.is_some_and(|(_, end)| !end.contains('{')), "{output}");
}

#[test]
fn stale_thermal_identity_and_a_different_original_foam_point_refuse() {
    let valid = command();
    success(&valid);
    let stale_id = FormulationId::from_full_bytes([9; 32]).display();
    let mut stale = valid.clone();
    replace(&mut stale, "--thermal-expect-formulation", 1, &stale_id);
    let mut different_loss = valid.clone();
    // Both choices are feasible on the support; disagreement must still refuse.
    replace(&mut different_loss, "--article-point", 1, "3.9");
    let mut different_core = valid;
    replace(&mut different_core, "--article-point", 2, "0.8");
    for arguments in [stale, different_loss, different_core] {
        let result = cli::execute(&arguments);
        assert_eq!(result.exit_code, 2, "{}", result.output);
        assert!(result.output.contains("next_actions"));
    }
}

#[test]
fn missing_early_and_partial_observation_scopes_preserve_the_ideal_diagnostic() {
    let no_window = prepend(command(), contact_options("1"));
    let early = prepend(no_window.clone(), observation_options());
    let partial = prepend(
        prepend(command(), contact_options("20")),
        words(&[
            "--observed-contact-window",
            "10",
            "100",
            "synthetic incomplete scope",
        ]),
    );
    for arguments in [no_window, early, partial] {
        let output = success(&arguments);
        assert!(output.contains(r#""ideal_contact":{"status":"estimated""#));
        assert!(output.contains(r#""observed_contact":{"status":"refused""#));
        assert!(output.contains(r#""code":"FCHEM-PROT-SCALE-SEPARATION""#));
        assert!(output.contains(r#""model_status":"Estimated""#));
        assert!(output.contains(r#""authority":"unadmitted""#));
        assert!(output.contains(r#""latent_heat_model":false"#));
        assert!(output.contains(r#""source":"synthetic DSC control""#));
    }
}

#[test]
fn a_matching_measured_window_remains_a_conditional_unadmitted_model() {
    let arguments = prepend(
        prepend(command(), contact_options("20")),
        observation_options(),
    );
    let output = success(&arguments);
    assert!(output.contains(r#""ideal_contact":{"status":"estimated""#));
    assert!(output.contains(r#""observed_contact":{"status":"estimated","admitted":false"#));
    assert!(output.contains(r#""observed_window":{"#));
    let observed = output.rsplit_once(r#""observed_window":"#).unwrap().1;
    assert!(observed.contains(r#""selected_article":{"#));
    assert!(observed.contains(r#""final_mass_g":"320657/2000""#));
    assert!(observed.contains(r#""core_mass_g":"51/4""#));
    assert!(output.contains(r#""instantaneous":{"#));
    assert!(output.contains(r#""cumulative_heat_into_foam":{"status":"absent""#));
    assert_eq!(output.matches(r#""diagnostic":{"#).count(), 1);
    assert!(output.contains(r#""source":"synthetic test-only transient scope""#));
    assert!(output.contains(r#""model_status":"Estimated""#));
    assert!(!output.contains(r#""admitted":true"#));
    assert!(!output.contains(r#""status":"validated""#));

    let mut unsupported_temperature = arguments;
    replace(
        &mut unsupported_temperature,
        "--observed-foam-temperature-domain",
        2,
        "294",
    );
    let outside = success(&unsupported_temperature);
    assert!(outside.contains(r#""observed_contact":{"status":"refused""#));
    assert!(outside.contains(r#""ideal_contact":{"status":"estimated""#));
    assert!(outside.contains("FCHEM-PROT-SCALE-SEPARATION"));
}

#[test]
fn cumulative_heat_is_scoped_only_when_the_measured_window_starts_at_contact() {
    let late = prepend(
        prepend(command(), contact_options("20")),
        observation_options(),
    );
    let mut full_history = late.clone();
    replace(&mut full_history, "--observed-contact-window", 1, "0");
    let late_output = success(&late);
    let full_output = success(&full_history);
    assert!(late_output.contains(r#""cumulative_heat_into_foam":{"status":"absent""#));
    assert!(!late_output.contains(r#""cumulative_heat_into_foam":{"status":"estimated""#));
    assert!(
        full_output.contains(r#""cumulative_heat_into_foam":{"status":"estimated","quantity":{"#)
    );
    for output in [late_output, full_output] {
        // The complete Q(0..t) diagnostic remains available once, separately.
        assert!(output.contains(r#""cumulative_heat_into_body2":{"#));
        assert_eq!(output.matches(r#""diagnostic":{"#).count(), 1);
        assert!(output.contains(r#""observed_contact":{"status":"estimated","admitted":false"#));
    }
}

#[test]
fn specimen_and_source_strings_are_escaped_without_losing_scope() {
    let mut arguments = prepend(
        prepend(command(), contact_options("20")),
        observation_options(),
    );
    replace(
        &mut arguments,
        "--specimen",
        1,
        "foam \"A\"\\state\nconditioned\tbatch",
    );
    replace(
        &mut arguments,
        "--counterface",
        1,
        "counterface \"B\"\\state\nfixture",
    );
    replace(
        &mut arguments,
        "--bulk-cp",
        4,
        "synthetic \"cp\"\\record\nsecond\tline",
    );
    replace(
        &mut arguments,
        "--observed-contact-window",
        3,
        "synthetic \"transient\"\\scope\nrun\t7",
    );
    let output = success(&arguments);
    assert!(output.contains(r#""specimen":"foam \"A\"\\state\nconditioned\tbatch""#));
    assert!(output.contains(r#""source":"synthetic \"cp\"\\record\nsecond\tline""#));
    assert!(output.contains(r#""source":"synthetic \"transient\"\\scope\nrun\t7""#));
    assert!(output.contains(r#""observed_contact":{"status":"estimated","admitted":false"#));
    assert!(!output.contains('\t'));
    assert!(!output.contains('\r'));
}

fn joint_latent_command() -> (String, Vec<String>) {
    let (id, mut foam) = foam_command();
    // The two endpoints have the same core-share times enthalpy; the middle
    // carries more energy. This is a synthetic correlated-support declaration.
    replace(&mut foam, "--core-dsc", 2, "1600/9");
    let options = words(&[
        "--joint-latent-segment",
        "4",
        "0.8",
        "200",
        "4",
        "0.9",
        "1600/9",
        "8",
        "synthetic joint \"control\"\nA",
    ]);
    (id, prepend(foam, options))
}

#[test]
fn joint_latent_cli_preserves_the_full_box_and_the_bound_thermal_record() {
    let (id, foam) = joint_latent_command();
    let base = base_foam::execute(&foam);
    assert_eq!(base.exit_code, 0, "{}", base.output);
    let output = success(&thermal_command(&id, foam));
    assert!(output.contains(&format!(r#""foam":{}"#, base.output)));
    // The complete independent-box budget remains; the declared segment is
    // reported separately and has its own exact nonlinear enclosure.
    assert!(output.contains(r#""total_batch":{"lo":"6400/3","hi":"2700","unit":"J"}"#));
    let segment = output.split_once(r#""joint_segment":"#).unwrap().1;
    assert!(segment.contains(r#""support_kind":"closed-line-segment","law":null"#));
    assert!(segment.contains(r#""source":"synthetic joint \"control\"\nA""#));
    assert!(segment.contains(r#""bounds":{"lo":"2400","hi":"7225/3","unit":"J"}"#));
    assert!(segment.contains(r#""attained":{"lo":"2400","hi":"7225/3","unit":"J"}"#));
    assert!(segment.contains(r#""denominator_lower_g":"320657/2000""#));
    assert!(
        segment.contains(
            r#""residual_gap":"0","method":"quadratic-stationary-point","status":"Exact""#
        )
    );
    assert!(segment.contains(r#""authority":"unadmitted""#));
    assert!(!output.contains('\n'));
    assert!(!output.contains(r#""admitted":true"#));
}

#[test]
fn varying_joint_loss_reports_a_conservative_specific_capacity_gap() {
    let (_, mut foam) = joint_latent_command();
    replace(&mut foam, "--joint-latent-segment", 4, "4.2");
    let result = base_foam::execute(&foam);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    let segment = result.output.split_once(r#""joint_segment":"#).unwrap().1;
    assert!(segment.contains(
        r#""method":"rational-interval-subdivision","status":"Conservative","subdivisions":8"#
    ));
    assert!(segment.contains(r#""denominator_lower_g":"320257/2000""#));
    assert!(segment.contains(r#""method":"quadratic-stationary-point","status":"Exact""#));
    assert_eq!(segment.matches(r#""status":"Conservative""#).count(), 1);
}

#[test]
fn invalid_joint_cli_declarations_refuse_before_emitting_a_budget() {
    let (_, foam) = joint_latent_command();
    for (field, value) in [
        (1, "100"),
        (2, "0.7"),
        (3, "201"),
        (7, "0"),
        (7, "65537"),
        (8, " "),
    ] {
        let mut arguments = foam.clone();
        replace(&mut arguments, "--joint-latent-segment", field, value);
        let result = base_foam::execute(&arguments);
        assert_eq!(result.exit_code, 2, "{}", result.output);
        assert!(result.output.contains("next_actions"));
        assert!(!result.output.contains(r#""total_batch":"#));
    }
    let mut missing_dsc = foam;
    let begin = missing_dsc
        .iter()
        .position(|value| value == "--core-dsc")
        .unwrap();
    let end = missing_dsc
        .iter()
        .position(|value| value == "--water-reaction")
        .unwrap();
    missing_dsc.drain(begin..end);
    let refused = base_foam::execute(&missing_dsc);
    assert_eq!(refused.exit_code, 2, "{}", refused.output);
    assert!(
        refused
            .output
            .contains("--joint-latent-segment requires --core-dsc")
    );
    let help = base_foam::execute(&words(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert!(help.output.contains("--joint-latent-segment"));
    assert!(help.output.contains("parent box retained"));
}
