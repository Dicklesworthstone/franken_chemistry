//! Which of two ideal networks leaves more sol, for every value their assays may have.
//!
//! [`crate::solve_at`] answers for one composition. Here every assay is a range, one assay may enter both networks (one
//! lot used in two recipes), and the question is whether the order of the two sol fractions can change inside the ranges.
//!
//! # Why a bound holds for a whole box of values
//!
//! Let `x` be the chance that a path leaving through a group of the kind in excess never ends, `y` the same for the
//! scarcer kind, and `c` the conversion of the scarcer kind. With `e` the equivalents of each species, `X` the kind in
//! excess and `N` its total,
//!
//! ```text
//! y = c · mean over X of (1 − (1−x)^(f−1)),      x = c · Σ over Y of e (1 − (1−y)^(g−1)) / N
//! ```
//!
//! Without `y` this is one map `x → φ(x)` that rises, is concave and has `φ(0) = 0`. The network's survival is its largest
//! fixed point, so one evaluation proves a bound: `φ(x₀) < x₀` puts the fixed point below `x₀`, and `φ(x₀) ≥ x₀` puts it
//! at `x₀` or above. A bound on `φ` for every composition in a box then bounds the fixed point for all of them.
//!
//! Which kind is in excess may change inside a box. The map with the wrong kind in excess never lies below the right
//! one, so its sol is never larger, and the sol of a network is the larger of the two. Each of the two is smooth.
//!
//! Where a slope of the difference keeps one sign over a box, the extreme lies on a face. Elsewhere the box is cut in
//! two, and the search goes on where the bound is worst. All arithmetic is rounded outwards. The search may give up and
//! say so; it never guesses.

pub mod formation;

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::QuantityInput;
use fs_ivl::Interval;

use crate::input::{MAX_FUNCTIONALITY, MAX_SPECIES};
use crate::recursion::GroupSide;
use crate::{NetworkInput, NetworkPoint, NetworkSpecies, domain, rational_enclosure, solve_at};

/// Every range is divided into this many steps. Boxes and single points are whole numbers of steps, so a point that the
/// search returns has an exact rational value.
pub const STEPS: u32 = 1 << 16;
/// More uncertain inputs than this are refused.
pub const MAX_INPUTS: usize = 24;
/// Pseudo-random corners at which a search may start, besides the middle.
const STARTS: usize = 16;
/// How often a range is halved when looking for the part of it that settles a comparison.
const DEPTH: u32 = 5;

/// One species. Its groups are `fixed_eq` plus its mass times the inputs named in `eq_per_gram`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangedSpecies {
    pub side: GroupSide,
    pub functionality: u32,
    pub mass_g: Rational,
    pub fixed_eq: Rational,
    pub eq_per_gram: Vec<usize>,
}

/// One network. `conversion` names the input that holds the conversion of the scarcer kind of group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangedNetwork {
    pub species: Vec<RangedSpecies>,
    pub conversion: usize,
}

/// One step number for each input.
pub type Point = Vec<u32>;
/// The first and the last step of each input.
pub type Region = Vec<[u32; 2]>;

/// How the sol fraction of the first network compares with that of the second.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SolOrder {
    /// The first is larger at every point of the region.
    FirstHigher,
    /// The second is larger at every point of the region.
    SecondHigher,
    /// Neither gels anywhere in the region, or both networks are the same.
    Equal,
    /// The region holds a point where the first is not smaller and one where it is not larger.
    NotSeparated { first: Point, second: Point },
    /// The search ended before it had a proof either way.
    Undecided,
}

/// The least and the greatest value, bounded from outside, with the values that were reached.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolRange {
    pub bounds: Interval,
    pub reached: [f64; 2],
}

/// What an exact value of one input would settle, for one part of its range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settles {
    FirstHigher,
    SecondHigher,
    /// Both sol fractions are the same, whatever the other inputs are. Below the gel point both are 1.
    Equal,
    /// Whatever the exact value here, the other inputs still allow either order.
    Nothing,
    /// Not proved either way within the budget.
    Open,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub from: u32,
    pub to: u32,
    pub settles: Settles,
}

/// Two networks over the same list of uncertain inputs.
#[derive(Clone, Debug)]
pub struct SolComparison {
    declared: [RangedNetwork; 2],
    networks: [Network; 2],
    /// Both networks have the same composition and take the same value from every input, so they are one network.
    alike: bool,
    inputs: Vec<RationalInterval>,
}

/// An interval whose outward rounding never crosses zero.
///
/// `fs_ivl` widens an exact zero as well. The sign of a slope decides here which end of a range matters, and slopes do
/// start at zero where a network begins to gel, so a product or a sum of numbers with one sign must keep that sign.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Span(Interval);

impl Span {
    fn new(lo: f64, hi: f64) -> Self {
        Self(Interval::new(lo, hi))
    }
    fn point(value: f64) -> Self {
        Self(Interval::point(value))
    }
    fn lo(self) -> f64 {
        self.0.lo()
    }
    fn hi(self) -> f64 {
        self.0.hi()
    }
    fn hull(self, other: Self) -> Self {
        Self(self.0.hull(other.0))
    }
    /// Apply what is known about the sign of the exact result.
    fn signed(value: Interval, not_negative: bool, not_positive: bool) -> Self {
        let lo = if not_negative {
            value.lo().max(0.0)
        } else {
            value.lo()
        };
        let hi = if not_positive {
            value.hi().min(0.0)
        } else {
            value.hi()
        };
        Self(Interval::new(lo, hi))
    }
    /// Whether two factors have one sign, and whether they have opposite signs, throughout.
    fn signs(self, other: Self) -> (bool, bool) {
        let up = [self.lo() >= 0.0, other.lo() >= 0.0];
        let down = [self.hi() <= 0.0, other.hi() <= 0.0];
        (
            up[0] && up[1] || down[0] && down[1],
            up[0] && down[1] || down[0] && up[1],
        )
    }
}

impl std::ops::Neg for Span {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}
impl std::ops::Add for Span {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        self - -other
    }
}
impl std::ops::Sub for Span {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        // Taking away nothing is exact.
        if other == zero() {
            return self;
        }
        if self == zero() {
            return -other;
        }
        Self::signed(
            self.0 - other.0,
            self.lo() >= other.hi(),
            self.hi() <= other.lo(),
        )
    }
}
impl std::ops::Mul for Span {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        let (same, opposite) = self.signs(other);
        Self::signed(self.0 * other.0, same, opposite)
    }
}
impl std::ops::Div for Span {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        let (same, opposite) = self.signs(other);
        Self::signed(self.0 / other.0, same, opposite)
    }
}

#[derive(Clone, Debug)]
struct Member {
    functionality: u32,
    /// Share of the network's mass.
    share: Span,
    mass: Span,
    fixed: Span,
    inputs: Vec<usize>,
}

#[derive(Clone, Debug)]
struct Network {
    sides: [Vec<Member>; 2],
    conversion: usize,
}

fn zero() -> Span {
    Span::point(0.0)
}

fn one() -> Span {
    Span::point(1.0)
}

/// The part of an interval that a probability can take.
fn unit(value: Span) -> Span {
    Span::new(value.lo().clamp(0.0, 1.0), value.hi().clamp(0.0, 1.0))
}

fn power(base: Span, exponent: u32) -> Span {
    let (mut result, mut square, mut left) = (one(), base, exponent);
    while left > 0 {
        if left & 1 == 1 {
            result = result * square;
        }
        left >>= 1;
        if left > 0 {
            square = square * square;
        }
    }
    unit(result)
}

/// The chance that a path entering a molecule through one of its `f` groups never ends, if each other arm goes on
/// forever with chance `x`.
fn passes_on(f: u32, x: Span) -> Span {
    if f < 2 {
        zero()
    } else {
        unit(one() - power(unit(one() - x), f - 1))
    }
}

/// `passes_on(f, x) - passes_on(g, x)`, in a form that keeps its sign.
fn lead(f: u32, g: u32, x: Span) -> Span {
    match f.cmp(&g) {
        Ordering::Equal => zero(),
        Ordering::Less => -lead(g, f, x),
        Ordering::Greater => {
            let ends = unit(one() - x);
            power(ends, g - 1) * unit(one() - power(ends, f - g))
        }
    }
}

fn exactly(value: Rational) -> Span {
    Span(rational_enclosure(value))
}

fn count(value: u32) -> Span {
    Span::point(f64::from(value))
}

fn sum(terms: impl IntoIterator<Item = Span>) -> Span {
    terms.into_iter().reduce(|a, b| a + b).unwrap_or_else(zero)
}

/// `a / b` for a `b` known to be positive, however far its own bounds reach.
fn over_positive(a: Span, b: Span) -> Span {
    if b.lo() > 0.0 {
        return a / b;
    }
    let top = Span::point(b.hi());
    Span::new(
        if a.lo() >= 0.0 {
            (Span::point(a.lo()) / top).lo()
        } else {
            f64::NEG_INFINITY
        },
        if a.hi() <= 0.0 {
            (Span::point(a.hi()) / top).hi()
        } else {
            f64::INFINITY
        },
    )
}

/// The least (or greatest) mean of `values` that any weights inside `weights` can give.
///
/// At the extreme every value beyond the mean has its largest weight and every other its least, so in sorted order only
/// one cut needs to be found.
fn extreme_mean(weights: &[Span], values: &[Span], greatest: bool) -> f64 {
    let end = |v: &Span| if greatest { v.hi() } else { v.lo() };
    if let [only] = values {
        return end(only);
    }
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|&i, &j| {
        let by_value = end(&values[i]).total_cmp(&end(&values[j]));
        if greatest {
            by_value.reverse()
        } else {
            by_value
        }
    });
    let mut best: Option<f64> = None;
    for cut in 0..order.len() {
        let (mut top, mut bottom) = (zero(), zero());
        for (place, &i) in order.iter().enumerate() {
            let weight = Span::point(if place <= cut {
                weights[i].hi()
            } else {
                weights[i].lo()
            });
            top = top + weight * Span::point(end(&values[i]));
            bottom = bottom + weight;
        }
        let mean = top / bottom;
        best = Some(match (best, greatest) {
            (None, true) => mean.hi(),
            (None, false) => mean.lo(),
            (Some(b), true) => b.max(mean.hi()),
            (Some(b), false) => b.min(mean.lo()),
        });
    }
    best.unwrap_or(0.0)
}

fn mean(weights: &[Span], values: &[Span]) -> Span {
    let (lo, hi) = (
        extreme_mean(weights, values, false),
        extreme_mean(weights, values, true),
    );
    // Each end is rounded outwards on its own, so they cannot cross by more than rounding.
    Span::new(lo.min(hi), hi.max(lo))
}

impl Network {
    fn new(declared: &RangedNetwork) -> Result<Self> {
        let total = declared
            .species
            .iter()
            .try_fold(Rational::ZERO, |sum, s| sum.checked_add(s.mass_g))?;
        let mut sides = [Vec::new(), Vec::new()];
        for s in &declared.species {
            sides[usize::from(s.side == GroupSide::B)].push(Member {
                functionality: s.functionality,
                share: exactly(s.mass_g.checked_div(total)?),
                mass: exactly(s.mass_g),
                fixed: exactly(s.fixed_eq),
                inputs: s.eq_per_gram.clone(),
            });
        }
        Ok(Self {
            sides,
            conversion: declared.conversion,
        })
    }

    fn equivalents(&self, side: usize, values: &[Span]) -> Vec<Span> {
        self.sides[side]
            .iter()
            .map(|m| {
                let assayed = sum(m.inputs.iter().map(|&k| values[k])) * m.mass;
                if m.inputs.is_empty() {
                    m.fixed
                } else if m.fixed == zero() {
                    assayed
                } else {
                    m.fixed + assayed
                }
            })
            .collect()
    }

    /// The kinds of group that are in excess somewhere in the box: 0 for A, 1 for B.
    fn excesses(&self, values: &[Span]) -> Vec<usize> {
        let totals = [0, 1].map(|side| sum(self.equivalents(side, values)));
        [0, 1]
            .into_iter()
            .filter(|&side| totals[side].hi() >= totals[1 - side].lo())
            .collect()
    }
}

/// The sol fraction over a box with one kind of group taken to be in excess, and its slope in every input.
#[derive(Clone, Debug)]
struct Smooth {
    sol: Span,
    /// Empty where no slope is known.
    slopes: Vec<Span>,
}

struct Branching<'a> {
    excess: &'a [Member],
    scarce: &'a [Member],
    of_excess: Vec<Span>,
    of_scarce: Vec<Span>,
    total: Span,
    conversion: Span,
}

impl Branching<'_> {
    /// `y` and `φ(x)` at one `x`, both rounded up or both rounded down. `φ` is not yet cut off at one.
    fn step(&self, x: f64, up: bool) -> (f64, f64) {
        let end = |v: Span| Span::point(if up { v.hi() } else { v.lo() });
        let through: Vec<Span> = self
            .excess
            .iter()
            .map(|m| passes_on(m.functionality, Span::point(x)))
            .collect();
        let y = end(self.conversion) * Span::point(extreme_mean(&self.of_excess, &through, up));
        let y = end(unit(y));
        let gained = sum(self
            .of_scarce
            .iter()
            .zip(self.scarce)
            .map(|(e, m)| end(*e) * end(passes_on(m.functionality, y))));
        let total = Span::point(if up { self.total.lo() } else { self.total.hi() });
        let next = end(end(self.conversion) * gained / total);
        (y.lo(), next.lo().max(0.0))
    }

    /// The largest fixed point of the rounded map, nearly. A secant of a concave function, drawn from two points right
    /// of its last root, meets zero right of that root, so the steps approach it from one side.
    fn near_root(&self, up: bool) -> f64 {
        let defect = |x: f64| self.step(x, up).1.min(1.0) - x;
        let (mut right, mut at_right) = (1.0, defect(1.0));
        if at_right >= 0.0 {
            return 1.0;
        }
        let mut x = 1.0 + at_right;
        for _ in 0..80 {
            let here = defect(x);
            if here >= 0.0 || x < 1e-15 || x >= right {
                break;
            }
            let slope = (at_right - here) / (right - x);
            if slope >= 0.0 {
                break;
            }
            (right, at_right) = (x, here);
            x = (x - here / slope).max(0.0);
            if right - x <= 1e-16 {
                break;
            }
        }
        x
    }

    /// Bounds on the largest fixed point for every composition in the box.
    fn survival(&self) -> Span {
        const FIRST: f64 = 4.0 * f64::EPSILON;
        let (mut hi, mut step, guess) = (1.0, FIRST, self.near_root(true));
        while guess + step < 1.0 {
            let x = guess + step;
            if self.step(x, true).1 < x {
                hi = x;
                break;
            }
            step *= 4.0;
        }
        let (mut lo, mut step, guess) = (0.0, FIRST, self.near_root(false).min(hi));
        while step < guess {
            let x = guess - step;
            if self.step(x, false).1.min(1.0) >= x {
                lo = x;
                break;
            }
            step *= 4.0;
        }
        Span::new(lo, hi)
    }

    /// Whether `φ'(0) ≤ 1` everywhere in the box. `φ` is concave, so nothing gels then and the sol is exactly one.
    fn never_gels(&self) -> bool {
        let arms = |side: &[Member]| -> Vec<Span> {
            side.iter().map(|m| count(m.functionality - 1)).collect()
        };
        let through = Span::point(extreme_mean(&self.of_excess, &arms(self.excess), true));
        let gained = sum(self
            .of_scarce
            .iter()
            .zip(arms(self.scarce))
            .map(|(e, a)| *e * a));
        let growth = self.conversion * self.conversion * through * gained / self.total;
        growth.hi() <= 1.0
    }

    fn sol(&self, x: Span, y: Span) -> Span {
        let ends = |side: &[Member], survival: Span| {
            let stops = unit(one() - survival);
            sum(side.iter().map(|m| m.share * power(stops, m.functionality)))
        };
        unit(ends(self.excess, x) + ends(self.scarce, y))
    }

    /// Bounds on the slope of the sol fraction in every input, anywhere in the box.
    fn slopes(&self, x: Span, y: Span, held: bool, inputs: usize, conversion: usize) -> Vec<Span> {
        let c = self.conversion;
        let each = |side: &[Member], z: Span| -> Vec<Span> {
            side.iter().map(|m| passes_on(m.functionality, z)).collect()
        };
        let each_slope = |side: &[Member], z: Span| -> Vec<Span> {
            let stops = unit(one() - z);
            side.iter()
                .map(|m| match m.functionality {
                    0 | 1 => zero(),
                    f => count(f - 1) * power(stops, f - 2),
                })
                .collect()
        };
        let weigh = |values: &[Span]| {
            sum(self.of_scarce.iter().zip(values).map(|(e, v)| *e * *v)) / self.total
        };
        let (through_excess, through_scarce) = (each(self.excess, x), each(self.scarce, y));
        let y_by_x = c * mean(&self.of_excess, &each_slope(self.excess, x));
        let x_by_y = c * weigh(&each_slope(self.scarce, y));
        let reached = weigh(&through_scarce);
        let determinant = one() - y_by_x * x_by_y;
        // At a positive fixed point of a strictly concave map the determinant is positive, however far its bounds reach
        // over the box. Some molecule with three groups or more makes the map strictly concave.
        let branches = self
            .excess
            .iter()
            .chain(self.scarce)
            .any(|m| m.functionality > 2);
        if determinant.hi() <= 0.0 || !branches {
            return Vec::new();
        }
        let falls = |side: &[Member], z: Span| {
            let stops = unit(one() - z);
            -sum(side
                .iter()
                .map(|m| m.share * count(m.functionality) * power(stops, m.functionality - 1)))
        };
        let (sol_by_x, sol_by_y) = (falls(self.excess, x), falls(self.scarce, y));
        (0..inputs)
            .map(|k| {
                let (mut to_x, mut to_y) = (zero(), zero());
                let mut used = false;
                if k == conversion {
                    used = true;
                    to_x = reached;
                    to_y = mean(&self.of_excess, &through_excess);
                }
                for (i, m) in self.excess.iter().enumerate() {
                    if !m.inputs.contains(&k) {
                        continue;
                    }
                    used = true;
                    to_x = to_x - m.mass * c * reached / self.total;
                    if self.excess.len() > 1 {
                        let ahead = sum(self
                            .excess
                            .iter()
                            .zip(&self.of_excess)
                            .enumerate()
                            .filter(|&(j, _)| j != i)
                            .map(|(_, (other, e))| {
                                *e * lead(m.functionality, other.functionality, x)
                            }));
                        to_y = to_y + m.mass * c * ahead / self.total / self.total;
                    }
                }
                for (m, through) in self.scarce.iter().zip(&through_scarce) {
                    if m.inputs.contains(&k) {
                        used = true;
                        to_x = to_x + m.mass * c * *through / self.total;
                    }
                }
                if !used {
                    return zero();
                }
                let change = sol_by_x * (to_x + x_by_y * to_y) + sol_by_y * (to_y + y_by_x * to_x);
                let mut slope = over_positive(change, determinant);
                // The sol is continuous. It is constant where nothing gels, and only y moves where x is held at one.
                if x.lo() <= 0.0 {
                    slope = slope.hull(zero());
                }
                if held {
                    slope = slope.hull(sol_by_y * to_y);
                }
                slope
            })
            .collect()
    }
}

/// One of the two networks, or the number zero, to bound a network on its own.
type Entrant = Option<usize>;

/// A box in the queue, worst bound first.
struct Waiting {
    bound: f64,
    /// Breaks ties, so the search is the same on every machine.
    order: u32,
    region: Region,
    points: Vec<Point>,
    pull: Vec<f64>,
}

impl PartialEq for Waiting {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Waiting {}
impl PartialOrd for Waiting {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Waiting {
    fn cmp(&self, other: &Self) -> Ordering {
        self.bound
            .total_cmp(&other.bound)
            .then(other.order.cmp(&self.order))
    }
}

/// The greatest difference over a region: a bound that holds everywhere, and a value that some point reaches.
struct Greatest {
    bound: f64,
    reached: f64,
    at: Point,
}

fn middle(region: &[[u32; 2]]) -> Point {
    region.iter().map(|[a, b]| a.midpoint(*b)).collect()
}

/// One gram of the network, with every exact input replaced by the first one of the same value.
fn by_value(network: &RangedNetwork, inputs: &[RationalInterval]) -> Result<RangedNetwork> {
    let first = |k: usize| {
        let exact = inputs[k].lo() == inputs[k].hi();
        let same = inputs.iter().position(|other| exact && *other == inputs[k]);
        same.unwrap_or(k)
    };
    let mut mass = Rational::ZERO;
    for s in &network.species {
        mass = mass.checked_add(s.mass_g)?;
    }
    let mut network = network.clone();
    network.conversion = first(network.conversion);
    for s in &mut network.species {
        s.mass_g = s.mass_g.checked_div(mass)?;
        s.fixed_eq = s.fixed_eq.checked_div(mass)?;
        for k in &mut s.eq_per_gram {
            *k = first(*k);
        }
    }
    Ok(network)
}

/// A positive number in units of `1/unit`, rounded down, but not to nothing.
fn whole_units(value: Rational, unit: i128) -> Result<i128> {
    let scaled = value.checked_mul(Rational::integer(unit))?;
    Ok((scaled.numerator() / scaled.denominator()).max(1))
}

fn only(point: &[u32]) -> Region {
    point.iter().map(|&t| [t, t]).collect()
}

impl SolComparison {
    /// `inputs` holds the ranges: equivalents per gram for an assay, a fraction for a conversion.
    pub fn new(networks: [RangedNetwork; 2], inputs: Vec<RationalInterval>) -> Result<Self> {
        if inputs.is_empty() || inputs.len() > MAX_INPUTS {
            return Err(domain(
                format!("a sol comparison needs between 1 and {MAX_INPUTS} uncertain inputs"),
                "Compare recipes with fewer separately assayed slots.",
            ));
        }
        for network in &networks {
            let conversion = inputs.get(network.conversion);
            if !conversion.is_some_and(|c| c.lo() > Rational::ZERO && c.hi() <= Rational::ONE) {
                return Err(domain(
                    "the conversion of the scarcer groups must lie above 0 and not above 1",
                    "Give the conversion range as fractions, such as 0.95,1.",
                ));
            }
            if network.species.len() > MAX_SPECIES {
                return Err(domain(
                    "a network has more species than the model supports",
                    "Merge species that have one functionality and one assay.",
                ));
            }
            for side in [GroupSide::A, GroupSide::B] {
                if !network.species.iter().any(|s| s.side == side) {
                    return Err(domain(
                        "each network needs species with either kind of group",
                        "Include the isocyanate and at least one active-hydrogen ingredient.",
                    ));
                }
            }
            for s in &network.species {
                let known = s.eq_per_gram.iter().enumerate().all(|(place, &k)| {
                    k < inputs.len()
                        && !s.eq_per_gram[..place].contains(&k)
                        && inputs[k].lo() >= Rational::ZERO
                        && networks.iter().all(|n| n.conversion != k)
                });
                if !known
                    || s.functionality == 0
                    || s.functionality > MAX_FUNCTIONALITY
                    || s.mass_g <= Rational::ZERO
                    || s.fixed_eq < Rational::ZERO
                {
                    return Err(domain(
                        "a species has an unusable functionality, mass or assay",
                        "Give each species a positive mass, 1 to 64 groups per molecule and different assays that are not negative.",
                    ));
                }
                let positive = s.fixed_eq > Rational::ZERO
                    || s.eq_per_gram
                        .iter()
                        .any(|&k| inputs[k].lo() > Rational::ZERO);
                if !positive {
                    return Err(domain(
                        "a reactive species may have no groups at all",
                        "Start its assay range above zero, or leave the slot out of the network.",
                    ));
                }
            }
        }
        let per_gram = [0, 1].map(|n| by_value(&networks[n], &inputs));
        let alike = match per_gram {
            [Ok(a), Ok(b)] => a == b,
            // The shares of the masses outgrow 128 bits, so only an identical recipe is known to be the same.
            _ => networks[0] == networks[1],
        };
        Ok(Self {
            networks: [Network::new(&networks[0])?, Network::new(&networks[1])?],
            alike,
            declared: networks,
            inputs,
        })
    }

    /// Every value of every input.
    pub fn everywhere(&self) -> Region {
        self.inputs
            .iter()
            .map(|r| [0, if r.lo() == r.hi() { 0 } else { STEPS }])
            .collect()
    }

    /// The exact value of one input at one step.
    pub fn exact(&self, input: usize, step: u32) -> Result<Rational> {
        let range = self.inputs[input];
        match step {
            0 => Ok(range.lo()),
            STEPS => Ok(range.hi()),
            _ => range.lo().checked_add(
                range
                    .hi()
                    .checked_sub(range.lo())?
                    .checked_mul(Rational::new(step.into(), STEPS.into())?)?,
            ),
        }
    }

    /// The network model's own answer at one point, by [`solve_at`]. It shares no code with the search.
    ///
    /// It is exact, and refuses a point whose fractions outgrow 128 bits.
    pub fn solve_at(&self, network: usize, point: &[u32]) -> Result<NetworkPoint> {
        self.solve(network, point, false)
    }

    /// [`Self::solve_at`] for any point, with the groups per gram rounded to 1e-11 eq and the conversion to 1e-8.
    pub fn solve_near(&self, network: usize, point: &[u32]) -> Result<NetworkPoint> {
        self.solve(network, point, true)
    }

    fn solve(&self, network: usize, point: &[u32], rounded: bool) -> Result<NetworkPoint> {
        let declared = &self.declared[network];
        let (mut a, mut b) = (Vec::new(), Vec::new());
        let mut totals = [Rational::ZERO; 2];
        let mut mass = Rational::ZERO;
        for s in &declared.species {
            mass = mass.checked_add(s.mass_g)?;
        }
        for (index, s) in declared.species.iter().enumerate() {
            let mut per_gram = Rational::ZERO;
            for &k in &s.eq_per_gram {
                per_gram = per_gram.checked_add(self.exact(k, point[k])?)?;
            }
            let mut groups = s.fixed_eq.checked_add(per_gram.checked_mul(s.mass_g)?)?;
            if rounded {
                // Only ratios of groups matter, so whole numbers of any unit will do.
                groups =
                    Rational::integer(whole_units(groups.checked_div(mass)?, 100_000_000_000)?);
            }
            let species = NetworkSpecies::new(
                format!("species-{index}"),
                s.functionality,
                groups.checked_div(Rational::integer(s.functionality.into()))?,
                s.mass_g,
            )?;
            let side = usize::from(s.side == GroupSide::B);
            totals[side] = totals[side].checked_add(groups)?;
            [&mut a, &mut b][side].push(species);
        }
        let mut of_a = self.exact(declared.conversion, point[declared.conversion])?;
        if totals[0] > totals[1] {
            of_a = of_a.checked_mul(totals[1])?.checked_div(totals[0])?;
        }
        if rounded {
            of_a = Rational::new(whole_units(of_a, 100_000_000)?, 100_000_000)?;
        }
        let stated = QuantityInput::specified(
            RationalInterval::point(of_a),
            "one conversion inside the declared range",
        )?;
        solve_at(&NetworkInput::new(a, b, stated)?, of_a)
    }

    fn at(&self, input: usize, step: u32) -> Span {
        let range = self.inputs[input];
        let (lo, hi) = (exactly(range.lo()), exactly(range.hi()));
        match step {
            0 => lo,
            STEPS => hi,
            _ => {
                let share = Span::point(f64::from(step) / f64::from(STEPS));
                lo * (one() - share) + hi * share
            }
        }
    }

    fn values(&self, region: &[[u32; 2]]) -> Vec<Span> {
        let conversion = |k| self.networks.iter().any(|n| n.conversion == k);
        region
            .iter()
            .enumerate()
            .map(|(k, &[a, b])| {
                let value = if a == b {
                    self.at(k, a)
                } else {
                    self.at(k, a).hull(self.at(k, b))
                };
                // A conversion never exceeds one, whatever rounding makes of it.
                if conversion(k) { unit(value) } else { value }
            })
            .collect()
    }

    fn smooth(&self, who: Entrant, excess: usize, values: &[Span], slopes: bool) -> Smooth {
        let Some(network) = who.map(|n| &self.networks[n]) else {
            return Smooth {
                sol: zero(),
                slopes: vec![zero(); values.len()],
            };
        };
        let of_excess = network.equivalents(excess, values);
        let map = Branching {
            excess: &network.sides[excess],
            scarce: &network.sides[1 - excess],
            of_scarce: network.equivalents(1 - excess, values),
            total: sum(of_excess.iter().copied()),
            of_excess,
            conversion: values[network.conversion],
        };
        if map.never_gels() {
            return Smooth {
                sol: one(),
                slopes: vec![zero(); values.len()],
            };
        }
        let x = map.survival();
        let ((low, _), (high, next)) = (map.step(x.lo(), false), map.step(x.hi(), true));
        let y = Span::new(low.min(high), high);
        Smooth {
            sol: map.sol(x, y),
            slopes: if slopes {
                map.slopes(x, y, next > 1.0, values.len(), network.conversion)
            } else {
                Vec::new()
            },
        }
    }

    fn excesses(&self, who: Entrant, values: &[Span]) -> Vec<usize> {
        who.map_or_else(|| vec![0], |n| self.networks[n].excesses(values))
    }

    /// The sol fraction of each entrant at one point.
    fn each(&self, race: [Entrant; 2], point: &[u32]) -> [Span; 2] {
        let values = self.values(&only(point));
        race.map(|who| {
            self.excesses(who, &values)
                .into_iter()
                .map(|side| self.smooth(who, side, &values, false).sol)
                .reduce(|a, b| Span::new(a.lo().max(b.lo()), a.hi().max(b.hi())))
                .unwrap_or_else(one)
        })
    }

    fn difference(&self, race: [Entrant; 2], point: &[u32]) -> Span {
        let [first, second] = self.each(race, point);
        first - second
    }

    /// Bound the difference with a fixed choice of the kind in excess on either side. Also returns a point where the
    /// bound may be reached and how much each input could change the difference.
    fn bound_smooth(
        &self,
        race: [Entrant; 2],
        excess: [usize; 2],
        region: &[[u32; 2]],
    ) -> (f64, Point, Vec<f64>) {
        let mut region = region.to_vec();
        let (mut best, mut pull) = (f64::INFINITY, vec![0.0_f64; region.len()]);
        for _ in 0..4 {
            let values = self.values(&region);
            let [f, g] = [0, 1].map(|i| self.smooth(race[i], excess[i], &values, true));
            best = best.min((f.sol - g.sol).hi());
            if f.slopes.is_empty() || g.slopes.is_empty() {
                pull.fill(f64::INFINITY);
                break;
            }
            let slopes: Vec<Span> = f
                .slopes
                .iter()
                .zip(&g.slopes)
                .map(|(a, b)| *a - *b)
                .collect();
            let mut next = region.clone();
            for (k, &[a, b]) in region.iter().enumerate() {
                if a == b {
                    continue;
                }
                pull[k] = pull[k].max(slopes[k].0.abs().hi() * values[k].0.width());
                if slopes[k].lo() >= 0.0 {
                    next[k] = [b, b];
                } else if slopes[k].hi() <= 0.0 {
                    next[k] = [a, a];
                }
            }
            if next != region {
                region = next;
                continue;
            }
            // Nothing left to fix: from the middle, the slopes limit how far the difference can rise.
            let here = self.values(&only(&middle(&region)));
            let [p, q] = [0, 1].map(|i| self.smooth(race[i], excess[i], &here, false));
            let mut rise = p.sol - q.sol;
            for (k, &[a, b]) in region.iter().enumerate() {
                if a < b {
                    let far = slopes[k] * (values[k] - here[k]);
                    rise = rise + Span::new(0.0, far.hi().max(0.0));
                }
            }
            best = best.min(rise.hi());
            break;
        }
        (best, middle(&region), pull)
    }

    /// Bound the difference over a region. The first network's sol is the larger of its cases, and the second's is at
    /// least each of its own, so the bound is the greatest over the first of the least over the second.
    fn bound(
        &self,
        race: [Entrant; 2],
        region: &[[u32; 2]],
        weights: &[f64],
    ) -> (f64, Vec<Point>, Vec<f64>) {
        let values = self.values(region);
        let (mut bound, mut points) = (f64::NEG_INFINITY, Vec::new());
        let mut pull = vec![0.0_f64; region.len()];
        let others = self.excesses(race[1], &values);
        for i in self.excesses(race[0], &values) {
            let mut least = f64::INFINITY;
            for &j in &others {
                let (top, point, steep) = self.bound_smooth(race, [i, j], region);
                least = least.min(top);
                if !points.contains(&point) {
                    points.push(point);
                }
                for (k, &[a, b]) in region.iter().enumerate() {
                    let share = f64::from(b - a) / f64::from(STEPS);
                    let known = if steep[k].is_finite() {
                        steep[k]
                    } else {
                        weights[k] * share
                    };
                    pull[k] = pull[k].max(known);
                }
            }
            bound = bound.max(least);
        }
        (bound, points, pull)
    }

    /// Look for a large difference: start at the best of the middle and a few corners, then try the ends of each range
    /// in turn. The third result weighs the inputs by how far each moves either network there.
    fn climb(&self, race: [Entrant; 2], region: &[[u32; 2]]) -> (f64, Point, Vec<f64>) {
        let mut starts = vec![middle(region)];
        let mut bits = 0x9E37_79B9_7F4A_7C15_u64;
        for _ in 0..STARTS {
            bits = bits
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            starts.push(
                region
                    .iter()
                    .enumerate()
                    .map(|(k, ends)| ends[usize::from((bits >> (63 - k)) & 1 == 1)])
                    .collect(),
            );
        }
        let mut found: Vec<(f64, Point)> = starts
            .into_iter()
            .map(|p| (self.difference(race, &p).lo(), p))
            .collect();
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut weights = vec![0.0_f64; region.len()];
        for (_, start) in found.iter().take(3) {
            for (k, ends) in region.iter().enumerate() {
                if ends[0] < ends[1] {
                    let [low, high] = ends.map(|t| {
                        let mut point = start.clone();
                        point[k] = t;
                        self.each(race, &point)
                    });
                    // Each network's own change. An input that cancels in the difference still loosens both bounds.
                    let moved =
                        (low[0].lo() - high[0].lo()).abs() + (low[1].lo() - high[1].lo()).abs();
                    weights[k] = weights[k].max(moved);
                }
            }
        }
        let floor = 1e-3 * weights.iter().copied().fold(0.0, f64::max) + 1e-12;
        for w in &mut weights {
            *w += floor;
        }
        let (mut best, mut at) = found.swap_remove(0);
        for _ in 0..3 {
            let before = best;
            for (k, ends) in region.iter().enumerate() {
                for &t in ends {
                    if t == at[k] {
                        continue;
                    }
                    let mut point = at.clone();
                    point[k] = t;
                    let value = self.difference(race, &point).lo();
                    if value > best {
                        (best, at) = (value, point);
                    }
                }
            }
            if best <= before {
                break;
            }
        }
        (best, at, weights)
    }

    /// The greatest difference over a region. Without `within`, stop as soon as its sign is known.
    fn greatest(
        &self,
        race: [Entrant; 2],
        region: &[[u32; 2]],
        within: Option<f64>,
        budget: u32,
    ) -> Greatest {
        let (mut reached, mut at, weights) = self.climb(race, region);
        let (bound, points, pull) = self.bound(race, region, &weights);
        let mut queue = BinaryHeap::from([Waiting {
            bound,
            order: 0,
            region: region.to_vec(),
            points,
            pull,
        }]);
        // The largest bound of any box that is too small to cut.
        let mut floor = f64::NEG_INFINITY;
        let mut order = 0;
        while let Some(worst) = queue.pop() {
            let bound = worst.bound.max(floor);
            assert!(reached <= bound, "a point beats the bound on its box");
            let done = match within {
                None => bound < 0.0 || reached >= 0.0,
                Some(width) => bound - reached <= width,
            };
            if done || order >= budget {
                return Greatest { bound, reached, at };
            }
            for point in worst.points {
                let value = self.difference(race, &point).lo();
                if value > reached {
                    (reached, at) = (value, point);
                }
            }
            let widest = worst
                .region
                .iter()
                .enumerate()
                .filter(|(_, [a, b])| b - a > 1)
                .max_by(|(i, _), (j, _)| worst.pull[*i].total_cmp(&worst.pull[*j]).then(j.cmp(i)));
            let Some((k, &[a, b])) = widest else {
                floor = bound;
                continue;
            };
            let cut = a.midpoint(b);
            for half in [[a, cut], [cut, b]] {
                let mut part = worst.region.clone();
                part[k] = half;
                let (top, points, pull) = self.bound(race, &part, &weights);
                order += 1;
                queue.push(Waiting {
                    bound: top.min(worst.bound),
                    order,
                    region: part,
                    points,
                    pull,
                });
            }
        }
        assert!(reached <= floor, "a point beats the bound on its box");
        Greatest {
            bound: floor,
            reached,
            at,
        }
    }

    /// Bounds on the sol fraction of one network at one point.
    pub fn sol_at(&self, network: usize, point: &[u32]) -> Interval {
        self.each([Some(network), None], point)[0].0
    }

    /// Which network has the larger sol fraction in a region, looking at no more than about `budget` boxes either way.
    pub fn order(&self, region: &[[u32; 2]], budget: u32) -> SolOrder {
        if self.alike {
            return SolOrder::Equal;
        }
        let first = self.greatest([Some(0), Some(1)], region, None, budget);
        if first.bound < 0.0 {
            return SolOrder::SecondHigher;
        }
        let second = self.greatest([Some(1), Some(0)], region, None, budget);
        if second.bound < 0.0 {
            return SolOrder::FirstHigher;
        }
        // Neither bound is negative here, so both are exactly zero.
        if first.bound <= 0.0 && second.bound <= 0.0 {
            return SolOrder::Equal;
        }
        if first.reached >= 0.0 && second.reached >= 0.0 {
            return SolOrder::NotSeparated {
                first: first.at,
                second: second.at,
            };
        }
        SolOrder::Undecided
    }

    fn between(
        &self,
        race: [Entrant; 2],
        region: &[[u32; 2]],
        width: f64,
        budget: u32,
    ) -> SolRange {
        let high = self.greatest(race, region, Some(width), budget);
        let low = self.greatest([race[1], race[0]], region, Some(width), budget);
        SolRange {
            bounds: Interval::new((-low.bound).min(high.bound), high.bound.max(-low.bound)),
            reached: [-low.reached, high.reached],
        }
    }

    /// The range of one network's sol fraction over every value of the inputs.
    pub fn range(&self, network: usize, width: f64, budget: u32) -> SolRange {
        let found = self.between([Some(network), None], &self.everywhere(), width, budget);
        SolRange {
            bounds: unit(Span(found.bounds)).0,
            reached: found.reached.map(|v| v.clamp(0.0, 1.0)),
        }
    }

    /// The range of the first sol fraction minus the second, each input having one value in both networks.
    pub fn difference_range(&self, width: f64, budget: u32) -> SolRange {
        if self.alike {
            return SolRange {
                bounds: Interval::new(0.0, 0.0),
                reached: [0.0; 2],
            };
        }
        self.between([Some(0), Some(1)], &self.everywhere(), width, budget)
    }

    /// Divide the range of one input by what its exact value would settle.
    pub fn settles(&self, input: usize, budget: u32) -> Vec<Part> {
        let mut region = self.everywhere();
        let mut parts: Vec<Part> = Vec::new();
        let mut left = vec![(region[input], 0)];
        while let Some(([from, to], depth)) = left.pop() {
            region[input] = [from, to];
            let settles = match self.order(&region, budget) {
                SolOrder::FirstHigher => Settles::FirstHigher,
                SolOrder::SecondHigher => Settles::SecondHigher,
                SolOrder::Equal => Settles::Equal,
                SolOrder::Undecided => Settles::Open,
                SolOrder::NotSeparated { first, second } => {
                    // Two choices of the other inputs that keep their order whatever this one is. A tie does not
                    // count: where neither network gels, an exact value does settle the question.
                    let keeps = |race: [Entrant; 2], point: &[u32]| {
                        let mut line = only(point);
                        line[input] = [from, to];
                        self.greatest(race, &line, None, budget).bound < 0.0
                    };
                    if keeps([Some(1), Some(0)], &first) && keeps([Some(0), Some(1)], &second) {
                        Settles::Nothing
                    } else {
                        Settles::Open
                    }
                }
            };
            if settles == Settles::Open && depth < DEPTH && to - from > 1 {
                let cut = from.midpoint(to);
                left.push(([cut, to], depth + 1));
                left.push(([from, cut], depth + 1));
                continue;
            }
            match parts.last_mut() {
                Some(last) if last.settles == settles && last.to == from => last.to = to,
                _ => parts.push(Part { from, to, settles }),
            }
        }
        parts
    }
}
