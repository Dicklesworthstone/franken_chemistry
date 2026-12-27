#![forbid(unsafe_code)]

//! Real recipe histories preserve the original mass owner, actual profiles,
//! charged/retired/wiped ledgers and one cumulative numerical work allowance.

use fchem_rung_meso::cli::recipe_film_history as cli;
use std::path::Path;

use fchem_elements::Rational;
use fchem_rung_meso::film_migration::FilmEvent;

fn r(value: &str) -> Rational {
    value.parse().unwrap()
}
fn add(args: &mut Vec<String>, values: &[&str]) {
    args.extend(values.iter().map(|value| (*value).to_owned()));
}
fn set(args: &mut [String], flag: &str, offset: usize, value: &str) {
    let at = args.iter().position(|item| item == flag).unwrap();
    args[at + offset] = value.to_owned();
}

fn initial(scission: bool, time: &str) -> Vec<String> {
    let mut args = Vec::new();
    add(
        &mut args,
        &[
            "--film-basis",
            "retained-batch",
            "original complete 300 g physical batch",
            "--inventory-source",
            "recipe-owned initial inventory",
            "--select-nominals",
            "--conversion",
            "1",
            "1",
            "illustrative",
            "original chemical conversion",
            "--functionality",
            "polyol",
            "3",
            "synthetic A3",
            "--functionality",
            "isocyanate",
            "3",
            "synthetic B3",
            "--diffusion-semantics",
            "fick-mutual",
            "polymer",
            "mass-per-current-volume",
        ],
    );
    if scission {
        add(
            &mut args,
            &[
                "--scission",
                "1/4",
                "1/4",
                "illustrative",
                "uniform independent initial damage",
                "--scission-model",
                "uniform-independent-ab",
            ],
        );
    }
    for (slot, id) in [("polyol", "polyol-sol"), ("isocyanate", "isocyanate-sol")] {
        add(
            &mut args,
            &[
                "--network-bin",
                slot,
                "3",
                id,
                "0.1",
                "0.1",
                "illustrative",
                "initial synthetic mutual D",
                "--bin-support",
                id,
                "290",
                "310",
                "0",
                "1",
                "dry",
                "initial synthetic transport domain",
                "--bin-assumption",
                id,
                "precursor-attribution pseudobin",
                "passive nonreacting transport",
            ],
        );
    }
    add(&mut args, &["--bound-pu", "--recipe"]);
    args.push(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data/recipe-network-migration/illustrative-ratio.toml")
            .to_string_lossy()
            .into_owned(),
    );
    add(
        &mut args,
        &[
            "--batch-g",
            "300",
            "--residual-water-g",
            "0",
            "0",
            "illustrative",
            "dry physical batch",
            "--film",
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
            "fixed geometry throughout all exposures",
            "--time-s",
            time,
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
    if scission {
        // Independent PU-CONV-1 dose and A3+B3 p=3/4 sol fraction 1/27.
        let iso = r("6600/11221").checked_mul(r("42017/218")).unwrap();
        let scale = r("300")
            .checked_div(r("100").checked_add(iso).unwrap())
            .unwrap();
        for (id, parts) in [("polyol-sol", r("100")), ("isocyanate-sol", iso)] {
            let mass = parts
                .checked_mul(scale)
                .unwrap()
                .checked_div(r("27000"))
                .unwrap();
            add(
                &mut args,
                &[
                    "--select",
                    id,
                    &mass.to_string(),
                    "0.1",
                    "explicit independent sol selection",
                    "--stable-gamma",
                    id,
                    "1",
                    "1",
                    "illustrative",
                    "initial positive stability premise",
                    "--sealed",
                    id,
                    "substrate",
                    "impermeable substrate",
                    "--reservoir",
                    id,
                    "top",
                    "external-medium",
                    "1",
                    "0",
                    "2",
                    "0.3",
                    "initial empty finite receiver",
                ],
            );
        }
    } else {
        add(
            &mut args,
            &[
                "--diffusion-semantics",
                "fick-mutual",
                "polymer",
                "mass-per-current-volume",
                "--external-bin",
                "cleaner",
                "top",
                "0.1",
                "0.1",
                "illustrative",
                "external cleaner mutual D",
                "--bin-support",
                "cleaner",
                "290",
                "310",
                "0",
                "1",
                "dry",
                "external cleaner transport domain",
                "--bin-assumption",
                "cleaner",
                "independent cleaner bin",
                "no reaction with the network",
                "--select",
                "cleaner",
                "0",
                "0.1",
                "cleaner starts only in the charged bath",
                "--stable-gamma",
                "cleaner",
                "1",
                "1",
                "illustrative",
                "positive cleaner stability",
                "--sealed",
                "cleaner",
                "substrate",
                "impermeable substrate",
                "--reservoir",
                "cleaner",
                "top",
                "external-medium",
                "1",
                "0.05",
                "1",
                "0.3",
                "initial 0.05 kg bath charge",
            ],
        );
    }
    args
}

fn wash_dry_reexpose() -> Vec<String> {
    let mut args = initial(false, "100");
    add(
        &mut args,
        &[
            "--history",
            "--replace-receiver",
            "top",
            "0.5",
            "replace half of the well-mixed carrier",
            "--advance",
            "100",
            "--change-boundary",
            "top",
            "remove used medium and expose to dry air",
            "--evaporating",
            "cleaner",
            "top",
            "0.3",
            "0",
            "explicit zero-ambient evaporation",
            "--end-boundary",
            "--advance",
            "100",
            "--change-boundary",
            "top",
            "new independent cleaner exposure",
            "--reservoir",
            "cleaner",
            "top",
            "external-medium",
            "1",
            "0.02",
            "1",
            "0.3",
            "new explicit 0.02 kg charge",
            "--end-boundary",
            "--advance",
            "100",
        ],
    );
    args
}

fn refused(args: &[String], reason: &str) {
    let result = cli::execute(args);
    assert_eq!(result.exit_code, 2, "{}", result.output);
    assert_eq!(result.output.lines().count(), 1);
    assert!(
        result
            .output
            .contains(r#""schema":"fchem.refusal.v1","ok":false"#)
    );
    assert!(
        result.output.contains(reason),
        "{reason}: {}",
        result.output
    );
    assert!(
        !result
            .output
            .contains(r#""schema":"fchem.recipe-film-history.v1""#)
    );
    assert!(!result.output.contains(r#""events":["#));
    assert!(result.output.contains(r#""next_actions":["#));
}

#[test]
fn recipe_cleaner_wash_drying_and_reexposure_continue_actual_profiles_and_close_every_ledger() {
    let args = wash_dry_reexpose();
    let prepared = cli::prepare(&args).unwrap();
    let initial = &prepared.initial;
    let history = &prepared.history;
    assert_eq!(
        initial.inventory.bridge.bound().pu().batch_mass_g(),
        r("300")
    );
    assert_eq!(
        initial.inventory.bridge.inventory().film_mass_kg(),
        r("0.3")
    );
    assert!(initial.inventory.bridge.inventory().species().is_empty());
    assert_eq!(
        history.problem().inventory(),
        initial.inventory.bridge.inventory()
    );
    assert_eq!(
        history.active_problem().inventory(),
        initial.inventory.bridge.inventory()
    );
    assert_eq!(history.elapsed_s(), r("400"));
    assert_eq!(history.events().len(), 7);
    let FilmEvent::Advance(first) = &history.events()[0] else {
        panic!("initial uptake")
    };
    let FilmEvent::ReceiverReplacement(wipe) = &history.events()[1] else {
        panic!("wipe")
    };
    let FilmEvent::Advance(washed) = &history.events()[2] else {
        panic!("continued wash")
    };
    let FilmEvent::BoundaryChange(dry) = &history.events()[3] else {
        panic!("dry boundary")
    };
    let FilmEvent::Advance(dried) = &history.events()[4] else {
        panic!("drying")
    };
    let FilmEvent::BoundaryChange(reexpose) = &history.events()[5] else {
        panic!("new exposure")
    };
    let FilmEvent::Advance(last) = &history.events()[6] else {
        panic!("new uptake")
    };
    let before = &first.species()[0];
    let after_wash = &washed.species()[0];
    let after_dry = &dried.species()[0];
    let after_reexposure = &last.species()[0];
    assert_eq!(
        before.final_cell_masses_kg(),
        after_wash.initial_cell_masses_kg()
    );
    assert_eq!(
        after_wash.final_cell_masses_kg(),
        after_dry.initial_cell_masses_kg()
    );
    assert_eq!(
        after_dry.final_cell_masses_kg(),
        after_reexposure.initial_cell_masses_kg()
    );
    assert!(before.face_net_transfers_kg()[1] < 0.0);
    assert!(after_wash.face_net_transfers_kg()[1] > 0.0);
    assert!(after_dry.face_net_transfers_kg()[1] > 0.0);
    assert!(after_reexposure.face_net_transfers_kg()[1] < 0.0);
    assert!((wipe.removed_by_species_kg()["cleaner"] - 0.0125).abs() < 1e-7);
    assert_eq!(
        dry.retired_by_species_kg()["cleaner"],
        after_wash.top_mass_kg()
    );
    assert_eq!(
        reexpose.retired_by_species_kg()["cleaner"],
        after_dry.top_mass_kg()
    );
    assert_eq!(reexpose.introduced_by_species_kg()["cleaner"], 0.02);
    let row = &history.species()[0];
    assert_eq!(row.initial_accounted_mass_kg(), 0.05);
    assert_eq!(row.introduced_by_face_kg(), [0.0, 0.02]);
    assert!((row.expected_accounted_mass_kg() - 0.07).abs() < 1e-15);
    assert!((row.accounted_mass_kg() - 0.07).abs() < 1e-12);
    assert!(row.wiped_mass_kg() > 0.0 && row.retired_mass_kg() > 0.0);
    assert!((row.cell_masses_kg().iter().sum::<f64>() - 0.01).abs() < 1e-6);
    assert!(row.mass_balance_relative_error() < 1e-12);
    let report = cli::report(&args, &prepared).unwrap();
    for schema in [
        "fchem.recipe-film-history.v1",
        "fchem.recipe-film-migration.v1",
        "fchem.recipe-network-inventory.v1",
        "fchem.film-history.v1",
    ] {
        assert!(report.contains(schema));
    }
    assert!(report.contains(
        r#""model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[]"#
    ));
    // Both existing nested schemas retain their original initial-record shapes.
    assert!(report.contains(r#""initial":{"schema":"fchem.recipe-film-migration.v1""#));
    assert!(report.contains(r#""initial":{"schema":"fchem.film-migration.v1""#));
    assert!(report.contains("original complete 300 g physical batch"));
    assert!(report.contains("new explicit 0.02 kg charge"));
}

#[test]
fn explicit_temperature_and_diffusion_phases_keep_all_existing_masses_and_original_recipe() {
    let mut args = initial(false, "10");
    add(
        &mut args,
        &[
            "--history",
            "--change-conditions",
            "305",
            "declared mild-temperature exposure",
            "same fixed mesh",
            "--keep-sealed",
            "cleaner",
            "substrate",
            "same backing",
            "--retain-partition",
            "cleaner",
            "top",
            "1",
            "0.2",
            "new explicit interface coefficient",
            "--end-conditions",
            "--advance",
            "10",
            "--change-transport",
            "310",
            "independently sourced warm transport phase",
            "same fixed mesh",
            "--phase-diffusion",
            "cleaner",
            "0.05",
            "0.05",
            "0.05",
            "illustrative",
            "new mutual D",
            "280",
            "320",
            "0",
            "1",
            "dry",
            "new constant-D domain",
            "1",
            "1",
            "illustrative",
            "new positive stability premise",
            "explicit phase selection",
            "--keep-sealed",
            "cleaner",
            "substrate",
            "same backing",
            "--retain-partition",
            "cleaner",
            "top",
            "2",
            "0.3",
            "new explicit phase partition",
            "--end-transport",
            "--advance",
            "20",
        ],
    );
    let prepared = cli::prepare(&args).unwrap();
    let history = &prepared.history;
    assert_eq!(history.elapsed_s(), r("40"));
    assert_eq!(history.events().len(), 5);
    assert_eq!(
        history.active_problem().geometry().temperature_k(),
        r("310")
    );
    assert_eq!(history.problem().geometry().temperature_k(), r("300"));
    assert_eq!(
        history.problem().inventory(),
        prepared.initial.inventory.bridge.inventory()
    );
    let FilmEvent::ConditionsChange(phase) = &history.events()[3] else {
        panic!("transport phase")
    };
    assert_eq!(
        phase.transport().unwrap()["cleaner"].diffusivity_m2_s(),
        r("0.05")
    );
    let row = &history.species()[0];
    assert_eq!(row.wiped_mass_kg(), 0.0);
    assert_eq!(row.retired_mass_kg(), 0.0);
    assert_eq!(row.introduced_mass_kg(), 0.0);
    assert!((row.accounted_mass_kg() - 0.05).abs() < 1e-12);
    let report = cli::report(&args, &prepared).unwrap();
    assert!(report.contains(r#""kind":"conditions-change""#));
    assert!(report.contains(r#""kind":"transport-change""#));
    assert!(report.contains("new constant-D domain"));
    assert!(report.contains(r#""route_executed":false"#));
}

#[test]
fn an_exhausted_declared_budget_allows_zero_time_and_zero_rates_but_refuses_active_continuation() {
    let base = initial(true, "1");
    let initial = fchem_rung_meso::cli::recipe_film_migration::prepare(&base).unwrap();
    let used: u32 = initial
        .evolution
        .species()
        .iter()
        .map(|row| row.audit().attempted_steps())
        .sum();
    assert!(used > 0);
    let mut limited = base;
    set(&mut limited, "--time-control", 7, &used.to_string());
    let mut zero_time = limited.clone();
    add(&mut zero_time, &["--history", "--advance", "0"]);
    let unchanged = cli::prepare(&zero_time).unwrap();
    assert_eq!(unchanged.history.attempted_steps(), used);
    assert_eq!(unchanged.history.elapsed_s(), r("1"));
    for (actual, original) in unchanged
        .history
        .species()
        .iter()
        .zip(initial.evolution.species())
    {
        assert_eq!(actual.cell_masses_kg(), original.final_cell_masses_kg());
    }

    let mut active = zero_time;
    add(&mut active, &["--advance", "1"]);
    refused(&active, "work budget");

    let mut stopped = limited;
    add(
        &mut stopped,
        &[
            "--history",
            "--change-transport",
            "300",
            "explicit immobile phase",
            "same fixed geometry",
        ],
    );
    for id in ["polyol-sol", "isocyanate-sol"] {
        add(
            &mut stopped,
            &[
                "--phase-diffusion",
                id,
                "0",
                "0",
                "0",
                "illustrative",
                "declared exactly zero mobility",
                "290",
                "310",
                "0",
                "1",
                "dry",
                "immobile phase domain",
                "1",
                "1",
                "illustrative",
                "positive stability remains declared",
                "explicit zero-D selection",
                "--keep-sealed",
                id,
                "substrate",
                "same backing",
                "--retain-partition",
                id,
                "top",
                "2",
                "0.3",
                "same finite receiver conditions",
            ],
        );
    }
    add(&mut stopped, &["--end-transport", "--advance", "10"]);
    let stopped = cli::prepare(&stopped).unwrap();
    assert_eq!(stopped.history.attempted_steps(), used);
    assert_eq!(stopped.history.elapsed_s(), r("11"));
    assert_eq!(stopped.history.events().len(), 3);
    for (actual, original) in stopped
        .history
        .species()
        .iter()
        .zip(initial.evolution.species())
    {
        assert_eq!(actual.cell_masses_kg(), original.final_cell_masses_kg());
        assert_eq!(actual.top_mass_kg(), original.top_mass_kg());
    }
}

#[test]
fn smaller_attempt_allowance_is_shared_across_species_and_multiple_positive_segments() {
    let mut args = initial(true, "1");
    add(
        &mut args,
        &["--history", "--advance", "1", "--advance", "1"],
    );
    let full = cli::prepare(&args).unwrap();
    assert!(full.history.attempted_steps() > 1);
    assert!(full.initial.inventory.bridge.scission().is_some());
    assert_eq!(
        full.initial
            .inventory
            .bridge
            .bound()
            .input()
            .conversion_a()
            .bounds()
            .lo(),
        r("1")
    );
    assert!(
        full.initial
            .inventory
            .bridge
            .inventory()
            .chemical_sol_mass_kg()
            .contains(r("1/90"))
    );
    let limit = full.history.attempted_steps() - 1;
    set(&mut args, "--time-control", 7, &limit.to_string());
    refused(&args, "budget");
}

#[test]
fn delimiter_spelling_inside_recipe_film_and_event_sources_does_not_split_the_history() {
    let mut base = initial(false, "1");
    add(
        &mut base,
        &[
            "--history",
            "--replace-receiver",
            "top",
            "0.5",
            "normal replacement source",
            "--advance",
            "1",
        ],
    );
    let mut args = base.clone();
    set(&mut args, "--inventory-source", 1, "--history");
    set(&mut args, "--residual-water-g", 4, "--history");
    set(&mut args, "--geometry-source", 1, "--history");
    set(&mut args, "--external-bin", 6, "--history");
    set(&mut args, "--replace-receiver", 3, "--history");
    let expected = cli::prepare(&base).unwrap();
    let actual = cli::prepare(&args).unwrap();
    assert_eq!(actual.history.events().len(), 3);
    assert_eq!(
        actual.initial.inventory.bridge.inventory().source(),
        "--history"
    );
    for (left, right) in actual
        .history
        .species()
        .iter()
        .zip(expected.history.species())
    {
        assert_eq!(left.cell_masses_kg(), right.cell_masses_kg());
        assert_eq!(left.top_mass_kg(), right.top_mass_kg());
        assert_eq!(left.wiped_mass_kg(), right.wiped_mass_kg());
    }
}

#[test]
fn invalid_film_and_history_declarations_precede_opening_the_recipe() {
    let mut base = initial(false, "1");
    set(&mut base, "--recipe", 1, "/no/such/film-recipe.toml");
    for (tail, reason) in [
        (&["--no-such-action"][..], "unknown history action"),
        (&["--advance", "-1"], "cannot advance by negative time"),
        (
            &["--replace-receiver", "top", "3/2", "src"],
            "fraction in [0,1]",
        ),
    ] {
        let mut bad = base.clone();
        add(&mut bad, &["--history"]);
        add(&mut bad, tail);
        refused(&bad, reason);
    }
    let mut negative = base.clone();
    set(&mut negative, "--time-s", 1, "-1");
    add(&mut negative, &["--history", "--advance", "0"]);
    refused(&negative, "duration cannot be negative");

    let mut override_mass = base.clone();
    add(
        &mut override_mass,
        &["--film-mass-kg", "1", "--history", "--advance", "0"],
    );
    refused(&override_mass, "cannot be overridden");

    set(&mut base, "--cells", 1, "0");
    add(&mut base, &["--history", "--advance", "0"]);
    refused(&base, "2..=256 cells");
}

#[test]
fn action_budget_counts_the_initial_evolution_before_solving() {
    use fchem_rung_meso::cli::film_history::parse_actions;
    let mut actions = Vec::new();
    for _ in 0..127 {
        add(&mut actions, &["--advance", "0"]);
    }
    assert!(parse_actions(&actions).is_ok());
    add(&mut actions, &["--advance", "0"]);
    let Err(error) = parse_actions(&actions) else {
        panic!("accepted 129 events including the initial advance");
    };
    assert!(error.reason.contains("128-event work cap"));
    let mut args = initial(false, "0");
    set(&mut args, "--recipe", 1, "/no/such/film-recipe.toml");
    add(&mut args, &["--history"]);
    args.extend(actions);
    refused(&args, "128-event work cap");
}

#[test]
fn missing_or_incomplete_history_actions_refuse_without_partial_success() {
    let base = initial(false, "1");
    refused(&base, "--history");
    for tail in [
        vec!["--history"],
        vec!["--history", "--reset-film"],
        vec![
            "--history",
            "--time-control",
            "0.01",
            "0.1",
            "1e-10",
            "1e-5",
            "1e-12",
            "1e-12",
            "100000",
        ],
        vec![
            "--history",
            "--change-boundary",
            "top",
            "incomplete boundary map",
            "--end-boundary",
        ],
    ] {
        let mut args = base.clone();
        add(&mut args, &tail);
        refused(&args, "FCHEM-");
    }
    let mut partial = initial(true, "1");
    add(
        &mut partial,
        &[
            "--history",
            "--change-boundary",
            "top",
            "one species is missing",
            "--sealed",
            "polyol-sol",
            "top",
            "only one declaration",
            "--end-boundary",
        ],
    );
    refused(&partial, "FCHEM-");
}

#[test]
fn help_records_the_initial_recipe_and_cumulative_history_contract() {
    let help = cli::execute(&["--help".to_owned()]);
    assert_eq!(help.exit_code, 0);
    assert!(help.output.contains("fchem.recipe-film-history.help.v1"));
    assert!(help.output.contains("fchem.recipe-film-migration.help.v1"));
    assert!(help.output.contains("fchem.film-history.help.v1"));
    assert!(help.output.contains("cumulative"));
    assert!(help.output.contains("read and evolved once"));
}
