//! The finished batch models restated as joint realizations: a feed weighed on one balance, and a foam that loses CO2.

use super::expression::{Boxes, Expression, Var};
use super::{
    Fate, JointSupport, RealizedComposition, RealizedInputs, Stream, WeighedMass, corrected_mass,
    invalid,
};
use crate::basis::foam::co2_g_per_mol;
use crate::basis::weighed::WeighedFeed;
use crate::basis::{FEED, FINAL_AFTER_CO2};
use crate::{
    FoamComposition, FoamGasSupport, FormulationResult, FormulationSpec, QuantityInput, Rational,
};
use std::collections::{BTreeMap, BTreeSet};

/// The extent variable of [`RealizedComposition::from_foam`], in moles of CO2 formed.
pub const WATER_REACTION: &str = "H2O + 2 NCO = urea + CO2";
pub const CO2: &str = "CO2";
pub const ESCAPED_CO2: &str = "escaped CO2";
pub const CAPSULE_CORE: &str = "capsule core";
pub const CAPSULE_SHELL: &str = "capsule shell";
pub const CORE_SHARE: &str = "capsule core mass fraction";
/// Everything in the article outside the capsules, including retained CO2.
pub const MATRIX: &str = "matrix";

impl RealizedComposition {
    /// One stream per weighed slot, all on the record's single balance, with the `feed` basis.
    pub fn from_weighed(recipe: &FormulationSpec, feed: &WeighedFeed) -> FormulationResult<Self> {
        let record = feed.record();
        if record.formulation != recipe.id() {
            return Err(invalid(
                "the weighing record names another recipe",
                "Use the recipe this batch was weighed for.",
            ));
        }
        let balance = &record.calibration.source;
        let mut boxes = Boxes::from([
            (Var::Scale(balance.clone()), record.calibration.scale),
            (Var::Offset(balance.clone()), record.calibration.offset_g),
        ]);
        let (mut weighed, mut streams) = (BTreeMap::new(), BTreeMap::new());
        for (slot, reading) in &record.indicated_g {
            boxes.insert(Var::Weighed(slot.clone()), *reading);
            let mass = WeighedMass {
                programmed_g: feed.programmed_g()[slot],
                measured_g: QuantityInput::measured(*reading, record.source.clone())?,
                balance: balance.clone(),
            };
            weighed.insert(slot.clone(), mass);
            let stream = Stream {
                mass_g: corrected_mass(slot, balance)?,
                fate: Fate::InArticle,
            };
            streams.insert(slot.clone(), stream);
        }
        let members = streams.keys().cloned().collect();
        let inputs = RealizedInputs {
            batch_mass_g: record.programmed_total_g,
            weighed,
            streams,
            support: JointSupport::boxed(boxes)?,
            law: None,
            nominal: None,
            bases: BTreeMap::from([(FEED.to_owned(), members)]),
        };
        Self::bind(recipe, inputs)
    }

    /// The §31.6 foam at its commanded feed: water extent, retained CO2 and capsule core fraction vary independently
    /// inside their bounds, and the `final-after-co2` basis covers what stays in the article.
    pub fn from_foam(gas: &FoamGasSupport) -> FormulationResult<Self> {
        let batch = gas.bound();
        let (_, article) = FoamComposition::from_batch(gas)?;
        let extent = Var::Extent(WATER_REACTION.to_owned());
        let retained = Var::Retained(CO2.to_owned());
        let share = Var::Input(CORE_SHARE.to_owned());
        let mut boxes = Boxes::from([
            (extent.clone(), gas.water_extent_mol()),
            (retained.clone(), gas.retained_fraction().bounds()),
        ]);
        let formed = Expression::from(extent).checked_scale(co2_g_per_mol()?)?;
        let escaped = formed.checked_sub(&formed.checked_mul(&retained.into())?)?;
        let capsule = Expression::from(article.capsule_mass_g());
        let matrix = Expression::from(batch.batch_mass_g())
            .checked_sub(&capsule)?
            .checked_sub(&escaped)?;
        let mut kept = vec![(MATRIX, matrix)];
        if article.capsule_mass_g() > Rational::ZERO {
            boxes.insert(share.clone(), article.capsule_core_share());
            let core = capsule.checked_mul(&share.into())?;
            kept.push((CAPSULE_SHELL, capsule.checked_sub(&core)?));
            kept.push((CAPSULE_CORE, core));
        }
        let members: BTreeSet<String> = kept.iter().map(|(name, _)| (*name).to_owned()).collect();
        let mut streams: BTreeMap<String, Stream> = kept
            .into_iter()
            .map(|(name, mass_g)| {
                let fate = Fate::InArticle;
                (name.to_owned(), Stream { mass_g, fate })
            })
            .collect();
        let gone = Stream {
            mass_g: escaped,
            fate: Fate::Escaped,
        };
        streams.insert(ESCAPED_CO2.to_owned(), gone);
        let inputs = RealizedInputs {
            batch_mass_g: batch.batch_mass_g(),
            weighed: BTreeMap::new(),
            streams,
            support: JointSupport::boxed(boxes)?,
            law: None,
            nominal: None,
            bases: BTreeMap::from([(FINAL_AFTER_CO2.to_owned(), members)]),
        };
        Self::bind(batch.formulation(), inputs)
    }
}
