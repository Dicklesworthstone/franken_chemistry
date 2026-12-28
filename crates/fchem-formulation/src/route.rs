//! `ProcessRoute { ops }` and its identity `ProcessRouteId` (§30.2 kind `route`; §31.1; BD-041.05).
//!
//! A route is an ordered list of operations with their setpoints or trajectories and merge rules (a `Mix` names the
//! streams or packages it combines). It is hashed on its own, independent of the recipe digest (§30.2: the same recipe
//! under a different cure is a different material state). Operations are actions: none of them sets an achieved state
//! (crosslink density, M_c, MW, conversion, cell size, Tg), and no API here edits one (INV-DATA-14; §31.3).
//!
//! The six operation kinds are §31.1's: `Mix`, `Apply{thickness}`, `Cure{T(t), RH(t)}`, `Foam`, `PostCure`, `Cut`. Each
//! keeps the formulator's verb as its `label` (hashed), so "flash", "cure" and "condition" are distinct `Cure` steps.
//! [`Operation::parse`] reads the route strings of the §31.5–§31.6 recipe files; an unknown verb refuses rather than
//! being guessed (new operations enter by §28A.3's extension path).
//!
//! Version 2 additionally binds those same commands to explicit feed/package streams and exact branch/merge
//! rules. [`StreamAction`] retains detailed setpoints without treating them as achieved material properties.
//! Existing unbound routes retain their version-1 bytes and identities.

mod flow;
pub use flow::{
    EnvironmentKnot, EnvironmentProfile, Interpolation, MAX_FLOW_OPS, MAX_PROFILE_KNOTS,
    MAX_STREAMS, RouteInputs, StreamAction,
};

use crate::refusal::{FormulationRefusal, FormulationResult};
use fchem_elements::codec::{Canonical, Decoder, Encoder, Field, Id, IdKind, malformed};
use fchem_elements::{Rational, RefusalCode};
use std::collections::{BTreeMap, BTreeSet};

/// Bounds on a route: at most this many operations, trajectory segments and merge inputs.
pub const MAX_OPS: usize = 64;
const MAX_LABEL_BYTES: usize = 128;
/// The lowest temperature of a route step or a rest, in kelvin. Lower values are degrees Celsius written as kelvin: 23 °C as
/// 23 K. Coatings and foams are not processed there.
pub(crate) const LOWEST_SETPOINT_K: i128 = 100;

/// Identity kind of a process route (§30.2 kind `route`).
#[derive(Debug)]
pub enum RouteKind {}
impl IdKind for RouteKind {
    const KIND: &'static str = "route";
}
/// `fchem:route:<hex64>`: the full 32-byte identity of a [`ProcessRoute`].
pub type ProcessRouteId = Id<RouteKind>;

/// The unverified command transcript has its own domain, separate from a compiled route.
pub const TRANSCRIPT_DOMAIN: &str = "org.franken-chemistry.annex-declared-route.v1";

/// Bind the original tokens, including unsupported fields, without issuing a route ID.
pub fn declaration_transcript_hash(commands: &[(String, Vec<String>)]) -> String {
    let mut bytes = Encoder::new();
    (commands.len() as u64).encode_payload(&mut bytes);
    for (flag, args) in commands {
        bytes.str_field(flag);
        // v1 stores the argument count and each framed string without an outer vector frame.
        args.encode_payload(&mut bytes);
    }
    fs_blake3::hash_domain(TRANSCRIPT_DOMAIN, &bytes.finish()).to_hex()
}

fn route_refusal(reason: impl Into<String>) -> FormulationRefusal {
    FormulationRefusal::core(
        RefusalCode::CompositionUnclosed,
        reason,
        "Write each route step as `<verb> <setpoints>` with a §31.1 operation verb, durations in s/min/h/d, \
         temperatures in K, relative humidity as a fraction followed by RH and thickness in µm wet or dry.",
    )
}
/// Refuse a positive temperature below [`LOWEST_SETPOINT_K`]. Zero and below have a refusal of their own.
fn check_setpoint(temperature_k: Rational) -> FormulationResult<()> {
    if temperature_k >= Rational::integer(LOWEST_SETPOINT_K) {
        return Ok(());
    }
    Err(FormulationRefusal::core(
        RefusalCode::CompositionUnclosed,
        format!(
            "a temperature setpoint of {} K is below the {LOWEST_SETPOINT_K} K limit for a route",
            crate::units::decimal(temperature_k)
        ),
        "Give route temperatures in kelvin: 23 °C is 296.15 K and 80 °C is 353.15 K.",
    ))
}
fn check_label(text: &str) -> FormulationResult<()> {
    if text.trim().is_empty()
        || text.len() > MAX_LABEL_BYTES
        || text.chars().any(char::is_whitespace)
    {
        return Err(route_refusal(format!(
            "route label {text:?} must be 1..={MAX_LABEL_BYTES} bytes without whitespace"
        )));
    }
    Ok(())
}

/// Whether an applied film thickness is stated wet or dry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FilmState {
    Wet,
    Dry,
}

/// One trajectory segment: hold or ramp from `start` to `end` over `duration_s` seconds (start = end is a hold).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    pub duration_s: Rational,
    pub start: Rational,
    pub end: Rational,
}

/// A piecewise-linear setpoint trajectory (temperature in K, or relative humidity as a fraction in [0, 1]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trajectory(Vec<Segment>);
impl Trajectory {
    /// Refuses an empty trajectory, a nonpositive duration, or more than [`MAX_OPS`] segments.
    pub fn new(segments: Vec<Segment>) -> FormulationResult<Self> {
        if segments.is_empty() || segments.len() > MAX_OPS {
            return Err(route_refusal(format!(
                "a trajectory needs 1..={MAX_OPS} segments"
            )));
        }
        if segments.iter().any(|s| s.duration_s <= Rational::ZERO) {
            return Err(route_refusal(
                "a trajectory segment needs a positive duration",
            ));
        }
        Ok(Self(segments))
    }
    /// A single isothermal (or iso-humid) hold.
    pub fn hold(duration_s: Rational, value: Rational) -> FormulationResult<Self> {
        Self::new(vec![Segment {
            duration_s,
            start: value,
            end: value,
        }])
    }
    pub fn segments(&self) -> &[Segment] {
        &self.0
    }
}

/// A process operation (§31.1). Setpoints are exact rationals: designed quantities, never f64.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operation {
    /// Combine named streams or packages, in the stated order (a merge rule); empty means everything so far.
    Mix { label: String, inputs: Vec<String> },
    /// Apply a film of the stated thickness in µm.
    Apply {
        label: String,
        thickness_um: Rational,
        film: FilmState,
    },
    /// Hold or ramp temperature T(t) (K), with an optional relative humidity RH(t) (fraction).
    Cure {
        label: String,
        temperature: Trajectory,
        humidity: Option<Trajectory>,
    },
    /// Let the mixture foam (free rise or moulded, named by the label).
    Foam { label: String },
    /// A post-cure schedule after the primary cure.
    PostCure {
        label: String,
        temperature: Trajectory,
        humidity: Option<Trajectory>,
    },
    /// Mechanical post-processing of the solid: cutting, or crushing to open cells ([U] default: "crush" is a `Cut`
    /// step, since §31.1 lists no other mechanical operation).
    Cut { label: String },
    /// A detailed §31.1 command applied to one currently active stream (version 2 only).
    OnStream {
        stream: String,
        action: StreamAction,
    },
    /// Divide one active stream into fresh names using exact commanded mass fractions.
    Split {
        label: String,
        input: String,
        output_mass_fractions: BTreeMap<String, Rational>,
    },
    /// Consume each listed active stream once and combine it into a fresh stream.
    /// Input order is retained as a declared merge rule, independently of mix speed.
    Merge {
        label: String,
        inputs: Vec<String>,
        output: String,
    },
}

impl Operation {
    pub fn label(&self) -> &str {
        match self {
            Self::Mix { label, .. }
            | Self::Apply { label, .. }
            | Self::Cure { label, .. }
            | Self::Foam { label }
            | Self::PostCure { label, .. }
            | Self::Cut { label }
            | Self::Split { label, .. }
            | Self::Merge { label, .. } => label,
            Self::OnStream { action, .. } => action.label(),
        }
    }
    const fn tag(&self) -> u8 {
        match self {
            Self::Mix { .. } => 1,
            Self::Apply { .. } => 2,
            Self::Cure { .. } => 3,
            Self::Foam { .. } => 4,
            Self::PostCure { .. } => 5,
            Self::Cut { .. } => 6,
            Self::OnStream { .. } => 7,
            Self::Split { .. } => 8,
            Self::Merge { .. } => 9,
        }
    }

    /// Validate an operation built in code (labels, setpoint ranges).
    pub fn validated(self) -> FormulationResult<Self> {
        check_label(self.label())?;
        match &self {
            Self::Mix { inputs, .. } => {
                if inputs.len() > MAX_OPS {
                    return Err(route_refusal("a mix step names too many inputs"));
                }
                for input in inputs {
                    check_label(input)?;
                }
            }
            Self::Apply { thickness_um, .. } => {
                if *thickness_um <= Rational::ZERO {
                    return Err(route_refusal("an applied thickness must be positive"));
                }
            }
            Self::Cure {
                label,
                temperature,
                humidity,
            }
            | Self::PostCure {
                label,
                temperature,
                humidity,
            } => {
                for s in temperature.segments() {
                    if s.start <= Rational::ZERO || s.end <= Rational::ZERO {
                        return Err(route_refusal(
                            "a temperature setpoint must be a positive kelvin value",
                        ));
                    }
                    // The reader of recipe files names a step that holds one temperature.
                    let checked = check_setpoint(s.start).and_then(|()| check_setpoint(s.end));
                    if s.start == s.end {
                        checked?;
                    } else {
                        checked.map_err(|e| e.within(&format!("the ramp of {label:?}")))?;
                    }
                }
                if let Some(rh) = humidity {
                    for s in rh.segments() {
                        let inside = |v: Rational| v >= Rational::ZERO && v <= Rational::ONE;
                        if !inside(s.start) || !inside(s.end) {
                            return Err(route_refusal("relative humidity is a fraction in [0, 1]"));
                        }
                    }
                }
            }
            Self::Foam { .. } | Self::Cut { .. } => {}
            Self::OnStream { stream, action } => {
                flow::check_stream_label(stream)?;
                action.validate()?;
            }
            Self::Split {
                input,
                output_mass_fractions,
                ..
            } => {
                flow::check_stream_label(input)?;
                if output_mass_fractions.is_empty() || output_mass_fractions.len() > MAX_OPS {
                    return Err(route_refusal("a split needs 1..=64 output streams"));
                }
                let mut total = Rational::ZERO;
                for (name, fraction) in output_mass_fractions {
                    flow::check_stream_label(name)?;
                    if *fraction <= Rational::ZERO {
                        return Err(route_refusal(
                            "split mass fractions must be strictly positive",
                        ));
                    }
                    total = total.checked_add(*fraction)?;
                }
                if total != Rational::ONE {
                    return Err(route_refusal(
                        "split mass fractions must sum exactly to one",
                    ));
                }
            }
            Self::Merge { inputs, output, .. } => {
                flow::check_stream_label(output)?;
                if inputs.is_empty() || inputs.len() > MAX_OPS {
                    return Err(route_refusal("a merge needs 1..=64 input streams"));
                }
                let mut seen = BTreeSet::new();
                for input in inputs {
                    flow::check_stream_label(input)?;
                    if !seen.insert(input) {
                        return Err(route_refusal(
                            "a merge cannot consume an input stream twice",
                        ));
                    }
                }
            }
        }
        Ok(self)
    }

    /// Read one route step as the §31.5–§31.6 recipe files write it, e.g. `mix A:B`, `apply 60 µm wet`,
    /// `cure 30 min 353 K`, `condition 7 d 296 K 0.5 RH`, `free-rise`, `crush`.
    pub fn parse(text: &str) -> FormulationResult<Self> {
        let words: Vec<&str> = text.split_whitespace().collect();
        let (&verb, args) = words
            .split_first()
            .ok_or_else(|| route_refusal("an empty route step"))?;
        let op = match verb {
            "mix" | "premix" | "disperse" | "add" | "blend" => {
                if args.len() > 1 {
                    return Err(route_refusal(format!(
                        "mix step {text:?} has more than one input list"
                    )));
                }
                let inputs = args
                    .first()
                    .map(|list| {
                        list.split([':', '+'])
                            .map(str::to_owned)
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                Self::Mix {
                    label: verb.to_owned(),
                    inputs,
                }
            }
            "apply" => {
                let [value, unit, state] = args else {
                    return Err(route_refusal(format!(
                        "apply step {text:?} needs `<thickness> µm wet|dry`"
                    )));
                };
                if !matches!(*unit, "µm" | "um") {
                    return Err(route_refusal(format!(
                        "apply step {text:?} needs a µm thickness"
                    )));
                }
                let film = match *state {
                    "wet" => FilmState::Wet,
                    "dry" => FilmState::Dry,
                    _ => {
                        return Err(route_refusal(format!(
                            "apply step {text:?} must say whether the thickness is wet or dry"
                        )));
                    }
                };
                Self::Apply {
                    label: verb.to_owned(),
                    thickness_um: exact(value)?,
                    film,
                }
            }
            "cure" | "flash" | "condition" | "post-cure" | "postcure" => {
                let (duration_s, temperature_k, humidity) = schedule(text, args)?;
                let temperature = Trajectory::hold(duration_s, temperature_k)?;
                let humidity = humidity
                    .map(|rh| Trajectory::hold(duration_s, rh))
                    .transpose()?;
                if matches!(verb, "post-cure" | "postcure") {
                    Self::PostCure {
                        label: verb.to_owned(),
                        temperature,
                        humidity,
                    }
                } else {
                    Self::Cure {
                        label: verb.to_owned(),
                        temperature,
                        humidity,
                    }
                }
            }
            "free-rise" | "foam" | "mould-rise" => {
                if !args.is_empty() {
                    return Err(route_refusal(format!(
                        "foam step {text:?} takes no setpoints"
                    )));
                }
                Self::Foam {
                    label: verb.to_owned(),
                }
            }
            "cut" | "crush" => {
                if !args.is_empty() {
                    return Err(route_refusal(format!("step {text:?} takes no setpoints")));
                }
                Self::Cut {
                    label: verb.to_owned(),
                }
            }
            other => {
                return Err(route_refusal(format!(
                    "route verb {other:?} is not a §31.1 operation; new operations enter by the §28A.3 extension path"
                )));
            }
        };
        op.validated()
    }
}

fn exact(text: &str) -> FormulationResult<Rational> {
    text.parse::<Rational>()
        .map_err(|_| route_refusal(format!("setpoint {text:?} is not an exact decimal")))
}

/// `<n> s|min|h|d <T> K [<rh> RH]`.
fn schedule(
    text: &str,
    args: &[&str],
) -> FormulationResult<(Rational, Rational, Option<Rational>)> {
    let (duration, unit, temperature, kelvin, rest) = match args {
        [d, u, t, k, rest @ ..] => (*d, *u, *t, *k, rest),
        _ => {
            return Err(route_refusal(format!(
                "schedule step {text:?} needs `<duration> <unit> <temperature> K`"
            )));
        }
    };
    let seconds = match unit {
        "s" => 1,
        "min" => 60,
        "h" => 3_600,
        "d" => 86_400,
        _ => {
            return Err(route_refusal(format!(
                "schedule step {text:?}: duration unit {unit:?} is not s, min, h or d"
            )));
        }
    };
    if kelvin != "K" {
        return Err(route_refusal(format!(
            "schedule step {text:?}: temperatures are in K"
        )));
    }
    let duration_s = exact(duration)?.checked_mul(Rational::integer(seconds))?;
    let temperature_k = exact(temperature)?;
    let humidity = match rest {
        [] => None,
        [rh, "RH"] => Some(exact(rh)?),
        _ => {
            return Err(route_refusal(format!(
                "schedule step {text:?}: trailing setpoints must be `<fraction> RH`"
            )));
        }
    };
    Ok((duration_s, temperature_k, humidity))
}

/// An ordered process route (§31.1). Its identity is [`ProcessRoute::id`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessRoute {
    ops: Vec<Operation>,
    inputs: Option<RouteInputs>,
    final_streams: Option<BTreeSet<String>>,
}

impl ProcessRoute {
    /// Refuses an empty route or more than [`MAX_OPS`] operations; every operation is validated.
    pub fn new(ops: Vec<Operation>) -> FormulationResult<Self> {
        if ops.is_empty() || ops.len() > MAX_OPS {
            return Err(route_refusal(format!(
                "a process route needs 1..={MAX_OPS} operations"
            )));
        }
        let ops = ops
            .into_iter()
            .map(Operation::validated)
            .collect::<FormulationResult<Vec<_>>>()?;
        if ops.iter().any(flow::is_flow_operation) {
            return Err(route_refusal(
                "stream commands need explicit route inputs; use ProcessRoute::with_inputs",
            ));
        }
        Ok(Self {
            ops,
            inputs: None,
            final_streams: None,
        })
    }
    /// Build a version-2 route with explicit input binding and checked stream flow.
    ///
    /// Every step is `OnStream`, `Split` or `Merge`. A stream must exist when used; split/merge inputs are consumed
    /// once and output names are never reused. This verifies commanded topology, not actual processing or yield.
    pub fn with_inputs(inputs: RouteInputs, ops: Vec<Operation>) -> FormulationResult<Self> {
        if ops.is_empty() || ops.len() > MAX_FLOW_OPS {
            return Err(route_refusal(format!(
                "a stream-bound process route needs 1..={MAX_FLOW_OPS} operations"
            )));
        }
        let ops = ops
            .into_iter()
            .map(Operation::validated)
            .collect::<FormulationResult<Vec<_>>>()?;
        let final_streams = flow::validate_flow(&inputs, &ops)?;
        Ok(Self {
            ops,
            inputs: Some(inputs),
            final_streams: Some(final_streams),
        })
    }
    /// Parse every step string in order.
    pub fn parse<S: AsRef<str>>(steps: &[S]) -> FormulationResult<Self> {
        Self::new(
            steps
                .iter()
                .zip(1..)
                .map(|(s, n)| {
                    let text = s.as_ref();
                    Operation::parse(text)
                        .map_err(|e| e.within(&format!("route step {n}, {text:?}")))
                })
                .collect::<FormulationResult<Vec<_>>>()?,
        )
    }
    pub fn ops(&self) -> &[Operation] {
        &self.ops
    }
    /// Explicit stream binding, absent for a historical version-1 route.
    pub fn inputs(&self) -> Option<&RouteInputs> {
        self.inputs.as_ref()
    }
    /// Active streams after a version-2 route. Legacy labels do not imply checked topology.
    pub fn final_streams(&self) -> Option<&BTreeSet<String>> {
        self.final_streams.as_ref()
    }
    /// Verify that a route's explicit packages cover the complete recipe exactly once, including zero-only
    /// packages. A legacy route has no such proof and refuses this query.
    pub fn validate_recipe_binding(
        &self,
        recipe: &crate::recipe::FormulationSpec,
    ) -> FormulationResult<()> {
        self.inputs.as_ref().ok_or_else(|| route_refusal(
            "a version-1 route has no explicit stream binding; labels alone do not prove recipe coverage",
        ))?.validate_recipe(recipe)
    }
    /// `fchem:route:<hex64>`: BLAKE3 over the ordered operations, setpoints, trajectories and merge rules.
    pub fn id(&self) -> ProcessRouteId {
        Id::of(self)
    }
}

impl Field for Segment {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&self.duration_s);
        encoder.field(&self.start);
        encoder.field(&self.end);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self {
            duration_s: decoder.field()?,
            start: decoder.field()?,
            end: decoder.field()?,
        })
    }
}

impl Field for Trajectory {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&self.0);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Trajectory::new(decoder.field()?).map_err(|r| malformed(&r.reason))
    }
}

impl Field for Operation {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&self.tag());
        match self {
            Self::Mix { label, inputs } => {
                encoder.str_field(label);
                encoder.field(inputs);
            }
            Self::Apply {
                label,
                thickness_um,
                film,
            } => {
                encoder.str_field(label);
                encoder.field(thickness_um);
                encoder.field(&matches!(film, FilmState::Wet));
            }
            Self::Cure {
                label,
                temperature,
                humidity,
            }
            | Self::PostCure {
                label,
                temperature,
                humidity,
            } => {
                encoder.str_field(label);
                encoder.field(temperature);
                encoder.field(humidity);
            }
            Self::Foam { label } | Self::Cut { label } => encoder.str_field(label),
            Self::OnStream { stream, action } => {
                encoder.str_field(stream);
                encoder.field(action);
            }
            Self::Split {
                label,
                input,
                output_mass_fractions,
            } => {
                encoder.str_field(label);
                encoder.str_field(input);
                encoder.field(output_mass_fractions);
            }
            Self::Merge {
                label,
                inputs,
                output,
            } => {
                encoder.str_field(label);
                encoder.field(inputs);
                encoder.str_field(output);
            }
        }
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let tag: u8 = decoder.field()?;
        if tag == 7 {
            return Self::OnStream {
                stream: decoder.field()?,
                action: decoder.field()?,
            }
            .validated()
            .map_err(|r| malformed(&r.reason));
        }
        let label: String = decoder.field()?;
        let op = match tag {
            1 => Self::Mix {
                label,
                inputs: decoder.field()?,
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
                temperature: decoder.field()?,
                humidity: decoder.field()?,
            },
            4 => Self::Foam { label },
            5 => Self::PostCure {
                label,
                temperature: decoder.field()?,
                humidity: decoder.field()?,
            },
            6 => Self::Cut { label },
            8 => Self::Split {
                label,
                input: decoder.field()?,
                output_mass_fractions: decoder.field()?,
            },
            9 => Self::Merge {
                label,
                inputs: decoder.field()?,
                output: decoder.field()?,
            },
            other => {
                return Err(malformed(&format!(
                    "operation byte {other} is not a supported command or branch/merge rule"
                )));
            }
        };
        op.validated().map_err(|r| malformed(&r.reason))
    }
}

impl Canonical for ProcessRoute {
    type Kind = RouteKind;
    const VERSION: u32 = 2;
    fn schema_version(&self) -> u32 {
        if self.inputs.is_some() { 2 } else { 1 }
    }
    fn encode_fields(&self, encoder: &mut Encoder) {
        if let Some(inputs) = &self.inputs {
            encoder.field(inputs);
        }
        encoder.field(&self.ops);
    }
    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Self::with_inputs(decoder.field()?, decoder.field()?).map_err(|r| malformed(&r.reason))
    }
    fn decode_version(version: u32, decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        match version {
            1 => Self::new(decoder.field()?).map_err(|r| malformed(&r.reason)),
            2 => Self::decode_fields(decoder),
            _ => Err(malformed("unsupported process route schema version")),
        }
    }
}
