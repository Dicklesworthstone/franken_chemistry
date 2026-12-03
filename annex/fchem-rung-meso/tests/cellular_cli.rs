//! Actual thermal command dispatch for sourced cellular-model diagnostics.

#[allow(dead_code)]
#[path = "../examples/thermal.rs"]
mod cli;

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn quantity(args: &mut Vec<String>, flag: &str, lo: &str, hi: &str, source: &str) {
    args.extend(words(&[flag, lo, hi, "illustrative", source]));
}

fn command(topology: &str, density: &str, maximum: &str) -> Vec<String> {
    let mut args = words(&[
        "cellular",
        "--topology",
        topology,
        "--max-relative-density",
        maximum,
    ]);
    quantity(&mut args, "--c1", "1", "1", "synthetic bending coefficient");
    quantity(
        &mut args,
        "--relative-density",
        density,
        density,
        "synthetic relative density",
    );
    if topology == "closed" {
        quantity(
            &mut args,
            "--c-face",
            "1",
            "1",
            "synthetic face coefficient",
        );
        quantity(
            &mut args,
            "--edge-solid-fraction",
            "0.8",
            "0.8",
            "synthetic edge fraction",
        );
    }
    args
}

fn bounds(args: &mut [String], flag: &str, lo: &str, hi: &str) {
    let index = args.iter().position(|arg| arg == flag).unwrap();
    args[index + 1] = lo.into();
    args[index + 2] = hi.into();
}

fn success(args: &[String]) -> String {
    let outcome = cli::execute(args);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert!(!outcome.output.contains('\n'));
    assert!(
        outcome
            .output
            .contains(r#""operation":"cellular","authority":"unadmitted""#)
    );
    assert!(
        outcome
            .output
            .contains(r#""model_status":"Estimated","grants":[]"#)
    );
    assert!(
        outcome
            .output
            .contains(r#""admitted":false,"permitted_use":"PriorUse""#)
    );
    outcome.output
}

fn exact(output: &str, name: &str, lo: &str, hi: &str, unit: &str) {
    assert!(
        output.contains(&format!(
            "\"{name}\":{{\"lo\":\"{lo}\",\"hi\":\"{hi}\",\"unit\":\"{unit}\"}}"
        )),
        "missing {name}=[{lo},{hi}] {unit} in {output}"
    );
}

#[test]
fn closed_cell_pd66_reports_exact_factor_sources_and_density_domain() {
    let args = command("closed", "0.05", "0.3");
    let output = success(&args);
    exact(
        &output,
        "relative_modulus_factor",
        "29/2500",
        "29/2500",
        "1",
    );
    exact(&output, "relative_density_domain", "0", "3/10", "1");
    assert!(output.contains(r#""topology":"closed-cell""#));
    assert!(output.contains("C1*phi^2*r^2 + Cface*(1-phi)*r"));
    assert!(output.contains("fraction of solid in cell edges or struts"));
    assert!(output.contains(r#""pneumatic_contribution":false"#));
    assert!(output.contains(r#""scaled_young":{"status":"absent""#));
    for source in [
        "synthetic bending coefficient",
        "synthetic face coefficient",
        "synthetic edge fraction",
        "synthetic relative density",
    ] {
        assert!(output.contains(&format!("\"source\":\"{source}\"")));
    }
    let mut swapped = args;
    bounds(&mut swapped, "--edge-solid-fraction", "0.2", "0.2");
    exact(
        &success(&swapped),
        "relative_modulus_factor",
        "401/10000",
        "401/10000",
        "1",
    );
}

#[test]
fn dense_cards_and_queries_above_the_declared_limit_refuse() {
    let mut uncertain_phi = command("closed", "0.05", "1");
    bounds(&mut uncertain_phi, "--edge-solid-fraction", "0", "1");
    let mut uncertain_coefficient = command("open", "0.05", "1");
    bounds(&mut uncertain_coefficient, "--c1", "0.99", "1.01");
    let mut crossing = command("closed", "0.2", "0.3");
    bounds(&mut crossing, "--relative-density", "0.2", "0.31");
    for args in [
        command("closed", "0.05", "1"),
        uncertain_phi,
        uncertain_coefficient,
        crossing,
        command("open", "1", "0.3"),
    ] {
        let outcome = cli::execute(&args);
        assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
        assert!(outcome.output.contains("FCHEM-RUNG-ENDPOINT"));
        assert!(!outcome.output.contains("relative_modulus_factor"));
    }
}

#[test]
fn open_cells_recover_gas_and_solid_without_closed_cell_parameters() {
    for (density, factor) in [("0", "0"), ("1", "1")] {
        let output = success(&command("open", density, "1"));
        exact(&output, "relative_modulus_factor", factor, factor, "1");
        assert!(output.contains(r#""topology":"open-cell""#));
        assert!(output.contains(r#""c_face":null,"edge_solid_fraction":null"#));
        assert!(output.contains(r#""matrix_young":null"#));
    }
    let mut uncertain = command("open", "0", "1");
    bounds(&mut uncertain, "--relative-density", "0", "0.5");
    exact(
        &success(&uncertain),
        "relative_modulus_factor",
        "0",
        "1/4",
        "1",
    );
}

#[test]
fn explicit_young_channels_keep_measurement_and_illustrative_sources() {
    let mut args = command("closed", "0.05", "0.3");
    let coefficient = args.iter().position(|arg| arg == "--c1").unwrap();
    args[coefficient + 3] = "measurement".into();
    args[coefficient + 4] = "synthetic coefficient record \"A\"\nrevision 2".into();
    quantity(
        &mut args,
        "--matrix-young-storage",
        "1000000",
        "2000000",
        "synthetic Young storage record",
    );
    quantity(
        &mut args,
        "--matrix-young-loss",
        "100000",
        "100000",
        "synthetic Young loss scenario",
    );
    let storage = args
        .iter()
        .position(|arg| arg == "--matrix-young-storage")
        .unwrap();
    args[storage + 3] = "measurement".into();
    let output = success(&args);
    exact(&output, "storage", "11600", "23200", "Pa");
    exact(&output, "loss", "1160", "1160", "Pa");
    assert!(output.contains(r#""mode":"Young""#));
    assert!(output.contains(r#""source":"synthetic coefficient record \"A\"\nrevision 2""#));
    assert!(output.contains(r#""origin":"measurement","source":"synthetic Young storage record""#));
    assert!(output.contains(r#""origin":"illustrative","source":"synthetic Young loss scenario""#));
    assert!(output.contains("same frequency, temperature and state"));
    assert!(output.contains(r#""correspondence_assumption":"#));
}

#[test]
fn both_young_channels_are_required_and_invalid_or_ambiguous_flags_refuse() {
    for provided in ["--matrix-young-storage", "--matrix-young-loss"] {
        let mut args = command("open", "0.1", "0.3");
        quantity(&mut args, provided, "1", "1", "only one Young channel");
        let outcome = cli::execute(&args);
        assert_eq!(outcome.exit_code, 2);
        assert!(outcome.output.contains("FCHEM-ID-MISSING-AXIS"));
    }
    let mut bad_loss = command("open", "0.1", "0.3");
    quantity(&mut bad_loss, "--matrix-young-storage", "1", "1", "storage");
    quantity(
        &mut bad_loss,
        "--matrix-young-loss",
        "-1",
        "0",
        "negative loss",
    );
    assert_eq!(cli::execute(&bad_loss).exit_code, 2);

    let mut closed_flags_on_open = command("open", "0.1", "0.3");
    quantity(
        &mut closed_flags_on_open,
        "--c-face",
        "1",
        "1",
        "ignored face coefficient",
    );
    assert_eq!(cli::execute(&closed_flags_on_open).exit_code, 2);
    let mut unknown = command("open", "0.1", "0.3");
    quantity(
        &mut unknown,
        "--matrix-shear-storage",
        "1",
        "1",
        "not a Young input",
    );
    assert_eq!(cli::execute(&unknown).exit_code, 2);
    let mut invalid_topology = command("open", "0.1", "0.3");
    invalid_topology[2] = "unspecified".into();
    assert_eq!(cli::execute(&invalid_topology).exit_code, 2);
    let mut invalid_number = command("open", "0.1", "0.3");
    bounds(&mut invalid_number, "--relative-density", "NaN", "1");
    assert_eq!(cli::execute(&invalid_number).exit_code, 2);
    let mut invalid_source = command("open", "0.1", "0.3");
    let coefficient = invalid_source.iter().position(|arg| arg == "--c1").unwrap();
    invalid_source[coefficient + 3] = "command".into();
    assert_eq!(cli::execute(&invalid_source).exit_code, 2);
}

#[test]
fn duplicate_and_missing_options_refuse_and_help_exposes_the_complete_grammar() {
    for extra in [
        words(&["--topology", "closed"]),
        words(&["--max-relative-density", "1"]),
        words(&["--c1", "1", "1", "illustrative", "duplicate"]),
        words(&[
            "--relative-density",
            "0.1",
            "0.1",
            "illustrative",
            "duplicate",
        ]),
    ] {
        let mut args = command("open", "0.1", "0.3");
        args.extend(extra);
        let result = cli::execute(&args);
        assert_eq!(result.exit_code, 2);
        assert!(result.output.contains("may occur only once"));
    }
    let mut missing_face = command("closed", "0.05", "0.3");
    let face = missing_face
        .iter()
        .position(|arg| arg == "--c-face")
        .unwrap();
    missing_face.drain(face..face + 5);
    let result = cli::execute(&missing_face);
    assert_eq!(result.exit_code, 2);
    assert!(result.output.contains("FCHEM-ID-MISSING-AXIS"));
    assert!(result.output.contains("--c-face"));
    let help = cli::execute(&words(&["cellular", "--help"]));
    assert_eq!(help.exit_code, 0);
    for flag in [
        "--topology",
        "--edge-solid-fraction",
        "--matrix-young-storage",
        "--matrix-young-loss",
    ] {
        assert!(help.output.contains(flag));
    }
}
