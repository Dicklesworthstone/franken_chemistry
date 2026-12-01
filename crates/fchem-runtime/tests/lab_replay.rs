//! BD-029.03: `lab::run(seed, f) -> LabReport<T>` replays under a fixed seed.
//!
//! Green proves that for the logged master seed and the 64 lab seeds drawn from it, two runs of the same
//! orchestration closure give identical reports (value, schedule hash, trace fingerprint, steps, virtual time,
//! oracle verdicts) and record their seed. It does not prove "all interleavings": a passing lab run means no
//! failure for these seeds (§42.6), and it qualifies orchestration only, not kernel numerics.

mod common;

use std::sync::{Arc, Mutex, PoisonError};

use asupersync::Cx;
use asupersync::cx::ChildRegionSpec;
use asupersync::runtime::yield_now;
use common::{Case, SplitMix64, master_seed};
use fchem_runtime::lab::{self, LabReport, LabTaskEnd};

const SEEDS: usize = 64;
const DEFAULT_MASTER: u64 = 0x1AB0_5EED_0029_0003;

/// Three tasks in a child region interleave pushes; the value is the order the lab scheduled them in.
async fn workload(cx: Cx) -> Vec<u32> {
    let order = Arc::new(Mutex::new(Vec::new()));
    let Ok(region) = cx.open_child_region(ChildRegionSpec::inherit()).await else {
        return vec![u32::MAX];
    };
    for id in 0..3u32 {
        let order = Arc::clone(&order);
        let spawned = region.cx().spawn(move |_cx| async move {
            for step in 0..4u32 {
                order
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(id * 10 + step);
                yield_now().await;
            }
        });
        if spawned.is_err() {
            return vec![u32::MAX - 1];
        }
    }
    if region.close().await.is_err() {
        return vec![u32::MAX - 2];
    }
    order.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

fn identical(a: &LabReport<Vec<u32>>, b: &LabReport<Vec<u32>>) -> bool {
    a == b
}

#[test]
fn same_seed_same_report_and_the_seed_is_recorded() {
    common::bounded(
        "same_seed_same_report_and_the_seed_is_recorded",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.03", "runtime/lab/same_seed").seed(42);
            let first = lab::run(42, workload);
            let second = lab::run(42, workload);
            case.check(first.seed == 42, "seed 42 recorded", first.seed, None);
            case.check(
                first.end == LabTaskEnd::Completed,
                "Completed",
                format!("{:?}", first.end),
                None,
            );
            case.check(
                first.value.as_ref().is_some_and(|v| v.len() == 12),
                "12 pushes",
                format!("{:?}", first.value),
                None,
            );
            case.check(
                identical(&first, &second),
                format!("{first:?}"),
                format!("{second:?}"),
                None,
            );
            case.check(
                first.passed(),
                "12 fed oracles pass",
                format!("{:?}", first.failed_oracles()),
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn replay_holds_for_64_seeds_from_the_logged_master_seed() {
    common::bounded(
        "replay_holds_for_64_seeds_from_the_logged_master_seed",
        common::TEST_LIMIT,
        || {
            let master = master_seed(DEFAULT_MASTER);
            let case = Case::new("BD-029.03", "runtime/lab/replay_property").seed(master);
            let mut rng = SplitMix64::new(master);
            let mut schedules = std::collections::BTreeSet::new();
            for n in 0..SEEDS {
                let seed = rng.next_u64();
                let first = lab::run(seed, workload);
                let second = lab::run(seed, workload);
                let ctx = format!("master {master:#x}, case {n}, lab seed {seed:#x}");
                case.check(
                    identical(&first, &second),
                    "identical reports",
                    format!("{ctx}: {first:?} vs {second:?}"),
                    None,
                );
                case.check(
                    first.passed(),
                    "12 fed oracles pass",
                    format!("{ctx}: {:?}", first.failed_oracles()),
                    None,
                );
                schedules.insert(first.schedule_hash);
            }
            // Not an acceptance item: recorded so a reader can see whether the seeds explored more than one schedule.
            println!(
                "distinct schedule hashes over {SEEDS} seeds: {}",
                schedules.len()
            );
            case.pass(None);
        },
    );
}
