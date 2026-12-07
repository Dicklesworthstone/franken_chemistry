//! The native command's parser, execution and JSON-lines reporting use one path.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/migrant_ledger.rs"]
mod command;

const HYDROLYSIS: &str = include_str!("../examples/inputs/hydrolysis.ledger");
const CLEANER: &str = include_str!("../examples/inputs/cleaner-extraction.ledger");
const BINDING: &str = include_str!("../examples/inputs/reversible-binding.ledger");
const TRANSFERS: &str = include_str!("../examples/inputs/reservoir-transfers.ledger");

fn final_line(outcome: &command::CliOutcome) -> &str {
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    outcome
        .output
        .lines()
        .last()
        .expect("one or more JSON lines")
}

#[test]
fn hydrolysis_updates_single_water_inventory_and_keeps_wiped_acid() {
    let outcome = command::execute_document(HYDROLYSIS);
    let final_state = final_line(&outcome);
    assert_eq!(outcome.output.lines().count(), 4);
    for expected in [
        r#""species":"ester","location":"bulk","amount":{"value":"1/1250","unit":"mol"}"#,
        r#""species":"water","location":"bulk","amount":{"value":"3/10000","unit":"mol"}"#,
        r#""species":"acid","location":"bulk","amount":{"value":"3/20000","unit":"mol"}"#,
        r#""species":"acid","location":"wipe","amount":{"value":"1/20000","unit":"mol"}"#,
        r#""species":"alcohol","location":"bulk","amount":{"value":"1/5000","unit":"mol"}"#,
        r#""water":{"source":"authoritative inventory view","unit":"mol","total":"3/10000""#,
        r#""species_balance_closed":true,"element_and_charge_closed":true"#,
    ] {
        assert!(
            final_state.contains(expected),
            "missing {expected}: {final_state}"
        );
    }
    for line in outcome.output.lines() {
        assert!(line.starts_with('{') && line.ends_with('}'));
        assert!(line.contains(r#""colour":"Estimated","authority":"unadmitted","grants":[]"#));
    }
}

#[test]
fn cleaner_drying_retains_extracted_sol_and_persistent_residue() {
    let outcome = command::execute_document(CLEANER);
    let final_state = final_line(&outcome);
    assert_eq!(outcome.output.lines().count(), 6);
    assert!(
        final_state.contains(
            r#""species":"sol","location":"bulk","amount":{"value":"1/1250","unit":"kg"}"#
        )
    );
    assert!(final_state.contains(
        r#""species":"sol","location":"medium","amount":{"value":"1/5000","unit":"kg"}"#
    ));
    assert!(final_state.contains(
        r#""species":"ethanol","location":"vapour","amount":{"value":"1/500","unit":"mol"}"#
    ));
    assert!(!final_state.contains(r#""species":"ethanol","location":"bulk","amount":"#));
    assert!(final_state.contains(r#""species":"ethanol","location":"bulk","initial":{"value":"0","unit":"mol"},"current":{"value":"0","unit":"mol"}"#));
    assert!(final_state.contains(r#""residue":[{"kind":"extraction-voids""#));
    assert!(final_state.contains(r#""water":null"#));
}

#[test]
fn declared_reverse_binding_restores_free_and_network_amounts() {
    let outcome = command::execute_document(BINDING);
    let final_state = final_line(&outcome);
    assert!(final_state.contains(
        r#""species":"alcohol","location":"bulk","amount":{"value":"1/1000","unit":"mol"}"#
    ));
    assert!(final_state.contains(r#""species":"isocyanate-site","location":"network:film","amount":{"value":"1/1000","unit":"mol"}"#));
    assert!(
        !final_state.contains(r#""species":"bound-adduct","location":"network:film","amount":"#)
    );
    assert!(final_state.contains(r#""species":"bound-adduct","location":"network:film","initial":{"value":"0","unit":"mol"},"current":{"value":"0","unit":"mol"}"#));
    assert!(
        outcome
            .output
            .contains(r#""kind":"binding","amount":{"value":"-1/5000","unit":"mol"}"#)
    );
}

#[test]
fn all_six_reservoirs_retain_transferred_water_with_one_total() {
    let outcome = command::execute_document(TRANSFERS);
    let final_state = final_line(&outcome);
    assert_eq!(outcome.output.lines().count(), 9);
    for (location, amount) in [
        ("bulk", "1/10"),
        ("surface", "1/10"),
        ("wipe", "1/20"),
        ("counterface", "1/20"),
        ("medium", "13/20"),
        ("vapour", "1/20"),
    ] {
        let expected = format!(
            r#""species":"water","location":"{location}","amount":{{"value":"{amount}","unit":"mol"}}"#
        );
        assert!(
            final_state.contains(&expected),
            "missing {expected}: {final_state}"
        );
    }
    assert!(
        final_state.contains(
            r#""water":{"source":"authoritative inventory view","unit":"mol","total":"1""#
        )
    );
}

#[test]
fn missing_reverse_law_and_malformed_amount_are_typed_refusals() {
    let no_reverse = HYDROLYSIS.replace(
        "irreversible | hydrolysis | no reverse esterification booked in this control\n",
        "",
    );
    let outcome = command::execute_document(&no_reverse);
    assert_eq!(outcome.exit_code, 2);
    assert!(outcome.output.contains("FCHEM-DUR-TRANSITION-UNDECLARED"));
    assert!(
        outcome
            .output
            .contains("requires a reverse-law or irreversible row")
    );

    let malformed = HYDROLYSIS.replace("1/5000 | hydrolysis", "1/0 | hydrolysis");
    let outcome = command::execute_document(&malformed);
    assert_eq!(outcome.exit_code, 2);
    assert!(outcome.output.contains("denominator"));
}

#[test]
fn overconsumption_stops_at_failed_step_without_a_success_summary() {
    let input = HYDROLYSIS.replace("1/5000 | hydrolysis", "1/100 | hydrolysis");
    let outcome = command::execute_document(&input);
    assert_eq!(outcome.exit_code, 2);
    assert_eq!(outcome.output.lines().count(), 2);
    assert!(
        outcome
            .output
            .lines()
            .last()
            .unwrap()
            .contains(r#""step":1,"outcome":"refused""#)
    );
    assert!(!outcome.output.contains(r#""stage":"complete""#));
}

#[test]
fn mass_only_reactants_and_unknown_declarations_do_not_run() {
    let input = HYDROLYSIS
        .replace(
            "molecule | ester | C4H8O2 | illustrative ethyl acetate molecular inventory",
            "mass | ester | unresolved ester bin | illustrative mass only",
        )
        .replace(
            "amount | ester | bulk | mol | 1/1000",
            "amount | ester | bulk | kg | 1/1000",
        );
    let outcome = command::execute_document(&input);
    assert_eq!(outcome.exit_code, 2);
    assert!(outcome.output.contains("FCHEM-DUR-TRANSITION-UNDECLARED"));

    let duplicate = HYDROLYSIS.replace("run | declared-hydrolysis-control", "run | a\nrun | b");
    let outcome = command::execute_document(&duplicate);
    assert_eq!(outcome.exit_code, 2);
    assert!(outcome.output.contains("duplicate run"));
}

#[test]
fn bounded_reader_and_parser_reject_oversized_or_non_utf8_documents() {
    let too_large = vec![b'x'; command::MAX_INPUT_BYTES + 1];
    assert!(command::read_document(too_large.as_slice()).is_err());
    assert!(command::read_document(&b"\xff"[..]).is_err());
    let too_many_lines = "# comment\n".repeat(4097);
    let outcome = command::execute_document(&too_many_lines);
    assert_eq!(outcome.exit_code, 2);
    assert!(outcome.output.contains("4096-line"));
    assert_eq!(
        command::read_document(HYDROLYSIS.as_bytes()).unwrap(),
        HYDROLYSIS
    );
}

#[test]
fn strings_are_escaped_and_input_order_is_retained() {
    let input = HYDROLYSIS.replace(
        "run | declared-hydrolysis-control",
        "run | quoted \"run\" \\ unicode λ",
    );
    let outcome = command::execute_document(&input);
    let final_state = final_line(&outcome);
    assert!(final_state.contains(r#""run":"quoted \"run\" \\ unicode λ""#));
    let reaction = outcome.output.find(r#""id":"hydrolyse""#).unwrap();
    let wipe = outcome.output.find(r#""id":"acid-wipe""#).unwrap();
    assert!(reaction < wipe);
}

#[test]
fn help_and_missing_arguments_do_not_select_a_fixture_implicitly() {
    let outcome = command::execute(&["--help".into()]);
    assert_eq!(outcome.exit_code, 0);
    assert!(outcome.output.contains("fchem.migrant-ledger.help.v1"));
    let outcome = command::execute(&[]);
    assert_eq!(outcome.exit_code, 2);
    assert!(outcome.output.contains("expected --input"));
}
