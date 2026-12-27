//! The molecular-weight-distribution artefact with its basis (plan §13.4, §13.5; CG0-12; BD-038.01, BD-038.02).
//!
//! An [`Mwd`] is a number- or weight-basis distribution given either as a named parametric form (Flory–Schulz or
//! Schulz–Zimm, with the moments the artefact states) or as a tabulated GPC trace with its calibration basis. Mn and
//! Mw are exact rationals or rational intervals in g/mol, never integers, and are never rounded into atom counts
//! (CG0-01). They come from the artefact and inherit its supplier's or measurement's claim; nothing here derives them
//! from a name (§13.5).
//!
//! Validation (CG0-12): Mw ≥ Mn ≥ 10 g/mol and Đ ≥ 1, with exact or interval arithmetic only (molar masses below
//! 10 g/mol refuse `FCHEM-IO-MWD-INVALID` to catch kDa-for-g/mol slips; `fc-bd-001-ni7ah`). Anything else refuses
//! `FCHEM-IO-MWD-INVALID`. A distribution is never inferred from moments (INV-ID-91): no constructor takes moments
//! alone and returns a distribution, and a parametric family enters only as a named assumption that
//! [`Mwd::named_assumption`] prints.
//!
//! PD-14 (Mn as an integer) is refused by type:
//!
//! ```compile_fail,E0308
//! use fchem_polymer::MolarMass;
//! let mn = MolarMass::exact(2000_i64); // an integer is not a molar mass
//! ```
//!
//! and the same value as an exact rational is accepted:
//!
//! ```
//! use fchem_elements::Rational;
//! use fchem_polymer::MolarMass;
//! let mn = MolarMass::exact(Rational::integer(2000));
//! assert_eq!(mn.enclosure().lo(), Rational::integer(2000));
//! ```
//!
//! No API returns a distribution from Mn and Mw alone:
//!
//! ```compile_fail,E0599
//! use fchem_elements::Rational;
//! use fchem_polymer::{MolarMass, Mwd, MwdBasis};
//! let m = MolarMass::exact(Rational::integer(2000));
//! let _ = Mwd::from_moments(MwdBasis::Number, m, m);
//! ```

use crate::refusal::Refusal;
use fchem_elements::{Rational, RationalInterval};
use std::fmt;

/// The basis of a distribution: number fractions or weight fractions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MwdBasis {
    Number,
    Weight,
}

impl MwdBasis {
    pub(crate) const fn tag(self) -> u8 {
        match self {
            MwdBasis::Number => 1,
            MwdBasis::Weight => 2,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            MwdBasis::Number => "number",
            MwdBasis::Weight => "weight",
        }
    }
}

/// An exact rational or a closed rational interval.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Value {
    Exact(Rational),
    Interval(RationalInterval),
}

impl Value {
    fn from_interval(value: RationalInterval) -> Self {
        if value.lo() == value.hi() {
            Value::Exact(value.lo())
        } else {
            Value::Interval(value)
        }
    }

    /// The value as a closed interval (a point for an exact value).
    pub fn enclosure(self) -> RationalInterval {
        match self {
            Value::Exact(value) => RationalInterval::point(value),
            Value::Interval(interval) => interval,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Exact(value) => write!(f, "{value}"),
            Value::Interval(interval) => write!(f, "{interval}"),
        }
    }
}

/// A molar mass in g/mol as the artefact states it. There is no constructor from an integer (PD-14).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MolarMass(pub(crate) Value);

impl MolarMass {
    pub const fn exact(value: Rational) -> Self {
        Self(Value::Exact(value))
    }

    /// A stated enclosure; a point interval is the exact value.
    pub fn interval(value: RationalInterval) -> Self {
        Self(Value::from_interval(value))
    }

    pub const fn value(self) -> Value {
        self.0
    }

    pub fn enclosure(self) -> RationalInterval {
        self.0.enclosure()
    }
}

/// A dispersity Đ = Mw/Mn as the artefact states it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Dispersity(pub(crate) Value);

impl Dispersity {
    pub const fn exact(value: Rational) -> Self {
        Self(Value::Exact(value))
    }

    /// A stated enclosure; a point interval is the exact value.
    pub fn interval(value: RationalInterval) -> Self {
        Self(Value::from_interval(value))
    }

    pub const fn value(self) -> Value {
        self.0
    }
}

/// A named parametric family. Using one is an assumption recorded on every claim (§13.4 D08; INV-ID-91).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ParametricFamily {
    FlorySchulz,
    /// Marked [U] in §13.4.
    SchulzZimm,
}

impl ParametricFamily {
    pub(crate) const fn tag(self) -> u8 {
        match self {
            ParametricFamily::FlorySchulz => 1,
            ParametricFamily::SchulzZimm => 2,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            ParametricFamily::FlorySchulz => "flory-schulz",
            ParametricFamily::SchulzZimm => "schulz-zimm",
        }
    }
}

/// The moments a parametric artefact states.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Moments {
    MnMw {
        mn: MolarMass,
        mw: MolarMass,
    },
    MnDispersity {
        mn: MolarMass,
        dispersity: Dispersity,
    },
}

/// How a GPC trace's molar-mass axis was calibrated. The text names the standard or detector; it is never blank.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CalibrationBasis {
    /// Relative to narrow standards (e.g. "polystyrene").
    Conventional(String),
    /// Universal calibration through stated Mark–Houwink parameters.
    Universal(String),
    /// Absolute molar mass from a named detector (e.g. "MALS").
    Absolute(String),
}

impl CalibrationBasis {
    pub(crate) const fn tag(&self) -> u8 {
        match self {
            CalibrationBasis::Conventional(_) => 1,
            CalibrationBasis::Universal(_) => 2,
            CalibrationBasis::Absolute(_) => 3,
        }
    }

    pub fn text(&self) -> &str {
        match self {
            CalibrationBasis::Conventional(text)
            | CalibrationBasis::Universal(text)
            | CalibrationBasis::Absolute(text) => text,
        }
    }
}

/// A tabulated GPC trace: slices of strictly increasing positive molar mass (g/mol) with non-negative amounts in the
/// distribution's basis. Amounts need not sum to one: normalisation is exact division by their sum.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GpcTrace {
    masses: Vec<Rational>,
    amounts: Vec<Rational>,
}

impl GpcTrace {
    pub fn new(points: impl IntoIterator<Item = (Rational, Rational)>) -> Result<Self, Refusal> {
        let (masses, amounts): (Vec<Rational>, Vec<Rational>) = points.into_iter().unzip();
        let repair =
            "Supply slices with strictly increasing positive molar mass and non-negative amounts.";
        if masses.is_empty() {
            return Err(Refusal::mwd("a GPC trace has no slices", repair));
        }
        if masses[0] <= Rational::ZERO || masses.windows(2).any(|w| w[1] <= w[0]) {
            return Err(Refusal::mwd(
                "GPC slice molar masses are not strictly increasing and positive",
                repair,
            ));
        }
        if masses[0] < Rational::integer(MIN_MOLAR_MASS_G_MOL) {
            return Err(Refusal::mwd(
                format!(
                    "GPC slice molar mass {} g/mol is below the minimum of {MIN_MOLAR_MASS_G_MOL} g/mol \
                     (likely kDa entered for g/mol)",
                    masses[0]
                ),
                UNIT_REPAIR,
            ));
        }
        if amounts.iter().any(|a| *a < Rational::ZERO) {
            return Err(Refusal::mwd("a GPC slice has a negative amount", repair));
        }
        if amounts.iter().all(|a| a.is_zero()) {
            return Err(Refusal::mwd("every GPC slice amount is zero", repair));
        }
        Ok(Self { masses, amounts })
    }

    /// `(molar mass, amount)` per slice.
    pub fn points(&self) -> impl Iterator<Item = (Rational, Rational)> + '_ {
        self.masses
            .iter()
            .copied()
            .zip(self.amounts.iter().copied())
    }

    pub(crate) fn masses(&self) -> &[Rational] {
        &self.masses
    }

    pub(crate) fn amounts(&self) -> &[Rational] {
        &self.amounts
    }

    /// Exact (Mn, Mw) of the normalised trace in `basis`.
    fn moments(&self, basis: MwdBasis) -> Result<(Rational, Rational), Refusal> {
        match basis {
            MwdBasis::Number => self.number_moments(),
            MwdBasis::Weight => self.weight_moments(),
        }
        .map_err(Refusal::exact)
    }

    /// n_i at M_i: Mn = Σn·M / Σn, Mw = Σn·M² / Σn·M.
    fn number_moments(&self) -> fchem_elements::Result<(Rational, Rational)> {
        let s0 = exact_sum(self.points().map(|(_, n)| Ok(n)))?;
        let s1 = exact_sum(self.points().map(|(m, n)| n.checked_mul(m)))?;
        let s2 = exact_sum(self.points().map(|(m, n)| n.checked_mul(m)?.checked_mul(m)))?;
        Ok((s1.checked_div(s0)?, s2.checked_div(s1)?))
    }

    /// w_i at M_i: Mn = Σw / Σ(w/M), Mw = Σw·M / Σw.
    fn weight_moments(&self) -> fchem_elements::Result<(Rational, Rational)> {
        let w0 = exact_sum(self.points().map(|(_, w)| Ok(w)))?;
        let wm1 = exact_sum(self.points().map(|(m, w)| w.checked_div(m)))?;
        let w1 = exact_sum(self.points().map(|(m, w)| w.checked_mul(m)))?;
        Ok((w0.checked_div(wm1)?, w1.checked_div(w0)?))
    }
}

fn exact_sum(
    mut terms: impl Iterator<Item = fchem_elements::Result<Rational>>,
) -> fchem_elements::Result<Rational> {
    terms.try_fold(Rational::ZERO, |acc, term| acc.checked_add(term?))
}

/// The form of an MWD artefact.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MwdForm {
    /// A named family with the moments the artefact states.
    Parametric {
        family: ParametricFamily,
        moments: Moments,
    },
    /// A GPC trace with its calibration basis.
    Tabulated {
        trace: GpcTrace,
        calibration: CalibrationBasis,
    },
}

/// A validated MWD artefact: basis, form, and the Mn, Mw and Đ enclosures that follow from it (CG0-12).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Mwd {
    basis: MwdBasis,
    form: MwdForm,
    mn: RationalInterval,
    mw: RationalInterval,
    dispersity: RationalInterval,
}

fn interval(lo: Rational, hi: Rational) -> Result<RationalInterval, Refusal> {
    RationalInterval::new(lo, hi).map_err(Refusal::exact)
}

const MIN_MOLAR_MASS_G_MOL: i128 = 10;
const MOMENT_REPAIR: &str = "Re-read Mn, Mw and Đ from the artefact: Mw ≥ Mn ≥ 10 g/mol and Đ = Mw/Mn ≥ 1 hold for every distribution.";
const UNIT_REPAIR: &str =
    "Check the molar-mass units: enter values in g/mol (write 2 kDa as 2000 g/mol).";

impl Mwd {
    /// Validate an artefact (CG0-12). Refuses `FCHEM-IO-MWD-INVALID` for Mn ≤ 0, Mw ≤ 0, Mw < Mn, Đ < 1 (PD-21) or a
    /// blank calibration basis; an exact-arithmetic overflow refuses with `fchem-elements`' code.
    ///
    /// With intervals, a refusal needs the stated enclosures to exclude every valid value (Mw's upper end below Mn's
    /// lower end, or Đ's upper end below 1); otherwise the derived Đ enclosure is intersected with Đ ≥ 1.
    pub fn new(basis: MwdBasis, form: MwdForm) -> Result<Self, Refusal> {
        let (mn, mw, stated_dispersity) = match &form {
            MwdForm::Tabulated { trace, calibration } => {
                if calibration.text().trim().is_empty() {
                    return Err(Refusal::mwd(
                        "the GPC trace's calibration basis names no standard or detector (missing basis)",
                        "State the calibration standard (e.g. polystyrene), the universal-calibration parameters or \
                         the absolute detector.",
                    ));
                }
                let (mn, mw) = trace.moments(basis)?;
                (
                    RationalInterval::point(mn),
                    RationalInterval::point(mw),
                    None,
                )
            }
            MwdForm::Parametric { moments, .. } => match *moments {
                Moments::MnMw { mn, mw } => (mn.enclosure(), mw.enclosure(), None),
                Moments::MnDispersity { mn, dispersity } => {
                    let d = dispersity.value().enclosure();
                    if d.hi() < Rational::ONE {
                        return Err(Refusal::mwd(
                            format!(
                                "dispersity {} is below 1 (Đ < 1, PD-21)",
                                dispersity.value()
                            ),
                            MOMENT_REPAIR,
                        ));
                    }
                    let d = interval(d.lo().max(Rational::ONE), d.hi())?;
                    let mn = mn.enclosure();
                    check_mn(mn)?;
                    (mn, mn.checked_mul(d).map_err(Refusal::exact)?, Some(d))
                }
            },
        };
        check_mn(mn)?;
        if mw.lo() <= Rational::ZERO {
            return Err(Refusal::mwd(
                format!("Mw {mw} reaches ≤ 0 g/mol"),
                MOMENT_REPAIR,
            ));
        }
        if mw.hi() < mn.lo() {
            return Err(Refusal::mwd(
                format!("Mw {mw} is below Mn {mn} g/mol (Mw < Mn, so Đ < 1)"),
                MOMENT_REPAIR,
            ));
        }
        if mw.lo() < Rational::integer(MIN_MOLAR_MASS_G_MOL) {
            return Err(Refusal::mwd(
                format!(
                    "Mw {mw} reaches below the minimum of {MIN_MOLAR_MASS_G_MOL} g/mol \
                     (likely kDa entered for g/mol)"
                ),
                UNIT_REPAIR,
            ));
        }
        let dispersity = match stated_dispersity {
            Some(d) => d,
            None => {
                let ratio = mw.checked_div(mn).map_err(Refusal::exact)?;
                interval(ratio.lo().max(Rational::ONE), ratio.hi())?
            }
        };
        Ok(Self {
            basis,
            form,
            mn,
            mw,
            dispersity,
        })
    }

    pub const fn basis(&self) -> MwdBasis {
        self.basis
    }

    pub fn form(&self) -> &MwdForm {
        &self.form
    }

    /// Number-average molar mass, g/mol: a point for an exact artefact, else its enclosure.
    pub const fn mn(&self) -> RationalInterval {
        self.mn
    }

    /// Weight-average molar mass, g/mol.
    pub const fn mw(&self) -> RationalInterval {
        self.mw
    }

    /// Dispersity Đ = Mw/Mn, enclosed and ≥ 1.
    pub const fn dispersity(&self) -> RationalInterval {
        self.dispersity
    }

    /// The parametric family as a named assumption to print on every claim that uses this MWD (INV-ID-91), or `None`
    /// for a measured trace.
    pub fn named_assumption(&self) -> Option<String> {
        match &self.form {
            MwdForm::Parametric { family, .. } => {
                Some(format!("mwd-parametric-family={}", family.name()))
            }
            MwdForm::Tabulated { .. } => None,
        }
    }
}

fn check_mn(mn: RationalInterval) -> Result<(), Refusal> {
    if mn.lo() <= Rational::ZERO {
        return Err(Refusal::mwd(
            format!("Mn {mn} reaches ≤ 0 g/mol (Mn ≤ 0)"),
            MOMENT_REPAIR,
        ));
    }
    if mn.lo() < Rational::integer(MIN_MOLAR_MASS_G_MOL) {
        return Err(Refusal::mwd(
            format!(
                "Mn {mn} reaches below the minimum of {MIN_MOLAR_MASS_G_MOL} g/mol \
                 (likely kDa entered for g/mol)"
            ),
            UNIT_REPAIR,
        ));
    }
    Ok(())
}
