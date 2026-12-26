//! fc-bd-001-aibjf: `fchem meso touch`, the heat that a foam of one's own takes up from the skin.
//!
//! `annex/fchem-rung-meso/tests/touch.rs` compares the calculation with closed formulas and another solver. These tests
//! are about the command: its units, its refusals and the advice in them.

mod common;
mod run;

use fchem_cli::json::Value;
use run::{Ran, assert_valid, fchem};

const OUTSIDE: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";

/// The options of the documented example, one per line with its values.
const FOAM: [&str; 10] = [
    "--thickness-mm 25",
    "--conductivity 0.039",
    "--density 118.2",
    "--heat-capacity 1.62",
    "--pcm-share 0.1",
    "--melting 26 28.6",
    "--fusion-heat 150",
    "--start 22",
    "--skin 34",
    "--resistance 0.03",
];

/// Ask with `FOAM`, where each option of `changed` replaces the one of that name or is added.
fn ask(changed: &[&str]) -> Ran {
    let name = |option: &str| option.split(' ').next().unwrap().to_owned();
    let mut options: Vec<&str> = FOAM.to_vec();
    for new in changed {
        match options.iter().position(|old| name(old) == name(new)) {
            Some(at) => options[at] = new,
            None => options.push(new),
        }
    }
    run(&options)
}

fn run(options: &[&str]) -> Ran {
    let words = options.iter().flat_map(|option| option.split(' '));
    let args: Vec<&str> = ["meso", "touch"]
        .into_iter()
        .chain(words)
        .chain(["--source", "test"])
        .collect();
    let ran = fchem(&args);
    common::Line {
        bead: "fc-bd-001-aibjf",
        stage: "meso-touch",
        detail: format!(
            "\"question\":{}",
            fchem_cli::json::string(&options.join(" "))
        ),
        inputs: format!(
            "{{\"arguments\":{},\"seed\":0}}",
            fchem_cli::json::string(ran.text("inputs_blake3").unwrap())
        ),
        outcome: "PASS",
        refusal: ran.text("refusal.code"),
        git_rev: ran.text("git_rev"),
        elapsed_ms: ran.elapsed_ms,
    }
    .print();
    ran
}

fn number(ran: &Ran, path: &str) -> f64 {
    match ran.payload().at(path) {
        Some(Value::Number(text)) => text.parse().unwrap(),
        other => panic!("{path}: {other:?} in {}", ran.line),
    }
}

/// The value of `field` for each length of the contact.
fn column(ran: &Ran, field: &str) -> Vec<f64> {
    let rows = ran.payload().at("after").and_then(Value::as_array).unwrap();
    rows.iter()
        .map(|row| match row.get(field) {
            Some(Value::Number(text)) => text.parse().unwrap(),
            other => panic!("{field}: {other:?} in {}", ran.line),
        })
        .collect()
}

fn near(found: &[f64], right: &[f64], most: f64) {
    assert_eq!(found.len(), right.len(), "{found:?}");
    for (found, right) in found.iter().zip(right) {
        assert!((found - right).abs() <= most, "{found} is not {right}");
    }
}

/// The expected values come from the same method written in Python with numpy, from the same numbers in these units.
#[test]
fn the_example_agrees_with_a_calculation_outside_this_program() {
    let ran = ask(&[]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    near(&column(&ran, "seconds"), &[60.0, 1800.0, 28_800.0], 0.0);
    near(
        &column(&ran, "heat_kj_m2"),
        &[8.514_61, 62.276_1, 101.770_1],
        1e-4,
    );
    near(
        &column(&ran, "if_nothing_melted_kj_m2"),
        &[6.858_23, 44.500_15, 57.445_14],
        1e-4,
    );
    near(&column(&ran, "melted_share"), &[0.0699, 0.6676, 1.0], 1e-4);
    near(&column(&ran, "heat_flow_w_m2"), &[98.01, 18.0, 0.0], 0.011);
    near(
        &column(&ran, "heat_flow_error_w_m2"),
        &[1.9, 0.51, 0.02],
        0.011,
    );
    near(&column(&ran, "surface_c"), &[31.06, 33.46, 34.0], 0.011);
    near(&column(&ran, "surface_error_c"), &[0.07, 0.03, 0.02], 0.011);
    // 118.2 kg/m³ · 25 mm · (1.62 J/(g K) · 12 K + 0.1 · 150 J/g)
    near(&[number(&ran, "most_kj_m2")], &[101.7702], 1e-9);
    // With cells and steps extrapolated to zero, the same equations give these heats. The printed error covers the
    // distance to both, and is not much larger than the promised 0.1 %.
    let error = column(&ran, "numerical_error_kj_m2");
    near(&error, &[0.0056, 0.0416, 0.0104], 1.5e-4);
    for (field, right) in [
        ("heat_kj_m2", [8.5147, 62.2768, 101.7702]),
        ("if_nothing_melted_kj_m2", [6.8584, 44.5002, 57.4452]),
    ] {
        for ((heat, right), error) in column(&ran, field).iter().zip(right).zip(&error) {
            assert!((heat - right).abs() <= *error, "{field}: {heat}, {error}");
            assert!(*error <= 0.0011 * heat + 2e-4, "{field}: {heat}, {error}");
        }
    }
    assert_valid(&[ran.line]);
}

/// Without the three options about the material, the answer is the one that the foam with it calls "if nothing melted".
#[test]
fn a_foam_without_phase_change_material_needs_three_options_less() {
    let with = ask(&[]);
    let plain: Vec<&str> = FOAM
        .into_iter()
        .filter(|option| {
            !["--pcm", "--mel", "--fus"]
                .iter()
                .any(|start| option.starts_with(start))
        })
        .collect();
    assert_eq!(plain.len(), 7);
    let ran = run(&plain);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(
        column(&ran, "heat_kj_m2"),
        column(&with, "if_nothing_melted_kj_m2")
    );
    near(&[number(&ran, "most_kj_m2")], &[57.4452], 1e-9);
    for absent in ["melted_share", "if_nothing_melted_kj_m2", "pcm_share"] {
        assert!(!ran.line.contains(absent), "{}", ran.line);
    }
    assert_valid(&[ran.line]);
}

/// Each number of the example in the unit of another data sheet. The refusal names the option and gives the number to
/// type. With that number the answer is the one of the example.
#[test]
fn a_number_in_another_unit_is_converted_in_the_refusal() {
    let example = column(&ask(&[]), "heat_kj_m2");
    let mut lines = Vec::new();
    for (typed, advice, right) in [
        (
            "--thickness-mm 0.025",
            "0.025 m is 25 mm",
            "--thickness-mm 25",
        ),
        (
            "--thickness-mm 25000",
            "25000 µm is 25 mm",
            "--thickness-mm 25",
        ),
        (
            "--conductivity 39",
            "39 mW/(m K) is 0.039 W/(m K)",
            "--conductivity 0.039",
        ),
        (
            "--density 0.1182",
            "0.1182 g/cm³ is 118.2 kg/m³",
            "--density 118.2",
        ),
        (
            "--density 118200",
            "118200 g/m³ is 118.2 kg/m³",
            "--density 118.2",
        ),
        (
            "--heat-capacity 1620",
            "1620 J/(kg K) is 1.62 J/(g K)",
            "--heat-capacity 1.62",
        ),
        ("--pcm-share 10", "10 % is 0.1", "--pcm-share 0.1"),
        (
            "--melting 299.15 301.75",
            "299.15 K is 26 °C",
            "--melting 26 28.6",
        ),
        (
            "--fusion-heat 150000",
            "150000 J/kg is 150 J/g",
            "--fusion-heat 150",
        ),
        ("--start 295.15", "295.15 K is 22 °C", "--start 22"),
        ("--start 71.6", "71.6 °F is 22 °C", "--start 22"),
        ("--skin 307.15", "307.15 K is 34 °C", "--skin 34"),
        ("--skin 93.2", "93.2 °F is 34 °C", "--skin 34"),
    ] {
        let ran = ask(&[typed]);
        assert_eq!(
            (ran.exit, ran.code()),
            (2, OUTSIDE),
            "{typed}: {}",
            ran.line
        );
        let (what, fix) = (
            ran.text("refusal.what").unwrap(),
            ran.text("refusal.fix").unwrap(),
        );
        let (option, value) = typed.split_once(' ').unwrap();
        let first = value.split(' ').next().unwrap();
        assert!(
            what.starts_with(option) && what.contains(first),
            "{typed}: {what}"
        );
        assert!(fix.contains(advice), "{typed}: {fix}");
        assert_eq!(column(&ask(&[right]), "heat_kj_m2"), example, "{right}");
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

/// A number that fits several units gets the conversion from each, and none that would be refused again.
#[test]
fn the_advice_lists_every_unit_that_fits_and_no_other() {
    let mut lines = Vec::new();
    for (typed, advice) in [
        // A mattress in metres.
        (
            "--thickness-mm 0.2",
            "Give the thickness in mm. 0.2 m is 200 mm. 0.2 cm is 2 mm. 0.2 in is 5.08 mm.",
        ),
        // A gel of 4 mm in centimetres.
        (
            "--thickness-mm 0.4",
            "Give the thickness in mm. 0.4 m is 400 mm. 0.4 cm is 4 mm. 0.4 in is 10.16 mm.",
        ),
        // Foam from an American data sheet, and a gel. A foam of 2.5 g/cm³ would be odd, but the command cannot know.
        (
            "--density 2.5",
            "Give the density in kg/m³. 2.5 g/cm³ is 2500 kg/m³. 2.5 lb/ft³ is 40.04616 kg/m³.",
        ),
        (
            "--density 0.3",
            "Give the density in kg/m³. 0.3 g/cm³ is 300 kg/m³.",
        ),
        // A freezer at -80 °C. In °F the number would be 89.53 °C, warmer than the skin.
        (
            "--start 193.15",
            "Give every temperature in °C. 193.15 K is -80 °C.",
        ),
        (
            "--start 60",
            "Give every temperature in °C. 60 °F is 15.56 °C.",
        ),
        (
            "--start 48",
            "Give every temperature in °C. 48 °F is 8.89 °C.",
        ),
        (
            "--resistance 4.5",
            "Give the resistance in m² K/W. It is one divided by the conductance. 4.5 tog is 0.45 m² K/W. 4.5 clo is 0.6975 m² K/W. 4.5 W/(m² K) is 0.22222 m² K/W.",
        ),
        (
            "--resistance 33.3",
            "Give the resistance in m² K/W. It is one divided by the conductance. 33.3 W/(m² K) is 0.03003 m² K/W.",
        ),
        // No unit makes sense of these.
        ("--pcm-share 150", "Give the share as a number up to 1."),
        ("--skin 1000", "Give every temperature in °C."),
    ] {
        let ran = ask(&[typed]);
        assert_eq!(
            (ran.exit, ran.code()),
            (2, OUTSIDE),
            "{typed}: {}",
            ran.line
        );
        assert_eq!(ran.text("refusal.fix"), Some(advice), "{typed}");
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

/// The limits catch slips in the unit. They must not stand in the way of a real material.
#[test]
fn unusual_materials_are_answered() {
    let mut lines = Vec::new();
    for changed in [
        // Silica aerogel, and melamine foam, one of the lightest.
        &[
            "--thickness-mm 10",
            "--conductivity 0.015",
            "--density 100",
            "--heat-capacity 1",
        ][..],
        &["--conductivity 0.035", "--density 9", "--heat-capacity 1.4"],
        // A graphite film, which has warmed through long before half an hour.
        &[
            "--thickness-mm 0.5",
            "--conductivity 10",
            "--density 2000",
            "--heat-capacity 0.71",
        ],
        // A water gel, and a sheet of pure wax.
        &[
            "--thickness-mm 3",
            "--conductivity 0.6",
            "--density 1050",
            "--heat-capacity 3.5",
        ],
        &[
            "--thickness-mm 5",
            "--conductivity 0.2",
            "--density 850",
            "--heat-capacity 2",
            "--pcm-share 1",
            "--melting 27 29",
            "--fusion-heat 200",
        ],
        // A salt hydrate that melts at one temperature.
        &["--melting 29 29", "--fusion-heat 190"],
        // Straight from a freezer, a room below zero, perfect contact, 3 cm of plain foam above this one, and a heavy duvet.
        &["--start -80"],
        &["--start -10.5", "--skin 30"],
        &["--resistance 0"],
        &["--resistance 0.75"],
        &["--resistance 1.6"],
        // A mattress, and a film as thin as the command allows.
        &["--thickness-mm 1000", "--seconds 0.1 604800"],
        &["--thickness-mm 0.5", "--seconds 1 28800"],
        // The material stays solid, or is liquid from the start.
        &["--melting 54 58"],
        &["--melting -5 2"],
    ] {
        let ran = ask(changed);
        assert_eq!(ran.exit, 0, "{changed:?}: {}", ran.line);
        let (heat, plain) = (
            column(&ran, "heat_kj_m2"),
            column(&ran, "if_nothing_melted_kj_m2"),
        );
        let error = column(&ran, "numerical_error_kj_m2");
        for ((heat, plain), error) in heat.iter().zip(&plain).zip(&error) {
            assert!(
                *heat > 0.0 && heat + 2.0 * error >= *plain,
                "{changed:?}: {}",
                ran.line
            );
            // The graphite reaches the limit on steps with 16 cells, of which few have melted after a minute.
            assert!(*error <= 0.015 * heat + 2e-4, "{changed:?}: {}", ran.line);
        }
        lines.push(ran.line);
    }
    // Liquid from the start: nothing is left to melt, so the material adds no heat.
    let liquid = ask(&["--melting -5 2"]);
    assert_eq!(column(&liquid, "melted_share"), [1.0; 3]);
    near(
        &column(&liquid, "heat_kj_m2"),
        &column(&liquid, "if_nothing_melted_kj_m2"),
        2e-4,
    );
    // Once the graphite is as warm as the skin, the answer is the most that it can hold.
    let graphite = ask(&[
        "--thickness-mm 0.5",
        "--conductivity 10",
        "--density 2000",
        "--heat-capacity 0.71",
        "--seconds 28800",
    ]);
    // 1 kg/m² · (0.71 J/(g K) · 12 K + 0.1 · 150 J/g)
    near(&[number(&graphite, "most_kj_m2")], &[23.52], 1e-9);
    near(&column(&graphite, "heat_kj_m2"), &[23.52], 1e-4);
    let solid = ask(&["--melting 54 58"]);
    assert_eq!(column(&solid, "melted_share"), [0.0; 3]);
    assert_valid(&lines);
}

/// What cannot be a question is refused with what to do about it.
#[test]
fn impossible_foams_and_contacts_are_refused() {
    let mut lines = Vec::new();
    for (changed, what, fix) in [
        (
            "--start 34",
            "a foam of 34 °C is not colder than skin of 34 °C",
            "that of the skin to --skin",
        ),
        (
            "--start 36.5",
            "a foam of 36.5 °C is not colder than skin of 34 °C",
            "that of the skin to --skin",
        ),
        (
            "--melting 28.6 26",
            "the end at 26 °C lies below the onset at 28.6 °C",
            "Give the onset first",
        ),
        (
            "--pcm-share 0",
            "--pcm-share: 0 is below 0.000001",
            "leave out --pcm-share, --melting and --fusion-heat",
        ),
        (
            "--fusion-heat 0",
            "--fusion-heat: 0 J/g is below 0.000001 J/g",
            "leave out --pcm-share",
        ),
        (
            "--pcm-share -0.1",
            "--pcm-share: -0.1 is below 0.000001",
            "leave out --pcm-share",
        ),
        (
            "--resistance -0.01",
            "--resistance: -0.01 m² K/W is below 0 m² K/W",
            "0 is perfect contact",
        ),
        (
            "--thickness-mm 0",
            "--thickness-mm: 0 mm is below 0.5 mm",
            "Give the thickness in mm.",
        ),
        (
            "--seconds 60 0",
            "--seconds: 0 s is below 0.1 s",
            "One night is 28800",
        ),
        (
            "--seconds 700000",
            "--seconds: 700000 s is above 604800 s",
            "in seconds",
        ),
        (
            "--start -273.2",
            "--start: -273.2 °C is below -100 °C",
            "in °C",
        ),
    ] {
        let ran = ask(&[changed]);
        assert_eq!(
            (ran.exit, ran.code()),
            (2, OUTSIDE),
            "{changed}: {}",
            ran.line
        );
        assert!(
            ran.text("refusal.what").unwrap().contains(what),
            "{changed}: {}",
            ran.line
        );
        assert!(
            ran.text("refusal.fix").unwrap().contains(fix),
            "{changed}: {}",
            ran.line
        );
        // A zero has no other unit.
        assert!(
            !ran.text("refusal.fix").unwrap().contains(" is 0"),
            "{changed}: {}",
            ran.line
        );
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

/// A command line that is not complete names everything that is missing, at once.
#[test]
fn an_incomplete_command_line_is_named() {
    for (args, what) in [
        (
            "--density 100",
            "not given: --thickness-mm, --conductivity, --heat-capacity, --start, --skin, --resistance, --source",
        ),
        // One of the three options about the material asks for the other two.
        (
            "--thickness-mm 25 --conductivity 0.039 --density 118.2 --heat-capacity 1.62 --melting 26 28 --start 22 --skin 34 --resistance 0 --source x",
            "not given: --pcm-share, --fusion-heat",
        ),
        ("--density 100 --density 90", "--density is given twice"),
        ("--density", "--density takes one value, not 0"),
        ("--melting 26", "--melting takes 2 values, not 1"),
        (
            "--source my foam",
            "--source takes one value, not 2. Put a text with spaces in quotes",
        ),
        ("--seconds", "--seconds takes 1 to 12 values, not 0"),
        (
            "--seconds 1 2 3 4 5 6 7 8 9 10 11 12 13",
            "--seconds takes 1 to 12 values, not 13",
        ),
        ("25 --density 100", "\"25\" stands before the first option"),
        ("--desnity 100", "unknown option \"--desnity\""),
    ] {
        let words: Vec<&str> = ["meso", "touch"]
            .into_iter()
            .chain(args.split(' '))
            .collect();
        let ran = fchem(&words);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{args}: {}", ran.line);
        assert_eq!(ran.text("refusal.what"), Some(what), "{args}");
        assert!(
            ran.text("refusal.fix")
                .unwrap()
                .contains("Usage: fchem meso touch "),
            "{args}"
        );
    }
    let words: Vec<&str> = FOAM.iter().flat_map(|option| option.split(' ')).collect();
    let ran = fchem(&[&["meso", "touch"], &words[..], &["--source", "  "]].concat());
    assert_eq!(
        ran.text("refusal.what"),
        Some("say where the values come from")
    );
}

/// A thin sheet that conducts well and melts slowly takes too many steps for a whole night. The advice is a shorter time,
/// and it works.
#[test]
fn a_question_with_too_many_steps_is_refused_with_advice_that_works() {
    let foil = [
        "--thickness-mm 0.5",
        "--conductivity 10",
        "--density 2000",
        "--heat-capacity 0.7",
        "--pcm-share 0.5",
        "--melting 33 33",
        "--fusion-heat 200",
        "--start 22",
        "--skin 34",
        "--resistance 0.5",
    ];
    let ran = run(&[&foil[..], &["--seconds 0.1 28800"]].concat());
    assert_eq!(
        (ran.exit, ran.code()),
        (3, "FCHEM-WK-BUDGET"),
        "{}",
        ran.line
    );
    assert_eq!(
        ran.text("refusal.what"),
        Some("the calculation for 28800 s takes more steps than this command allows")
    );
    assert!(
        ran.text("refusal.fix")
            .unwrap()
            .starts_with("Ask for a shorter time.")
    );
    assert_valid(&[ran.line]);
    let shorter = run(&[&foil[..], &["--seconds 0.1 5"]].concat());
    assert_eq!(shorter.exit, 0, "{}", shorter.line);
    // A sheet of 700 J/(m² K) behind 0.5 m² K/W follows 8.4 kJ/m² · (1 - exp(-t / 350 s)) as long as nothing melts.
    near(&column(&shorter, "heat_kj_m2"), &[0.0024, 0.1191], 1e-4);
}

/// The table at a terminal shows each length of the contact in a line of its own.
#[test]
fn the_table_has_a_line_for_each_time() {
    let args: Vec<&str> = ["meso", "touch"]
        .into_iter()
        .chain(FOAM.iter().flat_map(|option| option.split(' ')))
        .chain(["--source", "test", "--format", "table"])
        .collect();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(args)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    println!("{text}");
    let head = text
        .lines()
        .position(|line| line.trim_start().starts_with("seconds "))
        .unwrap();
    let first: Vec<&str> = text
        .lines()
        .skip(head + 1)
        .take(3)
        .map(|line| line.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(first, ["60", "1800", "28800"], "{text}");
    assert!(text.contains("most_kj_m2"), "{text}");
    assert!(
        text.contains("Heat taken up is not a comfort or coolness rating."),
        "{text}"
    );
}
