#![forbid(unsafe_code)]

// Exercise the runnable example's actual argument parser and renderer without
// depending on a prebuilt executable or starting a child process.
#[allow(dead_code)]
#[path = "../examples/formula.rs"]
mod cli;

use fchem_formula::MAX_FORMULA_BYTES;
use fchem_formula::conservation::MAX_REACTION_TERMS;

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

fn reaction() -> Vec<String> {
    args(&["--reaction", "-2", "H2", "-1", "O2", "2", "H2O"])
}

fn assert_one_object(outcome: &cli::CliOutcome) {
    assert!(outcome.output.starts_with('{'));
    assert!(outcome.output.ends_with('}'));
    assert!(!outcome.output.contains('\n'));
    assert!(!outcome.output.contains('\r'));
    assert!(!outcome.output.contains('\u{2028}'));
    assert!(!outcome.output.contains('\u{2029}'));
}

fn assert_refusal(input: &[String], code: &str) -> cli::CliOutcome {
    let outcome = cli::execute(input);
    assert_eq!(outcome.exit_code, 2, "{input:?}");
    assert_one_object(&outcome);
    assert!(outcome.output.contains("\"ok\":false"));
    assert!(outcome.output.contains(&format!("\"code\":\"{code}\"")));
    assert!(outcome.output.contains("\"reason\":"));
    assert!(outcome.output.contains("\"next_actions\":[\""));
    assert!(!outcome.output.contains("\"certificate\":"));
    assert!(!outcome.output.contains("\"atoms\":"));
    outcome
}

#[test]
fn hydrate_cli_emits_canonical_composition_with_exact_count_strings() {
    let out = cli::execute(&args(&["CuSO4·5H2O"]));
    assert_eq!(out.exit_code, 0);
    assert_one_object(&out);
    assert!(out.output.contains("\"schema\":\"fchem.formula.v1\""));
    assert!(out.output.contains("\"canonical\":\"H10O9SCu\""));
    assert!(out.output.contains("\"atoms\":[{\"symbol\":\"H\",\"isotope\":null,\"count\":\"10\"},{\"symbol\":\"O\",\"isotope\":null,\"count\":\"9\"},{\"symbol\":\"S\",\"isotope\":null,\"count\":\"1\"},{\"symbol\":\"Cu\",\"isotope\":null,\"count\":\"1\"}]"));
    assert!(out.output.contains("\"charge\":\"0\""));
    assert!(
        out.output
            .contains("\"scope\":\"composition identity only\"")
    );
    assert!(out.output.contains("\"authority\":\"unadmitted\""));
    assert!(out.output.contains("\"colour\":null,\"grants\":[]"));
    assert!(
        out.output
            .contains("does not establish equal molecular structure")
    );
}

#[test]
fn isotope_labels_and_literal_sign_first_charges_survive_the_cli() {
    let heavy = cli::execute(&args(&["[2]H2O"]));
    assert_eq!(heavy.exit_code, 0);
    assert!(
        heavy
            .output
            .contains("\"symbol\":\"H\",\"isotope\":2,\"count\":\"2\"")
    );
    let sulfate = cli::execute(&args(&["SO4-2"]));
    assert_eq!(sulfate.exit_code, 0);
    assert!(sulfate.output.contains("\"charge\":\"-2\""));
    assert!(
        sulfate
            .output
            .contains("\"symbol\":\"O\",\"isotope\":null,\"count\":\"4\"")
    );
    let literal = cli::execute(&args(&["SO42-"]));
    assert_eq!(literal.exit_code, 0);
    assert!(literal.output.contains("\"charge\":\"-1\""));
    assert!(
        literal
            .output
            .contains("\"symbol\":\"O\",\"isotope\":null,\"count\":\"42\"")
    );
}

#[test]
fn reaction_cli_emits_a_full_certificate_without_authority() {
    let out = cli::execute(&reaction());
    assert_eq!(out.exit_code, 0);
    assert_one_object(&out);
    assert!(out.output.contains("\"schema\":\"fchem.conservation.v1\""));
    assert!(
        out.output
            .contains("\"certificate\":{\"algorithm\":\"BLAKE3\",\"hash\":\"")
    );
    let hash = out
        .output
        .split_once("\"hash\":\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    assert_eq!(hash.len(), 64);
    assert!(
        hash.bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    );
    assert!(
        out.output
            .contains("\"scope\":\"element and charge conservation only\"")
    );
    assert!(out.output.contains("\"authority\":\"unadmitted\""));
    assert!(out.output.contains("\"colour\":null,\"grants\":[]"));
    assert!(out.output.contains("does not establish kinetics"));
    assert!(
        out.output
            .contains("Isomers are indistinguishable by composition")
    );
}

#[test]
fn reordering_fractional_scale_duplicates_and_spectators_preserve_the_certificate() {
    let expected = cli::execute(&reaction());
    let fractional = cli::execute(&args(&["--reaction", "1", "OH2", "-0.5", "O2", "-1", "H2"]));
    assert_eq!(fractional.exit_code, 0);
    assert_eq!(fractional.output, expected.output);
    let split = cli::execute(&args(&[
        "--reaction",
        "-1",
        "H2",
        "-1",
        "H2",
        "-1",
        "O2",
        "1",
        "OH2",
        "1",
        "H2O",
        "-3",
        "N2",
        "3",
        "N2",
        "0",
        "He",
    ]));
    assert_eq!(split.exit_code, 0);
    assert_eq!(split.output, expected.output);
    let fraction = cli::execute(&args(&[
        "--reaction",
        "1/2",
        "H2O",
        "-1/4",
        "O2",
        "-1/2",
        "H2",
    ]));
    assert_eq!(fraction.exit_code, 0);
    assert_eq!(fraction.output, expected.output);
}

#[test]
fn element_and_charge_defects_return_repairable_refusals() {
    let unbalanced = assert_refusal(
        &args(&["--reaction", "-1", "C2H3NO", "-1", "CH4O", "1", "C3H6NO2"]),
        "FCHEM-ID-COMPOSITION-UNCLOSED",
    );
    assert!(unbalanced.output.contains("H"));
    let charged = assert_refusal(
        &args(&["--reaction", "-1", "Na+", "1", "Na"]),
        "FCHEM-ID-COMPOSITION-UNCLOSED",
    );
    assert!(charged.output.contains("charge"));
}

#[test]
fn vacuous_and_label_losing_reactions_do_not_gain_certificates() {
    for input in [
        args(&["--reaction", "0", "H2", "0", "O2", "0", "H2O"]),
        args(&["--reaction", "-1", "H2", "1", "H2"]),
        args(&["--reaction", "1", "H2O"]),
    ] {
        assert_refusal(&input, "FCHEM-ID-COMPOSITION-UNCLOSED");
    }
    let isotope = assert_refusal(
        &args(&["--reaction", "-1", "[2]H2", "1", "H2"]),
        "FCHEM-ID-COMPOSITION-UNCLOSED",
    );
    assert!(isotope.output.contains("nuclide"));
}

#[test]
fn missing_extra_and_unknown_arguments_are_typed_refusals() {
    for input in [
        vec![],
        args(&["H2O", "O2"]),
        args(&["--help", "H2O"]),
        args(&["--reacton", "-2", "H2"]),
        args(&["--reaction"]),
        args(&["--reaction", "-2"]),
        args(&["--reaction", "-2", "H2", "-1"]),
        args(&["--reaction", "--help", "H2"]),
    ] {
        assert_refusal(&input, "FCHEM-ID-FORMULA-SYNTAX");
    }
}

#[test]
fn all_input_is_parsed_before_any_success_is_returned() {
    let mut input = reaction();
    input.extend(args(&["1", "H2O)"]));
    assert_refusal(&input, "FCHEM-ID-FORMULA-SYNTAX");
    for invalid in ["NaN", "inf", "1/0", "1.5/2", ""] {
        let mut input = reaction();
        input[1] = invalid.to_owned();
        assert_refusal(&input, "FCHEM-ID-COMPOSITION-UNCLOSED");
    }
    assert_refusal(&args(&["Xx2"]), "FCHEM-ID-UNKNOWN-ELEMENT");
    assert_refusal(&args(&["H0"]), "FCHEM-ID-FORMULA-SYNTAX");
}

#[test]
fn numeric_overflow_is_distinct_from_syntax_failure() {
    let overflow = format!("H{}", i128::MAX as u128 + 1);
    assert_refusal(&[overflow], "FCHEM-NUM-OVERFLOW");
    let mut input = reaction();
    input[1] = "9".repeat(100);
    assert_refusal(&input, "FCHEM-NUM-OVERFLOW");
}

#[test]
fn refusal_text_cannot_inject_html_json_fields_or_output_lines() {
    let malicious = "--\"><script>&\\\n\u{001f}\u{2028}\u{2029}";
    let out = assert_refusal(&args(&[malicious]), "FCHEM-ID-FORMULA-SYNTAX");
    assert!(!out.output.contains('<'));
    assert!(!out.output.contains('>'));
    assert!(!out.output.contains('&'));
    assert!(!out.output.contains('\u{001f}'));
    assert!(out.output.contains("\\u003cscript\\u003e"));
    assert!(out.output.contains("\\u0026"));
    assert_eq!(out.output.matches("\"ok\":").count(), 1);
}

#[test]
fn help_and_input_bounds_have_defined_outcomes() {
    let help = cli::execute(&args(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert_one_object(&help);
    assert!(help.output.contains("COEFFICIENT FORMULA"));
    assert!(help.output.contains("sign-first"));
    assert!(
        help.output
            .contains("\"exit_codes\":{\"0\":\"result or help\",\"2\":\"typed refusal\"}")
    );
    assert_eq!(cli::execute(&args(&["-h"])).output, help.output);

    assert_refusal(
        &["H".repeat(MAX_FORMULA_BYTES + 1)],
        "FCHEM-ID-FORMULA-SYNTAX",
    );
    assert_refusal(
        &vec!["H".repeat(MAX_FORMULA_BYTES); 65],
        "FCHEM-ID-FORMULA-SYNTAX",
    );
    let mut too_many = vec!["--reaction".to_owned()];
    for _ in 0..=MAX_REACTION_TERMS {
        too_many.extend(args(&["-1", "H2"]));
    }
    assert_refusal(&too_many, "FCHEM-ID-FORMULA-SYNTAX");
}

#[test]
fn mass_command_reports_the_input_table_and_exact_bounds() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/test-masses.tsv"
    );
    let output = cli::execute(&args(&[
        "--mass",
        "H2",
        "normal-terrestrial",
        "--standard",
        path,
    ]));
    assert_eq!(output.exit_code, 0, "{}", output.output);
    for field in [
        r#""lo":"2","hi":"11/5""#,
        r#""version":"test-v1""#,
        r#""nuclide_table":null"#,
        r#""authority":"unadmitted""#,
    ] {
        assert!(output.output.contains(field), "{}", output.output);
    }
    let wrong_kind = cli::execute(&args(&[
        "--mass",
        "[2]H",
        "explicit-only",
        "--nuclides",
        path,
    ]));
    assert_eq!(wrong_kind.exit_code, 2);
}

#[test]
fn isotope_exchange_certificate_binds_labels_and_ignores_common_scale_and_order() {
    let exchange = |mass: u16| {
        args(&[
            "--reaction",
            "-1",
            "H2",
            "-1",
            &format!("[{mass}]H2"),
            "2",
            &format!("H[{mass}]H"),
        ])
    };
    let balanced = cli::execute(&exchange(2));
    assert_eq!(balanced.exit_code, 0, "{}", balanced.output);
    assert!(
        balanced
            .output
            .contains("\"distinct_net_isotope_labels\":1")
    );
    assert!(
        balanced
            .output
            .contains("declared isotope-label and charge")
    );
    let scaled = cli::execute(&args(&[
        "--reaction",
        "1",
        "[2]HH",
        "-1/2",
        "[2]H2",
        "-1/2",
        "H2",
    ]));
    assert_eq!(scaled.output, balanced.output);
    let different_label = cli::execute(&exchange(3));
    assert_eq!(different_label.exit_code, 0);
    assert_ne!(different_label.output, balanced.output);
    // Equal element counts and equal mass-number multisets still fail when swapped across elements.
    let swapped = assert_refusal(
        &args(&["--reaction", "-1", "[13]C[15]N", "1", "[15]C[13]N"]),
        "FCHEM-ID-COMPOSITION-UNCLOSED",
    );
    assert!(swapped.output.contains("nuclide label"));
    let charge = assert_refusal(
        &args(&["--reaction", "-1", "[2]H+", "1", "[2]H"]),
        "FCHEM-ID-COMPOSITION-UNCLOSED",
    );
    assert!(charge.output.contains("charge"));
    // Label balance alone cannot mask a missing unlabelled atom in the same element row.
    let missing = assert_refusal(
        &args(&["--reaction", "-1", "H[2]H", "1", "[2]H"]),
        "FCHEM-ID-COMPOSITION-UNCLOSED",
    );
    assert!(missing.output.contains("H"));
}

#[test]
fn natural_certificate_identity_survives_labelled_spectators() {
    let expected = cli::execute(&reaction());
    assert!(
        expected
            .output
            .contains("9f7084e986a254bab1382f3ec918a420f9d56b3152176f11f9a62c3df495c284")
    );
    let mut terms = reaction();
    terms.extend(args(&["-1", "[18]O", "1", "[18]O"]));
    assert_eq!(cli::execute(&terms).output, expected.output);
}

#[test]
fn automatic_balance_emits_positive_primitive_coefficients_and_the_upstream_certificate() {
    let output = cli::execute(&args(&["--balance", "C2H6", "O2", "--to", "CO2", "H2O"]));
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert_one_object(&output);
    for expected in [
        r#""schema":"fchem.balance.v1""#,
        r#""reactants":[{"formula":"H6C2","coefficient":"2"},{"formula":"O2","coefficient":"7"}]"#,
        r#""products":[{"formula":"CO2","coefficient":"4"},{"formula":"H2O","coefficient":"6"}]"#,
        r#""coefficient_basis":"strictly positive primitive integers""#,
        r#""scope":"element and charge conservation only""#,
        r#""authority":"unadmitted","colour":null,"grants":[]"#,
        "does not establish reaction feasibility",
    ] {
        assert!(output.output.contains(expected), "{}", output.output);
    }
    let terms = [("C2H6", -2), ("O2", -7), ("CO2", 4), ("H2O", 6)]
        .into_iter()
        .map(|(formula, coefficient)| {
            (
                fchem_formula::Formula::parse(formula).unwrap(),
                fchem_elements::Rational::integer(coefficient),
            )
        })
        .collect::<Vec<_>>();
    let certificate = fchem_formula::conservation::verify_reaction(&terms).unwrap();
    assert!(
        output
            .output
            .contains(&format!(r#""hash":"{}""#, certificate.identity().to_hex()))
    );
}

#[test]
fn automatic_balance_preserves_declared_order_hydrates_and_sign_first_charge() {
    let hydrate = cli::execute(&args(&["--balance", "CuSO4·5H2O", "--to", "H2O", "CuSO4"]));
    assert_eq!(hydrate.exit_code, 0, "{}", hydrate.output);
    assert_one_object(&hydrate);
    assert!(
        hydrate
            .output
            .contains(r#""reactants":[{"formula":"H10O9SCu","coefficient":"1"}]"#)
    );
    assert!(hydrate.output.contains(
        r#""products":[{"formula":"H2O","coefficient":"5"},{"formula":"O4SCu","coefficient":"1"}]"#
    ));

    let redox = cli::execute(&args(&[
        "--balance",
        "Fe+2",
        "H+",
        "MnO4-",
        "--to",
        "H2O",
        "Fe+3",
        "Mn+2",
    ]));
    assert_eq!(redox.exit_code, 0, "{}", redox.output);
    assert_one_object(&redox);
    assert!(redox.output.contains(r#""reactants":[{"formula":"Fe+2","coefficient":"5"},{"formula":"H+","coefficient":"8"},{"formula":"O4Mn-","coefficient":"1"}]"#));
    assert!(redox.output.contains(r#""products":[{"formula":"H2O","coefficient":"4"},{"formula":"Fe+3","coefficient":"5"},{"formula":"Mn+2","coefficient":"1"}]"#));
}

#[test]
fn automatic_balance_never_emits_partial_coefficients_for_ambiguous_or_invalid_inputs() {
    for input in [
        args(&["--balance"]),
        args(&["--balance", "H2", "O2", "H2O"]),
        args(&["--balance", "--to", "H2O"]),
        args(&["--balance", "H2", "--to"]),
        args(&["--balance", "H2", "--to", "H2O", "--to", "O2"]),
        args(&["--balance", "H2", "O2", "--to", "H2O", "--mass"]),
        args(&["--balance", "2", "H2", "O2", "--to", "H2O"]),
        args(&["--balance", "H2", "O2", "--to", "H2O)"]),
    ] {
        assert_refusal(&input, "FCHEM-ID-FORMULA-SYNTAX");
    }
    for input in [
        args(&["--balance", "C", "O2", "--to", "CO", "CO2"]),
        args(&["--balance", "H2", "--to", "O2"]),
        args(&["--balance", "H2", "O2", "--to", "H2O", "CO2"]),
        args(&["--balance", "H2", "O2", "--to", "H2O", "OH2"]),
        args(&["--balance", "[2]H2", "O2", "--to", "H2O"]),
    ] {
        let output = assert_refusal(&input, "FCHEM-ID-COMPOSITION-UNCLOSED");
        assert!(!output.output.contains(r#""products":["#));
    }
    let enormous_carbon = format!("C{}", i128::MAX);
    let enormous_hydrogen = format!("H{}", i128::MAX - 1);
    assert_refusal(
        &args(&[
            "--balance",
            &enormous_carbon,
            &enormous_hydrogen,
            "--to",
            "CH",
        ]),
        "FCHEM-NUM-OVERFLOW",
    );
}

#[test]
fn automatic_balance_help_and_species_cap_keep_existing_modes_available() {
    let help = cli::execute(&args(&["--help"]));
    assert_eq!(help.exit_code, 0);
    for expected in [
        "formula --balance REACTANT [REACTANT ...] --to PRODUCT [PRODUCT ...]",
        "formula --mass FORMULA",
        "formula --reaction COEFFICIENT FORMULA",
        r#""balance_species":64"#,
        r#""balance_operations":1000000"#,
    ] {
        assert!(help.output.contains(expected));
    }
    let mut too_many = args(&["--balance"]);
    too_many
        .extend((1..=fchem_formula::balance::MAX_BALANCE_SPECIES).map(|count| format!("H{count}")));
    too_many.extend(args(&["--to", "H2O"]));
    assert_refusal(&too_many, "FCHEM-ID-FORMULA-SYNTAX");
}


#[test]
fn automatic_isotope_exchange_returns_the_verified_primitive_balance() {
    let output = cli::execute(&args(&["--balance", "H2", "[2]H2", "--to", "H[2]H"]));
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert!(output.output.contains(r#""formula":"H[2]H","coefficient":"2""#));
    assert!(output.output.contains(r#""distinct_net_isotope_labels":1"#));
}
