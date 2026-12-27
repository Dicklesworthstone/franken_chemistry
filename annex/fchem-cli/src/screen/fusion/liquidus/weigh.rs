//! Weigh the selected mole allocation. Molar mass conditions come from the
//! same pinned elemental and nuclide tables as `structure inspect`.

use super::{Design, HeatComparison, Input, Refused, json, shown};
use crate::structure;
use fchem_elements::{Rational as Q, RationalInterval as Bounds};
use fchem_rung_network::digits;

const BASIS: &str = "Only positive allocations are weighed. Each range encloses one ingredient at the stated total. The endpoints cannot be chosen independently. Standard atomic weights assume normal material for unlabelled atoms. Labels specify individual nuclides. These are pure formula masses. Check the lot composition before weighing. Heat per gram uses the original feed mass.";

// Round outwards before combining masses. Isotope and M_u denominators can
// otherwise consume the exact arithmetic budget when taking a mass ratio.
fn outward(x: Bounds) -> fchem_elements::Result<Bounds> {
    const SCALE: i128 = 1_000_000_000;
    let edge = |q: Q, up: bool| {
        let v = q.checked_mul(Q::integer(SCALE))?;
        let (a, b) = (v.numerator(), v.denominator());
        Q::new(
            a.div_euclid(b) + i128::from(up && a.rem_euclid(b) != 0),
            SCALE,
        )
    };
    Bounds::new(edge(x.lo(), false)?, edge(x.hi(), true)?)
}

fn grams(part: Bounds, total: Bounds, size: Q) -> fchem_elements::Result<Bounds> {
    // B*x/(x+y) increases in x, decreases in y. Recover the two endpoints
    // of y from the sums of like endpoints, not interval subtraction.
    let others_hi = total.hi().checked_sub(part.hi())?;
    let others_lo = total.lo().checked_sub(part.lo())?;
    if others_hi.is_zero() {
        return Ok(Bounds::point(size));
    }
    let amount = |x: Q, y: Q| x.checked_div(x.checked_add(y)?)?.checked_mul(size);
    let g = outward(Bounds::new(
        amount(part.lo(), others_hi)?,
        amount(part.hi(), others_lo)?,
    )?)?;
    Bounds::new(g.lo(), g.hi().min(size))
}

fn heat_fields(h: &HeatComparison, mean: Bounds) -> Result<String, Refused> {
    let per_gram = |q: Bounds| outward(q.checked_div(mean)?).map(shown);
    Ok(format!(
        concat!(
            r#","heating":{{"pooled_J_g":{},"separate_J_g":{},"#,
            r#""gain_J_g":{},"mixing_change_J_g":{}}}"#
        ),
        per_gram(h.pooled_j_mol)?,
        per_gram(h.separate_j_mol)?,
        per_gram(h.gain_j_mol)?,
        per_gram(h.mixing_change_j_mol)?,
    ))
}

pub(super) fn fields(
    input: &Input<'_>,
    design: &Design,
    size: Q,
    heating: Option<&HeatComparison>,
) -> Result<String, Refused> {
    let mut parts = Vec::new();
    let mut total = Bounds::point(Q::ZERO);
    for a in design.recipe.iter().filter(|a| a.parts > 0) {
        let label = input
            .labels
            .get(&a.id)
            .ok_or_else(|| Refused::internal("cannot bind the selected mass to a formula"))?;
        let claim = structure::formula_mass(&label.formula)?;
        let molar_mass = outward(claim.enclosure.exact())?;
        let amount = molar_mass.checked_mul(Bounds::point(Q::integer(i128::from(a.parts))))?;
        total = total.checked_add(amount)?;
        parts.push((label.smiles, claim.conditions(), molar_mass, amount));
    }
    let mean = outward(total.checked_div(Bounds::point(Q::integer(i128::from(input.total))))?)?;
    let mut rows = Vec::with_capacity(parts.len());
    for (smiles, conditions, mass, amount) in parts {
        rows.push(format!(
            r#"{{"smiles":{},"molar_mass_g_mol":{},"grams":{},"conditions":{}}}"#,
            json::string(smiles),
            shown(mass),
            shown(grams(amount, total, size)?),
            json::string(&conditions),
        ));
    }
    let heat = match heating {
        Some(h) => heat_fields(h, mean)?,
        None => String::new(),
    };
    Ok(format!(
        concat!(
            r#","batch":{{"programmed_total_g":"{}","mean_molar_mass_g_mol":{},"#,
            r#""ingredients":[{}],"basis":{}{}}}"#
        ),
        digits(size),
        shown(mean),
        rows.join(","),
        json::string(BASIS),
        heat
    ))
}
