//! BD-036.13, G-VV-CG3-11: every construction path gives one `MoleculeId`.
//!
//! Paths per generated graph: built through the API; written (perceived form) and re-read;
//! written in Kekulé form and re-read; atom-permuted, written and re-read; written, re-read
//! and written again. Aromatic fixtures add hand-written aromatic and Kekulé spellings in
//! different atom orders. The PD-541 planted arm (perception that does not unify aromatic
//! and Kekulé input) is an in-crate test, `perceive::tests::cg3_11_planted_pd541_*`, because
//! it needs the crate-private switch that turns resonance perception off. Green does NOT
//! prove path agreement for inputs outside the generator and the fixture list.

mod support;

use fchem_molgraph::{AromaticForm, Molecule, MoleculeId, read_smiles, write_smiles};
use std::time::Instant;
use support::generator::{ALL_CLASSES, GenConfig, SizeMode, case_seed, generate};
use support::{Log, Rng, describe};

fn write_read(molecule: &Molecule, form: AromaticForm) -> Molecule {
    let text = write_smiles(molecule, form).unwrap().text;
    read_smiles(&text).unwrap_or_else(|r| panic!("{text:?}: {r}"))
}

#[test]
fn cg3_11_honest_every_path_gives_one_id() {
    let mut log = Log::new("cg3_11_honest.jsonl", "BD-036.13");
    let seed = support::master_seed(0xC6_3111);
    let cases = 240;
    let started = Instant::now();
    let mut rng = Rng::new(seed);
    for case in 0..cases {
        let config = if case < ALL_CLASSES.len() * 4 {
            GenConfig {
                size: SizeMode::AtMost(40),
                forced: Some(ALL_CLASSES[case % ALL_CLASSES.len()]),
            }
        } else {
            GenConfig::normal()
        };
        let graph = generate(case_seed(seed, case), &config).graph;
        let api = Molecule::perceive(graph.clone()).unwrap();
        let id = api.id().unwrap();
        let perm = rng.permutation(graph.vertex_count());
        let permuted = Molecule::perceive(graph.relabeled(&perm).unwrap()).unwrap();
        let paths: [(&str, Molecule); 4] = [
            (
                "written-and-re-read",
                write_read(&api, AromaticForm::Perceived),
            ),
            (
                "kekule-written-and-re-read",
                write_read(&api, AromaticForm::Kekule),
            ),
            (
                "atom-permuted-and-read",
                write_read(&permuted, AromaticForm::Perceived),
            ),
            (
                "re-written",
                write_read(
                    &write_read(&api, AromaticForm::Perceived),
                    AromaticForm::Perceived,
                ),
            ),
        ];
        for (path, molecule) in &paths {
            let other: MoleculeId = molecule.id().unwrap();
            assert_eq!(
                other,
                id,
                "seed {seed} case {case}: path {path} differs\n{}",
                describe(api.graph())
            );
        }
    }
    log.property("cg3-11/honest/generated", seed, cases, true, started);

    let fixtures: [&[&str]; 7] = [
        &["c1ccccc1", "C1=CC=CC=C1", "C1C=CC=CC=1", "C=1C=CC=CC=1"],
        &[
            "c1ccc2ccccc2c1",
            "C1=CC=C2C=CC=CC2=C1",
            "c1cc2ccccc2cc1",
            "C1=CC2=CC=CC=C2C=C1",
        ],
        &["c1ccncc1", "C1=CC=NC=C1", "n1ccccc1", "N1=CC=CC=C1"],
        &[
            "Cc1ccccc1O",
            "CC1=CC=CC=C1O",
            "Oc1ccccc1C",
            "OC1=C(C)C=CC=C1",
        ],
        &[
            "c1ccc2[nH]ccc2c1",
            "C1=CC=C2C(=C1)C=CN2",
            "[nH]1ccc2ccccc12",
        ],
        &["O=c1cccc[nH]1", "O=C1C=CC=CN1", "N1C(=O)C=CC=C1"],
        &["c1ccc(cc1)-c1ccccc1", "C1=CC=C(C=C1)C1=CC=CC=C1"],
    ];
    let started = Instant::now();
    for spellings in fixtures {
        let first = read_smiles(spellings[0]).unwrap().id().unwrap();
        for spelling in spellings {
            let other = read_smiles(spelling)
                .unwrap_or_else(|r| panic!("{spelling}: {r}"))
                .id()
                .unwrap();
            assert_eq!(other, first, "{spelling} vs {}", spellings[0]);
        }
    }
    log.fixture(
        "cg3-11/honest/aromatic-fixtures",
        &format!("{fixtures:?}"),
        true,
        None,
        started,
    );
    log.emit();
}

/// FW-60.02c: G-VV-CG3-11's null run, on 256 fresh seeded graphs after the honest arm's 240. Each graph takes four
/// paths, each of which must give the API's id:
/// - written in perceived form and re-read;
/// - written in Kekulé form and re-read;
/// - atom-permuted, written and re-read;
/// - written, re-read and written again.
///
/// A false alarm is a different id. The planted check compares the written SMILES text instead of the id, so it must
/// raise alarms on the same paths.
#[test]
fn fw60_02c_cg3_11_null_variants_over_fresh_graphs() {
    const GRAPHS: usize = 256;
    let seed = support::master_seed(600_223);
    let mut rng = Rng::new(seed);
    let (mut variants, mut false_alarms, mut planted, mut first) =
        (0usize, 0usize, 0usize, Vec::new());
    for case in 0..GRAPHS {
        let config = if case < ALL_CLASSES.len() * 4 {
            GenConfig {
                size: SizeMode::AtMost(40),
                forced: Some(ALL_CLASSES[case % ALL_CLASSES.len()]),
            }
        } else {
            GenConfig::normal()
        };
        let graph = generate(case_seed(seed, case), &config).graph;
        let api = Molecule::perceive(graph.clone()).unwrap();
        let id = api.id().unwrap();
        let text = write_smiles(&api, AromaticForm::Perceived).unwrap().text;
        let perm = rng.permutation(graph.vertex_count());
        let permuted = Molecule::perceive(graph.relabeled(&perm).unwrap()).unwrap();
        let paths = [
            write_read(&api, AromaticForm::Perceived),
            write_read(&api, AromaticForm::Kekule),
            write_read(&permuted, AromaticForm::Perceived),
            write_read(
                &write_read(&api, AromaticForm::Perceived),
                AromaticForm::Perceived,
            ),
        ];
        for (path, molecule) in paths.iter().enumerate() {
            variants += 1;
            if molecule.id().unwrap() != id {
                false_alarms += 1;
                if first.len() < 5 {
                    first.push(format!(
                        "seed {seed} case {case} path {path}\n{}",
                        describe(api.graph())
                    ));
                }
            }
            let form = if path == 1 {
                AromaticForm::Kekule
            } else {
                AromaticForm::Perceived
            };
            let path_text = if path == 2 {
                write_smiles(&permuted, form).unwrap().text
            } else {
                write_smiles(&api, form).unwrap().text
            };
            planted += usize::from(path_text != text);
        }
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-CG3-11\"],\"graphs\":{GRAPHS},\"variants\":{variants},\
         \"false_alarms\":{false_alarms},\"planted_text_alarms\":{planted}}}"
    );
    assert_eq!(false_alarms, 0, "{first:#?}");
    assert!(planted > 0, "the text check raised no alarm");
}
