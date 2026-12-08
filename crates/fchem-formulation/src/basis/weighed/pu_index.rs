//! Achieved polyurethane index on one shared-balance weighing support (§31.8).

use super::{WeighedFeed, corrected, invalid};
use crate::equivalents::{eq_cooh, eq_from_ew, eq_oh, eq_water, pu_constants};
use crate::pu::bound::ensure_water_and_nco_fit;
use crate::{AcidConvention, BoundPuBalance, FormulationResult, Rational, RationalInterval, Role};

/// Conditional arithmetic on the declared box of readings, assays and residual
/// moisture, with the same scale and offset applied to every indicated mass.
/// The extrema are attained on that support. The original batch and assay
/// declarations remain available for replay.
#[derive(Debug)]
pub struct WeighedPuIndex<'a> {
    feed: &'a WeighedFeed,
    chemistry: &'a BoundPuBalance,
    index: RationalInterval,
    active_h_lower_bound_eq: Rational,
}

impl<'a> WeighedPuIndex<'a> {
    pub fn feed(&self) -> &'a WeighedFeed {
        self.feed
    }
    pub fn chemistry(&self) -> &'a BoundPuBalance {
        self.chemistry
    }
    /// 100 × supplied NCO equivalents / counted active-H equivalents.
    pub fn index(&self) -> RationalInterval {
        self.index
    }
    pub fn active_h_lower_bound_eq(&self) -> Rational {
        self.active_h_lower_bound_eq
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}

fn capacity_per_gram(
    chemistry: &BoundPuBalance,
    name: &str,
    role: Role,
) -> FormulationResult<RationalInterval> {
    let inputs = chemistry.binding();
    if role == Role::Water {
        return Ok(RationalInterval::point(
            Rational::ONE.checked_div(pu_constants()?.ew_water)?,
        ));
    }
    if let Some(ew) = inputs.active_h.get(name) {
        return Ok(eq_from_ew(Rational::ONE, ew)?.value);
    }
    let mut capacity = RationalInterval::point(Rational::ZERO);
    if let Some(oh) = inputs.hydroxyl.get(name) {
        capacity = eq_oh(Rational::ONE, oh)?.value;
    }
    if inputs.acid_convention == AcidConvention::CountActiveHydrogen {
        if let Some(acid) = inputs.acids.get(name) {
            capacity = capacity.checked_add(eq_cooh(Rational::ONE, acid)?.value)?;
        }
    }
    Ok(capacity)
}

impl WeighedFeed {
    /// Compute achieved index from actual net readings on this balance. The
    /// chemistry's residual water is in physical grams in addition to the
    /// explicitly weighed water slots. The bound target is never substituted
    /// for the achieved index.
    pub fn achieved_pu_index<'a>(
        &'a self,
        chemistry: &'a BoundPuBalance,
    ) -> FormulationResult<WeighedPuIndex<'a>> {
        if self.record.formulation != chemistry.formulation_id()
            || self.programmed_g() != chemistry.slot_masses_g()
        {
            return Err(invalid(
                "weighing and PU accounting refer to different programmed batches",
                "Bind the same formulation and programmed amount in grams for every slot.",
            ));
        }
        let cal = &self.record.calibration;
        let inputs = chemistry.binding();
        let residual = inputs.residual_water_g.as_ref().ok_or_else(|| {
            invalid(
                "residual moisture is unspecified",
                "Supply a sourced residual water range.",
            )
        })?;
        let residual_eq = eq_water(residual)?.value;
        let mut indicated_eq = RationalInterval::point(Rational::ZERO);
        let mut capacity_sum = RationalInterval::point(Rational::ZERO);
        let mut min_nonwater_g = Rational::ZERO;
        let iso_reading = self.record.indicated_g[&inputs.isocyanate_slot];
        for (name, reading) in &self.record.indicated_g {
            if self.programmed_g()[name].is_zero()
                && corrected(reading.hi(), cal.scale.hi(), cal.offset_g.hi())? > Rational::ZERO
            {
                // A zero command can bypass strict-recipe assay checks.
                return Err(invalid(
                    format!("zero-commanded slot {name:?} can contribute weighed material"),
                    "Reconcile the unexpected ingredient with the formulation and its PU chemistry before computing an achieved index.",
                ));
            }
            let role = chemistry.formulation().slots()[name].role();
            if role != Role::Water {
                min_nonwater_g = min_nonwater_g.checked_add(corrected(
                    reading.lo(),
                    cal.scale.lo(),
                    cal.offset_g.lo(),
                )?)?;
            }
            let capacity = capacity_per_gram(chemistry, name, role)?;
            capacity_sum = capacity_sum.checked_add(capacity)?;
            indicated_eq = indicated_eq.checked_add(reading.checked_mul(capacity)?)?;
        }
        // Free mass after explicit water and NCO groups is nondecreasing in
        // every corrected mass (NCO mass fraction ≤ 1). Its minimum occurs at
        // one shared low-reading, low-scale, low-offset corner.
        ensure_water_and_nco_fit(
            residual.bounds().hi(),
            corrected(iso_reading.lo(), cal.scale.lo(), cal.offset_g.lo())?,
            &inputs.nco_content,
            min_nonwater_g,
        )?;

        // At fixed calibration the smallest index uses low NCO mass/assay and
        // high non-NCO readings, site capacities and residual water. The largest
        // uses the reverse choices. This is monotone because every corrected
        // mass is nonnegative, even when the tare correction is negative.
        // For each such choice the numerator and denominator are affine in the
        // shared scale and offset. With a positive denominator, extrema of the
        // linear-fractional map on their rectangle occur at its corners.
        let ew = chemistry.balance().nco_equivalent_weight;
        let demand = |scale: Rational,
                      offset: Rational,
                      reading: Rational,
                      capacity: Rational,
                      water: Rational| {
            scale
                .checked_mul(reading)?
                .checked_add(offset.checked_mul(capacity)?)?
                .checked_add(water)
        };
        let min_active_h = demand(
            cal.scale.lo(),
            cal.offset_g.lo(),
            indicated_eq.lo(),
            capacity_sum.lo(),
            residual_eq.lo(),
        )?;
        if min_active_h <= Rational::ZERO {
            return Err(invalid(
                "the weighed batch permits zero active-hydrogen demand",
                "Supply readings and assay bounds proving strictly positive counted active-hydrogen equivalents throughout the weighing support.",
            ));
        }
        let corner = |scale, offset| -> FormulationResult<RationalInterval> {
            let min_demand = demand(
                scale,
                offset,
                indicated_eq.lo(),
                capacity_sum.lo(),
                residual_eq.lo(),
            )?;
            let max_demand = demand(
                scale,
                offset,
                indicated_eq.hi(),
                capacity_sum.hi(),
                residual_eq.hi(),
            )?;
            let lower = corrected(iso_reading.lo(), scale, offset)?
                .checked_div(ew.hi())?
                .checked_div(max_demand)?
                .checked_mul(Rational::integer(100))?;
            let upper = corrected(iso_reading.hi(), scale, offset)?
                .checked_div(ew.lo())?
                .checked_div(min_demand)?
                .checked_mul(Rational::integer(100))?;
            Ok(RationalInterval::new(lower, upper)?)
        };
        let mut index = corner(cal.scale.lo(), cal.offset_g.lo())?;
        for (scale, offset) in [
            (cal.scale.lo(), cal.offset_g.hi()),
            (cal.scale.hi(), cal.offset_g.lo()),
            (cal.scale.hi(), cal.offset_g.hi()),
        ] {
            let at_corner = corner(scale, offset)?;
            index = RationalInterval::new(
                index.lo().min(at_corner.lo()),
                index.hi().max(at_corner.hi()),
            )?;
        }
        Ok(WeighedPuIndex {
            feed: self,
            chemistry,
            index,
            active_h_lower_bound_eq: min_active_h,
        })
    }
}
