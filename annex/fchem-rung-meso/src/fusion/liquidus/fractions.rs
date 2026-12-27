//! Amounts in the returned recipe at one temperature. Feed portions are
//! integers. A partition of those portions between phases is continuous.

use super::{Design, Ingredient, Liquid, PhaseData, Q, Target};
use crate::fusion::{Bounds, PICO, Result, Span, divide, domain};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseAmount {
    pub id: String,
    /// Amounts use the same unit as the whole mole portions of the feed.
    pub liquid_parts: Bounds,
    /// All pure crystal forms of this component together.
    pub solid_parts: Bounds,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fractions {
    /// Moles of molecules in the liquid divided by total moles in the feed.
    pub liquid_mole_fraction: Bounds,
    pub amounts: Vec<PhaseAmount>,
}

/// Choose the same recipe as `design_from_phases` and bound its equilibrium
/// amounts at the target. This is not a bound over all admissible recipes.
pub fn design_with_fractions(
    total: u32,
    target_k: Q,
    ingredients: &[Ingredient<PhaseData>],
) -> Result<(Design, Fractions)> {
    Liquid::Ideal.design_with_fractions(total, target_k, ingredients)
}

struct Charge {
    feed: i128,
    // Saturation mole fraction, clipped at one and scaled by PICO.
    saturation: Span,
}

impl Charge {
    fn cap(&self, upper: bool) -> i128 {
        if upper {
            self.saturation.hi
        } else {
            self.saturation.lo
        }
    }
}

// L = dissolved * PICO / available in feed portions. Keep this ratio exact
// through every active set change, including a nearly vanishing denominator.
struct Balance {
    dissolved: i128,
    available: i128,
}

impl Balance {
    fn all_liquid(total: i128) -> Self {
        Self {
            dissolved: total,
            available: PICO,
        }
    }

    fn dry() -> Self {
        Self::all_liquid(0)
    }

    // For a positive liquid amount L, component i contributes min(n_i, s_i L).
    // All liquid is the initial upper bound. Each pass takes any remaining
    // oversaturated components out of the fully dissolved set. Their liquid
    // amounts now consume a fixed share of L. L can only decrease, so no
    // component taken out can return. Each strict change removes at least one.
    fn solve(total: i128, charges: &[Charge], upper: bool) -> Result<Self> {
        let sum: i128 = charges.iter().map(|c| c.cap(upper)).sum();
        // Below unit saturation there is no liquid. At equality the stable
        // amounts range from zero to the largest solution. The two calls
        // retain opposite ends of that continuum.
        // This solver handles at least two present components. If one
        // saturation reaches one, the others are strictly positive even
        // when their lower rounding is zero. The true sum then exceeds one.
        let clipped = charges.iter().any(|c| c.cap(upper) == PICO);
        if sum < PICO || (sum == PICO && !upper && !clipped) {
            return Ok(Self::dry());
        }
        let mut current = Self::all_liquid(total);
        for _ in 0..charges.len() {
            let mut next = Self {
                dissolved: 0,
                available: PICO,
            };
            for c in charges {
                let s = c.cap(upper);
                if c.feed * current.available > current.dissolved * s {
                    next.available -= s;
                } else {
                    next.dissolved += c.feed;
                }
            }
            if next.dissolved == current.dissolved && next.available == current.available {
                return Ok(current);
            }
            if next.dissolved <= 0 || next.available <= 0 || next.dissolved >= current.dissolved {
                break;
            }
            current = next;
        }
        Err(domain(
            "the liquid balance could not retain a positive dissolved inventory",
            "Check the common mole basis and report this phase balance with the input recipe.",
        ))
    }

    fn fraction(&self, total: i128, upper: bool) -> i128 {
        // Products here and below are at most 10^6 * PICO^2 = 10^30.
        divide(self.dissolved * PICO * PICO, self.available * total, upper)
    }

    fn amount(&self, c: &Charge, upper: bool) -> i128 {
        let n = (c.feed * self.available).min(self.dissolved * c.cap(upper));
        divide(n * PICO, self.available, upper)
    }
}

impl Target<'_> {
    pub(super) fn fractions(&self, design: &Design) -> Result<Fractions> {
        let total = i128::from(self.mix.total);
        let charges: Vec<_> = design
            .recipe
            .iter()
            .zip(&self.limits)
            .map(|(row, &limit)| {
                let feed = i128::from(row.parts);
                let saturation = if feed == 0 {
                    // An absent component must not stabilize a liquid.
                    Span { lo: 0, hi: 0 }
                } else {
                    Span {
                        lo: self.mix.saturation(limit, false),
                        hi: self.mix.saturation(limit, true),
                    }
                };
                Charge { feed, saturation }
            })
            .collect();
        // In a pure feed the only liquid composition is exactly one.
        // Clipping a strictly larger saturation at one would manufacture a
        // coexistence interval. Test the original chemical potential instead.
        let mut present = charges.iter().zip(&self.limits).filter(|(c, _)| c.feed > 0);
        let (low, high) = match (present.next(), present.next()) {
            (Some((_, s)), None) => (
                if s.lo > 0 {
                    Balance::all_liquid(total)
                } else {
                    Balance::dry()
                },
                if s.hi >= 0 {
                    Balance::all_liquid(total)
                } else {
                    Balance::dry()
                },
            ),
            _ => (
                Balance::solve(total, &charges, false)?,
                Balance::solve(total, &charges, true)?,
            ),
        };
        // Increasing any s_i can only enlarge the set of L satisfying
        // sum min(n_i,s_i L) >= L. Both the maximal L and every liquid
        // amount are nondecreasing. Thus the two corners bound all inputs.
        let liquid_mole_fraction = Span {
            lo: low.fraction(total, false),
            hi: high.fraction(total, true),
        }
        .output(PICO)?;
        let mut amounts = Vec::with_capacity(charges.len());
        for (c, row) in charges.iter().zip(&design.recipe) {
            let liquid = Span {
                lo: low.amount(c, false),
                hi: high.amount(c, true),
            };
            let solid = Span {
                lo: c.feed * PICO - liquid.hi,
                hi: c.feed * PICO - liquid.lo,
            };
            amounts.push(PhaseAmount {
                id: row.id.clone(),
                liquid_parts: liquid.output(PICO)?,
                solid_parts: solid.output(PICO)?,
            });
        }
        Ok(Fractions {
            liquid_mole_fraction,
            amounts,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ternary_active_sets_match_every_subset_inequality() {
        // L <= sum min(n_i,s_i L) iff L <= sum_A n_i + L sum_not_A s_i
        // for EVERY subset A. Enumerate all eight bounds independently.
        for code in 0..64 {
            let sat = [1 + code % 4, 1 + code / 4 % 4, 1 + code / 16];
            for amounts in 0..27 {
                let feed = [1 + amounts % 3, 1 + amounts / 3 % 3, 1 + amounts / 9];
                let charges: Vec<_> = feed
                    .iter()
                    .zip(sat)
                    .map(|(&n, s)| {
                        let cap = s * (PICO / 4);
                        Charge {
                            feed: n,
                            saturation: Span { lo: cap, hi: cap },
                        }
                    })
                    .collect();
                let total = feed.iter().sum();
                let mut most = Q::integer(total);
                for mask in 0..8 {
                    let mut complete = 0;
                    let mut available = 4;
                    for (i, (&n, s)) in feed.iter().zip(sat).enumerate() {
                        if mask & (1 << i) == 0 {
                            complete += n;
                        } else {
                            available -= s;
                        }
                    }
                    if available > 0 {
                        most = most.min(Q::new(complete * 4, available).unwrap());
                    }
                }
                for upper in [false, true] {
                    let expect = if !upper && sat.iter().sum::<i128>() == 4 {
                        Q::ZERO
                    } else {
                        most
                    };
                    let got = Balance::solve(total, &charges, upper).unwrap();
                    assert_eq!(
                        Q::new(got.dissolved * PICO, got.available).unwrap(),
                        expect,
                        "{sat:?} {feed:?}"
                    );
                }
            }
        }
    }
}
