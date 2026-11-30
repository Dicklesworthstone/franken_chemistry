#![forbid(unsafe_code)]

// Exercise the same parser and renderer as the runnable example without spawning
// cargo or depending on a prebuilt target directory.
#[allow(dead_code)]
#[path = "../examples/pu.rs"]
mod cli;

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|s| s.to_string()).collect()
}
fn coating() -> Vec<String> {
    args(&[
        "--polyol", "diol", "70", "112", "112", "--polyol", "triol", "10", "330", "330", "--water",
        "0.06", "--nco", "21.8", "21.8", "--index", "105",
    ])
}

#[test]
fn coating_cli_returns_one_json_line_with_exact_units_and_full_provenance() {
    let out = cli::execute(&coating());
    assert_eq!(out.exit_code, 0);
    assert!(!out.output.contains('\n'));
    assert!(out.output.contains("\"required_isocyanate_mass\":{\"lo\":\"87151535349/2098471270\",\"hi\":\"87151535349/2098471270\",\"unit\":\"g\"}"));
    assert!(out.output.contains("\"authority\":\"unadmitted\""));
    assert!(out.output.contains("\"scope\":\"conditional arithmetic\""));
    assert!(out.output.contains("\"receipts\":["));
    assert!(out.output.contains("\"blake3\":"));
    assert!(
        out.output
            .contains("\"origin\":\"user-declared specification\"")
    );
    assert!(!out.output.contains("\"origin\":\"measurement\""));
}

#[test]
fn exact_fraction_equivalent_argument_reproduces_foam_oracle() {
    let input = args(&[
        "--polyol",
        "a",
        "70",
        "56",
        "56",
        "--polyol",
        "b",
        "30",
        "170",
        "170",
        "--equivalent",
        "deoa",
        "0.5",
        "5257/150",
        "5257/150",
        "--water",
        "1.8",
        "--nco",
        "31",
        "31",
        "--index",
        "90",
    ]);
    let out = cli::execute(&input);
    assert_eq!(out.exit_code, 0);
    assert!(out.output.contains("\"required_isocyanate_mass\":{\"lo\":\"1434706003860957/31374455730100\",\"hi\":\"1434706003860957/31374455730100\",\"unit\":\"g\"}"));
}

#[test]
fn full_datasheet_ranges_survive_the_cli() {
    let input = args(&[
        "--polyol", "diol", "70", "108", "116", "--polyol", "triol", "10", "320", "340", "--water",
        "0.06", "--nco", "21.5", "22.1", "--index", "105",
    ]);
    let out = cli::execute(&input);
    assert_eq!(out.exit_code, 0);
    assert!(out.output.contains("\"required_isocyanate_mass\":{\"lo\":\"16855035516/425469863\",\"hi\":\"90027893118/2069593225\",\"unit\":\"g\"}"));
}

#[test]
fn every_required_singleton_must_be_present() {
    for (flag, count) in [("--water", 2), ("--nco", 3), ("--index", 2)] {
        let mut input = coating();
        let start = input.iter().position(|x| x == flag).unwrap();
        input.drain(start..start + count);
        let out = cli::execute(&input);
        assert_eq!(out.exit_code, 2, "{flag}");
        assert!(
            out.output.contains("\"code\":\"FCHEM-ID-MISSING-AXIS\""),
            "{flag}"
        );
        assert!(out.output.contains("\"next_actions\":["));
    }
}

#[test]
fn duplicate_singletons_and_unknown_flags_refuse() {
    for extra in [
        args(&["--water", "0"]),
        args(&["--nco", "20", "21"]),
        args(&["--index", "100"]),
        args(&["--waterr", "0"]),
    ] {
        let mut input = coating();
        input.extend(extra);
        let out = cli::execute(&input);
        assert_eq!(out.exit_code, 2);
        assert!(
            out.output
                .contains("\"code\":\"FCHEM-ID-COMPOSITION-UNCLOSED\"")
        );
    }
}

#[test]
fn malformed_or_semantically_invalid_numeric_inputs_refuse() {
    for bad in ["NaN", "inf", "1/0", "-0.1"] {
        let mut input = coating();
        let pos = input.iter().position(|s| s == "--water").unwrap() + 1;
        input[pos] = bad.to_owned();
        let out = cli::execute(&input);
        assert_eq!(out.exit_code, 2, "{bad}");
        assert!(out.output.contains("\"ok\":false"));
    }
    let out = cli::execute(&args(&["--polyol", "diol", "70"]));
    assert_eq!(out.exit_code, 2);
}

#[test]
fn arbitrary_names_are_json_escaped_without_extra_lines() {
    let mut input = coating();
    input[1] = "diol\"\\\n\u{1f}\u{2028}".to_owned();
    let out = cli::execute(&input);
    assert_eq!(out.exit_code, 0);
    assert!(!out.output.contains('\n'));
    assert!(!out.output.contains('\u{1f}'));
    assert!(!out.output.contains('\u{2028}'));
    assert!(out.output.contains("diol\\\"\\\\\\n\\u001f\\u2028.mass"));
}

#[test]
fn duplicate_slot_across_oh_and_equivalent_channels_refuses() {
    let mut input = coating();
    input.extend(args(&["--equivalent", "diol", "1", "30", "30"]));
    let out = cli::execute(&input);
    assert_eq!(out.exit_code, 2);
    assert!(out.output.contains("duplicate active-hydrogen slot"));
}

#[test]
fn help_and_explicit_dry_declaration_have_defined_outcomes() {
    let help = cli::execute(&args(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert!(!help.output.contains('\n'));
    assert!(
        help.output
            .contains("--equivalent NAME MASS_G EW_LOW EW_HIGH")
    );
    assert!(help.output.contains("Exit 0"));
    let mut input = coating();
    let pos = input.iter().position(|s| s == "--water").unwrap() + 1;
    input[pos] = "0".into();
    let dry = cli::execute(&input);
    assert_eq!(dry.exit_code, 0);
    assert!(
        dry.output
            .contains("\"water_equivalents\":{\"lo\":\"0\",\"hi\":\"0\",\"unit\":\"eq\"}")
    );
    assert!(
        dry.output
            .contains("\"required_isocyanate_mass\":{\"lo\":\"70210407/1747270\"")
    );
}

#[test]
fn arguments_are_bounded_before_processing() {
    let out = cli::execute(&vec!["--help".into(); 513]);
    assert_eq!(out.exit_code, 2);
    let out = cli::execute(&["x".repeat(2049)]);
    assert_eq!(out.exit_code, 2);
}
