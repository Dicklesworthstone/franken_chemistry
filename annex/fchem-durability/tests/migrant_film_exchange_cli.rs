//! Authored partial-refill documents preserve retained bath material and exact new charges.

use fchem_durability::cli::migrant_film as command;

const LEDGER: &str = include_str!("../examples/inputs/hydrolysis.ledger");
const TRANSPORT: &str = include_str!("../examples/inputs/hydrolysis-film.transport");
const REFILL: &str = include_str!("../examples/inputs/hydrolysis-film-refill.transport");
const SPECIES: [&str; 4] = ["acid", "alcohol", "ester", "water"];

fn document(duration: &str, actions: &str) -> String {
    format!(
        "{}\nhistory\n{actions}\n",
        TRANSPORT.replace("duration | 3600", &format!("duration | {duration}"))
    )
}

fn exchange(fraction: &str, water: &str, source: &str) -> String {
    let rows = SPECIES
        .iter()
        .map(|id| {
            let amount = if *id == "water" { water } else { "0" };
            format!("incoming | {id} | {amount}")
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("exchange-receiver | top | {fraction} | {source}\n{rows}\nend-exchange")
}

fn last(output: &str) -> &str {
    output.lines().last().unwrap()
}

fn record<'a>(output: &'a str, schema: &str) -> &'a str {
    let marker = format!("\"schema\":\"{schema}\"");
    output
        .lines()
        .find(|line| line.contains(&marker))
        .expect("required record schema")
}

fn row<'a>(record: &'a str, id: &str) -> &'a str {
    let marker = format!("\"id\":\"{id}\"");
    &record[record.find(&marker).expect("required mobile species")..]
}

// These helpers read known numeric fields from the fixed test records. The
// native process runner independently parses every complete JSONL object.
fn after_field<'a>(record: &'a str, field: &str) -> &'a str {
    let marker = format!("\"{field}\":");
    let start = record.find(&marker).expect("required numeric field") + marker.len();
    &record[start..]
}

fn number(record: &str, field: &str) -> f64 {
    after_field(record, field)
        .split([',', '}', ']'])
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

fn array(record: &str, field: &str) -> Vec<f64> {
    let text = after_field(record, field);
    let values = text.strip_prefix('[').unwrap().split(']').next().unwrap();
    if values.is_empty() {
        vec![]
    } else {
        values
            .split(',')
            .map(|value| value.parse().unwrap())
            .collect()
    }
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-15,
        "{actual:e} != {expected:e}"
    );
}

fn assert_refused(text: &str, reason: &str, initial_solved: bool) -> command::CliOutcome {
    let outcome = command::execute_documents(LEDGER, text);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    let refusal = last(&outcome.output);
    assert!(refusal.contains("\"outcome\":\"refused\""), "{refusal}");
    assert!(refusal.contains("\"code\":\"FCHEM-"), "{refusal}");
    assert!(refusal.contains(reason), "{refusal}");
    assert!(
        !outcome
            .output
            .contains("\"schema\":\"fchem.migrant-film-history.v1\""),
        "a failed action must not publish a completed-history record"
    );
    let initial_records = outcome
        .output
        .lines()
        .filter(|line| {
            line.contains("\"schema\":\"fchem.migrant-film.v1\"")
                && line.contains("\"outcome\":\"accepted\"")
        })
        .count();
    assert_eq!(initial_records, if initial_solved { 1 } else { 0 });
    outcome
}

#[test]
fn partial_refill_retains_the_actual_evolved_bath_and_books_only_the_new_incoming_charge() {
    let actions = exchange(
        "1/2",
        "1/100000",
        "explicit half-volume water-bearing refill",
    );
    let outcome = command::execute_documents(LEDGER, &document("1", &actions));
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    let initial = record(&outcome.output, "fchem.migrant-film.v1");
    let final_record = record(&outcome.output, "fchem.migrant-film-history.v1");
    let event_start = final_record.find("\"kind\":\"receiver-exchange\"").unwrap();
    let event = &final_record[event_start..];
    assert!(event.contains("\"time_s\":\"1\",\"face\":\"top\",\"fraction\":\"1/2\""));
    assert!(event.contains("\"incoming_by_species_mol\":{\"acid\":\"0\",\"alcohol\":\"0\",\"ester\":\"0\",\"water\":\"1/100000\"}"));
    for id in SPECIES {
        let old = row(initial, id);
        let new = row(final_record, id);
        let previous_bath = number(old, "top_mol");
        assert!(
            previous_bath > 0.0,
            "initial wet segment must populate the {id} bath"
        );
        let incoming = if id == "water" { 0.00001 } else { 0.0 };
        close(number(new, "top_mol"), previous_bath / 2.0 + incoming);
        close(number(event, id), previous_bath / 2.0);
        close(array(new, "wiped_by_face_mol")[1], previous_bath / 2.0);
        close(array(new, "introduced_by_face_mol")[1], incoming);
        assert_eq!(
            array(new, "cell_amounts_mol"),
            array(old, "final_cell_amounts_mol")
        );
        assert_eq!(
            array(new, "face_net_transfers_mol"),
            array(old, "face_net_transfers_mol")
        );
    }
    assert!(final_record.contains("\"introduced\":[{\"species\":\"water\",\"face\":\"top\",\"location\":\"medium\",\"amount_mol\":\"1/100000\",\"source\":\"explicit half-volume water-bearing refill\",\"event_index\":1}]"));
    assert!(final_record.contains("\"retired\":[]"));
    assert!(final_record.contains("\"elapsed_s\":\"1\""));
    assert!(final_record.contains("\"checkpoint_steps\":2"));
    assert!(final_record.contains("\"water_species\":\"water\""));
    assert!(final_record.contains("\"authority\":\"unadmitted\",\"grants\":[]"));
    assert!(initial.contains("\"species\":\"acid\",\"location\":\"wipe\",\"amount\":\"1/20000\""));
}

#[test]
fn repeated_refills_accumulate_exact_water_and_element_totals_without_rescaling_the_charge() {
    let actions = format!(
        "{}\n{}",
        exchange("1/2", "1/100000", "first refill"),
        exchange("1/4", "1/200000", "second refill")
    );
    let outcome = command::execute_documents(LEDGER, &document("0", &actions));
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    let final_record = last(&outcome.output);
    close(number(row(final_record, "water"), "top_mol"), 1.0 / 80000.0);
    close(
        array(row(final_record, "water"), "wiped_by_face_mol")[1],
        1.0 / 400000.0,
    );
    assert!(final_record.contains("\"species\":\"water\",\"initial_mol\":\"3/10000\",\"introduced_mol\":\"3/200000\",\"expected_mol\":\"63/200000\""));
    assert!(final_record.contains("\"atom\":\"H\",\"initial_mol\":\"9/1000\",\"introduced_mol\":\"3/100000\",\"expected_mol\":\"903/100000\""));
    assert!(final_record.contains("\"atom\":\"O\",\"initial_mol\":\"1/400\",\"introduced_mol\":\"3/200000\",\"expected_mol\":\"503/200000\""));
    assert!(
        final_record
            .contains("\"amount_mol\":\"1/100000\",\"source\":\"first refill\",\"event_index\":1")
    );
    assert!(
        final_record
            .contains("\"amount_mol\":\"1/200000\",\"source\":\"second refill\",\"event_index\":2")
    );
    assert_eq!(
        final_record
            .matches("\"kind\":\"receiver-exchange\"")
            .count(),
        2
    );
    assert!(final_record.contains("\"elapsed_s\":\"0\""));
}

#[test]
fn complete_supplied_refill_and_drying_fixture_preserves_its_order_and_original_acid_wipe() {
    let outcome = command::execute_documents(LEDGER, REFILL);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    let initial = record(&outcome.output, "fchem.migrant-film.v1");
    let final_record = last(&outcome.output);
    assert!(initial.contains("\"species\":\"acid\",\"location\":\"wipe\",\"amount\":\"1/20000\""));
    assert!(final_record.contains("\"elapsed_s\":\"12600\""));
    assert!(final_record.contains("\"species\":\"water\",\"initial_mol\":\"3/10000\",\"introduced_mol\":\"1/100000\",\"expected_mol\":\"31/100000\""));
    let events = after_field(final_record, "events");
    let expected = [
        "\"kind\":\"advance\",\"start_time_s\":\"0\",\"duration_s\":\"3600\"",
        "\"kind\":\"receiver-exchange\",\"time_s\":\"3600\"",
        "\"kind\":\"advance\",\"start_time_s\":\"3600\",\"duration_s\":\"1800\"",
        "\"kind\":\"boundary-change\",\"time_s\":\"5400\"",
        "\"kind\":\"advance\",\"start_time_s\":\"5400\",\"duration_s\":\"7200\"",
    ];
    let mut remaining = events;
    for marker in expected {
        let start = remaining
            .find(marker)
            .expect("ordered physical event receipt");
        remaining = &remaining[start + marker.len()..];
    }
    for id in SPECIES {
        assert!(final_record.contains(&format!(
            "\"species\":\"{id}\",\"face\":\"top\",\"location\":\"medium\",\"amount_mol\":"
        )));
    }
    assert!(number(row(final_record, "water"), "top_mol") > 0.0);
    assert!(number(row(final_record, "alcohol"), "top_mol") > 0.0);
    close(number(row(final_record, "acid"), "top_mol"), 0.0);
    close(number(row(final_record, "ester"), "top_mol"), 0.0);
    assert!(final_record.contains("\"unchanged_charge_moles\":\"0\""));
}

#[test]
fn malformed_exchange_blocks_are_refused_before_initial_transport() {
    for (actions, reason) in [
        (
            "exchange-receiver | top | 1/2 | missing end\nincoming | water | 0",
            "missing end-exchange",
        ),
        (
            "exchange-receiver | top | 1/2 | outer\nexchange-receiver | top | 1/2 | inner\nend-exchange",
            "accepts only incoming rows or end-exchange",
        ),
        (
            "exchange-receiver | top | 1/2 | outer\nchange-boundary | top | nested\nend-exchange",
            "accepts only incoming rows or end-exchange",
        ),
        (
            "exchange-receiver | top | 1/2 | duplicate\nincoming | water | 0\nincoming | water | 0\nend-exchange",
            "same incoming species twice",
        ),
        (
            "exchange-receiver | top | 1/2 | wrong terminator\nend-boundary",
            "accepts only incoming rows or end-exchange",
        ),
        (
            "exchange-receiver | top | 1/2 | missing amount\nincoming | water\nend-exchange",
            "requires 3 nonempty fields",
        ),
        (
            "exchange-receiver | top | 1/2 | negative\nincoming | water | -1/100000\nend-exchange",
            "incoming molecular amounts must be nonnegative",
        ),
        ("incoming | water | 0", "unexpected history row"),
        ("end-exchange", "unexpected history row"),
    ] {
        assert_refused(&document("1", actions), reason, false);
    }
}

#[test]
fn complete_composition_fraction_and_mixed_domain_are_checked_transactionally() {
    let incomplete = "exchange-receiver | top | 1/2 | missing species\nincoming | water | 1/100000\nend-exchange";
    assert_refused(
        &document("0", incomplete),
        "exactly one incoming amount for every existing species",
        true,
    );
    let unknown = exchange("1/2", "0", "unknown species")
        .replace("end-exchange", "incoming | nonexistent | 0\nend-exchange");
    assert_refused(
        &document("0", &unknown),
        "exactly one incoming amount for every existing species",
        true,
    );
    for fraction in ["-1/2", "3/2"] {
        assert_refused(
            &document("0", &exchange(fraction, "0", "invalid fraction")),
            "fraction in [0,1]",
            true,
        );
    }
    assert_refused(
        &document("0", &exchange("0", "1/100000", "no displaced volume")),
        "zero-fraction receiver exchange cannot introduce new moles",
        true,
    );
    let excessive = format!(
        "{}\n{}",
        exchange("1/2", "9/1000", "first supported mixture"),
        exchange("1/2", "6/1000", "combined mixture exceeds support")
    );
    let outcome = assert_refused(
        &document("0", &excessive),
        "combined retained and incoming receiver moles",
        true,
    );
    assert!(last(&outcome.output).contains("history action 2 refused"));
    // Only the earlier initial segment is published; its empty original bath
    // is neither overwritten with the first refill nor mislabelled as a final state.
    let initial = record(&outcome.output, "fchem.migrant-film.v1");
    close(number(row(initial, "water"), "top_mol"), 0.0);
}

#[test]
fn exchange_provenance_round_trips_quotes_and_unicode_but_refuses_control_characters() {
    let source = "refill \"batch\" \\ tank Ω";
    let outcome =
        command::execute_documents(LEDGER, &document("0", &exchange("1/2", "1/100000", source)));
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert!(last(&outcome.output).contains("\"source\":\"refill \\\"batch\\\" \\\\ tank Ω\""));
    for (source, escaped) in [
        ("tab\tinside", "tab\\tinside"),
        ("bell\u{7}inside", "bell\\u0007inside"),
    ] {
        let outcome = assert_refused(
            &document("0", &exchange("1/2", "1/100000", source)),
            "non-control source or identity text",
            true,
        );
        assert!(last(&outcome.output).contains(escaped));
        assert!(!last(&outcome.output).contains('\t'));
        assert!(!last(&outcome.output).contains('\u{7}'));
    }
}

#[test]
fn exchange_cannot_reset_solver_attempts_and_atomic_blocks_each_consume_one_event() {
    let text = document(
        "1/100000000",
        &format!(
            "{}\nadvance | 1/100000000",
            exchange("1/2", "1/100000", "refill after work spent")
        ),
    )
    .replace("1e-12 | 100000", "1e-12 | 4");
    let outcome = assert_refused(&text, "budget", true);
    assert!(last(&outcome.output).contains("history action 2 refused"));

    let block = exchange("0", "0", "bounded zero exchange") + "\n";
    let accepted = command::execute_documents(LEDGER, &document("0", &block.repeat(127)));
    assert_eq!(accepted.exit_code, 0, "{}", accepted.output);
    assert_eq!(
        last(&accepted.output)
            .matches("\"kind\":\"receiver-exchange\"")
            .count(),
        127
    );
    assert_refused(
        &document("0", &block.repeat(128)),
        "at most 128 actions",
        false,
    );
}

#[test]
fn exact_whole_bath_limit_accepts_equality_and_refuses_same_float_overshoot() {
    // Existing water domain: V = 1/10000 m^3, K = 1, c_max = 100 mol/m^3 -> 1/100 mol bath cap.
    let over_full = "0.0100000000000000001";
    let over_half = "0.0050000000000000001";
    assert_eq!(
        over_full.parse::<f64>().unwrap().to_bits(),
        0.01_f64.to_bits()
    );
    assert_eq!(
        over_half.parse::<f64>().unwrap().to_bits(),
        0.005_f64.to_bits()
    );
    let at_cap = exchange("1/2", "1/100", "exact whole-bath limit");
    let accepted = command::execute_documents(LEDGER, &document("0", &at_cap));
    assert_eq!(accepted.exit_code, 0, "{}", accepted.output);
    let single = record(&accepted.output, "fchem.migrant-film-history.v1");
    close(number(row(single, "water"), "top_mol"), 0.01);
    assert!(single.contains("\"species\":\"water\",\"initial_mol\":\"3/10000\",\"introduced_mol\":\"1/100\",\"expected_mol\":\"103/10000\""));
    let refused_single = assert_refused(
        &document("0", &exchange("1/2", over_full, "same-float overshoot")),
        "combined retained and incoming",
        true,
    );
    assert!(last(&refused_single.output).contains("history action 1 refused"));
    let pair_at_cap = format!(
        "{at_cap}\n{}",
        exchange("1/2", "1/200", "retained plus refill at cap")
    );
    let accepted_pair = command::execute_documents(LEDGER, &document("0", &pair_at_cap));
    assert_eq!(accepted_pair.exit_code, 0, "{}", accepted_pair.output);
    let pair = record(&accepted_pair.output, "fchem.migrant-film-history.v1");
    close(number(row(pair, "water"), "top_mol"), 0.01);
    assert!(pair.contains("\"species\":\"water\",\"initial_mol\":\"3/10000\",\"introduced_mol\":\"3/200\",\"expected_mol\":\"153/10000\""));
    let pair_over = format!(
        "{at_cap}\n{}",
        exchange("1/2", over_half, "retained plus same-float overshoot")
    );
    let refused_pair = assert_refused(
        &document("0", &pair_over),
        "combined retained and incoming",
        true,
    );
    assert!(last(&refused_pair.output).contains("history action 2 refused"));
}
