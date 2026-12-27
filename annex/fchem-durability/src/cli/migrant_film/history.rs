//! Optional ordered continuation in the same user-authored transport document.

use std::collections::BTreeMap;

use fchem_durability::{
    CheckpointTransportEvolution, CheckpointTransportHistory, Rational, Result,
};
use fchem_rung_meso::film_migration::molar::{MolarBoundary, MolarFilmEvent, MolarFilmHistory};
use fchem_rung_meso::migration::Face;

use super::phases::{self, PhaseBlock, PhaseChange};
use super::{boundary_json, fields, floats, grid_warning, invalid, parse_boundary, q, string};

pub enum Action {
    Advance(Rational),
    Replace {
        face: Face,
        fraction: Rational,
        source: String,
    },
    Exchange {
        face: Face,
        fraction: Rational,
        incoming_mol: BTreeMap<String, Rational>,
        source: String,
    },
    Boundary {
        face: Face,
        boundaries: BTreeMap<String, MolarBoundary>,
        source: String,
    },
    Conditions(PhaseChange),
}

fn face(value: &str) -> Result<Face> {
    match value {
        "substrate" => Ok(Face::Substrate),
        "top" => Ok(Face::Top),
        _ => Err(invalid("history face must be substrate or top")),
    }
}
fn face_name(value: Face) -> &'static str {
    match value {
        Face::Substrate => "substrate",
        Face::Top => "top",
    }
}

/// The initial declaration remains order-independent. After `history`, only
/// chronological actions are accepted; boundary blocks are complete and atomic.
pub fn split_and_parse(text: &str) -> Result<(&str, Vec<Action>)> {
    let mut history_offset = None;
    let mut position = 0;
    let mut actions = Vec::new();
    let mut changing: Option<(Face, String, BTreeMap<String, MolarBoundary>)> = None;
    let mut exchanging: Option<(Face, Rational, String, BTreeMap<String, Rational>)> = None;
    let mut phase: Option<PhaseBlock> = None;
    for (index, raw) in text.split_inclusive('\n').enumerate() {
        if index >= 4096 || raw.trim_end_matches('\n').len() > 8192 {
            return Err(invalid("transport input exceeds its line/count bound"));
        }
        let start = position;
        position += raw.len();
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<_> = line.split('|').map(str::trim).collect();
        if history_offset.is_none() {
            if f[0] == "history" {
                fields(&f, 1)?;
                history_offset = Some(start);
            }
            continue;
        }
        if let Some(block) = phase.as_mut() {
            if f[0] == block.end_name() {
                fields(&f, 1)?;
                actions.push(Action::Conditions(
                    phase.take().expect("open phase block").finish()?,
                ));
            } else {
                block.push(&f)?;
            }
        } else if let Some((at, _, boundaries)) = changing.as_mut() {
            if f[0] == "end-boundary" {
                fields(&f, 1)?;
                let (face, source, boundaries) = changing.take().expect("open boundary block");
                actions.push(Action::Boundary {
                    face,
                    boundaries,
                    source,
                });
            } else {
                let (id, index, boundary) = parse_boundary(&f)?;
                let expected_index = match at {
                    Face::Substrate => 0,
                    Face::Top => 1,
                };
                if index != expected_index {
                    return Err(invalid(
                        "a changed boundary block must name only its declared face",
                    ));
                }
                if boundaries.insert(id, boundary).is_some() {
                    return Err(invalid(
                        "a changed boundary block declares the same species twice",
                    ));
                }
            }
        } else if let Some((_, _, _, incoming)) = exchanging.as_mut() {
            match f[0] {
                "end-exchange" => {
                    fields(&f, 1)?;
                    let (face, fraction, source, incoming_mol) =
                        exchanging.take().expect("open receiver exchange block");
                    actions.push(Action::Exchange {
                        face,
                        fraction,
                        incoming_mol,
                        source,
                    });
                }
                "incoming" => {
                    fields(&f, 3)?;
                    let amount = q(f[2])?;
                    if amount < Rational::ZERO {
                        return Err(invalid("incoming molecular amounts must be nonnegative"));
                    }
                    if incoming.insert(f[1].into(), amount).is_some() {
                        return Err(invalid(
                            "a receiver exchange declares the same incoming species twice",
                        ));
                    }
                }
                _ => {
                    return Err(invalid(
                        "a receiver exchange block accepts only incoming rows or end-exchange; do not nest blocks",
                    ));
                }
            }
        } else {
            match f[0] {
                "advance" => {
                    fields(&f, 2)?;
                    let duration = q(f[1])?;
                    if duration < Rational::ZERO {
                        return Err(invalid("history advance duration must be nonnegative"));
                    }
                    actions.push(Action::Advance(duration));
                }
                "replace-receiver" => {
                    fields(&f, 4)?;
                    actions.push(Action::Replace {
                        face: face(f[1])?,
                        fraction: q(f[2])?,
                        source: f[3].into(),
                    });
                }
                "exchange-receiver" => {
                    fields(&f, 4)?;
                    exchanging = Some((face(f[1])?, q(f[2])?, f[3].into(), BTreeMap::new()));
                }
                "change-boundary" => {
                    fields(&f, 3)?;
                    changing = Some((face(f[1])?, f[2].into(), BTreeMap::new()));
                }
                "change-conditions" | "change-transport" => {
                    phase = Some(PhaseBlock::new(&f)?);
                }
                _ => {
                    return Err(invalid(format!(
                        "unexpected history row {:?} at line {}; use advance, replace-receiver, or a complete exchange-receiver, change-boundary, change-conditions or change-transport block",
                        f[0],
                        index + 1
                    )));
                }
            }
        }
        // The initial duration already occupies one of the 128 event slots.
        if actions.len() > 127 {
            return Err(invalid(
                "molar transport histories permit at most 128 actions including the initial duration",
            ));
        }
    }
    if changing.is_some() {
        return Err(invalid("a changed boundary block is missing end-boundary"));
    }
    if exchanging.is_some() {
        return Err(invalid("a receiver exchange block is missing end-exchange"));
    }
    if let Some(block) = phase {
        return Err(invalid(format!(
            "a phase block is missing {}",
            block.end_name()
        )));
    }
    match history_offset {
        Some(_) if actions.is_empty() => {
            Err(invalid("history must contain at least one complete action"))
        }
        Some(offset) => Ok((&text[..offset], actions)),
        None => Ok((text, actions)),
    }
}

pub fn execute(
    initial: &CheckpointTransportEvolution,
    actions: &[Action],
) -> Result<CheckpointTransportHistory> {
    let mut history = initial.history()?;
    for (index, action) in actions.iter().enumerate() {
        let next = match action {
            Action::Advance(duration) => history.advance(*duration),
            Action::Replace {
                face,
                fraction,
                source,
            } => history.replace_receiver(*face, *fraction, source),
            Action::Exchange {
                face,
                fraction,
                incoming_mol,
                source,
            } => history.exchange_receiver(*face, *fraction, incoming_mol.clone(), source),
            Action::Boundary {
                face,
                boundaries,
                source,
            } => history.change_boundary(*face, boundaries.clone(), source),
            Action::Conditions(phase) => match &phase.transport {
                Some(transport) => history.change_transport(
                    phase.temperature_k,
                    transport.clone(),
                    phase.conditions.clone(),
                    &phase.source,
                    &phase.fixed_geometry_premise,
                ),
                None => history.change_conditions(
                    phase.temperature_k,
                    phase.conditions.clone(),
                    &phase.source,
                    &phase.fixed_geometry_premise,
                ),
            },
        };
        history = next.map_err(|mut error| {
            error.reason = format!("history action {} refused: {}", index + 1, error.reason);
            error
        })?;
    }
    Ok(history)
}

fn amounts(values: &BTreeMap<String, f64>) -> String {
    format!(
        "{{{}}}",
        values
            .iter()
            .map(|(id, n)| format!("{}:{n}", string(id)))
            .collect::<Vec<_>>()
            .join(",")
    )
}
fn exact_amounts(values: &BTreeMap<String, Rational>) -> String {
    format!(
        "{{{}}}",
        values
            .iter()
            .map(|(id, n)| format!("{}:{}", string(id), string(&n.to_string())))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn boundaries(values: &BTreeMap<String, MolarBoundary>) -> String {
    format!(
        "{{{}}}",
        values
            .iter()
            .map(|(id, value)| format!("{}:{}", string(id), boundary_json(value)))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn event_json(event: &MolarFilmEvent) -> String {
    match event {
        MolarFilmEvent::Advance(event) => {
            let species = event.species().iter().map(|row| {
                let audit = row.audit();
                format!(concat!(
                    "{{\"id\":{},\"bulk_mol\":{},\"substrate_mol\":{},\"top_mol\":{},\"face_net_transfers_mol\":{},",
                    "\"attempted_steps\":{},\"accepted_steps\":{},\"positivity_rejections\":{},\"bounds_rejections\":{},\"error_rejections\":{},\"amount_balance_rejections\":{},",
                    "\"max_amount_balance_relative_error\":{},\"max_node_balance_relative_error\":{},\"accumulated_local_error_estimate_mol\":{}}}"
                ), string(row.id()), row.bulk_amount_mol(), row.substrate_amount_mol(), row.top_amount_mol(), floats(&row.face_net_transfers_mol()),
                    audit.attempted_steps(), audit.accepted_steps(), audit.positivity_rejections(), audit.bounds_rejections(), audit.error_rejections(), audit.amount_balance_rejections(),
                    audit.max_amount_balance_relative_error(), audit.max_node_balance_relative_error(), audit.accumulated_local_error_estimate_mol())
            }).collect::<Vec<_>>().join(",");
            format!(
                "{{\"kind\":\"advance\",\"start_time_s\":{},\"duration_s\":{},\"species\":[{species}]}}",
                string(&event.start_time_s().to_string()),
                string(&event.duration_s().to_string())
            )
        }
        MolarFilmEvent::ReceiverReplacement(event) => format!(
            "{{\"kind\":\"receiver-replacement\",\"time_s\":{},\"face\":{},\"fraction\":{},\"source\":{},\"removed_by_species_mol\":{}}}",
            string(&event.time_s().to_string()),
            string(face_name(event.face())),
            string(&event.fraction().to_string()),
            string(event.source()),
            amounts(event.removed_by_species_mol())
        ),
        MolarFilmEvent::ReceiverExchange(event) => format!(
            "{{\"kind\":\"receiver-exchange\",\"time_s\":{},\"face\":{},\"fraction\":{},\"source\":{},\"removed_by_species_mol\":{},\"incoming_by_species_mol\":{}}}",
            string(&event.time_s().to_string()),
            string(face_name(event.face())),
            string(&event.fraction().to_string()),
            string(event.source()),
            amounts(event.removed_by_species_mol()),
            exact_amounts(event.incoming_by_species_mol())
        ),
        MolarFilmEvent::BoundaryChange(event) => format!(
            "{{\"kind\":\"boundary-change\",\"time_s\":{},\"face\":{},\"source\":{},\"previous_boundaries\":{},\"boundaries\":{},\"retired_by_species_mol\":{},\"introduced_by_species_mol\":{}}}",
            string(&event.time_s().to_string()),
            string(face_name(event.face())),
            string(event.source()),
            boundaries(event.previous_boundaries()),
            boundaries(event.boundaries()),
            amounts(event.retired_by_species_mol()),
            amounts(event.introduced_by_species_mol())
        ),
        MolarFilmEvent::ConditionsChange(event) => phases::event_json(event),
    }
}

fn grid_audit(transport: &MolarFilmHistory) -> (bool, Vec<String>) {
    let mut resolved = true;
    let mut warnings = Vec::new();
    let mut unchecked_advances = 0_usize;
    for (event_index, event) in transport.events().iter().enumerate() {
        let MolarFilmEvent::Advance(advance) = event else {
            continue;
        };
        let mut advance_unchecked = false;
        for row in advance.species() {
            match row.grid_error() {
                Some(error) => {
                    if !error.resolved() {
                        resolved = false;
                        if let Some(warning) = grid_warning(row.id(), error) {
                            let label = if event_index == 0 {
                                format!("initial segment: {warning}")
                            } else {
                                format!("event {}: {warning}", event_index + 1)
                            };
                            warnings.push(label);
                        }
                    }
                }
                None if !advance.duration_s().is_zero() => {
                    resolved = false;
                    advance_unchecked = true;
                }
                None => {}
            }
        }
        if advance_unchecked {
            unchecked_advances += 1;
        }
    }
    if unchecked_advances > 0 {
        let noun = if unchecked_advances == 1 {
            "advance"
        } else {
            "advances"
        };
        warnings.push(format!(
            "{unchecked_advances} history {noun} had no 2N Richardson spatial grid-error check; full-history grid convergence is not established"
        ));
    }
    (resolved, warnings)
}

pub fn report(run: &str, history: &CheckpointTransportHistory) -> String {
    let transport = history.transport();
    let (grid_resolved, warnings) = grid_audit(transport);
    let grid_warnings = warnings
        .iter()
        .map(|warning| string(warning))
        .collect::<Vec<_>>()
        .join(",");
    let species = transport.species().iter().zip(transport.active_problem().species()).map(|(row, input)| format!(concat!(
        "{{\"id\":{},\"selected_d_m2_s\":{},\"cell_amounts_mol\":{},\"bulk_mol\":{},\"substrate_mol\":{},\"top_mol\":{},\"wiped_by_face_mol\":{},\"retired_by_face_mol\":{},\"introduced_by_face_mol\":{},",
        "\"face_net_transfers_mol\":{},\"accounted_mol\":{},\"expected_accounted_mol\":{},\"amount_balance_relative_error\":{},\"active_substrate\":{},\"active_top\":{}}}"
    ), string(row.id()), string(&input.diffusivity_m2_s.to_string()), floats(row.cell_amounts_mol()), row.bulk_amount_mol(), row.substrate_amount_mol(), row.top_amount_mol(), floats(&row.wiped_by_face_mol()),
        floats(&row.retired_by_face_mol()), floats(&row.introduced_by_face_mol()), floats(&row.face_net_transfers_mol()), row.accounted_amount_mol(), row.expected_accounted_amount_mol(), row.amount_balance_relative_error(),
        boundary_json(&input.substrate), boundary_json(&input.top))).collect::<Vec<_>>().join(",");
    let retired = history.retired().iter().map(|entry| format!(
        "{{\"species\":{},\"face\":{},\"location\":{},\"amount_mol\":{},\"event_index\":{}}}",
        string(&entry.species), string(face_name(entry.face)), string(&entry.location.to_string()), entry.amount_mol, entry.event_index
    )).collect::<Vec<_>>().join(",");
    let introduced = history.introduced().iter().map(|entry| format!(
        "{{\"species\":{},\"face\":{},\"location\":{},\"amount_mol\":{},\"source\":{},\"event_index\":{}}}",
        string(&entry.species), string(face_name(entry.face)), string(&entry.location.to_string()), string(&entry.amount_mol.to_string()), string(&entry.source), entry.event_index
    )).collect::<Vec<_>>().join(",");
    let species_balance = history.audit().species.iter().map(|row| format!(
        "{{\"species\":{},\"initial_mol\":{},\"introduced_mol\":{},\"expected_mol\":{},\"final_mol\":{},\"residual_mol\":{},\"relative_error\":{}}}",
        string(&row.species), string(&row.initial_mol.to_string()), string(&row.introduced_mol.to_string()), string(&row.expected_mol.to_string()), row.final_mol, row.residual_mol, row.relative_error
    )).collect::<Vec<_>>().join(",");
    let elements = history.audit().elements.iter().map(|row| {
        let atom = row.atom.isotope.map_or_else(|| row.atom.element.symbol().to_owned(), |mass| format!("[{mass}]{}", row.atom.element.symbol()));
        format!("{{\"atom\":{},\"initial_mol\":{},\"introduced_mol\":{},\"expected_mol\":{},\"final_mol\":{},\"relative_error\":{}}}",
            string(&atom), string(&row.initial_mol.to_string()), string(&row.introduced_mol.to_string()), string(&row.expected_mol.to_string()), row.final_mol, row.relative_error)
    }).collect::<Vec<_>>().join(",");
    let events = transport
        .events()
        .iter()
        .map(event_json)
        .collect::<Vec<_>>()
        .join(",");
    format!(
        concat!(
            "{{\"schema\":\"fchem.migrant-film-history.v1\",\"run\":{},\"stage\":\"molar-history\",\"outcome\":\"accepted\",\"colour\":\"Estimated\",\"authority\":\"unadmitted\",\"grants\":[],",
            "\"policy\":\"continuing passive numerical transport; original exact checkpoint retained; no simultaneous reactions, inferred kinetics, exact-ledger continuation or total-error certificate\",",
            "\"payload\":{{\"original_transport_record_stage\":\"molar-transport\",\"checkpoint_steps\":{},\"water_species\":{},\"elapsed_s\":{},\"attempted_steps\":{},\"max_attempts\":{},",
            "\"all_source_uncertainty_propagated\":false,\"max_amount_balance_relative_error\":{},\"max_node_balance_relative_error\":{},\"active_conditions\":{},",
            "\"grid_resolved\":{grid_resolved},\"grid_warnings\":[{grid_warnings}],",
            "\"species\":[{species}],\"retired\":[{retired}],\"introduced\":[{introduced}],\"numerical_species_balance\":[{species_balance}],\"numerical_element_balance\":[{elements}],",
            "\"unchanged_charge_moles\":{},\"events\":[{events}]}}}}"
        ),
        string(run),
        history.binding().checkpoint().ledger().len(),
        history
            .binding()
            .checkpoint()
            .water_species()
            .map_or_else(|| "null".into(), string),
        string(&transport.elapsed_s().to_string()),
        transport.attempted_steps(),
        history.control().max_attempts(),
        transport.max_amount_balance_relative_error(),
        transport.max_node_balance_relative_error(),
        phases::active_json(transport.active_problem()),
        string(&history.audit().unchanged_charge_moles.to_string()),
        grid_resolved = grid_resolved,
        grid_warnings = grid_warnings,
        species = species,
        retired = retired,
        introduced = introduced,
        species_balance = species_balance,
        elements = elements,
        events = events
    )
}
