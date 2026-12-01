//! BD-052.05: corpus seal recompute against the ≤ 1 s TARGET (§46.4; calibrated at M1).
//!
//! This is a measurement record, not a pass/fail gate on time: the test asserts that every recompute succeeds and
//! gives the same digest, and logs median, min and max over 10 warm runs. The record is compared with the TARGET in
//! the bead comment. Run it in release for the record:
//! `cargo test --release -j 1 --locked -p fchem-packs --test seal_bench -- --nocapture`.
//!
//! Green does NOT prove: the TARGET at a future chemdb size, or on a host other than the rch worker that ran it. The
//! current data/chemdb holds no packs, so the "current size" arm measures an empty partition; the synthetic arm is
//! there so the number means something.

mod support;

use fchem_packs::emit::place;
use fchem_packs::licence::LicenseTier;
use fchem_packs::seal::{Partition, SealedCorpus};
use std::path::Path;
use std::time::{Duration, Instant};
use support::{
    Line, Rng, b3, b3_of, emit, json_str, material, measured, random_scalars, request, scratch,
    tree, workspace,
};

const RUNS: usize = 10;

fn measure(root: &Path) -> (Vec<Duration>, [u8; 32], usize) {
    let warm = SealedCorpus::scan(root, Partition::Root).expect("warm-up scan");
    let mut times = Vec::new();
    for _ in 0..RUNS {
        let t = Instant::now();
        let corpus = SealedCorpus::scan(root, Partition::Root).expect("scan");
        times.push(t.elapsed());
        assert_eq!(
            corpus.digest, warm.digest,
            "the seal is stable across recomputes"
        );
    }
    times.sort();
    (times, warm.digest, warm.packs.len())
}

fn ms(d: Duration) -> String {
    format!("{:.3}", d.as_secs_f64() * 1e3)
}

/// Bytes on disk under the partition, every file counted.
fn corpus_bytes(root: &Path) -> usize {
    tree(root).values().map(Vec::len).sum()
}

/// The summary comparison with the ≤ 1 s TARGET (a record, never an assertion).
fn within_target(times: &[Duration]) -> &'static str {
    if times[RUNS / 2] <= Duration::from_secs(1) {
        "true"
    } else {
        "false"
    }
}

#[test]
fn seal_recompute_record() {
    let started = Instant::now();
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let mut lines = Vec::new();

    let chemdb = workspace().join("data/chemdb");
    let (times, digest, packs) = measure(&chemdb);
    println!(
        "current data/chemdb: {packs} packs, median {} ms",
        ms(times[RUNS / 2])
    );
    lines.push(
        Line::check("BD-052.05", "seal-bench/current-chemdb", started)
            .input("seal", b3_of(&digest))
            .extra("packs", packs.to_string())
            .extra("corpus_bytes", corpus_bytes(&chemdb).to_string())
            .extra("median_within_target", within_target(&times).to_owned())
            .extra("median_ms", ms(times[RUNS / 2]))
            .extra("min_ms", ms(times[0]))
            .extra("max_ms", ms(times[RUNS - 1]))
            .extra("runs", RUNS.to_string())
            .extra("profile", json_str(profile))
            .extra("target_s", "1".to_owned())
            .render(),
    );

    let synthetic = scratch("seal-bench").join("data/chemdb");
    let mut rng = Rng::new(0x5eed_0052_0050);
    for i in 0..256 {
        let id = format!("fchem-bench-p{i:03}");
        let m = material(
            &id,
            &format!("bench source {i}"),
            "CC-BY-4.0",
            &random_scalars(&mut rng),
        );
        let pack = fchem_packs::emit::emit(&request(
            &id,
            m,
            measured(5),
            LicenseTier::OpenRedistributable,
        ))
        .expect("emit");
        place(&pack, &synthetic).expect("place");
    }
    let (times, digest, packs) = measure(&synthetic);
    assert_eq!(packs, 256);
    println!(
        "synthetic: {packs} packs, median {} ms, min {}, max {}",
        ms(times[RUNS / 2]),
        ms(times[0]),
        ms(times[RUNS - 1])
    );
    lines.push(
        Line::check("BD-052.05", "seal-bench/synthetic-256", started)
            .input("seal", b3_of(&digest))
            .input(
                "generator",
                b3(b"seed 0x5eed00520050; 256 packs of 1-6 scalars"),
            )
            .extra("packs", packs.to_string())
            .extra("corpus_bytes", corpus_bytes(&synthetic).to_string())
            .extra("median_within_target", within_target(&times).to_owned())
            .extra("median_ms", ms(times[RUNS / 2]))
            .extra("min_ms", ms(times[0]))
            .extra("max_ms", ms(times[RUNS - 1]))
            .extra("runs", RUNS.to_string())
            .extra("profile", json_str(profile))
            .extra("target_s", "1".to_owned())
            .render(),
    );
    emit("bd052_05_bench.jsonl", &lines);
}
