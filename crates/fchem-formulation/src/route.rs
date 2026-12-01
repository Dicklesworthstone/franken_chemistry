//! Commanded process histories and their independent content identity.
//!
//! A route describes actions. It does not predict cure conversion, cell size,
//! crosslink density, or another achieved material state. Times are relative to
//! each operation; operations execute in the order recorded. Split/merge steps
//! describe stream topology, not an inferred reaction or loss model.

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::codec::{Canonical, Encoder, Id, IdKind};
use fchem_elements::{Rational, Result};

use crate::recipe::{FormulationId, FormulationSpec};
use crate::{ExactSimplex, MAX_SLOTS, invalid, label, nonnegative};

pub const MAX_OPERATIONS: usize = 256;
pub const MAX_PROFILE_KNOTS: usize = 256;
pub const MAX_ROUTE_STREAMS: usize = 256;

/// Interpolation is part of the command and therefore part of route identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interpolation {
    /// Linear between successive knots, including both endpoint commands.
    Linear,
    /// Hold the left knot on each half-open interval; use the final value at end.
    Previous,
}

/// A temperature/humidity command, not a measured exposure history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvironmentKnot {
    pub time_s: Rational,
    pub temperature_k: Rational,
    pub relative_humidity: Rational,
}

/// A bounded, explicitly interpolated command beginning at time zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvironmentProfile {
    interpolation: Interpolation,
    knots: Vec<EnvironmentKnot>,
}

fn positive(value: Rational, name: &str) -> Result<()> {
    if value <= Rational::ZERO {
        return Err(invalid(
            format!("{name} must be strictly positive"),
            "Supply a positive commanded duration, dimension, pressure, speed or absolute temperature in the named unit.",
        ));
    }
    Ok(())
}

impl EnvironmentProfile {
    pub fn new(interpolation: Interpolation, knots: Vec<EnvironmentKnot>) -> Result<Self> {
        if !(2..=MAX_PROFILE_KNOTS).contains(&knots.len()) {
            return Err(invalid(
                format!("an environment profile needs 2..={MAX_PROFILE_KNOTS} knots"),
                "Declare the initial command at zero and at least one later time, within the profile bound.",
            ));
        }
        if knots[0].time_s != Rational::ZERO {
            return Err(invalid(
                "an environment profile must begin at time zero",
                "Declare operation-relative time zero explicitly; absolute or missing start times are not inferred.",
            ));
        }
        let mut previous = None;
        for knot in &knots {
            positive(knot.temperature_k, "temperature in kelvin")?;
            nonnegative(knot.relative_humidity, "relative humidity")?;
            if knot.relative_humidity > Rational::ONE {
                return Err(invalid(
                    "relative humidity exceeds one",
                    "Supply relative humidity as a fraction in [0, 1], not percent.",
                ));
            }
            if previous.is_some_and(|time| knot.time_s <= time) {
                return Err(invalid(
                    "environment profile times are not strictly increasing",
                    "Supply ordered, distinct operation-relative times; the route never sorts or repairs a history.",
                ));
            }
            previous = Some(knot.time_s);
        }
        Ok(Self {
            interpolation,
            knots,
        })
    }

    /// An explicitly constant command over a positive duration.
    pub fn constant(
        duration_s: Rational,
        temperature_k: Rational,
        relative_humidity: Rational,
    ) -> Result<Self> {
        positive(duration_s, "environment duration in seconds")?;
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

impl Canonical for EnvironmentProfile {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.record("environment-profile.v1", |e| {
            e.text(match self.interpolation {
                Interpolation::Linear => "linear",
                Interpolation::Previous => "previous",
            })?;
            e.sequence(|e| {
                for knot in &self.knots {
                    e.record("environment-knot.v1", |e| {
                        e.rational(knot.time_s)?;
                        e.rational(knot.temperature_k)?;
                        e.rational(knot.relative_humidity)
                    })?;
                }
                Ok(())
            })
        })
    }
}

/// Closed action vocabulary: no variant sets an achieved material property.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    Mix {
        stream: String,
        duration_s: Rational,
        speed_rpm: Rational,
    },
    Apply {
        stream: String,
        wet_thickness_um: Rational,
    },
    Cure {
        stream: String,
        environment: EnvironmentProfile,
    },
    Foam {
        stream: String,
        duration_s: Rational,
        pressure_pa: Rational,
    },
    PostCure {
        stream: String,
        environment: EnvironmentProfile,
    },
    Cut {
        stream: String,
        dimensions_mm: [Rational; 3],
    },
    /// Consume one stream and partition its commanded mass exactly.
    Split {
        input: String,
        outputs: BTreeMap<String, Rational>,
    },
    /// Consume distinct streams and create one new stream; no losses assumed.
    Merge {
        inputs: BTreeSet<String>,
        output: String,
    },
}

impl Canonical for Operation {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.record("process-operation.v1", |e| match self {
            Self::Mix {
                stream,
                duration_s,
                speed_rpm,
            } => {
                e.text("mix")?;
                e.text(stream)?;
                e.rational(*duration_s)?;
                e.rational(*speed_rpm)
            }
            Self::Apply {
                stream,
                wet_thickness_um,
            } => {
                e.text("apply")?;
                e.text(stream)?;
                e.rational(*wet_thickness_um)
            }
            Self::Cure {
                stream,
                environment,
            } => {
                e.text("cure")?;
                e.text(stream)?;
                environment.encode(e)
            }
            Self::Foam {
                stream,
                duration_s,
                pressure_pa,
            } => {
                e.text("foam")?;
                e.text(stream)?;
                e.rational(*duration_s)?;
                e.rational(*pressure_pa)
            }
            Self::PostCure {
                stream,
                environment,
            } => {
                e.text("post-cure")?;
                e.text(stream)?;
                environment.encode(e)
            }
            Self::Cut {
                stream,
                dimensions_mm,
            } => {
                e.text("cut")?;
                e.text(stream)?;
                for dimension in dimensions_mm {
                    e.rational(*dimension)?;
                }
                Ok(())
            }
            Self::Split { input, outputs } => {
                e.text("split")?;
                e.text(input)?;
                e.sequence(|e| {
                    for (name, fraction) in outputs {
                        e.record("split-output.v1", |e| {
                            e.text(name)?;
                            e.rational(*fraction)
                        })?;
                    }
                    Ok(())
                })
            }
            Self::Merge { inputs, output } => {
                e.text("merge")?;
                e.sequence(|e| {
                    for input in inputs {
                        e.text(input)?;
                    }
                    Ok(())
                })?;
                e.text(output)
            }
        })
    }
}

/// Domain marker for process-route records, separate from formulation identity.
#[derive(Debug)]
pub enum ProcessRouteKind {}
impl IdKind for ProcessRouteKind {
    const KIND: &'static str = "route";
}
pub type ProcessRouteId = Id<ProcessRouteKind>;

/// Whole feed and a package literally named `feed` are different commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputBinding {
    WholeFeed,
    Packages,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessRoute {
    input_binding: InputBinding,
    initial_streams: BTreeSet<String>,
    ops: Vec<Operation>,
    final_streams: BTreeSet<String>,
}

fn require_stream(active: &BTreeSet<String>, stream: &str) -> Result<()> {
    label(stream, "stream")?;
    if !active.contains(stream) {
        return Err(invalid(
            format!("process stream {stream:?} does not exist at this operation"),
            "Declare the stream as an input or create it in an earlier split/merge; consumed streams cannot be reused.",
        ));
    }
    Ok(())
}

fn fresh_stream(seen: &BTreeSet<String>, stream: &str) -> Result<()> {
    label(stream, "new stream")?;
    if seen.contains(stream) {
        return Err(invalid(
            format!("process stream name {stream:?} was already used"),
            "Give each produced stream a fresh name, including after a stream has been consumed.",
        ));
    }
    Ok(())
}

impl ProcessRoute {
    /// Construct an ordered route with explicitly named package streams.
    ///
    /// Candidate construction requires exactly the declared recipe packages,
    /// including explicitly zero-only packages. Use `on_feed` to command the
    /// combined whole feed instead. This validates a command graph, not process
    /// feasibility or delivery of all inputs to one final product.
    pub fn new(initial_streams: BTreeSet<String>, ops: Vec<Operation>) -> Result<Self> {
        Self::build(InputBinding::Packages, initial_streams, ops)
    }

    fn build(
        input_binding: InputBinding,
        initial_streams: BTreeSet<String>,
        ops: Vec<Operation>,
    ) -> Result<Self> {
        if initial_streams.is_empty() || initial_streams.len() > MAX_SLOTS {
            return Err(invalid(
                format!("a route needs 1..={MAX_SLOTS} initial streams"),
                "Declare feed, or the recipe's package names, as the route inputs.",
            ));
        }
        if ops.is_empty() || ops.len() > MAX_OPERATIONS {
            return Err(invalid(
                format!("a route needs 1..={MAX_OPERATIONS} operations"),
                "Supply a nonempty bounded ordered process; an absent route is not an empty manufacturing command.",
            ));
        }
        for stream in &initial_streams {
            label(stream, "initial stream")?;
        }
        let mut active = initial_streams.clone();
        let mut seen = initial_streams.clone();
        for operation in &ops {
            match operation {
                Operation::Mix {
                    stream,
                    duration_s,
                    speed_rpm,
                } => {
                    require_stream(&active, stream)?;
                    positive(*duration_s, "mix duration in seconds")?;
                    positive(*speed_rpm, "mix speed in revolutions per minute")?;
                }
                Operation::Apply {
                    stream,
                    wet_thickness_um,
                } => {
                    require_stream(&active, stream)?;
                    positive(*wet_thickness_um, "wet thickness in micrometres")?;
                }
                Operation::Cure { stream, .. } | Operation::PostCure { stream, .. } => {
                    require_stream(&active, stream)?;
                }
                Operation::Foam {
                    stream,
                    duration_s,
                    pressure_pa,
                } => {
                    require_stream(&active, stream)?;
                    positive(*duration_s, "foam duration in seconds")?;
                    positive(*pressure_pa, "absolute pressure in pascals")?;
                }
                Operation::Cut {
                    stream,
                    dimensions_mm,
                } => {
                    require_stream(&active, stream)?;
                    for dimension in dimensions_mm {
                        positive(*dimension, "cut dimension in millimetres")?;
                    }
                }
                Operation::Split { input, outputs } => {
                    require_stream(&active, input)?;
                    if outputs.len() < 2 {
                        return Err(invalid(
                            "a split needs at least two outputs",
                            "Declare two or more named mass fractions summing exactly to one.",
                        ));
                    }
                    ExactSimplex::new(outputs.clone())?;
                    for (output, fraction) in outputs {
                        fresh_stream(&seen, output)?;
                        positive(*fraction, "split fraction")?;
                    }
                    active.remove(input);
                    for output in outputs.keys() {
                        active.insert(output.clone());
                        seen.insert(output.clone());
                    }
                }
                Operation::Merge { inputs, output } => {
                    if !(2..=MAX_SLOTS).contains(&inputs.len()) {
                        return Err(invalid(
                            "a merge needs two or more distinct bounded inputs",
                            "List each active input stream exactly once.",
                        ));
                    }
                    for input in inputs {
                        require_stream(&active, input)?;
                    }
                    fresh_stream(&seen, output)?;
                    for input in inputs {
                        active.remove(input);
                    }
                    active.insert(output.clone());
                    seen.insert(output.clone());
                }
            }
            if seen.len() > MAX_ROUTE_STREAMS {
                return Err(invalid(
                    format!("route exceeds {MAX_ROUTE_STREAMS} distinct streams"),
                    "Supply a bounded process graph; split and merge history is retained, never truncated.",
                ));
            }
        }
        Ok(Self {
            input_binding,
            initial_streams,
            ops,
            final_streams: active,
        })
    }

    pub fn on_feed(ops: Vec<Operation>) -> Result<Self> {
        Self::build(
            InputBinding::WholeFeed,
            BTreeSet::from(["feed".into()]),
            ops,
        )
    }
    pub fn input_binding(&self) -> InputBinding {
        self.input_binding
    }
    pub fn initial_streams(&self) -> &BTreeSet<String> {
        &self.initial_streams
    }
    /// Locate the single foaming operation that receives every positive-mass
    /// input. A later split describes another article; this method identifies
    /// the pre-split batch at the modeled step. Each validated split has
    /// strictly positive output shares, so mass presence alone is sufficient.
    pub fn whole_batch_foam_step(&self, recipe: &FormulationSpec) -> Result<(usize, &str)> {
        CandidateDesign::new(recipe, self)?;
        let mut events = self
            .operations()
            .iter()
            .enumerate()
            .filter_map(|(index, op)| {
                if let Operation::Foam { stream, .. } = op {
                    Some((index, stream.as_str()))
                } else {
                    None
                }
            });
        let Some((index, stream)) = events.next() else {
            return Err(invalid(
                "the route has no foaming operation",
                "Supply a route with one foaming step for the modeled batch.",
            ));
        };
        if events.next().is_some() {
            return Err(invalid(
                "the route contains multiple foaming operations",
                "A whole-batch balance requires a single foaming step; model staged reactions separately.",
            ));
        }
        let mut occupied: BTreeSet<&str> = match self.input_binding() {
            InputBinding::WholeFeed => self.initial_streams().iter().map(String::as_str).collect(),
            InputBinding::Packages => recipe
                .slots()
                .iter()
                .filter(|(name, _)| !recipe.amounts()[*name].is_zero())
                .map(|(_, slot)| slot.package())
                .collect(),
        };
        for op in &self.operations()[..index] {
            match op {
                Operation::Split { input, outputs } if occupied.remove(input.as_str()) => {
                    occupied.extend(outputs.keys().map(String::as_str));
                }
                Operation::Merge { inputs, output } => {
                    let mut carries_mass = false;
                    for input in inputs {
                        carries_mass |= occupied.remove(input.as_str());
                    }
                    if carries_mass {
                        occupied.insert(output);
                    }
                }
                _ => {}
            }
        }
        if occupied.len() != 1 || !occupied.contains(stream) {
            return Err(invalid(
                "the selected foaming operation does not receive the whole positive-mass batch",
                "Merge the batch before foaming or bind a separate recipe to the actual foamed stream.",
            ));
        }
        Ok((index, stream))
    }

    pub fn operations(&self) -> &[Operation] {
        &self.ops
    }
    pub fn final_streams(&self) -> &BTreeSet<String> {
        &self.final_streams
    }
    pub fn id(&self) -> Result<ProcessRouteId> {
        Id::of(self)
    }
}

impl Canonical for ProcessRoute {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.record("process-route.v1", |e| {
            e.text(match self.input_binding {
                InputBinding::WholeFeed => "whole-feed",
                InputBinding::Packages => "packages",
            })?;
            e.sequence(|e| {
                for input in &self.initial_streams {
                    e.text(input)?;
                }
                Ok(())
            })?;
            e.sequence(|e| {
                for operation in &self.ops {
                    operation.encode(e)?;
                }
                Ok(())
            })
        })
    }
}

#[derive(Debug)]
pub enum CandidateKind {}
impl IdKind for CandidateKind {
    const KIND: &'static str = "candidate";
}
pub type CandidateId = Id<CandidateKind>;

/// Reserved identity type only. Architecture construction is not an M0 feature.
#[derive(Debug)]
pub enum MaterialArchitectureKind {}
impl IdKind for MaterialArchitectureKind {
    const KIND: &'static str = "architecture";
}
pub type MaterialArchitectureId = Id<MaterialArchitectureKind>;

/// A commanded recipe paired with its route. `None` means one uniform layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidateDesign {
    formulation: FormulationId,
    route: ProcessRouteId,
}

impl CandidateDesign {
    pub fn new(formulation: &FormulationSpec, route: &ProcessRoute) -> Result<Self> {
        let packages: BTreeSet<String> = formulation
            .slots()
            .values()
            .map(|slot| slot.package().to_owned())
            .collect();
        if route.input_binding() == InputBinding::Packages && route.initial_streams() != &packages {
            return Err(invalid(
                "route inputs do not match the recipe's feed or complete package set",
                "Use an explicit whole-feed route or name every declared recipe package exactly, including zero-only packages; undeclared or omitted inputs are not inferred.",
            ));
        }
        Ok(Self {
            formulation: formulation.id()?,
            route: route.id()?,
        })
    }
    pub fn formulation(&self) -> FormulationId {
        self.formulation
    }
    pub fn route(&self) -> ProcessRouteId {
        self.route
    }
    pub const fn architecture(&self) -> Option<MaterialArchitectureId> {
        None
    }
    pub fn id(&self) -> Result<CandidateId> {
        Id::of(self)
    }
}

impl Canonical for CandidateDesign {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.record("candidate-design.v1", |e| {
            e.value(&self.formulation)?;
            e.value(&self.route)?;
            e.boolean(false)
        })
    }
}
