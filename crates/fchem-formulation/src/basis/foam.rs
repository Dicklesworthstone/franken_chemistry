//! Water-derived CO2 under the closed, limiting-reagent PU model in §31.6
//! (harmonized from `origin/main` `a3e1dec`..`ec0c5bc`).

use crate::equivalents::{ConversionReceipt, receipt};
use crate::pu::AcidConvention;
use crate::pu::bound::BoundPuBalance;
use crate::units::{QuantityInput, Unit, invalid, named};
use fchem_elements::{Rational, RationalInterval, Result};

/// Allocation policy for water-derived CO2 vs nonwater active-H consumption.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterReaction {
    ExhaustLimitingReagent,
}

/// One allocation of NCO and its associated gas streams.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FoamGasPoint {
    pub water_extent_mol: Rational,
    pub reacted_nonwater_equivalents: Rational,
    pub remaining_nco_equivalents: Rational,
    pub generated_co2_mass_g: Rational,
    pub retained_co2_mass_g: Rational,
    pub escaped_co2_mass_g: Rational,
}

/// Recipe-bound support and display projections for CO2 generation, retention, and escape.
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

pub(super) fn co2_g_per_mol() -> Result<Rational> {
    Rational::new(44_009, 1000)
}

pub(super) fn extent_bounds(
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
    /// Compute CO2 support from a bound PU formulation and declared retained fraction.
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
                    QuantityInput::specified(
                        balance.water_equivalents,
                        "water equivalents from recipe-bound water and PU conversion receipts",
                    )?,
                ),
                named(
                    "nonwater_demand",
                    Unit::Equivalents,
                    QuantityInput::specified(
                        nonwater_demand,
                        "sum of nonwater channels included by recipe-bound PU acid convention",
                    )?,
                ),
                named(
                    "supplied_nco",
                    Unit::Equivalents,
                    QuantityInput::specified(
                        supplied_nco,
                        "commanded isocyanate mass divided by bound NCO equivalent weight",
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

    /// Realize one feasible point of the joint support.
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
                "selected gas-model input lies outside the declared support",
                "Use water demand, nonwater demand, supplied NCO, and retained fraction values within the declared intervals.",
            ));
        }
        let point_extent = extent_bounds(
            RationalInterval::point(water_demand_eq),
            RationalInterval::point(nonwater_demand_eq),
            RationalInterval::point(supplied_nco_eq),
        )?;
        if !point_extent.contains(water_extent_mol) {
            return Err(invalid(
                "selected water reaction extent is infeasible for the selected demands and supplied NCO",
                "Allocate available NCO between water and nonwater sites using the same selected inputs.",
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
