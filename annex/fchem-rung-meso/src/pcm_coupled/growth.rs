//! Linear growth in one class's reference clock. A run of births can share
//! an integral only until its oldest member reaches the growth duration.
//! The full intervals survive for subsequent cuts and for restart.

use super::{GrowthCarry, PositiveSum, Result, Work, birth_integrals};
use std::sync::Arc;

// Limit both the cost of opening a block at a maturation front and the
// number of trailing intervals that have to be integrated separately.
const WIDTH: usize = 32;

/// First-nucleation density exp(-depth_at_start)*rate*exp(-rate*u),
/// u in [0, duration], measured in seconds at the reference growth speed.
/// Rate is hazard per reference-growth second. The last birth's clock age is
/// age_at_end. Keeping this coordinate preserves progress as specimen T varies.
/// Trimming a matured prefix retains its exact conditional survival depth.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Interval {
    duration: f64,
    age_at_end: f64,
    depth_at_start: f64,
    rate: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Cohort {
    One(Interval),
    Block { elapsed: f64, block: Arc<Block> },
}

#[derive(Debug, PartialEq)]
pub(super) struct Block {
    intervals: [Interval; WIDTH],
    oldest: f64,
    mass: f64,
    moment: f64,
}

impl Cohort {
    pub(super) fn newborn(depth_at_start: f64, rate: f64, duration: f64) -> Self {
        Self::One(Interval {
            duration,
            age_at_end: 0.0,
            depth_at_start,
            rate,
        })
    }

    pub(super) fn intervals(&self) -> usize {
        match self {
            Self::One(_) => 1,
            Self::Block { block, .. } => block.intervals.len(),
        }
    }
}

/// At most one birth interval is appended per class per step. Leave an
/// older prefix in front so a short sliding history need not be repacked
/// each time its first interval is cut.
pub(super) fn pack_tail(history: &mut Vec<Cohort>, tau: f64, work: &mut Work) -> Result<()> {
    if history.len() < 2 * WIDTH {
        return Ok(());
    }
    let start = history.len() - WIDTH;
    let mut oldest: f64 = 0.0;
    let mut intervals = [Interval::default(); WIDTH];
    for (item, entry) in intervals.iter_mut().zip(&history[start..]) {
        let Cohort::One(birth) = entry else {
            return Ok(());
        };
        *item = *birth;
        oldest = oldest.max(birth.age_at_end + birth.duration);
    }
    work.spend(WIDTH as u64)?;
    let mut mass = PositiveSum::default();
    let mut moment = PositiveSum::default();
    for birth in &intervals {
        let (m, j, _) = birth_integrals(birth.depth_at_start, birth.rate, birth.duration, tau);
        // Shift the origin of each first birth-time moment to the oldest
        // birth in this block. Both terms are positive even in late tails.
        let offset = oldest - (birth.age_at_end + birth.duration);
        mass.add(m);
        moment.add(j + (offset / tau) * m);
    }
    history.truncate(start);
    history.push(Cohort::Block {
        elapsed: 0.0,
        block: Arc::new(Block {
            intervals,
            oldest,
            mass: mass.value(),
            moment: moment.value(),
        }),
    });
    Ok(())
}

#[derive(Default)]
struct Carry {
    released: PositiveSum,
    pending: PositiveSum,
    growing: PositiveSum,
    retained: Vec<Cohort>,
}

impl Carry {
    fn interval(&mut self, cohort: Interval, dt: f64, tau: f64) {
        let new_age = cohort.age_at_end + dt;
        let retained_duration = (tau - new_age).max(0.0).min(cohort.duration);
        let matured_duration = cohort.duration - retained_duration;
        // The oldest births finish during this step. They release exactly the
        // amount that was still uncrystallized at the preceding state.
        if matured_duration > 0.0 {
            let (mass, first_moment, _) =
                birth_integrals(cohort.depth_at_start, cohort.rate, matured_duration, tau);
            let old_remaining_at_start =
                (1.0 - (cohort.age_at_end + cohort.duration) / tau).max(0.0);
            self.released
                .add(old_remaining_at_start * mass + first_moment);
        }
        if retained_duration > 0.0 {
            let next_depth = cohort.depth_at_start + cohort.rate * matured_duration;
            let (mass, first_moment, _) =
                birth_integrals(next_depth, cohort.rate, retained_duration, tau);
            self.released.add((dt / tau) * mass);
            let remaining_at_start = (1.0 - (new_age + retained_duration) / tau).max(0.0);
            self.pending.add(remaining_at_start * mass + first_moment);
            self.growing.add(mass);
            if mass > 0.0 {
                self.retained.push(Cohort::One(Interval {
                    duration: retained_duration,
                    age_at_end: new_age,
                    depth_at_start: next_depth,
                    rate: cohort.rate,
                }));
            }
        }
    }
}

pub(super) fn carry_growth(
    cohorts: &[Cohort],
    dt: f64,
    tau: f64,
    work: &mut Work,
) -> Result<GrowthCarry> {
    work.spend(cohorts.len() as u64)?;
    let mut carry = Carry {
        retained: Vec::with_capacity(cohorts.len()),
        ..Carry::default()
    };
    for cohort in cohorts {
        match cohort {
            Cohort::One(birth) => carry.interval(*birth, dt, tau),
            Cohort::Block { elapsed, block } => {
                let next = *elapsed + dt;
                let age = block.oldest + next;
                if age < tau {
                    // Each unreached birth releases dt/tau of its mass.
                    // The uncrystallized fraction at birth offset u is
                    // (1 - age/tau) + u/tau. No near-unit subtraction of
                    // two population fractions is needed.
                    carry.released.add((dt / tau) * block.mass);
                    carry
                        .pending
                        .add((1.0 - age / tau) * block.mass + block.moment);
                    carry.growing.add(block.mass);
                    carry.retained.push(Cohort::Block {
                        elapsed: next,
                        block: Arc::clone(block),
                    });
                } else {
                    // First possible cut. Use the original interval law at
                    // the previous clock age, including any partial release.
                    work.spend(block.intervals.len() as u64)?;
                    for mut birth in block.intervals.iter().copied() {
                        birth.age_at_end += *elapsed;
                        carry.interval(birth, dt, tau);
                    }
                }
            }
        }
    }
    Ok(GrowthCarry {
        released: carry.released.value(),
        pending: carry.pending.value(),
        growing: carry.growing.value(),
        cohorts: carry.retained,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcm_coupled::{MAX_COUPLED_WORK, new_growth};

    fn allowance() -> Work {
        Work {
            used: 0,
            maximum: MAX_COUPLED_WORK,
        }
    }

    fn agrees(actual: f64, expected: f64) {
        let tolerance = 3e-12 * expected.abs() + f64::from_bits(1024);
        assert!(
            actual >= 0.0 && (actual - expected).abs() <= tolerance,
            "{actual:e} vs {expected:e} (tol {tolerance:e})"
        );
    }

    #[test]
    fn blocks_preserve_the_full_exponential_law_through_maturation() {
        // A constant hazard has a one-interval solution at every time.
        // Exercise both sides of the first cut and the small surviving tail.
        for rate in [1e-30, 0.125, 7.0, 140.0] {
            let tau = 2.0;
            let dt = 1.0 / 256.0;
            let mut work = allowance();
            let mut history = Vec::new();
            let mut crystals = PositiveSum::default();
            for i in 0..1280 {
                let t = f64::from(i) * dt;
                let mut prior = carry_growth(&history, dt, tau, &mut work).unwrap();
                let mut new = new_growth(t * rate, rate, dt, tau);
                crystals.add(prior.released + new.released);
                let expected = new_growth(0.0, rate, t + dt, tau);
                agrees(crystals.value(), expected.released);
                agrees(prior.pending + new.pending, expected.pending);
                agrees(prior.growing + new.growing, expected.growing);
                prior.cohorts.append(&mut new.cohorts);
                history = prior.cohorts;
                pack_tail(&mut history, tau, &mut work).unwrap();
                assert_eq!(
                    history.iter().map(Cohort::intervals).sum::<usize>(),
                    (i as usize + 1).min(512)
                );
            }
        }
    }

    #[test]
    fn variable_clock_gaps_and_cut_intervals_match_individual_integration() {
        let mut seed = 123456789u32;
        let mut draw = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed >> 16
        };
        for start_depth in [0.0, 70.0, 705.0] {
            let mut groups = Vec::new();
            let mut singles = Vec::new();
            let mut fast = allowance();
            let mut direct = allowance();
            let tau = 1.0;
            let mut depth = start_depth;
            for i in 0..=1536 {
                // The thermal root may revisit the very same state at a
                // different speed. Some steps have no new nucleation.
                let dt = if i == 1536 {
                    2.0
                } else {
                    f64::from(1 + draw() % 32) / 8192.0
                };
                let rate = if i % 9 == 0 {
                    0.0
                } else {
                    f64::from(draw()) / 32768.0
                };
                let new = new_growth(depth, rate, dt, tau);
                let grouped = carry_growth(&groups, dt, tau, &mut fast).unwrap();
                let scalar = carry_growth(&singles, dt, tau, &mut direct).unwrap();
                agrees(grouped.released, scalar.released);
                agrees(grouped.pending, scalar.pending);
                agrees(grouped.growing, scalar.growing);
                groups = grouped.cohorts;
                singles = scalar.cohorts;
                assert_eq!(
                    groups.iter().map(Cohort::intervals).sum::<usize>(),
                    singles.len()
                );
                if i == 1536 {
                    assert!(groups.is_empty());
                    break;
                }
                groups.extend_from_slice(&new.cohorts);
                singles.extend(new.cohorts);
                pack_tail(&mut groups, tau, &mut fast).unwrap();
                depth += rate * dt;
            }
            assert!(
                fast.used * 3 < direct.used,
                "{} vs {}",
                fast.used,
                direct.used
            );
        }
    }

    #[test]
    fn charge_construction_and_opening_and_count_every_birth() {
        let tau = 128.0;
        let mut history: Vec<_> = (0..2 * WIDTH)
            .map(|i| {
                Cohort::One(Interval {
                    duration: 1.0,
                    age_at_end: (2 * WIDTH - i - 1) as f64,
                    depth_at_start: i as f64 * 0.01,
                    rate: 0.01,
                })
            })
            .collect();
        let mut work = Work {
            maximum: WIDTH as u64 - 1,
            used: 0,
        };
        let original = history.clone();
        assert!(pack_tail(&mut history, tau, &mut work).is_err());
        assert_eq!(history, original);
        work.maximum += 1;
        pack_tail(&mut history, tau, &mut work).unwrap();
        assert_eq!(work.used, work.maximum);
        assert_eq!(history.len(), WIDTH + 1);
        assert_eq!(
            history.iter().map(Cohort::intervals).sum::<usize>(),
            original.len()
        );

        let old = history.clone();
        let mut fast = allowance();
        let untouched = carry_growth(&history, 0.5, tau, &mut fast).unwrap();
        assert_eq!(fast.used, history.len() as u64);
        assert_eq!(untouched.cohorts.len(), history.len());
        let mut short = Work {
            maximum: (history.len() + WIDTH - 1) as u64,
            used: 0,
        };
        let cut = tau - WIDTH as f64 + 0.5;
        assert!(carry_growth(&history, cut, tau, &mut short).is_err());
        assert_eq!(history, old);
        let mut exact = Work {
            maximum: short.maximum + 1,
            used: 0,
        };
        let opened = carry_growth(&history, cut, tau, &mut exact).unwrap();
        assert_eq!(exact.used, exact.maximum);
        let scalar = carry_growth(&original, cut, tau, &mut allowance()).unwrap();
        assert_eq!(opened.cohorts, scalar.cohorts);
        assert_eq!(opened.released, scalar.released);
        assert_eq!(opened.pending, scalar.pending);
        assert_eq!(opened.growing, scalar.growing);
    }
}
