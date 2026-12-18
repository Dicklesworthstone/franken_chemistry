#![forbid(unsafe_code)]

// Keep the parser cases in process and check the public command against them.
#[allow(dead_code)]
#[path = "../examples/formula.rs"]
mod cli;

use fchem_formula::conservation::MAX_REACTION_TERMS;
use fchem_formula::{MAX_BALANCE_SPECIES, MAX_FORMULA_BYTES};

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

fn reaction() -> Vec<String> {
    args(&["--reaction", "-2", "H2", "-1", "O2", "2", "H2O"])
}

fn run_formula(input: &[String]) -> cli::CliOutcome {
    let out = std::process::Command::new("cargo")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["run", "--locked", "--quiet", "-j1"])
        .args(["--example", "formula", "--"])
        .args(input)
        .output()
        .expect("run formula example");
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    let mut output = String::from_utf8(out.stdout).expect("UTF-8 formula report");
    assert_eq!(output.pop(), Some('\n'), "missing report terminator");
    cli::CliOutcome {
        output,
        exit_code: out.status.code().expect("formula exit").try_into().unwrap(),
    }
}

fn assert_one_object(outcome: &cli::CliOutcome) {
    assert!(outcome.output.starts_with('{'));
    assert!(outcome.output.ends_with('}'));
    assert!(!outcome.output.contains('\n'));
    assert!(!outcome.output.contains('\r'));
    assert!(!outcome.output.contains('\u{2028}'));
    assert!(!outcome.output.contains('\u{2029}'));
}

fn certificate_hash(outcome: &cli::CliOutcome) -> &str {
    outcome
        .output
        .split_once("\"hash\":\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap()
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
fn balance_cli_solves_primitive_coefficients_with_the_manual_verifiers_certificate() {
    let input = args(&["--balance", "H2", "O2", "--to", "H2O"]);
    let solved = run_formula(&input);
    assert_eq!(solved.exit_code, 0, "{}", solved.output);
    assert_one_object(&solved);
    assert!(solved.output.contains("\"schema\":\"fchem.balance.v1\""));
    assert!(solved.output.contains("\"reactants\":[{\"canonical\":\"H2\",\"coefficient\":\"2\"},{\"canonical\":\"O2\",\"coefficient\":\"1\"}]"));
    assert!(
        solved
            .output
            .contains("\"products\":[{\"canonical\":\"H2O\",\"coefficient\":\"2\"}]")
    );
    assert!(solved.output.contains("\"distinct_isotope_labels\":0"));
    assert!(solved.output.contains("\"authority\":\"unadmitted\""));
    assert!(solved.output.contains("\"colour\":null,\"grants\":[]"));
    assert!(solved.output.contains("does not establish kinetics"));
    assert_eq!(
        certificate_hash(&solved),
        certificate_hash(&cli::execute(&reaction()))
    );

    let permuted = cli::execute(&args(&["--balance", "O2", "H2", "--to", "OH2"]));
    assert_eq!(permuted.exit_code, 0);
    assert!(permuted.output.contains("\"reactants\":[{\"canonical\":\"O2\",\"coefficient\":\"1\"},{\"canonical\":\"H2\",\"coefficient\":\"2\"}]"));
    assert_eq!(certificate_hash(&solved), certificate_hash(&permuted));
    assert_eq!(solved.output, cli::execute(&input).output);

    let ambiguous = args(&["--balance", "CO", "H2", "O2", "--to", "CO2", "H2O"]);
    let refused = run_formula(&ambiguous);
    assert_eq!(refused.exit_code, 2);
    assert_eq!(
        refused.output,
        assert_refusal(&ambiguous, "FCHEM-ID-COMPOSITION-UNCLOSED").output
    );
}

#[test]
fn balance_cli_handles_multiple_products_and_charge_without_guessing_chemistry() {
    let solved = cli::execute(&args(&["--balance", "C3H8", "O2", "--to", "CO2", "H2O"]));
    assert_eq!(solved.exit_code, 0, "{}", solved.output);
    assert_one_object(&solved);
    assert!(solved.output.contains("\"reactants\":[{\"canonical\":\"H8C3\",\"coefficient\":\"1\"},{\"canonical\":\"O2\",\"coefficient\":\"5\"}]"));
    assert!(solved.output.contains("\"products\":[{\"canonical\":\"CO2\",\"coefficient\":\"3\"},{\"canonical\":\"H2O\",\"coefficient\":\"4\"}]"));

    let ions = cli::execute(&args(&["--balance", "Ag+", "Cl-", "--to", "AgCl"]));
    assert_eq!(ions.exit_code, 0, "{}", ions.output);
    assert!(
        ions.output
            .contains("\"canonical\":\"Ag+\",\"coefficient\":\"1\"")
    );
    assert_refusal(
        &args(&["--balance", "Na+", "--to", "Na"]),
        "FCHEM-ID-COMPOSITION-UNCLOSED",
    );
}

#[test]
fn balance_cli_preserves_isotope_labels_without_changing_manual_reaction_scope() {
    let solved = cli::execute(&args(&["--balance", "[2]H2", "O2", "--to", "[2]H2O"]));
    assert_eq!(solved.exit_code, 0, "{}", solved.output);
    assert_one_object(&solved);
    assert!(
        solved
            .output
            .contains("\"canonical\":\"[2]H2\",\"coefficient\":\"2\"")
    );
    assert!(
        solved
            .output
            .contains("\"canonical\":\"[2]H2O\",\"coefficient\":\"2\"")
    );
    assert!(solved.output.contains("\"distinct_isotope_labels\":1"));
    assert!(
        solved
            .output
            .contains("\"scope\":\"element, declared isotope-label and charge conservation only\"")
    );
    assert!(solved.output.contains("no nuclide existence"));
    assert_refusal(
        &args(&["--balance", "[2]H2", "O2", "--to", "H2O"]),
        "FCHEM-ID-COMPOSITION-UNCLOSED",
    );
    assert_refusal(
        &args(&["--reaction", "-2", "[2]H2", "-1", "O2", "2", "[2]H2O"]),
        "FCHEM-ID-COMPOSITION-UNCLOSED",
    );
}

#[test]
fn balance_cli_refuses_ambiguity_unused_species_duplicate_compositions_and_wrong_sides() {
    for input in [
        args(&["--balance", "CO", "H2", "O2", "--to", "CO2", "H2O"]),
        args(&["--balance", "H2", "O2", "--to", "H2O", "CO2"]),
        args(&["--balance", "H2", "O2", "--to", "H2O", "OH2"]),
        args(&["--balance", "H2O", "H2", "--to", "O2"]),
        args(&["--balance", "H2", "--to", "O2"]),
    ] {
        let refusal = assert_refusal(&input, "FCHEM-ID-COMPOSITION-UNCLOSED");
        assert!(!refusal.output.contains("\"reactants\":"));
        assert!(!refusal.output.contains("\"products\":"));
    }
}

#[test]
fn balance_cli_requires_one_separator_complete_sides_and_bounded_formula_inputs() {
    for input in [
        args(&["--balance"]),
        args(&["--balance", "H2", "O2", "H2O"]),
        args(&["--balance", "--to", "H2O"]),
        args(&["--balance", "H2", "O2", "--to"]),
        args(&["--balance", "H2", "--to", "O2", "--to", "H2O"]),
        args(&["--balance", "H2", "--help", "--to", "H2O"]),
        args(&["--balance", "H2", "O2", "--to", "H2O)"]),
    ] {
        assert_refusal(&input, "FCHEM-ID-FORMULA-SYNTAX");
    }
    let mut oversized = vec!["--balance".to_owned()];
    oversized.extend(std::iter::repeat_n("H2".to_owned(), MAX_BALANCE_SPECIES));
    oversized.extend(args(&["--to", "H2O"]));
    assert_refusal(&oversized, "FCHEM-ID-FORMULA-SYNTAX");
    assert_refusal(
        &args(&["--balance", "H2", "Xx", "--to", "H2O"]),
        "FCHEM-ID-UNKNOWN-ELEMENT",
    );
    let overflow = format!("H{}", i128::MAX as u128 + 1);
    assert_refusal(
        &args(&["--balance", &overflow, "O2", "--to", "H2O"]),
        "FCHEM-NUM-OVERFLOW",
    );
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
fn zero_identity_one_sided_and_isotope_reactions_do_not_gain_certificates() {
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
    assert!(help.output.contains("--balance REACTANT"));
    assert!(help.output.contains("\"balance_species\":64"));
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
