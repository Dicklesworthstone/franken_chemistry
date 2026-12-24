//! Complete, sourced phase declarations for the retained molecular history.

use std::collections::BTreeMap;

use fchem_durability::{Rational, Refusal, RefusalCode, Result};
use fchem_elements::RationalInterval;
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::molar::{
    MolarBoundary, MolarConditionsChange, MolarDiffusion, MolarFilmProblem, MolarTransportPhase,
    RetainedBoundaryConditions,
};

use super::{
    boundary_json, coefficient, face, fields, in_kelvin, insert, invalid, molar_diffusion_spec,
    needed, q, quantity, sourced, string,
};

pub struct PhaseChange {
    pub temperature_k: Rational,
    pub source: String,
    pub fixed_geometry_premise: String,
    pub conditions: BTreeMap<String, [RetainedBoundaryConditions; 2]>,
    pub transport: Option<BTreeMap<String, MolarTransportPhase>>,
}

struct DiffusionPhase {
    diffusion: MolarDiffusion,
    selected: Rational,
    source: String,
}

/// Input order within a block is immaterial; omissions and duplicate keys
/// refuse before a numerical history is dispatched.
pub struct PhaseBlock {
    replacement: bool,
    temperature_k: Rational,
    source: String,
    fixed_geometry_premise: String,
    conditions: BTreeMap<String, [Option<RetainedBoundaryConditions>; 2]>,
    diffusion: BTreeMap<String, DiffusionPhase>,
    gamma: BTreeMap<String, QuantityInput>,
}

impl PhaseBlock {
    pub fn new(f: &[&str]) -> Result<Self> {
        fields(f, 4)?;
        Ok(Self {
            replacement: f[0] == "change-transport",
            temperature_k: in_kelvin(f[0], q(f[1])?)?,
            source: f[2].into(),
            fixed_geometry_premise: f[3].into(),
            conditions: BTreeMap::new(),
            diffusion: BTreeMap::new(),
            gamma: BTreeMap::new(),
        })
    }

    pub fn end_name(&self) -> &'static str {
        if self.replacement {
            "end-transport"
        } else {
            "end-conditions"
        }
    }

    pub fn push(&mut self, f: &[&str]) -> Result<()> {
        match f[0] {
            "phase-diffusion" if self.replacement => {
                fields(f, 17)?;
                if f[2] != "fick-mutual" || f[3] != "polymer" || f[4] != "moles-per-current-volume"
                {
                    return Err(Refusal::new(
                        RefusalCode::DiffusionKind,
                        "phase-diffusion requires fick-mutual / polymer / moles-per-current-volume",
                        "Supply a sourced molar mutual coefficient in the polymer frame; no mass or tracer conversion is inferred.",
                    ));
                }
                let diffusion = MolarDiffusion::new(
                    molar_diffusion_spec()?,
                    sourced(f[5], f[6], f[13], f[14])?,
                    RationalInterval::new(q(f[8])?, q(f[9])?)?,
                    RationalInterval::new(q(f[10])?, q(f[11])?)?,
                    f[12].into(),
                    f[15].into(),
                )?;
                insert(
                    &mut self.diffusion,
                    f[1].into(),
                    DiffusionPhase {
                        diffusion,
                        selected: q(f[7])?,
                        source: f[16].into(),
                    },
                    "phase-diffusion",
                )?;
            }
            "phase-gamma" if self.replacement => {
                fields(f, 6)?;
                insert(
                    &mut self.gamma,
                    f[1].into(),
                    sourced(f[2], f[3], f[4], f[5])?,
                    "phase-gamma",
                )?;
            }
            "keep-sealed" | "keep-sink" | "retain-partition" | "retain-evaporating" => {
                let condition = match f[0] {
                    "keep-sealed" | "keep-sink" => {
                        fields(f, 4)?;
                        if f[0] == "keep-sealed" {
                            RetainedBoundaryConditions::Sealed {
                                source: f[3].into(),
                            }
                        } else {
                            RetainedBoundaryConditions::PerfectSink {
                                source: f[3].into(),
                            }
                        }
                    }
                    "retain-partition" => {
                        fields(f, 7)?;
                        RetainedBoundaryConditions::Partition {
                            partition: coefficient(f[3], f[5], f[6])?,
                            transfer_m_s: coefficient(f[4], f[5], f[6])?,
                            source: f[6].into(),
                        }
                    }
                    _ => {
                        fields(f, 6)?;
                        RetainedBoundaryConditions::Evaporating {
                            transfer_m_s: coefficient(f[3], f[4], f[5])?,
                            source: f[5].into(),
                        }
                    }
                };
                let pair = self
                    .conditions
                    .entry(f[1].into())
                    .or_insert_with(|| [None, None]);
                if pair[face(f[2])?].replace(condition).is_some() {
                    return Err(invalid(
                        "a phase block declares the same retained species face twice",
                    ));
                }
            }
            _ => {
                return Err(invalid(format!(
                    "unexpected phase row {:?}; supply retained face conditions{} or {}; do not nest blocks",
                    f[0],
                    if self.replacement {
                        ", phase-diffusion and phase-gamma"
                    } else {
                        ""
                    },
                    self.end_name()
                )));
            }
        }
        Ok(())
    }

    pub fn finish(mut self) -> Result<PhaseChange> {
        if self.conditions.is_empty() {
            return Err(invalid(
                "a phase block requires both retained faces for every transported species",
            ));
        }
        let conditions = self
            .conditions
            .into_iter()
            .map(|(id, [substrate, top])| {
                let substrate = needed(substrate, &format!("retained substrate face for {id}"))?;
                let top = needed(top, &format!("retained top face for {id}"))?;
                Ok((id, [substrate, top]))
            })
            .collect::<Result<BTreeMap<_, _>>>()?;
        let transport = if self.replacement {
            let mut phases = BTreeMap::new();
            for id in conditions.keys() {
                let d = needed(
                    self.diffusion.remove(id),
                    &format!("phase-diffusion for {id}"),
                )?;
                let gamma = needed(self.gamma.remove(id), &format!("phase-gamma for {id}"))?;
                phases.insert(
                    id.clone(),
                    MolarTransportPhase::new(d.diffusion, d.selected, gamma, d.source)?,
                );
            }
            if !self.diffusion.is_empty() || !self.gamma.is_empty() {
                return Err(invalid(
                    "phase transport declarations reference a species without both retained faces",
                ));
            }
            Some(phases)
        } else {
            None
        };
        Ok(PhaseChange {
            temperature_k: self.temperature_k,
            source: self.source,
            fixed_geometry_premise: self.fixed_geometry_premise,
            conditions,
            transport,
        })
    }
}

fn transport_json(
    d: &MolarDiffusion,
    selected: Rational,
    gamma: &QuantityInput,
    source: &str,
) -> String {
    format!(
        concat!(
            "{{\"diffusion\":{{\"kind\":\"fick-mutual\",\"frame\":\"polymer\",\"basis\":\"moles-per-current-volume\",\"support\":{},",
            "\"temperature_k\":[{},{}],\"concentration_mol_m3\":[{},{}],\"state\":{},\"constant_model_source\":{}}},",
            "\"selected_d_m2_s\":{},\"gamma\":{},\"selection_source\":{}}}"
        ),
        quantity(d.d_m2_s(), "m2/s"),
        string(&d.valid_temperature_k().lo().to_string()),
        string(&d.valid_temperature_k().hi().to_string()),
        string(&d.valid_concentration_mol_m3().lo().to_string()),
        string(&d.valid_concentration_mol_m3().hi().to_string()),
        string(d.state()),
        string(d.source()),
        string(&selected.to_string()),
        quantity(gamma, "1"),
        string(source)
    )
}

fn phases_json(phases: Option<&BTreeMap<String, MolarTransportPhase>>) -> String {
    phases.map_or_else(
        || "null".into(),
        |phases| {
            format!(
                "{{{}}}",
                phases
                    .iter()
                    .map(|(id, phase)| {
                        format!(
                            "{}:{}",
                            string(id),
                            transport_json(
                                phase.diffusion(),
                                phase.diffusivity_m2_s(),
                                phase.gamma(),
                                phase.source()
                            )
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            )
        },
    )
}

fn boundaries_json(boundaries: &BTreeMap<String, [MolarBoundary; 2]>) -> String {
    format!(
        "{{{}}}",
        boundaries
            .iter()
            .map(|(id, pair)| {
                format!(
                    "{}:[{},{}]",
                    string(id),
                    boundary_json(&pair[0]),
                    boundary_json(&pair[1])
                )
            })
            .collect::<Vec<_>>()
            .join(",")
    )
}

pub fn event_json(event: &MolarConditionsChange) -> String {
    format!(
        concat!(
            "{{\"kind\":{},\"time_s\":{},\"previous_temperature_k\":{},\"temperature_k\":{},",
            "\"source\":{},\"fixed_geometry_premise\":{},\"material_transferred\":false,",
            "\"previous_boundaries\":{},\"boundaries\":{},\"previous_transport\":{},\"transport\":{}}}"
        ),
        string(if event.transport().is_some() {
            "transport-change"
        } else {
            "conditions-change"
        }),
        string(&event.time_s().to_string()),
        string(&event.previous_temperature_k().to_string()),
        string(&event.temperature_k().to_string()),
        string(event.source()),
        string(event.fixed_geometry_premise()),
        boundaries_json(event.previous_boundaries()),
        boundaries_json(event.boundaries()),
        phases_json(event.previous_transport()),
        phases_json(event.transport())
    )
}

pub fn active_json(problem: &MolarFilmProblem) -> String {
    let transport = problem
        .species()
        .iter()
        .map(|species| {
            format!(
                "{}:{}",
                string(&species.id),
                transport_json(
                    &species.diffusion,
                    species.diffusivity_m2_s,
                    &species.gamma,
                    &species.source
                )
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"temperature_k\":{},\"state\":{},\"transport\":{{{transport}}}}}",
        string(&problem.geometry().temperature_k().to_string()),
        string(problem.geometry().state())
    )
}
