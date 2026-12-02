//! BD-602.08: a fixture closure over the committed `data/journeys/j-b-01-network/` inputs through `enter` and
//! `run_bounded` (by `run_attempt`), charging all eleven §46.7 currencies to the journey's lineage and logging the
//! `ResourceContract` and the per-currency charge record beside `budget` in §56.0 lines.
//!
//! Green proves the charging path end to end on the production runtime: the lineage is the BLAKE3 of the journey's
//! input files, the attempt runs inside the journey's per-run envelope met with RULE 1.1, every currency appears in
//! the charge record, and the wall and CPU charges equal their recomputation from the attempt record (one attempt:
//! the union is its interval; CPU is its sample, or cores × interval when unobserved). It does not run the
//! J0-network stage (BD-065), the kernel is a checksum over the input bytes rather than chemistry, and every figure is
//! in-process accounting, not OS enforcement; on a dev host the CPU and RSS figures are diagnostics.

mod common;

use asupersync::{Budget, Cx, Outcome};
use common::Case;
use common::journey::load;
use fchem_runtime::currency::allocator::{Allocator, AttemptKind};
use fchem_runtime::currency::{
    CampaignEvent, ClockPrecision, Currency, StorageSink, map_partitions,
};
use fchem_runtime::lineage::{RunEstimate, admit, run_attempt};
use fchem_runtime::profile::RuntimeProfile;
use fchem_runtime::profile::reserve::ProfileReservations;
use fchem_runtime::{RULE_1_1, RuntimeConfig, enter};

/// A checksum over the bytes, one checkpoint per 256-byte block; `None` when stopped.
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
fn j_b_01_resource_contract_charges_every_currency() {
    common::bounded(
        "j_b_01_resource_contract_charges_every_currency",
        common::TEST_LIMIT,
        || {
            let load_case = Case::new("BD-602.08", "resource/load");
            let j = load(&load_case);
            let env = j.envelope.meet(RULE_1_1);
            let mut run_case = j
                .inputs(Case::new("BD-602.08", "resource/run_attempt").journey(j.id.clone()))
                .grant(env.wall, env.cores);
            let mut charge_case = j
                .inputs(Case::new("BD-602.08", "resource/charges").journey(j.id.clone()))
                .grant(env.wall, env.cores);
            let l = j.lineage();
            let alloc = Allocator::new();
            alloc.open_lineage(l, env, ClockPrecision::MILLISECOND);
            let profile = RuntimeProfile::m0("j-b-01-resource", 1);
            let reservations = ProfileReservations::open(&alloc, l, &profile);
            run_case.check(
                reservations.is_ok(),
                "profile reserved",
                format!("{reservations:?}"),
                None,
            );
            let estimate = RunEstimate {
                wall: std::time::Duration::from_secs(5),
                mem_bytes: env.mem_bytes,
                cores: env.cores,
            };
            let share = admit(&alloc, l, &estimate);
            let Ok(share) = share else {
                run_case.check(false, "admitted", format!("{share:?}"), None);
                unreachable!()
            };
            let all: Vec<u8> = j
                .files
                .iter()
                .flat_map(|(_, b)| b.iter().copied())
                .collect();
            let index = j.target_index;
            let ran = enter(RuntimeConfig::with_profile(profile), async |cx: &Cx| {
                let r = run_attempt(
                    cx,
                    &alloc,
                    l,
                    AttemptKind::First,
                    share,
                    Budget::INFINITE,
                    |cp, kb| {
                        // The runnable thread is the profile's one worker, charged when the reservations opened.
                        let _ = alloc.with_contract(l, |c| {
                            c.meter_bandwidth(u64::from(share.cores) * 100, 100);
                            if let Ok(map) = map_partitions(4, share.runnable_threads) {
                                c.record_partitions(&map);
                            }
                        });
                        let lease = cp.arena().and_then(|a| a.try_alloc(all.len() as u64).ok());
                        let sum = checksum(cp, &all).map(|h| h ^ u64::from(index));
                        drop(lease);
                        let _ = alloc.with_contract(l, |c| {
                            c.record_storage(StorageSink::Scratch, 8);
                            let _ = c.spend_campaign(CampaignEvent::Attempt, 1);
                        });
                        (sum, kb)
                    },
                );
                match r {
                    Ok(v) => Outcome::Ok(v),
                    Err(e) => Outcome::Err(e.into()),
                }
            });
            let Outcome::Ok((Outcome::Ok((Some(sum), kb)), record)) = ran else {
                run_case.check(false, "Ok(Ok(Some(sum)))", format!("{ran:?}"), None);
                unreachable!()
            };
            run_case.check(
                kb.bytes <= env.mem_bytes && kb.wall <= env.wall,
                "kernel budget inside the journey envelope met with RULE 1.1",
                format!("{kb:?} vs {env:?}"),
                None,
            );
            run_case.field("attempt", record.to_json());
            run_case.field("checksum", format!("\"{sum:016x}\""));
            run_case.pass(None);
            drop(reservations);
            let Ok(contract) = alloc.contract(l) else {
                unreachable!()
            };
            let charges = contract.charges();
            let json = charges.to_json();
            let missing: Vec<&str> = Currency::ALL
                .iter()
                .map(|c| c.name())
                .filter(|n| !json.contains(&format!("\"{n}\":{{")))
                .collect();
            charge_case.check(
                missing.is_empty(),
                "all eleven currencies in the record",
                format!("missing {missing:?}"),
                None,
            );
            let wall = charges.get(Currency::ElapsedWall).value;
            let cpu = charges.get(Currency::CpuSeconds).value;
            charge_case.check(
                wall == record.interval.len() && cpu == record.cpu_ticks,
                "wall = the attempt's interval (union of one), CPU = its sample sum",
                format!(
                    "wall {wall} vs {:?}, cpu {cpu} vs {}",
                    record.interval, record.cpu_ticks
                ),
                None,
            );
            let nonzero = [
                Currency::CpuEntitlement,
                Currency::CpuBandwidth,
                Currency::Threads,
                Currency::LogicalPartitions,
                Currency::Processes,
                Currency::KernelTasks,
                Currency::ChargedMemory,
                Currency::StorageBytes,
                Currency::CampaignBudget,
            ]
            .iter()
            .all(|c| charges.get(*c).value > 0);
            charge_case.check(nonzero, "each counted currency charged", &json, None);
            charge_case.check(
                charges.get(Currency::LogicalPartitions).value == 4
                    && charges.get(Currency::CpuEntitlement).value == u64::from(env.cores),
                "4 partitions on the 1-core grant; entitlement = the grant",
                &json,
                None,
            );
            charge_case.field("contract", contract.to_json());
            charge_case.field("charges", json.clone());
            charge_case.pass(None);
        },
    );
}
