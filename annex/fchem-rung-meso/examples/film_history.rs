#![forbid(unsafe_code)]

//! Ordered receiver replacement, exposure changes and transport from the actual film state.

#[allow(dead_code)]
#[path = "../../support/formulation/design.rs"]
mod design;
#[allow(dead_code)]
#[path = "film_migration.rs"]
mod film;

use std::collections::BTreeMap;
use std::process::ExitCode;

use design::{CliOutcome, missing, string, strings, take};
use fchem_elements::{Rational, Refusal, RefusalCode, Result};
use fchem_rung_meso::film_migration::solver::TimeControl;
use fchem_rung_meso::film_migration::{FilmBoundary, FilmEvent, FilmHistory};
use fchem_rung_meso::migration::Face;

fn main() -> ExitCode {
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
        "Supply complete initial film_migration inputs followed by --history and explicit ordered --replace-receiver FACE FRACTION SOURCE, --advance DURATION, or --change-boundary FACE SOURCE with one boundary per species and --end-boundary.",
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

/// Preserve the complete initial report together with the continued physical state.
pub fn prepare(arguments: &[String]) -> Result<(FilmHistory, String)> {
    design::bounded_arguments(arguments)?;
    let boundary = arguments
        .iter()
        .position(|value| value == "--history")
        .ok_or_else(|| missing("--history with ordered actions"))?;
    let (base, tail) = arguments.split_at(boundary);
    let tail = &tail[1..];
    if tail.is_empty() {
        return Err(missing("at least one explicit --history action"));
    }
    let mut actions = Vec::new();
    let mut cursor = 0;
    while let Some(flag) = tail.get(cursor) {
        cursor += 1;
        match flag.as_str() {
            "--replace-receiver" => {
                let values = take(tail, &mut cursor, 3, flag)?;
                actions.push(Action::Replace {
                    face: face(&values[0])?,
                    fraction: values[1].parse()?,
                    source: values[2].clone(),
                });
            }
            "--advance" => {
                actions.push(Action::Advance(
                    take(tail, &mut cursor, 1, flag)?[0].parse()?,
                ));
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
            _ => return Err(invalid(format!("unknown history action {flag:?}"))),
        }
    }
    let (initial, control) = film::prepare(base)?;
    let initial_report = film::report(base, &initial, &control)?;
    let mut history = FilmHistory::from_evolution(&initial)?;
    for action in actions {
        history = match action {
            Action::Replace {
                face,
                fraction,
                source,
            } => history.replace_receiver(face, fraction, source)?,
            Action::Advance(duration) => history.advance(duration, &control)?,
            Action::ChangeBoundary {
                face,
                boundaries,
                source,
            } => history.change_boundary(face, boundaries, source)?,
        };
    }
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

fn report(arguments: &[String], history: &FilmHistory, initial: &str) -> String {
    let events = history.events().iter().map(|event| match event {
        FilmEvent::Advance(stage) => {
            let rows = stage.species().iter().map(|row| {
                let audit = row.audit();
                format!(concat!(
                    r#"{{"id":{},"initial_cell_masses_kg":{},"final_cell_masses_kg":{},"substrate_mass_kg":{},"top_mass_kg":{},"face_net_transfers_kg":{},"#,
                    r#""numerics":{{"elapsed_s":{},"accepted_steps":{},"attempted_steps":{},"rejected_steps":{},"positivity_rejections":{},"bounds_rejections":{},"error_rejections":{},"mass_balance_rejections":{},"#,
                    r#""maximum_accepted_step_s":{},"max_mass_balance_relative_error":{},"max_node_balance_relative_error":{},"accumulated_local_error_estimate_kg":{}}}}}"#),
                    string(row.id()), numbers(row.initial_cell_masses_kg()), numbers(row.final_cell_masses_kg()),
                    row.substrate_mass_kg(), row.top_mass_kg(), numbers(&row.face_net_transfers_kg()),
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
    }).collect::<Vec<_>>().join(",");
    let rows = history.species().iter().map(|row| format!(concat!(
        r#"{{"id":{},"cell_masses_kg":{},"substrate_mass_kg":{},"top_mass_kg":{},"wiped_by_face_kg":{},"wiped_mass_kg":{},"#,
        r#""retired_by_face_kg":{},"retired_mass_kg":{},"introduced_by_face_kg":{},"introduced_mass_kg":{},"#,
        r#""initial_accounted_mass_kg":{},"expected_accounted_mass_kg":{},"accounted_mass_kg":{},"face_net_transfers_kg":{},"mass_balance_relative_error":{}}}"#),
        string(row.id()), numbers(row.cell_masses_kg()), row.substrate_mass_kg(), row.top_mass_kg(),
        numbers(&row.wiped_by_face_kg()), row.wiped_mass_kg(), numbers(&row.retired_by_face_kg()), row.retired_mass_kg(),
        numbers(&row.introduced_by_face_kg()), row.introduced_mass_kg(), row.initial_accounted_mass_kg(),
        row.expected_accounted_mass_kg(), row.accounted_mass_kg(), numbers(&row.face_net_transfers_kg()), row.mass_balance_relative_error()
    )).collect::<Vec<_>>().join(",");
    format!(
        concat!(
            r#"{{"schema":"fchem.film-history.v1","ok":true,"model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[],"#,
            r#""model":{{"replacement":"well-mixed finite receiver fraction replaced by clean same-volume carrier; removed species remain in the wiped ledger","boundary_change":"complete face boundary map changes atomically; old receiver, sink or vapour inventory is retired under its old declaration; explicitly charged new finite receivers add introduced mass","continuation":"actual cell profile and remaining receiver masses continue without resetting the film","mass_accounting":"current compartments plus wiped and retired material equal original inventory plus introduced charge","uncertainty":"selected realization; original supports retained in initial report but not propagated","numerical_error":"local time-step estimates in each advance are not certified temporal or spatial enclosures"}},"#,
            r#""arguments":{},"initial":{},"events":[{}],"result":{{"elapsed":{},"face_order":["substrate","top"],"face_transfer_sign":"positive out of film into the face receiver; negative into film; replacement, retirement and introduced charge are reported separately","species":[{}],"attempted_steps":{},"max_mass_balance_relative_error":{},"max_node_balance_relative_error":{}}}}}"#
        ),
        strings(arguments.iter().map(String::as_str)),
        initial,
        events,
        rational(history.elapsed_s(), "s"),
        rows,
        history.attempted_steps(),
        history.max_mass_balance_relative_error(),
        history.max_node_balance_relative_error()
    )
}

fn help_json() -> String {
    let base = film::execute(&["--help".to_owned()]).output;
    format!(r#"{{"schema":"fchem.film-history.help.v1","ok":true,"usage":{},"initial_film_help":{},"notes":{}}}"#,
        strings([
            "film_migration initial arguments, including --time-s and --time-control, then --history",
            "--replace-receiver FACE FRACTION SOURCE",
            "--advance DURATION_S",
            "--change-boundary FACE SOURCE --sealed/--sink/--reservoir/--evaporating ID FACE ... (one per existing species) --end-boundary",
        ].into_iter()), base, strings([
            "The --history tail must contain at least one explicit action. Actions run in their declared order; each --advance uses the initial explicit time controls.",
            "Receiver replacement removes the declared well-mixed fraction and adds clean same-volume carrier, leaving the film cell profile unchanged. The source declaration is mandatory.",
            "Only matching finite partition receivers support replacement; perfect sinks and vapour destinations refuse.",
            "A boundary-change block must contain exactly one complete declaration for every existing species, all on the selected face. Inner grammar is shared with initial_film_help; duplicate IDs, mismatched faces and missing terminators refuse.",
            "A change retires all old endpoint inventory while retaining its old boundary declaration. It may explicitly introduce a newly charged finite receiver; original plus introduced mass closes against current, wiped and retired amounts.",
            "Switching a used sink or vapour collector to a finite receiver cannot reinject already escaped material. The new finite receiver starts from its declared charge; all old collector mass stays retired.",
            "Every removed species amount remains in the face-specific wiped ledger and in total mass accounting. Replacement and signed transport transfers are distinct.",
            "Reports retain the full initial finite-film record, ordered event receipts, cumulative time, physical states and numerical diagnostics.",
            "The core caps histories at 128 events, including the initial advance, and 100000 cumulative attempted steps. Splitting time into stages does not reset the work budget.",
            "All outputs are Estimated, unadmitted selected realizations. The original supports are retained; local time-error estimates are not certified discretization enclosures.",
        ].into_iter()))
}
