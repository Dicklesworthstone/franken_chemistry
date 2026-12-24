use fchem_rung_network::cli::cure_tg as cli;

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn command() -> Vec<String> {
    words(&[
        "--uncured-tg-k",
        "250",
        "250",
        "measurement",
        "synthetic uncured observation",
        "DSC midpoint",
        "synthetic phase",
        "--fully-cured-tg-k",
        "350",
        "350",
        "measurement",
        "synthetic cured observation",
        "DSC midpoint",
        "synthetic phase",
        "--lambda",
        "1/2",
        "1/2",
        "specification",
        "synthetic family parameter",
        "--validity",
        "single-phase-thermoset",
        "0",
        "1",
        "declared synthetic applicability",
        "--conversion",
        "1/2",
        "1/2",
        "illustrative",
        "declared conversion support",
    ])
}

fn replace(arguments: &mut [String], flag: &str, offset: usize, value: &str) {
    let index = arguments
        .iter()
        .position(|argument| argument == flag)
        .unwrap();
    arguments[index + offset] = value.to_owned();
}

#[test]
fn command_reports_exact_model_value_and_complete_input_provenance() {
    let result = cli::execute(&command());
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(!result.output.contains('\n'));
    assert!(
        result
            .output
            .contains(r#""schema":"fchem.cure-tg.v1","ok":true"#)
    );
    assert!(
        result
            .output
            .contains(r#""model_status":"Estimated","grants":[]"#)
    );
    assert!(
        result
            .output
            .contains(r#""normalized_shift":{"lo":"1/3","hi":"1/3","unit":"1"}"#)
    );
    assert!(result.output.contains(r#""predicted_tg":{"quantity":{"lo":"850/3","hi":"850/3","unit":"K"},"origin":"derived calculation""#));
    for source in [
        "synthetic uncured observation",
        "synthetic cured observation",
        "synthetic family parameter",
        "declared synthetic applicability",
        "declared conversion support",
    ] {
        assert!(result.output.contains(source));
    }
    assert!(
        result
            .output
            .contains(r#""scope":"synthetic phase","method":"DSC midpoint""#)
    );
    assert!(
        result
            .output
            .contains(r#""cure_time":null,"vitrification_event":null"#)
    );
    assert!(
        result
            .output
            .contains("cannot substitute for a method-keyed measured Tg band")
    );
}

#[test]
fn source_labels_are_consumed_as_values_and_json_escaped() {
    let mut args = command();
    replace(&mut args, "--uncured-tg-k", 4, "--validity");
    replace(&mut args, "--fully-cured-tg-k", 4, "record\n\"α\"\\file");
    let result = cli::execute(&args);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(result.output.contains(r#""source":"--validity""#));
    assert!(result.output.contains(r#""source":"record\n\"α\"\\file""#));
    assert!(!result.output.contains('\n'));
}

#[test]
fn unlike_methods_invalid_domains_and_unsupported_phases_refuse() {
    for (flag, offset, value, expected_code) in [
        (
            "--fully-cured-tg-k",
            5,
            "DMA peak",
            "FCHEM-RUNG-SLOT-SEMANTICS",
        ),
        (
            "--fully-cured-tg-k",
            6,
            "another phase",
            "FCHEM-RUNG-SLOT-SEMANTICS",
        ),
        ("--lambda", 1, "0", "FCHEM-RUNG-OUT-OF-DOMAIN"),
        ("--lambda", 2, "1.1", "FCHEM-RUNG-OUT-OF-DOMAIN"),
        ("--validity", 3, "0.4", "FCHEM-RUNG-OUT-OF-DOMAIN"),
        ("--uncured-tg-k", 1, "0", "FCHEM-RUNG-OUT-OF-DOMAIN"),
        (
            "--validity",
            1,
            "two-phase-film",
            "FCHEM-ID-COMPOSITION-UNCLOSED",
        ),
    ] {
        let mut args = command();
        replace(&mut args, flag, offset, value);
        let result = cli::execute(&args);
        assert_eq!(result.exit_code, 2, "{flag} {value}: {}", result.output);
        assert!(result.output.contains(expected_code), "{}", result.output);
        assert!(result.output.contains(r#""next_actions":["#));
    }
}

/// A conversion outside the declared domain was refused without either range, and a conversion of 80 meant as a percentage
/// was told to move inside the domain, not that a conversion is a fraction.
#[test]
fn a_conversion_in_percent_or_outside_the_domain_is_refused_and_named() {
    let run = |conversion: &str, domain_hi: &str| {
        let mut args = command();
        replace(&mut args, "--conversion", 1, conversion);
        replace(&mut args, "--conversion", 2, conversion);
        replace(&mut args, "--validity", 3, domain_hi);
        cli::execute(&args)
    };
    for (conversion, domain_hi, texts, percent) in [
        (
            "80",
            "1",
            [
                "the conversion of 80 extends outside",
                "domain of 0 to 1",
                "80 % is 0.8",
            ],
            true,
        ),
        (
            "0.95",
            "0.9",
            [
                "the conversion of 0.95 extends outside",
                "domain of 0 to 0.9",
                "wholly inside",
            ],
            false,
        ),
    ] {
        let refused = run(conversion, domain_hi);
        assert_eq!(refused.exit_code, 2, "{}", refused.output);
        assert!(
            refused.output.contains("FCHEM-RUNG-OUT-OF-DOMAIN"),
            "{}",
            refused.output
        );
        for text in texts {
            assert!(refused.output.contains(text), "{text}: {}", refused.output);
        }
        assert_eq!(
            refused.output.contains(" % is "),
            percent,
            "{}",
            refused.output
        );
    }
    assert_eq!(run("0.8", "1").exit_code, 0);
}

#[test]
fn swapped_or_celsius_glass_transitions_are_refused_and_named() {
    let run = |uncured: &str, cured: &str| {
        let mut args = command();
        for (flag, value) in [("--uncured-tg-k", uncured), ("--fully-cured-tg-k", cured)] {
            replace(&mut args, flag, 1, value);
            replace(&mut args, flag, 2, value);
        }
        cli::execute(&args)
    };
    for (uncured, cured, texts) in [
        ("350", "250", ["at most 250 K", "at least 350 K", "swapped"]),
        (
            "25",
            "120",
            ["--uncured-tg-k: ", "of 25 K", "25 °C is 298.15 K"],
        ),
        (
            "250",
            "77",
            ["--fully-cured-tg-k: ", "of 77 K", "77 °C is 350.15 K"],
        ),
    ] {
        let refused = run(uncured, cured);
        assert_eq!(refused.exit_code, 2, "{}", refused.output);
        assert!(refused.output.contains("FCHEM-RUNG-OUT-OF-DOMAIN"));
        for text in texts {
            assert!(refused.output.contains(text), "{text}: {}", refused.output);
        }
    }
    assert_eq!(run("300", "300").exit_code, 0);
}

#[test]
fn incomplete_duplicate_and_oversized_commands_refuse_and_help_describes_all_inputs() {
    let mut missing = command();
    let index = missing.iter().position(|arg| arg == "--validity").unwrap();
    missing.drain(index..index + 5);
    assert_eq!(cli::execute(&missing).exit_code, 2);
    let mut duplicate = command();
    duplicate.extend(words(&[
        "--lambda",
        "1/2",
        "1/2",
        "illustrative",
        "duplicate",
    ]));
    assert_eq!(cli::execute(&duplicate).exit_code, 2);
    let mut oversized = command();
    replace(&mut oversized, "--uncured-tg-k", 4, &"x".repeat(513));
    assert_eq!(cli::execute(&oversized).exit_code, 2);
    let help = cli::execute(&words(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert!(help.output.contains("fchem.cure-tg.help.v1"));
    for flag in [
        "--uncured-tg-k",
        "--fully-cured-tg-k",
        "--lambda",
        "--validity",
        "--conversion",
    ] {
        assert!(help.output.contains(flag));
    }
}
