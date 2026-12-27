//! FW-51.09: a payload is the wrapped command's own record, byte for byte.
//!
//! These tests call the commands' own functions and compare. They show that the binary passes arguments through and
//! frames records without changing them. They do not test the calculations, which have their own tests.
#![forbid(unsafe_code)]

use std::io::Cursor;
use std::path::Path;

use fchem_cli::verbs::VERBS;

use fchem_durability::cli::migrant_film;
use fchem_durability::cli::migrant_ledger;
use fchem_rung_meso::cli::coupled_recharge;
use fchem_rung_meso::cli::foam;
use fchem_rung_meso::cli::j0_foam_recharge;
use fchem_rung_meso::cli::j0_thermal;
use fchem_rung_meso::cli::phase_stability;
use fchem_rung_meso::cli::recharge;
use fchem_rung_meso::cli::recharge_history;
use fchem_rung_meso::cli::recipe_coupled_recharge;
use fchem_rung_meso::cli::recipe_film_history;
use fchem_rung_meso::cli::recipe_network_migration;
use fchem_rung_meso::cli::thermal;
use fchem_rung_network::cli::ambiguity_gel;
use fchem_rung_network::cli::cure_tg;
use fchem_rung_network::cli::j0_network;

#[allow(dead_code)]
#[path = "../../../crates/fchem-formula/examples/formula.rs"]
mod formula;
#[allow(dead_code)]
#[path = "../../../crates/fchem-formulation/examples/pu.rs"]
mod pu;
#[allow(dead_code)]
#[path = "../../../crates/fchem-formulation/examples/recipe.rs"]
mod recipe;

fn words(items: &[&str]) -> Vec<String> {
    items.iter().map(|&w| w.to_owned()).collect()
}

/// `fchem args` in this process: its output and exit code.
fn fchem(args: &[String]) -> (String, u8) {
    let reply = fchem_cli::run(args, &mut std::io::empty(), false);
    (reply.stdout, reply.exit)
}

macro_rules! original {
    ($call:expr) => {{
        let done = $call;
        (done.output, done.exit_code)
    }};
}

/// The record the original command prints for a verb's documented example.
fn original(path: &[&str], args: &[String]) -> Option<(String, u8)> {
    let with = |first: &str| [&words(&[first])[..], args].concat();
    // `--illustrative` picks the built-in case. The original examples are separate files and take no such flag.
    let rest = || args[1..].to_vec();
    Some(match path {
        ["formula", "parse"] => original!(formula::execute(args)),
        ["formula", "reaction"] => original!(formula::execute(&with("--reaction"))),
        ["formula", "balance"] => original!(formula::execute(&with("--balance"))),
        ["formulate", "pu"] => original!(pu::execute(args)),
        ["formulate", "recipe"] => original!(recipe::execute(args, &mut Cursor::new(""))),
        ["formulate", "weighed"] => {
            original!(recipe::execute(&with("weighed"), &mut Cursor::new("")))
        }
        ["network"] => original!(j0_network::execute(&rest())),
        ["network", "cure-tg"] => original!(cure_tg::execute(args)),
        ["network", "gel-range"] => original!(ambiguity_gel::execute(args)),
        ["meso", "thermal"] => original!(thermal::execute(args)),
        ["meso", "dsc"] => original!(fchem_rung_meso::cli::dsc::execute(args)),
        ["meso", "foam"] => original!(foam::execute(args)),
        ["meso", "foam-thermal"] => original!(j0_thermal::execute(&rest())),
        ["meso", "recharge"] => original!(recharge::execute(args)),
        ["meso", "recharge-history"] => original!(recharge_history::execute(args)),
        ["meso", "coupled-recharge"] => original!(coupled_recharge::execute(args)),
        ["meso", "foam-coupled-recharge"] => original!(
            recipe_coupled_recharge::execute_with_input(args, &mut std::io::empty())
        ),
        ["meso", "foam-recharge"] => original!(j0_foam_recharge::execute(&rest())),
        ["meso", "phase-stability"] => phase_stability::execute(args),
        ["migrate", "recipe"] => original!(recipe_network_migration::execute(args)),
        ["migrate", "recipe-history"] => original!(recipe_film_history::follow(args)),
        ["migrate", "ledger"] => original!(migrant_ledger::execute(args)),
        ["migrate", "film"] => original!(migrant_film::execute(args)),
        // These call library functions directly. There is no older command with the same record.
        // `tests/journey.rs` compares journeys with what `xtask` recorded.
        [
            "catalog" | "journey" | "pack" | "polymer" | "structure" | "tack",
            _,
        ]
        | ["formulate", "limits"]
        | ["network", "formed"]
        | ["durability", "retention"]
        | ["explain" | "replay" | "score"]
        | [_, "crossing" | "melting" | "screen"]
        | ["screen", "virial" | "fusion" | "liquidus"]
        | ["meso", "melt-window" | "melt-recipes" | "touch"]
        | ["compare", _]
        | ["decide", ..] => {
            return None;
        }
        _ => panic!("no parity case for {path:?}"),
    })
}

/// Migrant records carry the time they were written. Blank it so two runs can be compared.
fn without_clock(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = ["\"ts\":", "\"elapsed_ms\":"]
        .iter()
        .filter_map(|key| rest.find(key).map(|i| i + key.len()))
        .min()
    {
        out += &rest[..at];
        rest = rest[at..].trim_start_matches(|c: char| c.is_ascii_digit());
    }
    out + rest
}

#[test]
fn payloads_are_the_original_records() {
    std::env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap();
    let mut compared = 0;
    for verb in VERBS {
        let args = words(verb.example);
        let Some((record, exit)) = original(verb.path, &args) else {
            continue;
        };
        let (printed, printed_exit) = fchem(&[words(verb.path), args].concat());
        assert_eq!(printed_exit, exit, "{:?}: {record}", verb.path);
        let record = record.trim_end();
        let framed = if record.contains('\n') {
            format!(
                "\"payload\":{{\"records\":[{}]}},\"provenance\"",
                record.replace('\n', ",")
            )
        } else {
            format!("\"payload\":{record},\"provenance\"")
        };
        let same = if verb.path[0] == "migrate" {
            without_clock(&printed).contains(&without_clock(&framed))
        } else {
            printed.contains(&framed)
        };
        assert!(same, "{:?}: {printed}", verb.path);
        compared += 1;
    }
    assert_eq!(compared, 23);
}

#[test]
fn a_thousand_seeded_formulas_agree() {
    const SYMBOLS: [&str; 14] = [
        "H", "C", "N", "O", "Na", "Cl", "S", "Fe", "Cu", "P", "Si", "Sn", "Xx", "h",
    ];
    // xorshift64, with a fixed seed.
    let mut state = 0x5109_2026_1221_u64;
    let mut below = |n: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % n
    };
    let (mut read, mut refused, mut two_ways) = (0, 0, 0);
    for _ in 0..1000 {
        let mut text = String::new();
        let (mut last, mut elements) = (String::new(), 0);
        for _ in 0..=below(4) {
            // `Xx` and `h` are not elements, so some formulas must refuse.
            let pick = if below(12) == 0 {
                12 + below(2)
            } else {
                below(12)
            };
            let count = below(5);
            let count = if count > 1 {
                count.to_string()
            } else {
                String::new()
            };
            last = format!("{}{count}-", SYMBOLS[pick as usize]);
            text += last.trim_end_matches('-');
            elements += 1;
        }
        match below(10) {
            0 => text = format!("({text})2"),
            1 => text += "·H2O",
            2 => text += "+2",
            3 => text += "-",
            _ => {}
        }
        let (record, exit) = original!(formula::execute(std::slice::from_ref(&text)));
        let (printed, printed_exit) = fchem(&words(&["formula", "parse", &text]));
        // The one difference: `O2-` is also how people write O with charge 2-, and `ClCu2-` ends in a metal with charge 2-.
        // There `fchem` asks which is meant.
        let lone = ["O2-", "S2-", "N3-", "P3-", "C4-", "Si4-", "Sn4-"].contains(&&text[..]);
        let metals = ["Na", "Fe", "Cu", "Sn"].iter();
        let metal_last = metals.flat_map(|metal| (2..5).map(move |n| format!("{metal}{n}-")));
        let metal_last =
            elements > 1 && text.ends_with(&last) && metal_last.into_iter().any(|end| end == last);
        if exit == 0 && (lone || metal_last) {
            assert_eq!(printed_exit, 2, "{text}: {printed}");
            assert!(printed.contains("can be read in two ways"), "{printed}");
            two_ways += 1;
            continue;
        }
        assert_eq!(printed_exit, exit, "{text}: {printed}");
        if exit == 0 {
            read += 1;
            let framed = format!("\"payload\":{},\"provenance\"", record.trim_end());
            assert!(printed.contains(&framed), "{text}: {printed}");
        } else {
            refused += 1;
            let code = record.split("\"code\":\"").nth(1).unwrap();
            let code = code.split('"').next().unwrap();
            assert!(
                printed.contains(&format!("\"code\":\"{code}\"")),
                "{text}: {printed}"
            );
        }
    }
    assert!(read > 500 && refused > 50, "{read} read, {refused} refused");
    assert_eq!(two_ways, 10);
}
