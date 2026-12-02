//! BD-030.09: a fixture closure over the committed `data/journeys/j-b-01-network/` inputs through `enter` and
//! `run_bounded` (by `run_attempt`), with one injected retry: the first attempt is cancelled by a zero step budget
//! and the retry completes, and both charge the one `LineageId` the journey's inputs define.
//!
//! Green proves a retry is charged to the same lineage as the attempt it retries, that the lineage's wall is the union
//! of both attempts' intervals and only grows, and that the core grant (in `budget.cores`) and the attempt records are
//! logged in §56.0 lines. It does not run the J0-network stage (BD-065), the kernel is a checksum over the input
//! bytes, and the accounting is in-process (cooperative), not an OS boundary.

mod common;

use asupersync::{Budget, Cx, Outcome};
use common::Case;
use common::journey::load;
use fchem_runtime::currency::accounting::union_measure;
use fchem_runtime::currency::allocator::{Allocator, AttemptKind, AttemptOutcome};
use fchem_runtime::currency::{ClockPrecision, Currency};
use fchem_runtime::lineage::{RunEstimate, admit, run_attempt};
use fchem_runtime::profile::RuntimeProfile;
use fchem_runtime::{RULE_1_1, RuntimeConfig, enter};

fn checksum(cp: &mut dyn fchem_runtime::Checkpoint, bytes: &[u8]) -> Option<u64> {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for block in bytes.chunks(256) {
        cp.checkpoint().ok()?;
        for b in block {
            h = (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    Some(h)
}

#[test]
fn j_b_01_one_retry_charges_one_lineage() {
    common::bounded(
        "j_b_01_one_retry_charges_one_lineage",
        common::TEST_LIMIT,
        || {
            let load_case = Case::new("BD-030.09", "lineage/load");
            let j = load(&load_case);
            let env = j.envelope.meet(RULE_1_1);
            let l = j.lineage();
            let alloc = Allocator::new();
            alloc.open_lineage(l, env, ClockPrecision::MILLISECOND);
            let all: Vec<u8> = j
                .files
                .iter()
                .flat_map(|(_, b)| b.iter().copied())
                .collect();
            let estimate = RunEstimate {
                wall: std::time::Duration::from_secs(5),
                mem_bytes: env.mem_bytes,
                cores: env.cores,
            };
            let mut lines = Vec::new();
            let mut walls = Vec::new();
            for (k, (kind, budget)) in [
                (AttemptKind::First, Budget::INFINITE.with_cost_quota(0)),
                (AttemptKind::Retry, Budget::INFINITE),
            ]
            .into_iter()
            .enumerate()
            {
                let mut case = j
                    .inputs(
                        Case::new("BD-030.09", format!("lineage/attempt/{}", kind.name()))
                            .journey(j.id.clone()),
                    )
                    .grant(env.wall, env.cores);
                let share = admit(&alloc, l, &estimate);
                let Ok(share) = share else {
                    case.check(false, "admitted", format!("{share:?}"), None);
                    unreachable!()
                };
                let ran = enter(
                    RuntimeConfig::with_profile(RuntimeProfile::m0("j-b-01-lineage", 1)),
                    async |cx: &Cx| match run_attempt(
                        cx,
                        &alloc,
                        l,
                        kind,
                        share,
                        budget,
                        |cp, _kb| checksum(cp, &all),
                    ) {
                        Ok(v) => Outcome::Ok(v),
                        Err(e) => Outcome::Err(e.into()),
                    },
                );
                let Outcome::Ok((outcome, record)) = ran else {
                    case.check(false, "an attempt record", format!("{ran:?}"), None);
                    unreachable!()
                };
                let expected = if k == 0 {
                    AttemptOutcome::Cancelled
                } else {
                    AttemptOutcome::Completed
                };
                case.check(
                    record.outcome == expected && record.lineage == l,
                    format!("{expected:?} on the journey's lineage"),
                    format!("{:?} {outcome:?}", record.outcome),
                    None,
                );
                let wall = alloc
                    .contract(l)
                    .map(|c| c.charge(Currency::ElapsedWall).value);
                walls.push((record.interval, wall));
                case.field("attempt", record.to_json());
                case.field("lineage", format!("\"b3:{}\"", l.0.to_hex()));
                lines.push(case.pass(None));
            }
            let mut case = j
                .inputs(Case::new("BD-030.09", "lineage/total").journey(j.id.clone()))
                .grant(env.wall, env.cores);
            let records = alloc.attempts(l).unwrap_or_default();
            let union = union_measure(records.iter().map(|r| r.interval));
            let total = alloc
                .contract(l)
                .map(|c| c.charge(Currency::ElapsedWall).value);
            case.check(
                records.len() == 2
                    && records.iter().all(|r| r.lineage == l)
                    && records[1].kind == AttemptKind::Retry
                    && total == Ok(union)
                    && walls
                        .windows(2)
                        .all(|w| matches!((&w[0].1, &w[1].1), (Ok(a), Ok(b)) if a <= b)),
                "both attempts on one lineage; total = union of their intervals; never decreasing",
                format!("{records:?} total {total:?} union {union}"),
                None,
            );
            if let Ok(c) = alloc.contract(l) {
                case.field("contract", c.to_json());
                case.field("charges", c.charges().to_json());
            }
            case.pass(None);
            assert_eq!(lines.len(), 2);
        },
    );
}
