//! User-input and refusal controls for the terminal molar transport command.

use fchem_durability::cli::migrant_film as command;

const LEDGER: &str = include_str!("../examples/inputs/hydrolysis.ledger");
const TRANSPORT: &str = include_str!("../examples/inputs/hydrolysis-film.transport");

fn last(output: &str) -> &str {
    output.lines().last().unwrap()
}
fn refused(transport: &str, expected: &str) {
    let result = command::execute_documents(LEDGER, transport);
    assert_eq!(result.exit_code, 2, "{}", result.output);
    let record = last(&result.output);
    assert!(record.contains("\"stage\":\"molar-transport\",\"outcome\":\"refused\""));
    assert!(record.contains(expected), "{record}");
    assert!(!record.contains("\"final_cell_amounts_mol\""));
}

#[test]
fn supplied_hydrolysis_checkpoint_and_used_wipe_remain_visible_in_molar_output() {
    let result = command::execute_documents(LEDGER, TRANSPORT);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    let record = last(&result.output);
    for required in [
        "\"schema\":\"fchem.migrant-film.v1\"",
        "\"outcome\":\"accepted\"",
        "\"checkpoint_steps\":2",
        "\"water_species\":\"water\"",
        "\"basis\":\"moles-per-current-volume\"",
        "\"absolute_tolerance_mol\":",
        "\"final_cell_amounts_mol\":",
        "\"final_cell_concentrations_mol_m3\":",
        "\"face_net_transfers_mol\":",
        "\"numerical_element_balance\":",
        "\"species\":\"acid\",\"location\":\"wipe\",\"amount\":\"1/20000\",\"unit\":\"mol\"",
        "\"all_source_uncertainty_propagated\":false",
        "\"colour\":\"Estimated\"",
        "\"authority\":\"unadmitted\",\"grants\":[]",
        "\"unchanged_charge_moles\":\"0\"",
    ] {
        assert!(record.contains(required), "missing {required}: {record}");
    }
    assert!(
        result
            .output
            .lines()
            .any(|line| line.contains("\"stage\":\"complete\""))
    );
    assert!(result.output.contains("\"reaction_delta\""));
    assert!(record.contains("synthetic water mutual D"));
    assert!(!record.contains("final_mass_kg"));
}

#[test]
fn a_film_in_micrometres_or_a_temperature_in_celsius_is_refused_and_named() {
    let with = |thickness: &str, temperature: &str| {
        let old = "geometry | 1 | 1/10000 | 64 | 300 |";
        assert_eq!(TRANSPORT.matches(old).count(), 1);
        let new = format!("geometry | 1 | {thickness} | 64 | {temperature} |");
        TRANSPORT.replace(old, &new)
    };
    for (thickness, temperature, fix) in [
        ("100", "300", "100 µm is 1/10000 m"),
        ("0.1", "300", "1/10 mm is 1/10000 m"),
        ("0.0101", "300", "101/10000 mm is"),
        ("0.0001", "26.85", "26.85 °C is 300 K"),
        ("0.0001", "-18", "-18 °C is 255.15 K"),
    ] {
        refused(&with(thickness, temperature), fix);
        refused(&with(thickness, temperature), "FCHEM-RUNG-OUT-OF-DOMAIN");
    }
    // A later phase, too.
    for row in ["change-conditions", "change-transport"] {
        let later = format!("{TRANSPORT}\nhistory\n{row} | 57 | hotter | same film\n");
        refused(&later, &format!("{row}: TEMPERATURE_K is 57 K"));
        refused(&later, "57 °C is 330.15 K");
    }
    // The thickest film that is taken. A colder one needs its own diffusion cards.
    let thick = command::execute_documents(LEDGER, &with("0.01", "300"));
    assert_eq!(thick.exit_code, 0, "{}", thick.output);
    refused(&with("0.0001", "150"), "exceeds the diffusion declaration");
}

#[test]
fn a_stale_bulk_amount_or_unaccounted_prior_wipe_refuses() {
    refused(
        &TRANSPORT.replace(
            "mobile | water | uniform | 3/10000",
            "mobile | water | uniform | 1/10000",
        ),
        "bulk amount",
    );
    let missing = TRANSPORT
        .lines()
        .filter(|line| !line.starts_with("retain | acid | wipe"))
        .collect::<Vec<_>>()
        .join("\n");
    refused(&missing, "no transport or explicit retention declaration");
}

#[test]
fn diffusion_kind_and_molar_basis_are_checked_without_implicit_conversion() {
    refused(
        &TRANSPORT.replace("moles-per-current-volume", "mass-per-current-volume"),
        "FCHEM-RUNG-DIFFUSION-KIND",
    );
    refused(
        &TRANSPORT.replace("fick-mutual", "self-tracer"),
        "FCHEM-RUNG-DIFFUSION-KIND",
    );
}

#[test]
fn every_species_requires_both_faces_and_complete_transport_declarations() {
    let missing = TRANSPORT
        .lines()
        .filter(|line| !line.starts_with("sealed | water"))
        .collect::<Vec<_>>()
        .join("\n");
    refused(&missing, "missing substrate face for water");
    refused(
        &(TRANSPORT.to_owned()
            + "\ngamma | missing | 1 | 1 | illustrative | nonexistent species\n"),
        "undeclared mobile species",
    );
    refused(
        &(TRANSPORT.to_owned() + "\nsealed | water | substrate | duplicate face\n"),
        "duplicate face",
    );
}

#[test]
fn physical_domains_and_no_reaction_premise_are_not_defaulted() {
    refused(
        &TRANSPORT.replace("300 | 300 | 0 | 100", "300 | 300 | 0 | 1"),
        "trajectory domain",
    );
    refused(
        &TRANSPORT.replace("gamma | water | 1 | 1", "gamma | water | 0 | 1"),
        "FCHEM-RUNG-SPINODAL-UNREGULARIZED",
    );
    let missing = TRANSPORT
        .lines()
        .filter(|line| !line.starts_with("nonreacting | "))
        .collect::<Vec<_>>()
        .join("\n");
    refused(&missing, "missing nonreacting premise");
}

#[test]
fn unsupported_numerical_budget_and_negative_time_return_no_partial_transport() {
    refused(
        &TRANSPORT.replace("duration | 3600", "duration | -1"),
        "duration must be nonnegative",
    );
    refused(&TRANSPORT.replace("1e-12 | 100000", "1e-12 | 1"), "budget");
}

#[test]
fn source_quotes_and_backslashes_are_preserved_in_the_result() {
    let changed = TRANSPORT.replace(
        "source | synthetic reaction-checkpoint to molar-film control",
        "source | quoted \"card\" with \\ provenance",
    );
    let result = command::execute_documents(LEDGER, &changed);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(
        last(&result.output).contains("\"source\":\"quoted \\\"card\\\" with \\\\ provenance\"")
    );
    assert!(last(&result.output).contains("\"transport_document\":"));
}

#[test]
fn help_input_bounds_and_stdin_selection_are_explicit() {
    let result = command::execute(&["--help".into()]);
    assert_eq!(result.exit_code, 0);
    assert!(result.output.contains("ABSOLUTE_TOLERANCE_MOL"));
    assert!(
        result
            .output
            .contains("no numerical endpoint becomes an exact ledger state")
    );
    assert!(result.output.contains("molecular-weight"));
    let result = command::execute(&[
        "--ledger".into(),
        "-".into(),
        "--transport".into(),
        "-".into(),
    ]);
    assert_eq!(result.exit_code, 2);
    assert!(result.output.contains("at most one stdin"));
    refused(&"x".repeat(262_145), "256 KiB");
}

#[test]
fn a_late_plateau_query_refusal_cannot_start_transport_from_a_partial_checkpoint() {
    let ledger = include_str!("../examples/inputs/network-plateau.ledger").replace(
        "plateau | at-reverse-gel | reverse-gel",
        "plateau | stale-card | quarter-cleaved",
    );
    let result = command::execute_documents(&ledger, TRANSPORT);
    assert_eq!(result.exit_code, 2, "{}", result.output);
    assert!(last(&result.output).contains("belongs after 1 physical steps"));
    assert!(!result.output.contains("\"stage\":\"molar-transport\""));
}

fn species_slice<'a>(record: &'a str, id: &str) -> &'a str {
    let marker = format!("\"id\":\"{id}\"");
    let start = record.find(&marker).expect("species entry");
    &record[start..]
}

fn json_number(slice: &str, key: &str) -> f64 {
    let marker = format!("\"{key}\":");
    let start = slice.find(&marker).expect("numeric field") + marker.len();
    slice[start..]
        .split([',', '}', ']'])
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

#[test]
fn richardson_grid_error_estimate_tracks_the_refined_ester_difference() {
    // Independent 512-cell reference from fc-bd-001-kdqak: ester receiver amount is 5.13344e-5 mol.
    const ESTER_512_MOL: f64 = 5.13344e-5;
    let coarse_doc = TRANSPORT.replace(
        "geometry | 1 | 1/10000 | 64 | 300 |",
        "geometry | 1 | 1/10000 | 16 | 300 |",
    );
    let coarse = command::execute_documents(LEDGER, &coarse_doc);
    assert_eq!(coarse.exit_code, 0, "{}", coarse.output);
    let coarse_record = last(&coarse.output);
    let ester_16 = species_slice(coarse_record, "ester");
    let top_16 = json_number(ester_16, "top_mol");
    let err_16 = json_number(ester_16, "top_error_mol");
    let true_diff_16 = (ESTER_512_MOL - top_16).abs();
    assert!(
        err_16 > 0.0,
        "2N Richardson solve must produce a nonzero ester error estimate: {ester_16}"
    );
    assert!(
        (err_16 - true_diff_16).abs() / true_diff_16 < 0.10,
        "16-cell Richardson estimate {err_16:e} should be within 10% of refined difference {true_diff_16:e}"
    );
    assert!(
        ester_16.contains("\"refined_cells\":32"),
        "missing 2N cell count: {ester_16}"
    );

    let fine = command::execute_documents(LEDGER, TRANSPORT);
    assert_eq!(fine.exit_code, 0, "{}", fine.output);
    let fine_record = last(&fine.output);
    let ester_64 = species_slice(fine_record, "ester");
    let top_64 = json_number(ester_64, "top_mol");
    let err_64 = json_number(ester_64, "top_error_mol");
    let true_diff_64 = (ESTER_512_MOL - top_64).abs();
    assert!(
        err_64 > 0.0,
        "2N Richardson solve must produce a nonzero 64-cell ester error estimate: {ester_64}"
    );
    assert!(
        (err_64 - true_diff_64).abs() / true_diff_64 < 0.10,
        "64-cell Richardson estimate {err_64:e} should be within 10% of refined difference {true_diff_64:e}"
    );
    assert!(
        ester_64.contains("\"refined_cells\":128"),
        "missing 2N cell count: {ester_64}"
    );
}

#[test]
fn coarse_16_cell_ester_run_is_flagged_and_64_cell_example_passes_resolved() {
    let coarse_doc = TRANSPORT.replace(
        "geometry | 1 | 1/10000 | 64 | 300 |",
        "geometry | 1 | 1/10000 | 16 | 300 |",
    );
    let coarse = command::execute_documents(LEDGER, &coarse_doc);
    assert_eq!(coarse.exit_code, 0, "{}", coarse.output);
    let coarse_record = last(&coarse.output);
    assert!(
        coarse_record.contains("\"grid_resolved\":false"),
        "16-cell ester run must be flagged unresolved: {coarse_record}"
    );
    assert!(
        coarse_record.contains("\"grid_warnings\":[\"ester: spatial grid error is "),
        "warning must name ester: {coarse_record}"
    );
    assert!(
        coarse_record.contains("use at least 50 cells (limit 256)"),
        "warning must name recommended cell count 50 and limit 256: {coarse_record}"
    );
    let ester_16 = species_slice(coarse_record, "ester");
    assert!(ester_16.contains("\"resolved\":false"), "{ester_16}");
    assert!(ester_16.contains("\"recommended_cells\":50"), "{ester_16}");
    // Acid, alcohol and water are resolved even on 16 cells.
    for id in ["acid", "alcohol", "water"] {
        let slice = species_slice(coarse_record, id);
        let end = slice.find("\"numerical_audit\":").unwrap();
        assert!(
            slice[..end].contains("\"resolved\":true"),
            "{id} should be resolved at 16 cells: {}",
            &slice[..end]
        );
    }

    let fine = command::execute_documents(LEDGER, TRANSPORT);
    assert_eq!(fine.exit_code, 0, "{}", fine.output);
    let fine_record = last(&fine.output);
    assert!(
        fine_record.contains("\"grid_resolved\":true"),
        "64-cell example must be spatially resolved: {fine_record}"
    );
    assert!(
        fine_record.contains("\"grid_warnings\":[]"),
        "64-cell example must emit no grid warnings: {fine_record}"
    );
    let ester_64 = species_slice(fine_record, "ester");
    let top_64 = json_number(ester_64, "top_mol");
    assert!(
        (top_64 - 5.13344e-5).abs() / 5.13344e-5 < 0.005,
        "64-cell ester top_mol {top_64:e} should be within 0.5% of 5.13344e-5"
    );
    let help = command::execute(&["--help".into()]);
    assert!(
        help.output
            .contains("Richardson spatial grid-error estimate"),
        "help must document the Richardson grid-error estimate"
    );
}

#[test]
fn zero_duration_and_cell_profile_emit_valid_grid_error_records() {
    let zero_t = command::execute_documents(
        LEDGER,
        &TRANSPORT.replace("duration | 3600", "duration | 0"),
    );
    assert_eq!(zero_t.exit_code, 0, "{}", zero_t.output);
    let zero_record = last(&zero_t.output);
    assert!(
        zero_record.contains("\"grid_resolved\":true"),
        "{zero_record}"
    );
    assert!(
        zero_record.contains("\"diffusion_length_cells\":null"),
        "{zero_record}"
    );
    assert!(!zero_record.contains("Infinity") && !zero_record.contains("NaN"));

    let cells_16 = TRANSPORT
        .replace(
            "geometry | 1 | 1/10000 | 64 | 300 |",
            "geometry | 1 | 1/10000 | 16 | 300 |",
        )
        .replace(
            "mobile | ester | uniform | 4/5000 |",
            &format!(
                "mobile | ester | cells | {} |",
                vec!["1/20000"; 16].join(",")
            ),
        );
    let explicit = command::execute_documents(LEDGER, &cells_16);
    assert_eq!(explicit.exit_code, 0, "{}", explicit.output);
    let explicit_record = last(&explicit.output);
    assert!(explicit_record.contains("\"grid_resolved\":false"));
    assert!(json_number(species_slice(explicit_record, "ester"), "top_error_mol") > 3.0e-6);
}
