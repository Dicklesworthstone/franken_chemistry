//! BD-041.10: the exact simplex closure and the index ratio of a 32-slot recipe against the ≤ 20 µs TARGET (§46.4,
//! basis "i128 rational ops"; the plan calibrates the TARGET at M1).
//!
//! Two kernels, each timed per repetition. `closure` is `FormulationSpec::from_amounts` (slot checks, identity
//! merging, the feed `ExactSimplex` and its `BasisStep` receipt). `index` is the index ratio r over the same 32 slots:
//! the exact OH equivalents of 31 polyol slots summed, then `achieved_index` for the isocyanate slot. Before any
//! timing the recipe must close (the feed fractions sum to exactly one and two closures give one `FormulationId`) and
//! r must repeat, so a refusal is never what is timed.
//!
//! Harness: `xtask bench` (§46.4, under `fchem-vv`) does not exist at this revision, so this is a std-only bench
//! target. Each kernel writes one §56.0 line (stage `formulation/bench/closure`) with its median, spread (p10–p90),
//! p99, the machine and a host-topology hash; then one `BENCH-RECORD` JSON line (value, artefact digest, commit,
//! date) is printed for `docs/delivery/bench/BD-041_closure.json`. A TARGET miss is printed and logged, not failed:
//! the bead stays open (its [U] default).
//!
//! What green does NOT prove: the TARGET on any host other than the one that ran it, on recipes the generator does
//! not produce (32 molecule slots, gram amounts at micro-gram resolution, integer OH numbers), or for `compile`
//! (cards, both balances and receipts).
//!
//! Environment: `FCHEM_BENCH_REPS` (default 10000), `FCHEM_TEST_SEED`, `FCHEM_GIT_REV`, `FCHEM_RUN_ID`.

#[path = "../tests/support/mod.rs"]
mod support;

use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::basis::FEED;
use fchem_formulation::equivalents::{achieved_index, eq_oh};
use fchem_formulation::{
    BasisDecl, FormulationSpec, IngredientRef, NcoContent, OhNumber, QuantityInput, Role, Slot,
};
use fchem_molgraph::{MoleculeId, read_smiles};
use std::collections::BTreeMap;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use support::{Input, Log, Rng, digest, input_of, json_str};

const SLOTS: usize = 32;
const TARGET_US: f64 = 20.0;
const SOURCE: &str = include_str!("closure.rs");

struct Recipe {
    slots: BTreeMap<String, Slot>,
    amounts: BTreeMap<String, Rational>,
    polyols: Vec<(Rational, OhNumber)>,
    isocyanate_g: Rational,
    nco: NcoContent,
}

fn recipe(seed: u64) -> Recipe {
    let mut rng = Rng::new(seed);
    let (mut slots, mut amounts, mut polyols) = (BTreeMap::new(), BTreeMap::new(), Vec::new());
    for index in 0..SLOTS {
        let name = format!("s{index:02}");
        let molecule = read_smiles(&format!("C{}O", "C".repeat(index))).expect("generator SMILES");
        let id = MoleculeId::of(&molecule).expect("molecule id");
        let role = if index + 1 == SLOTS {
            Role::Isocyanate
        } else {
            Role::Polyol
        };
        slots.insert(
            name.clone(),
            Slot::new(IngredientRef::Molecule(id), role, None, None).expect("slot"),
        );
        // 1 g to about 1 kg at micro-gram resolution: one shared denominator, so sums stay far inside i128.
        let micrograms = 1_000_000 + (rng.next_u64() % 1_000_000_000) as i128;
        let mass = Rational::new(micrograms, 1_000_000).expect("amount");
        amounts.insert(name, mass);
        if role == Role::Polyol {
            let oh = Rational::integer(28 + (rng.next_u64() % 573) as i128);
            polyols.push((mass, OhNumber::new(QuantityInput::command(oh)).expect("OH")));
        }
    }
    let isocyanate_g = amounts[&format!("s{:02}", SLOTS - 1)];
    let nco =
        NcoContent::new(QuantityInput::command(Rational::new(218, 10).expect("NCO"))).expect("NCO");
    Recipe {
        slots,
        amounts,
        polyols,
        isocyanate_g,
        nco,
    }
}

fn close(r: &Recipe) -> FormulationSpec {
    FormulationSpec::from_amounts(r.slots.clone(), r.amounts.clone(), BasisDecl::MassGrams)
        .expect("closes")
}

fn index(r: &Recipe) -> RationalInterval {
    let mut total = RationalInterval::point(Rational::ZERO);
    for (mass, oh) in &r.polyols {
        total = total
            .checked_add(eq_oh(*mass, oh).expect("eq_oh").value)
            .expect("sum");
    }
    achieved_index(r.isocyanate_g, &r.nco, total)
        .expect("index")
        .value
}

/// (p10, p50, p90, p99) in microseconds.
fn percentiles(mut samples: Vec<f64>) -> [f64; 4] {
    samples.sort_by(f64::total_cmp);
    let at = |q: usize| samples[(samples.len() * q / 100).min(samples.len() - 1)];
    [at(10), at(50), at(90), at(99)]
}

fn time(reps: usize, mut kernel: impl FnMut()) -> [f64; 4] {
    for _ in 0..reps.min(100) {
        kernel();
    }
    let mut samples = Vec::with_capacity(reps);
    for _ in 0..reps {
        let t = Instant::now();
        kernel();
        samples.push(t.elapsed().as_secs_f64() * 1e6);
    }
    percentiles(samples)
}

fn main() {
    let started = Instant::now();
    let seed = support::master_seed(0x0BD0_4110);
    let reps: usize = std::env::var("FCHEM_BENCH_REPS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(10_000);
    let r = recipe(seed);

    // Sanity before timing: exact closure, a reproducible identity and a reproducible index.
    let (first, second) = (close(&r), close(&r));
    let sum = first
        .basis(FEED)
        .expect("feed basis")
        .fractions()
        .values()
        .try_fold(Rational::ZERO, |s, v| s.checked_add(*v))
        .expect("sum");
    let r_value = index(&r);
    assert!(
        sum == Rational::ONE && first.id() == second.id() && r_value == index(&r),
        "sanity failed, no timing recorded: seed {seed} sum {sum} r {r_value}"
    );

    let kernels = [
        (
            "closure",
            time(reps, || {
                std::hint::black_box(close(&r));
            }),
        ),
        (
            "index",
            time(reps, || {
                std::hint::black_box(index(&r));
            }),
        ),
    ];
    let cores = std::thread::available_parallelism().map_or(0, |n| n.get());
    let machine = format!(
        "{}-{}-{cores}cpu",
        std::env::consts::ARCH,
        std::env::consts::OS
    );
    let topology = digest(machine.as_bytes());
    let artefact = digest(SOURCE.as_bytes());

    let mut log = Log::new("bench_closure.jsonl", "BD-041.10");
    let mut record_kernels = Vec::new();
    for (kernel, [p10, p50, p90, p99]) in kernels {
        let met = p50 <= TARGET_US;
        log.record(
            "formulation/bench/closure",
            vec![
                ("seed".to_owned(), Input::Seed(seed)),
                (
                    "record".to_owned(),
                    input_of(&format!(
                        "seed={seed};slots={SLOTS};reps={reps};kernel={kernel}"
                    )),
                ),
                ("artefact".to_owned(), Input::Digest(artefact.clone())),
            ],
            vec![
                ("kernel".to_owned(), json_str(kernel)),
                ("metric".to_owned(), json_str("p50_us")),
                ("value".to_owned(), format!("{p50:.3}")),
                ("p10_us".to_owned(), format!("{p10:.3}")),
                ("p90_us".to_owned(), format!("{p90:.3}")),
                ("p99_us".to_owned(), format!("{p99:.3}")),
                ("target_us".to_owned(), format!("{TARGET_US:.1}")),
                ("target_met".to_owned(), met.to_string()),
                ("slots".to_owned(), SLOTS.to_string()),
                ("reps".to_owned(), reps.to_string()),
                ("machine".to_owned(), json_str(&machine)),
                ("host_topology_blake3".to_owned(), json_str(&topology)),
            ],
            "PASS",
            None,
            started,
        );
        record_kernels.push(format!(
            "{}:{{\"p50_us\":{p50:.3},\"p10_us\":{p10:.3},\"p90_us\":{p90:.3},\"p99_us\":{p99:.3},\"target_met\":{met}}}",
            json_str(kernel)
        ));
        println!(
            "{kernel} {SLOTS} slots: p50 {p50:.3} us (p10 {p10:.3}, p90 {p90:.3}, p99 {p99:.3}), TARGET {TARGET_US} us {}",
            if met {
                "met"
            } else {
                "MISSED (reported, not failed)"
            }
        );
    }
    log.emit();
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    println!(
        "BENCH-RECORD {{\"schema\":\"fchem.bench-record.v1\",\"bead\":\"BD-041.10\",\"benchmark\":\"closure\",\"basis\":\"i128 rational ops\",\"target_us\":{TARGET_US:.1},\"slots\":{SLOTS},\"reps\":{reps},\"seed\":{seed},\"kernels\":{{{}}},\"machine\":{},\"host_topology_blake3\":{},\"artefact\":\"crates/fchem-formulation/benches/closure.rs\",\"artefact_blake3\":{},\"git_rev\":{},\"date_utc\":{}}}",
        record_kernels.join(","),
        json_str(&machine),
        json_str(&topology),
        json_str(&artefact),
        json_str(&support::git_rev()),
        json_str(&support::rfc3339_utc(secs)),
    );
}
