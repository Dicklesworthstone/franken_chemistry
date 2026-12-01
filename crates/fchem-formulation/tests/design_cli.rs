#![forbid(unsafe_code)]

// Exercise the runnable example's parser/renderer without a linked JSON crate.
// Independent process-level JSON parsing is a separate integration check.
#[allow(dead_code)]
#[path = "../examples/design.rs"]
mod cli;

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

fn slot(name: &str, amount: &str, role: &str, package: &str) -> Vec<String> {
    let mut result = args(&[
        "--slot",
        name,
        amount,
        role,
        package,
        "feed",
        "fixture supplier",
        name,
        "revision-1",
    ]);
    result.push("ab".repeat(32));
    result.push("T-QUARANTINE".into());
    result
}

fn recipe() -> Vec<String> {
    let mut result = args(&["--basis", "mass"]);
    result.extend(slot("diol", "70", "polyol", "A"));
    result.extend(slot("triol", "30", "polyol", "A"));
    result.extend(slot("iso", "50", "isocyanate", "B"));
    result
}

fn coating() -> Vec<String> {
    let mut result = recipe();
    result.extend(args(&[
        "--whole-feed",
        "--mix",
        "feed",
        "60",
        "300",
        "--cure",
        "feed",
        "3600",
        "298.15",
        "1/2",
    ]));
    result
}

fn id<'a>(output: &'a str, object: &str) -> &'a str {
    let prefix = format!("\"{object}\":{{\"id\":\"");
    let start = output.find(&prefix).unwrap() + prefix.len();
    &output[start..start + output[start..].find('"').unwrap()]
}

fn assert_refused(input: &[String]) {
    let outcome = cli::execute(input);
    assert_eq!(
        outcome.exit_code, 2,
        "input={input:?}, output={}",
        outcome.output
    );
    assert!(outcome.output.contains("\"schema\":\"fchem.refusal.v1\""));
    assert!(outcome.output.contains("\"ok\":false"));
    assert!(outcome.output.contains("\"next_actions\":["));
    assert!(!outcome.output.contains('\n'));
}

#[test]
fn recipe_to_candidate_json_retains_exact_inputs_bases_references_and_route() {
    let outcome = cli::execute(&coating());
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    let output = &outcome.output;
    assert!(!output.contains('\n'));
    assert!(output.contains("\"schema\":\"fchem.design.v1\""));
    assert!(output.contains("\"authority\":\"unadmitted\""));
    assert!(output.contains("\"colour\":null,\"grants\":[]"));
    assert!(output.contains("\"arguments\":[\"--basis\",\"mass\""));
    assert!(output.contains("\"entry_basis\":{\"kind\":\"mass\",\"unit\":\"g\"}"));
    assert!(output.contains("\"amounts\":{\"diol\":\"70\",\"iso\":\"50\",\"triol\":\"30\"}"));
    assert!(output.contains("\"scope\":{\"kind\":\"feed\"}"));
    assert!(output.contains(
        "\"source_amounts\":{\"diol\":\"70\",\"iso\":\"50\",\"triol\":\"30\"},\"total\":\"150\""
    ));
    assert!(output.contains("\"fractions\":{\"diol\":\"7/15\",\"iso\":\"1/3\",\"triol\":\"1/5\"}"));
    assert!(output.contains("\"scope\":{\"kind\":\"package\",\"name\":\"A\"}"));
    assert!(output.contains("\"fractions\":{\"diol\":\"7/10\",\"triol\":\"3/10\"}"));
    assert!(output.contains("\"composition\":\"unresolved\""));
    assert!(
        output.contains(
            "\"declared_tier\":\"T-QUARANTINE\",\"authority\":\"unverified declaration\""
        )
    );
    assert!(output.contains(&format!("\"document_blake3\":\"{}\"", "ab".repeat(32))));
    assert!(output.contains("\"input_binding\":\"whole-feed\",\"initial_streams\":[\"feed\"]"));
    assert!(output.contains(
        "\"kind\":\"mix\",\"stream\":\"feed\",\"duration_s\":\"60\",\"speed_rpm\":\"300\""
    ));
    assert!(output.contains(
        "\"time_s\":\"3600\",\"temperature_k\":\"5963/20\",\"relative_humidity\":\"1/2\""
    ));
    assert!(output.contains("\"final_streams\":[\"feed\"]"));
    assert!(output.contains("\"architecture\":null"));
    for (object, kind) in [
        ("recipe", "formulation"),
        ("route", "route"),
        ("candidate", "candidate"),
    ] {
        let value = id(output, object);
        let prefix = format!("fchem:{kind}:");
        assert!(value.starts_with(&prefix));
        assert_eq!(value.len(), prefix.len() + 64);
    }
}

#[test]
fn scaling_and_equivalent_mass_fraction_or_pphp_entry_keep_scientific_ids() {
    let original = cli::execute(&coating());
    let mut scaled = coating();
    for index in 0..scaled.len() {
        if scaled[index] == "--slot" {
            let amount: u32 = scaled[index + 2].parse().unwrap();
            scaled[index + 2] = (amount * 10).to_string();
        }
    }
    let scaled = cli::execute(&scaled);
    assert_eq!(scaled.exit_code, 0);
    assert_eq!(
        id(&original.output, "candidate"),
        id(&scaled.output, "candidate")
    );
    assert!(
        scaled
            .output
            .contains("\"amounts\":{\"diol\":\"700\",\"iso\":\"500\",\"triol\":\"300\"}")
    );
    let mut pphp = coating();
    pphp[1] = "pphp".into();
    pphp.extend(args(&["--reference", "diol", "--reference", "triol"]));
    let pphp = cli::execute(&pphp);
    assert_eq!(pphp.exit_code, 0, "{}", pphp.output);
    assert_eq!(
        id(&original.output, "candidate"),
        id(&pphp.output, "candidate")
    );
    assert!(
        pphp.output
            .contains("\"polyol_reference\":[\"diol\",\"triol\"]")
    );
    let mut fraction = coating();
    fraction[1] = "fraction".into();
    for index in 0..fraction.len() {
        if fraction[index] == "--slot" {
            fraction[index + 2] = match fraction[index + 1].as_str() {
                "diol" => "7/15",
                "triol" => "1/5",
                _ => "1/3",
            }
            .into();
        }
    }
    let fraction = cli::execute(&fraction);
    assert_eq!(fraction.exit_code, 0, "{}", fraction.output);
    assert_eq!(
        id(&original.output, "candidate"),
        id(&fraction.output, "candidate")
    );
    assert!(
        fraction
            .output
            .contains("\"entry_basis\":{\"kind\":\"fraction\",\"unit\":\"1\"}")
    );
}

#[test]
fn recipe_revision_and_cure_edit_have_independent_identity_effects() {
    let input = coating();
    let original = cli::execute(&input);
    let mut revision = input.clone();
    let index = revision.iter().position(|value| value == "--slot").unwrap();
    revision[index + 8] = "revision-2".into();
    let revision = cli::execute(&revision);
    assert_eq!(revision.exit_code, 0);
    assert_ne!(
        id(&original.output, "recipe"),
        id(&revision.output, "recipe")
    );
    assert_eq!(id(&original.output, "route"), id(&revision.output, "route"));
    assert_ne!(
        id(&original.output, "candidate"),
        id(&revision.output, "candidate")
    );
    let mut cure = input;
    let index = cure.iter().position(|value| value == "--cure").unwrap();
    cure[index + 3] = "333.15".into();
    let cure = cli::execute(&cure);
    assert_eq!(cure.exit_code, 0);
    assert_eq!(id(&original.output, "recipe"), id(&cure.output, "recipe"));
    assert_ne!(id(&original.output, "route"), id(&cure.output, "route"));
    assert_ne!(
        id(&original.output, "candidate"),
        id(&cure.output, "candidate")
    );
}

#[test]
fn package_route_preserves_merge_split_and_every_action_in_command_order() {
    let mut input = recipe();
    input.extend(args(&[
        "--package",
        "A",
        "--package",
        "B",
        "--mix",
        "A",
        "60",
        "300",
        "--merge",
        "mixed",
        "2",
        "B",
        "A",
        "--split",
        "mixed",
        "2",
        "control",
        "1/4",
        "sample",
        "3/4",
        "--apply",
        "control",
        "100",
        "--foam",
        "sample",
        "120",
        "101325",
        "--cure",
        "control",
        "3600",
        "298.15",
        "1/2",
        "--post-cure",
        "sample",
        "600",
        "333.15",
        "0",
        "--cut",
        "sample",
        "10",
        "20",
        "2",
    ]));
    let outcome = cli::execute(&input);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert!(
        outcome
            .output
            .contains("\"input_binding\":\"packages\",\"initial_streams\":[\"A\",\"B\"]")
    );
    assert!(
        outcome
            .output
            .contains("\"inputs\":[\"A\",\"B\"],\"output\":\"mixed\"")
    );
    assert!(
        outcome
            .output
            .contains("\"output_mass_fractions\":{\"control\":\"1/4\",\"sample\":\"3/4\"}")
    );
    assert!(
        outcome
            .output
            .contains("\"dimensions_mm\":[\"10\",\"20\",\"2\"]")
    );
    assert!(
        outcome
            .output
            .contains("\"final_streams\":[\"control\",\"sample\"]")
    );
    let mut previous = 0;
    for kind in [
        "mix",
        "merge",
        "split",
        "apply",
        "foam",
        "cure",
        "post-cure",
        "cut",
    ] {
        let current = outcome
            .output
            .find(&format!("\"kind\":\"{kind}\""))
            .unwrap();
        assert!(current > previous);
        previous = current;
    }
}

#[test]
fn cure_profiles_keep_interpolation_and_all_knots_without_sorting() {
    let mut input = recipe();
    input.extend(args(&[
        "--whole-feed",
        "--cure-profile",
        "feed",
        "linear",
        "3",
        "0",
        "298.15",
        "1/2",
        "60",
        "323.15",
        "2/5",
        "600",
        "333.15",
        "3/10",
        "--post-cure-profile",
        "feed",
        "previous",
        "2",
        "0",
        "333.15",
        "0",
        "120",
        "298.15",
        "0",
    ]));
    let outcome = cli::execute(&input);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert!(
        outcome
            .output
            .contains("\"interpolation\":\"linear\",\"duration_s\":\"600\"")
    );
    assert!(
        outcome.output.contains(
            "\"time_s\":\"60\",\"temperature_k\":\"6463/20\",\"relative_humidity\":\"2/5\""
        )
    );
    assert!(
        outcome
            .output
            .contains("\"interpolation\":\"previous\",\"duration_s\":\"120\"")
    );
    let index = input
        .iter()
        .position(|value| value == "--cure-profile")
        .unwrap();
    input[index + 7] = "0".into();
    assert_refused(&input);
}

#[test]
fn whole_feed_and_package_named_feed_are_explicit_distinct_bindings() {
    let mut input = args(&["--basis", "mass"]);
    input.extend(slot("x", "1", "filler", "feed"));
    let mut whole = input.clone();
    whole.extend(args(&["--whole-feed", "--mix", "feed", "60", "300"]));
    let mut package = input;
    package.extend(args(&["--package", "feed", "--mix", "feed", "60", "300"]));
    let whole = cli::execute(&whole);
    let package = cli::execute(&package);
    assert_eq!(whole.exit_code, 0);
    assert_eq!(package.exit_code, 0);
    assert_eq!(id(&whole.output, "recipe"), id(&package.output, "recipe"));
    assert_ne!(id(&whole.output, "route"), id(&package.output, "route"));
    assert_ne!(
        id(&whole.output, "candidate"),
        id(&package.output, "candidate")
    );
}

#[test]
fn missing_basis_binding_slot_or_operation_has_actionable_refusal() {
    for (flag, length) in [("--basis", 2), ("--whole-feed", 1)] {
        let mut input = coating();
        let index = input.iter().position(|value| value == flag).unwrap();
        input.drain(index..index + length);
        let outcome = cli::execute(&input);
        assert_eq!(outcome.exit_code, 2);
        assert!(
            outcome
                .output
                .contains("\"code\":\"FCHEM-ID-MISSING-AXIS\"")
        );
        assert!(outcome.output.contains("\"next_actions\":["));
    }
    assert_refused(&args(&[
        "--basis",
        "mass",
        "--whole-feed",
        "--mix",
        "feed",
        "1",
        "1",
    ]));
    assert_refused(&recipe());
}

#[test]
fn duplicate_singletons_slots_references_and_conflicting_bindings_refuse() {
    for extra in [
        args(&["--basis", "mass"]),
        args(&["--whole-feed"]),
        args(&["--package", "A"]),
        args(&["--reference", "diol"]),
        slot("diol", "1", "polyol", "A"),
        args(&["--gel-fraction", "0.9"]),
        args(&["--help"]),
    ] {
        let mut input = coating();
        input.extend(extra);
        assert_refused(&input);
    }
    let mut input = coating();
    input[1] = "pphp".into();
    input.extend(args(&["--reference", "diol", "--reference", "diol"]));
    assert_refused(&input);
    let mut input = recipe();
    input.extend(args(&[
        "--package",
        "A",
        "--package",
        "A",
        "--mix",
        "A",
        "1",
        "1",
    ]));
    assert_refused(&input);
}

#[test]
fn semantic_errors_fail_closed_without_silently_correcting_commands() {
    for bad in ["NaN", "inf", "1/0", "-1"] {
        let mut input = coating();
        let index = input.iter().position(|value| value == "--slot").unwrap();
        input[index + 2] = bad.into();
        assert_refused(&input);
    }
    for (offset, bad) in [
        (3, "achieved-conversion"),
        (4, ""),
        (9, "abcd"),
        (10, "unknown"),
    ] {
        let mut input = coating();
        let index = input.iter().position(|value| value == "--slot").unwrap();
        input[index + offset] = bad.into();
        assert_refused(&input);
    }
    let mut fractions = coating();
    fractions[1] = "fraction".into();
    assert_refused(&fractions);
    let mut packages = recipe();
    packages.extend(args(&["--package", "A", "--mix", "A", "1", "1"]));
    assert_refused(&packages);
}

#[test]
fn variable_arity_counts_and_duplicate_stream_names_are_bounded() {
    for extra in [
        args(&["--split", "feed", "18446744073709551616"]),
        args(&["--split", "feed", "65"]),
        args(&["--split", "feed", "1", "out", "1"]),
        args(&["--split", "feed", "2", "out", "1/2", "out", "1/2"]),
        args(&["--split", "feed", "2", "left", "1/2"]),
        args(&["--merge", "joined", "2", "feed", "feed"]),
        args(&["--merge", "joined", "0"]),
        args(&["--cure-profile", "feed", "linear", "257"]),
        args(&["--cure-profile", "feed", "guess", "2"]),
        args(&["--cure-profile", "feed", "linear", "2", "0", "300"]),
    ] {
        let mut input = coating();
        input.extend(extra);
        assert_refused(&input);
    }
}

#[test]
fn unicode_quotes_controls_and_line_separators_are_safe_in_every_output() {
    let mut input = coating();
    let index = input.iter().position(|value| value == "--slot").unwrap();
    input[index + 1] = "diol\"\\\n\u{1f}\u{2028}Ω🙂".into();
    input[index + 6] = "supplier\r\t\u{0}".into();
    let outcome = cli::execute(&input);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert!(!outcome.output.contains('\n'));
    assert!(!outcome.output.contains('\r'));
    assert!(!outcome.output.contains('\u{0}'));
    assert!(!outcome.output.contains('\u{1f}'));
    assert!(!outcome.output.contains('\u{2028}'));
    assert!(outcome.output.contains("diol\\\"\\\\\\n\\u001f\\u2028Ω🙂"));
    let refusal = cli::execute(&args(&["--unknown\n\u{0}"]));
    assert_eq!(refusal.exit_code, 2);
    assert!(!refusal.output.contains('\n'));
    assert!(!refusal.output.contains('\u{0}'));
}

#[test]
fn help_and_all_input_envelopes_have_defined_one_line_outcomes() {
    let help = cli::execute(&args(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert!(!help.output.contains('\n'));
    assert!(help.output.contains("\"schema\":\"fchem.design.help.v1\""));
    assert!(
        help.output.contains(
            "--slot NAME AMOUNT ROLE PACKAGE STAGE SUPPLIER GRADE REVISION DOC_BLAKE3 TIER"
        )
    );
    assert!(help.output.contains("Exit 0"));
    assert_refused(&vec!["--help".into(); 4097]);
    assert_refused(&["x".repeat(2049)]);
    let total = cli::execute(&vec!["x".repeat(2048); 129]);
    assert_eq!(total.exit_code, 2);
    assert!(total.output.contains("total argument bytes"));
}

#[test]
fn solids_command_records_declared_loading_and_refuses_partial_inputs() {
    let mut input = coating();
    input.extend(args(&["--nonvolatile", "diol", "1/2"]));
    assert_refused(&input);
    input.extend(args(&[
        "--nonvolatile",
        "triol",
        "0",
        "--nonvolatile",
        "iso",
        "1",
    ]));
    let result = cli::execute(&input);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(result.output.contains(r#""scope":{"kind":"solids"}"#));
    assert!(
        result
            .output
            .contains(r#""total":"85","fractions":{"diol":"7/17","iso":"10/17","triol":"0"}"#)
    );
    assert!(result.output.contains(r#""commanded_solids":{"nonvolatile_mass_fractions":{"diol":"1/2","iso":"1","triol":"0"},"fraction_of_feed":"17/30"}"#));
    input.extend(args(&["--nonvolatile", "iso", "1"]));
    assert_refused(&input);
}

#[test]
fn graph_backed_slots_preserve_constitution_through_candidate_identity() {
    let candidate = |notation: &str| {
        cli::execute(&args(&[
            "--basis",
            "mass",
            "--molecule-slot",
            "liquid",
            "20",
            "solvent",
            "A",
            "mix",
            notation,
            "--whole-feed",
            "--mix",
            "feed",
            "1",
            "1",
        ]))
    };
    let first = candidate("CCO");
    let second = candidate("OCC");
    let isomer = candidate("COC");
    let isotope = candidate("[13CH3]CO");
    for result in [&first, &second, &isomer, &isotope] {
        assert_eq!(result.exit_code, 0, "{}", result.output);
        assert!(
            result
                .output
                .contains(r#""kind":"molecule","id":"fchem:molecule:"#)
        );
        assert_eq!(id(&result.output, "route"), id(&first.output, "route"));
    }
    assert!(first.output.contains(r#""formula":"H6C2O""#));
    assert!(isomer.output.contains(r#""formula":"H6C2O""#));
    assert_eq!(
        id(&first.output, "candidate"),
        id(&second.output, "candidate")
    );
    assert_ne!(
        id(&first.output, "candidate"),
        id(&isomer.output, "candidate")
    );
    assert_ne!(id(&first.output, "recipe"), id(&isotope.output, "recipe"));
    let refused = candidate("c1ccccc1");
    assert_eq!(refused.exit_code, 2);
    assert!(!refused.output.contains("fchem:candidate:"));
}

#[test]
fn pcm_slot_binds_ordered_core_shell_and_fraction_into_design_identity() {
    let mut input = coating();
    let pcm = args(&[
        "--pcm-slot",
        "mpcm",
        "15",
        "pcm-capsule",
        "A",
        "feed",
        "0.80",
        "9/10",
        "molecule",
        "CCCC",
        "grade",
        "supplier",
        "shell",
        "revision-1",
        &"cd".repeat(32),
        "T-QUARANTINE",
    ]);
    input.extend(pcm.clone());
    let record = cli::execute(&input);
    assert_eq!(record.exit_code, 0, "{}", record.output);
    assert!(
        record
            .output
            .contains(r#""kind":"pcm-subassembly","core":{"kind":"molecule""#)
    );
    assert!(
        record
            .output
            .contains(r#""shell":{"kind":"opaque-grade","supplier":"supplier","grade":"shell""#)
    );
    assert!(
        record
            .output
            .contains(r#""core_mass_fraction":{"lo":"4/5","hi":"9/10","unit":"1"}"#)
    );

    let mut swapped = coating();
    swapped.extend_from_slice(&pcm[..8]);
    swapped.extend_from_slice(&pcm[10..]);
    swapped.extend_from_slice(&pcm[8..10]);
    let swapped = cli::execute(&swapped);
    assert_eq!(swapped.exit_code, 0, "{}", swapped.output);
    assert_ne!(id(&record.output, "recipe"), id(&swapped.output, "recipe"));
    assert_eq!(id(&record.output, "route"), id(&swapped.output, "route"));

    for (position, value) in [(6, "2"), (7, "1.01"), (8, "unknown"), (14, "bad-hash")] {
        let mut malformed = pcm.clone();
        malformed[position] = value.into();
        let mut command = coating();
        command.extend(malformed);
        assert_refused(&command);
    }
    input.pop();
    assert_refused(&input);
}
