//! Ideal alternating A–B branching statistics and species-resolved sol shares.
//!
//! The least finite-path fixed point describes a loop-free, equal-reactivity
//! network. A rational branching criterion selects the no-gel branch exactly.
//! Above gel, a Krawczyk step certifies the root where it is well conditioned.
//! Close to gel, interval bisection brackets the positive survival root after
//! algebraically removing the trivial zero-survival root. Every returned range
//! encloses this model on its declared support; it carries no empirical grant.

use std::collections::BTreeMap;

use fchem_elements::{Rational, RationalInterval, Result};
use fs_ivl::Interval;

use crate::krawczyk::{MacoskoMillerSystem, RootCertification};
use crate::{FunctionalityDistribution, NetworkInput, domain, rational_enclosure};

const ROOT_WIDTH: f64 = 1e-11;
const MAX_ROOT_STEPS: u32 = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupSide {
    A,
    B,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkRegime {
    NoGel,
    CrossesGel,
    GelThroughout,
}

/// A species' fraction of the complete input mass that belongs to the sol.
/// Fragment sizes and diffusivities remain unspecified by this recursion.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeciesSol {
    side: GroupSide,
    initial_mass_fraction: Rational,
    sol_fraction: Interval,
}

impl SpeciesSol {
    pub fn side(&self) -> GroupSide {
        self.side
    }
    pub fn initial_mass_fraction(&self) -> Rational {
        self.initial_mass_fraction
    }
    pub fn sol_fraction(&self) -> Interval {
        self.sol_fraction
    }
}

/// Numerical accounting for one selected conversion. The finite-path intervals
/// enclose the root. The residual bounds the fixed-point defect at their
/// midpoint, and does not stand in for a bound on the root error.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RootReceipt {
    pub steps: u32,
    pub survival_root_width: f64,
    pub midpoint_residual_upper: f64,
    pub certification: RootCertification,
}

/// Immutable solution at one selected conversion from the original input range.
#[derive(Debug, Clone, PartialEq)]
pub struct NetworkPoint {
    input: NetworkInput,
    conversion_a: Rational,
    conversion_b: Rational,
    gelled: bool,
    finite_a: Interval,
    finite_b: Interval,
    sol_fraction: Interval,
    species_sol: BTreeMap<String, SpeciesSol>,
    dangling_fraction: Option<Interval>,
    junction_mol: Interval,
    strand_mol: Interval,
    phantom_strand_mol: Interval,
    receipt: RootReceipt,
}

impl NetworkPoint {
    pub fn input(&self) -> &NetworkInput {
        &self.input
    }
    pub fn total_mass_g(&self) -> Rational {
        self.input.total_mass_g()
    }
    pub fn conversion_a(&self) -> Rational {
        self.conversion_a
    }
    pub fn conversion_b(&self) -> Rational {
        self.conversion_b
    }
    pub fn gelled(&self) -> bool {
        self.gelled
    }
    pub fn finite_a(&self) -> Interval {
        self.finite_a
    }
    pub fn finite_b(&self) -> Interval {
        self.finite_b
    }
    pub fn sol_fraction(&self) -> Interval {
        self.sol_fraction
    }
    pub fn species_sol(&self) -> &BTreeMap<String, SpeciesSol> {
        &self.species_sol
    }
    pub fn dangling_fraction(&self) -> Option<Interval> {
        self.dangling_fraction
    }
    pub fn junction_mol(&self) -> Interval {
        self.junction_mol
    }
    pub fn strand_mol(&self) -> Interval {
        self.strand_mol
    }
    /// Sum of (m/2 − 1) times the amount of each m-path junction, m ≥ 3.
    /// This retains the same-junction relation between strands and junctions.
    pub fn phantom_strand_mol(&self) -> Interval {
        self.phantom_strand_mol
    }
    pub fn receipt(&self) -> RootReceipt {
        self.receipt
    }
}

/// Model ranges over the declared conversion interval. Sol and junction/strand
/// counts are monotone. Dangling-unit probabilities include interior extrema.
#[derive(Debug, Clone, PartialEq)]
pub struct NetworkSolution {
    low_conversion: NetworkPoint,
    high_conversion: NetworkPoint,
    species_sol: BTreeMap<String, SpeciesSol>,
    dangling_fraction: Option<Interval>,
}

impl NetworkSolution {
    pub fn input(&self) -> &NetworkInput {
        self.low_conversion.input()
    }
    pub fn total_mass_g(&self) -> Rational {
        self.input().total_mass_g()
    }
    pub fn low_conversion(&self) -> &NetworkPoint {
        &self.low_conversion
    }
    pub fn high_conversion(&self) -> &NetworkPoint {
        &self.high_conversion
    }
    pub fn conversion_a(&self) -> RationalInterval {
        self.input().conversion_a().bounds()
    }
    pub fn regime(&self) -> NetworkRegime {
        match (self.low_conversion.gelled, self.high_conversion.gelled) {
            (false, false) => NetworkRegime::NoGel,
            (false, true) => NetworkRegime::CrossesGel,
            _ => NetworkRegime::GelThroughout,
        }
    }
    pub fn finite_a(&self) -> Interval {
        self.low_conversion
            .finite_a
            .hull(self.high_conversion.finite_a)
    }
    pub fn finite_b(&self) -> Interval {
        self.low_conversion
            .finite_b
            .hull(self.high_conversion.finite_b)
    }
    pub fn sol_fraction(&self) -> Interval {
        self.low_conversion
            .sol_fraction
            .hull(self.high_conversion.sol_fraction)
    }
    pub fn species_sol(&self) -> &BTreeMap<String, SpeciesSol> {
        &self.species_sol
    }
    /// Present when some supported conversions form a network. If the interval
    /// crosses gel, zero includes the limiting value at the onset of the gel.
    pub fn dangling_fraction(&self) -> Option<Interval> {
        self.dangling_fraction
    }
    pub fn junction_mol(&self) -> Interval {
        self.low_conversion
            .junction_mol
            .hull(self.high_conversion.junction_mol)
    }
    pub fn strand_mol(&self) -> Interval {
        self.low_conversion
            .strand_mol
            .hull(self.high_conversion.strand_mol)
    }
    pub fn phantom_strand_mol(&self) -> Interval {
        self.low_conversion
            .phantom_strand_mol
            .hull(self.high_conversion.phantom_strand_mol)
    }
}

fn zero() -> Interval {
    Interval::point(0.0)
}

fn one() -> Interval {
    Interval::point(1.0)
}

fn unit(value: Interval) -> Interval {
    // These expressions are probabilities throughout their declared domains.
    // Intersecting that known range keeps outward rounding inside the domain
    // of the subsequent probability polynomials.
    Interval::new(value.lo().max(0.0), value.hi().min(1.0))
}

fn nonnegative(value: Interval) -> Interval {
    Interval::new(value.lo().max(0.0), value.hi())
}

fn power(base: Interval, mut exponent: u32) -> Interval {
    if exponent == 0 || base == one() {
        return one();
    }
    if base == zero() {
        return zero();
    }
    let mut factor = base;
    let mut result = one();
    while exponent > 0 {
        if exponent & 1 == 1 {
            result = unit(result * factor);
        }
        exponent >>= 1;
        if exponent > 0 {
            factor = unit(factor * factor);
        }
    }
    result
}

/// S(q) = sum_f a_f (1 + q + ... + q^(f−2)). With A(q) the
/// group-weighted excess-functionality generating function, 1−A(q)=(1−q)S(q).
fn survival_coefficients(side: &FunctionalityDistribution) -> Result<Vec<Interval>> {
    let maximum = side.groups().keys().next_back().copied().unwrap_or(1);
    let mut tail = Rational::ZERO;
    let mut coefficients = Vec::new();
    for f in (2..=maximum).rev() {
        tail = tail.checked_add(side.groups().get(&f).copied().unwrap_or(Rational::ZERO))?;
        coefficients.push(rational_enclosure(tail));
    }
    coefficients.reverse();
    Ok(coefficients)
}

fn polynomial(coefficients: &[Interval], value: Interval) -> Interval {
    coefficients.iter().rev().fold(zero(), |sum, coefficient| {
        nonnegative(sum * value + *coefficient)
    })
}

struct BranchingMap {
    a: Vec<Interval>,
    b: Vec<Interval>,
    p_a: Interval,
    p_b: Interval,
}

impl BranchingMap {
    fn survival_b(&self, survival_a: f64) -> Interval {
        let survival = Interval::point(survival_a);
        unit(self.p_b * survival * polynomial(&self.a, unit(one() - survival)))
    }

    /// Dividing the nonzero survival equation by survival_A leaves a decreasing
    /// function. Its sign brackets the unique positive solution without the
    /// ill-conditioned subtraction of two nearly equal finite probabilities.
    fn ratio_minus_one(&self, survival_a: f64) -> Interval {
        let q_a = unit(one() - Interval::point(survival_a));
        let q_b = unit(one() - self.survival_b(survival_a));
        self.p_a * self.p_b * polynomial(&self.a, q_a) * polynomial(&self.b, q_b) - one()
    }

    fn finite_b(&self, survival: Interval) -> Interval {
        let lower = self.survival_b(survival.lo());
        let upper = self.survival_b(survival.hi());
        unit(one() - Interval::new(lower.lo(), upper.hi()))
    }

    fn root(&self) -> Result<(Interval, u32)> {
        // The exact rational branching factor is >1 on entry. Its survival
        // ratio at zero is >1, while the ratio at one is <=1 because p_A<=1.
        let mut lo = 0.0;
        let mut hi = 1.0;
        for step in 1..=MAX_ROOT_STEPS {
            if hi - lo <= ROOT_WIDTH {
                return Ok((Interval::new(lo, hi), step - 1));
            }
            let mid = f64::midpoint(lo, hi);
            let at_mid = self.ratio_minus_one(mid);
            if at_mid.lo() > 0.0 {
                lo = mid;
            } else if at_mid.hi() < 0.0 {
                hi = mid;
            } else {
                // A point with an interval residual containing zero supplies
                // no sign. Try points either side; never choose a side from a
                // rounded residual or declare convergence just from its size.
                let left = f64::midpoint(lo, mid);
                let right = f64::midpoint(mid, hi);
                if self.ratio_minus_one(left).lo() > 0.0 {
                    lo = left;
                }
                if self.ratio_minus_one(right).hi() < 0.0 {
                    hi = right;
                }
            }
        }
        Err(domain(
            "the finite-path root could not be enclosed to the supported numerical tolerance",
            "Use better-conditioned functionality and conversion inputs or a higher-precision network solver; a small residual alone does not certify this root.",
        ))
    }

    fn residual(&self, finite_a: Interval, finite_b: Interval) -> f64 {
        let x = Interval::point(finite_a.midpoint());
        let y = Interval::point(finite_b.midpoint());
        let residual_a = one() - self.p_a * (one() - y) * polynomial(&self.b, y) - x;
        let residual_b = one() - self.p_b * (one() - x) * polynomial(&self.a, x) - y;
        residual_a.abs().hi().max(residual_b.abs().hi())
    }
}

fn species_inventory(
    input: &NetworkInput,
    finite_a: Interval,
    finite_b: Interval,
) -> Result<(BTreeMap<String, SpeciesSol>, Interval)> {
    let mut inventory = BTreeMap::new();
    for (side, species, finite) in [
        (GroupSide::A, input.a(), finite_a),
        (GroupSide::B, input.b(), finite_b),
    ] {
        for item in species {
            let fraction = item.mass_g().checked_div(input.total_mass_g())?;
            let probability = power(finite, item.functionality());
            // These are exact model endpoints, not small-value thresholds.
            // Outward floating multiplication would widen 0 to a subnormal
            // interval and manufacture an unresolved mobile-mass support.
            let share = if fraction.is_zero() || probability == zero() {
                zero()
            } else {
                unit(rational_enclosure(fraction) * probability)
            };
            inventory.insert(
                item.name().to_owned(),
                SpeciesSol {
                    side,
                    initial_mass_fraction: fraction,
                    sol_fraction: share,
                },
            );
        }
    }
    let total = inventory.values().fold(zero(), |sum, row| {
        if row.sol_fraction == zero() {
            sum
        } else if sum == zero() {
            row.sol_fraction
        } else {
            nonnegative(sum + row.sol_fraction)
        }
    });
    Ok((inventory, unit(total)))
}

fn dangling_at(finite: Interval, functionality: u32) -> Interval {
    if functionality == 0 || finite == one() {
        return zero();
    }
    if finite == zero() {
        return if functionality == 1 { one() } else { zero() };
    }
    unit(
        Interval::point(f64::from(functionality))
            * (one() - finite)
            * power(finite, functionality - 1),
    )
}

/// Each f(1−q)q^(f−1) is unimodal, with its maximum at q=(f−1)/f.
/// Endpoint-only evaluation of dangling mass would miss this interior peak.
fn dangling_range(finite: Interval, functionality: u32) -> Result<Interval> {
    if functionality == 0 {
        return Ok(zero());
    }
    let left = dangling_at(Interval::point(finite.lo()), functionality);
    let right = dangling_at(Interval::point(finite.hi()), functionality);
    let minimum = left.lo().min(right.lo());
    let mut maximum = left.hi().max(right.hi());
    let critical = rational_enclosure(Rational::new(
        i128::from(functionality - 1),
        i128::from(functionality),
    )?);
    if finite.intersect(critical).is_some() {
        maximum = maximum.max(dangling_at(unit(critical), functionality).hi());
    }
    Ok(Interval::new(minimum, maximum))
}

fn dangling_total(
    input: &NetworkInput,
    a: Interval,
    b: Interval,
    sol: Interval,
) -> Result<Interval> {
    let mut total = zero();
    for (species, finite) in [(input.a(), a), (input.b(), b)] {
        for item in species {
            let fraction = rational_enclosure(item.mass_g().checked_div(input.total_mass_g())?);
            total = total + fraction * dangling_range(finite, item.functionality())?;
        }
    }
    let gel_upper = unit(one() - sol).hi();
    Ok(Interval::new(
        total.lo().max(0.0),
        total.hi().min(gel_upper),
    ))
}

fn junction_counts(side: &FunctionalityDistribution, finite: Interval) -> Result<[Interval; 3]> {
    let maximum = side.groups().keys().next_back().copied().unwrap_or(0) as usize;
    let survival = unit(one() - finite);
    let mut finite_powers = vec![one(); maximum + 1];
    let mut survival_powers = vec![one(); maximum + 1];
    for n in 1..=maximum {
        finite_powers[n] = power(finite, n as u32);
        survival_powers[n] = power(survival, n as u32);
    }
    let mut counts = [zero(); 3];
    for (&f, number_share) in side.number_fractions() {
        if f < 3 {
            continue;
        }
        let amount = rational_enclosure(number_share.checked_mul(side.molecule_mol())?);
        let mut choose = 1u128;
        let mut per_molecule = [zero(); 3];
        for m in 1..=f {
            // Functionality is at most 64. Every coefficient and intermediate
            // binomial product fits u128, and each coefficient fits i128.
            choose = choose * u128::from(f - m + 1) / u128::from(m);
            if m >= 3 {
                let probability = unit(
                    rational_enclosure(Rational::integer(choose as i128))
                        * finite_powers[(f - m) as usize]
                        * survival_powers[m as usize],
                );
                per_molecule[0] = per_molecule[0] + probability;
                per_molecule[1] =
                    per_molecule[1] + Interval::point(f64::from(m) / 2.0) * probability;
                per_molecule[2] =
                    per_molecule[2] + Interval::point(f64::from(m - 2) / 2.0) * probability;
            }
        }
        for (sum, per_unit) in counts.iter_mut().zip(per_molecule) {
            *sum = nonnegative(*sum + amount * per_unit);
        }
    }
    Ok(counts)
}

/// Solve one conversion already inside the caller's declared interval.
pub fn solve_at(input: &NetworkInput, conversion_a: Rational) -> Result<NetworkPoint> {
    if !input.conversion_a().bounds().contains(conversion_a) {
        return Err(domain(
            "the selected network conversion is outside the declared input interval",
            "Select a conversion from the stated range or provide a new sourced conversion declaration.",
        ));
    }
    let conversion_b = conversion_a.checked_mul(input.ratio_a_to_b())?;
    let reproduction = conversion_a
        .checked_mul(conversion_b)?
        .checked_mul(input.side_a().group_average().checked_sub(Rational::ONE)?)?
        .checked_mul(input.side_b().group_average().checked_sub(Rational::ONE)?)?;
    let gelled = reproduction > Rational::ONE;
    let perfect = conversion_a == Rational::ONE
        && conversion_b == Rational::ONE
        && !input.side_a().groups().contains_key(&1)
        && !input.side_b().groups().contains_key(&1);
    let (finite_a, finite_b, receipt) = if !gelled || perfect {
        let finite = if gelled { zero() } else { one() };
        (
            finite,
            finite,
            RootReceipt {
                steps: 0,
                survival_root_width: 0.0,
                midpoint_residual_upper: 0.0,
                certification: RootCertification::ExactBoundary,
            },
        )
    } else {
        let map = BranchingMap {
            a: survival_coefficients(input.side_a())?,
            b: survival_coefficients(input.side_b())?,
            p_a: unit(rational_enclosure(conversion_a)),
            p_b: unit(rational_enclosure(conversion_b)),
        };
        let system = MacoskoMillerSystem::new(
            input.side_a(),
            input.side_b(),
            conversion_a,
            conversion_b,
        )?;
        // Just above gel the Jacobian is nearly singular, so a certified box can be far wider than the bracket below
        // reaches: 1.7e-7 for A3+B2 at a conversion 6e-8 past the gel point. Keep whichever method meets `ROOT_WIDTH`.
        let certificate = system
            .solve_certified()
            .ok()
            .filter(|c| c.enclosure.iter().all(|q| q.width() <= ROOT_WIDTH));
        if let Some(cert) = certificate {
            let a = unit(cert.enclosure[0]);
            let b = unit(cert.enclosure[1]);
            (
                a,
                b,
                RootReceipt {
                    steps: cert.iterations,
                    survival_root_width: a.width().max(b.width()),
                    midpoint_residual_upper: map.residual(a, b),
                    certification: RootCertification::KrawczykUnique {
                        contraction_norm_upper: cert.contraction_norm_upper,
                    },
                },
            )
        } else {
            let (survival, steps) = map.root()?;
            let a = unit(one() - survival);
            let b = map.finite_b(survival);
            (
                a,
                b,
                RootReceipt {
                    steps,
                    survival_root_width: survival.width(),
                    midpoint_residual_upper: map.residual(a, b),
                    certification: RootCertification::SignBracketFallback,
                },
            )
        }
    };
    let (species_sol, sol) = species_inventory(input, finite_a, finite_b)?;
    let sol_fraction = if gelled { sol } else { one() };
    let mut counts = [zero(); 3];
    if gelled {
        let a = junction_counts(input.side_a(), finite_a)?;
        let b = junction_counts(input.side_b(), finite_b)?;
        for index in 0..3 {
            counts[index] = nonnegative(a[index] + b[index]);
        }
    }
    let dangling_fraction = if gelled {
        Some(dangling_total(input, finite_a, finite_b, sol_fraction)?)
    } else {
        None
    };
    Ok(NetworkPoint {
        input: input.clone(),
        conversion_a,
        conversion_b,
        gelled,
        finite_a,
        finite_b,
        sol_fraction,
        species_sol,
        dangling_fraction,
        junction_mol: counts[0],
        strand_mol: counts[1],
        phantom_strand_mol: counts[2],
        receipt,
    })
}

/// Enclose every ideal network in the declared conversion interval.
pub fn solve(input: &NetworkInput) -> Result<NetworkSolution> {
    let range = input.conversion_a().bounds();
    let low_conversion = solve_at(input, range.lo())?;
    let high_conversion = if range.lo() == range.hi() {
        low_conversion.clone()
    } else {
        solve_at(input, range.hi())?
    };
    let mut species_sol = low_conversion.species_sol.clone();
    for (name, share) in &mut species_sol {
        share.sol_fraction = share
            .sol_fraction
            .hull(high_conversion.species_sol[name].sol_fraction);
    }
    let dangling_fraction = if high_conversion.gelled {
        Some(dangling_total(
            input,
            low_conversion.finite_a.hull(high_conversion.finite_a),
            low_conversion.finite_b.hull(high_conversion.finite_b),
            low_conversion
                .sol_fraction
                .hull(high_conversion.sol_fraction),
        )?)
    } else {
        None
    };
    Ok(NetworkSolution {
        low_conversion,
        high_conversion,
        species_sol,
        dangling_fraction,
    })
}
