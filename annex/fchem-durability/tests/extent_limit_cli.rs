//! User-visible chronological availability queries use the existing ledger runner.
//! A query reports algebraic inventory capacity and never books a reaction.

#[allow(dead_code)]
#[path = "../examples/migrant_ledger.rs"]
mod command;

const HYDROLYSIS: &str = include_str!("../examples/inputs/hydrolysis.ledger");
const NETWORK_SCISSION: &str = include_str!("../examples/inputs/network-scission.ledger");

fn declarations() -> &'static str {
    HYDROLYSIS.split_once("reaction | hydrolyse").unwrap().0
}

fn row<'a>(output: &'a str, stage: &str) -> &'a str {
    let marker = format!("\"stage\":\"{stage}\"");
    output.lines().find(|line| line.contains(&marker)).unwrap()
}

fn query_rows(output: &str) -> Vec<&str> {
    output
        .lines()
        .filter(|line| line.contains("\"stage\":\"extent-limit\""))
        .collect()
}

fn assert_refusal(input: &str, reason: &str) {
    let outcome = command::execute_document(input);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    assert!(outcome.output.contains("\"outcome\":\"refused\""));
    assert!(outcome.output.contains(reason), "{}", outcome.output);
    assert!(!outcome.output.contains("\"stage\":\"complete\""));
}

#[test]
fn queries_report_chronological_water_availability_without_counting_as_steps() {
    let input = HYDROLYSIS
        .replacen(
            "reaction | hydrolyse",
            "extent-limit | before | ester-hydrolysis\nreaction | hydrolyse",
            1,
        )
        .replacen(
            "wipe | acid-wipe",
            "extent-limit | after-reaction | ester-hydrolysis\nwipe | acid-wipe",
            1,
        )
        + "extent-limit | after-wipe | ester-hydrolysis\n";
    let outcome = command::execute_document(&input);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    let queries = query_rows(&outcome.output);
    assert_eq!(queries.len(), 3);
    for (record, query, index, steps, maximum) in [
        (queries[0], "before", 1, 0, "1/2000"),
        (queries[1], "after-reaction", 3, 1, "3/10000"),
        (queries[2], "after-wipe", 5, 2, "3/10000"),
    ] {
        assert!(record.contains(&format!("\"query\":\"{query}\"")));
        assert!(record.contains(&format!("\"action_index\":{index}")));
        assert!(record.contains(&format!("\"after_steps\":{steps}")));
        assert!(record.contains(&format!("\"maximum_mol\":\"{maximum}\"")));
        assert!(record.contains("\"limiting\":[{\"species\":\"water\",\"location\":\"bulk\"}]"));
        assert!(record.contains("\"coefficient_basis\":\"as authored\""));
        assert!(record.contains("\"direction\":\"forward\""));
        assert!(record.contains("\"applied\":false"));
        assert!(record.contains("\"colour\":\"Estimated\""));
        assert!(record.contains("\"authority\":\"unadmitted\""));
        assert!(record.contains("\"grants\":[]"));
    }
    let complete = row(&outcome.output, "complete");
    assert!(complete.contains("\"steps\":2,\"actions\":5"));
    assert!(complete.contains("\"species_balance_closed\":true"));
    assert!(complete.contains("\"element_and_charge_closed\":true"));
}

#[test]
fn extent_queries_preserve_coupled_network_topology_and_physical_step_numbers() {
    let baseline = command::execute_document(NETWORK_SCISSION);
    let input = NETWORK_SCISSION
        .replacen(
            "reaction | first-quarter-cleaved",
            "extent-limit | before-cleavage | declared-urethane-cleavage\nreaction | first-quarter-cleaved",
            1,
        )
        .replacen(
            "reaction | reverse-gel-boundary",
            "extent-limit | after-first-cleavage | declared-urethane-cleavage\nreaction | reverse-gel-boundary",
            1,
        )
        + "extent-limit | after-second-cleavage | declared-urethane-cleavage\n";
    let queried = command::execute_document(&input);
    assert_eq!(baseline.exit_code, 0, "{}", baseline.output);
    assert_eq!(queried.exit_code, 0, "{}", queried.output);

    let queries = query_rows(&queried.output);
    assert_eq!(queries.len(), 3);
    // Both reactants start at 3 mol; each booked cleavage consumes 3/4 mol.
    for (record, index, steps, maximum) in [
        (queries[0], 1, 0, "3"),
        (queries[1], 3, 1, "9/4"),
        (queries[2], 5, 2, "3/2"),
    ] {
        assert!(record.contains(&format!("\"action_index\":{index}")));
        assert!(record.contains(&format!("\"after_steps\":{steps}")));
        assert!(record.contains(&format!("\"maximum_mol\":\"{maximum}\"")));
        assert!(record.contains(
            "\"limiting\":[{\"species\":\"intact-urethane\",\"location\":\"network:film\"},{\"species\":\"water\",\"location\":\"bulk\"}]"
        ));
        assert!(record.contains("\"applied\":false"));
    }

    let complete = row(&queried.output, "complete");
    assert!(complete.contains("\"steps\":2,\"actions\":5"));
    let final_state = complete.split_once("\"state\":").unwrap().1;
    let baseline_state = row(&baseline.output, "complete")
        .split_once("\"state\":")
        .unwrap()
        .1;
    assert_eq!(final_state, baseline_state);
    assert!(final_state.contains("\"network_topology\":{\"model\":"));
    assert!(final_state.contains("\"remaining_bond_mol\":\"3/2\",\"lost_fraction\":\"1/2\""));
    assert!(final_state.contains(
        "\"cleavage_contributions\":[{\"step\":1,\"transition_id\":\"first-quarter-cleaved\""
    ));
    assert!(final_state.contains("\"step\":2,\"transition_id\":\"reverse-gel-boundary\""));
}

#[test]
fn a_query_only_history_preserves_the_exact_final_state_and_empty_ledger() {
    let baseline = command::execute_document(declarations());
    let query = command::execute_document(&format!(
        "{}extent-limit | available | ester-hydrolysis\n",
        declarations()
    ));
    assert_eq!(baseline.exit_code, 0, "{}", baseline.output);
    assert_eq!(query.exit_code, 0, "{}", query.output);
    assert!(row(&query.output, "complete").contains("\"steps\":0,\"actions\":1"));
    assert!(!query.output.contains("\"stage\":\"transition\""));
    let baseline_state = row(&baseline.output, "complete")
        .split_once("\"state\":")
        .unwrap()
        .1;
    let queried_state = row(&query.output, "complete")
        .split_once("\"state\":")
        .unwrap()
        .1;
    assert_eq!(queried_state, baseline_state);
}

#[test]
fn the_input_coefficient_scale_is_retained_in_the_public_query() {
    let input = declarations()
        .replace("| bulk | -1\n", "| bulk | -7/3\n")
        .replace("| bulk | 1\n", "| bulk | 7/3\n")
        + "extent-limit | scaled | ester-hydrolysis\n";
    let outcome = command::execute_document(&input);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert!(row(&outcome.output, "extent-limit").contains("\"maximum_mol\":\"3/14000\""));
}

#[test]
fn zero_inventory_is_reported_and_does_not_execute_a_zero_extent_transition() {
    let input = declarations().replace("amount | water | bulk | mol | 1/2000\n", "")
        + "extent-limit | dry | ester-hydrolysis\n";
    let outcome = command::execute_document(&input);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    let query = row(&outcome.output, "extent-limit");
    assert!(query.contains("\"maximum_mol\":\"0\""));
    assert!(query.contains("\"limiting\":[{\"species\":\"water\",\"location\":\"bulk\"}]"));
    assert!(row(&outcome.output, "complete").contains("\"steps\":0,\"actions\":1"));
}

#[test]
fn a_positive_limit_does_not_authorize_a_reverse_transition() {
    let input = format!(
        "{}amount | acid | bulk | mol | 1/1000\namount | alcohol | bulk | mol | 1/1000\nextent-limit | forward-available | ester-hydrolysis\nreaction | forbidden-reverse | ester-hydrolysis | 1/5000 | hydrolysis | reverse\n",
        declarations()
    );
    let outcome = command::execute_document(&input);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    assert_eq!(query_rows(&outcome.output).len(), 1);
    let failure = row(&outcome.output, "refusal");
    assert!(failure.contains("an irreversible transition has no reverse law"));
    assert!(failure.contains("\"step\":1,\"action_index\":2"));
    assert!(row(&outcome.output, "extent-limit").contains("\"maximum_mol\":\"1/2000\""));
    assert!(!outcome.output.contains("\"stage\":\"transition\""));
    assert!(!outcome.output.contains("\"stage\":\"complete\""));
}

#[test]
fn unknown_mechanisms_malformed_queries_and_late_declarations_refuse() {
    assert_refusal(
        &format!("{}extent-limit | typo | missing\n", declarations()),
        "unknown mechanism missing",
    );
    assert_refusal(
        &format!("{}extent-limit | no-mechanism\n", declarations()),
        "requires 3 fields",
    );
    assert_refusal(
        &format!(
            "{}extent-limit | valid | ester-hydrolysis\namount | water | surface | mol | 1\n",
            declarations()
        ),
        "all declarations must precede",
    );
}

#[test]
fn queries_share_the_existing_bounded_action_budget() {
    let mut input = declarations().to_owned();
    for index in 0..512 {
        input.push_str(&format!(
            "extent-limit | query-{index} | ester-hydrolysis\n"
        ));
    }
    let accepted = command::execute_document(&input);
    assert_eq!(accepted.exit_code, 0, "{}", accepted.output);
    assert_eq!(query_rows(&accepted.output).len(), 512);
    assert!(row(&accepted.output, "complete").contains("\"steps\":0,\"actions\":512"));
    input.push_str("extent-limit | one-too-many | ester-hydrolysis\n");
    assert_refusal(&input, "512-action limit");
}

#[test]
fn original_transition_only_input_keeps_its_transition_count_and_balances() {
    let outcome = command::execute_document(HYDROLYSIS);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert!(query_rows(&outcome.output).is_empty());
    assert_eq!(
        outcome
            .output
            .lines()
            .filter(|line| line.contains("\"stage\":\"transition\""))
            .count(),
        2
    );
    assert!(row(&outcome.output, "complete").contains("\"steps\":2,\"actions\":2"));
    assert!(row(&outcome.output, "complete").contains("\"species_balance_closed\":true"));
}

#[test]
fn query_help_is_explicit_about_units_scope_and_no_mutation() {
    let outcome = command::execute(&["--help".into()]);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert!(
        outcome
            .output
            .contains("extent-limit | QUERY_ID | MECHANISM_ID")
    );
    assert!(outcome.output.contains("original coefficient scale"));
    assert!(outcome.output.contains("applies nothing"));
    assert!(
        outcome
            .output
            .contains("Omitted legal species/location entries mean declared zero")
    );
}

#[test]
fn an_unrepresentable_query_reports_its_action_without_inventing_a_physical_step() {
    let denominator = i128::MAX.to_string();
    let input = declarations()
        .replace("| bulk | -1\n", &format!("| bulk | -1/{denominator}\n"))
        .replace("| bulk | 1\n", &format!("| bulk | 1/{denominator}\n"))
        .replace(
            "amount | ester | bulk | mol | 1/1000\n",
            "amount | ester | bulk | mol | 2\n",
        )
        .replace(
            "amount | water | bulk | mol | 1/2000\n",
            "amount | water | bulk | mol | 2\n",
        )
        + "extent-limit | unrepresentable | ester-hydrolysis\n";
    let outcome = command::execute_document(&input);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    let failure = row(&outcome.output, "refusal");
    assert!(failure.contains("FCHEM-NUM-OVERFLOW"));
    assert!(failure.contains("\"step\":null,\"action_index\":1"));
    assert!(failure.contains(
        "\"inputs\":{\"run\":\"declared-hydrolysis-control\",\"record_stage\":\"input\",\"document_field\":\"payload.document\"}"
    ));
    assert!(row(&outcome.output, "input").contains("\"outcome\":\"accepted\""));
    assert!(!outcome.output.contains("\"stage\":\"complete\""));
}
