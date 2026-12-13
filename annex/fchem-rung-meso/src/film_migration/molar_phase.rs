//! Sourced transport phases on the same numerical molar film history.

use std::collections::BTreeMap;

use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::QuantityInput;

use super::super::model::FilmGeometry;
use super::{
    MolarBoundary, MolarDiffusion, MolarFilmProblem, MolarSpeciesInput,
    RetainedBoundaryConditions, invalid, validate_transport_values,
};
use crate::migration::text_present;

/// A separately sourced constant molar-transport phase. Every selection remains
/// inside its original D support; Gamma is a stability premise and does not
/// multiply an already Fick-mutual diffusion coefficient.
#[derive(Clone, Debug, PartialEq)]
pub struct MolarTransportPhase {
    diffusion: MolarDiffusion,
    diffusivity_m2_s: Rational,
    gamma: QuantityInput,
    source: String,
}

impl MolarTransportPhase {
    pub fn new(
        diffusion: MolarDiffusion,
        diffusivity_m2_s: Rational,
        gamma: QuantityInput,
        source: String,
    ) -> Result<Self> {
        text_present(&source, "molar transport phase selection source")?;
        validate_transport_values(&diffusion, diffusivity_m2_s, &gamma)?;
        Ok(Self { diffusion, diffusivity_m2_s, gamma, source })
    }

    pub fn diffusion(&self) -> &MolarDiffusion {
        &self.diffusion
    }
    pub fn diffusivity_m2_s(&self) -> Rational {
        self.diffusivity_m2_s
    }
    pub fn gamma(&self) -> &QuantityInput {
        &self.gamma
    }
    pub fn source(&self) -> &str {
        &self.source
    }

    pub(super) fn from_species(input: &MolarSpeciesInput) -> Self {
        Self {
            diffusion: input.diffusion.clone(),
            diffusivity_m2_s: input.diffusivity_m2_s,
            gamma: input.gamma.clone(),
            source: input.source.clone(),
        }
    }

    fn apply(&self, input: &mut MolarSpeciesInput) {
        input.diffusion = self.diffusion.clone();
        input.diffusivity_m2_s = self.diffusivity_m2_s;
        input.gamma = self.gamma.clone();
        input.source = self.source.clone();
    }
}

fn retained_boundary(
    condition: &RetainedBoundaryConditions,
    previous: &MolarBoundary,
) -> Result<MolarBoundary> {
    text_present(condition.source(), "retained molar boundary-condition source")?;
    let boundary = match (condition, previous) {
        (RetainedBoundaryConditions::Sealed { source }, MolarBoundary::Sealed { .. }) => {
            MolarBoundary::Sealed { source: source.clone() }
        }
        (
            RetainedBoundaryConditions::PerfectSink { source },
            MolarBoundary::PerfectSink { reservoir, initial_mol, .. },
        ) => MolarBoundary::PerfectSink {
            reservoir: *reservoir,
            initial_mol: *initial_mol,
            source: source.clone(),
        },
        (
            RetainedBoundaryConditions::Evaporating { transfer_m_s, source },
            MolarBoundary::Evaporating {
                initial_mol, ambient_concentration_mol_m3, ..
            },
        ) => MolarBoundary::Evaporating {
            initial_mol: *initial_mol,
            transfer_m_s: transfer_m_s.clone(),
            ambient_concentration_mol_m3: *ambient_concentration_mol_m3,
            source: source.clone(),
        },
        (
            RetainedBoundaryConditions::Partition { partition, transfer_m_s, source },
            MolarBoundary::Partition { reservoir, volume_m3, initial_mol, .. },
        ) => MolarBoundary::Partition {
            reservoir: *reservoir,
            volume_m3: *volume_m3,
            // This is historical source provenance, not the current amount.
            initial_mol: *initial_mol,
            partition: partition.clone(),
            transfer_m_s: transfer_m_s.clone(),
            source: source.clone(),
        },
        _ => {
            return Err(invalid(
                "retained molar conditions must match the active boundary type on each face; changing receiver type requires an explicit boundary replacement",
            ));
        }
    };
    boundary.validate()?;
    Ok(boundary)
}

impl MolarFilmProblem {
    pub(super) fn with_phase_conditions(
        &self,
        temperature_k: Rational,
        conditions: &BTreeMap<String, [RetainedBoundaryConditions; 2]>,
        transport: Option<&BTreeMap<String, MolarTransportPhase>>,
    ) -> Result<Self> {
        if conditions.len() != self.species.len()
            || !conditions.keys().eq(self.species.iter().map(|input| &input.id))
        {
            return Err(invalid(
                "a retained molar conditions change must cover exactly every existing species and both faces",
            ));
        }
        if transport.is_some_and(|phases| {
            phases.len() != self.species.len()
                || !phases.keys().eq(self.species.iter().map(|input| &input.id))
        }) {
            return Err(invalid(
                "a molar transport phase must declare every existing species, including receiver-only species",
            ));
        }
        let geometry = FilmGeometry::new(
            self.geometry.area_m2(),
            self.geometry.thickness_m(),
            self.geometry.cells(),
            temperature_k,
            self.geometry.state().to_owned(),
            self.geometry.kinematics().clone(),
            self.geometry.source().to_owned(),
        )?;
        let mut next = self.clone();
        for input in &mut next.species {
            let requested = &conditions[&input.id];
            let previous = [&input.substrate, &input.top];
            let boundaries = [
                retained_boundary(&requested[0], previous[0])?,
                retained_boundary(&requested[1], previous[1])?,
            ];
            let prior_maximum = self.maximum_concentration_mol_m3[&input.id];
            let mut maximum = prior_maximum;
            for (old, new) in previous.into_iter().zip(&boundaries) {
                if let (
                    MolarBoundary::Partition { partition: old_partition, .. },
                    MolarBoundary::Partition { partition: new_partition, .. },
                ) = (old, new)
                {
                    // The same prior envelope applies independently at each
                    // face. Multiplying both ratios would invent dependence.
                    let ratio = old_partition.selected().checked_div(new_partition.selected())?;
                    maximum = maximum.max(prior_maximum.checked_mul(ratio)?);
                }
            }
            if let Some(phases) = transport {
                phases[&input.id].apply(input);
            }
            input.diffusion.validate_query_exact(
                temperature_k,
                RationalInterval::new(Rational::ZERO, maximum)?,
                self.geometry.state(),
            )?;
            next.maximum_concentration_mol_m3.insert(input.id.clone(), maximum);
            input.substrate = boundaries[0].clone();
            input.top = boundaries[1].clone();
        }
        next.geometry = geometry;
        Ok(next)
    }
}
