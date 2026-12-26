//! User-authored reaction history followed by continuing passive molar transport.

mod history;
mod phases;

use super::migrant_ledger as ledger_command;

use std::collections::BTreeMap;
use std::io;
use std::process::ExitCode;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_durability::{
    CheckpointTransport, CheckpointTransportEvolution, InventoryAmount, Location, MigrantState,
    Rational, Refusal, RefusalCode, Result, RetainedLocation,
};
use fchem_elements::RationalInterval;
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::model::MAX_FILM_CELLS;
use fchem_rung_meso::film_migration::molar::{
    MolarBoundary, MolarDiffusion, MolarFilmProblem, MolarGridError, MolarProfile,
    MolarSpeciesInput, MolarTimeControl,
};
use fchem_rung_meso::film_migration::{FilmGeometry, FilmReservoir, SelectedCoefficient};
use fchem_rung_meso::migration::FixedDomain;
use fchem_rung_network::digits;

pub struct CliOutcome {
    pub output: String,
    pub exit_code: u8,
}

fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::SourceUnresolved,
        reason,
        "Supply a bounded fchem.molar-film.v1 transport document and an accepted fchem.migrant-ledger.v1 history. Every positive checkpoint entry needs an exact mobile binding or explicit retain declaration. Use --help for the sourced input schema.",
    )
}

/// Run this command on the arguments of the process and print its record.
pub fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .take(6)
        .map(|a| {
            a.into_string()
                .map_err(|_| invalid("arguments must be UTF-8"))
        })
        .collect::<Result<Vec<_>>>();
    let result = match args {
        Ok(args) => execute(&args),
        Err(error) => refused(error, None, ""),
    };
    println!("{}", result.output);
    ExitCode::from(result.exit_code)
}

fn read(path: &str) -> Result<String> {
    if path == "-" {
        ledger_command::read_document(io::stdin().lock())
    } else {
        std::fs::File::open(path)
            .map_err(|e| invalid(format!("cannot open input: {e}")))
            .and_then(ledger_command::read_document)
    }
}

pub fn execute(args: &[String]) -> CliOutcome {
    if args.len() == 1 && matches!(args[0].as_str(), "--help" | "-h") {
        return CliOutcome {
            output: format!(
                "{{\"schema\":\"fchem.migrant-film.help.v1\",\"usage\":{},\"format\":{}}}",
                string("migrant_film --ledger PATH|- --transport PATH|-"),
                string(HELP)
            ),
            exit_code: 0,
        };
    }
    if args.len() != 4
        || args[0] != "--ledger"
        || args[2] != "--transport"
        || args[1].len() > 4096
        || args[3].len() > 4096
        || (args[1] == "-" && args[3] == "-")
    {
        return refused(
            invalid("expected --ledger PATH|- --transport PATH|- with at most one stdin input"),
            None,
            "",
        );
    }
    match read(&args[1]).and_then(|ledger| Ok((ledger, read(&args[3])?))) {
        Ok((ledger, transport)) => execute_documents(&ledger, &transport),
        Err(error) => refused(error, None, ""),
    }
}

/// Exactly the native parser and solver path, with no implicit fixture.
pub fn execute_documents(ledger: &str, transport: &str) -> CliOutcome {
    let accepted = ledger_command::execute_document(ledger);
    let Some(checkpoint) = accepted.checkpoint() else {
        return CliOutcome {
            output: accepted.output,
            exit_code: accepted.exit_code,
        };
    };
    let prepared = match parse_transport(transport, checkpoint) {
        Ok(prepared) => prepared,
        Err(error) => return refused(error, Some(transport), &accepted.output),
    };
    match prepared
        .binding
        .evolve(prepared.duration_s, &prepared.control)
    {
        Ok(result) => {
            let preceding = format!(
                "{}\n{}",
                accepted.output,
                report(&prepared.run, transport, &result)
            );
            if prepared.history.is_empty() {
                return CliOutcome {
                    output: preceding,
                    exit_code: 0,
                };
            }
            match history::execute(&result, &prepared.history) {
                Ok(final_state) => CliOutcome {
                    output: format!(
                        "{preceding}\n{}",
                        history::report(&prepared.run, &final_state)
                    ),
                    exit_code: 0,
                },
                Err(error) => refused(error, Some(transport), &preceding),
            }
        }
        Err(error) => refused(error, Some(transport), &accepted.output),
    }
}

struct Prepared {
    run: String,
    binding: CheckpointTransport,
    duration_s: Rational,
    control: MolarTimeControl,
    history: Vec<history::Action>,
}

struct DiffusionRow {
    support: QuantityInput,
    selected: Rational,
    temperature: RationalInterval,
    concentration: RationalInterval,
    source: String,
}

fn once<T>(slot: &mut Option<T>, value: T, name: &str) -> Result<()> {
    if slot.replace(value).is_some() {
        return Err(invalid(format!("duplicate {name} declaration")));
    }
    Ok(())
}
fn insert<K: Ord, V>(map: &mut BTreeMap<K, V>, key: K, value: V, name: &str) -> Result<()> {
    if map.insert(key, value).is_some() {
        return Err(invalid(format!("duplicate {name} declaration")));
    }
    Ok(())
}
fn needed<T>(value: Option<T>, name: &str) -> Result<T> {
    value.ok_or_else(|| invalid(format!("missing {name} declaration")))
}
fn fields(row: &[&str], n: usize) -> Result<()> {
    if row.len() != n || row.iter().any(|x| x.is_empty()) {
        return Err(invalid(format!(
            "{} requires {n} nonempty fields",
            row.first().unwrap_or(&"row")
        )));
    }
    Ok(())
}
fn q(value: &str) -> Result<Rational> {
    value.parse()
}

/// Ask when the film is thicker than 1 cm. A thickness in µm or mm would be read as metres. Then almost nothing gets
/// through, and the answer looks as if the film held everything back.
fn in_metres(thickness: Rational) -> Result<Rational> {
    if thickness > Rational::new(1, 100)? {
        let part = |of: i128| thickness.checked_div(Rational::integer(of));
        let (from_um, from_mm) = (part(1_000_000)?, part(1000)?);
        return Err(Refusal::new(
            RefusalCode::NetworkDomain,
            format!(
                "geometry: THICKNESS_M is {thickness} m, and this command takes a film up to 1/100 m"
            ),
            format!(
                "Give the thickness in metres. {thickness} µm is {from_um} m, and {thickness} mm is {from_mm} m."
            ),
        ));
    }
    Ok(thickness)
}

/// Ask when a temperature is below 150 K, which is most often in °C. `row` starts the line that gives it.
fn in_kelvin(row: &str, temperature: Rational) -> Result<Rational> {
    if temperature < Rational::integer(150) {
        let kelvin = temperature.checked_add(Rational::new(27315, 100)?)?;
        let (celsius, kelvin) = (digits(temperature), digits(kelvin));
        return Err(Refusal::new(
            RefusalCode::NetworkDomain,
            format!(
                "{row}: TEMPERATURE_K is {celsius} K, and this command takes a film from 150 K on"
            ),
            format!("Give every temperature in kelvin. {celsius} °C is {kelvin} K."),
        ));
    }
    Ok(temperature)
}
fn sourced(lo: &str, hi: &str, kind: &str, source: &str) -> Result<QuantityInput> {
    let bounds = RationalInterval::new(q(lo)?, q(hi)?)?;
    match kind {
        "specification" => QuantityInput::specified(bounds, source),
        "measurement" => QuantityInput::measured(bounds, source),
        "illustrative" => QuantityInput::illustrative(bounds, source),
        _ => Err(invalid(
            "quantity kind must be specification, measurement or illustrative",
        )),
    }
}
fn coefficient(value: &str, kind: &str, source: &str) -> Result<SelectedCoefficient> {
    SelectedCoefficient::new(
        sourced(value, value, kind, source)?,
        q(value)?,
        "explicit point coefficient in this transport document".into(),
    )
}
fn molar_diffusion_spec() -> Result<DiffusionSpec> {
    DiffusionSpec::new(
        DiffusionKind::FickMutual,
        FluxFrame::Polymer,
        ConcentrationBasis::MolesPerCurrentVolume,
        ["T", "c", "state"]
            .into_iter()
            .map(|axis| AxisId::new(axis).ok_or_else(|| invalid("invalid fixed diffusion axis")))
            .collect::<Result<Vec<_>>>()?,
    )
    .map_err(|error| {
        Refusal::new(
            RefusalCode::DiffusionKind,
            error.reason,
            "Declare molar mutual diffusion with its polymer frame and complete T/c/state dependence.",
        )
    })
}

fn face(value: &str) -> Result<usize> {
    match value {
        "substrate" => Ok(0),
        "top" => Ok(1),
        _ => Err(invalid("face must be substrate or top")),
    }
}
fn receiver(value: &str) -> Result<FilmReservoir> {
    match value {
        "surface" => Ok(FilmReservoir::Surface),
        "counterface" => Ok(FilmReservoir::Counterface),
        "medium" => Ok(FilmReservoir::ExternalMedium),
        "vapour" => Ok(FilmReservoir::Vapour),
        _ => Err(invalid(
            "receiver must be a checkpoint surface, counterface, medium or vapour reservoir",
        )),
    }
}
fn location(value: &str) -> Result<Location> {
    match value {
        "bulk" => Ok(Location::Bulk),
        "surface" => Ok(Location::Surface),
        "wipe" => Ok(Location::Wipe),
        "counterface" => Ok(Location::Counterface),
        "medium" => Ok(Location::Medium),
        "vapour" => Ok(Location::Vapour),
        value if value.starts_with("network:") && value.len() > 8 => {
            Ok(Location::Network(value[8..].into()))
        }
        _ => Err(invalid("unknown retained inventory location")),
    }
}

fn parse_transport(text: &str, checkpoint: &MigrantState) -> Result<Prepared> {
    if text.len() > ledger_command::MAX_INPUT_BYTES {
        return Err(invalid("transport document exceeds 256 KiB"));
    }
    let (initial, history) = history::split_and_parse(text)?;
    let (mut schema, mut run, mut source, mut geometry, mut kinematics) =
        (None, None, None, None, None);
    let (mut duration, mut control, mut nonreacting, mut independent) = (None, None, None, None);
    let mut profiles = BTreeMap::<String, (MolarProfile, String)>::new();
    let mut diffusions = BTreeMap::<String, DiffusionRow>::new();
    let mut gammas = BTreeMap::<String, QuantityInput>::new();
    let mut boundaries = BTreeMap::<(String, usize), MolarBoundary>::new();
    let mut retained = Vec::new();
    for (index, line) in initial.lines().enumerate() {
        if index >= 4096 || line.len() > 8192 {
            return Err(invalid("transport input exceeds its line/count bound"));
        }
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<_> = line.split('|').map(str::trim).collect();
        match f[0] {
            "schema" => {
                fields(&f, 2)?;
                if f[1] != "fchem.molar-film.v1" {
                    return Err(invalid("unsupported transport schema"));
                }
                once(&mut schema, (), "schema")?;
            }
            "run" => {
                fields(&f, 2)?;
                once(&mut run, f[1].to_owned(), "run")?;
            }
            "source" => {
                fields(&f, 2)?;
                once(&mut source, f[1].to_owned(), "source")?;
            }
            "nonreacting" => {
                fields(&f, 2)?;
                once(&mut nonreacting, f[1].to_owned(), "nonreacting premise")?;
            }
            "independent-transport" => {
                fields(&f, 2)?;
                once(
                    &mut independent,
                    f[1].to_owned(),
                    "independent transport premise",
                )?;
            }
            "duration" => {
                fields(&f, 2)?;
                once(&mut duration, q(f[1])?, "duration")?;
            }
            "geometry" => {
                fields(&f, 7)?;
                let cells = f[3]
                    .parse::<usize>()
                    .map_err(|_| invalid("cell count must be an integer"))?;
                let (thickness, temperature) = (in_metres(q(f[2])?)?, in_kelvin(f[0], q(f[4])?)?);
                once(
                    &mut geometry,
                    (
                        q(f[1])?,
                        thickness,
                        cells,
                        temperature,
                        f[5].to_owned(),
                        f[6].to_owned(),
                    ),
                    "geometry",
                )?;
            }
            "fixed-domain" => {
                fields(&f, 6)?;
                once(
                    &mut kinematics,
                    FixedDomain::new(
                        q(f[1])?,
                        RationalInterval::new(q(f[2])?, q(f[3])?)?,
                        q(f[4])?,
                        f[5].into(),
                    )?,
                    "fixed-domain",
                )?;
            }
            "control" => {
                fields(&f, 8)?;
                let number = |i: usize| {
                    f[i].parse::<f64>()
                        .map_err(|_| invalid("numerical controls must be finite numbers"))
                };
                let attempts = f[7]
                    .parse()
                    .map_err(|_| invalid("attempt count must be an integer"))?;
                once(
                    &mut control,
                    MolarTimeControl::new(
                        number(1)?,
                        number(2)?,
                        number(3)?,
                        number(4)?,
                        number(5)?,
                        number(6)?,
                        attempts,
                    )?,
                    "control",
                )?;
            }
            "mobile" => {
                fields(&f, 5)?;
                let profile = match f[2] {
                    "uniform" => MolarProfile::Uniform {
                        total_mol: q(f[3])?,
                    },
                    "cells" => {
                        let values: Vec<_> = f[3].split(',').collect();
                        if values.len() > 256 {
                            return Err(invalid("a molar profile exceeds 256 cells"));
                        }
                        MolarProfile::CellAmounts(
                            values
                                .into_iter()
                                .map(|n| q(n.trim()))
                                .collect::<Result<_>>()?,
                        )
                    }
                    _ => return Err(invalid("mobile profile must be uniform or cells")),
                };
                insert(
                    &mut profiles,
                    f[1].into(),
                    (profile, f[4].into()),
                    "mobile profile",
                )?;
            }
            "diffusion" => {
                fields(&f, 15)?;
                if f[2] != "fick-mutual" || f[3] != "polymer" || f[4] != "moles-per-current-volume"
                {
                    return Err(Refusal::new(
                        RefusalCode::DiffusionKind,
                        "this command requires fick-mutual / polymer / moles-per-current-volume",
                        "Supply the stated molar diffusion semantics; mass, self/tracer and other flux frames are not converted implicitly.",
                    ));
                }
                insert(
                    &mut diffusions,
                    f[1].into(),
                    DiffusionRow {
                        support: sourced(f[5], f[6], f[12], f[13])?,
                        selected: q(f[7])?,
                        temperature: RationalInterval::new(q(f[8])?, q(f[9])?)?,
                        concentration: RationalInterval::new(q(f[10])?, q(f[11])?)?,
                        source: f[14].into(),
                    },
                    "diffusion",
                )?;
            }
            "gamma" => {
                fields(&f, 6)?;
                insert(
                    &mut gammas,
                    f[1].into(),
                    sourced(f[2], f[3], f[4], f[5])?,
                    "gamma",
                )?;
            }
            "sealed" | "sink" | "partition" | "evaporating" => {
                let (id, face, boundary) = parse_boundary(&f)?;
                insert(&mut boundaries, (id, face), boundary, "face")?;
            }
            "retain" => {
                fields(&f, 4)?;
                retained.push(RetainedLocation {
                    species: f[1].into(),
                    location: location(f[2])?,
                    reason: f[3].into(),
                });
            }
            _ => {
                return Err(invalid(format!(
                    "unknown transport row {:?} at line {}",
                    f[0],
                    index + 1
                )));
            }
        }
    }
    needed(schema, "schema")?;
    let (area, thickness, cells, temperature, state, geometry_source) =
        needed(geometry, "geometry")?;
    let geometry = FilmGeometry::new(
        area,
        thickness,
        cells,
        temperature,
        state.clone(),
        needed(kinematics, "fixed-domain")?,
        geometry_source,
    )?;
    let mut species = Vec::with_capacity(profiles.len());
    for (id, (profile, selection_source)) in profiles {
        let d = needed(diffusions.remove(&id), &format!("diffusion for {id}"))?;
        let diffusion = MolarDiffusion::new(
            molar_diffusion_spec()?,
            d.support,
            d.temperature,
            d.concentration,
            state.clone(),
            d.source,
        )?;
        species.push(MolarSpeciesInput {
            id: id.clone(),
            profile,
            diffusion,
            diffusivity_m2_s: d.selected,
            gamma: needed(gammas.remove(&id), &format!("Gamma for {id}"))?,
            substrate: needed(
                boundaries.remove(&(id.clone(), 0)),
                &format!("substrate face for {id}"),
            )?,
            top: needed(
                boundaries.remove(&(id.clone(), 1)),
                &format!("top face for {id}"),
            )?,
            source: selection_source,
        });
    }
    if !diffusions.is_empty() || !gammas.is_empty() || !boundaries.is_empty() {
        return Err(invalid(
            "transport properties or boundaries reference an undeclared mobile species",
        ));
    }
    let problem = MolarFilmProblem::new(
        geometry,
        species,
        needed(source, "source")?,
        needed(nonreacting, "nonreacting premise")?,
        needed(independent, "independent transport premise")?,
    )?;
    Ok(Prepared {
        run: needed(run, "run")?,
        binding: CheckpointTransport::new(checkpoint, problem, retained)?,
        duration_s: needed(duration, "duration")?,
        control: needed(control, "control")?,
        history,
    })
}

fn parse_boundary(f: &[&str]) -> Result<(String, usize, MolarBoundary)> {
    let boundary = match f[0] {
        "sealed" => {
            fields(f, 4)?;
            MolarBoundary::Sealed {
                source: f[3].into(),
            }
        }
        "sink" => {
            fields(f, 6)?;
            MolarBoundary::PerfectSink {
                reservoir: receiver(f[3])?,
                initial_mol: q(f[4])?,
                source: f[5].into(),
            }
        }
        "partition" => {
            fields(f, 10)?;
            MolarBoundary::Partition {
                reservoir: receiver(f[3])?,
                volume_m3: q(f[4])?,
                initial_mol: q(f[5])?,
                partition: coefficient(f[6], f[8], f[9])?,
                transfer_m_s: coefficient(f[7], f[8], f[9])?,
                source: f[9].into(),
            }
        }
        "evaporating" => {
            fields(f, 8)?;
            MolarBoundary::Evaporating {
                initial_mol: q(f[3])?,
                transfer_m_s: coefficient(f[4], f[6], f[7])?,
                ambient_concentration_mol_m3: q(f[5])?,
                source: f[7].into(),
            }
        }
        _ => {
            return Err(invalid(
                "expected a sealed, sink, partition or evaporating face row",
            ));
        }
    };
    Ok((f[1].into(), face(f[2])?, boundary))
}

fn quantity(input: &QuantityInput, unit: &str) -> String {
    format!(
        "{{\"lo\":{},\"hi\":{},\"unit\":{},\"kind\":{},\"source\":{}}}",
        string(&input.bounds().lo().to_string()),
        string(&input.bounds().hi().to_string()),
        string(unit),
        string(&format!("{:?}", input.kind())),
        string(input.source())
    )
}
fn coefficient_json(value: &SelectedCoefficient, unit: &str) -> String {
    format!(
        "{{\"support\":{},\"selected\":{},\"selection_source\":{}}}",
        quantity(value.support(), unit),
        string(&value.selected().to_string()),
        string(value.source())
    )
}
fn role_name(role: FilmReservoir) -> &'static str {
    match role {
        FilmReservoir::Substrate => "substrate",
        FilmReservoir::Surface => "surface",
        FilmReservoir::Counterface => "counterface",
        FilmReservoir::ExternalMedium => "medium",
        FilmReservoir::Vapour => "vapour",
    }
}
fn boundary_json(boundary: &MolarBoundary) -> String {
    match boundary {
        MolarBoundary::Sealed { source } => {
            format!("{{\"kind\":\"sealed\",\"source\":{}}}", string(source))
        }
        MolarBoundary::PerfectSink {
            reservoir,
            initial_mol,
            source,
        } => format!(
            "{{\"kind\":\"perfect-sink\",\"reservoir\":{},\"initial_mol\":{},\"source\":{}}}",
            string(role_name(*reservoir)),
            string(&initial_mol.to_string()),
            string(source)
        ),
        MolarBoundary::Partition {
            reservoir,
            volume_m3,
            initial_mol,
            partition,
            transfer_m_s,
            source,
        } => format!(
            "{{\"kind\":\"partition\",\"reservoir\":{},\"volume_m3\":{},\"initial_mol\":{},\"partition_reservoir_over_film\":{},\"transfer_m_s\":{},\"source\":{}}}",
            string(role_name(*reservoir)),
            string(&volume_m3.to_string()),
            string(&initial_mol.to_string()),
            coefficient_json(partition, "1"),
            coefficient_json(transfer_m_s, "m/s"),
            string(source)
        ),
        MolarBoundary::Evaporating {
            initial_mol,
            transfer_m_s,
            ambient_concentration_mol_m3,
            source,
        } => format!(
            "{{\"kind\":\"linear-evaporation\",\"reservoir\":\"vapour\",\"initial_mol\":{},\"transfer_m_s\":{},\"ambient_concentration_mol_m3\":{},\"source\":{}}}",
            string(&initial_mol.to_string()),
            coefficient_json(transfer_m_s, "m/s"),
            string(&ambient_concentration_mol_m3.to_string()),
            string(source)
        ),
    }
}
fn floats(values: &[f64]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    )
}
fn rationals(values: &[Rational]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|v| string(&v.to_string()))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn grid_error_json(error: &MolarGridError) -> String {
    let length = error
        .diffusion_length_cells()
        .map_or_else(|| "null".into(), |v| v.to_string());
    let recommended = error
        .recommended_cells()
        .map_or_else(|| "null".into(), |n| n.to_string());
    format!(
        concat!(
            "{{\"method\":\"richardson-2n\",\"refined_cells\":{},\"bulk_error_mol\":{},\"substrate_error_mol\":{},\"top_error_mol\":{},",
            "\"face_net_transfer_errors_mol\":{},\"relative_transfer_error\":{},\"diffusion_length_cells\":{},\"resolved\":{},\"recommended_cells\":{}}}"
        ),
        error.refined_cells(),
        error.bulk_mol(),
        error.substrate_mol(),
        error.top_mol(),
        floats(&error.face_net_transfers_mol()),
        error.relative_transfer_error(),
        length,
        error.resolved(),
        recommended,
    )
}

fn grid_warning(id: &str, error: &MolarGridError) -> Option<String> {
    if error.resolved() {
        return None;
    }
    let pct = error.relative_transfer_error() * 100.0;
    let length = error
        .diffusion_length_cells()
        .map_or_else(|| "n/a".into(), |v| format!("{v:.2}"));
    let advice = match error.recommended_cells() {
        Some(n) if n > MAX_FILM_CELLS => {
            format!("needs about {n} cells (exceeds the {MAX_FILM_CELLS}-cell cap)")
        }
        Some(n) => format!("use at least {n} cells (limit {MAX_FILM_CELLS})"),
        None => format!("increase cells (limit {MAX_FILM_CELLS})"),
    };
    Some(format!(
        "{id}: spatial grid error is {pct:.2}% of transfer (sqrt(D*t)/dx = {length}); {advice}"
    ))
}

fn report(run: &str, document: &str, result: &CheckpointTransportEvolution) -> String {
    let binding = result.binding();
    let model = binding.problem();
    let geometry = model.geometry();
    let kinematics = geometry.kinematics();
    let mut warnings = Vec::new();
    let species = result.transport().species().iter().zip(model.species()).map(|(output, input)| {
        let d = &input.diffusion;
        let a = output.audit();
        let grid = output.grid_error().expect("initial molar solve computes 2N Richardson grid error");
        if let Some(warning) = grid_warning(&input.id, grid) {
            warnings.push(string(&warning));
        }
        format!(concat!(
            "{{\"id\":{},\"selection_source\":{},\"selected_d_m2_s\":{},\"diffusion\":{{\"kind\":\"fick-mutual\",\"frame\":\"polymer\",\"basis\":\"moles-per-current-volume\",\"support\":{},\"temperature_k\":[{},{}],\"concentration_mol_m3\":[{},{}],\"state\":{},\"constant_model_source\":{}}},\"gamma\":{},\"substrate\":{},\"top\":{},",
            "\"initial_cell_amounts_mol\":{},\"final_cell_amounts_mol\":{},\"final_cell_concentrations_mol_m3\":{},\"bulk_mol\":{},\"substrate_mol\":{},\"top_mol\":{},\"face_net_transfers_mol\":{},\"grid_error_estimate\":{},",
            "\"numerical_audit\":{{\"attempted_steps\":{},\"accepted_steps\":{},\"positivity_rejections\":{},\"bounds_rejections\":{},\"error_rejections\":{},\"amount_balance_rejections\":{},\"max_amount_balance_relative_error\":{},\"max_node_balance_relative_error\":{},\"accumulated_local_error_estimate_mol\":{}}}}}"
        ), string(&input.id), string(&input.source), string(&input.diffusivity_m2_s.to_string()), quantity(d.d_m2_s(), "m2/s"),
            string(&d.valid_temperature_k().lo().to_string()), string(&d.valid_temperature_k().hi().to_string()),
            string(&d.valid_concentration_mol_m3().lo().to_string()), string(&d.valid_concentration_mol_m3().hi().to_string()),
            string(d.state()), string(d.source()), quantity(&input.gamma, "1"), boundary_json(&input.substrate), boundary_json(&input.top),
            rationals(&input.profile.resolve(geometry.cells()).expect("validated immutable profile")), floats(output.final_cell_amounts_mol()),
            floats(&output.final_cell_concentrations_mol_m3()), output.bulk_amount_mol(), output.substrate_amount_mol(), output.top_amount_mol(),
            floats(&output.face_net_transfers_mol()), grid_error_json(grid), a.attempted_steps(), a.accepted_steps(), a.positivity_rejections(), a.bounds_rejections(),
            a.error_rejections(), a.amount_balance_rejections(), a.max_amount_balance_relative_error(), a.max_node_balance_relative_error(), a.accumulated_local_error_estimate_mol())
    }).collect::<Vec<_>>().join(",");
    let grid_resolved = result.transport().grid_resolved();
    let grid_warnings = warnings.join(",");
    let retained = binding
        .retained()
        .iter()
        .map(|entry| {
            let (unit, value) = match entry.amount {
                InventoryAmount::Moles(n) => ("mol", n),
                InventoryAmount::MassKg(n) => ("kg", n),
            };
            format!(
                "{{\"species\":{},\"location\":{},\"amount\":{},\"unit\":{},\"reason\":{}}}",
                string(&entry.declaration.species),
                string(&entry.declaration.location.to_string()),
                string(&value.to_string()),
                string(unit),
                string(&entry.declaration.reason)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let species_balance = result.audit().species.iter().map(|row| format!(
        "{{\"species\":{},\"initial_mol\":{},\"final_mol\":{},\"residual_mol\":{},\"relative_error\":{}}}",
        string(&row.species), string(&row.initial_mol.to_string()), row.final_mol, row.residual_mol, row.relative_error)).collect::<Vec<_>>().join(",");
    let element_balance = result
        .audit()
        .elements
        .iter()
        .map(|row| {
            let atom = row.atom.isotope.map_or_else(
                || row.atom.element.symbol().to_owned(),
                |mass| format!("[{mass}]{}", row.atom.element.symbol()),
            );
            format!(
                "{{\"atom\":{},\"initial_mol\":{},\"final_mol\":{},\"relative_error\":{}}}",
                string(&atom),
                string(&row.initial_mol.to_string()),
                row.final_mol,
                row.relative_error
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let c = result.transport().control();
    format!(
        concat!(
            "{{\"schema\":\"fchem.migrant-film.v1\",\"run\":{},\"stage\":\"molar-transport\",\"outcome\":\"accepted\",\"colour\":\"Estimated\",\"authority\":\"unadmitted\",\"grants\":[],",
            "\"inputs\":{{\"checkpoint_record_stage\":\"complete\",\"transport_document\":{}}},\"policy\":\"passive molar scenario; no continuing chemistry, inferred rates, molecular-weight conversion or exact-ledger continuation\",",
            "\"payload\":{{\"source\":{},\"checkpoint_steps\":{},\"water_species\":{},\"duration_s\":{},\"nonreacting_premise\":{},\"independent_transport_premise\":{},\"all_source_uncertainty_propagated\":false,",
            "\"geometry\":{{\"area_m2\":{},\"thickness_m\":{},\"cells\":{},\"temperature_k\":{},\"state\":{},\"source\":{}}},",
            "\"fixed_domain\":{{\"initial_j\":{},\"j_support\":[{},{}],\"max_relative_strain\":{},\"relative_error_floor\":{},\"source\":{}}},",
            "\"control\":{{\"initial_step_s\":{},\"max_step_s\":{},\"min_step_s\":{},\"relative_tolerance\":{},\"absolute_tolerance_mol\":{},\"amount_balance_relative_tolerance\":{},\"max_attempts\":{}}},",
            "\"grid_resolved\":{grid_resolved},\"grid_warnings\":[{grid_warnings}],",
            "\"species\":[{species}],\"retained\":[{retained}],\"numerical_species_balance\":[{species_balance}],\"numerical_element_balance\":[{element_balance}],\"unchanged_charge_moles\":{}}}}}"
        ),
        string(run),
        string(document),
        string(model.source()),
        binding.checkpoint().ledger().len(),
        binding
            .checkpoint()
            .water_species()
            .map_or_else(|| "null".into(), string),
        string(&result.transport().duration_s().to_string()),
        string(model.nonreacting_premise()),
        string(model.independent_transport_premise()),
        string(&geometry.area_m2().to_string()),
        string(&geometry.thickness_m().to_string()),
        geometry.cells(),
        string(&geometry.temperature_k().to_string()),
        string(geometry.state()),
        string(geometry.source()),
        string(&kinematics.initial_j().to_string()),
        string(&kinematics.j_support().lo().to_string()),
        string(&kinematics.j_support().hi().to_string()),
        string(&kinematics.max_relative_strain().to_string()),
        string(&kinematics.relative_error_bound().to_string()),
        string(kinematics.source()),
        c.initial_step_s(),
        c.max_step_s(),
        c.min_step_s(),
        c.relative_tolerance(),
        c.absolute_tolerance_mol(),
        c.amount_balance_relative_tolerance(),
        c.max_attempts(),
        string(&result.audit().unchanged_charge_moles.to_string()),
        grid_resolved = grid_resolved,
        grid_warnings = grid_warnings,
        species = species,
        retained = retained,
        species_balance = species_balance,
        element_balance = element_balance
    )
}

fn refused(error: Refusal, document: Option<&str>, preceding: &str) -> CliOutcome {
    let record = format!(
        "{{\"schema\":\"fchem.migrant-film.v1\",\"stage\":\"molar-transport\",\"outcome\":\"refused\",\"colour\":\"Estimated\",\"authority\":\"unadmitted\",\"grants\":[],\"transport_document\":{},\"refusal\":{{\"code\":{},\"reason\":{},\"next_actions\":[{}]}}}}",
        document.map_or_else(|| "null".into(), string),
        string(error.code.as_str()),
        string(&error.reason),
        error
            .next_actions
            .iter()
            .map(|s| string(s))
            .collect::<Vec<_>>()
            .join(",")
    );
    CliOutcome {
        output: if preceding.is_empty() {
            record
        } else {
            format!("{preceding}\n{record}")
        },
        exit_code: 2,
    }
}

fn string(value: &str) -> String {
    use std::fmt::Write;
    let mut output = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            c if c <= '\u{1f}' => {
                let _ = write!(output, "\\u{:04x}", c as u32);
            }
            c => output.push(c),
        }
    }
    output.push('"');
    output
}

const HELP: &str = r#"Use --ledger PATH|- --transport PATH|-; at most one input may be stdin. The existing ledger runner must finish successfully, including all optional topology/plateau queries. Its exact checkpoint and JSON records stay unchanged. The following separate pipe-delimited transport document supplies a fixed-domain passive neutral-molecule scenario, optionally followed by an ordered exposure history. No reaction or binding continues during transport, no D or kinetics is inferred, and no numerical endpoint becomes an exact ledger state. All declarations are required; there are no physical defaults. Blank lines and whole-line # comments are ignored. Fields cannot contain |. Each document is at most 256 KiB; transport permits 4096 lines and 8192 bytes/line.
schema | fchem.molar-film.v1
run | RUN_ID
source | SCENARIO_SOURCE
geometry | AREA_M2 | THICKNESS_M | CELLS_2_TO_256 | TEMPERATURE_K | STATE | SOURCE
fixed-domain | INITIAL_J | J_LOW | J_HIGH | MAX_RELATIVE_STRAIN | SOURCE
duration | SECONDS
control | INITIAL_STEP_S | MAX_STEP_S | MIN_STEP_S | RELATIVE_TOLERANCE | ABSOLUTE_TOLERANCE_MOL | BALANCE_RELATIVE_TOLERANCE | MAX_ATTEMPTS
nonreacting | NO_CONTINUING_REACTION_OR_BINDING_PREMISE
independent-transport | INDEPENDENT_NEUTRAL_PASSIVE_TRANSPORT_PREMISE
mobile | SPECIES | uniform/cells | EXACT_TOTAL_MOL/COMMA_SEPARATED_CELL_MOL | SELECTION_SOURCE
diffusion | SPECIES | fick-mutual | polymer | moles-per-current-volume | D_LOW | D_HIGH | D_SELECTED | T_LOW | T_HIGH | C_LOW_MOL_M3 | C_HIGH_MOL_M3 | KIND | D_SOURCE | CONSTANT_T_C_STATE_MODEL_SOURCE
gamma | SPECIES | LOW | HIGH | KIND | SOURCE
sealed | SPECIES | substrate/top | SOURCE
sink | SPECIES | substrate/top | surface/counterface/medium/vapour | INITIAL_RECEIVER_MOL | SOURCE
partition | SPECIES | substrate/top | surface/counterface/medium/vapour | VOLUME_M3 | INITIAL_RECEIVER_MOL | K | H_M_S | KIND | SOURCE
evaporating | SPECIES | substrate/top | INITIAL_VAPOUR_MOL | H_M_S | ZERO_AMBIENT_MOL_M3 | KIND | SOURCE
retain | SPECIES | bulk/surface/wipe/counterface/medium/vapour/network:NAME | REASON
Optional continuation after all initial declarations (at most 127 additional actions):
history
advance | SECONDS
replace-receiver | substrate/top | FRACTION | SOURCE
exchange-receiver | substrate/top | FRACTION | SOURCE
incoming | SPECIES | EXACT_TOTAL_INCOMING_MOL
... exactly one incoming row for every mobile species, including explicit zeros ...
end-exchange
change-boundary | substrate/top | SOURCE
... existing sealed/sink/partition/evaporating rows for every mobile species at this face ...
end-boundary
change-conditions | TEMPERATURE_K | SOURCE | FIXED_GEOMETRY_PREMISE
... both retained faces for every mobile species, using the rows below ...
end-conditions
change-transport | TEMPERATURE_K | SOURCE | FIXED_GEOMETRY_PREMISE
phase-diffusion | SPECIES | fick-mutual | polymer | moles-per-current-volume | D_LOW | D_HIGH | D_SELECTED | T_LOW | T_HIGH | C_LOW_MOL_M3 | C_HIGH_MOL_M3 | STATE | KIND | D_SOURCE | CONSTANT_MODEL_PREMISE | SELECTION_SOURCE
phase-gamma | SPECIES | LOW | HIGH | KIND | SOURCE
... exactly one phase-diffusion and phase-gamma row, and both retained faces, for every mobile species ...
end-transport
Retained face rows, only inside a change-conditions or change-transport block:
keep-sealed | SPECIES | substrate/top | SOURCE
keep-sink | SPECIES | substrate/top | SOURCE
retain-partition | SPECIES | substrate/top | K | H_M_S | KIND | SOURCE
retain-evaporating | SPECIES | substrate/top | H_M_S | KIND | SOURCE
advance | SECONDS
The initial duration and all advances share the original control and attempt budget. Every action, even zero-time, counts toward the 128-event cap. replace-receiver introduces NONE of the tracked molecules; if water is tracked it is not a fresh-water refill. exchange-receiver withdraws the stated fraction of the existing well-mixed finite bath, preserves the unremoved numerical contents, and adds the exact incoming molecular amounts in the replacement carrier at unchanged total volume. Incoming values are TOTAL delivered moles, not concentrations and not scaled by the fraction again. State every mobile species, including zeros; no water amount or density is inferred from volume. Positive incoming material with a zero replacement fraction refuses. The mixed receiver must remain inside the sourced transport domain. A receiver selected for either carrier operation must not also be named on the opposite face for any transported species; a shared bath across faces needs a coupled withdrawal model. change-boundary retires the complete previous face inventory under its old role and introduces only the explicitly supplied new exact charges. All transported species must be declared exactly once in each block. Boundary rows must name that block's face. Do not nest blocks. Current cell profiles, elapsed time, initial reaction records and prior removed material are retained. A successful history appends fchem.migrant-film-history.v1, with final profiles and ordered event audits; a failed action emits a typed refusal with no completed-history record.
change-conditions imposes uniform temperature and new K/h within the active D/Gamma declaration. change-transport supplies new D/Gamma cards and explicit D selections, allowing a new temperature covered by the replacement cards. Both operations retain live profiles, receiver contents, boundary types/roles/volumes, the original state identity, all material ledgers and numerical work. They move no material. They require both faces for every species, matching the active boundary types; use change-boundary to replace a receiver. They check the complete retained concentration envelope, including previous refills and each face's changed K. No heating trajectory, Arrhenius interpolation, swelling or fresh receiver charge is inferred. Original and replacement supports and sources remain in the report.
KIND is specification, measurement or illustrative; input sources are caller declarations, not admission. K is c_receiver/c_film. K and h in face rows are explicit sourced point coefficients; D retains its support and explicit selection. D and Gamma apply throughout the full T/c/state domain; Gamma must be strictly positive and is not multiplied into mutual D again. Both faces are mandatory for every mobile species. Initial profiles and receiver moles must equal the exact checkpoint amounts. A single checkpoint location cannot supply two face compartments. Every positive excluded entry needs retain; a bound group, charged molecule or opaque kg bin cannot be transported by this neutral molar member. No molecular-weight conversion is performed. Existing wipes, other reservoirs and persistent residue are retained. Approximate outputs use mol and mol/current-m3, with numerical conservation checks, a local time-error estimate, a 2N Richardson spatial grid-error estimate (4/3 * |q_2N - q_N| beside each species's amounts, flagging species with > 1% transfer error or sqrt(D*t)/dx < 3 and recommending a cell count within the 256-cell cap), and the separate fixed-domain kinematic error floor. These selected scenarios do not propagate all source uncertainty or predict tack, modulus, lifetime or simultaneous reaction-diffusion."#;
