//! Interval molar mass over exact element counts (BD-032.03; plan §13.1).
//!
//! `Σ count_i × [lo_i, hi_i]` over the pinned standard atomic weights, computed twice from the same inputs:
//! exactly, with rational endpoints, and with fs-ivl's outward-rounded `f64` interval arithmetic (the plan's
//! arithmetic). Both are enclosures; the `f64` one always contains the exact one. The relative molecular mass is
//! dimensionless. Molar mass multiplies it by the molar mass constant `M_u` from the pack (CODATA 2022, `value ± k·u`):
//! since the 2019 SI `M_u` is not exactly 1 g/mol, and for F, P or Cs the difference exceeds the table's half-width.
//!
//! The result is an enclosure, never a colour: only `fchem-admit` (BD-050) can mint `Verified{lo, hi}` from it, and
//! then only under the table's normal-material predicate (§13.1). It says nothing about a batch's purity, identity or
//! isotopic composition (G-ID-92). Isotope-labelled counts are BD-551's and refuse here.

use crate::table::AtomicWeightTable;
use crate::{Element, Rational, RationalInterval, Refusal, RefusalCode, Result};
use fs_ivl::interval::Interval;
use std::collections::BTreeMap;

/// The largest count `f64` represents exactly; fs-ivl needs exact point counts.
pub const MAX_EXACT_COUNT: i128 = 1 << 53;

/// Units a molar mass can be stated in. kg/mol is the SI unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MolarMassUnit {
    GramPerMole,
    KilogramPerMole,
}

impl MolarMassUnit {
    /// Grams per mole in one of this unit, exactly (1 kg/mol = 1000 g/mol).
    fn grams_per_mole(self) -> Rational {
        match self {
            Self::GramPerMole => Rational::ONE,
            Self::KilogramPerMole => Rational::integer(1000),
        }
    }

    pub const fn symbol(self) -> &'static str {
        match self {
            Self::GramPerMole => "g/mol",
            Self::KilogramPerMole => "kg/mol",
        }
    }
}

/// A mass enclosure: exact rational endpoints and the fs-ivl outward-rounded `f64` interval that contains them.
#[derive(Clone, Copy, Debug)]
pub struct MassEnclosure {
    exact: RationalInterval,
    enclosure: Interval,
}

/// Two enclosures are equal when their exact intervals are equal and their `f64` bounds are bit-identical (BD-551.02:
/// claims compare by value).
impl PartialEq for MassEnclosure {
    fn eq(&self, other: &Self) -> bool {
        self.exact == other.exact
            && self.enclosure.lo().to_bits() == other.enclosure.lo().to_bits()
            && self.enclosure.hi().to_bits() == other.enclosure.hi().to_bits()
    }
}

impl MassEnclosure {
    /// Wrap an exact interval with its tightest `f64` enclosure. This makes no molar-mass claim; it exists so a caller
    /// can state a comparison value (and so tests can plant a defective one).
    pub fn from_exact(exact: RationalInterval) -> Result<Self> {
        Ok(Self {
            exact,
            enclosure: outward(exact)?,
        })
    }

    /// The exact rational enclosure.
    pub const fn exact(&self) -> RationalInterval {
        self.exact
    }

    /// The fs-ivl outward-rounded enclosure; it contains [`MassEnclosure::exact`].
    pub const fn enclosure(&self) -> Interval {
        self.enclosure
    }

    /// Whether the exact enclosure contains `value`.
    pub fn contains(&self, value: Rational) -> bool {
        self.exact.contains(value)
    }
}

/// Element counts as exact integers, e.g. H₂O as `{H: 2, O: 1}`.
pub type ElementCounts = BTreeMap<Element, i128>;

/// The relative molecular mass `Σ count_i × Ar_i` (dimensionless) as an enclosure.
///
/// Refuses: an empty or all-zero count vector or a negative count (`FCHEM-ID-COMPOSITION-UNCLOSED`); an element
/// with no standard atomic weight in the pack (`FCHEM-ID-UNKNOWN-ELEMENT`); a count above 2^53 or exact arithmetic
/// beyond `i128` (`FCHEM-NUM-OVERFLOW`).
pub fn relative_molecular_mass(
    table: &AtomicWeightTable,
    counts: &ElementCounts,
) -> Result<MassEnclosure> {
    let terms: Vec<(Element, i128)> = counts.iter().map(|(e, n)| (*e, *n)).collect();
    enclosure_sum(&terms, |element| {
        Ok(table.standard_atomic_weight(element)?.interval)
    })
}

/// `Σ count_i × w_i` over `terms`, exact and with fs-ivl outward rounding, taking each weight from `weight` (the
/// standard interval of an element, or a nuclide's mass interval for an isotope-labelled atom; BD-551.02). Refuses as
/// [`relative_molecular_mass`] does; a weight is read only for a positive count.
pub(crate) fn enclosure_sum<K: Copy + std::fmt::Display>(
    terms: &[(K, i128)],
    weight: impl Fn(K) -> Result<RationalInterval>,
) -> Result<MassEnclosure> {
    if terms.iter().all(|(_, count)| *count == 0) {
        return Err(Refusal::new(
            RefusalCode::CompositionUnclosed,
            "a molar mass needs at least one atom",
            "Supply a non-empty element-count vector.",
        ));
    }
    let mut exact = RationalInterval::point(Rational::ZERO);
    let mut enclosure = Interval::point(0.0);
    for (element, count) in terms {
        if *count < 0 {
            return Err(Refusal::new(
                RefusalCode::CompositionUnclosed,
                format!("{element} has negative count {count}"),
                "Element counts are non-negative integers.",
            ));
        }
        if *count == 0 {
            continue;
        }
        if *count > MAX_EXACT_COUNT {
            return Err(Refusal::new(
                RefusalCode::Overflow,
                format!("{element} count {count} exceeds 2^53, the largest exact f64 count"),
                "Split the composition or state it per repeat unit; never round a count.",
            ));
        }
        let weight = weight(*element)?;
        exact = exact
            .checked_add(RationalInterval::point(Rational::integer(*count)).checked_mul(weight)?)?;
        enclosure = enclosure + Interval::point(*count as f64) * outward(weight)?;
    }
    Ok(MassEnclosure { exact, enclosure })
}

/// Molar mass `Mr × M_u` in `unit`, with the pack's `M_u`, as an enclosure.
pub fn molar_mass(
    table: &AtomicWeightTable,
    counts: &ElementCounts,
    unit: MolarMassUnit,
) -> Result<MassEnclosure> {
    let m_u = table.molar_mass_constant().interval_g_per_mol;
    molar_mass_with(
        table,
        counts,
        UnitInterval {
            value: m_u,
            unit: MolarMassUnit::GramPerMole,
        },
        unit,
    )
}

/// An exact interval with its declared molar-mass unit: a unit-tagged input on the data path (CG3-04).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitInterval {
    pub value: RationalInterval,
    pub unit: MolarMassUnit,
}

/// Molar mass `Mr × M_u` in `unit`, with `M_u` supplied in either unit. The constant is converted to g/mol through
/// [`convert`], multiplied, and the product converted to `unit`, so SI (kg/mol) and g/mol inputs meet on one path.
pub fn molar_mass_with(
    table: &AtomicWeightTable,
    counts: &ElementCounts,
    m_u: UnitInterval,
    unit: MolarMassUnit,
) -> Result<MassEnclosure> {
    let mr = relative_molecular_mass(table, counts)?;
    scale_by_molar_mass_constant(mr, m_u, unit)
}

/// `Mr × M_u` in `unit`: the constant converted to g/mol, multiplied, and the product converted to `unit` (the one path
/// every molar mass takes, ordinary or isotope-specific).
pub(crate) fn scale_by_molar_mass_constant(
    mr: MassEnclosure,
    m_u: UnitInterval,
    unit: MolarMassUnit,
) -> Result<MassEnclosure> {
    let m_u = convert(
        MassEnclosure {
            exact: m_u.value,
            enclosure: outward(m_u.value)?,
        },
        m_u.unit,
        MolarMassUnit::GramPerMole,
    )?;
    let in_grams = MassEnclosure {
        exact: mr.exact.checked_mul(m_u.exact)?,
        enclosure: mr.enclosure * m_u.enclosure,
    };
    convert(in_grams, MolarMassUnit::GramPerMole, unit)
}

/// Convert an enclosure between units through the runtime path: exact rational scaling, and fs-ivl division by the
/// exact factor (one outward-rounded operation, so at most one ulp of widening per bound per conversion).
pub fn convert(
    value: MassEnclosure,
    from: MolarMassUnit,
    to: MolarMassUnit,
) -> Result<MassEnclosure> {
    if from == to {
        return Ok(value);
    }
    // v [to] = v [from] × grams_per_mole(from) / grams_per_mole(to); the factor is 1000 or 1/1000 here.
    let factor = from.grams_per_mole().checked_div(to.grams_per_mole())?;
    let exact = value.exact.checked_mul(RationalInterval::point(factor))?;
    let enclosure = if factor >= Rational::ONE {
        value.enclosure * Interval::point(rational_to_f64_exact(factor)?)
    } else {
        // 1/1000 has no exact f64; divide by the exact inverse instead.
        value.enclosure
            / Interval::point(rational_to_f64_exact(Rational::ONE.checked_div(factor)?)?)
    };
    Ok(MassEnclosure { exact, enclosure })
}

/// The tightest `f64` interval that contains the exact rational interval.
pub fn outward(interval: RationalInterval) -> Result<Interval> {
    Ok(Interval::new(
        f64_at_or_below(interval.lo())?,
        f64_at_or_above(interval.hi())?,
    ))
}

/// The largest `f64` not above `value`.
pub fn f64_at_or_below(value: Rational) -> Result<f64> {
    let mut x = approximate(value);
    while Rational::from_f64_exact(x)? > value {
        x = x.next_down();
    }
    while Rational::from_f64_exact(x.next_up()).is_ok_and(|next| next <= value) {
        x = x.next_up();
    }
    Ok(x)
}

/// The smallest `f64` not below `value`.
pub fn f64_at_or_above(value: Rational) -> Result<f64> {
    let mut x = approximate(value);
    while Rational::from_f64_exact(x)? < value {
        x = x.next_up();
    }
    while Rational::from_f64_exact(x.next_down()).is_ok_and(|next| next >= value) {
        x = x.next_down();
    }
    Ok(x)
}

/// `value` as an `f64` only when that is exact.
fn rational_to_f64_exact(value: Rational) -> Result<f64> {
    let x = approximate(value);
    if Rational::from_f64_exact(x)? == value {
        Ok(x)
    } else {
        Err(Refusal::new(
            RefusalCode::Overflow,
            format!("{value} has no exact f64 value"),
            "Use a conversion factor that binary64 represents exactly.",
        ))
    }
}

/// Within a few ulps of `value`; the callers above correct it exactly.
fn approximate(value: Rational) -> f64 {
    value.numerator() as f64 / value.denominator() as f64
}
