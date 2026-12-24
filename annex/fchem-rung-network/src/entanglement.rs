//! Langley trapping for explicitly declared, end-linked linear precursors.
//!
//! Every selected precursor has two reactive ends. Its active-contour
//! probability is `(1 - P(F_out))^2`; a randomly mixed entanglement joins two
//! such contours, so the trapping factor is the square of their weighted mean.
//! The four tails must lead independently to the infinite network. Gel mass
//! alone does not establish that condition. Contour weights are declared inputs,
//! never inferred from precursor mass, functionality or the sol fraction.
//!
//! This is a restricted realization of plan §15.2 / BD-116.05. See Tsimouri
//! et al., Macromolecules 57 (2024), Appendix eq. 14,
//! <https://doi.org/10.1021/acs.macromol.3c02544>. Branched entangling precursors,
//! loops, selective interactions, extraction and swelling need other models.

use std::collections::BTreeMap;

use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::{InputKind, QuantityInput};
use fs_ivl::Interval;

use crate::input::MAX_SPECIES;
use crate::plateau::{GAS_CONSTANT_J_PER_MOL_K, PlateauResponse, invalid, nonnegative, numeric};
use crate::tg::below_temperature_limit;
use crate::{GroupSide, NetworkInput, NetworkSolution, rational_enclosure};

fn label(value: &str, name: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > 512 {
        return Err(invalid(
            format!("{name} must be a nonblank label of at most 512 bytes"),
            "Supply bounded family, method, species and topology-source declarations.",
        ));
    }
    Ok(())
}

fn sourced(input: &QuantityInput, name: &str) -> Result<()> {
    if input.kind() == InputKind::Command {
        return Err(invalid(
            format!("{name} needs a sourced material-parameter declaration"),
            "Supply a measured, specified, illustrative or traced derived parameter; a process command does not establish an entanglement property.",
        ));
    }
    Ok(())
}

fn unit(value: Interval) -> Interval {
    Interval::new(value.lo().max(0.0), value.hi().min(1.0))
}

fn square(value: Interval) -> Interval {
    if value == Interval::point(0.0) || value == Interval::point(1.0) {
        value
    } else {
        unit(value * value)
    }
}

fn active(finite: Interval) -> Interval {
    if finite == Interval::point(0.0) {
        Interval::point(1.0)
    } else if finite == Interval::point(1.0) {
        Interval::point(0.0)
    } else {
        square(unit(Interval::point(1.0) - finite))
    }
}

/// Exact fractions of entangling contour assigned to selected linear species.
/// Each species must have functionality two and positive population in the
/// queried network. The source declares linear two-ended topology, contour
/// weights, and random mixing of entanglement partners on the dry reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LangleyLinearPrecursors {
    contour_fractions: BTreeMap<String, Rational>,
    source: String,
}

impl LangleyLinearPrecursors {
    pub fn new(
        contour_fractions: BTreeMap<String, Rational>,
        source: impl Into<String>,
    ) -> Result<Self> {
        let source = source.into();
        label(&source, "linear-precursor topology source")?;
        if contour_fractions.is_empty() || contour_fractions.len() > MAX_SPECIES {
            return Err(invalid(
                "entangling contour needs between one and 128 declared populations",
                "Declare the linear precursor populations and their exact positive contour fractions.",
            ));
        }
        let mut total = Rational::ZERO;
        for (name, fraction) in &contour_fractions {
            label(name, "entangling species")?;
            if *fraction <= Rational::ZERO {
                return Err(invalid(
                    "entangling contour fractions must be strictly positive",
                    "Include only participating linear precursors and normalize their contour fractions to one.",
                ));
            }
            total = total.checked_add(*fraction)?;
        }
        if total != Rational::ONE {
            return Err(invalid(
                "entangling contour fractions do not close exactly to one",
                "Supply exact normalized contour fractions; mass fractions are not substituted for contour length.",
            ));
        }
        Ok(Self {
            contour_fractions,
            source,
        })
    }

    pub fn contour_fractions(&self) -> &BTreeMap<String, Rational> {
        &self.contour_fractions
    }
    pub fn source(&self) -> &str {
        &self.source
    }

    fn side_fractions(&self, input: &NetworkInput) -> Result<(Rational, Rational)> {
        let mut a = Rational::ZERO;
        let mut b = Rational::ZERO;
        let mut matched = 0;
        for (side, species) in input
            .a()
            .iter()
            .map(|s| (GroupSide::A, s))
            .chain(input.b().iter().map(|s| (GroupSide::B, s)))
        {
            let name = species.name();
            let Some(fraction) = self.contour_fractions.get(name) else {
                continue;
            };
            matched += 1;
            if species.functionality() != 2 || species.amount_mol() <= Rational::ZERO {
                return Err(invalid(
                    format!(
                        "entangling species {name:?} is not a positive bifunctional population"
                    ),
                    "The supported Langley model requires linear two-ended precursors; supply their contour declaration or use a topology model supporting the actual architecture.",
                ));
            }
            match side {
                GroupSide::A => a = a.checked_add(*fraction)?,
                GroupSide::B => b = b.checked_add(*fraction)?,
            }
        }
        if matched != self.contour_fractions.len() {
            return Err(invalid(
                "an entangling species is absent from the network",
                "Bind every contour declaration to the same participating precursor inventory as the network solution.",
            ));
        }
        Ok((a, b))
    }

    fn active_contour(&self, solution: &NetworkSolution) -> Result<Interval> {
        let (wa, wb) = self.side_fractions(solution.input())?;
        let a = active(solution.finite_a());
        let b = active(solution.finite_b());
        if wa.is_zero() {
            return Ok(b);
        }
        if wb.is_zero() || a == b {
            return Ok(a);
        }
        Ok(unit(
            rational_enclosure(wa) * a + rational_enclosure(wb) * b,
        ))
    }
}

/// Conditions over which the supplied precursor plateau is declared applicable.
/// It is already expressed per volume of the same dry network reference as the
/// chemical response, with dilution accounted for by its source. There is no
/// automatic temperature shift, swelling correction or extraction correction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntanglementReference {
    scope: String,
    method: String,
    temperature_k: RationalInterval,
    frequency_hz: RationalInterval,
}

impl EntanglementReference {
    pub fn new(
        scope: impl Into<String>,
        method: impl Into<String>,
        temperature_k: RationalInterval,
        frequency_hz: RationalInterval,
    ) -> Result<Self> {
        let scope = scope.into();
        let method = method.into();
        label(&scope, "entanglement family/phase")?;
        label(&method, "entanglement plateau method")?;
        if let Some((reason, repair)) = below_temperature_limit(
            "reference temperature of the entanglement plateau",
            temperature_k,
        ) {
            return Err(invalid(reason, &repair));
        }
        if frequency_hz.lo() <= Rational::ZERO {
            return Err(invalid(
                "the reference frequency of the entanglement plateau must be positive",
                "Declare a positive-Hz support for the source plateau on this dry reference state.",
            ));
        }
        Ok(Self {
            scope,
            method,
            temperature_k,
            frequency_hz,
        })
    }

    pub fn scope(&self) -> &str {
        &self.scope
    }
    pub fn method(&self) -> &str {
        &self.method
    }
    pub fn temperature_k(&self) -> RationalInterval {
        self.temperature_k
    }
    pub fn frequency_hz(&self) -> RationalInterval {
        self.frequency_hz
    }
}

/// Sourced Dossin–Graessley parameters for the declared linear-contour model.
/// `h` interpolates the chemical member from affine (0) to phantom (1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntanglementModel {
    precursor_plateau_pa: QuantityInput,
    h: QuantityInput,
    reference: EntanglementReference,
    topology: LangleyLinearPrecursors,
}

impl EntanglementModel {
    pub fn on_declared_dry_reference(
        precursor_plateau_pa: QuantityInput,
        h: QuantityInput,
        reference: EntanglementReference,
        topology: LangleyLinearPrecursors,
    ) -> Result<Self> {
        sourced(&precursor_plateau_pa, "precursor entanglement plateau")?;
        sourced(&h, "junction constraint factor h")?;
        if precursor_plateau_pa.bounds().lo() < Rational::ZERO
            || h.bounds().lo() < Rational::ZERO
            || h.bounds().hi() > Rational::ONE
        {
            return Err(invalid(
                "the precursor plateau must be nonnegative and h must lie in [0, 1]",
                "Supply sourced nonnegative shear-modulus bounds in Pa and a junction constraint-factor support wholly inside [0, 1].",
            ));
        }
        Ok(Self {
            precursor_plateau_pa,
            h,
            reference,
            topology,
        })
    }

    pub fn precursor_plateau_pa(&self) -> &QuantityInput {
        &self.precursor_plateau_pa
    }
    pub fn h(&self) -> &QuantityInput {
        &self.h
    }
    pub fn reference(&self) -> &EntanglementReference {
        &self.reference
    }
    pub fn topology(&self) -> &LangleyLinearPrecursors {
        &self.topology
    }
}

/// The third permanent member and a separately identified relaxing amplitude.
/// The permanent response is `(nu - h mu) R T + G_N0 T_e`. The temporary
/// amplitude is `G_N0 (1 - T_e)` in the declared precursor-plateau band, with
/// no relaxation time or spectrum inferred. Their common `G_N0` is kept once
/// when evaluating the finite-frequency total, so trapping uncertainty is not
/// spuriously counted twice. All outputs remain conditional model estimates.
#[derive(Debug, Clone, PartialEq)]
pub struct EntangledPlateauResponse {
    chemical: PlateauResponse,
    model: EntanglementModel,
    active_contour_fraction: Interval,
    trapping_factor: Interval,
    chemical_permanent_shear_pa: Interval,
    trapped_permanent_shear_pa: Interval,
    permanent_shear_pa: Interval,
    temporary_shear_pa: Interval,
    finite_frequency_shear_pa: Interval,
}

impl EntangledPlateauResponse {
    pub fn from_response(
        chemical: PlateauResponse,
        solution: &NetworkSolution,
        model: EntanglementModel,
    ) -> Result<Self> {
        if chemical.density().input() != solution.input() {
            return Err(invalid(
                "entanglement and chemical mechanics refer to different network inputs",
                "Use the same network solution, including its conversion declaration, for both responses.",
            ));
        }
        let query = chemical.query();
        let reference = model.reference();
        let inside = |support: RationalInterval, domain: RationalInterval| {
            support.lo() >= domain.lo() && support.hi() <= domain.hi()
        };
        if query.scope() != reference.scope()
            || !inside(
                query.use_temperature_k().bounds(),
                reference.temperature_k(),
            )
            || !inside(query.frequency_hz(), reference.frequency_hz())
        {
            return Err(invalid(
                "the entanglement source does not cover the queried family, temperature or frequency",
                "Supply an entanglement plateau for this family/phase on the same dry reference volume and covering the full temperature and frequency bands; no shift or extrapolation is inferred.",
            ));
        }
        let active_contour_fraction = model.topology.active_contour(solution)?;
        let trapping_factor = square(active_contour_fraction);
        let zero = Interval::point(0.0);
        let one = Interval::point(1.0);
        let g0 = numeric(model.precursor_plateau_pa.bounds());
        let h = model.h.bounds();
        let chemical_permanent_shear_pa = if h == RationalInterval::point(Rational::ZERO) {
            chemical.affine_permanent_shear_pa()
        } else if h == RationalInterval::point(Rational::ONE) {
            chemical.phantom_permanent_shear_pa()
        } else {
            // nu-h*mu = (nu-mu)+(1-h)*mu. This preserves positivity and the
            // shared-junction relation rather than subtracting marginal counts.
            let unrestrained = RationalInterval::new(
                Rational::ONE.checked_sub(h.hi())?,
                Rational::ONE.checked_sub(h.lo())?,
            )?;
            let rt = rational_enclosure(GAS_CONSTANT_J_PER_MOL_K.parse()?)
                * numeric(query.use_temperature_k().bounds());
            if chemical.affine_permanent_shear_pa() == zero {
                zero
            } else {
                nonnegative(
                    chemical.phantom_permanent_shear_pa()
                        + numeric(unrestrained) * chemical.density().junction_mol_m3() * rt,
                )?
            }
        };
        let scale = |factor: Interval| {
            if factor == zero || model.precursor_plateau_pa.bounds().hi().is_zero() {
                Ok(zero)
            } else if factor == one {
                Ok(g0)
            } else {
                nonnegative(g0 * factor)
            }
        };
        let trapped_permanent_shear_pa = scale(trapping_factor)?;
        let temporary_factor = if trapping_factor == zero {
            one
        } else if trapping_factor == one {
            zero
        } else {
            unit(one - trapping_factor)
        };
        let temporary_shear_pa = scale(temporary_factor)?;
        let sum = |a, b| {
            if a == zero {
                Ok(b)
            } else if b == zero {
                Ok(a)
            } else {
                nonnegative(a + b)
            }
        };
        let permanent_shear_pa = sum(chemical_permanent_shear_pa, trapped_permanent_shear_pa)?;
        let finite_frequency_shear_pa = sum(chemical_permanent_shear_pa, g0)?;
        Ok(Self {
            chemical,
            model,
            active_contour_fraction,
            trapping_factor,
            chemical_permanent_shear_pa,
            trapped_permanent_shear_pa,
            permanent_shear_pa,
            temporary_shear_pa,
            finite_frequency_shear_pa,
        })
    }

    pub fn chemical(&self) -> &PlateauResponse {
        &self.chemical
    }
    pub fn model(&self) -> &EntanglementModel {
        &self.model
    }
    pub fn active_contour_fraction(&self) -> Interval {
        self.active_contour_fraction
    }
    pub fn trapping_factor(&self) -> Interval {
        self.trapping_factor
    }
    pub fn chemical_permanent_shear_pa(&self) -> Interval {
        self.chemical_permanent_shear_pa
    }
    pub fn trapped_permanent_shear_pa(&self) -> Interval {
        self.trapped_permanent_shear_pa
    }
    pub fn permanent_shear_pa(&self) -> Interval {
        self.permanent_shear_pa
    }
    pub fn temporary_shear_pa(&self) -> Interval {
        self.temporary_shear_pa
    }
    pub fn finite_frequency_shear_pa(&self) -> Interval {
        self.finite_frequency_shear_pa
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}
