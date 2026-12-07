#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/film_history.rs"]
mod history_cli;

use fchem_rung_meso::film_migration::FilmEvent;

fn append(arguments: &mut Vec<String>, values: &[&str]) {
    arguments.extend(values.iter().map(|value| (*value).to_owned()));
}

fn base() -> Vec<String> {
    let mut arguments = Vec::new();
    append(
        &mut arguments,
        &[
            "--film-mass-kg",
            "1",
            "--chemical-sol-mass-kg",
            "0.05",
            "0.05",
            "--inventory-source",
            "synthetic history inventory",
            "--diffusion-semantics",
            "fick-mutual",
            "polymer",
            "mass-per-current-volume",
            "--area-m2",
            "1",
            "--thickness-m",
            "1",
            "--cells",
            "8",
            "--temperature-k",
            "300",
            "--state",
            "dry",
            "--geometry-source",
            "synthetic unit-volume film",
            "--fixed-domain",
            "1",
            "1",
            "1",
            "0",
            "fixed nonswelling fixture",
            "--time-s",
            "10",
            "--time-control",
            "0.01",
            "0.1",
            "1e-10",
            "1e-5",
            "1e-12",
            "1e-12",
            "100000",
        ],
    );
    arguments
}

fn support(arguments: &mut Vec<String>, mass: &str) {
    append(
        arguments,
        &[
            "--bin-support",
            "migrant",
            "290",
            "310",
            "0",
            "1000",
            "dry",
            "synthetic constant-D region",
            "--bin-assumption",
            "migrant",
            "one named nonreacting species",
            "no reaction touches this bin",
            "--select",
            "migrant",
            mass,
            "0.1",
            "explicit synthetic mass and D realization",
            "--stable-gamma",
            "migrant",
            "1",
            "1",
            "illustrative",
            "synthetic stable thermodynamics",
        ],
    );
}

fn outgoing() -> Vec<String> {
    let mut arguments = base();
    append(
        &mut arguments,
        &[
            "--bin",
            "migrant",
            "chemical-sol",
            "0.05",
            "0.05",
            "0.1",
            "0.1",
            "illustrative",
            "synthetic mutual D",
        ],
    );
    support(&mut arguments, "0.05");
    append(
        &mut arguments,
        &[
            "--sealed",
            "migrant",
            "substrate",
            "sealed backing",
            "--reservoir",
            "migrant",
            "top",
            "counterface",
            "1",
            "0",
            "2",
            "0.3",
            "synthetic finite receiver",
        ],
    );
    arguments
}

fn replace(arguments: &mut [String], flag: &str, offset: usize, value: &str) {
    let index = arguments.iter().position(|v| v == flag).expect("flag");
    arguments[index + offset] = value.to_owned();
}

fn remove(arguments: &mut Vec<String>, flag: &str, values: usize) {
    let index = arguments.iter().position(|v| v == flag).expect("flag");
    arguments.drain(index..index + values + 1);
}

fn success(arguments: &[String]) -> String {
    let outcome = history_cli::execute(arguments);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert_eq!(outcome.output.lines().count(), 1);
    assert!(
        outcome
            .output
            .contains(r#""schema":"fchem.film-history.v1""#)
    );
    assert!(
        outcome
            .output
            .contains(r#""initial":{"schema":"fchem.film-migration.v1""#)
    );
    assert!(outcome.output.contains(r#""admitted":false"#));
    assert!(outcome.output.contains(r#""grants":[]"#));
    outcome.output
}

fn refused(arguments: &[String]) -> String {
    let outcome = history_cli::execute(arguments);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    assert_eq!(outcome.output.lines().count(), 1);
    assert!(outcome.output.contains(r#""schema":"fchem.refusal.v1""#));
    assert!(outcome.output.contains(r#""next_actions":["#));
    outcome.output
}

#[test]
fn partial_receiver_replacement_preserves_the_profile_and_drives_further_migration() {
    let mut arguments = outgoing();
    append(
        &mut arguments,
        &[
            "--history",
            "--replace-receiver",
            "top",
            "0.5",
            "synthetic wipe \"receipt\" \\ provenance",
            "--advance",
            "10",
        ],
    );
    let (history, _) = history_cli::prepare(&arguments).unwrap();
    assert_eq!(history.elapsed_s().to_string(), "20");
    assert_eq!(history.events().len(), 3);
    let FilmEvent::Advance(first) = &history.events()[0] else {
        panic!("initial advance receipt")
    };
    let FilmEvent::ReceiverReplacement(replaced) = &history.events()[1] else {
        panic!("replacement receipt")
    };
    let FilmEvent::Advance(second) = &history.events()[2] else {
        panic!("continued advance receipt")
    };
    let before = &first.species()[0];
    let after = &second.species()[0];
    assert_eq!(first.start_time_s().to_string(), "0");
    assert_eq!(replaced.time_s().to_string(), "10");
    assert_eq!(second.start_time_s().to_string(), "10");
    assert_eq!(replaced.fraction().to_string(), "1/2");
    assert!(
        (replaced.removed_by_species_kg()["migrant"] - before.top_mass_kg() / 2.0).abs() < 1e-14
    );
    for (old, next) in before
        .final_cell_masses_kg()
        .iter()
        .zip(after.initial_cell_masses_kg())
    {
        assert!((old - next).abs() < 1e-14);
    }
    assert!((before.final_cell_masses_kg()[0] - before.final_cell_masses_kg()[7]).abs() > 1e-5);
    let row = &history.species()[0];
    assert!(
        row.cell_masses_kg().iter().sum::<f64>()
            < before.final_cell_masses_kg().iter().sum::<f64>()
    );
    assert_eq!(row.wiped_by_face_kg()[0], 0.0);
    assert!(row.wiped_by_face_kg()[1] > 0.0);
    assert!((row.wiped_mass_kg() - replaced.removed_by_species_kg()["migrant"]).abs() < 1e-14);
    assert!((row.accounted_mass_kg() - 0.05).abs() < 1e-13);
    assert!(row.mass_balance_relative_error() <= 1e-12);
    let output = success(&arguments);
    assert!(output.contains(r#"synthetic wipe \"receipt\" \\ provenance"#));
    assert!(output.contains(r#""kind":"receiver-replacement""#));
    assert!(output.contains("actual cell profile"));
    assert!(output.contains("not certified temporal or spatial enclosures"));
}

#[test]
fn replacing_the_original_external_source_causes_reverse_transfer_without_refilling_it() {
    let mut arguments = base();
    replace(&mut arguments, "--chemical-sol-mass-kg", 1, "0");
    replace(&mut arguments, "--chemical-sol-mass-kg", 2, "0");
    append(
        &mut arguments,
        &[
            "--external-bin",
            "migrant",
            "substrate",
            "0.1",
            "0.1",
            "illustrative",
            "synthetic incoming mutual D",
        ],
    );
    support(&mut arguments, "0");
    append(
        &mut arguments,
        &[
            "--reservoir",
            "migrant",
            "substrate",
            "substrate",
            "1",
            "0.05",
            "1",
            "0.3",
            "synthetic external charge",
            "--sealed",
            "migrant",
            "top",
            "sealed opposite face",
            "--history",
            "--replace-receiver",
            "substrate",
            "1",
            "fresh clean carrier at the substrate",
            "--advance",
            "10",
        ],
    );
    let (history, _) = history_cli::prepare(&arguments).unwrap();
    let FilmEvent::Advance(first) = &history.events()[0] else {
        panic!("initial intake stage")
    };
    let FilmEvent::Advance(second) = &history.events()[2] else {
        panic!("reverse-transfer stage")
    };
    assert!(first.species()[0].face_net_transfers_kg()[0] < 0.0);
    assert!(second.species()[0].face_net_transfers_kg()[0] > 0.0);
    let row = &history.species()[0];
    assert!(row.wiped_by_face_kg()[0] > 0.0);
    assert_eq!(row.wiped_by_face_kg()[1], 0.0);
    assert!(row.substrate_mass_kg() > 0.0);
    assert!(row.substrate_mass_kg() < 0.05 - row.wiped_mass_kg());
    assert!((row.accounted_mass_kg() - row.initial_accounted_mass_kg()).abs() < 1e-13);
    assert!((row.accounted_mass_kg() - 0.05).abs() < 1e-13);
    let output = success(&arguments);
    assert!(output.contains(r#""source_only":true"#));
    assert!(output.contains(r#""face":"substrate""#));
}

#[test]
fn history_requires_ordered_actions_and_rejects_unsupported_or_unsourced_replacement() {
    let arguments = outgoing();
    assert!(refused(&arguments).contains("FCHEM-ID-MISSING-AXIS"));
    let mut arguments = outgoing();
    append(&mut arguments, &["--history"]);
    assert!(refused(&arguments).contains("FCHEM-ID-MISSING-AXIS"));
    let mut arguments = outgoing();
    append(&mut arguments, &["--history", "--reset-film"]);
    assert!(refused(&arguments).contains("unknown history action"));
    for fraction in ["-0.1", "1.1"] {
        let mut arguments = outgoing();
        append(
            &mut arguments,
            &[
                "--history",
                "--replace-receiver",
                "top",
                fraction,
                "invalid fraction fixture",
            ],
        );
        refused(&arguments);
    }
    let mut arguments = outgoing();
    append(
        &mut arguments,
        &["--history", "--replace-receiver", "top", "1", ""],
    );
    refused(&arguments);
    let mut arguments = outgoing();
    replace(&mut arguments, "--reservoir", 3, "vapour");
    append(
        &mut arguments,
        &[
            "--history",
            "--replace-receiver",
            "top",
            "1",
            "unsupported vapour replacement",
        ],
    );
    refused(&arguments);
    let mut arguments = outgoing();
    remove(&mut arguments, "--reservoir", 8);
    append(
        &mut arguments,
        &[
            "--sink",
            "migrant",
            "top",
            "surface",
            "perfect sink has no finite replaceable volume",
            "--history",
            "--replace-receiver",
            "top",
            "1",
            "unsupported sink replacement",
        ],
    );
    refused(&arguments);
}

#[test]
fn history_help_and_total_input_envelope_include_the_tail() {
    let outcome = history_cli::execute(&["--help".to_owned()]);
    assert_eq!(outcome.exit_code, 0);
    assert_eq!(outcome.output.lines().count(), 1);
    assert!(outcome.output.contains("fchem.film-history.help.v1"));
    assert!(outcome.output.contains("fchem.film-migration.help.v1"));
    assert!(
        outcome
            .output
            .contains("--replace-receiver FACE FRACTION SOURCE")
    );
    assert!(outcome.output.contains("same-volume carrier"));
    let mut arguments = outgoing();
    append(&mut arguments, &["--history"]);
    arguments.extend((0..4096).map(|_| "--advance".to_owned()));
    assert!(refused(&arguments).contains("input envelope"));
}
