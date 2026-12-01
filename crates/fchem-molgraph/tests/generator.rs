//! BD-036.09: the seeded random molecular-graph generator.
//!
//! Green proves: each feature class can be forced alone and appears (stereo classes are
//! checked against the crate's own stereo states); equal seeds replay and different seeds
//! differ; every graph passes the valence check, normal mode stays at or below 200 heavy
//! atoms and above-cap mode above it; over 10,000 graphs every class has a non-zero count.
//! Green does NOT prove the generator covers every chemistry the crate accepts.

mod support;

use fchem_molgraph::{Molecule, StereoState, check_valence};
use std::collections::BTreeMap;
use std::time::Instant;
use support::generator::{ALL_CLASSES, Class, GenConfig, SizeMode, case_seed, generate};
use support::{Input, Log, describe};

#[test]
fn each_class_can_be_forced_alone_and_appears() {
    let mut log = Log::new("bd036_09_forced.jsonl", "BD-036.09");
    let seed = support::master_seed(0x0BD0_3609);
    for (k, class) in ALL_CLASSES.iter().enumerate() {
        let started = Instant::now();
        let config = GenConfig {
            size: SizeMode::AtMost(30),
            forced: Some(*class),
        };
        let generated = generate(case_seed(seed, k), &config);
        assert!(
            generated.classes.contains(class),
            "seed {seed}: {} missing: {:?}",
            class.name(),
            generated.classes
        );
        // A stereo class must show up as that state in the crate's own classification.
        let wanted = match class {
            Class::StereoSpecified => Some(StereoState::Specified),
            Class::StereoPossible => Some(StereoState::UnspecifiedPossible),
            Class::StereoNotStereogenic => Some(StereoState::NotStereogenic),
            _ => None,
        };
        if let Some(state) = wanted {
            let molecule = Molecule::perceive(generated.graph.clone()).unwrap();
            let states: Vec<StereoState> = molecule
                .stereo_elements()
                .unwrap()
                .iter()
                .map(|a| a.state)
                .collect();
            assert!(
                states.contains(&state),
                "seed {seed}: {} gave {states:?}\n{}",
                class.name(),
                describe(&generated.graph)
            );
        }
        // Forced alone: no other special class except those the fragment implies.
        let implied = |c: Class| match class {
            Class::WlTied => c == Class::Components,
            Class::Aromatic => c == Class::FusedRings,
            // One of the three component fragments is the salt [Na+].[Cl-].
            Class::Components => c == Class::Charges,
            _ => false,
        };
        let extra: Vec<&Class> = generated
            .classes
            .iter()
            .filter(|c| *c != class && !implied(**c) && **c != Class::Components)
            .collect();
        assert!(
            extra.is_empty(),
            "seed {seed}: forcing {} also produced {extra:?}",
            class.name()
        );
        log.property(
            &format!("graph-generator/forced-{}", class.name()),
            seed,
            1,
            true,
            started,
        );
    }
    log.emit();
}

#[test]
fn equal_seeds_replay_and_different_seeds_differ() {
    let mut log = Log::new("bd036_09_replay.jsonl", "BD-036.09");
    let seed = support::master_seed(0x0BD0_3619);
    let started = Instant::now();
    let run = |s: u64| -> Vec<String> {
        (0..20)
            .map(|k| describe(&generate(case_seed(s, k), &GenConfig::normal()).graph))
            .collect()
    };
    let ok = run(seed) == run(seed) && run(seed) != run(seed ^ 1);
    log.property("graph-generator/replay", seed, 20, ok, started);
    log.emit();
    assert!(ok, "seed {seed}");
}

#[test]
fn every_graph_is_valid_and_sized_by_mode() {
    let mut log = Log::new("bd036_09_valid.jsonl", "BD-036.09");
    let seed = support::master_seed(0x0BD0_3629);
    let started = Instant::now();
    let cases = 300;
    for case in 0..cases {
        let normal = generate(case_seed(seed, case), &GenConfig::normal());
        check_valence(&normal.graph).unwrap_or_else(|r| {
            panic!("seed {seed} case {case}: {r}\n{}", describe(&normal.graph))
        });
        assert!(
            normal.heavy <= 200 && normal.graph.heavy_atom_count() == normal.heavy,
            "seed {seed} case {case}"
        );
        if case % 10 == 0 {
            let above = generate(
                case_seed(seed, case),
                &GenConfig {
                    size: SizeMode::AboveCap,
                    forced: None,
                },
            );
            check_valence(&above.graph).unwrap();
            assert!(
                above.heavy > 200,
                "seed {seed} case {case}: above-cap mode gave {}",
                above.heavy
            );
        }
    }
    log.property(
        "graph-generator/valid-and-sized",
        seed,
        cases,
        true,
        started,
    );
    log.emit();
}

#[test]
fn coverage_over_ten_thousand_graphs() {
    let mut log = Log::new("bd036_09_coverage.jsonl", "BD-036.09");
    let seed = support::master_seed(0x0BD0_3639);
    let cases = 10_000;
    let started = Instant::now();
    let mut counts: BTreeMap<&'static str, usize> =
        ALL_CLASSES.iter().map(|c| (c.name(), 0)).collect();
    for case in 0..cases {
        let generated = generate(case_seed(seed, case), &GenConfig::normal());
        for class in &generated.classes {
            *counts.get_mut(class.name()).unwrap() += 1;
        }
    }
    let zero: Vec<&&str> = counts
        .iter()
        .filter(|(_, n)| **n == 0)
        .map(|(k, _)| k)
        .collect();
    let coverage: Vec<String> = counts.iter().map(|(k, n)| format!("\"{k}\":{n}")).collect();
    println!("coverage {{{}}}", coverage.join(","));
    log.record(
        "graph-generator/coverage",
        vec![
            ("seed".to_owned(), Input::Seed(seed)),
            (
                "record".to_owned(),
                support::input_digest(&format!("seed={seed};cases={cases}")),
            ),
        ],
        vec![
            ("cases".to_owned(), cases.to_string()),
            ("coverage".to_owned(), format!("{{{}}}", coverage.join(","))),
        ],
        if zero.is_empty() { "PASS" } else { "FAIL" },
        None,
        started,
    );
    log.emit();
    assert!(
        zero.is_empty(),
        "seed {seed}: classes with zero count: {zero:?}"
    );
}
