//! BD-036.15: p50 of graph → `MoleculeId` against the ≤ 1 ms TARGET at 200 heavy atoms.
//!
//! Harness: `xtask bench` (§46.4, under `fchem-vv`) does not exist at this revision, so this
//! is the bead's fail-closed fallback: a std-only bench target writing the same fields as
//! §56.0 JSON lines. Workload per repetition: perceive a fresh copy of the graph (H folding,
//! kekulization, resonance perception) and compute its `MoleculeId` (stereo classification,
//! canonical labelling, §30.1 encoding, BLAKE3). Before any timing, every graph's id must be
//! equal across two computations and every graph must hold at most 200 heavy atoms, so a
//! size-cap refusal is never what is timed. A TARGET miss is printed, not failed: the plan
//! calibrates the TARGET at M1 (§46.4). Green does NOT prove the TARGET on any host other
//! than the one that ran it, nor on graphs the generator does not produce.
//!
//! Environment: `FCHEM_BENCH_REPS` (default 1000 per graph), `FCHEM_TEST_SEED`,
//! `FCHEM_GIT_REV`, `FCHEM_RUN_ID`, `FCHEM_HOST_CLASS`.

#[path = "../tests/support/mod.rs"]
mod support;

use fchem_molgraph::{MolGraph, Molecule, SIZE_CAP_HEAVY_ATOMS};
use std::io::Write as _;
use std::time::Instant;
use support::generator::{GenConfig, SizeMode, case_seed, generate};
use support::{Input, LogLine, input_digest, json_str};

const SIZES: [usize; 4] = [50, 100, 150, 200];
const GRAPHS_PER_SIZE: usize = 5;
const TARGET_MS: f64 = 1.0;

/// Seeded graphs whose heavy-atom count is in `(size - 10, size]`.
fn graphs_near(size: usize, seed: u64) -> Vec<(u64, MolGraph)> {
    let mut out = Vec::new();
    let mut case = 0;
    while out.len() < GRAPHS_PER_SIZE {
        let case_seed = case_seed(seed ^ size as u64, case);
        let generated = generate(
            case_seed,
            &GenConfig {
                size: SizeMode::Target(size - 9),
                forced: None,
            },
        );
        if generated.heavy <= size && generated.heavy > size - 10 {
            out.push((case_seed, generated.graph));
        }
        case += 1;
        assert!(
            case < 100_000,
            "no graph near {size} heavy atoms after 100000 seeds"
        );
    }
    out
}

fn identity(graph: &MolGraph) -> [u8; 32] {
    *Molecule::perceive(graph.clone())
        .unwrap()
        .id()
        .unwrap()
        .as_bytes()
}

fn main() {
    let seed = support::master_seed(0x0BD0_3615);
    let reps: usize = std::env::var("FCHEM_BENCH_REPS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1000);
    let cores = std::thread::available_parallelism().map_or(0, |n| n.get());
    let machine = format!(
        "{}-{}-{cores}cpu",
        std::env::consts::ARCH,
        std::env::consts::OS
    );
    let host_class = std::env::var("FCHEM_HOST_CLASS").unwrap_or_else(|_| "unrecorded".to_owned());
    let mut lines = Vec::new();
    let mut summary = Vec::new();
    let mut p50_at_cap = f64::NAN;
    for size in SIZES {
        let started = Instant::now();
        let graphs = graphs_near(size, seed);
        // Sanity before timing: deterministic ids and no graph above the cap.
        for (index, (graph_seed, graph)) in graphs.iter().enumerate() {
            let heavy = graph.heavy_atom_count();
            let (first, second) = (identity(graph), identity(graph));
            assert!(
                heavy <= SIZE_CAP_HEAVY_ATOMS && first == second,
                "sanity failed, no timing recorded: seed {graph_seed} index {index} heavy {heavy} ids {first:02x?} {second:02x?}"
            );
        }
        let mut samples = Vec::with_capacity(graphs.len() * reps);
        for (_, graph) in &graphs {
            for _ in 0..reps.min(50) {
                std::hint::black_box(identity(graph));
            }
            for _ in 0..reps {
                let copy = graph.clone();
                let t = Instant::now();
                let id = Molecule::perceive(copy).unwrap().id().unwrap();
                samples.push(t.elapsed().as_secs_f64() * 1e3);
                std::hint::black_box(id);
            }
        }
        samples.sort_by(f64::total_cmp);
        let p50 = samples[samples.len() / 2];
        if size == 200 {
            p50_at_cap = p50;
        }
        let heavy: Vec<usize> = graphs.iter().map(|(_, g)| g.heavy_atom_count()).collect();
        let seeds: Vec<String> = graphs.iter().map(|(s, _)| s.to_string()).collect();
        let record = format!(
            "seed={seed};size={size};reps={reps};graphs={}",
            seeds.join(",")
        );
        // PASS records a sanity-checked measurement; the TARGET disposition is a payload
        // field, because a TARGET miss is reported, not failed (§46.4).
        let line = LogLine::now(
            "BD-036.15",
            None,
            format!("bench-canonical-identity-{size}"),
            vec![
                ("seed".to_owned(), Input::Seed(seed)),
                ("graphs".to_owned(), input_digest(&record)),
            ],
            vec![
                ("heavy_atoms".to_owned(), format!("{heavy:?}")),
                ("reps_per_graph".to_owned(), reps.to_string()),
                (
                    "kernel".to_owned(),
                    json_str("fchem_molgraph::perceive+MoleculeId"),
                ),
                ("metric".to_owned(), json_str("p50_ms")),
                ("value".to_owned(), format!("{p50}")),
                ("target_ms".to_owned(), format!("{TARGET_MS}")),
                ("target_met".to_owned(), (p50 <= TARGET_MS).to_string()),
                ("machine".to_owned(), json_str(&machine)),
                ("host_class".to_owned(), json_str(&host_class)),
                (
                    "harness".to_owned(),
                    json_str("std-only bench target (xtask bench absent)"),
                ),
            ],
            "PASS",
            None,
            started,
        );
        let problems: Vec<String> = line
            .violations()
            .into_iter()
            .filter(|v| !v.starts_with("git_rev "))
            .collect();
        assert!(
            problems.is_empty(),
            "bench log line breaks LOG_SCHEMA: {problems:?}"
        );
        let line = line.render();
        println!("{line}");
        lines.push(line);
        summary.push(format!("{size}: p50 {p50:.4} ms (heavy {heavy:?})"));
    }
    let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
    let digest = fs_blake3::hash_bytes(text.as_bytes()).to_hex();
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("bd036_15_bench.jsonl");
    std::fs::File::create(&path)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .expect("write bench log");
    for row in &summary {
        println!("{row}");
    }
    let verdict = if p50_at_cap <= TARGET_MS {
        "met"
    } else {
        "missed"
    };
    println!(
        "200 heavy atoms: p50 {p50_at_cap:.4} ms against the {TARGET_MS} ms TARGET: {verdict}"
    );
    if verdict == "missed" {
        println!("TARGET missed: {p50_at_cap:.4} ms");
    }
    println!("log {} blake3 {digest}", path.display());
}
