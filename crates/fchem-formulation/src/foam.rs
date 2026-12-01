//! Water-derived CO₂ under the closed, limiting-reagent PU model in §31.6.
//!
//! Feed masses are commanded. The admissible capacities and retained fraction
//! span the box declared by the inputs. This assigns no probabilities. If the
//! supplied properties have additional joint constraints, these box projections
//! are outer bounds for that narrower population. Reaction kinetics, incomplete
//! limiting-reagent consumption, other gas sources and evaporation are outside
//! the model. A retained fraction of zero explicitly represents full escape.

use crate::bound_pu::BoundPuBalance;
use crate::{AcidConvention, ConversionReceipt, QuantityInput, Unit, invalid, named, receipt};
use fchem_elements::{Rational, RationalInterval, Result};

/// Use every available NCO equivalent until the declared active-H sites or
/// the supplied NCO is exhausted. Water and the nonwater channels may compete
/// in any order, with two NCO equivalents consumed per mole of water.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterReaction {
    ExhaustLimitingReagent,
}

/// One allocation of NCO and its associated gas streams. Each quantity is
/// conditional on the same selected capacities, reaction extent and retention.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FoamGasPoint {
    pub water_extent_mol: Rational,
    pub reacted_nonwater_equivalents: Rational,
    pub remaining_nco_equivalents: Rational,
    pub generated_co2_mass_g: Rational,
    pub retained_co2_mass_g: Rational,
    pub escaped_co2_mass_g: Rational,
}

/// A recipe-bound support and its display projections. Independent draws from
/// projected gas intervals do not represent a material balance; use `evaluate`
/// with one set of inputs to obtain the streams for a single realization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoamGasSupport {
    bound: BoundPuBalance,
    reaction: WaterReaction,
    retained_fraction: QuantityInput,
    supplied_nco: RationalInterval,
    nonwater_demand: RationalInterval,
    extent: RationalInterval,
    generation_receipt: ConversionReceipt,
    retained: RationalInterval,
    escaped: RationalInterval,
}

fn co2_g_per_mol() -> Result<Rational> {
    // PU-CONV-1 (§31.2), using the same conventional weights as the bound balance.
    Rational::new(44_009, 1000)
}

/// W and A are water and nonwater capacities (equivalents), N is the supplied
/// NCO. w is the number of equivalents assigned to water. Feasibility requires
/// w + a = min(N, W+A), 0 <= w <= W, and 0 <= a <= A. Thus
/// min(W, max(0, N-A)) <= w <= min(W, N). Both ends are attainable. The lower
/// end increases with W and N and decreases with A; the upper increases with
/// W and N. Evaluate those monotone extrema directly, avoiding the spurious
/// dependence introduced by subtracting uncertain water from total active H.
fn extent_bounds(
    water: RationalInterval,
    nonwater: RationalInterval,
    supplied: RationalInterval,
) -> Result<RationalInterval> {
    let lower = water.lo().min(
        supplied
            .lo()
            .checked_sub(nonwater.hi())?
            .max(Rational::ZERO),
    );
    let upper = water.hi().min(supplied.hi());
    let two = Rational::integer(2);
    RationalInterval::new(lower.checked_div(two)?, upper.checked_div(two)?)
}

impl FoamGasSupport {
    /// Use the *supplied* isocyanate and its grade in this batch. The target
    /// index controls a required-dose calculation and never changes this dose.
    pub fn from_bound(
        bound: &BoundPuBalance,
        reaction: WaterReaction,
        retained_fraction: QuantityInput,
    ) -> Result<Self> {
        let retention = retained_fraction.bounds();
        if retention.lo() < Rational::ZERO || retention.hi() > Rational::ONE {
            return Err(invalid(
                "retained CO2 mass fraction must be within [0, 1]",
                "Specify the fraction of generated CO2 that remains in the foam, with its source and bounds.",
            ));
        }
        let balance = bound.balance();
        let supplied_nco = RationalInterval::point(bound.supplied_isocyanate_mass_g())
            .checked_div(balance.nco_equivalent_weight)?;
        let mut nonwater_demand = balance
            .hydroxyl_equivalents
            .checked_add(balance.additional_equivalents)?;
        if balance.acid_convention == AcidConvention::CountActiveHydrogen {
            nonwater_demand = nonwater_demand.checked_add(balance.acid_equivalents)?;
        }
        let extent = match reaction {
            WaterReaction::ExhaustLimitingReagent => {
                extent_bounds(balance.water_equivalents, nonwater_demand, supplied_nco)?
            }
        };
        let generated = extent.checked_mul(RationalInterval::point(co2_g_per_mol()?))?;
        let generation_receipt = receipt(
            "water-derived CO2_g = 44.009 * water_extent_mol; exhaust min(supplied NCO, declared active H), allocate 2 NCO per water",
            vec![
                named(
                    "water_demand",
                    Unit::Equivalents,
                    QuantityInput::derived(
                        balance.water_equivalents,
                        "Water equivalents from the recipe-bound water and PU conversion receipts",
                    )?,
                ),
                named(
                    "nonwater_demand",
                    Unit::Equivalents,
                    QuantityInput::derived(
                        nonwater_demand,
                        "Sum of nonwater channels included by the recipe-bound PU acid convention",
                    )?,
                ),
                named(
                    "supplied_nco",
                    Unit::Equivalents,
                    QuantityInput::derived(
                        supplied_nco,
                        "Commanded isocyanate mass divided by its bound NCO equivalent weight",
                    )?,
                ),
            ],
            generated,
            Unit::Grams,
        );
        let retained = generated.checked_mul(retention)?;
        let escaped_fraction = RationalInterval::point(Rational::ONE).checked_sub(retention)?;
        let escaped = generated.checked_mul(escaped_fraction)?;
        Ok(Self {
            bound: bound.clone(),
            reaction,
            retained_fraction,
            supplied_nco,
            nonwater_demand,
            extent,
            generation_receipt,
            retained,
            escaped,
        })
    }

    /// Realize one point of the joint support. In particular, meeting the
    /// global extent projection is insufficient if the selected grade/moisture
    /// values constrain this point to a narrower feasible allocation.
    pub fn evaluate(
        &self,
        water_demand_eq: Rational,
        nonwater_demand_eq: Rational,
        supplied_nco_eq: Rational,
        water_extent_mol: Rational,
        retained_fraction: Rational,
    ) -> Result<FoamGasPoint> {
        if !self
            .bound
            .balance()
            .water_equivalents
            .contains(water_demand_eq)
            || !self.nonwater_demand.contains(nonwater_demand_eq)
            || !self.supplied_nco.contains(supplied_nco_eq)
            || !self.retained_fraction.bounds().contains(retained_fraction)
        {
            return Err(invalid(
                "selected foam capacities or retained fraction are outside the bound inputs",
                "Use one admissible selection of water, nonwater demand, supplied NCO and gas retention.",
            ));
        }
        let feasible = extent_bounds(
            RationalInterval::point(water_demand_eq),
            RationalInterval::point(nonwater_demand_eq),
            RationalInterval::point(supplied_nco_eq),
        )?;
        if !feasible.contains(water_extent_mol) {
            return Err(invalid(
                "water reaction extent is infeasible for the selected capacities",
                "Allocate the available NCO between water and nonwater sites using the same selected inputs.",
            ));
        }
        let reacted = supplied_nco_eq.min(water_demand_eq.checked_add(nonwater_demand_eq)?);
        let reacted_water_eq = water_extent_mol.checked_mul(Rational::integer(2))?;
        let generated = water_extent_mol.checked_mul(co2_g_per_mol()?)?;
        let retained = generated.checked_mul(retained_fraction)?;
        Ok(FoamGasPoint {
            water_extent_mol,
            reacted_nonwater_equivalents: reacted.checked_sub(reacted_water_eq)?,
            remaining_nco_equivalents: supplied_nco_eq.checked_sub(reacted)?,
            generated_co2_mass_g: generated,
            retained_co2_mass_g: retained,
            escaped_co2_mass_g: generated.checked_sub(retained)?,
        })
    }

    pub fn bound(&self) -> &BoundPuBalance {
        &self.bound
    }
    pub fn reaction(&self) -> WaterReaction {
        self.reaction
    }
    pub fn retained_fraction(&self) -> &QuantityInput {
        &self.retained_fraction
    }
    pub fn supplied_nco_equivalents(&self) -> RationalInterval {
        self.supplied_nco
    }
    pub fn nonwater_demand_equivalents(&self) -> RationalInterval {
        self.nonwater_demand
    }
    pub fn water_extent_mol(&self) -> RationalInterval {
        self.extent
    }
    pub fn generated_co2_mass_g(&self) -> RationalInterval {
        self.generation_receipt.output
    }
    pub fn generation_receipt(&self) -> &ConversionReceipt {
        &self.generation_receipt
    }
    pub fn retained_co2_mass_g(&self) -> RationalInterval {
        self.retained
    }
    pub fn escaped_co2_mass_g(&self) -> RationalInterval {
        self.escaped
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}
