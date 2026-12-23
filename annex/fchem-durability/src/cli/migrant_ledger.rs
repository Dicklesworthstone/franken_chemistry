//! Ordered, user-supplied migrant inventories and declared reaction extents.
//! This is exact bookkeeping of declared inputs, not inferred degradation kinetics.

use std::collections::BTreeMap;
use std::io::{self, Read};
use std::process::ExitCode;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use fchem_durability::{
    BalanceReport, BondPopulation, BookedExtent, ChemicalChange, DamageEvent, DamageKind,
    DeclaredLaw, Direction, HistoryScissionSolution, InventoryAmount, InventoryEntry, Location,
    Mechanism, MigrantState, MigrantTransition, MobileSpeciesInventory, NetworkScissionMapping,
    PersistentChange, PhysicalTransfer, ReverseLaw, Species, SpeciesBasis, StoichiometricTerm,
    TransitionLaws, TransitionReceipt, reaction_structure, solve_history_plateau,
    solve_history_scission,
};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formula::Formula;
use fchem_formula::conservation::crnt::MassActionVerdict;
use fchem_formulation::QuantityInput;
use fchem_rung_network::{NetworkInput, NetworkRegime, NetworkSpecies, ReverseGelPoint};

mod plateau;

pub const MAX_INPUT_BYTES: usize = 262_144;
const MAX_LINES: usize = 4096;
const MAX_LINE_BYTES: usize = 8192;
const MAX_STEPS: usize = 512;
const MAX_DECLARATIONS: usize = 256;

#[derive(Debug)]
pub struct CliOutcome {
    pub output: String,
    pub exit_code: u8,
    checkpoint: Option<MigrantState>,
}

impl CliOutcome {
    /// The exact state from the same successful parser, query, transition and
    /// optional topology-validation path that emitted this command's records.
    /// Refusals and help never expose a partial checkpoint.
    pub fn checkpoint(&self) -> Option<&MigrantState> {
        self.checkpoint.as_ref()
    }
}

/// Run this command on the arguments of the process and print its record.
pub fn main() -> ExitCode {
    let arguments = std::env::args_os()
        .skip(1)
        .map(|argument| {
            argument
                .into_string()
                .map_err(|_| invalid("arguments must be valid UTF-8"))
        })
        .take(5)
        .collect::<Result<Vec<_>>>();
    let outcome = match arguments {
        Ok(arguments) => execute(&arguments),
        Err(error) => refused(error, None, None, None, 0),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::DurabilityTransitionUndeclared,
        reason,
        "Supply a bounded fchem.migrant-ledger.v1 document with explicit species, exact amounts, balanced mechanisms, declared forward laws and reverse laws or irreversibility. Use --help for the input schema.",
    )
}

/// CLI input is a path or stdin, never an implicit synthetic fixture.
pub fn execute(arguments: &[String]) -> CliOutcome {
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return CliOutcome {
            output: format!(
                "{{\"schema\":\"fchem.migrant-ledger.help.v1\",\"usage\":{},\"format\":{}}}",
                string("migrant_ledger --input PATH|-"),
                string(HELP)
            ),
            exit_code: 0,
            checkpoint: None,
        };
    }
    if arguments.len() != 2 || arguments[0] != "--input" || arguments[1].len() > 4096 {
        return refused(
            invalid("expected --input PATH|- or --help"),
            None,
            None,
            None,
            0,
        );
    }
    let input = if arguments[1] == "-" {
        read_document(io::stdin().lock())
    } else {
        std::fs::File::open(&arguments[1])
            .map_err(|error| invalid(format!("cannot open input document: {error}")))
            .and_then(read_document)
    };
    match input {
        Ok(input) => execute_document(&input),
        Err(error) => refused(error, None, None, None, 0),
    }
}

pub fn read_document(reader: impl Read) -> Result<String> {
    let mut bytes = Vec::new();
    reader
        .take((MAX_INPUT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| invalid(format!("cannot read input document: {error}")))?;
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(invalid("input document exceeds the 256 KiB limit"));
    }
    String::from_utf8(bytes).map_err(|_| invalid("input document is not valid UTF-8"))
}

struct DeclaredLaws {
    forward: DeclaredLaw,
    reverse: Option<ReverseLaw>,
}

enum HistoryAction {
    Transition(MigrantTransition, Direction),
    ExtentLimit { id: String, mechanism: Mechanism },
    Plateau { id: String, card: String },
}

struct Document {
    run: String,
    state: MigrantState,
    actions: Vec<HistoryAction>,
    network: Option<NetworkCoupling>,
    plateau_cards: BTreeMap<String, plateau::Card>,
}

struct NetworkDeclaration {
    id: String,
    conversion_a: Rational,
    source: String,
}

struct NetworkCoupling {
    initial: NetworkInput,
    mapping: NetworkScissionMapping,
}

/// Run the same parser and ledger used by the native file/stdin command.
pub fn execute_document(input: &str) -> CliOutcome {
    let started = Instant::now();
    let document = match parse(input) {
        Ok(document) => document,
        Err(error) => return refused(error, None, None, None, started.elapsed().as_millis()),
    };
    let mut state = document.state;
    let mut lines = Vec::with_capacity(document.actions.len() + 2);
    let declarations = match state_json(&state, document.network.as_ref()) {
        Ok(state) => state,
        Err(error) => {
            return refused(
                error,
                Some(&document.run),
                None,
                None,
                started.elapsed().as_millis(),
            );
        }
    };
    lines.push(envelope(
        &document.run,
        "input",
        &format!(
            "{{\"document\":{},\"state\":{declarations}}}",
            string(input)
        ),
        started.elapsed().as_millis(),
    ));
    for (index, action) in document.actions.iter().enumerate() {
        let (transition, direction) = match action {
            HistoryAction::Transition(transition, direction) => (transition, direction),
            HistoryAction::Plateau { id, card } => {
                let result = (|| {
                    let network = document
                        .network
                        .as_ref()
                        .ok_or_else(|| invalid("plateau query needs a network declaration"))?;
                    let declaration = document
                        .plateau_cards
                        .get(card)
                        .ok_or_else(|| invalid(format!("unknown plateau card {card}")))?;
                    let report = solve_history_plateau(
                        &state,
                        &network.initial,
                        &network.mapping,
                        &declaration.reference,
                        &declaration.query,
                    )?;
                    plateau::report_json(&report)
                })();
                match result {
                    Ok(report) => lines.push(envelope(
                        &document.run, "plateau",
                        &format!("{{\"query\":{},\"card\":{},\"action_index\":{},\"after_steps\":{},\"applied\":false,\"report\":{report}}}",
                            string(id), string(card), index + 1, state.ledger().len()),
                        started.elapsed().as_millis(),
                    )),
                    Err(error) => {
                        lines.push(refused(error, Some(&document.run), None, Some(index + 1), started.elapsed().as_millis()).output);
                        return CliOutcome {
                            output: lines.join("\n"),
                            exit_code: 2,
                            checkpoint: None,
                        };
                    }
                }
                continue;
            }
            HistoryAction::ExtentLimit { id, mechanism } => {
                let limit = match mechanism.forward_extent_limit(state.inventory()) {
                    Ok(limit) => limit,
                    Err(error) => {
                        lines.push(
                            refused(
                                error,
                                Some(&document.run),
                                None,
                                Some(index + 1),
                                started.elapsed().as_millis(),
                            )
                            .output,
                        );
                        return CliOutcome {
                            output: lines.join("\n"),
                            exit_code: 2,
                            checkpoint: None,
                        };
                    }
                };
                let limiting = limit
                    .limiting
                    .iter()
                    .map(|reactant| {
                        format!(
                            "{{\"species\":{},\"location\":{}}}",
                            string(&reactant.species),
                            string(&location_name(&reactant.location))
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                lines.push(envelope(
                    &document.run,
                    "extent-limit",
                    &format!(
                        "{{\"query\":{},\"action_index\":{},\"after_steps\":{},\"mechanism\":{},\"mechanism_source\":{},\"coefficient_basis\":\"as authored\",\"direction\":\"forward\",\"maximum_mol\":{},\"limiting\":[{limiting}],\"applied\":false}}",
                        string(id),
                        index + 1,
                        state.ledger().len(),
                        string(&mechanism.id),
                        string(&mechanism.source),
                        string(&limit.maximum_mol.to_string())
                    ),
                    started.elapsed().as_millis(),
                ));
                continue;
            }
        };
        match state.apply(transition, *direction) {
            Ok(next) => state = next,
            Err(error) => {
                lines.push(
                    refused(
                        error,
                        Some(&document.run),
                        Some(state.ledger().len() + 1),
                        Some(index + 1),
                        started.elapsed().as_millis(),
                    )
                    .output,
                );
                return CliOutcome {
                    output: lines.join("\n"),
                    exit_code: 2,
                    checkpoint: None,
                };
            }
        }
        let step = match state
            .ledger()
            .last()
            .ok_or_else(|| invalid("ledger returned no receipt for an accepted step"))
            .and_then(|receipt| {
                Ok(format!(
                    "{{\"receipt\":{},\"state\":{}}}",
                    receipt_json(receipt),
                    state_json(&state, document.network.as_ref())?
                ))
            }) {
            Ok(step) => step,
            Err(error) => {
                lines.push(
                    refused(
                        error,
                        Some(&document.run),
                        Some(state.ledger().len()),
                        Some(index + 1),
                        started.elapsed().as_millis(),
                    )
                    .output,
                );
                return CliOutcome {
                    output: lines.join("\n"),
                    exit_code: 2,
                    checkpoint: None,
                };
            }
        };
        lines.push(envelope(
            &document.run,
            "transition",
            &step,
            started.elapsed().as_millis(),
        ));
    }
    let (final_state, balance) = match state.audit().and_then(|audit| {
        Ok((
            state_json(&state, document.network.as_ref())?,
            balance_json(&audit),
        ))
    }) {
        Ok(result) => result,
        Err(error) => {
            lines.push(
                refused(
                    error,
                    Some(&document.run),
                    None,
                    None,
                    started.elapsed().as_millis(),
                )
                .output,
            );
            return CliOutcome {
                output: lines.join("\n"),
                exit_code: 2,
                checkpoint: None,
            };
        }
    };
    lines.push(envelope(
        &document.run,
        "complete",
        &format!(
            "{{\"steps\":{},\"actions\":{},\"species_balance_closed\":true,\"element_and_charge_closed\":true,\"reaction_structure\":{},\"balances\":{balance},\"state\":{final_state}}}",
            state.ledger().len(),
            document.actions.len(),
            structure_json(&state, &document.actions)
        ),
        started.elapsed().as_millis(),
    ));
    CliOutcome {
        output: lines.join("\n"),
        exit_code: 0,
        checkpoint: Some(state),
    }
}

fn parse(input: &str) -> Result<Document> {
    if input.len() > MAX_INPUT_BYTES {
        return Err(invalid("input document exceeds the 256 KiB limit"));
    }
    let mut header = false;
    let mut run = None;
    let mut species = Vec::new();
    let mut entries = Vec::new();
    let mut water = None;
    let mut laws = BTreeMap::<String, DeclaredLaws>::new();
    let mut mechanisms = BTreeMap::<String, Mechanism>::new();
    let mut network = None;
    let mut network_a = Vec::new();
    let mut network_b = Vec::new();
    let mut bond_population = None;
    let mut plateau_declarations = plateau::Declarations::default();
    let mut actions = Vec::new();
    for (index, line) in input.lines().enumerate() {
        if index >= MAX_LINES || line.len() > MAX_LINE_BYTES {
            return Err(invalid(
                "input exceeds the 4096-line or 8192-byte line limit",
            ));
        }
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields = line.split('|').map(str::trim).collect::<Vec<_>>();
        let result = (|| {
            if fields
                .iter()
                .any(|field| field.is_empty() || field.len() > 1024)
            {
                return Err(invalid("every field must contain 1 to 1024 bytes"));
            }
            if !header {
                if fields != ["schema", "fchem.migrant-ledger.v1"] {
                    return Err(invalid(
                        "first non-comment row must be schema | fchem.migrant-ledger.v1",
                    ));
                }
                header = true;
                return Ok(());
            }
            if is_action(fields[0]) {
                if actions.len() == MAX_STEPS {
                    return Err(invalid(
                        "input exceeds the 512-action limit (transitions and queries)",
                    ));
                }
                let action = if fields[0] == "plateau" {
                    count(&fields, 3)?;
                    HistoryAction::Plateau {
                        id: fields[1].into(),
                        card: fields[2].into(),
                    }
                } else if fields[0] == "extent-limit" {
                    count(&fields, 3)?;
                    HistoryAction::ExtentLimit {
                        id: fields[1].into(),
                        mechanism: mechanisms
                            .get(fields[2])
                            .cloned()
                            .ok_or_else(|| invalid(format!("unknown mechanism {}", fields[2])))?,
                    }
                } else {
                    let (transition, direction) = parse_step(&fields, &laws, &mechanisms)?;
                    HistoryAction::Transition(transition, direction)
                };
                actions.push(action);
                return Ok(());
            }
            if !actions.is_empty() {
                return Err(invalid(
                    "all declarations must precede the first transition or query",
                ));
            }
            match fields[0] {
                "run" => {
                    count(&fields, 2)?;
                    set_once(&mut run, fields[1].to_owned(), "run")?;
                }
                "molecule" => {
                    count(&fields, 4)?;
                    species.push(Species {
                        id: fields[1].into(),
                        basis: SpeciesBasis::Molecular {
                            formula: Formula::parse(fields[2])?,
                        },
                        source: fields[3].into(),
                    });
                }
                "bound" => {
                    count(&fields, 5)?;
                    species.push(Species {
                        id: fields[1].into(),
                        basis: SpeciesBasis::BoundGroup {
                            formula: Formula::parse(fields[2])?,
                            network: fields[3].into(),
                        },
                        source: fields[4].into(),
                    });
                }
                "mass" => {
                    count(&fields, 4)?;
                    species.push(Species {
                        id: fields[1].into(),
                        basis: SpeciesBasis::NonreactingMass {
                            description: fields[2].into(),
                        },
                        source: fields[3].into(),
                    });
                }
                "amount" => {
                    count(&fields, 5)?;
                    entries.push(InventoryEntry {
                        species: fields[1].into(),
                        location: location(fields[2])?,
                        amount: amount(fields[3], fields[4])?,
                    });
                }
                "water" => {
                    count(&fields, 2)?;
                    set_once(&mut water, fields[1].to_owned(), "water")?;
                }
                "network" => {
                    count(&fields, 4)?;
                    set_once(
                        &mut network,
                        NetworkDeclaration {
                            id: fields[1].into(),
                            conversion_a: fields[2].parse()?,
                            source: fields[3].into(),
                        },
                        "network",
                    )?;
                }
                "network-a" | "network-b" => {
                    count(&fields, 5)?;
                    let functionality = fields[2].parse::<u32>().map_err(|_| {
                        invalid("network functionality must be an unsigned integer")
                    })?;
                    let population = NetworkSpecies::new(
                        fields[1],
                        functionality,
                        fields[3].parse()?,
                        fields[4].parse()?,
                    )?;
                    if fields[0] == "network-a" {
                        network_a.push(population);
                    } else {
                        network_b.push(population);
                    }
                }
                "bond-population" => {
                    count(&fields, 5)?;
                    let population = match fields[1] {
                        "formed-ab" => BondPopulation::InitiallyFormedAb,
                        "precursor-internal" => BondPopulation::PrecursorInternal,
                        "pendant" => BondPopulation::Pendant,
                        _ => {
                            return Err(invalid(
                                "bond population must be formed-ab, precursor-internal or pendant; only formed-ab has a supported topology bridge",
                            ));
                        }
                    };
                    set_once(
                        &mut bond_population,
                        (
                            population,
                            fields[2].to_owned(),
                            fields[3].to_owned(),
                            fields[4].to_owned(),
                        ),
                        "bond population",
                    )?;
                }
                "law" => {
                    count(&fields, 4)?;
                    if laws.contains_key(fields[1]) {
                        return Err(invalid(format!("duplicate law {}", fields[1])));
                    }
                    laws.insert(
                        fields[1].into(),
                        DeclaredLaws {
                            forward: DeclaredLaw {
                                source: fields[2].into(),
                                semantics: fields[3].into(),
                            },
                            reverse: None,
                        },
                    );
                }
                "reverse-law" => {
                    count(&fields, 4)?;
                    let law = laws
                        .get_mut(fields[1])
                        .ok_or_else(|| invalid(format!("unknown law {}", fields[1])))?;
                    set_once(
                        &mut law.reverse,
                        ReverseLaw::Declared(DeclaredLaw {
                            source: fields[2].into(),
                            semantics: fields[3].into(),
                        }),
                        "reverse law",
                    )?;
                }
                "irreversible" => {
                    count(&fields, 3)?;
                    let law = laws
                        .get_mut(fields[1])
                        .ok_or_else(|| invalid(format!("unknown law {}", fields[1])))?;
                    set_once(
                        &mut law.reverse,
                        ReverseLaw::Irreversible {
                            reason: fields[2].into(),
                        },
                        "reverse law",
                    )?;
                }
                "mechanism" => {
                    count(&fields, 3)?;
                    if mechanisms.contains_key(fields[1]) {
                        return Err(invalid(format!("duplicate mechanism {}", fields[1])));
                    }
                    mechanisms.insert(
                        fields[1].into(),
                        Mechanism {
                            id: fields[1].into(),
                            source: fields[2].into(),
                            terms: Vec::new(),
                        },
                    );
                }
                "term" => {
                    count(&fields, 5)?;
                    let mechanism = mechanisms
                        .get_mut(fields[1])
                        .ok_or_else(|| invalid(format!("unknown mechanism {}", fields[1])))?;
                    if mechanism.terms.len() == 128 {
                        return Err(invalid("mechanism exceeds the 128-term limit"));
                    }
                    mechanism.terms.push(StoichiometricTerm {
                        species: fields[2].into(),
                        location: location(fields[3])?,
                        coefficient: fields[4].parse()?,
                    });
                }
                kind if kind.starts_with("plateau-") => plateau_declarations.parse(&fields)?,
                _ => return Err(invalid(format!("unknown row kind {}", fields[0]))),
            }
            if species.len() > MAX_DECLARATIONS
                || laws.len() > MAX_DECLARATIONS
                || mechanisms.len() > MAX_DECLARATIONS
                || entries.len() > 2048
                || network_a.len() + network_b.len() > 128
            {
                return Err(invalid(
                    "too many species, laws, mechanisms, initial entries or network populations",
                ));
            }
            Ok(())
        })();
        result.map_err(|mut error: Refusal| {
            error.reason = format!("input line {}: {}", index + 1, error.reason);
            error
        })?;
    }
    if !header {
        return Err(invalid("input document has no schema header"));
    }
    let run = run.ok_or_else(|| invalid("input document requires one run row"))?;
    let inventory = MobileSpeciesInventory::new(species, entries)?;
    // Validate unused declarations too: a typo cannot hide in a supplied mechanism.
    for mechanism in mechanisms.values() {
        mechanism.validate(&inventory)?;
    }
    for (id, law) in &laws {
        if law.reverse.is_none() {
            return Err(invalid(format!(
                "law {id} lacks a reverse law or explicit irreversibility"
            )));
        }
    }
    let network = match network {
        Some(declaration) => {
            let (population, intact_group, source, premise) = bond_population
                .ok_or_else(|| invalid("network requires an explicit bond-population mapping"))?;
            let mapping = NetworkScissionMapping::for_population(
                population,
                declaration.id,
                intact_group,
                source,
                premise,
            )?;
            let initial = NetworkInput::new(
                network_a,
                network_b,
                QuantityInput::specified(
                    RationalInterval::point(declaration.conversion_a),
                    declaration.source,
                )?,
            )?;
            Some(NetworkCoupling { initial, mapping })
        }
        None => {
            if !network_a.is_empty() || !network_b.is_empty() || bond_population.is_some() {
                return Err(invalid(
                    "network populations and bond mapping require one network declaration",
                ));
            }
            None
        }
    };
    let plateau_cards =
        plateau_declarations.finish(network.as_ref().map(|value| value.mapping.network()))?;
    for action in &actions {
        if let HistoryAction::Plateau { card, .. } = action
            && !plateau_cards.contains_key(card)
        {
            return Err(invalid(format!("unknown plateau card {card}")));
        }
    }
    Ok(Document {
        run,
        state: MigrantState::new(inventory, water)?,
        actions,
        network,
        plateau_cards,
    })
}

fn is_action(kind: &str) -> bool {
    matches!(
        kind,
        "sorption"
            | "desorption"
            | "evaporation"
            | "extraction"
            | "wipe"
            | "counterface"
            | "surface-migration"
            | "binding"
            | "reaction"
            | "damage"
            | "extent-limit"
            | "plateau"
    )
}

fn parse_step(
    fields: &[&str],
    laws: &BTreeMap<String, DeclaredLaws>,
    mechanisms: &BTreeMap<String, Mechanism>,
) -> Result<(MigrantTransition, Direction)> {
    if matches!(fields[0], "reaction" | "binding") {
        count(fields, 6)?;
        let change = ChemicalChange {
            id: fields[1].into(),
            mechanism: mechanisms
                .get(fields[2])
                .cloned()
                .ok_or_else(|| invalid(format!("unknown mechanism {}", fields[2])))?,
            extent_mol: fields[3].parse()?,
            laws: get_laws(laws, fields[4])?,
        };
        let transition = if fields[0] == "reaction" {
            MigrantTransition::Reaction(change)
        } else {
            MigrantTransition::Binding(change)
        };
        return Ok((transition, direction(fields[5])?));
    }
    if fields[0] == "damage" {
        count(fields, 7)?;
        let kind = match fields[2] {
            "crazing" => DamageKind::Crazing,
            "extraction-voids" => DamageKind::ExtractionVoids,
            "plasticizer-loss" => DamageKind::PlasticizerLoss,
            _ => {
                return Err(invalid(
                    "damage kind must be crazing, extraction-voids or plasticizer-loss",
                ));
            }
        };
        return Ok((
            MigrantTransition::PersistentDamage(DamageEvent {
                id: fields[1].into(),
                change: PersistentChange {
                    kind,
                    description: fields[3].into(),
                    source: fields[4].into(),
                },
                laws: get_laws(laws, fields[5])?,
            }),
            direction(fields[6])?,
        ));
    }
    count(fields, if fields[0] == "evaporation" { 12 } else { 10 })?;
    let transfer = PhysicalTransfer {
        id: fields[1].into(),
        species: fields[2].into(),
        from: location(fields[3])?,
        to: location(fields[4])?,
        amount: amount(fields[5], fields[6])?,
        boundary: fields[7].into(),
        laws: get_laws(laws, fields[8])?,
    };
    let transition = match fields[0] {
        "sorption" => MigrantTransition::Sorption(transfer),
        "desorption" => MigrantTransition::Desorption(transfer),
        "evaporation" => MigrantTransition::Evaporation {
            transfer,
            volatility_source: fields[10].into(),
            face_mass_transfer_source: fields[11].into(),
        },
        "extraction" => MigrantTransition::ExtractionToMedium(transfer),
        "wipe" => MigrantTransition::WipeTransfer(transfer),
        "counterface" => MigrantTransition::CounterfaceTransfer(transfer),
        "surface-migration" => MigrantTransition::SurfaceMigration(transfer),
        _ => return Err(invalid("unknown transition kind")),
    };
    Ok((transition, direction(fields[9])?))
}

fn count(fields: &[&str], expected: usize) -> Result<()> {
    if fields.len() != expected {
        return Err(invalid(format!(
            "{} requires {} fields, found {}",
            fields[0],
            expected,
            fields.len()
        )));
    }
    Ok(())
}

fn set_once<T>(target: &mut Option<T>, value: T, name: &str) -> Result<()> {
    if target.is_some() {
        return Err(invalid(format!("duplicate {name} declaration")));
    }
    *target = Some(value);
    Ok(())
}

fn get_laws(laws: &BTreeMap<String, DeclaredLaws>, id: &str) -> Result<TransitionLaws> {
    let declaration = laws
        .get(id)
        .ok_or_else(|| invalid(format!("unknown law {id}")))?;
    Ok(TransitionLaws {
        forward: declaration.forward.clone(),
        reverse: declaration.reverse.clone().ok_or_else(|| {
            invalid(format!(
                "law {id} requires a reverse-law or irreversible row"
            ))
        })?,
    })
}

fn direction(text: &str) -> Result<Direction> {
    match text {
        "forward" => Ok(Direction::Forward),
        "reverse" => Ok(Direction::Reverse),
        _ => Err(invalid("direction must be forward or reverse")),
    }
}

fn location(text: &str) -> Result<Location> {
    match text {
        "bulk" => Ok(Location::Bulk),
        "surface" => Ok(Location::Surface),
        "wipe" => Ok(Location::Wipe),
        "counterface" => Ok(Location::Counterface),
        "medium" => Ok(Location::Medium),
        "vapour" => Ok(Location::Vapour),
        _ => text
            .strip_prefix("network:")
            .filter(|name| !name.is_empty())
            .map(|name| Location::Network(name.into()))
            .ok_or_else(|| invalid(format!("unknown location {text}"))),
    }
}

fn location_name(location: &Location) -> String {
    match location {
        Location::Bulk => "bulk".into(),
        Location::Surface => "surface".into(),
        Location::Wipe => "wipe".into(),
        Location::Counterface => "counterface".into(),
        Location::Medium => "medium".into(),
        Location::Vapour => "vapour".into(),
        Location::Network(network) => format!("network:{network}"),
    }
}

fn amount(unit: &str, value: &str) -> Result<InventoryAmount> {
    match unit {
        "mol" => Ok(InventoryAmount::Moles(value.parse()?)),
        "kg" => Ok(InventoryAmount::MassKg(value.parse()?)),
        _ => Err(invalid(
            "amount unit must be mol or kg; millimoles must be encoded as exact mol fractions",
        )),
    }
}

fn amount_json(amount: InventoryAmount) -> String {
    let (value, unit) = match amount {
        InventoryAmount::Moles(value) => (value, "mol"),
        InventoryAmount::MassKg(value) => (value, "kg"),
    };
    format!(
        "{{\"value\":{},\"unit\":{}}}",
        string(&value.to_string()),
        string(unit)
    )
}

fn entry_json(species: &str, location: &Location, amount: InventoryAmount) -> String {
    format!(
        "{{\"species\":{},\"location\":{},\"amount\":{}}}",
        string(species),
        string(&location_name(location)),
        amount_json(amount)
    )
}

fn law_json(law: &DeclaredLaw) -> String {
    format!(
        "{{\"source\":{},\"semantics\":{}}}",
        string(&law.source),
        string(&law.semantics)
    )
}

fn laws_json(laws: &TransitionLaws) -> String {
    let reverse = match &laws.reverse {
        ReverseLaw::Declared(law) => law_json(law),
        ReverseLaw::Irreversible { reason } => {
            format!("{{\"irreversible\":true,\"reason\":{}}}", string(reason))
        }
    };
    format!(
        "{{\"forward\":{},\"reverse\":{reverse}}}",
        law_json(&laws.forward)
    )
}

fn change_json(change: &PersistentChange) -> String {
    let kind = match &change.kind {
        DamageKind::Crazing => "crazing",
        DamageKind::ExtractionVoids => "extraction-voids",
        DamageKind::PlasticizerLoss => "plasticizer-loss",
    };
    format!(
        "{{\"kind\":{},\"description\":{},\"source\":{}}}",
        string(kind),
        string(&change.description),
        string(&change.source)
    )
}

fn receipt_json(receipt: &TransitionReceipt) -> String {
    let extent = match &receipt.extent {
        BookedExtent::Transfer(value) => format!(
            "{{\"kind\":\"transfer\",\"amount\":{}}}",
            amount_json(*value)
        ),
        BookedExtent::BindingMoles(value) => format!(
            "{{\"kind\":\"binding\",\"amount\":{}}}",
            amount_json(InventoryAmount::Moles(*value))
        ),
        BookedExtent::ReactionMoles(value) => format!(
            "{{\"kind\":\"reaction\",\"amount\":{}}}",
            amount_json(InventoryAmount::Moles(*value))
        ),
        BookedExtent::Structural => "{\"kind\":\"structural\",\"amount\":null}".into(),
    };
    let deltas = receipt
        .deltas
        .iter()
        .map(|entry| entry_json(&entry.species, &entry.location, entry.amount))
        .collect::<Vec<_>>()
        .join(",");
    let direction = match receipt.direction {
        Direction::Forward => "forward",
        Direction::Reverse => "reverse",
    };
    format!(
        "{{\"step\":{},\"id\":{},\"kind\":{},\"direction\":{},\"laws\":{},\"declaration\":{},\"extent\":{extent},\"deltas\":[{deltas}],\"element_and_charge_closed\":{}}}",
        receipt.step,
        string(receipt.declaration.id()),
        string(receipt.declaration.kind()),
        string(direction),
        laws_json(receipt.declaration.laws()),
        declaration_json(&receipt.declaration),
        receipt.element_and_charge_closed
    )
}

fn declaration_json(transition: &MigrantTransition) -> String {
    match transition {
        MigrantTransition::Reaction(change) | MigrantTransition::Binding(change) => {
            let terms = change
                .mechanism
                .terms
                .iter()
                .map(|term| {
                    format!(
                        "{{\"species\":{},\"location\":{},\"coefficient\":{}}}",
                        string(&term.species),
                        string(&location_name(&term.location)),
                        string(&term.coefficient.to_string())
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{{\"mechanism\":{},\"source\":{},\"terms\":[{terms}],\"declared_extent_mol\":{}}}",
                string(&change.mechanism.id),
                string(&change.mechanism.source),
                string(&change.extent_mol.to_string())
            )
        }
        MigrantTransition::PersistentDamage(event) => change_json(&event.change),
        MigrantTransition::Evaporation {
            transfer,
            volatility_source,
            face_mass_transfer_source,
        } => format!(
            "{{\"transfer\":{},\"volatility_source\":{},\"face_mass_transfer_source\":{}}}",
            transfer_json(transfer),
            string(volatility_source),
            string(face_mass_transfer_source)
        ),
        MigrantTransition::Sorption(transfer)
        | MigrantTransition::Desorption(transfer)
        | MigrantTransition::ExtractionToMedium(transfer)
        | MigrantTransition::WipeTransfer(transfer)
        | MigrantTransition::CounterfaceTransfer(transfer)
        | MigrantTransition::SurfaceMigration(transfer) => transfer_json(transfer),
    }
}

fn transfer_json(transfer: &PhysicalTransfer) -> String {
    format!(
        "{{\"species\":{},\"from\":{},\"to\":{},\"amount\":{},\"boundary\":{}}}",
        string(&transfer.species),
        string(&location_name(&transfer.from)),
        string(&location_name(&transfer.to)),
        amount_json(transfer.amount),
        string(&transfer.boundary)
    )
}

fn state_json(state: &MigrantState, network: Option<&NetworkCoupling>) -> Result<String> {
    // Refuse an unsupported coupling before emitting this state's accepted record.
    let topology = network
        .map(|network| {
            solve_history_scission(state, &network.initial, &network.mapping)
                .and_then(|report| topology_json(&report))
        })
        .transpose()?
        .unwrap_or_else(|| "null".into());
    let inventory = state.inventory();
    let entries = inventory
        .entries()
        .iter()
        .map(|((species, location), amount)| entry_json(species, location, *amount))
        .collect::<Vec<_>>()
        .join(",");
    let species = inventory
        .species()
        .values()
        .map(|species| {
            let basis = match &species.basis {
                SpeciesBasis::Molecular { formula } => format!(
                    "{{\"kind\":\"molecular\",\"formula\":{}}}",
                    string(&formula.to_string())
                ),
                SpeciesBasis::BoundGroup { formula, network } => format!(
                    "{{\"kind\":\"bound-group\",\"formula\":{},\"network\":{}}}",
                    string(&formula.to_string()),
                    string(network)
                ),
                SpeciesBasis::NonreactingMass { description } => format!(
                    "{{\"kind\":\"nonreacting-mass\",\"description\":{}}}",
                    string(description)
                ),
            };
            Ok(format!(
                "{{\"id\":{},\"basis\":{basis},\"source\":{},\"total\":{}}}",
                string(&species.id),
                string(&species.source),
                amount_json(inventory.total(&species.id)?)
            ))
        })
        .collect::<Result<Vec<_>>>()?
        .join(",");
    // A water binding is optional. Absence is explicit, never a zero estimate.
    let water = if state.water_species().is_some() {
        let view = state.water()?;
        let mut amounts = Vec::new();
        for location in [
            Location::Bulk,
            Location::Surface,
            Location::Wipe,
            Location::Counterface,
            Location::Medium,
            Location::Vapour,
        ] {
            amounts.push(format!(
                "{}:{}",
                string(&location_name(&location)),
                string(&view.at(&location)?.to_string())
            ));
        }
        format!(
            "{{\"source\":\"authoritative inventory view\",\"unit\":\"mol\",\"total\":{},\"reservoirs\":{{{}}}}}",
            string(&view.total()?.to_string()),
            amounts.join(",")
        )
    } else {
        "null".into()
    };
    let residue = state
        .residue()
        .iter()
        .map(change_json)
        .collect::<Vec<_>>()
        .join(",");
    let totals = inventory.composition_totals()?;
    let atoms = totals
        .atoms
        .iter()
        .map(|(atom, amount)| {
            let label = atom.isotope.map_or_else(
                || atom.element.symbol().to_owned(),
                |mass| format!("[{mass}]{}", atom.element.symbol()),
            );
            format!(
                "{{\"atom\":{},\"moles\":{}}}",
                string(&label),
                string(&amount.to_string())
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let mass_bins = totals
        .mass_bins_kg
        .iter()
        .map(|(species, value)| {
            format!(
                "{{\"species\":{},\"kg\":{}}}",
                string(species),
                string(&value.to_string())
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        "{{\"species\":[{species}],\"inventory\":[{entries}],\"water\":{water},\"residue\":[{residue}],\"network_topology\":{topology},\"composition\":{{\"atom_moles\":[{atoms}],\"charge_moles\":{},\"nonreacting_mass_bins\":[{mass_bins}]}}}}",
        string(&totals.charge_moles.to_string())
    ))
}

fn topology_json(report: &HistoryScissionSolution) -> Result<String> {
    let initial = report.initial();
    let mapping = report.mapping();
    let scission = report.network();
    let surviving = scission.surviving_network();
    let regime = match surviving.regime() {
        NetworkRegime::NoGel => "no-gel",
        NetworkRegime::CrossesGel => "crosses-gel",
        NetworkRegime::GelThroughout => "gel-throughout",
    };
    let sol = surviving.sol_fraction();
    let strands = surviving.strand_mol();
    let junctions = surviving.junction_mol();
    let phantom = surviving.phantom_strand_mol();
    let reverse_gel = match scission.reverse_gel() {
        ReverseGelPoint::NoInitialNetwork => "{\"kind\":\"no-initial-network\"}".into(),
        ReverseGelPoint::Threshold {
            fraction,
            exact_fraction,
            includes_initial_no_network,
        } => format!(
            "{{\"kind\":\"conditional-threshold\",\"lost_fraction\":{},\"exact_lost_fraction\":{},\"includes_initial_no_network\":{includes_initial_no_network}}}",
            float_interval_json(fraction.lo(), fraction.hi())?,
            exact_fraction.map_or_else(|| "null".into(), |value| string(&value.to_string()))
        ),
    };
    let contributions = report.contributions().iter().map(|contribution| {
        let direction = match contribution.direction { Direction::Forward => "forward", Direction::Reverse => "reverse" };
        // Full terms already occur in the booked transition and original input.
        // Keep references here to avoid repeating every mechanism at every state.
        format!(
            "{{\"step\":{},\"transition_id\":{},\"mechanism_id\":{},\"mechanism_source\":{},\"direction\":{},\"signed_extent_mol\":{},\"lost_bond_mol\":{},\"selected_law\":{}}}",
            contribution.step, string(&contribution.transition_id), string(&contribution.mechanism.id), string(&contribution.mechanism.source), string(direction), string(&contribution.signed_extent_mol.to_string()), string(&contribution.lost_bond_mol.to_string()), law_json(&contribution.law)
        )
    }).collect::<Vec<_>>().join(",");
    Ok(format!(
        "{{\"model\":\"uniform independent deletion of initially formed A-B bonds\",\"scope\":\"topology on the INITIAL precursor basis; original masses are not reconciled from partial group formulas; no extracted-mass, mechanics or lifetime claim\",\"network\":{},\"population\":{},\"intact_group\":{},\"mapping_source\":{},\"topology_premise\":{},\"initial_conversion_a\":{{\"value\":{},\"kind\":\"Specification\",\"source\":{}}},\"initial_conversion_b\":{},\"initial_precursor_mass_g\":{},\"initial_precursors\":{{\"a\":{},\"b\":{}}},\"initial_bond_mol\":{},\"lost_bond_mol\":{},\"remaining_bond_mol\":{},\"lost_fraction\":{},\"occupied_bond_probability_a\":{},\"occupied_bond_probability_b\":{},\"gel_regime\":{},\"sol_fraction_initial_precursor_mass_basis\":{},\"strand_mol_initial_precursor_basis\":{},\"junction_mol_initial_precursor_basis\":{},\"phantom_strand_mol_initial_precursor_basis\":{},\"reverse_gel\":{reverse_gel},\"cleavage_contributions\":[{contributions}]}}",
        string(mapping.network()),
        string(mapping.population().as_str()),
        string(mapping.intact_group()),
        string(mapping.source()),
        string(mapping.topology_premise()),
        string(&initial.conversion_a().bounds().lo().to_string()),
        string(initial.conversion_a().source()),
        rational_interval_json(initial.conversion_b()),
        string(&initial.total_mass_g().to_string()),
        network_species_json(initial.a()),
        network_species_json(initial.b()),
        string(&report.initial_intact_mol().to_string()),
        string(&report.lost_bond_mol().to_string()),
        string(&report.current_intact_mol().to_string()),
        string(&report.scission_fraction().to_string()),
        rational_interval_json(scission.occupied_bond_probability_a()),
        rational_interval_json(scission.occupied_bond_probability_b()),
        string(regime),
        float_interval_json(sol.lo(), sol.hi())?,
        float_interval_json(strands.lo(), strands.hi())?,
        float_interval_json(junctions.lo(), junctions.hi())?,
        float_interval_json(phantom.lo(), phantom.hi())?
    ))
}

fn network_species_json(populations: &[NetworkSpecies]) -> String {
    let rows = populations
        .iter()
        .map(|population| {
            format!(
                "{{\"name\":{},\"functionality\":{},\"amount_mol\":{},\"mass_g\":{}}}",
                string(population.name()),
                population.functionality(),
                string(&population.amount_mol().to_string()),
                string(&population.mass_g().to_string())
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("[{rows}]")
}

fn rational_interval_json(interval: RationalInterval) -> String {
    format!(
        "{{\"lo\":{},\"hi\":{}}}",
        string(&interval.lo().to_string()),
        string(&interval.hi().to_string())
    )
}

fn float_interval_json(lo: f64, hi: f64) -> Result<String> {
    if !lo.is_finite() || !hi.is_finite() || lo > hi {
        return Err(Refusal::new(
            RefusalCode::NonFinite,
            "topology output lacks a finite ordered interval",
            "Check the supplied network's model domain and the numerical enclosure before reporting topology.",
        ));
    }
    Ok(format!("{{\"lo\":{lo},\"hi\":{hi}}}"))
}

/// What the declared reactions and bindings conserve. An analysis that refuses does not undo the closed ledger.
fn structure_json(state: &MigrantState, actions: &[HistoryAction]) -> String {
    let transitions = actions.iter().filter_map(|action| match action {
        HistoryAction::Transition(transition, _) => Some(transition),
        HistoryAction::ExtentLimit { .. } | HistoryAction::Plateau { .. } => None,
    });
    let structure = match reaction_structure(state.inventory(), transitions) {
        Ok(Some(structure)) => structure,
        Ok(None) => return "null".into(),
        Err(error) => {
            return format!(
                "{{\"refusal\":{},\"reason\":{}}}",
                string(error.code.as_str()),
                string(&error.reason)
            );
        }
    };
    let laws: Vec<String> = structure
        .conservation_laws()
        .iter()
        .map(|law| {
            let terms: Vec<String> = structure
                .species()
                .iter()
                .zip(law)
                .filter(|(_, weight)| **weight != 0)
                .map(|(species, weight)| format!("{}:\"{weight}\"", string(species)))
                .collect();
            format!("{{{}}}", terms.join(","))
        })
        .collect();
    let verdict = match structure.mass_action_verdict() {
        MassActionVerdict::OnePositiveEquilibrium => "one-positive-equilibrium",
        MassActionVerdict::NoPositiveEquilibrium => "no-positive-equilibrium",
        MassActionVerdict::NotDecided => "not-decided",
    };
    format!(
        "{{\"scope\":\"declared reactions and bindings; transfers excluded\",\"conserved_totals\":[{}],\"complexes\":{},\"linkage_classes\":{},\"rank\":{},\"deficiency\":{},\"weakly_reversible\":{},\"verdict\":\"{verdict}\",\"kinetics_premise\":\"mass-action\"}}",
        laws.join(","),
        structure.complexes(),
        structure.linkage_classes(),
        structure.rank(),
        structure.deficiency(),
        structure.weakly_reversible()
    )
}

fn balance_json(report: &BalanceReport) -> String {
    let rows = report.rows.iter().map(|row| format!(
        "{{\"species\":{},\"location\":{},\"initial\":{},\"current\":{},\"transfer_delta\":{},\"binding_delta\":{},\"reaction_delta\":{},\"residual\":{}}}",
        string(&row.species), string(&location_name(&row.location)), amount_json(row.initial), amount_json(row.current), amount_json(row.transfer_delta), amount_json(row.binding_delta), amount_json(row.reaction_delta), amount_json(row.residual)
    )).collect::<Vec<_>>().join(",");
    format!("[{rows}]")
}

fn envelope(run: &str, stage: &str, payload: &str, elapsed_ms: u128) -> String {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs());
    let inputs = input_reference(Some(run));
    format!(
        "{{\"schema\":\"fchem.migrant-ledger.result.v1\",\"ts\":{ts},\"run\":{},\"bead\":\"BD-354\",\"journey\":null,\"stage\":{},\"crate\":\"fchem-durability\",\"git_rev\":{},\"inputs\":{inputs},\"outcome\":\"accepted\",\"refusal\":null,\"colour\":\"Estimated\",\"authority\":\"unadmitted\",\"grants\":[],\"policy\":\"declared extents; no kinetics inferred; no measured evidence created\",\"budget\":{{\"max_input_bytes\":{MAX_INPUT_BYTES},\"max_steps\":{MAX_STEPS}}},\"elapsed_ms\":{elapsed_ms},\"payload\":{payload}}}",
        string(run),
        string(stage),
        string(option_env!("FCHEM_GIT_REV").unwrap_or("unknown"))
    )
}

fn refused(
    error: Refusal,
    run: Option<&str>,
    step: Option<usize>,
    action_index: Option<usize>,
    elapsed_ms: u128,
) -> CliOutcome {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs());
    // A failed initial coupling has no accepted input-stage record to refer to.
    // Query failures have an action index, but do not invent a physical step.
    let inputs = if step.is_some() || action_index.is_some() {
        input_reference(run)
    } else {
        "null".into()
    };
    let actions = error
        .next_actions
        .iter()
        .map(|action| string(action))
        .collect::<Vec<_>>()
        .join(",");
    CliOutcome {
        output: format!(
            "{{\"schema\":\"fchem.migrant-ledger.result.v1\",\"ts\":{ts},\"run\":{},\"bead\":\"BD-354\",\"journey\":null,\"stage\":\"refusal\",\"crate\":\"fchem-durability\",\"git_rev\":{},\"inputs\":{inputs},\"step\":{},\"action_index\":{},\"outcome\":\"refused\",\"refusal\":{{\"code\":{},\"reason\":{},\"next_actions\":[{actions}]}},\"colour\":\"Estimated\",\"authority\":\"unadmitted\",\"grants\":[],\"policy\":\"declared extents; no kinetics inferred; no measured evidence created\",\"budget\":{{\"max_input_bytes\":{MAX_INPUT_BYTES},\"max_steps\":{MAX_STEPS}}},\"elapsed_ms\":{elapsed_ms}}}",
            run.map_or_else(|| "null".into(), string),
            string(option_env!("FCHEM_GIT_REV").unwrap_or("unknown")),
            step.map_or_else(|| "null".into(), |step| step.to_string()),
            action_index.map_or_else(|| "null".into(), |index| index.to_string()),
            string(error.code.as_str()),
            string(&error.reason)
        ),
        exit_code: 2,
        checkpoint: None,
    }
}

fn input_reference(run: Option<&str>) -> String {
    run.map_or_else(
        || "null".into(),
        |run| {
            format!(
                "{{\"run\":{},\"record_stage\":\"input\",\"document_field\":\"payload.document\"}}",
                string(run)
            )
        },
    )
}

/// JSON string escaping; the example has no serializer or network dependency.
pub(super) fn string(value: &str) -> String {
    use std::fmt::Write;
    let mut output = String::with_capacity(value.len() + 2);
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character <= '\u{1f}' => {
                let _ = write!(output, "\\u{:04x}", character as u32);
            }
            character => output.push(character),
        }
    }
    output.push('"');
    output
}

const HELP: &str = r#"Pipe-delimited rows, whitespace trimmed; blank lines and whole-line # comments ignored. Fields cannot contain |. All declarations precede all transitions and queries. At most 512 total actions (transitions plus queries) are accepted. Omitted legal species/location entries mean declared zero. Amounts are exact integers, decimals or fractions, in mol or kg (not mmol). Locations: bulk, surface, wipe, counterface, medium, vapour, network:NAME. Bound groups occupy their declared network only; mass bins cannot react or bind. Every supplied mechanism is validated, including unused ones.
schema | fchem.migrant-ledger.v1
run | RUN_ID
molecule | ID | FORMULA | SOURCE
bound | ID | FORMULA | NETWORK | SOURCE
mass | ID | DESCRIPTION | SOURCE
amount | SPECIES | LOCATION | mol/kg | VALUE
water | WATER_SPECIES_ID
network | NETWORK_ID | INITIAL_CONVERSION_A_EXACT_POINT | SOURCE
network-a/network-b | POPULATION_NAME | FUNCTIONALITY_U32 | AMOUNT_MOL | MASS_G
bond-population | formed-ab/precursor-internal/pendant | INTACT_GROUP_ID | MAPPING_SOURCE | UNIFORM_INDEPENDENT_PREMISE
plateau-state | CARD_ID | NETWORK_ID | AFTER_PHYSICAL_STEPS | DAMAGED_PHASE_SCOPE | SOURCE | DRY_REFERENCE_PREMISE
plateau-volume | CARD_ID | LOW_M3 | HIGH_M3 | KIND | SOURCE
plateau-dry-mass | CARD_ID | LOW_G | HIGH_G | KIND | SOURCE | SAME_POPULATION_MAPPING
plateau-domain | CARD_ID | LOW_K | HIGH_K | LOW_HZ | HIGH_HZ | SOURCE
plateau-tg | CARD_ID | LOW_K | HIGH_K | MEASURED_METHOD | MEASUREMENT_SOURCE
plateau-use | CARD_ID | LOW_K | HIGH_K | KIND | SOURCE | LOW_HZ | HIGH_HZ | POSITIVE_MARGIN_K
law | LAW_ID | SOURCE | FORWARD_SEMANTICS
reverse-law | LAW_ID | SOURCE | REVERSE_SEMANTICS
irreversible | LAW_ID | REASON
mechanism | MECHANISM_ID | SOURCE
term | MECHANISM_ID | SPECIES | LOCATION | SIGNED_COEFFICIENT
extent-limit | QUERY_ID | MECHANISM_ID
plateau | QUERY_ID | CARD_ID
sorption/desorption/extraction/wipe/counterface/surface-migration | STEP_ID | SPECIES | FROM | TO | mol/kg | AMOUNT | BOUNDARY | LAW_ID | forward/reverse
evaporation | STEP_ID | SPECIES | FROM | vapour | mol/kg | AMOUNT | BOUNDARY | LAW_ID | forward/reverse | VOLATILITY_SOURCE | FACE_MASS_TRANSFER_SOURCE
reaction/binding | STEP_ID | MECHANISM_ID | EXTENT_MOL | LAW_ID | forward/reverse
damage | STEP_ID | crazing/extraction-voids/plasticizer-loss | DESCRIPTION | SOURCE | LAW_ID | forward/reverse
Use exactly one reverse-law or irreversible row per law. Sorption/desorption require reverse laws; damage requires irreversibility. Declared reverse applies the opposite signed extent of the same transition. Reaction and binding extents are nonnegative mol before direction is applied. An extent-limit query reports the current maximum forward extent in the original coefficient scale and every tied species/location; it applies nothing, consumes no physical step and grants no reverse permission. An optional network requires both precursor families and one explicit bond-population mapping. Only uniformly independently deleted initially formed A-B edges are supported; precursor-internal and pendant mappings refuse. The intact group must occupy that named network and its initial mol must equal the exact initial formed A-B bond count. Original chemical conversion and precursor basis stay unchanged while occupied connectivity falls. An optional plateau card requires state, volume, domain, measured Tg and use rows; dry mass is optional and independently mapped. KIND is specification, measurement, illustrative or derived. All supplied cards are validated. A plateau query is read-only, requires its exact physical-history position, and reports only the existing permanent affine/phantom shear members on the declared damaged dry reference. Full temperature/frequency ranges must fit the declared applicability, and use temperature must be strictly above measured Tg plus margin. No rates, exposure lifetimes or tack are inferred. Examples/inputs includes network-plateau.ledger."#;
