//! Retained-contact temperature and diffusion phases on a real reaction checkpoint.
//!
//! The process companion independently parses complete JSONL and checks source
//! retention. These tests exercise the same user grammar without nesting Cargo.

use fchem_durability::cli::migrant_film as command;

const LEDGER: &str = include_str!("../examples/inputs/hydrolysis.ledger");
const TRANSPORT: &str = include_str!("../examples/inputs/hydrolysis-film.transport");
const SPECIES: [&str; 4] = ["acid", "alcohol", "ester", "water"];
const STATE: &str = "post-hydrolysis-fixed-film";
const PREMISE: &str =
    "synthetic uniform imposed temperature with fixed mesh, no swelling or advection";

fn document(duration: &str, actions: &str) -> String {
    format!(
        "{}\nhistory\n{actions}\n",
        TRANSPORT.replace("duration | 3600", &format!("duration | {duration}"))
    )
}

fn retained(top: &str, partition: &str) -> String {
    SPECIES.iter().map(|id| {
        let upper = match top {
            "sink" => format!("keep-sink | {id} | top | same physical sink"),
            _ => format!("retain-partition | {id} | top | {partition} | 1/1000000 | illustrative | new sourced interface conditions"),
        };
        format!("keep-sealed | {id} | substrate | retained impermeable backing\n{upper}")
    }).collect::<Vec<_>>().join("\n")
}

fn conditions(temperature: &str, top: &str, partition: &str, source: &str) -> String {
    format!(
        "change-conditions | {temperature} | {source} | {PREMISE}\n{}\nend-conditions",
        retained(top, partition)
    )
}

fn phase(temperature: &str, top: &str, zero: bool, source: &str) -> String {
    let rows = SPECIES.iter().map(|id| {
        let d = if zero { "0" } else { match *id {
            "acid" => "1/2500000000000",
            "alcohol" => "1/250000000000",
            "ester" => "1/25000000000000",
            "water" => "1/125000000000",
            _ => unreachable!(),
        }};
        format!(concat!(
            "phase-diffusion | {id} | fick-mutual | polymer | moles-per-current-volume | {d} | {d} | {d} | 320 | 340 | 0 | 100 | {STATE} | illustrative | independently sourced hot D | constant D over the complete hot domain | explicitly selected hot realization\n",
            "phase-gamma | {id} | 1 | 2 | illustrative | stable hot-domain support"
        ), id = id, d = d, STATE = STATE)
    }).collect::<Vec<_>>().join("\n");
    format!(
        "change-transport | {temperature} | {source} | {PREMISE}\n{rows}\n{}\nend-transport",
        retained(top, "1")
    )
}

fn sinks(text: &str) -> String {
    text.lines()
        .map(|line| {
            if line.starts_with("partition | ") {
                let id = line.split('|').nth(1).unwrap().trim();
                format!("sink | {id} | top | medium | 0 | synthetic absorbing boundary")
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn last(output: &str) -> &str {
    output.lines().last().unwrap()
}
fn record<'a>(output: &'a str, schema: &str) -> &'a str {
    let marker = format!("\"schema\":\"{schema}\"");
    output
        .lines()
        .find(|line| line.contains(&marker))
        .expect("required result record")
}
fn row<'a>(record: &'a str, id: &str) -> &'a str {
    let marker = format!("\"id\":\"{id}\"");
    &record[record.find(&marker).expect("required species")..]
}
fn field<'a>(record: &'a str, name: &str) -> &'a str {
    let marker = format!("\"{name}\":");
    &record[record.find(&marker).expect("required field") + marker.len()..]
}
fn number(record: &str, name: &str) -> f64 {
    field(record, name)
        .split([',', '}', ']'])
        .next()
        .unwrap()
        .parse()
        .unwrap()
}
fn array(record: &str, name: &str) -> Vec<f64> {
    let values = field(record, name)
        .strip_prefix('[')
        .unwrap()
        .split(']')
        .next()
        .unwrap();
    if values.is_empty() {
        vec![]
    } else {
        values.split(',').map(|x| x.parse().unwrap()).collect()
    }
}
fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:e} != {expected:e}"
    );
}
fn accepted(text: &str) -> command::CliOutcome {
    let result = command::execute_documents(LEDGER, text);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(last(&result.output).contains("\"schema\":\"fchem.migrant-film-history.v1\""));
    result
}
fn refused(text: &str, initial_solved: bool) {
    let result = command::execute_documents(LEDGER, text);
    assert_eq!(result.exit_code, 2, "{}", result.output);
    assert!(last(&result.output).contains("\"code\":\"FCHEM-"));
    assert!(
        !result
            .output
            .contains("\"schema\":\"fchem.migrant-film-history.v1\"")
    );
    let initial = result
        .output
        .lines()
        .filter(|line| {
            line.contains("\"schema\":\"fchem.migrant-film.v1\"")
                && line.contains("\"outcome\":\"accepted\"")
        })
        .count();
    assert_eq!(initial, usize::from(initial_solved), "{}", result.output);
}

#[test]
fn partial_refills_preserve_inventory_and_constrain_the_next_hot_phase() {
    let text = include_str!("../examples/inputs/hydrolysis-film-phases.transport");
    let result = accepted(text);
    let current = last(&result.output);
    assert_eq!(current.matches("\"kind\":\"receiver-exchange\"").count(), 3);
    assert_eq!(current.matches("\"material_transferred\":false").count(), 2);
    for expected in [
        "\"elapsed_s\":\"300\"",
        "\"kind\":\"transport-change\",\"time_s\":\"180\"",
        "\"kind\":\"conditions-change\",\"time_s\":\"240\"",
        "\"active_conditions\":{\"temperature_k\":\"340\"",
        "\"species\":\"water\",\"initial_mol\":\"3/10000\",\"introduced_mol\":\"3/5000\",\"expected_mol\":\"9/10000\"",
        "\"retired\":[]",
        "\"colour\":\"Estimated\",\"authority\":\"unadmitted\",\"grants\":[]",
    ] {
        assert!(current.contains(expected), "missing {expected}");
    }
    close(
        number(row(current, "water"), "accounted_mol"),
        0.0009,
        1e-15,
    );

    // The third refill exhausts the exact recurrence. The conservative
    // bound at the final K = 1/2 is 4 / 0.3333333333333, just above 12.
    let hot_limit = |upper: &str| {
        text.replace(
            "| 320 | 340 | 0 | 100 |",
            &format!("| 320 | 340 | 0 | {upper} |"),
        )
    };
    refused(&hot_limit("12"), true);
    accepted(&hot_limit("12.01"));
}

#[test]
fn condition_change_retains_the_evolved_film_bath_and_exact_checkpoint() {
    let text = document(
        "60",
        &conditions("310", "partition", "2", "new measured-declared condition"),
    )
    .replace("| 300 | 300 | 0 | 100 |", "| 290 | 310 | 0 | 100 |");
    let result = accepted(&text);
    let initial = record(&result.output, "fchem.migrant-film.v1");
    let current = last(&result.output);
    for id in SPECIES {
        let before = row(initial, id);
        let after = row(current, id);
        assert!(number(before, "top_mol") > 0.0);
        assert_eq!(
            array(after, "cell_amounts_mol"),
            array(before, "final_cell_amounts_mol")
        );
        assert_eq!(
            array(after, "face_net_transfers_mol"),
            array(before, "face_net_transfers_mol")
        );
        assert_eq!(number(after, "top_mol"), number(before, "top_mol"));
        assert_eq!(
            number(after, "substrate_mol"),
            number(before, "substrate_mol")
        );
        for ledger in [
            "wiped_by_face_mol",
            "retired_by_face_mol",
            "introduced_by_face_mol",
        ] {
            assert_eq!(array(after, ledger), vec![0.0, 0.0]);
        }
    }
    for expected in [
        "\"kind\":\"conditions-change\"",
        "\"previous_temperature_k\":\"300\"",
        "\"temperature_k\":\"310\"",
        "\"previous_transport\":null",
        "\"transport\":null",
        "\"elapsed_s\":\"60\"",
        "\"checkpoint_steps\":2",
        "\"water_species\":\"water\"",
        "\"retired\":[]",
        "\"introduced\":[]",
        "\"unchanged_charge_moles\":\"0\"",
        "\"colour\":\"Estimated\",\"authority\":\"unadmitted\",\"grants\":[]",
    ] {
        assert!(current.contains(expected), "missing {expected}: {current}");
    }
    assert!(initial.contains("\"species\":\"acid\",\"location\":\"wipe\",\"amount\":\"1/20000\""));
}

#[test]
fn independent_diffusion_phases_match_the_integrated_diffusion_time_without_restart() {
    // Absorbing/reflecting faces give one linear generator per species. Scaling
    // every D by four means 60 s + 4*60 s has the same endpoint as 300 s.
    let result = accepted(&sinks(&document(
        "60",
        &format!(
            "{}\nadvance | 60",
            phase("330", "sink", false, "new independent hot diffusion card")
        ),
    )));
    let reference = accepted(&sinks(&document("300", "advance | 0")));
    let current = last(&result.output);
    let expected = last(&reference.output);
    for id in SPECIES {
        let a = row(current, id);
        let b = row(expected, id);
        for (a, b) in array(a, "cell_amounts_mol")
            .into_iter()
            .zip(array(b, "cell_amounts_mol"))
        {
            close(a, b, 2e-11);
        }
        close(number(a, "top_mol"), number(b, "top_mol"), 2e-11);
        assert!(number(a, "amount_balance_relative_error") <= 1e-12);
    }
    assert!(current.contains("\"elapsed_s\":\"120\""));
    assert!(current.contains("\"kind\":\"transport-change\""));
    assert!(current.contains("\"active_conditions\":{\"temperature_k\":\"330\""));
    assert!(current.contains("\"selected_d_m2_s\":\"1/125000000000\""));
    assert!(current.contains("\"all_source_uncertainty_propagated\":false"));
}

#[test]
fn an_independent_zero_diffusion_phase_pauses_the_same_profile_then_resumes_it() {
    let frozen = phase("330", "sink", true, "independent immobilized phase");
    let active = phase(
        "330",
        "sink",
        false,
        "resume independently declared mobile phase",
    );
    let paused = accepted(&sinks(&document(
        "60",
        &format!("{frozen}\nadvance | 20\n{active}\nadvance | 60"),
    )));
    let direct = accepted(&sinks(&document("60", &format!("{active}\nadvance | 60"))));
    for id in SPECIES {
        assert_eq!(
            array(row(last(&paused.output), id), "cell_amounts_mol"),
            array(row(last(&direct.output), id), "cell_amounts_mol")
        );
        assert_eq!(
            number(row(last(&paused.output), id), "top_mol"),
            number(row(last(&direct.output), id), "top_mol")
        );
    }
    assert!(last(&paused.output).contains("\"elapsed_s\":\"140\""));
}

#[test]
fn new_and_retained_temperature_domains_use_the_current_active_card() {
    refused(
        &document(
            "0",
            &conditions("330", "partition", "1", "old D cannot cover hot state"),
        ),
        true,
    );
    let new_phase = phase("330", "partition", false, "new hot transport support");
    accepted(&document(
        "0",
        &format!(
            "{new_phase}\n{}",
            conditions("340", "partition", "1", "retained high end of current card")
        ),
    ));
    refused(
        &document(
            "0",
            &format!(
                "{new_phase}\n{}",
                conditions(
                    "300",
                    "partition",
                    "1",
                    "original cold card cannot leak through"
                )
            ),
        ),
        true,
    );
    refused(
        &document(
            "0",
            &phase("341", "partition", false, "outside new support"),
        ),
        true,
    );
    refused(
        &document("0", &new_phase.replace(STATE, "unrelated-material-state")),
        true,
    );
}

#[test]
fn changed_partition_cannot_hide_water_in_a_previously_charged_receiver() {
    let incoming = SPECIES
        .iter()
        .map(|id| {
            format!(
                "incoming | {id} | {}",
                if *id == "water" { "9/1000" } else { "0" }
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let actions = format!(
        "exchange-receiver | top | 1 | explicit water-bearing charge\n{incoming}\nend-exchange\n{}",
        conditions(
            "300",
            "partition",
            "1/10",
            "retained bath on a new film concentration basis"
        )
    );
    // The admitted old bath contains 90 mol/m3 water. Keeping it while changing
    // K from 1 to 0.1 implies 900 mol/m3 on the film side, outside c <= 100.
    refused(&document("0", &actions), true);
}

#[test]
fn phase_block_syntax_and_completeness_are_transactional() {
    let complete = conditions("300", "partition", "1", "same condition");
    for malformed in [
        complete.replace("end-conditions", ""),
        complete.replace("end-conditions", "end-transport"),
        complete.replace("end-conditions", "keep-sealed | acid | substrate | duplicate\nend-conditions"),
        complete.replace("end-conditions", "change-boundary | top | nested\nend-conditions"),
        complete.replace("end-conditions", "phase-gamma | acid | 1 | 1 | illustrative | forbidden replacement\nend-conditions"),
        complete.replace("end-conditions", "retain-partition | acid | top | 1 | 1 | invented-kind | bad input kind\nend-conditions"),
    ] { refused(&document("1", &malformed), false); }
    let missing = complete
        .lines()
        .filter(|line| !line.contains("| water |"))
        .collect::<Vec<_>>()
        .join("\n");
    refused(&document("0", &missing), true);
    let extra = complete.replace("end-conditions", "keep-sealed | alien | substrate | unknown\nkeep-sealed | alien | top | unknown\nend-conditions");
    refused(&document("0", &extra), true);
    let duplicated_phase = phase("330", "partition", false, "duplicate phase").replace(
        "end-transport",
        "phase-gamma | water | 1 | 1 | illustrative | duplicate\nend-transport",
    );
    refused(&document("1", &duplicated_phase), false);
}

#[test]
fn a_source_only_isotope_species_keeps_its_receiver_origin_and_atomic_inventory() {
    let ledger = LEDGER.replacen(
        "reaction | hydrolyse",
        concat!(
            "molecule | tracer | [13]CH4 | independently supplied neutral isotope tracer\n",
            "amount | tracer | medium | mol | 1/100000\n",
            "reaction | hydrolyse"
        ),
        1,
    );
    let input = TRANSPORT.replace("duration | 3600", "duration | 60")
        + concat!(
            "\nmobile | tracer | uniform | 0 | initially absent from film, supplied only in receiver\n",
            "diffusion | tracer | fick-mutual | polymer | moles-per-current-volume | 1/1000000000000 | 1/1000000000000 | 1/1000000000000 | 300 | 300 | 0 | 100 | illustrative | isotope-tracer D | independent passive neutral tracer\n",
            "gamma | tracer | 1 | 1 | illustrative | stable tracer domain\n",
            "sealed | tracer | substrate | retained backing\n",
            "partition | tracer | top | medium | 1/10000 | 1/100000 | 1 | 1/1000000 | illustrative | independently charged original tracer receiver\n"
        );
    let action = phase("330", "partition", false, "hot source-only species phase").replace(
        "end-transport",
        &format!(concat!(
            "phase-diffusion | tracer | fick-mutual | polymer | moles-per-current-volume | 1/250000000000 | 1/250000000000 | 1/250000000000 | 320 | 340 | 0 | 100 | {} | illustrative | independent hot tracer D | constant hot tracer D | explicit tracer phase\n",
            "phase-gamma | tracer | 1 | 1 | illustrative | positive tracer factor\n",
            "keep-sealed | tracer | substrate | same backing\n",
            "retain-partition | tracer | top | 1 | 1/1000000 | illustrative | same physical tracer receiver\n",
            "end-transport"
        ), STATE),
    );
    let result = command::execute_documents(
        &ledger,
        &format!("{input}\nhistory\n{action}\nadvance | 60\n"),
    );
    assert_eq!(result.exit_code, 0, "{}", result.output);
    let initial = record(&result.output, "fchem.migrant-film.v1");
    let current = last(&result.output);
    assert!(number(row(initial, "tracer"), "bulk_mol") > 0.0);
    assert!(
        number(row(current, "tracer"), "bulk_mol") > number(row(initial, "tracer"), "bulk_mol")
    );
    assert!(current.contains("\"species\":\"tracer\",\"initial_mol\":\"1/100000\",\"introduced_mol\":\"0\",\"expected_mol\":\"1/100000\""));
    assert!(current.contains("\"atom\":\"[13]C\",\"initial_mol\":\"1/100000\",\"introduced_mol\":\"0\",\"expected_mol\":\"1/100000\""));
    assert_eq!(
        array(row(current, "tracer"), "introduced_by_face_mol"),
        vec![0.0, 0.0]
    );
    assert!(number(row(current, "tracer"), "amount_balance_relative_error") <= 1e-12);
}
