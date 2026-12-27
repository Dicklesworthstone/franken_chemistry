//! Ordered receiver replacement, exposure changes and transport from the actual film state.

use std::collections::BTreeMap;
use std::process::ExitCode;

use super::bound_pu::design::{self, CliOutcome, missing, string, strings, take};
use super::film_migration as film;
use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::solver::{TimeControl, sum};
use fchem_rung_meso::film_migration::{
    FilmBoundary, FilmEvent, FilmEvolution, FilmHistory, RetainedBoundaryConditions,
    SelectedCoefficient, TransportPhase,
};
use fchem_rung_meso::migration::{ConstantDiffusion, Face};

pub fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    match evaluate(arguments) {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => design::refused(error),
    }
}

fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::SourceUnresolved,
        reason,
        "Supply complete initial film_migration inputs followed by --history and explicit ordered replacement, advance, boundary-change or retained-conditions actions. Use --help for the complete per-species/per-face block grammar.",
    )
}

fn face(value: &str) -> Result<Face> {
    match value {
        "substrate" => Ok(Face::Substrate),
        "top" => Ok(Face::Top),
        _ => Err(invalid("history face must be substrate or top")),
    }
}

fn face_text(value: Face) -> &'static str {
    match value {
        Face::Substrate => "substrate",
        Face::Top => "top",
    }
}

enum Action {
    Replace {
        face: Face,
        fraction: Rational,
        source: String,
    },
    Advance(Rational),
    ChangeBoundary {
        face: Face,
        boundaries: BTreeMap<String, FilmBoundary>,
        source: String,
    },
    ChangeConditions {
        temperature_k: Rational,
        conditions: BTreeMap<String, [RetainedBoundaryConditions; 2]>,
        source: String,
        fixed_geometry_premise: String,
    },
    ChangeTransport {
        temperature_k: Rational,
        transport: BTreeMap<String, TransportPhase>,
        conditions: BTreeMap<String, [RetainedBoundaryConditions; 2]>,
        source: String,
        fixed_geometry_premise: String,
    },
}

fn selected_coefficient(value: &str, source: &str) -> Result<SelectedCoefficient> {
    let value = value.parse()?;
    SelectedCoefficient::new(
        QuantityInput::illustrative(RationalInterval::point(value), source)?,
        value,
        source.to_owned(),
    )
}

fn conditions_block(
    arguments: &[String],
    cursor: &mut usize,
    mut transport: Option<&mut BTreeMap<String, TransportPhase>>,
) -> Result<BTreeMap<String, [RetainedBoundaryConditions; 2]>> {
    let mut pairs = BTreeMap::<String, [Option<RetainedBoundaryConditions>; 2]>::new();
    let end = if transport.is_some() {
        "--end-transport"
    } else {
        "--end-conditions"
    };
    loop {
        let flag = arguments.get(*cursor).ok_or_else(|| {
            invalid(format!(
                "retained conditions block is missing its {end} terminator"
            ))
        })?;
        *cursor += 1;
        if flag == end {
            if pairs.is_empty() {
                return Err(invalid(
                    "--change-conditions requires both faces of every existing species",
                ));
            }
            return pairs
                .into_iter()
                .map(|(id, [substrate, top])| {
                    let substrate = substrate.ok_or_else(|| {
                        invalid(format!("conditions for species {id:?} omit substrate face"))
                    })?;
                    let top = top.ok_or_else(|| {
                        invalid(format!("conditions for species {id:?} omit top face"))
                    })?;
                    Ok((id, [substrate, top]))
                })
                .collect();
        }
        if flag == "--phase-diffusion" {
            let phases = transport.as_deref_mut().ok_or_else(|| invalid(
                "--phase-diffusion requires --change-transport, not an unchanged-D conditions block",
            ))?;
            let values = take(arguments, cursor, 17, flag)?;
            let quantity = |lo: &str, hi: &str, kind: &str, source: &str| {
                let bounds = RationalInterval::new(lo.parse()?, hi.parse()?)?;
                match kind {
                    "illustrative" => QuantityInput::illustrative(bounds, source),
                    "specification" => QuantityInput::specified(bounds, source),
                    "measurement" => QuantityInput::measured(bounds, source),
                    _ => Err(invalid(
                        "transport source kind must be illustrative, specification or measurement",
                    )),
                }
            };
            let spec = DiffusionSpec::new(
                DiffusionKind::FickMutual,
                FluxFrame::Polymer,
                ConcentrationBasis::MassPerCurrentVolume,
                ["T", "c", "state"]
                    .map(|axis| AxisId::new(axis).expect("fixed supported axis"))
                    .to_vec(),
            )
            .map_err(|error| invalid(error.reason))?;
            let diffusion = ConstantDiffusion::new(
                spec,
                quantity(&values[1], &values[2], &values[4], &values[5])?,
                RationalInterval::new(values[6].parse()?, values[7].parse()?)?,
                RationalInterval::new(values[8].parse()?, values[9].parse()?)?,
                values[10].clone(),
                values[11].clone(),
            )?;
            let phase = TransportPhase::new(
                diffusion,
                values[3].parse()?,
                quantity(&values[12], &values[13], &values[14], &values[15])?,
                values[16].clone(),
            )?;
            if phases.insert(values[0].clone(), phase).is_some() {
                return Err(invalid(format!(
                    "transport phase repeats species {:?}",
                    values[0]
                )));
            }
            continue;
        }
        let count = match flag.as_str() {
            "--keep-sealed" | "--keep-sink" => 3,
            "--retain-partition" => 5,
            "--retain-evaporating" => 4,
            _ => {
                return Err(invalid(format!(
                    "conditions block accepts only --keep-sealed, --keep-sink, --retain-partition or --retain-evaporating; found {flag:?}"
                )));
            }
        };
        let values = take(arguments, cursor, count, flag)?;
        let selected_face = face(&values[1])?;
        let condition = match flag.as_str() {
            "--keep-sealed" => RetainedBoundaryConditions::Sealed {
                source: values[2].clone(),
            },
            "--keep-sink" => RetainedBoundaryConditions::PerfectSink {
                source: values[2].clone(),
            },
            "--retain-partition" => RetainedBoundaryConditions::Partition {
                partition: selected_coefficient(&values[2], &values[4])?,
                transfer_m_s: selected_coefficient(&values[3], &values[4])?,
                source: values[4].clone(),
            },
            "--retain-evaporating" => RetainedBoundaryConditions::Evaporating {
                transfer_m_s: selected_coefficient(&values[2], &values[3])?,
                source: values[3].clone(),
            },
            _ => return Err(invalid("unsupported retained-boundary condition")),
        };
        let index = match selected_face {
            Face::Substrate => 0,
            Face::Top => 1,
        };
        let pair = pairs
            .entry(values[0].clone())
            .or_insert_with(|| [None, None]);
        if pair[index].replace(condition).is_some() {
            return Err(invalid(format!(
                "conditions block repeats species {:?} on {} face",
                values[0],
                face_text(selected_face)
            )));
        }
    }
}

fn boundary_block(
    arguments: &[String],
    cursor: &mut usize,
    selected_face: Face,
) -> Result<BTreeMap<String, FilmBoundary>> {
    let mut boundaries = BTreeMap::new();
    loop {
        let flag = arguments.get(*cursor).ok_or_else(|| {
            invalid("--change-boundary block is missing its --end-boundary terminator")
        })?;
        *cursor += 1;
        if flag == "--end-boundary" {
            if boundaries.is_empty() {
                return Err(invalid(
                    "--change-boundary requires one boundary per existing species",
                ));
            }
            return Ok(boundaries);
        }
        let Some((id, inner_face, boundary)) = film::consume_boundary(flag, arguments, cursor)?
        else {
            return Err(invalid(format!(
                "boundary block accepts only --sealed, --sink, --reservoir or --evaporating declarations; found {flag:?}"
            )));
        };
        if inner_face != selected_face {
            return Err(invalid(format!(
                "boundary declaration for {id:?} names {}, but the block changes {}",
                face_text(inner_face),
                face_text(selected_face)
            )));
        }
        if boundaries.insert(id.clone(), boundary).is_some() {
            return Err(invalid(format!("boundary block repeats species {id:?}")));
        }
    }
}

/// Parsed ordered actions carry no separately authored film state or budget.
pub struct HistoryActions(Vec<Action>);

/// Parse the complete action tail before applying any history operation.
pub fn parse_actions(tail: &[String]) -> Result<HistoryActions> {
    design::bounded_arguments(tail)?;
    if tail.is_empty() {
        return Err(missing("at least one explicit --history action"));
    }
    let mut actions = Vec::new();
    let mut cursor = 0;
    while let Some(flag) = tail.get(cursor) {
        // The initial evolution is already the first advance on this ledger.
        FilmHistory::check_next_event(1 + actions.len())?;
        cursor += 1;
        match flag.as_str() {
            "--replace-receiver" => {
                let values = take(tail, &mut cursor, 3, flag)?;
                let face = face(&values[0])?;
                let fraction = values[1].parse()?;
                FilmHistory::check_replacement(fraction, &values[2])?;
                actions.push(Action::Replace {
                    face,
                    fraction,
                    source: values[2].clone(),
                });
            }
            "--advance" => {
                let duration = take(tail, &mut cursor, 1, flag)?[0].parse()?;
                FilmHistory::check_advance(duration)?;
                actions.push(Action::Advance(duration));
            }
            "--change-boundary" => {
                let values = take(tail, &mut cursor, 2, flag)?;
                let selected_face = face(&values[0])?;
                let boundaries = boundary_block(tail, &mut cursor, selected_face)?;
                actions.push(Action::ChangeBoundary {
                    face: selected_face,
                    boundaries,
                    source: values[1].clone(),
                });
            }
            "--change-conditions" => {
                let values = take(tail, &mut cursor, 3, flag)?;
                let conditions = conditions_block(tail, &mut cursor, None)?;
                actions.push(Action::ChangeConditions {
                    temperature_k: values[0].parse()?,
                    conditions,
                    source: values[1].clone(),
                    fixed_geometry_premise: values[2].clone(),
                });
            }
            "--change-transport" => {
                let values = take(tail, &mut cursor, 3, flag)?;
                let mut transport = BTreeMap::new();
                let conditions = conditions_block(tail, &mut cursor, Some(&mut transport))?;
                actions.push(Action::ChangeTransport {
                    temperature_k: values[0].parse()?,
                    transport,
                    conditions,
                    source: values[1].clone(),
                    fixed_geometry_premise: values[2].clone(),
                });
            }
            _ => return Err(invalid(format!("unknown history action {flag:?}"))),
        }
    }
    Ok(HistoryActions(actions))
}

/// Continue from the actual numerical profile and face compartments. The
/// original control and already-consumed work are retained by construction;
/// no caller can substitute a new per-event attempt budget here.
pub fn continue_from_evolution(
    initial: &FilmEvolution,
    actions: HistoryActions,
) -> Result<FilmHistory> {
    let control = initial.control();
    let mut history = FilmHistory::from_evolution(initial)?;
    for action in actions.0 {
        history = match action {
            Action::Replace {
                face,
                fraction,
                source,
            } => history.replace_receiver(face, fraction, source)?,
            Action::Advance(duration) => {
                history.advance_with_cumulative_budget(duration, control)?
            }
            Action::ChangeBoundary {
                face,
                boundaries,
                source,
            } => history.change_boundary(face, boundaries, source)?,
            Action::ChangeConditions {
                temperature_k,
                conditions,
                source,
                fixed_geometry_premise,
            } => history.change_conditions(
                temperature_k,
                conditions,
                source,
                fixed_geometry_premise,
            )?,
            Action::ChangeTransport {
                temperature_k,
                transport,
                conditions,
                source,
                fixed_geometry_premise,
            } => history.change_transport(
                temperature_k,
                transport,
                conditions,
                source,
                fixed_geometry_premise,
            )?,
        };
    }
    Ok(history)
}

/// Preserve the complete initial report together with the continued physical state.
pub fn prepare(arguments: &[String]) -> Result<(FilmHistory, String)> {
    design::bounded_arguments(arguments)?;
    let (initial, control, tail) = film::prepare_history_input(arguments)?;
    let initial_report = film::report(&arguments[..tail.boundary], &initial, &control)?;
    let history = continue_from_evolution(&initial, tail.actions)?;
    Ok((history, initial_report))
}

fn evaluate(arguments: &[String]) -> Result<String> {
    design::bounded_arguments(arguments)?;
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return Ok(help_json());
    }
    let (history, initial) = prepare(arguments)?;
    Ok(report(arguments, &history, &initial))
}

fn rational(value: Rational, unit: &str) -> String {
    format!(
        r#"{{"lo":{},"hi":{},"unit":{}}}"#,
        string(&value.to_string()),
        string(&value.to_string()),
        string(unit)
    )
}

fn numbers(values: &[f64]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(f64::to_string)
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn controls(value: &TimeControl) -> String {
    format!(
        concat!(
            r#"{{"initial_step_s":{},"max_step_s":{},"min_step_s":{},"relative_tolerance":{},"#,
            r#""absolute_tolerance_kg":{},"mass_balance_relative_tolerance":{},"max_attempts":{}}}"#
        ),
        value.initial_step_s(),
        value.max_step_s(),
        value.min_step_s(),
        value.relative_tolerance(),
        value.absolute_tolerance_kg(),
        value.mass_balance_relative_tolerance(),
        value.max_attempts()
    )
}

fn mass_map(values: &BTreeMap<String, f64>) -> String {
    let entries = values
        .iter()
        .map(|(id, amount)| format!("{}:{}", string(id), amount))
        .collect::<Vec<_>>()
        .join(",");
    format!("{{{entries}}}")
}

fn boundary_map(values: &BTreeMap<String, FilmBoundary>) -> String {
    let entries = values
        .iter()
        .map(|(id, boundary)| format!("{}:{}", string(id), film::boundary(boundary)))
        .collect::<Vec<_>>()
        .join(",");
    format!("{{{entries}}}")
}

fn boundary_pair_map(values: &BTreeMap<String, [FilmBoundary; 2]>) -> String {
    let entries = values
        .iter()
        .map(|(id, [substrate, top])| {
            format!(
                r#"{}:{{"substrate":{},"top":{}}}"#,
                string(id),
                film::boundary(substrate),
                film::boundary(top)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("{{{entries}}}")
}

fn transport_json(
    diffusion: &ConstantDiffusion,
    selected: Rational,
    gamma: &QuantityInput,
    source: &str,
) -> String {
    format!(
        r#"{{"diffusion":{},"selected_diffusivity":{},"gamma":{{"lo":{},"hi":{},"input_kind":{},"source":{}}},"selection_source":{}}}"#,
        film::diffusion(diffusion),
        rational(selected, "m^2/s"),
        string(&gamma.bounds().lo().to_string()),
        string(&gamma.bounds().hi().to_string()),
        string(&format!("{:?}", gamma.kind()).to_lowercase()),
        string(gamma.source()),
        string(source),
    )
}

fn transport_map(values: Option<&BTreeMap<String, TransportPhase>>) -> String {
    values.map_or_else(
        || "null".to_owned(),
        |values| {
            let entries = values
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
                .join(",");
            format!("{{{entries}}}")
        },
    )
}

pub fn report(arguments: &[String], history: &FilmHistory, initial: &str) -> String {
    let active = history.active_problem();
    let active_boundaries = active
        .species()
        .iter()
        .map(|species| {
            (
                species.id().to_owned(),
                [
                    species.selection().substrate.clone(),
                    species.selection().top.clone(),
                ],
            )
        })
        .collect();
    let active_conditions = format!(
        r#"{{"temperature":{},"boundaries":{},"transport":{{{}}}}}"#,
        rational(active.geometry().temperature_k(), "K"),
        boundary_pair_map(&active_boundaries),
        active
            .species()
            .iter()
            .map(|species| format!(
                "{}:{}",
                string(species.id()),
                transport_json(
                    species.diffusion(),
                    species.selection().diffusivity_m2_s,
                    &species.selection().gamma,
                    &species.selection().source
                )
            ))
            .collect::<Vec<_>>()
            .join(","),
    );
    let events = history.events().iter().map(|event| match event {
        FilmEvent::Advance(stage) => {
            let rows = stage.species().iter().map(|row| {
                let audit = row.audit();
                format!(concat!(
                    r#"{{"id":{},"initial_cell_masses_kg":{},"final_cell_masses_kg":{},"film_mass_kg":{},"substrate_mass_kg":{},"top_mass_kg":{},"face_net_transfers_kg":{},"#,
                    r#""numerics":{{"elapsed_s":{},"accepted_steps":{},"attempted_steps":{},"rejected_steps":{},"positivity_rejections":{},"bounds_rejections":{},"error_rejections":{},"mass_balance_rejections":{},"#,
                    r#""maximum_accepted_step_s":{},"max_mass_balance_relative_error":{},"max_node_balance_relative_error":{},"accumulated_local_error_estimate_kg":{}}}}}"#),
                    string(row.id()), numbers(row.initial_cell_masses_kg()), numbers(row.final_cell_masses_kg()),
                    sum(row.final_cell_masses_kg().iter().copied()), row.substrate_mass_kg(), row.top_mass_kg(), numbers(&row.face_net_transfers_kg()),
                    audit.elapsed_s(), audit.accepted_steps(), audit.attempted_steps(), audit.rejected_steps(),
                    audit.positivity_rejections(), audit.bounds_rejections(), audit.error_rejections(), audit.mass_balance_rejections(),
                    audit.maximum_accepted_step_s(), audit.max_mass_balance_relative_error(),
                    audit.max_node_balance_relative_error(), audit.accumulated_local_error_estimate_kg())
            }).collect::<Vec<_>>().join(",");
            format!(r#"{{"kind":"advance","start_time":{},"duration":{},"time_control":{},"species":[{}]}}"#,
                rational(stage.start_time_s(), "s"), rational(stage.duration_s(), "s"), controls(stage.control()), rows)
        }
        FilmEvent::ReceiverReplacement(event) => {
            let removed = event.removed_by_species_kg().iter()
                .map(|(id, amount)| format!("{}:{}", string(id), amount)).collect::<Vec<_>>().join(",");
            format!(r#"{{"kind":"receiver-replacement","time":{},"face":{},"fraction":{},"source":{},"removed_by_species_kg":{{{}}}}}"#,
                rational(event.time_s(), "s"), string(face_text(event.face())), rational(event.fraction(), "1"),
                string(event.source()), removed)
        }
        FilmEvent::BoundaryChange(event) => format!(
            r#"{{"kind":"boundary-change","time":{},"face":{},"source":{},"previous_boundaries":{},"boundaries":{},"retired_by_species_kg":{},"introduced_by_species_kg":{}}}"#,
            rational(event.time_s(), "s"), string(face_text(event.face())), string(event.source()),
            boundary_map(event.previous_boundaries()), boundary_map(event.boundaries()),
            mass_map(event.retired_by_species_kg()), mass_map(event.introduced_by_species_kg())
        ),
        FilmEvent::ConditionsChange(event) => format!(
            r#"{{"kind":{},"time":{},"previous_temperature":{},"temperature":{},"source":{},"fixed_geometry_premise":{},"previous_boundaries":{},"boundaries":{},"previous_transport":{},"transport":{},"material_transfer":"none; every actual compartment and receiver mass is retained"}}"#,
            string(if event.transport().is_some() { "transport-change" } else { "conditions-change" }),
            rational(event.time_s(), "s"), rational(event.previous_temperature_k(), "K"), rational(event.temperature_k(), "K"),
            string(event.source()), string(event.fixed_geometry_premise()),
            boundary_pair_map(event.previous_boundaries()), boundary_pair_map(event.boundaries()),
            transport_map(event.previous_transport()), transport_map(event.transport()),
        ),
    }).collect::<Vec<_>>().join(",");
    let mut warnings = Vec::new();
    let rows = history
        .species()
        .iter()
        .map(|row| {
            let grid = row.grid_error();
            if let Some(warning) = film::grid_warning(row.id(), grid) {
                warnings.push(string(&warning));
            }
            format!(
                concat!(
                    r#"{{"id":{},"cell_masses_kg":{},"film_mass_kg":{},"substrate_mass_kg":{},"top_mass_kg":{},"wiped_by_face_kg":{},"wiped_mass_kg":{},"#,
                    r#""retired_by_face_kg":{},"retired_mass_kg":{},"introduced_by_face_kg":{},"introduced_mass_kg":{},"#,
                    r#""initial_accounted_mass_kg":{},"expected_accounted_mass_kg":{},"accounted_mass_kg":{},"face_net_transfers_kg":{},"mass_balance_relative_error":{},"grid_error_estimate":{}}}"#
                ),
                string(row.id()),
                numbers(row.cell_masses_kg()),
                sum(row.cell_masses_kg().iter().copied()),
                row.substrate_mass_kg(),
                row.top_mass_kg(),
                numbers(&row.wiped_by_face_kg()),
                row.wiped_mass_kg(),
                numbers(&row.retired_by_face_kg()),
                row.retired_mass_kg(),
                numbers(&row.introduced_by_face_kg()),
                row.introduced_mass_kg(),
                row.initial_accounted_mass_kg(),
                row.expected_accounted_mass_kg(),
                row.accounted_mass_kg(),
                numbers(&row.face_net_transfers_kg()),
                row.mass_balance_relative_error(),
                film::grid_error_json(grid),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let grid_resolved = history.grid_resolved();
    let grid_warnings = warnings.join(",");
    format!(
        concat!(
            r#"{{"schema":"fchem.film-history.v1","ok":true,"model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[],"#,
            r#""model":{{"replacement":"well-mixed finite receiver fraction replaced by clean same-volume carrier; removed species remain in the wiped ledger","boundary_change":"complete face boundary map changes atomically; old receiver, sink or vapour inventory is retired under its old declaration; explicitly charged new finite receivers add introduced mass","conditions_change":"imposed temperature inside the existing constant-D domain plus explicitly supplied K/h; actual masses, receiver types, roles, volumes, D, gamma, state and geometry are retained; no thermal solve or kinetics inferred","continuation":"actual cell profile and remaining receiver masses continue without resetting the film","mass_accounting":"current compartments plus wiped and retired material equal original inventory plus introduced charge","uncertainty":"selected realization; original supports retained in initial report but not propagated","numerical_error":"local time-step estimates in each advance and 2N Richardson spatial grid-error estimates across the history are not certified temporal or spatial enclosures"}},"#,
            r#""arguments":{},"initial":{},"events":[{}],"result":{{"elapsed":{},"active_conditions":{},"face_order":["substrate","top"],"face_transfer_sign":"positive out of film into the face receiver; negative into film; replacement, retirement and introduced charge are reported separately","grid_resolved":{},"grid_warnings":[{}],"species":[{}],"attempted_steps":{},"max_mass_balance_relative_error":{},"max_node_balance_relative_error":{}}}}}"#
        ),
        strings(arguments.iter().map(String::as_str)),
        initial,
        events,
        rational(history.elapsed_s(), "s"),
        active_conditions,
        grid_resolved,
        grid_warnings,
        rows,
        history.attempted_steps(),
        history.max_mass_balance_relative_error(),
        history.max_node_balance_relative_error()
    )
}

pub fn help_json() -> String {
    let base = film::execute(&["--help".to_owned()]).output;
    format!(r#"{{"schema":"fchem.film-history.help.v1","ok":true,"usage":{},"initial_film_help":{},"notes":{}}}"#,
        strings([
            "film_migration initial arguments, including --time-s and --time-control, then --history",
            "--replace-receiver FACE FRACTION SOURCE",
            "--advance DURATION_S",
            "--change-boundary FACE SOURCE --sealed/--sink/--reservoir/--evaporating ID FACE ... (one per existing species) --end-boundary",
            "--change-conditions TEMPERATURE_K SOURCE FIXED_GEOMETRY_PREMISE ... --end-conditions (both faces of every existing species)",
            "--change-transport TEMPERATURE_K SOURCE FIXED_GEOMETRY_PREMISE ... --end-transport (a new phase and both retained faces for every existing species)",
            "--phase-diffusion ID D_LOW D_HIGH D_SELECTED D_KIND D_SOURCE TMIN TMAX CMIN CMAX STATE CONSTANT_D_PREMISE GAMMA_LOW GAMMA_HIGH GAMMA_KIND GAMMA_SOURCE SELECTION_SOURCE (inside change-transport; D in m^2/s, c in kg/m^3)",
            "--keep-sealed ID FACE SOURCE; --keep-sink ID FACE SOURCE",
            "--retain-partition ID FACE K H_M_PER_S SOURCE; --retain-evaporating ID FACE H_M_PER_S SOURCE",
        ].into_iter()), base, strings([
            "The --history tail must contain at least one explicit action. Actions run in their declared order; each --advance retains the initial controls and shares their maximum attempts across the whole history.",
            "Receiver replacement removes the declared well-mixed fraction and adds clean same-volume carrier, leaving the film cell profile unchanged. The source declaration is mandatory.",
            "Only matching finite partition receivers support replacement; perfect sinks and vapour destinations refuse.",
            "A boundary-change block must contain exactly one complete declaration for every existing species, all on the selected face. Inner grammar is shared with initial_film_help; duplicate IDs, mismatched faces and missing terminators refuse.",
            "A change retires all old endpoint inventory while retaining its old boundary declaration. It may explicitly introduce a newly charged finite receiver; original plus introduced mass closes against current, wiped and retired amounts.",
            "Switching a used sink or vapour collector to a finite receiver cannot reinject already escaped material. The new finite receiver starts from its declared charge; all old collector mass stays retired.",
            "A conditions-change block retains every actual cell and receiver mass without wiping, retirement or new charge. Its per-face condition type must match the existing boundary; roles and finite volumes stay unchanged.",
            "Every conditions block explicitly supplies both faces of every species. K and h are sourced illustrative point declarations; a keep flag still requires its source. Duplicate, omitted or unknown species/faces refuse.",
            "The imposed kelvin value must stay inside every existing constant-D temperature support. D, gamma, physical state and mesh geometry remain fixed under the explicit geometry premise; this action infers no heating trajectory, Arrhenius law or swelling.",
            "A transport-change block replaces D and Gamma with complete new sourced supports and an explicit D selection for every species. The new T/c/state domain must cover the whole retained concentration envelope, including K changes. Current masses, physical state, mesh, receiver type/volume and all ledgers remain unchanged; no D(T) relation is inferred between phases.",
            "Every removed species amount remains in the face-specific wiped ledger and in total mass accounting. Replacement and signed transport transfers are distinct.",
            "Reports retain the full initial finite-film record, ordered event receipts, cumulative time, physical states and numerical diagnostics.",
            "The core caps histories at 128 events, including the initial advance, and 100000 cumulative attempted steps. This command also shares the initial --time-control maximum attempts across every segment; splitting time does not reset either budget.",
            "All outputs are Estimated, unadmitted selected realizations. The original supports are retained; local time-error estimates are not certified discretization enclosures.",
        ].into_iter()))
}
