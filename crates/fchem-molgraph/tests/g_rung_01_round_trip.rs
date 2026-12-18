//! BD-036.10, G-RUNG-01 round-trip clause: graph → SMILES → graph preserves `MoleculeId`.
//!
//! Honest arm: over seeded generated graphs (every feature class forced at least once,
//! then mixed), perceive, write, re-read: the id is unchanged, with full class coverage.
//! Planted arms: the isotope-dropping and the kekulizing writers each fail the same check
//! on every graph carrying the field they lose. Green does NOT prove the rest of G-RUNG-01
//! (its other clauses belong to other beads) or that the writer is canonical.

mod support;

use fchem_molgraph::{AromaticForm, Molecule, MoleculeId, read_smiles, write_smiles};
use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use support::generator::{ALL_CLASSES, Class, GenConfig, SizeMode, case_seed, generate};
use support::planted::{write_dropping_isotopes, write_kekulized_case};
use support::{Log, describe};

/// Round-trip through a writer; `Err` describes the failure (refusal or changed id).
fn round_trip(
    molecule: &Molecule,
    writer: impl Fn(&Molecule) -> Result<String, String>,
) -> Result<MoleculeId, String> {
    let id = molecule.id().map_err(|r| r.to_string())?;
    let text = writer(molecule).map_err(|e| format!("writer failed: {e}"))?;
    let back = read_smiles(&text).map_err(|r| format!("{text:?} refused: {r}"))?;
    let back_id = back.id().map_err(|r| r.to_string())?;
    if back_id == id {
        Ok(id)
    } else {
        Err(format!("{text:?}: id {id} became {back_id}"))
    }
}

fn honest(molecule: &Molecule) -> Result<String, String> {
    write_smiles(molecule, AromaticForm::Perceived)
        .map(|o| o.text)
        .map_err(|e| e.to_string())
}

/// A case still running after this long is named on stderr (shown with `--nocapture`, or
/// on failure), so a stalled case identifies itself before a wall timeout kills the run.
const SLOW_CASE: Duration = Duration::from_secs(60);

/// The case in progress: index, start time and graph description.
type Current = Mutex<Option<(usize, Instant, String)>>;

/// Reports the case in progress once it passes `SLOW_CASE`; stops when `done` is set.
fn watchdog(seed: u64, current: &Current, done: &AtomicBool) {
    let mut reported = None;
    while !done.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(500));
        let guard = current.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((case, start, graph)) = guard.as_ref()
            && start.elapsed() > SLOW_CASE
            && reported != Some(*case)
        {
            eprintln!(
                "g-rung-01 seed {seed} case {case} has been running for over {} s: {graph}",
                SLOW_CASE.as_secs()
            );
            reported = Some(*case);
        }
    }
}

/// Sets `done` when dropped, so the watchdog stops even if the arm panics.
struct StopOnDrop<'a>(&'a AtomicBool);

impl Drop for StopOnDrop<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

#[test]
fn g_rung_01_honest_round_trip_preserves_id_with_full_coverage() {
    let seed = support::master_seed(0x6_0001);
    let current: Current = Mutex::new(None);
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| watchdog(seed, &current, &done));
        let _stop = StopOnDrop(&done);
        honest_arm(seed, &current);
    });
}

fn honest_arm(seed: u64, current: &Current) {
    let mut log = Log::new("g_rung_01_honest.jsonl", "BD-036.10");
    let cases = 400;
    let started = Instant::now();
    let mut covered: BTreeSet<Class> = BTreeSet::new();
    let mut slowest = (0, Duration::ZERO);
    for case in 0..cases {
        let config = match ALL_CLASSES.get(case) {
            Some(class) => GenConfig {
                size: SizeMode::AtMost(40),
                forced: Some(*class),
            },
            None => GenConfig::normal(),
        };
        let generated = generate(case_seed(seed, case), &config);
        let case_started = Instant::now();
        *current.lock().unwrap_or_else(|e| e.into_inner()) =
            Some((case, case_started, describe(&generated.graph)));
        covered.extend(generated.classes.iter().copied());
        let molecule = Molecule::perceive(generated.graph.clone()).unwrap();
        if let Err(problem) = round_trip(&molecule, honest) {
            panic!(
                "seed {seed} case {case}: {problem}\n{}",
                describe(molecule.graph())
            );
        }
        // The written-and-re-read text also survives the Kekulé form.
        let kekule = |m: &Molecule| {
            write_smiles(m, AromaticForm::Kekule)
                .map(|o| o.text)
                .map_err(|e| e.to_string())
        };
        if generated.classes.contains(&Class::Aromatic)
            && let Err(problem) = round_trip(&molecule, kekule)
        {
            panic!(
                "seed {seed} case {case} (Kekulé form): {problem}\n{}",
                describe(molecule.graph())
            );
        }
        if case_started.elapsed() > slowest.1 {
            slowest = (case, case_started.elapsed());
        }
    }
    eprintln!(
        "g-rung-01 seed {seed}: {cases} cases in {} ms; slowest case {} took {} ms",
        started.elapsed().as_millis(),
        slowest.0,
        slowest.1.as_millis()
    );
    let missing: Vec<&str> = ALL_CLASSES
        .iter()
        .filter(|c| !covered.contains(c))
        .map(|c| c.name())
        .collect();
    let ok = missing.is_empty();
    log.property("g-rung-01-round-trip/honest", seed, cases, ok, started);
    log.emit();
    assert!(ok, "seed {seed}: class coverage incomplete: {missing:?}");
}

/// Run a planted writer over graphs forced to carry `class`; every one must be caught.
fn planted_arm(class: Class, writer: fn(&Molecule) -> Option<String>, seed: u64) -> (usize, usize) {
    let cases = 40;
    let mut caught = 0;
    for case in 0..cases {
        let generated = generate(
            case_seed(seed, case),
            &GenConfig {
                size: SizeMode::AtMost(40),
                forced: Some(class),
            },
        );
        let molecule = Molecule::perceive(generated.graph).unwrap();
        assert!(
            round_trip(&molecule, honest).is_ok(),
            "seed {seed} case {case}: the honest control failed"
        );
        let planted = |m: &Molecule| writer(m).ok_or_else(|| "no text".to_owned());
        if round_trip(&molecule, planted).is_err() {
            caught += 1;
        }
    }
    (caught, cases)
}

#[test]
fn g_rung_01_planted_isotope_dropping_writer_is_caught() {
    let mut log = Log::new("g_rung_01_planted_isotopes.jsonl", "BD-036.10");
    let seed = support::master_seed(0x6_0002);
    let started = Instant::now();
    let (caught, cases) = planted_arm(Class::Isotopes, write_dropping_isotopes, seed);
    // The gate fails on the planted writer: every isotope-bearing graph is caught.
    let gate_fails = caught == cases;
    log.property(
        "g-rung-01-round-trip/planted-isotope-dropping",
        seed,
        cases,
        gate_fails,
        started,
    );
    log.emit();
    assert!(
        gate_fails,
        "seed {seed}: the isotope-dropping writer escaped on {} of {cases} graphs",
        cases - caught
    );
}

#[test]
fn g_rung_01_planted_kekulizing_writer_is_caught() {
    let mut log = Log::new("g_rung_01_planted_kekulizing.jsonl", "BD-036.10");
    let seed = support::master_seed(0x6_0003);
    let started = Instant::now();
    let (caught, cases) = planted_arm(Class::Aromatic, write_kekulized_case, seed);
    let gate_fails = caught == cases;
    log.property(
        "g-rung-01-round-trip/planted-kekulizing",
        seed,
        cases,
        gate_fails,
        started,
    );
    log.emit();
    assert!(
        gate_fails,
        "seed {seed}: the kekulizing writer escaped on {} of {cases} graphs",
        cases - caught
    );
}

#[test]
fn planted_writers_change_known_fixtures() {
    // Direct evidence of what each plant does to one fixture.
    let isotopic = read_smiles("[13CH3]CO").unwrap();
    assert_eq!(
        write_dropping_isotopes(&isotopic).as_deref(),
        Some("[CH3]CO")
    );
    let benzene = read_smiles("c1ccccc1").unwrap();
    assert_eq!(write_kekulized_case(&benzene).as_deref(), Some("C1CCCCC1"));
}

/// FW-60.02c: G-RUNG-01's null run, on 1,024 fresh seeded graphs. Every feature class is forced first, then mixed.
/// Each graph is perceived, written and re-read, and its id must not change. Aromatic graphs also take the Kekulé
/// form. A false alarm is a refusal or a changed id. The planted isotope-dropping and kekulizing writers must fail on
/// every graph that carries the field each one loses, among the same graphs.
#[test]
fn fw60_02c_g_rung_01_null_variants_over_fresh_graphs() {
    const GRAPHS: usize = 1_024;
    let seed = support::master_seed(600_224);
    let kekule = |m: &Molecule| {
        write_smiles(m, AromaticForm::Kekule)
            .map(|o| o.text)
            .map_err(|e| e.to_string())
    };
    let (mut variants, mut false_alarms, mut first) = (0usize, 0usize, Vec::new());
    let (mut planted_applicable, mut planted_alarms) = (0usize, 0usize);
    for case in 0..GRAPHS {
        let config = match ALL_CLASSES.get(case) {
            Some(class) => GenConfig {
                size: SizeMode::AtMost(40),
                forced: Some(*class),
            },
            None => GenConfig::normal(),
        };
        let generated = generate(case_seed(seed, case), &config);
        let molecule = Molecule::perceive(generated.graph.clone()).unwrap();
        let aromatic = generated.classes.contains(&Class::Aromatic);
        let mut results = vec![round_trip(&molecule, honest)];
        if aromatic {
            results.push(round_trip(&molecule, kekule));
        }
        for result in results {
            variants += 1;
            if let Err(problem) = result {
                false_alarms += 1;
                if first.len() < 5 {
                    first.push(format!(
                        "seed {seed} case {case}: {problem}\n{}",
                        describe(molecule.graph())
                    ));
                }
            }
        }
        for (class, writer) in [
            (
                Class::Isotopes,
                write_dropping_isotopes as fn(&Molecule) -> Option<String>,
            ),
            (Class::Aromatic, write_kekulized_case),
        ] {
            if generated.classes.contains(&class) {
                planted_applicable += 1;
                let planted = |m: &Molecule| writer(m).ok_or_else(|| "no text".to_owned());
                planted_alarms += usize::from(round_trip(&molecule, planted).is_err());
            }
        }
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-RUNG-01\"],\"graphs\":{GRAPHS},\"variants\":{variants},\
         \"false_alarms\":{false_alarms},\"planted_applicable\":{planted_applicable},\"planted_alarms\":{planted_alarms}}}"
    );
    assert_eq!(false_alarms, 0, "{first:#?}");
    assert_eq!(
        planted_alarms, planted_applicable,
        "a planted writer passed a graph carrying its field"
    );
}
