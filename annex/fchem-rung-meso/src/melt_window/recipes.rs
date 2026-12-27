//! Find every nominal split that supplies the specified heats for **every**
//! pair of allowed weighing errors. All duties use the same composition.
//! Each duty starts in equilibrium, independently of the preceding one.

use super::{
    Component, Interval, Limit, Rational, RationalInterval, Result, Sweep, Window, domain,
    rational_enclosure,
};

pub const MAX_STEPS: u32 = 1_000_000_000;
pub const MAX_WINDOWS: usize = 8;
const MAX_BLOCKS: usize = 16_384;
const MAX_BANDS: usize = 128;

#[derive(Clone, Copy, Debug)]
pub struct Scale {
    pub batch_g: Rational,
    pub step_g: Rational,
    /// Each of the two actual masses may independently differ from its
    /// nominal mass by up to this much, including either endpoint.
    pub error_g: Rational,
}

#[derive(Clone, Copy, Debug)]
pub struct Duty {
    pub cold_k: Rational,
    pub hot_k: Rational,
    /// Required heat per actual gram of the two feeds together.
    pub minimum_j_g: Rational,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage {
    /// All allowed realizations cover every duty, including equality.
    Covers,
    /// At least one allowed realization falls short in at least one duty.
    CanMiss,
    /// Neither conclusion follows at the available precision.
    Unresolved,
}

#[derive(Clone, Copy, Debug)]
pub struct Minimum {
    pub pooled_j_g: Interval,
    pub separate_j_g: Rational,
    pub pooled: Coverage,
    pub separate: Coverage,
}

#[derive(Clone, Debug)]
pub struct Example {
    pub tick: u32,
    pub first_g: Rational,
    pub second_g: Rational,
    pub first_share: RationalInterval,
    /// Worst heats for this setting only, in the order requested. The
    /// minimizing errors may differ between windows and constructions.
    pub minima: Vec<Minimum>,
}

#[derive(Clone, Debug)]
pub struct Band {
    /// Inclusive scale settings for the first feed. The second gets
    /// exactly the remaining nominal steps of the batch.
    pub low: u32,
    pub high: u32,
    pub pooled: Coverage,
    pub separate: Coverage,
    pub example: Example,
}

#[derive(Clone, Debug)]
pub struct Recipes {
    pub batch_steps: u32,
    /// Partitions every setting whose two masses stay nonnegative.
    pub bands: Vec<Band>,
}

struct Grid {
    scale: Scale,
    steps: u32,
    trim: u32,
    radius: Rational,
}

impl Scale {
    fn grid(self) -> Result<Grid> {
        if self.batch_g <= Rational::ZERO
            || self.step_g <= Rational::ZERO
            || self.error_g < Rational::ZERO
            || self.error_g >= self.batch_g.checked_sub(self.error_g)?
        {
            return Err(domain(
                "need positive batch and step, and nonnegative error smaller than half the batch",
                "Give grams for all three. Each feed must stay nonnegative and their sum positive.",
            ));
        }
        let ratio = self.batch_g.checked_div(self.step_g)?;
        if ratio.denominator() != 1 || ratio.numerator() > i128::from(MAX_STEPS) {
            return Err(domain(
                "batch is not a supported whole number of scale steps",
                &format!("Use 1 to {MAX_STEPS} steps in the nominal batch, without rounding."),
            ));
        }
        let steps = ratio.numerator() as u32;
        let e = self.error_g.checked_div(self.step_g)?;
        let trim = (e.numerator() / e.denominator()) as u32 + u32::from(e.denominator() != 1);
        if trim > steps / 2 {
            return Err(domain(
                "no whole-step recipe keeps both masses nonnegative throughout the error range",
                "Use a finer step or a larger batch, or establish a smaller weighing error.",
            ));
        }
        Ok(Grid {
            scale: self,
            steps,
            trim,
            radius: self.error_g.checked_div(self.batch_g)?,
        })
    }

    pub fn recipes(self, feeds: [Component; 2], duties: &[Duty]) -> Result<Recipes> {
        self.search(feeds, duties, MAX_BLOCKS)
    }

    fn search(self, feeds: [Component; 2], duties: &[Duty], mut budget: usize) -> Result<Recipes> {
        let grid = self.grid()?;
        if !(1..=MAX_WINDOWS).contains(&duties.len()) {
            return Err(domain(
                "wrong number of heating windows",
                &format!("Give 1 to {MAX_WINDOWS} independent heating windows."),
            ));
        }
        let (first, last) = (grid.trim, grid.steps - grid.trim);
        let support = grid.hull(first, last)?;
        let tests = duties
            .iter()
            .map(|&d| Test::new(feeds, d, support, grid.steps == 1))
            .collect::<Result<Vec<_>>>()?;
        let mut blocks = Vec::new();
        grid.classify(&tests, first, last, &mut budget, &mut blocks)?;
        let bands = blocks
            .into_iter()
            .map(|b| grid.describe(&tests, b))
            .collect::<Result<Vec<_>>>()?;
        Ok(Recipes {
            batch_steps: grid.steps,
            bands,
        })
    }
}

// Exact heat when each gram of component i contributes a constant h_i.
// This resolves inclusive targets even at a non-binary rational equality.
fn affine([a, b]: [Rational; 2], share: RationalInterval) -> Result<RationalInterval> {
    if a == b {
        return Ok(RationalInterval::point(a));
    }
    let heat = |w: Rational| {
        a.checked_mul(w)?
            .checked_add(b.checked_mul(Rational::ONE.checked_sub(w)?)?)
    };
    let (x, y) = (heat(share.lo())?, heat(share.hi())?);
    RationalInterval::new(x.min(y), x.max(y))
}

struct Test {
    sweep: Option<Sweep>,
    minimum: Rational,
    heats: [Rational; 2],
    separate: [Rational; 2],
}

#[derive(Clone, Copy)]
struct Check {
    minimum: Minimum,
    /// A sufficient condition for rejecting a whole block, even if its
    /// supports are disjoint. These flags need not be sharp.
    pooled_below: bool,
    separate_below: bool,
}

fn exact(x: Rational, minimum: Rational) -> Coverage {
    if x >= minimum {
        Coverage::Covers
    } else {
        Coverage::CanMiss
    }
}

impl Test {
    fn new(
        feeds: [Component; 2],
        duty: Duty,
        first_share: RationalInterval,
        pure_only: bool,
    ) -> Result<Self> {
        let Duty {
            cold_k,
            hot_k,
            minimum_j_g: minimum,
        } = duty;
        if minimum < Rational::ZERO {
            return Err(domain(
                "negative heating target",
                "Give a nonnegative minimum in J/g of combined feeds.",
            ));
        }
        let window = Window {
            first: feeds[0],
            second: feeds[1],
            first_share,
            cold_k,
            hot_k,
        };
        let sweep = if pure_only {
            // With just one increment, neither setting contains both feeds.
            // A eutectic in the gap cannot make a pure endpoint ambiguous.
            for w in [Rational::ZERO, Rational::ONE] {
                Window {
                    first_share: RationalInterval::point(w),
                    ..window
                }
                .prepare()?;
            }
            None
        } else {
            Some(window.prepare()?)
        };
        let separate = feeds.map(|p| {
            if cold_k < p.melting_k && p.melting_k < hot_k {
                p.fusion_j_g
            } else {
                Rational::ZERO
            }
        });
        Ok(Self {
            sweep,
            minimum,
            heats: feeds.map(|p| p.fusion_j_g),
            separate,
        })
    }

    fn check(&self, share: RationalInterval) -> Result<Check> {
        let isolated = affine(self.separate, share)?;
        let Some(sweep) = &self.sweep else {
            let status = exact(isolated.lo(), self.minimum);
            return Ok(Check {
                minimum: Minimum {
                    pooled_j_g: rational_enclosure(isolated.lo()),
                    separate_j_g: isolated.lo(),
                    pooled: status,
                    separate: status,
                },
                pooled_below: isolated.hi() < self.minimum,
                separate_below: isolated.hi() < self.minimum,
            });
        };
        let result = sweep.over(share)?;
        // When both ends are fully dissolved, so is every intermediate
        // composition (a linear inequality). The cold solid case then
        // gives exactly h_i per gram, even for a partly absent feed.
        let mut coefficients = [Rational::ZERO; 2];
        let mut linear = true;
        for (i, coefficient) in coefficients.iter_mut().enumerate() {
            if matches!(sweep.hot.0[i], Limit::Solid)
                || result.witnesses.iter().all(|w| w.cold.full[i])
            {
                continue;
            }
            if (matches!(sweep.cold.0[i], Limit::Solid)
                || share.hi() == Rational::ZERO
                || share.lo() == Rational::ONE)
                && result.witnesses.iter().all(|w| w.hot.full[i])
            {
                *coefficient = self.heats[i];
            } else {
                linear = false;
                break;
            }
        }
        let (pooled_j_g, pooled, pooled_below) = if linear {
            let q = affine(coefficients, share)?;
            (
                rational_enclosure(q.lo()),
                exact(q.lo(), self.minimum),
                q.hi() < self.minimum,
            )
        } else {
            let q = result.pooled_j_g;
            let want = rational_enclosure(self.minimum);
            let class = if q.min.lo() >= want.hi() {
                Coverage::Covers
            } else if q.min.hi() < want.lo() {
                Coverage::CanMiss
            } else {
                Coverage::Unresolved
            };
            (q.min, class, q.max.hi() < want.lo())
        };
        Ok(Check {
            minimum: Minimum {
                pooled_j_g,
                separate_j_g: isolated.lo(),
                pooled,
                separate: exact(isolated.lo(), self.minimum),
            },
            pooled_below,
            separate_below: isolated.hi() < self.minimum,
        })
    }
}

// A failure at a single composition is enough for one tick, but not for
// all settings in a block. Only propagate a negative result to every tick
// if all shares fail one duty, or a failing share belongs to every tick.
#[derive(Clone, Copy, Debug)]
struct Block {
    low: u32,
    high: u32,
    pooled: Coverage,
    separate: Coverage,
}

fn joint(results: impl Iterator<Item = Coverage>) -> Coverage {
    let mut status = Coverage::Covers;
    for result in results {
        match result {
            Coverage::CanMiss => return Coverage::CanMiss,
            Coverage::Unresolved => status = Coverage::Unresolved,
            Coverage::Covers => {}
        }
    }
    status
}

fn resolution_limit() -> fchem_elements::Refusal {
    domain(
        "could not resolve all scale settings within the recipe search limit",
        "Use a coarser step or move a target clear of a numerical tie. Check a single support with meso melt-window.",
    )
}

impl Grid {
    fn center(&self, tick: u32) -> Result<Rational> {
        Rational::new(i128::from(tick), i128::from(self.steps))
    }

    // X/(X+Y) is nondecreasing in X and nonincreasing in Y. At opposite
    // error corners the denominator is the nominal batch. Continuity
    // fills the support for one tick. For a block there may be gaps.
    fn hull(&self, low: u32, high: u32) -> Result<RationalInterval> {
        RationalInterval::new(
            self.center(low)?.checked_sub(self.radius)?,
            self.center(high)?.checked_add(self.radius)?,
        )
    }

    fn block(&self, tests: &[Test], low: u32, high: u32) -> Result<Option<Block>> {
        let hull = self.hull(low, high)?;
        let checks = tests
            .iter()
            .map(|d| d.check(hull))
            .collect::<Result<Vec<_>>>()?;
        let mut pooled = joint(checks.iter().map(|c| c.minimum.pooled));
        let mut separate = joint(checks.iter().map(|c| c.minimum.separate));
        if low != high {
            let mut know_pooled =
                pooled == Coverage::Covers || checks.iter().any(|c| c.pooled_below);
            let mut know_separate =
                separate == Coverage::Covers || checks.iter().any(|c| c.separate_below);
            if !know_pooled || !know_separate {
                let left = self.center(high)?.checked_sub(self.radius)?;
                let right = self.center(low)?.checked_add(self.radius)?;
                if left <= right {
                    let overlap = RationalInterval::new(left, right)?;
                    for test in tests {
                        let subset = test.check(overlap)?.minimum;
                        if subset.pooled == Coverage::CanMiss {
                            pooled = Coverage::CanMiss;
                            know_pooled = true;
                        }
                        if subset.separate == Coverage::CanMiss {
                            separate = Coverage::CanMiss;
                            know_separate = true;
                        }
                    }
                }
            }
            if !know_pooled || !know_separate {
                return Ok(None);
            }
        }
        Ok(Some(Block {
            low,
            high,
            pooled,
            separate,
        }))
    }

    fn classify(
        &self,
        tests: &[Test],
        low: u32,
        high: u32,
        budget: &mut usize,
        bands: &mut Vec<Block>,
    ) -> Result<()> {
        *budget = budget.checked_sub(1).ok_or_else(resolution_limit)?;
        if let Some(block) = self.block(tests, low, high)? {
            // Recurse left first. The last band ends immediately before low.
            if let Some(last) = bands.last_mut()
                && (last.pooled, last.separate) == (block.pooled, block.separate)
            {
                last.high = high;
            } else {
                if bands.len() == MAX_BANDS {
                    return Err(resolution_limit());
                }
                bands.push(block);
            }
        } else {
            let mid = low.midpoint(high);
            self.classify(tests, low, mid, budget, bands)?;
            self.classify(tests, mid + 1, high, budget, bands)?;
        }
        Ok(())
    }

    fn describe(&self, tests: &[Test], b: Block) -> Result<Band> {
        let tick = b.low.midpoint(b.high);
        let first_g = self
            .scale
            .step_g
            .checked_mul(Rational::integer(i128::from(tick)))?;
        let second_g = self.scale.batch_g.checked_sub(first_g)?;
        let first_share = self.hull(tick, tick)?;
        let minima = tests
            .iter()
            .map(|t| t.check(first_share).map(|r| r.minimum))
            .collect::<Result<Vec<_>>>()?;
        Ok(Band {
            low: b.low,
            high: b.high,
            pooled: b.pooled,
            separate: b.separate,
            example: Example {
                tick,
                first_g,
                second_g,
                first_share,
                minima,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhausted_search_never_returns_a_partial_answer() {
        let n = Rational::integer;
        let scale = Scale {
            batch_g: n(100),
            step_g: n(1),
            error_g: n(0),
        };
        let a = Component {
            molar_mass_g_mol: n(100),
            melting_k: n(300),
            fusion_j_g: n(200),
        };
        let b = Component {
            melting_k: n(320),
            ..a
        };
        let duty = Duty {
            cold_k: n(250),
            hot_k: n(310),
            minimum_j_g: n(110),
        };
        let err = scale.search([a, b], &[duty], 4).unwrap_err();
        assert!(err.reason.contains("search limit"));
    }
}
