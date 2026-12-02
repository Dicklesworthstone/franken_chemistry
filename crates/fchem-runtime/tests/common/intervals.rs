//! BD-602.03's seeded interval-set generator and the independent clock-tick oracle (G-SUB-101).
//!
//! A set mixes touching, nested, concurrent-retry, zero-length, unresolved (missing) and restart-gap intervals at
//! one-second precision, with a CPU sample per observed interval and a core count per unobserved one. The oracle
//! marks ticks one at a time in a bitmap and sums CPU sample by sample; it shares no code with
//! `fchem_runtime::currency::accounting`.

use fchem_runtime::currency::accounting::{CpuSample, Interval, WallBasis};
use fchem_runtime::currency::{ClockPrecision, Currency, ResourceContract, Source};
use fchem_runtime::{LineageId, RULE_1_1};

use super::SplitMix64;

/// One generated entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// The interval, in ticks.
    pub interval: Interval,
    /// Observed, unresolved or restart gap.
    pub basis: WallBasis,
    /// `(user, system)` CPU ticks for an observed interval.
    pub cpu: Option<(u64, u64)>,
    /// Cores charged conservatively for an unobserved one.
    pub cores: u16,
}

/// One generated set and its seed.
#[derive(Debug, Clone)]
pub struct Set {
    /// The case seed.
    pub seed: u64,
    /// The entries, in recording order.
    pub entries: Vec<Entry>,
}

fn observed(rng: &mut SplitMix64, s: u64, e: u64) -> Entry {
    let len = e.saturating_sub(s);
    let user = rng.below(len.saturating_mul(2) + 1);
    let system = rng.below(len + 1);
    Entry {
        interval: Interval::new(s, e),
        basis: WallBasis::Observed,
        cpu: Some((user, system)),
        cores: 1,
    }
}

/// A set drawn from `seed`: 1–4 shapes, each one of the six kinds, on a 0..120 tick line.
pub fn generate(seed: u64) -> Set {
    let mut rng = SplitMix64::new(seed);
    let mut entries = Vec::new();
    let shapes = 1 + rng.below(4);
    for _ in 0..shapes {
        let a = rng.below(100);
        let l = 1 + rng.below(15);
        match rng.below(6) {
            0 => {
                // Touching: [a, a+l) and [a+l, a+l+m).
                let m = 1 + rng.below(10);
                entries.push(observed(&mut rng, a, a + l));
                entries.push(observed(&mut rng, a + l, a + l + m));
            }
            1 => {
                // Nested: [a, a+l+4) and an inner [a+1, a+1+k).
                let k = 1 + rng.below(l + 2);
                entries.push(observed(&mut rng, a, a + l + 4));
                entries.push(observed(&mut rng, a + 1, a + 1 + k));
            }
            2 => {
                // Concurrent retry: the retry starts before the first attempt ends.
                let off = rng.below(l);
                let m = 1 + rng.below(15);
                entries.push(observed(&mut rng, a, a + l));
                entries.push(observed(&mut rng, a + off, a + off + m));
            }
            3 => {
                // Zero length.
                entries.push(observed(&mut rng, a, a));
            }
            4 => {
                // Unresolved: a reservation whose outcome is unknown, charged in full.
                let cores = u16::try_from(1 + rng.below(8)).unwrap_or(1);
                entries.push(Entry {
                    interval: Interval::new(a, a + l),
                    basis: WallBasis::Unresolved,
                    cpu: None,
                    cores,
                });
            }
            _ => {
                // An attempt, a restart gap, then the next attempt.
                let g = 1 + rng.below(6);
                let m = 1 + rng.below(10);
                entries.push(observed(&mut rng, a, a + l));
                entries.push(Entry {
                    interval: Interval::new(a + l, a + l + g),
                    basis: WallBasis::RestartGap,
                    cpu: None,
                    cores: 1,
                });
                entries.push(observed(&mut rng, a + l + g, a + l + g + m));
            }
        }
    }
    Set { seed, entries }
}

/// The oracle's figures for a set: `(wall, wall_estimated, cpu, cpu_estimated)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Figures {
    /// Ticks covered by any entry.
    pub wall: u64,
    /// Ticks covered by an unobserved entry and by no observed one.
    pub wall_estimated: u64,
    /// CPU ticks: observed samples summed plus estimates.
    pub cpu: u64,
    /// The estimated part of `cpu`.
    pub cpu_estimated: u64,
}

/// The independent clock-tick oracle.
pub fn oracle(entries: &[Entry]) -> Figures {
    let end = entries.iter().map(|e| e.interval.end).max().unwrap_or(0);
    let n = usize::try_from(end).unwrap_or(0);
    let (mut any, mut obs) = (vec![false; n], vec![false; n]);
    let mut cpu_obs = 0u64;
    let mut cpu_est = 0u64;
    for e in entries {
        let (s, t) = (
            usize::try_from(e.interval.start).unwrap_or(0),
            usize::try_from(e.interval.end).unwrap_or(0),
        );
        for tick in s..t {
            any[tick] = true;
            if e.basis == WallBasis::Observed {
                obs[tick] = true;
            }
            if e.basis != WallBasis::Observed {
                // A missing interval (unresolved or restart gap) is charged `cores` CPU ticks per tick (E15).
                cpu_est += u64::from(e.cores);
            }
        }
        if let Some((u, sy)) = e.cpu {
            cpu_obs += u + sy;
        }
    }
    let wall = any.iter().filter(|b| **b).count() as u64;
    let observed = obs.iter().filter(|b| **b).count() as u64;
    Figures {
        wall,
        wall_estimated: wall - observed,
        cpu: cpu_obs + cpu_est,
        cpu_estimated: cpu_est,
    }
}

/// The set charged through a `ResourceContract` (the code under test).
pub fn contract_for(entries: &[Entry], tag: &str) -> ResourceContract {
    let mut c = ResourceContract::new(
        LineageId(fs_blake3::hash_bytes(tag.as_bytes())),
        RULE_1_1,
        ClockPrecision::SECOND,
    );
    for (i, e) in entries.iter().enumerate() {
        c.record_wall(e.interval, e.basis);
        match (e.basis, e.cpu) {
            (_, Some((user, system))) => c.observe_cpu(CpuSample {
                process: u32::try_from(i).unwrap_or(u32::MAX),
                user,
                system,
                source: Source::Declared,
            }),
            (WallBasis::Unresolved | WallBasis::RestartGap, None) => {
                c.estimate_cpu(e.cores, e.interval);
            }
            _ => {}
        }
    }
    c
}

/// The contract's figures, in the oracle's shape.
pub fn charged(c: &ResourceContract) -> Figures {
    let wall = c.charge(Currency::ElapsedWall);
    let cpu = c.charge(Currency::CpuSeconds);
    Figures {
        wall: wall.value,
        wall_estimated: wall.estimated,
        cpu: cpu.value,
        cpu_estimated: cpu.estimated,
    }
}

/// The §46.7 worked fixture at one-second precision: [0,4), [2,6), [3,4), [6,9), [15,17), [8,8).
pub const WORKED: [(u64, u64); 6] = [(0, 4), (2, 6), (3, 4), (6, 9), (15, 17), (8, 8)];

/// The worked fixture as observed entries without CPU.
pub fn worked_entries() -> Vec<Entry> {
    WORKED
        .iter()
        .map(|(s, e)| Entry {
            interval: Interval::new(*s, *e),
            basis: WallBasis::Observed,
            cpu: Some((0, 0)),
            cores: 1,
        })
        .collect()
}
