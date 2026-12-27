//! User-authored wet/rinse/dry continuations and their transactional refusals.
//!
//! The companion migrant_film_history_process.py exercises the built native
//! command, stdin and every emitted JSON record without nesting Cargo in tests.

use fchem_durability::cli::migrant_film as command;

const LEDGER: &str = include_str!("../examples/inputs/hydrolysis.ledger");
const TRANSPORT: &str = include_str!("../examples/inputs/hydrolysis-film.transport");
const SPECIES: [&str; 4] = ["acid", "alcohol", "ester", "water"];

fn initial(duration: &str) -> String {
    TRANSPORT.replace("duration | 3600", &format!("duration | {duration}"))
}

fn document(duration: &str, actions: &str) -> String {
    format!("{}\nhistory\n{actions}\n", initial(duration))
}

fn drying(face: &str, source: &str) -> String {
    let rows = SPECIES
        .iter()
        .map(|id| {
            format!("evaporating | {id} | {face} | 0 | 1/1000000 | 0 | illustrative | dry boundary")
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("change-boundary | {face} | {source}\n{rows}\nend-boundary")
}

fn last(output: &str) -> &str {
    output.lines().last().expect("one JSON record or more")
}

fn count_schema(output: &str, schema: &str) -> usize {
    let key = format!("\"schema\":\"{schema}\"");
    output.lines().filter(|line| line.contains(&key)).count()
}

// Ledger envelopes carry two wall-clock telemetry fields. The source formatter
// places both before payload; preserve every other byte of the exact records.
fn stable_record(record: &str) -> String {
    let mut stable = record.to_owned();
    if !stable.starts_with("{\"schema\":\"fchem.migrant-ledger.result.v1\",") {
        return stable;
    }
    for field in ["ts", "elapsed_ms"] {
        let marker = format!(",\"{field}\":");
        let start = stable.find(&marker).expect("ledger runtime field") + marker.len();
        assert!(start < stable.find(",\"payload\":").expect("ledger payload"));
        let length = stable.as_bytes()[start..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        assert!(
            length > 0,
            "runtime telemetry must be a nonnegative integer"
        );
        assert!(matches!(stable.as_bytes().get(start + length), Some(b',')));
        stable.replace_range(start..start + length, "0");
    }
    stable
}

fn assert_refused(text: &str, expected: &str, initial_was_solved: bool) {
    let result = command::execute_documents(LEDGER, text);
    assert_eq!(result.exit_code, 2, "{}", result.output);
    let refusal = last(&result.output);
    assert!(refusal.contains("\"outcome\":\"refused\""), "{refusal}");
    assert!(refusal.contains("\"code\":\"FCHEM-"), "{refusal}");
    assert!(refusal.contains(expected), "{refusal}");
    assert_eq!(
        count_schema(&result.output, "fchem.migrant-film-history.v1"),
        0,
        "a refused continuation must not publish a final accepted history"
    );
    assert_eq!(
        result
            .output
            .lines()
            .filter(|line| {
                line.contains("\"schema\":\"fchem.migrant-film.v1\"")
                    && line.contains("\"outcome\":\"accepted\"")
            })
            .count(),
        if initial_was_solved { 1 } else { 0 },
        "syntax and resource limits must be checked before the initial solve"
    );
}

#[test]
fn wet_rinse_dry_history_keeps_the_exact_checkpoint_and_orders_its_receipts() {
    let baseline = command::execute_documents(LEDGER, &initial("1"));
    assert_eq!(baseline.exit_code, 0, "{}", baseline.output);
    let actions = format!(
        "replace-receiver | top | 1/2 | half-volume clean rinse\nadvance | 1\n{}\nadvance | 1",
        drying("top", "remove liquid and start drying")
    );
    let result = command::execute_documents(LEDGER, &document("1", &actions));
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert_eq!(count_schema(&result.output, "fchem.migrant-film.v1"), 1);
    assert_eq!(
        count_schema(&result.output, "fchem.migrant-film-history.v1"),
        1
    );
    let original_records: Vec<_> = baseline
        .output
        .lines()
        .rev()
        .skip(1)
        .map(stable_record)
        .collect();
    let continued_records: Vec<_> = result
        .output
        .lines()
        .rev()
        .skip(2)
        .map(stable_record)
        .collect();
    assert_eq!(continued_records, original_records);

    let record = last(&result.output);
    for expected in [
        "\"stage\":\"molar-history\"",
        "\"checkpoint_steps\":2",
        "\"water_species\":\"water\"",
        "\"elapsed_s\":\"3\"",
        "\"authority\":\"unadmitted\",\"grants\":[]",
        "\"all_source_uncertainty_propagated\":false",
        "\"unchanged_charge_moles\":\"0\"",
        "\"species\":\"acid\",\"initial_mol\":\"1/5000\",\"introduced_mol\":\"0\",\"expected_mol\":\"1/5000\"",
        "\"species\":\"water\",\"initial_mol\":\"3/10000\",\"introduced_mol\":\"0\",\"expected_mol\":\"3/10000\"",
        "\"introduced\":[]",
        "\"retired\":[",
        "\"numerical_element_balance\":[",
    ] {
        assert!(record.contains(expected), "missing {expected}: {record}");
    }
    let events = &record[record.find("\"events\":[").unwrap()..];
    let expected = [
        "\"kind\":\"advance\",\"start_time_s\":\"0\",\"duration_s\":\"1\"",
        "\"kind\":\"receiver-replacement\",\"time_s\":\"1\"",
        "\"kind\":\"advance\",\"start_time_s\":\"1\",\"duration_s\":\"1\"",
        "\"kind\":\"boundary-change\",\"time_s\":\"2\"",
        "\"kind\":\"advance\",\"start_time_s\":\"2\",\"duration_s\":\"1\"",
    ];
    let mut remainder = events;
    for event in expected {
        let position = remainder.find(event).expect("chronological event receipt");
        remainder = &remainder[position + event.len()..];
    }
    assert_eq!(events.matches("\"kind\":\"advance\"").count(), 3);
}

#[test]
fn newly_supplied_receiver_water_is_declared_exactly_and_counted_separately() {
    let rows = SPECIES
        .iter()
        .map(|id| {
            let amount = if *id == "water" { "1/100000" } else { "0" };
            format!("partition | {id} | top | medium | 1/10000 | {amount} | 1 | 1/1000000 | illustrative | separately supplied liquid")
        })
        .collect::<Vec<_>>()
        .join("\n");
    let text = document(
        "0",
        &format!("change-boundary | top | new wet carrier\n{rows}\nend-boundary\nadvance | 0"),
    );
    let result = command::execute_documents(LEDGER, &text);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    let record = last(&result.output);
    assert!(record.contains("\"species\":\"water\",\"initial_mol\":\"3/10000\",\"introduced_mol\":\"1/100000\",\"expected_mol\":\"31/100000\""));
    assert!(record.contains("\"introduced\":[{\"species\":\"water\",\"face\":\"top\",\"location\":\"medium\",\"amount_mol\":\"1/100000\",\"source\":\"separately supplied liquid\",\"event_index\":1}]"));
    assert!(record.contains("\"atom\":\"H\",\"initial_mol\":\"9/1000\",\"introduced_mol\":\"1/50000\",\"expected_mol\":\"451/50000\""));
    assert!(record.contains("\"atom\":\"O\",\"initial_mol\":\"1/400\",\"introduced_mol\":\"1/100000\",\"expected_mol\":\"251/100000\""));
}

#[test]
fn malformed_history_blocks_refuse_before_any_initial_transport_work() {
    for (actions, expected) in [
        ("", "history must contain at least one complete action"),
        (
            "change-boundary | top | unclosed\nsealed | water | top | sealed",
            "missing end-boundary",
        ),
        (
            "change-boundary | top | outer\nchange-boundary | top | nested\nend-boundary",
            "expected a sealed, sink, partition or evaporating face row",
        ),
        (
            "change-boundary | top | duplicate\nsealed | water | top | first\nsealed | water | top | second\nend-boundary",
            "same species twice",
        ),
        (
            "change-boundary | top | contradiction\nsealed | water | substrate | wrong face\nend-boundary",
            "only its declared face",
        ),
        ("end-boundary", "unexpected history row"),
        ("advance | -1", "duration must be nonnegative"),
        ("history", "unexpected history row"),
        ("replace-receiver | side | 1/2 | wrong face", "history face"),
        (
            "advance | 0\ncontrol | 1 | 1 | 1e-9 | 1e-7 | 1e-14 | 1e-12 | 100000",
            "unexpected history row",
        ),
    ] {
        assert_refused(&document("1", actions), expected, false);
    }
}

#[test]
fn complete_maps_and_one_physical_receiver_are_required_for_boundary_changes() {
    assert_refused(
        &document(
            "0",
            "change-boundary | top | incomplete\nsealed | water | top | source\nend-boundary",
        ),
        "exactly one boundary for every existing species",
        true,
    );
    let rows = SPECIES
        .iter()
        .map(|id| format!("sink | {id} | substrate | medium | 0 | duplicate physical receiver"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_refused(
        &document(
            "0",
            &format!("change-boundary | substrate | impossible receiver\n{rows}\nend-boundary"),
        ),
        "same named receiver cannot be two independent face compartments",
        true,
    );
    for fraction in ["-1/10", "11/10"] {
        assert_refused(
            &document(
                "0",
                &format!("replace-receiver | top | {fraction} | invalid fraction"),
            ),
            "fraction in [0,1]",
            true,
        );
    }
}

#[test]
fn chronological_state_controls_whether_a_receiver_can_be_replaced() {
    let text = document(
        "0",
        &format!(
            "{}\nreplace-receiver | top | 1/2 | cannot rinse a vapour collector",
            drying("top", "dry first")
        ),
    );
    assert_refused(&text, "history action 2 refused", true);
    assert_refused(&text, "finite non-vapour contact reservoir", true);
}

#[test]
fn all_segments_share_the_original_attempt_budget() {
    let text =
        document("1/100000000", "advance | 1/100000000").replace("1e-12 | 100000", "1e-12 | 4");
    assert_refused(&text, "history action 1 refused", true);
    assert_refused(&text, "budget", true);
}

#[test]
fn action_count_and_document_bounds_include_zero_duration_history_actions() {
    let accepted = command::execute_documents(LEDGER, &document("0", &"advance | 0\n".repeat(127)));
    assert_eq!(accepted.exit_code, 0, "{}", accepted.output);
    assert_eq!(
        last(&accepted.output)
            .matches("\"kind\":\"advance\"")
            .count(),
        128
    );
    assert_refused(
        &document("0", &"advance | 0\n".repeat(128)),
        "at most 128 actions",
        false,
    );
    assert_refused(
        &document("0", &format!("# {}\nadvance | 0", "x".repeat(8193))),
        "line/count bound",
        false,
    );
    assert_refused(
        &document("0", &("# line\n".repeat(4096) + "advance | 0")),
        "line/count bound",
        false,
    );
}

#[test]
fn source_escaping_is_preserved_in_history_receipts() {
    let source = "rinse \"batch\" \\ tank Ω";
    let result = command::execute_documents(
        LEDGER,
        &document("0", &format!("replace-receiver | top | 1/2 | {source}")),
    );
    assert_eq!(result.exit_code, 0, "{}", result.output);
    let record = last(&result.output);
    assert!(record.contains("\"source\":\"rinse \\\"batch\\\" \\\\ tank Ω\""));
}

#[test]
fn control_characters_in_provenance_refuse_and_are_escaped_in_the_input_receipt() {
    for (source, escaped) in [
        ("tab\tinside", "tab\\tinside"),
        ("bell\u{7}inside", "bell\\u0007inside"),
    ] {
        let text = document("0", &format!("replace-receiver | top | 1/2 | {source}"));
        assert_refused(&text, "non-control source or identity text", true);
        let result = command::execute_documents(LEDGER, &text);
        let record = last(&result.output);
        assert!(record.contains("\"transport_document\":"));
        assert!(record.contains(escaped));
        assert!(!record.contains('\t'));
        assert!(!record.contains('\u{7}'));
    }
}

#[test]
fn the_no_tail_document_keeps_its_original_single_transport_record() {
    let result = command::execute_documents(LEDGER, &initial("0"));
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert_eq!(count_schema(&result.output, "fchem.migrant-film.v1"), 1);
    assert_eq!(
        count_schema(&result.output, "fchem.migrant-film-history.v1"),
        0
    );
    assert!(last(&result.output).contains("\"duration_s\":\"0\""));
    assert!(
        last(&result.output)
            .contains("\"species\":\"acid\",\"location\":\"wipe\",\"amount\":\"1/20000\"")
    );
}

#[test]
fn a_history_cannot_repair_a_stale_binding_to_the_exact_checkpoint() {
    let text = document("0", "advance | 0").replace(
        "mobile | water | uniform | 3/10000",
        "mobile | water | uniform | 1/10000",
    );
    assert_refused(&text, "bulk amount", false);
}

#[test]
fn history_reports_grid_audit_warnings_and_active_diffusivity_for_table_consumers() {
    // 1. Shipped 16-cell history fixture: initial ester is unresolved AND two continuing
    // advances have no 2N Richardson check. Both warnings must surface on the final record.
    let history_fixture = include_str!("../examples/inputs/hydrolysis-film-history.transport");
    let coarse = command::execute_documents(LEDGER, history_fixture);
    assert_eq!(coarse.exit_code, 0, "{}", coarse.output);
    let coarse_record = last(&coarse.output);
    assert!(
        coarse_record.contains("\"grid_resolved\":false"),
        "{coarse_record}"
    );
    assert!(
        coarse_record.contains("\"grid_warnings\":[\"initial segment: ester: spatial grid error is "),
        "{coarse_record}"
    );
    assert!(
        coarse_record.contains("use at least 50 cells (limit 256)"),
        "{coarse_record}"
    );
    assert!(
        coarse_record.contains(
            "2 history advances had no 2N Richardson spatial grid-error check; full-history grid convergence is not established"
        ),
        "{coarse_record}"
    );
    assert!(
        coarse_record.contains("\"id\":\"acid\",\"selected_d_m2_s\":\"1/10000000000000\""),
        "{coarse_record}"
    );
    assert!(
        coarse_record.contains("\"id\":\"ester\",\"selected_d_m2_s\":\"1/100000000000000\""),
        "{coarse_record}"
    );

    // 2. Coarse 16-cell initial segment followed only by zero-duration advance: must still
    // surface the initial ester warning without fabricating an unchecked continuation warning.
    let coarse_zero_tail = document("3600", "advance | 0").replace(
        "geometry | 1 | 1/10000 | 64 | 300 |",
        "geometry | 1 | 1/10000 | 16 | 300 |",
    );
    let coarse_zero = command::execute_documents(LEDGER, &coarse_zero_tail);
    assert_eq!(coarse_zero.exit_code, 0, "{}", coarse_zero.output);
    let coarse_zero_record = last(&coarse_zero.output);
    assert!(
        coarse_zero_record.contains("\"grid_resolved\":false"),
        "{coarse_zero_record}"
    );
    assert!(
        coarse_zero_record
            .contains("\"grid_warnings\":[\"initial segment: ester: spatial grid error is "),
        "{coarse_zero_record}"
    );
    assert!(
        !coarse_zero_record.contains("had no 2N Richardson"),
        "{coarse_zero_record}"
    );

    // 3. Zero initial duration + positive continuing advance cannot bypass grid flagging even
    // though the preceding molar-transport record reports grid_resolved:true.
    let zero_initial = command::execute_documents(LEDGER, &document("0", "advance | 1"));
    assert_eq!(zero_initial.exit_code, 0, "{}", zero_initial.output);
    let zero_initial_record = last(&zero_initial.output);
    assert!(
        zero_initial_record.contains("\"grid_resolved\":false"),
        "{zero_initial_record}"
    );
    assert!(
        zero_initial_record.contains(
            "\"grid_warnings\":[\"1 history advance had no 2N Richardson spatial grid-error check; full-history grid convergence is not established\"]"
        ),
        "{zero_initial_record}"
    );

    // 4. Honest positive control: 64-cell resolved initial solve with only zero-duration tail.
    let resolved_zero = command::execute_documents(LEDGER, &document("3600", "advance | 0"));
    assert_eq!(resolved_zero.exit_code, 0, "{}", resolved_zero.output);
    let resolved_record = last(&resolved_zero.output);
    assert!(
        resolved_record.contains("\"grid_resolved\":true"),
        "{resolved_record}"
    );
    assert!(
        resolved_record.contains("\"grid_warnings\":[]"),
        "{resolved_record}"
    );

    // 5. Phase-change fixture: species rows carry the active hot-phase selected_d_m2_s and
    // surface both the 16-cell initial warnings and the 4 unchecked continuing advances.
    let phases_fixture = include_str!("../examples/inputs/hydrolysis-film-phases.transport");
    let phased = command::execute_documents(LEDGER, phases_fixture);
    assert_eq!(phased.exit_code, 0, "{}", phased.output);
    let phased_record = last(&phased.output);
    assert!(
        phased_record.contains("\"grid_resolved\":false"),
        "{phased_record}"
    );
    assert!(
        phased_record.contains(
            "4 history advances had no 2N Richardson spatial grid-error check; full-history grid convergence is not established"
        ),
        "{phased_record}"
    );
    assert!(
        phased_record.contains("\"id\":\"water\",\"selected_d_m2_s\":\"1/125000000000\""),
        "{phased_record}"
    );
    assert!(
        phased_record.contains("\"id\":\"ester\",\"selected_d_m2_s\":\"1/25000000000000\""),
        "{phased_record}"
    );
}
