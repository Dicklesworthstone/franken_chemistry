//! Explicit command setpoints and conservative stream topology for route schema 2.

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::Rational;
use fchem_elements::codec::{Decoder, Encoder, Field, malformed};

use super::{FilmState, Operation, check_label, route_refusal};
use crate::FormulationResult;

/// Maximum number of commands and branch/merge rules in a stream-bound route.
pub const MAX_FLOW_OPS: usize = 256;
/// Maximum number of setpoint knots, including the initial and terminal knots.
pub const MAX_PROFILE_KNOTS: usize = 256;
/// Maximum number of distinct stream names, including consumed streams.
pub const MAX_STREAMS: usize = 256;

pub(super) fn check_stream_label(text: &str) -> FormulationResult<()> {
    if text.trim().is_empty()
        || text.len() > super::MAX_LABEL_BYTES
        || text.chars().any(char::is_control)
    {
        return Err(route_refusal(
            "stream and package labels must be bounded nonblank text without control characters",
        ));
    }
    Ok(())
}

/// How the recipe enters a process. Package values identify the recipe packages; keys name the process streams.
/// A package occurs exactly once. These are commanded input bindings, not observations of material transfer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouteInputs {
    WholeFeed { stream: String },
    Packages { streams: BTreeMap<String, String> },
}

impl RouteInputs {
    pub fn initial_streams(&self) -> BTreeSet<String> {
        match self {
            Self::WholeFeed { stream } => BTreeSet::from([stream.clone()]),
            Self::Packages { streams } => streams.keys().cloned().collect(),
        }
    }

    fn validate(&self) -> FormulationResult<()> {
        match self {
            Self::WholeFeed { stream } => check_stream_label(stream),
            Self::Packages { streams } => {
                if streams.is_empty() || streams.len() > super::MAX_OPS {
                    return Err(route_refusal(
                        "a package binding needs 1..=64 input streams",
                    ));
                }
                let mut packages = BTreeSet::new();
                for (stream, package) in streams {
                    check_stream_label(stream)?;
                    check_stream_label(package)?;
                    if !packages.insert(package) {
                        return Err(route_refusal(
                            "each recipe package must enter exactly one input stream",
                        ));
                    }
                }
                Ok(())
            }
        }
    }

    pub(super) fn validate_recipe(
        &self,
        recipe: &crate::recipe::FormulationSpec,
    ) -> FormulationResult<()> {
        self.validate()?;
        if let Self::Packages { streams } = self {
            let packages: BTreeSet<_> = recipe
                .slots()
                .values()
                .filter_map(|slot| slot.package())
                .collect();
            let declared: BTreeSet<_> = streams.values().map(String::as_str).collect();
            if recipe.slots().values().any(|slot| slot.package().is_none()) || declared != packages
            {
                return Err(route_refusal(
                    "route inputs must cover every recipe package exactly once",
                ));
            }
        }
        Ok(())
    }
}

/// Setpoint interpolation between knots. `Previous` holds the preceding value until the next knot, where the
/// next declared setpoint applies. The terminal knot is retained even when it has no positive-duration hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation {
    Linear,
    Previous,
}

/// One commanded environmental setpoint at a time in seconds from the start of the action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvironmentKnot {
    pub time_s: Rational,
    pub temperature_k: Rational,
    pub relative_humidity: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvironmentProfile {
    interpolation: Interpolation,
    knots: Vec<EnvironmentKnot>,
}

impl EnvironmentProfile {
    pub fn new(
        interpolation: Interpolation,
        knots: Vec<EnvironmentKnot>,
    ) -> FormulationResult<Self> {
        if !(2..=MAX_PROFILE_KNOTS).contains(&knots.len())
            || knots[0].time_s != Rational::ZERO
            || knots
                .windows(2)
                .any(|pair| pair[1].time_s <= pair[0].time_s)
            || knots.iter().any(|point| {
                point.temperature_k <= Rational::ZERO
                    || point.relative_humidity < Rational::ZERO
                    || point.relative_humidity > Rational::ONE
            })
        {
            return Err(route_refusal(
                "an environment profile needs 2..=256 increasing time knots starting at zero, positive kelvin and humidity in [0, 1]",
            ));
        }
        for knot in &knots {
            super::check_setpoint(knot.temperature_k).map_err(|e| {
                let time = crate::units::decimal(knot.time_s);
                e.within(&format!("the profile at {time} s"))
            })?;
        }
        Ok(Self {
            interpolation,
            knots,
        })
    }

    pub fn hold(
        duration_s: Rational,
        temperature_k: Rational,
        relative_humidity: Rational,
    ) -> FormulationResult<Self> {
        Self::new(
            Interpolation::Previous,
            vec![
                EnvironmentKnot {
                    time_s: Rational::ZERO,
                    temperature_k,
                    relative_humidity,
                },
                EnvironmentKnot {
                    time_s: duration_s,
                    temperature_k,
                    relative_humidity,
                },
            ],
        )
    }

    pub fn interpolation(&self) -> Interpolation {
        self.interpolation
    }
    pub fn knots(&self) -> &[EnvironmentKnot] {
        &self.knots
    }
    pub fn duration_s(&self) -> Rational {
        self.knots[self.knots.len() - 1].time_s
    }
}

/// The six §31.1 action families with explicit setpoints on a named stream. Mixing does not imply a merge;
/// `Operation::Merge` separately declares which materials are combined. No action sets conversion, density,
/// cell size, modulus or any other achieved state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StreamAction {
    Mix {
        label: String,
        duration_s: Rational,
        speed_rpm: Rational,
    },
    Apply {
        label: String,
        thickness_um: Rational,
        film: FilmState,
    },
    Cure {
        label: String,
        environment: EnvironmentProfile,
    },
    Foam {
        label: String,
        duration_s: Rational,
        pressure_pa: Rational,
    },
    PostCure {
        label: String,
        environment: EnvironmentProfile,
    },
    Cut {
        label: String,
        dimensions_mm: [Rational; 3],
    },
}

impl StreamAction {
    pub fn label(&self) -> &str {
        match self {
            Self::Mix { label, .. }
            | Self::Apply { label, .. }
            | Self::Cure { label, .. }
            | Self::Foam { label, .. }
            | Self::PostCure { label, .. }
            | Self::Cut { label, .. } => label,
        }
    }

    pub(super) fn validate(&self) -> FormulationResult<()> {
        check_label(self.label())?;
        let valid = match self {
            Self::Mix {
                duration_s,
                speed_rpm,
                ..
            } => *duration_s > Rational::ZERO && *speed_rpm > Rational::ZERO,
            Self::Apply { thickness_um, .. } => *thickness_um > Rational::ZERO,
            Self::Foam {
                duration_s,
                pressure_pa,
                ..
            } => *duration_s > Rational::ZERO && *pressure_pa > Rational::ZERO,
            Self::Cut { dimensions_mm, .. } => {
                dimensions_mm.iter().all(|value| *value > Rational::ZERO)
            }
            Self::Cure { .. } | Self::PostCure { .. } => true,
        };
        if !valid {
            return Err(route_refusal(
                "stream-action durations, speeds, absolute pressures and dimensions must be positive",
            ));
        }
        Ok(())
    }
}

pub(super) fn is_flow_operation(op: &Operation) -> bool {
    matches!(
        op,
        Operation::OnStream { .. } | Operation::Split { .. } | Operation::Merge { .. }
    )
}

pub(super) fn validate_flow(
    inputs: &RouteInputs,
    ops: &[Operation],
) -> FormulationResult<BTreeSet<String>> {
    inputs.validate()?;
    let mut active = inputs.initial_streams();
    let mut seen = active.clone();
    let require = |active: &BTreeSet<String>, stream: &str| {
        if active.contains(stream) {
            Ok(())
        } else {
            Err(route_refusal(format!(
                "process stream {stream:?} does not exist at this operation"
            )))
        }
    };
    let fresh = |seen: &BTreeSet<String>, stream: &str| {
        if seen.contains(stream) {
            Err(route_refusal(format!(
                "process stream name {stream:?} was already used"
            )))
        } else {
            Ok(())
        }
    };
    for op in ops {
        match op {
            Operation::OnStream { stream, .. } => require(&active, stream)?,
            Operation::Split {
                input,
                output_mass_fractions,
                ..
            } => {
                require(&active, input)?;
                for output in output_mass_fractions.keys() {
                    fresh(&seen, output)?;
                }
                active.remove(input);
                active.extend(output_mass_fractions.keys().cloned());
                seen.extend(output_mass_fractions.keys().cloned());
            }
            Operation::Merge { inputs, output, .. } => {
                for input in inputs {
                    require(&active, input)?;
                }
                fresh(&seen, output)?;
                for input in inputs {
                    active.remove(input);
                }
                active.insert(output.clone());
                seen.insert(output.clone());
            }
            _ => {
                return Err(route_refusal(
                    "every version-2 command must name its stream; unbound commands cannot be mixed into a stream route",
                ));
            }
        }
        if seen.len() > MAX_STREAMS {
            return Err(route_refusal(
                "a process route exceeds 256 distinct stream names",
            ));
        }
    }
    Ok(active)
}

impl Field for RouteInputs {
    fn encode_payload(&self, encoder: &mut Encoder) {
        match self {
            Self::WholeFeed { stream } => {
                encoder.field(&1u8);
                encoder.str_field(stream);
            }
            Self::Packages { streams } => {
                encoder.field(&2u8);
                encoder.field(streams);
            }
        }
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let value = match decoder.field::<u8>()? {
            1 => Self::WholeFeed {
                stream: decoder.field()?,
            },
            2 => Self::Packages {
                streams: decoder.field()?,
            },
            _ => return Err(malformed("unsupported process input binding")),
        };
        value.validate().map_err(|r| malformed(&r.reason))?;
        Ok(value)
    }
}

impl Field for EnvironmentKnot {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&self.time_s);
        encoder.field(&self.temperature_k);
        encoder.field(&self.relative_humidity);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self {
            time_s: decoder.field()?,
            temperature_k: decoder.field()?,
            relative_humidity: decoder.field()?,
        })
    }
}

impl Field for EnvironmentProfile {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&match self.interpolation {
            Interpolation::Linear => 1u8,
            Interpolation::Previous => 2u8,
        });
        encoder.field(&self.knots);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let mode = match decoder.field::<u8>()? {
            1 => Interpolation::Linear,
            2 => Interpolation::Previous,
            _ => return Err(malformed("unsupported environment interpolation")),
        };
        Self::new(mode, decoder.field()?).map_err(|r| malformed(&r.reason))
    }
}

impl Field for StreamAction {
    fn encode_payload(&self, encoder: &mut Encoder) {
        let tag: u8 = match self {
            Self::Mix { .. } => 1,
            Self::Apply { .. } => 2,
            Self::Cure { .. } => 3,
            Self::Foam { .. } => 4,
            Self::PostCure { .. } => 5,
            Self::Cut { .. } => 6,
        };
        encoder.field(&tag);
        encoder.str_field(self.label());
        match self {
            Self::Mix {
                duration_s,
                speed_rpm,
                ..
            } => {
                encoder.field(duration_s);
                encoder.field(speed_rpm);
            }
            Self::Apply {
                thickness_um, film, ..
            } => {
                encoder.field(thickness_um);
                encoder.field(&matches!(film, FilmState::Wet));
            }
            Self::Cure { environment, .. } | Self::PostCure { environment, .. } => {
                encoder.field(environment)
            }
            Self::Foam {
                duration_s,
                pressure_pa,
                ..
            } => {
                encoder.field(duration_s);
                encoder.field(pressure_pa);
            }
            Self::Cut { dimensions_mm, .. } => {
                for dimension in dimensions_mm {
                    encoder.field(dimension);
                }
            }
        }
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let tag = decoder.field::<u8>()?;
        let label = decoder.field()?;
        let value = match tag {
            1 => Self::Mix {
                label,
                duration_s: decoder.field()?,
                speed_rpm: decoder.field()?,
            },
            2 => Self::Apply {
                label,
                thickness_um: decoder.field()?,
                film: if decoder.field::<bool>()? {
                    FilmState::Wet
                } else {
                    FilmState::Dry
                },
            },
            3 => Self::Cure {
                label,
                environment: decoder.field()?,
            },
            4 => Self::Foam {
                label,
                duration_s: decoder.field()?,
                pressure_pa: decoder.field()?,
            },
            5 => Self::PostCure {
                label,
                environment: decoder.field()?,
            },
            6 => Self::Cut {
                label,
                dimensions_mm: [decoder.field()?, decoder.field()?, decoder.field()?],
            },
            _ => return Err(malformed("unsupported stream action")),
        };
        value.validate().map_err(|r| malformed(&r.reason))?;
        Ok(value)
    }
}
