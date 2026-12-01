//! BD-036.11, G-VV-CG3-01: 1,000 seeded random atom permutations per generated graph give
//! one bitwise-identical 32-byte `MoleculeId`; the PD-27 planted canonicalizer fails.
//!
//! The honest arm runs one generated graph per feature class (12 graphs, at most 40 heavy
//! atoms each) plus one 150 to 200 heavy-atom graph, 1,000 permutations each. Each graph's
//! permutations are split into 8 chunks of 125, each with its own seeded stream
//! (`case_seed(seed ^ PERMUTATION_STREAMS, graph * 8 + chunk)`), checked on up to 7
//! threads; a failure names the graph, chunk, stream, permutation and both ids, so it
//! replays alone. Green does NOT prove invariance for graphs the generator does not produce.

mod support;

use fchem_molgraph::{Molecule, MoleculeId};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use support::generator::{ALL_CLASSES, Class, GenConfig, SizeMode, case_seed, generate};
use support::planted::pd27_identity;
use support::{Log, Rng, describe};

const PERMUTATIONS: usize = 1_000;
const CHUNKS: usize = 8;
/// With the planted arm's thread running alongside, the binary stays within RULE 1.1's
/// eight cores.
const THREADS: usize = 7;
/// Separates the permutation streams from the generator seeds.
const PERMUTATION_STREAMS: u64 = 0x5045_524D;

fn permuted(molecule: &Molecule, rng: &mut Rng) -> Molecule {
    let perm = rng.permutation(molecule.graph().vertex_count());
    Molecule::perceive(molecule.graph().relabeled(&perm).unwrap()).unwrap()
}

#[test]
fn cg3_01_honest_one_thousand_permutations_give_one_id() {
    let mut log = Log::new("cg3_01_honest.jsonl", "BD-036.11");
    let seed = support::master_seed(0xC6_3001);
    let started = Instant::now();
    let mut graphs: Vec<(String, Molecule)> = ALL_CLASSES
        .iter()
        .enumerate()
        .map(|(k, class)| {
            let g = generate(
                case_seed(seed, k),
                &GenConfig {
                    size: SizeMode::AtMost(40),
                    forced: Some(*class),
                },
            );
            (
                class.name().to_string(),
                Molecule::perceive(g.graph).unwrap(),
            )
        })
        .collect();
    // One graph near the cap.
    let mut big_seed = 0;
    let big = loop {
        let g = generate(case_seed(seed ^ 0xB16, big_seed), &GenConfig::normal());
        if (150..=200).contains(&g.heavy) {
            break g;
        }
        big_seed += 1;
    };
    graphs.push((
        format!("near-cap-{}", big.heavy),
        Molecule::perceive(big.graph).unwrap(),
    ));
    let ids: Vec<MoleculeId> = graphs.iter().map(|(_, m)| m.id().unwrap()).collect();
    // Tasks are (graph, chunk); every task checks PERMUTATIONS / CHUNKS permutations.
    let next = AtomicUsize::new(0);
    let failures: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let checked: Vec<AtomicUsize> = graphs.iter().map(|_| AtomicUsize::new(0)).collect();
    let workers = THREADS.min(std::thread::available_parallelism().map_or(1, |n| n.get()));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let task = next.fetch_add(1, Ordering::Relaxed);
                    if task >= graphs.len() * CHUNKS {
                        break;
                    }
                    let (graph, chunk) = (task / CHUNKS, task % CHUNKS);
                    let (name, molecule) = &graphs[graph];
                    let stream = case_seed(seed ^ PERMUTATION_STREAMS, graph * CHUNKS + chunk);
                    let mut rng = Rng::new(stream);
                    for k in 0..PERMUTATIONS / CHUNKS {
                        let perm = rng.permutation(molecule.graph().vertex_count());
                        let other =
                            Molecule::perceive(molecule.graph().relabeled(&perm).unwrap()).unwrap();
                        let other_id = other.id().unwrap();
                        if other_id != ids[graph] {
                            failures.lock().unwrap().push(format!(
                                "seed {seed}: {name} (graph {graph}, chunk {chunk}, stream {stream}) permutation {k} {perm:?} changed the id {} -> {other_id}\n{}",
                                ids[graph],
                                describe(other.graph())
                            ));
                            return;
                        }
                        checked[graph].fetch_add(1, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    let failures = failures.into_inner().unwrap();
    for (index, (name, _)) in graphs.iter().enumerate() {
        let count = checked[index].load(Ordering::Relaxed);
        log.property(
            &format!("cg3-01/honest/{name}"),
            seed,
            count,
            count == PERMUTATIONS,
            started,
        );
    }
    log.emit();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    for (index, (name, _)) in graphs.iter().enumerate() {
        assert_eq!(
            checked[index].load(Ordering::Relaxed),
            PERMUTATIONS,
            "seed {seed}: {name} did not check every permutation"
        );
    }
}

#[test]
fn cg3_01_planted_pd27_input_order_tie_break_fails() {
    let mut log = Log::new("cg3_01_planted_pd27.jsonl", "BD-036.11");
    let seed = support::master_seed(0xC6_3002);
    let started = Instant::now();
    let mut rng = Rng::new(seed);
    let generated = generate(
        case_seed(seed, 0),
        &GenConfig {
            size: SizeMode::AtMost(40),
            forced: Some(Class::WlTied),
        },
    );
    let molecule = Molecule::perceive(generated.graph).unwrap();
    let planted = pd27_identity(&molecule);
    let honest = molecule.id().unwrap();
    let mut planted_changed = 0;
    let trials = 100;
    for _ in 0..trials {
        let other = permuted(&molecule, &mut rng);
        assert_eq!(
            other.id().unwrap(),
            honest,
            "seed {seed}: the honest control changed"
        );
        if pd27_identity(&other) != planted {
            planted_changed += 1;
        }
    }
    // The gate fails on PD-27: some permutation of the tied graph changes its hash.
    let gate_fails = planted_changed > 0;
    log.property("cg3-01/planted-pd27", seed, trials, gate_fails, started);
    log.emit();
    assert!(
        gate_fails,
        "seed {seed}: PD-27 gave one hash over {trials} permutations; the arm cannot detect it"
    );
}
