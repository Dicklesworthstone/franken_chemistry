#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/film_history.rs"]
mod history_cli;

use fchem_elements::Rational;
use fchem_rung_meso::film_migration::{FilmBoundary, FilmEvent, FilmReservoir};

fn append(arguments: &mut Vec<String>, values: &[&str]) {
    arguments.extend(values.iter().map(|value| (*value).to_owned()));
}

fn common() -> Vec<String> {
    [
        "--film-mass-kg",
        "1",
        "--chemical-sol-mass-kg",
        "0.05",
        "0.05",
        "--inventory-source",
        "synthetic retained-conditions inventory",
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
        "synthetic unit-volume fixed film",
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
        "--bin",
        "migrant",
        "chemical-sol",
        "0.05",
        "0.05",
        "0.1",
        "0.1",
        "illustrative",
        "constant mutual D throughout declared T range",
        "--bin-support",
        "migrant",
        "290",
        "310",
        "0",
        "1000",
        "dry",
        "explicit broad constant-D domain",
        "--bin-assumption",
        "migrant",
        "one independent nonreacting species",
        "no reaction touches this bin",
        "--select",
        "migrant",
        "0.05",
        "0.1",
        "explicit selected realization",
        "--stable-gamma",
        "migrant",
        "1",
        "1",
        "illustrative",
        "synthetic stable thermodynamic-factor support",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

fn partition() -> Vec<String> {
    let mut arguments = common();
    append(
        &mut arguments,
        &[
            "--sealed",
            "migrant",
            "substrate",
            "original sealed backing",
            "--reservoir",
            "migrant",
            "top",
            "counterface",
            "1",
            "0",
            "2",
            "0.3",
            "original empty finite counterface",
        ],
    );
    arguments
}

fn change_partition(arguments: &mut Vec<String>, temperature: &str, k: &str) {
    append(
        arguments,
        &[
            "--change-conditions",
            temperature,
            "imposed bath temperature and specified K/h",
            "same nonexpanding film and finite receiver volume throughout this imposed change",
            "--keep-sealed",
            "migrant",
            "substrate",
            "same sealed backing at new conditions",
            "--retain-partition",
            "migrant",
            "top",
            k,
            "0.3",
            "explicit selected partition and transfer at new conditions",
            "--end-conditions",
        ],
    );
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
    assert!(outcome.output.contains(
        r#""model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[]"#
    ));
    outcome.output
}

fn refused(arguments: &[String]) -> String {
    let outcome = history_cli::execute(arguments);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    assert!(outcome.output.contains(r#""schema":"fchem.refusal.v1""#));
    assert!(outcome.output.contains(r#""next_actions":["#));
    outcome.output
}

#[test]
fn partition_change_keeps_loaded_receiver_and_reverses_driving_force() {
    let mut arguments = partition();
    append(&mut arguments, &["--history"]);
    change_partition(&mut arguments, "305", "0.1");
    let (changed, _) = history_cli::prepare(&arguments).unwrap();
    let FilmEvent::Advance(first) = &changed.events()[0] else {
        panic!("initial advance")
    };
    let FilmEvent::ConditionsChange(event) = &changed.events()[1] else {
        panic!("conditions receipt")
    };
    assert_eq!(changed.elapsed_s(), Rational::integer(10));
    assert_eq!(
        changed.problem().geometry().temperature_k(),
        Rational::integer(300)
    );
    assert_eq!(
        changed.active_problem().geometry().temperature_k(),
        Rational::integer(305)
    );
    assert_eq!(event.previous_temperature_k(), Rational::integer(300));
    assert_eq!(event.temperature_k(), Rational::integer(305));
    assert_eq!(event.time_s(), Rational::integer(10));
    assert!(event.fixed_geometry_premise().contains("same nonexpanding"));
    assert!(first.species()[0].top_mass_kg() > 0.0);
    assert_eq!(
        changed.species()[0].cell_masses_kg(),
        first.species()[0].final_cell_masses_kg()
    );
    assert_eq!(
        changed.species()[0].top_mass_kg(),
        first.species()[0].top_mass_kg()
    );
    assert_eq!(changed.species()[0].retired_mass_kg(), 0.0);
    assert_eq!(changed.species()[0].introduced_mass_kg(), 0.0);
    assert_eq!(changed.species()[0].wiped_mass_kg(), 0.0);
    for (boundaries, expected_k) in [
        (event.previous_boundaries(), Rational::integer(2)),
        (event.boundaries(), Rational::new(1, 10).unwrap()),
    ] {
        let FilmBoundary::Partition {
            reservoir,
            volume_m3,
            initial_mass_kg,
            partition,
            ..
        } = &boundaries["migrant"][1]
        else {
            panic!("retained partition")
        };
        assert_eq!(*reservoir, FilmReservoir::Counterface);
        assert_eq!(*volume_m3, Rational::ONE);
        assert_eq!(*initial_mass_kg, Rational::ZERO);
        assert_eq!(partition.selected(), expected_k);
    }
    append(&mut arguments, &["--advance", "10"]);
    let (history, _) = history_cli::prepare(&arguments).unwrap();
    let FilmEvent::Advance(second) = &history.events()[2] else {
        panic!("continued transfer")
    };
    assert_eq!(
        second.species()[0].initial_cell_masses_kg(),
        changed.species()[0].cell_masses_kg()
    );
    assert!(second.species()[0].face_net_transfers_kg()[1] < 0.0);
    assert!(history.species()[0].top_mass_kg() < changed.species()[0].top_mass_kg());
    assert!(
        history.species()[0].cell_masses_kg().iter().sum::<f64>()
            > changed.species()[0].cell_masses_kg().iter().sum::<f64>()
    );
    assert!((history.species()[0].accounted_mass_kg() - 0.05).abs() < 1e-13);
    let output = success(&arguments);
    assert!(output.contains(r#""kind":"conditions-change""#));
    assert!(output.contains(r#""previous_temperature":{"lo":"300","hi":"300","unit":"K"}"#));
    assert!(
        output.contains(r#""active_conditions":{"temperature":{"lo":"305","hi":"305","unit":"K"}"#)
    );
    assert!(output.contains("every actual compartment and receiver mass is retained"));
}

#[test]
fn unchanged_coefficients_at_supported_temperature_preserve_the_same_trajectory() {
    let mut baseline = partition();
    append(&mut baseline, &["--history", "--advance", "10"]);
    let (baseline, _) = history_cli::prepare(&baseline).unwrap();
    let mut changed = partition();
    append(&mut changed, &["--history"]);
    change_partition(&mut changed, "305", "2");
    append(&mut changed, &["--advance", "10"]);
    let (changed, _) = history_cli::prepare(&changed).unwrap();
    assert_eq!(changed.species(), baseline.species());
    assert_eq!(changed.attempted_steps(), baseline.attempted_steps());
    assert_eq!(changed.elapsed_s(), baseline.elapsed_s());
    assert_eq!(changed.events().len(), baseline.events().len() + 1);
}

#[test]
fn retained_sink_and_evaporation_keep_collected_material_and_continue() {
    let mut arguments = common();
    append(
        &mut arguments,
        &[
            "--sink",
            "migrant",
            "substrate",
            "substrate",
            "original substrate perfect sink",
            "--evaporating",
            "migrant",
            "top",
            "0.3",
            "0",
            "original zero-ambient evaporation",
            "--history",
            "--change-conditions",
            "295",
            "imposed lower temperature with separately supplied h",
            "same fixed geometry and zero ambient at both stages",
            "--keep-sink",
            "migrant",
            "substrate",
            "same substrate sink role retained",
            "--retain-evaporating",
            "migrant",
            "top",
            "0.03",
            "explicit lower effective film-side h",
            "--end-conditions",
            "--advance",
            "5",
        ],
    );
    let (history, _) = history_cli::prepare(&arguments).unwrap();
    let FilmEvent::Advance(first) = &history.events()[0] else {
        panic!("initial collection")
    };
    let FilmEvent::ConditionsChange(event) = &history.events()[1] else {
        panic!("retained conditions")
    };
    let FilmEvent::Advance(second) = &history.events()[2] else {
        panic!("continued collection")
    };
    assert_eq!(
        first.species()[0].final_cell_masses_kg(),
        second.species()[0].initial_cell_masses_kg()
    );
    assert!(first.species()[0].substrate_mass_kg() > 0.0 && first.species()[0].top_mass_kg() > 0.0);
    assert!(history.species()[0].substrate_mass_kg() >= first.species()[0].substrate_mass_kg());
    assert!(history.species()[0].top_mass_kg() >= first.species()[0].top_mass_kg());
    assert_eq!(history.species()[0].retired_mass_kg(), 0.0);
    assert_eq!(history.species()[0].introduced_mass_kg(), 0.0);
    assert!(matches!(
        event.boundaries()["migrant"][0],
        FilmBoundary::PerfectSink {
            reservoir: FilmReservoir::Substrate,
            ..
        }
    ));
    let FilmBoundary::Evaporating {
        transfer_m_s,
        ambient_concentration_kg_m3,
        ..
    } = &event.boundaries()["migrant"][1]
    else {
        panic!("retained evaporation")
    };
    assert_eq!(transfer_m_s.selected(), Rational::new(3, 100).unwrap());
    assert_eq!(*ambient_concentration_kg_m3, Rational::ZERO);
    assert!((history.species()[0].accounted_mass_kg() - 0.05).abs() < 1e-13);
    success(&arguments);
}

#[test]
fn conditions_blocks_refuse_missing_faces_duplicates_wrong_types_and_extra_material_inputs() {
    for tail in [
        vec![
            "--history",
            "--change-conditions",
            "305",
            "source",
            "fixed geometry",
            "--end-conditions",
        ],
        vec![
            "--history",
            "--change-conditions",
            "305",
            "source",
            "fixed geometry",
            "--keep-sealed",
            "migrant",
            "substrate",
            "source",
            "--end-conditions",
        ],
        vec![
            "--history",
            "--change-conditions",
            "305",
            "source",
            "fixed geometry",
            "--keep-sealed",
            "migrant",
            "substrate",
            "source",
            "--keep-sealed",
            "migrant",
            "substrate",
            "duplicate",
            "--end-conditions",
        ],
        vec![
            "--history",
            "--change-conditions",
            "305",
            "source",
            "fixed geometry",
            "--keep-sealed",
            "migrant",
            "substrate",
            "source",
            "--keep-sealed",
            "migrant",
            "top",
            "cannot replace retained partition",
            "--end-conditions",
        ],
        vec![
            "--history",
            "--change-conditions",
            "305",
            "source",
            "fixed geometry",
            "--keep-sealed",
            "migrant",
            "substrate",
            "source",
            "--retain-partition",
            "migrant",
            "top",
            "1",
            "0.3",
            "source",
        ],
        vec![
            "--history",
            "--change-conditions",
            "305",
            "source",
            "fixed geometry",
            "--reservoir",
            "migrant",
            "top",
            "counterface",
            "1",
            "1",
            "1",
            "0.3",
            "material change forbidden",
            "--end-conditions",
        ],
        vec![
            "--history",
            "--change-conditions",
            "305",
            "source",
            "fixed geometry",
            "--keep-sealed",
            "unknown",
            "substrate",
            "source",
            "--retain-partition",
            "unknown",
            "top",
            "1",
            "0.3",
            "unknown species",
            "--end-conditions",
        ],
    ] {
        let mut arguments = partition();
        append(&mut arguments, &tail);
        refused(&arguments);
    }
    for (temperature, k) in [("311", "1"), ("0", "1"), ("305", "0"), ("305", "-1")] {
        let mut arguments = partition();
        append(&mut arguments, &["--history"]);
        change_partition(&mut arguments, temperature, k);
        refused(&arguments);
    }
    for field_offset in [2, 3] {
        let mut arguments = partition();
        append(&mut arguments, &["--history"]);
        change_partition(&mut arguments, "305", "1");
        let start = arguments
            .iter()
            .position(|value| value == "--change-conditions")
            .unwrap();
        arguments[start + field_offset] = String::new();
        refused(&arguments);
    }
}

#[test]
fn help_explains_retained_receivers_explicit_coefficients_and_temperature_scope() {
    let output = history_cli::execute(&["--help".into()]);
    assert_eq!(output.exit_code, 0);
    for text in [
        "--change-conditions",
        "--end-conditions",
        "--keep-sealed",
        "--keep-sink",
        "--retain-partition",
        "--retain-evaporating",
        "both faces",
        "existing constant-D temperature support",
        "no heating trajectory",
    ] {
        assert!(
            output.output.contains(text),
            "missing {text}: {}",
            output.output
        );
    }
}
