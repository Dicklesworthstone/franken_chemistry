//! The native command's parser, execution and JSON-lines reporting use one path.
#![forbid(unsafe_code)]

use fchem_durability::cli::migrant_ledger as command;

const HYDROLYSIS: &str = include_str!("../examples/inputs/hydrolysis.ledger");
const CLEANER: &str = include_str!("../examples/inputs/cleaner-extraction.ledger");
const BINDING: &str = include_str!("../examples/inputs/reversible-binding.ledger");
const TRANSFERS: &str = include_str!("../examples/inputs/reservoir-transfers.ledger");
const SCISSION: &str = include_str!("../examples/inputs/network-scission.ledger");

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

fn float_interval(line: &str, field: &str) -> (f64, f64) {
    let prefix = format!(r#""{field}":{{"lo":"#);
    let (_, tail) = line.split_once(&prefix).expect("named float interval");
    let (lo, tail) = tail.split_once(",\"hi\":").expect("interval upper bound");
    let (hi, _) = tail.split_once('}').expect("interval end");
    (lo.parse().unwrap(), hi.parse().unwrap())
}

#[test]
fn mapped_cleavage_updates_topology_and_water_without_rewriting_conversion() {
    let outcome = command::execute_document(SCISSION);
    let final_state = final_line(&outcome);
    assert_eq!(outcome.output.lines().count(), 4);
    let quarter = outcome.output.lines().nth(1).unwrap();
    assert!(quarter.contains(r#""initial_bond_mol":"3","lost_bond_mol":"3/4","remaining_bond_mol":"9/4","lost_fraction":"1/4""#));
    assert!(quarter.contains(r#""occupied_bond_probability_a":{"lo":"3/4","hi":"3/4"}"#));
    assert!(quarter.contains(r#""gel_regime":"gel-throughout""#));
    let (lo, hi) = float_interval(quarter, "sol_fraction_initial_precursor_mass_basis");
    assert!(lo <= 1.0 / 27.0 && hi >= 1.0 / 27.0, "{lo}..{hi}");
    assert!(final_state.contains(r#""initial_bond_mol":"3","lost_bond_mol":"3/2","remaining_bond_mol":"3/2","lost_fraction":"1/2""#));
    assert!(final_state.contains(r#""gel_regime":"no-gel""#));
    assert_eq!(
        float_interval(final_state, "sol_fraction_initial_precursor_mass_basis"),
        (1.0, 1.0)
    );
    assert_eq!(
        float_interval(final_state, "strand_mol_initial_precursor_basis"),
        (0.0, 0.0)
    );
    assert_eq!(
        float_interval(final_state, "junction_mol_initial_precursor_basis"),
        (0.0, 0.0)
    );
    assert!(final_state.contains(
        r#""water":{"source":"authoritative inventory view","unit":"mol","total":"3/2""#
    ));
    for line in outcome.output.lines() {
        assert!(line.contains(r#""initial_conversion_a":{"value":"1","kind":"Specification""#));
        assert!(line.contains(r#""initial_precursor_mass_g":"900""#));
        assert!(line.contains("topology on the INITIAL precursor basis"));
    }
}

#[test]
fn unsupported_bond_population_and_inconsistent_initial_mapping_refuse_before_output() {
    for input in [
        SCISSION.replace(
            "bond-population | formed-ab |",
            "bond-population | precursor-internal |",
        ),
        SCISSION.replace(
            "bond-population | formed-ab |",
            "bond-population | pendant |",
        ),
        SCISSION.replace(
            "amount | intact-urethane | network:film | mol | 3",
            "amount | intact-urethane | network:film | mol | 2",
        ),
    ] {
        let outcome = command::execute_document(&input);
        assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
        assert_eq!(outcome.output.lines().count(), 1);
        assert!(!outcome.output.contains(r#""stage":"input""#));
        assert!(!outcome.output.contains(r#""stage":"complete""#));
    }
}

#[test]
fn restoring_intact_groups_does_not_silently_apply_the_deletion_model() {
    let mut input = SCISSION.replace(
        "irreversible | cleavage | this control declares edge deletion only, with no network rebinding",
        "reverse-law | cleavage | declared reverse bookkeeping control | restore groups by the reverse stoichiometry",
    );
    input.push_str("reaction | unsupported-rebinding | declared-urethane-cleavage | 3/4 | cleavage | reverse\n");
    let outcome = command::execute_document(&input);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    assert_eq!(outcome.output.lines().count(), 4);
    let refusal = outcome.output.lines().last().unwrap();
    assert!(refusal.contains(r#""step":3"#));
    assert!(refusal.contains(r#""action_index":3"#));
    assert!(refusal.contains(r#""outcome":"refused""#));
    assert!(!outcome.output.contains(r#""stage":"complete""#));
}

/// A plasticiser is weighed, but a species with a formula is counted in mol. The refusal names the species, the place
/// and both units, for a starting amount and for a transfer.
#[test]
fn an_amount_in_the_other_unit_names_the_species_and_both_units() {
    let ledger = |row: &str, start: &str, wiped: &str| {
        [
            "schema | fchem.migrant-ledger.v1",
            "run | wipe",
            &format!("{row} | supplier sheet"),
            &format!("amount | dinp | surface | {start}"),
            "law | w | illustrative | surface to wipe",
            "irreversible | w | the wipe is thrown away",
            &format!("wipe | s1 | dinp | surface | wipe | {wiped} | free face | w | forward"),
        ]
        .join("\n")
    };
    let molecule = "molecule | dinp | C26H42O4";
    let mass = "mass | dinp | DINP plasticiser";
    for (row, start, wiped) in [
        (molecule, "mol | 0.0048", "mol | 0.0005"),
        (mass, "kg | 0.002", "kg | 0.0002"),
    ] {
        final_line(&command::execute_document(&ledger(row, start, wiped)));
    }
    let in_mol = "dinp is declared with a formula and counted in mol, but an amount at surface is in kg; divide it by the molar mass, or declare dinp as a mass";
    let in_kg = "dinp is declared as a mass and counted in kg, but an amount at surface is in mol";
    for (row, start, wiped, expected) in [
        (molecule, "kg | 0.002", "kg | 0.0002", in_mol),
        (molecule, "mol | 0.0048", "kg | 0.0002", in_mol),
        (mass, "mol | 0.0048", "mol | 0.0005", in_kg),
        (mass, "kg | 0.002", "mol | 0.0005", in_kg),
    ] {
        let outcome = command::execute_document(&ledger(row, start, wiped));
        assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
        assert!(outcome.output.contains(expected), "{}", outcome.output);
    }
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
    let failure = outcome.output.lines().last().unwrap();
    assert!(failure.contains(r#""step":1"#));
    assert!(failure.contains(r#""action_index":1"#));
    assert!(failure.contains(r#""outcome":"refused""#));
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

    // Exact 256 KiB and 8192-byte line boundaries succeed; one byte past each refuses.
    let mut exact = HYDROLYSIS.to_owned();
    if !exact.ends_with('\n') {
        exact.push('\n');
    }
    let chunk = format!("#{}\n", "x".repeat(4000));
    while command::MAX_INPUT_BYTES - exact.len() > chunk.len() {
        exact.push_str(&chunk);
    }
    let rem = command::MAX_INPUT_BYTES - exact.len();
    if rem == 1 {
        exact.push('\n');
    } else if rem >= 2 {
        exact.push('#');
        exact.extend(std::iter::repeat_n('x', rem - 2));
        exact.push('\n');
    }
    assert_eq!(exact.len(), command::MAX_INPUT_BYTES);
    assert_eq!(command::read_document(exact.as_bytes()).unwrap(), exact);
    assert_eq!(command::execute_document(&exact).exit_code, 0);

    let mut over = exact;
    over.push('\n');
    assert_eq!(over.len(), command::MAX_INPUT_BYTES + 1);
    assert!(command::read_document(over.as_bytes()).is_err());
    let over_outcome = command::execute_document(&over);
    assert_eq!(over_outcome.exit_code, 2);
    assert!(over_outcome.output.contains("256 KiB"));

    let ok_line = format!("{HYDROLYSIS}\n#{}", "x".repeat(8191));
    assert_eq!(ok_line.lines().last().unwrap().len(), 8192);
    assert_eq!(command::execute_document(&ok_line).exit_code, 0);
    let bad_line = format!("{HYDROLYSIS}\n#{}", "x".repeat(8192));
    assert_eq!(bad_line.lines().last().unwrap().len(), 8193);
    let bad_line_outcome = command::execute_document(&bad_line);
    assert_eq!(bad_line_outcome.exit_code, 2);
    assert!(bad_line_outcome.output.contains("8192-byte"));

    // Altered, duplicated, reordered, BOM-prefixed, or absent schema headers refuse cleanly.
    for (altered, expected) in [
        (
            HYDROLYSIS.replace("fchem.migrant-ledger.v1", "fchem.migrant-ledger.v2"),
            "first non-comment row must be schema | fchem.migrant-ledger.v1",
        ),
        (
            HYDROLYSIS.replace(
                "schema | fchem.migrant-ledger.v1",
                "schema | fchem.migrant-ledger.v1 | extra",
            ),
            "first non-comment row must be schema | fchem.migrant-ledger.v1",
        ),
        (
            format!("\u{feff}{HYDROLYSIS}"),
            "first non-comment row must be schema | fchem.migrant-ledger.v1",
        ),
        (
            HYDROLYSIS.replace("schema |", "\u{feff}schema |"),
            "first non-comment row must be schema | fchem.migrant-ledger.v1",
        ),
        (
            HYDROLYSIS.replace("schema | fchem.migrant-ledger.v1\n", ""),
            "first non-comment row must be schema | fchem.migrant-ledger.v1",
        ),
        (
            HYDROLYSIS.replace(
                "schema | fchem.migrant-ledger.v1\n",
                "schema | fchem.migrant-ledger.v1\nschema | fchem.migrant-ledger.v1\n",
            ),
            "unknown row kind schema",
        ),
        ("# comment only\n\n".to_owned(), "no schema header"),
    ] {
        let outcome = command::execute_document(&altered);
        assert_eq!(outcome.exit_code, 2, "{altered}");
        assert!(outcome.output.contains(expected), "{}", outcome.output);
    }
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

#[test]
fn the_final_record_says_what_the_declared_reactions_conserve() {
    // Hand worked: ester + water -> acid + alcohol, booked as irreversible.
    let one_way = command::execute_document(HYDROLYSIS);
    let expected = concat!(
        r#""conserved_totals":[{"acid@bulk":"1","alcohol@bulk":"-1"},{"acid@bulk":"1","ester@bulk":"1"},"#,
        r#"{"acid@bulk":"1","water@bulk":"1"}],"complexes":2,"linkage_classes":1,"rank":1,"deficiency":0,"#,
        r#""weakly_reversible":false,"verdict":"no-positive-equilibrium","kinetics_premise":"mass-action""#
    );
    assert!(
        final_line(&one_way).contains(expected),
        "{}",
        one_way.output
    );
    // A declared reverse law, attached and detached: one reversible reaction.
    let reversible = command::execute_document(BINDING);
    let expected = r#""complexes":2,"linkage_classes":1,"rank":1,"deficiency":0,"weakly_reversible":true,"verdict":"one-positive-equilibrium""#;
    assert!(
        final_line(&reversible).contains(expected),
        "{}",
        reversible.output
    );
    let transfers = command::execute_document(TRANSFERS);
    assert!(final_line(&transfers).contains(r#""reaction_structure":null"#));
}

#[test]
fn a_network_over_the_limits_is_reported_without_undoing_the_ledger() {
    let mut input = String::from("schema | fchem.migrant-ledger.v1\nrun | many-isomers\n");
    for i in 0..130 {
        input += &format!("molecule | m{i} | CH4O | isomer {i}\n");
    }
    input += "amount | m0 | bulk | mol | 1\nlaw | l | declared | declared\nirreversible | l | declared\n";
    for i in 0..129 {
        input += &format!(
            "mechanism | s{i} | declared\nterm | s{i} | m{i} | bulk | -1\nterm | s{i} | m{} | bulk | 1\n",
            i + 1
        );
    }
    for i in 0..129 {
        input += &format!("reaction | r{i} | s{i} | 1/2 | l | forward\n");
    }
    let outcome = command::execute_document(&input);
    let expected = r#""reaction_structure":{"refusal":"FCHEM-NUM-OVERFLOW","#;
    assert!(final_line(&outcome).contains(expected));
}
