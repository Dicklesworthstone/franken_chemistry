//! Bounded annex declaration adapter. Full process declarations use the core
//! stream-bound route codec; historically representable routes retain v1 IDs.

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::{Rational, Refusal, RefusalCode, Result};
use fchem_formulation::recipe::FormulationSpec;
use fchem_formulation::route::{
    EnvironmentKnot, EnvironmentProfile, FilmState, Interpolation, MAX_OPS, Operation,
    ProcessRoute, RouteInputs, Segment, StreamAction, TRANSCRIPT_DOMAIN, Trajectory,
    declaration_transcript_hash,
};

use crate::digits;
use crate::tg::give_in_kelvin;

use super::{count, formulation_error, invalid, missing, q, rational_map, string, strings, take};

pub const MAX_OPERATIONS: usize = 256;
const MAX_PROFILE_KNOTS: usize = 256;
const MAX_STREAMS: usize = 256;

#[derive(Default)]
pub struct Builder {
    whole_feed: bool,
    packages: BTreeSet<String>,
    commands: Vec<(String, Vec<String>)>,
    operations: Vec<Declaration>,
}

struct Declaration {
    topology: Topology,
    foam: bool,
    json: String,
    current: Option<Operation>,
    bound: Operation,
}

enum Topology {
    Stream(String),
    Split {
        input: String,
        outputs: BTreeMap<String, Rational>,
    },
    Merge {
        inputs: BTreeSet<String>,
        output: String,
    },
}

/// All declared route fields, with a core route only where representation is exact.
pub struct DeclaredRoute {
    whole_feed: bool,
    initial: BTreeSet<String>,
    final_streams: BTreeSet<String>,
    commands: Vec<(String, Vec<String>)>,
    operations: Vec<Declaration>,
    current: Option<ProcessRoute>,
    unavailable: String,
}

fn positive(text: &str, name: &str) -> Result<Rational> {
    let value = q(text)?;
    if value <= Rational::ZERO {
        return Err(invalid(format!("{name} must be strictly positive")));
    }
    Ok(value)
}

/// The temperature of a process step. One below 150 K is most often in °C.
fn warm(step: &str, value: Rational) -> Result<Rational> {
    if value < Rational::integer(150) {
        return Err(Refusal::new(
            RefusalCode::CompositionUnclosed,
            format!(
                "the step {step} is at {} K, where nothing dries or cures",
                digits(value)
            ),
            give_in_kelvin("temperature of the step", value),
        ));
    }
    Ok(value)
}

/// The same for every step of a recipe file. Its grammar holds one constant temperature in each.
pub fn warm_steps(route: &ProcessRoute) -> Result<()> {
    for step in route.ops() {
        if let Operation::Cure { temperature, .. } | Operation::PostCure { temperature, .. } = step
        {
            for part in temperature.segments() {
                warm(step.label(), part.start)?;
                warm(step.label(), part.end)?;
            }
        }
    }
    Ok(())
}

fn label(value: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > 128 {
        return Err(invalid(
            "stream names must be nonblank and at most 128 bytes",
        ));
    }
    Ok(())
}

fn humidity(text: &str) -> Result<Rational> {
    let value = q(text)?;
    if value < Rational::ZERO || value > Rational::ONE {
        return Err(invalid("relative humidity must be a fraction in [0, 1]"));
    }
    Ok(value)
}

fn schedule(post: bool, temperature: Trajectory, humidity: Trajectory) -> Operation {
    if post {
        Operation::PostCure {
            label: "post-cure".into(),
            temperature,
            humidity: Some(humidity),
        }
    } else {
        Operation::Cure {
            label: "cure".into(),
            temperature,
            humidity: Some(humidity),
        }
    }
}

fn profile_json(mode: &str, knots: &[(Rational, Rational, Rational)]) -> String {
    let rows = knots.iter().map(|(time, temperature, rh)| format!(
        r#"{{"time_s":"{time}","temperature_k":"{temperature}","relative_humidity":"{rh}"}}"#
    )).collect::<Vec<_>>().join(",");
    format!(
        r#"{{"interpolation":{},"duration_s":"{}","knots":[{rows}]}}"#,
        string(mode),
        knots[knots.len() - 1].0
    )
}

impl Builder {
    pub fn parse_flag(
        &mut self,
        arguments: &[String],
        cursor: &mut usize,
        flag: &str,
    ) -> Result<bool> {
        let start = *cursor;
        let declaration = match flag {
            "--whole-feed" => {
                if self.whole_feed || !self.packages.is_empty() {
                    return Err(invalid(
                        "--whole-feed must occur once and cannot be combined with --package",
                    ));
                }
                self.whole_feed = true;
                None
            }
            "--package" => {
                if self.whole_feed {
                    return Err(invalid("--package cannot be combined with --whole-feed"));
                }
                let value = &take(arguments, cursor, 1, flag)?[0];
                label(value)?;
                if !self.packages.insert(value.clone()) {
                    return Err(invalid("duplicate route package"));
                }
                if self.packages.len() > 64 {
                    return Err(invalid("more than 64 route packages"));
                }
                None
            }
            "--mix" | "--foam" => {
                let v = take(arguments, cursor, 3, flag)?;
                let duration = positive(&v[1], "duration in seconds")?;
                let value = positive(
                    &v[2],
                    if flag == "--mix" {
                        "mix speed in rpm"
                    } else {
                        "absolute pressure in pascals"
                    },
                )?;
                let foam = flag == "--foam";
                let kind = if foam { "foam" } else { "mix" };
                let field = if foam { "pressure_pa" } else { "speed_rpm" };
                Some(Declaration {
                    topology: Topology::Stream(v[0].clone()),
                    foam,
                    current: None,
                    bound: Operation::OnStream {
                        stream: v[0].clone(),
                        action: if foam {
                            StreamAction::Foam {
                                label: kind.into(),
                                duration_s: duration,
                                pressure_pa: value,
                            }
                        } else {
                            StreamAction::Mix {
                                label: kind.into(),
                                duration_s: duration,
                                speed_rpm: value,
                            }
                        },
                    },
                    json: format!(
                        r#"{{"kind":"{kind}","stream":{},"duration_s":"{duration}","{field}":"{value}"}}"#,
                        string(&v[0])
                    ),
                })
            }
            "--apply" => {
                let v = take(arguments, cursor, 2, flag)?;
                let thickness = positive(&v[1], "wet thickness in micrometres")?;
                Some(Declaration {
                    topology: Topology::Stream(v[0].clone()),
                    foam: false,
                    current: Some(Operation::Apply {
                        label: "apply".into(),
                        thickness_um: thickness,
                        film: FilmState::Wet,
                    }),
                    bound: Operation::OnStream {
                        stream: v[0].clone(),
                        action: StreamAction::Apply {
                            label: "apply".into(),
                            thickness_um: thickness,
                            film: FilmState::Wet,
                        },
                    },
                    json: format!(
                        r#"{{"kind":"apply","stream":{},"wet_thickness_um":"{thickness}"}}"#,
                        string(&v[0])
                    ),
                })
            }
            "--cut" => {
                let v = take(arguments, cursor, 4, flag)?;
                let dimensions = v[1..]
                    .iter()
                    .map(|text| positive(text, "cut dimension in millimetres"))
                    .collect::<Result<Vec<_>>>()?;
                Some(Declaration {
                    topology: Topology::Stream(v[0].clone()),
                    foam: false,
                    current: None,
                    bound: Operation::OnStream {
                        stream: v[0].clone(),
                        action: StreamAction::Cut {
                            label: "cut".into(),
                            dimensions_mm: [dimensions[0], dimensions[1], dimensions[2]],
                        },
                    },
                    json: format!(
                        r#"{{"kind":"cut","stream":{},"dimensions_mm":{}}}"#,
                        string(&v[0]),
                        strings(
                            dimensions
                                .iter()
                                .map(ToString::to_string)
                                .collect::<Vec<_>>()
                                .iter()
                                .map(String::as_str)
                        )
                    ),
                })
            }
            "--cure" | "--post-cure" => {
                let v = take(arguments, cursor, 4, flag)?;
                let duration = positive(&v[1], "environment duration in seconds")?;
                let temperature = warm(&flag[2..], q(&v[2])?)?;
                let rh = humidity(&v[3])?;
                let post = flag == "--post-cure";
                let current = schedule(
                    post,
                    Trajectory::hold(duration, temperature).map_err(formulation_error)?,
                    Trajectory::hold(duration, rh).map_err(formulation_error)?,
                );
                let kind = if post { "post-cure" } else { "cure" };
                let profile = EnvironmentProfile::hold(duration, temperature, rh)
                    .map_err(formulation_error)?;
                let environment = profile_json(
                    "previous",
                    &[
                        (Rational::ZERO, temperature, rh),
                        (duration, temperature, rh),
                    ],
                );
                Some(Declaration {
                    topology: Topology::Stream(v[0].clone()),
                    foam: false,
                    current: Some(current),
                    bound: Operation::OnStream {
                        stream: v[0].clone(),
                        action: if post {
                            StreamAction::PostCure {
                                label: kind.into(),
                                environment: profile,
                            }
                        } else {
                            StreamAction::Cure {
                                label: kind.into(),
                                environment: profile,
                            }
                        },
                    },
                    json: format!(
                        r#"{{"kind":"{kind}","stream":{},"environment":{environment}}}"#,
                        string(&v[0])
                    ),
                })
            }
            "--cure-profile" | "--post-cure-profile" => {
                let v = take(arguments, cursor, 3, flag)?;
                let mode = v[1].as_str();
                if !matches!(mode, "linear" | "previous") {
                    return Err(invalid("profile interpolation must be linear or previous"));
                }
                let n = count(&v[2], MAX_PROFILE_KNOTS, flag)?;
                let points = take(arguments, cursor, n * 3, flag)?;
                let mut knots = Vec::with_capacity(n);
                for row in points.as_chunks::<3>().0 {
                    let time = q(&row[0])?;
                    if knots.is_empty() && time != Rational::ZERO {
                        return Err(invalid("an environment profile must begin at time zero"));
                    }
                    if knots
                        .last()
                        .is_some_and(|previous: &(Rational, Rational, Rational)| time <= previous.0)
                    {
                        return Err(invalid(
                            "environment profile times must be strictly increasing",
                        ));
                    }
                    knots.push((time, warm(&flag[2..], q(&row[1])?)?, humidity(&row[2])?));
                }
                let post = flag == "--post-cure-profile";
                let current = if mode == "linear" && n - 1 <= MAX_OPS {
                    let mut temperatures = Vec::with_capacity(n - 1);
                    let mut humidities = Vec::with_capacity(n - 1);
                    for pair in knots.windows(2) {
                        let duration_s = pair[1].0.checked_sub(pair[0].0)?;
                        temperatures.push(Segment {
                            duration_s,
                            start: pair[0].1,
                            end: pair[1].1,
                        });
                        humidities.push(Segment {
                            duration_s,
                            start: pair[0].2,
                            end: pair[1].2,
                        });
                    }
                    Some(schedule(
                        post,
                        Trajectory::new(temperatures).map_err(formulation_error)?,
                        Trajectory::new(humidities).map_err(formulation_error)?,
                    ))
                } else {
                    None
                };
                let kind = if post { "post-cure" } else { "cure" };
                let profile = EnvironmentProfile::new(
                    if mode == "linear" {
                        Interpolation::Linear
                    } else {
                        Interpolation::Previous
                    },
                    knots
                        .iter()
                        .map(
                            |&(time_s, temperature_k, relative_humidity)| EnvironmentKnot {
                                time_s,
                                temperature_k,
                                relative_humidity,
                            },
                        )
                        .collect(),
                )
                .map_err(formulation_error)?;
                Some(Declaration {
                    topology: Topology::Stream(v[0].clone()),
                    foam: false,
                    current,
                    bound: Operation::OnStream {
                        stream: v[0].clone(),
                        action: if post {
                            StreamAction::PostCure {
                                label: kind.into(),
                                environment: profile,
                            }
                        } else {
                            StreamAction::Cure {
                                label: kind.into(),
                                environment: profile,
                            }
                        },
                    },
                    json: format!(
                        r#"{{"kind":"{kind}","stream":{},"environment":{}}}"#,
                        string(&v[0]),
                        profile_json(mode, &knots)
                    ),
                })
            }
            "--split" => {
                let v = take(arguments, cursor, 2, flag)?;
                let n = count(&v[1], 64, flag)?;
                let rows = take(arguments, cursor, n * 2, flag)?;
                let mut outputs = BTreeMap::new();
                let mut total = Rational::ZERO;
                for pair in rows.as_chunks::<2>().0 {
                    let fraction = positive(&pair[1], "split fraction")?;
                    total = total.checked_add(fraction)?;
                    if outputs.insert(pair[0].clone(), fraction).is_some() {
                        return Err(invalid("duplicate split output"));
                    }
                }
                if total != Rational::ONE {
                    return Err(invalid("split fractions must sum exactly to one"));
                }
                let json = format!(
                    r#"{{"kind":"split","input":{},"output_mass_fractions":{}}}"#,
                    string(&v[0]),
                    rational_map(&outputs)
                );
                Some(Declaration {
                    bound: Operation::Split {
                        label: "split".into(),
                        input: v[0].clone(),
                        output_mass_fractions: outputs.clone(),
                    },
                    topology: Topology::Split {
                        input: v[0].clone(),
                        outputs,
                    },
                    foam: false,
                    current: None,
                    json,
                })
            }
            "--merge" => {
                let v = take(arguments, cursor, 2, flag)?;
                let n = count(&v[1], 64, flag)?;
                let inputs: BTreeSet<_> =
                    take(arguments, cursor, n, flag)?.iter().cloned().collect();
                if inputs.len() != n {
                    return Err(invalid("a merge lists an input more than once"));
                }
                let json = format!(
                    r#"{{"kind":"merge","inputs":{},"output":{}}}"#,
                    strings(inputs.iter().map(String::as_str)),
                    string(&v[0])
                );
                Some(Declaration {
                    bound: Operation::Merge {
                        label: "merge".into(),
                        inputs: inputs.iter().cloned().collect(),
                        output: v[0].clone(),
                    },
                    topology: Topology::Merge {
                        inputs,
                        output: v[0].clone(),
                    },
                    foam: false,
                    current: None,
                    json,
                })
            }
            _ => return Ok(false),
        };
        self.commands
            .push((flag.to_owned(), arguments[start..*cursor].to_vec()));
        if let Some(declaration) = declaration {
            self.operations.push(declaration);
        }
        if self.operations.len() > MAX_OPERATIONS {
            return Err(invalid("more than 256 route operations"));
        }
        Ok(true)
    }

    pub fn finish(self, recipe: &FormulationSpec) -> Result<DeclaredRoute> {
        if self.operations.is_empty() {
            return Err(missing("at least one route operation"));
        }
        if !self.whole_feed && self.packages.is_empty() {
            return Err(missing("--whole-feed or --package NAME"));
        }
        let initial = if self.whole_feed {
            BTreeSet::from(["feed".to_owned()])
        } else {
            self.packages
        };
        validate_binding(self.whole_feed, &initial, recipe)?;
        let mut active = initial.clone();
        let mut seen = initial.clone();
        for declaration in &self.operations {
            match &declaration.topology {
                Topology::Stream(stream) => require_stream(&active, stream)?,
                Topology::Split { input, outputs } => {
                    require_stream(&active, input)?;
                    for output in outputs.keys() {
                        fresh_stream(&seen, output)?;
                    }
                    active.remove(input);
                    active.extend(outputs.keys().cloned());
                    seen.extend(outputs.keys().cloned());
                }
                Topology::Merge { inputs, output } => {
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
            if seen.len() > MAX_STREAMS {
                return Err(invalid("route exceeds 256 distinct streams"));
            }
        }
        let legacy = self.whole_feed
            && self.operations.len() <= MAX_OPS
            && self.operations.iter().all(|op| op.current.is_some());
        let current = if legacy {
            let ops = self
                .operations
                .iter()
                .filter_map(|op| op.current.clone())
                .collect();
            Some(ProcessRoute::new(ops).map_err(formulation_error)?)
        } else {
            let inputs = if self.whole_feed {
                RouteInputs::WholeFeed {
                    stream: "feed".into(),
                }
            } else {
                RouteInputs::Packages {
                    streams: initial
                        .iter()
                        .map(|name| (name.clone(), name.clone()))
                        .collect(),
                }
            };
            let core = ProcessRoute::with_inputs(
                inputs,
                self.operations.iter().map(|op| op.bound.clone()).collect(),
            )
            .map_err(formulation_error)?;
            core.validate_recipe_binding(recipe)
                .map_err(formulation_error)?;
            Some(core)
        };
        Ok(DeclaredRoute {
            whole_feed: self.whole_feed,
            initial,
            final_streams: active,
            commands: self.commands,
            operations: self.operations,
            current,
            unavailable: String::new(),
        })
    }
}

fn require_stream(active: &BTreeSet<String>, stream: &str) -> Result<()> {
    label(stream)?;
    if !active.contains(stream) {
        return Err(invalid(format!(
            "process stream {stream:?} does not exist at this operation"
        )));
    }
    Ok(())
}

fn fresh_stream(seen: &BTreeSet<String>, stream: &str) -> Result<()> {
    label(stream)?;
    if seen.contains(stream) {
        return Err(invalid(format!(
            "process stream name {stream:?} was already used"
        )));
    }
    Ok(())
}

fn validate_binding(
    whole_feed: bool,
    initial: &BTreeSet<String>,
    recipe: &FormulationSpec,
) -> Result<()> {
    if !whole_feed {
        let packages: BTreeSet<_> = recipe
            .slots()
            .values()
            .filter_map(|slot| slot.package().map(str::to_owned))
            .collect();
        if recipe.slots().values().any(|slot| slot.package().is_none()) || initial != &packages {
            return Err(invalid(
                "route inputs do not match the complete recipe package set, including zero-only packages",
            ));
        }
    }
    Ok(())
}

impl DeclaredRoute {
    pub fn current_route(&self) -> Option<&ProcessRoute> {
        self.current.as_ref()
    }
    pub fn unavailable_reason(&self) -> &str {
        &self.unavailable
    }

    /// Hashes the declaration tokens, including unsupported fields. This is not
    /// a ProcessRouteId or evidence that a commanded state was achieved.
    pub fn transcript_hash(&self) -> String {
        declaration_transcript_hash(&self.commands)
    }

    pub fn json(&self) -> String {
        let id = self
            .current
            .as_ref()
            .map_or_else(|| "null".to_owned(), |route| string(&route.id().display()));
        let reason = if self.current.is_some() {
            "null".to_owned()
        } else {
            string(&self.unavailable)
        };
        let operations = self
            .operations
            .iter()
            .map(|op| op.json.as_str())
            .collect::<Vec<_>>()
            .join(",");
        let commands = self
            .commands
            .iter()
            .map(|(flag, args)| {
                format!(
                    r#"{{"flag":{},"arguments":{}}}"#,
                    string(flag),
                    strings(args.iter().map(String::as_str))
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            r#"{{"id":{id},"unavailable_reason":{reason},"input_binding":{},"initial_streams":{},"operations":[{operations}],"final_streams":{},"declaration_transcript":{{"schema":"fchem.annex-route-transcript.v1","authority":"unverified declaration","hash_domain":{},"blake3":"{}","commands":[{commands}]}}}}"#,
            string(if self.whole_feed {
                "whole-feed"
            } else {
                "packages"
            }),
            strings(self.initial.iter().map(String::as_str)),
            strings(self.final_streams.iter().map(String::as_str)),
            string(TRANSCRIPT_DOMAIN),
            self.transcript_hash()
        )
    }

    pub fn whole_batch_foam_step(&self, recipe: &FormulationSpec) -> Result<(usize, &str)> {
        validate_binding(self.whole_feed, &self.initial, recipe)?;
        let mut events = self.operations.iter().enumerate().filter(|(_, op)| op.foam);
        let Some((index, foam)) = events.next() else {
            return Err(missing("one foaming operation for the modeled batch"));
        };
        if events.next().is_some() {
            return Err(invalid(
                "a whole-batch balance requires a single foaming step",
            ));
        }
        let Topology::Stream(stream) = &foam.topology else {
            unreachable!("only a stream operation can be a foam declaration")
        };
        let mut occupied = if self.whole_feed {
            self.initial.clone()
        } else {
            recipe
                .slots()
                .iter()
                .filter(|(name, _)| recipe.amounts()[*name] > Rational::ZERO)
                .filter_map(|(_, slot)| slot.package().map(str::to_owned))
                .collect()
        };
        for operation in &self.operations[..index] {
            match &operation.topology {
                Topology::Split { input, outputs } if occupied.remove(input) => {
                    occupied.extend(outputs.keys().cloned());
                }
                Topology::Merge { inputs, output } => {
                    let mut carries_mass = false;
                    for input in inputs {
                        carries_mass |= occupied.remove(input);
                    }
                    if carries_mass {
                        occupied.insert(output.clone());
                    }
                }
                _ => {}
            }
        }
        if occupied.len() != 1 || !occupied.contains(stream) {
            return Err(invalid(
                "the selected foaming operation does not receive the whole positive-mass batch; merge it before foaming or bind a separate recipe",
            ));
        }
        Ok((index, stream))
    }
}
