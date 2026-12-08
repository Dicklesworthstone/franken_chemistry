//! User-input and refusal controls for the terminal molar transport command.

#[allow(dead_code)]
#[path = "../examples/migrant_film.rs"]
mod command;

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
