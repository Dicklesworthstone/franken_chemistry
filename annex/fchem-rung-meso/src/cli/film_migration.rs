//! Selected, sourced finite-film diffusion with explicit boundaries on both faces.

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

use super::bound_pu::design::{self, CliOutcome, missing, string, strings, take};
use super::bound_pu::pu::quantity;
use super::bound_pu::{set_once, sourced};
use super::migration_input::{
    ExternalDescriptor, InventoryArgs, bin_json, bounds, face, face_text, rational, source_json,
};
use fchem_claim::slot::SlotSemantics;
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::model::{
    BulkProfile, ExternalFilmBin, FilmBoundary, FilmGeometry, FilmProblem, FilmReservoir,
    FilmSelection, MAX_FILM_CELLS, SelectedCoefficient,
};
use fchem_rung_meso::film_migration::solver::{TimeControl, sum};
use fchem_rung_meso::film_migration::{FilmEvolution, FilmGridError, evolve};
use fchem_rung_meso::migration::{
    ConstantDiffusion, Face, FixedDomain, MobileOrigin, MobileSpeciesInventory,
};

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
        "Declare each named bin's selected mass and mutual D, a stable thermodynamic-factor support, and both face boundaries. Use --help for the finite-film grammar.",
    )
}

fn insert<K: Ord, V>(map: &mut BTreeMap<K, V>, key: K, value: V, flag: &str) -> Result<()> {
    if map.insert(key, value).is_some() {
        return Err(invalid(format!("{flag} repeats a declaration")));
    }
    Ok(())
}

fn reservoir(value: &str) -> Result<FilmReservoir> {
    match value {
        "substrate" => Ok(FilmReservoir::Substrate),
        "surface" => Ok(FilmReservoir::Surface),
        "counterface" => Ok(FilmReservoir::Counterface),
        "external-medium" => Ok(FilmReservoir::ExternalMedium),
        "vapour" => Ok(FilmReservoir::Vapour),
        _ => Err(invalid(
            "reservoir must be substrate, surface, counterface, external-medium or vapour",
        )),
    }
}

fn reservoir_text(value: FilmReservoir) -> &'static str {
    match value {
        FilmReservoir::Substrate => "substrate",
        FilmReservoir::Surface => "surface",
        FilmReservoir::Counterface => "counterface",
        FilmReservoir::ExternalMedium => "external-medium",
        FilmReservoir::Vapour => "vapour",
    }
}

fn number(value: &str, name: &str) -> Result<f64> {
    let parsed = value
        .parse::<f64>()
        .ok()
        .filter(|parsed| parsed.is_finite());
    parsed.ok_or_else(|| {
        invalid(format!(
            "--time-control: the {name} must be a finite number, not {value:?}"
        ))
    })
}

fn point_coefficient(value: Rational, source: &str) -> Result<SelectedCoefficient> {
    SelectedCoefficient::new(
        QuantityInput::illustrative(RationalInterval::point(value), source)?,
        value,
        source.to_owned(),
    )
}

/// Parse one shared finite-film boundary declaration. The caller owns duplicate
/// and complete-map checks; a non-boundary flag leaves the cursor unchanged.
pub fn consume_boundary(
    flag: &str,
    arguments: &[String],
    cursor: &mut usize,
) -> Result<Option<(String, Face, FilmBoundary)>> {
    let count = match flag {
        "--sealed" => 3,
        "--sink" => 4,
        "--reservoir" => 8,
        "--evaporating" => 5,
        _ => return Ok(None),
    };
    let values = take(arguments, cursor, count, flag)?;
    let boundary = match flag {
        "--sealed" => FilmBoundary::Sealed {
            source: values[2].clone(),
        },
        "--sink" => FilmBoundary::PerfectSink {
            reservoir: reservoir(&values[2])?,
            source: values[3].clone(),
        },
        "--reservoir" => FilmBoundary::Partition {
            reservoir: reservoir(&values[2])?,
            volume_m3: values[3].parse()?,
            initial_mass_kg: values[4].parse()?,
            partition: point_coefficient(values[5].parse()?, &values[7])?,
            transfer_m_s: point_coefficient(values[6].parse()?, &values[7])?,
            source: values[7].clone(),
        },
        "--evaporating" => FilmBoundary::Evaporating {
            transfer_m_s: point_coefficient(values[2].parse()?, &values[4])?,
            ambient_concentration_kg_m3: values[3].parse()?,
            source: values[4].clone(),
        },
        _ => return Err(invalid("unsupported boundary declaration")),
    };
    Ok(Some((values[0].clone(), face(&values[1])?, boundary)))
}

/// The mass that `--select` gives a bin: a number, or one end of the range that the inventory leaves it.
enum SelectedMass {
    Given(Rational),
    Least,
    Most,
}

impl SelectedMass {
    fn parse(word: &str) -> Result<Self> {
        Ok(match word {
            "least" => Self::Least,
            "most" => Self::Most,
            _ => Self::Given(word.parse()?),
        })
    }

    fn inside(&self, support: RationalInterval) -> Rational {
        match self {
            Self::Given(mass) => *mass,
            Self::Least => support.lo(),
            Self::Most => support.hi(),
        }
    }
}

/// Exact 256-bit product `(hi, lo)` of two `u128` values.
fn mul_u128(a: u128, b: u128) -> (u128, u128) {
    let low = u128::from(u64::MAX);
    let (al, ah) = (a & low, a >> 64);
    let (bl, bh) = (b & low, b >> 64);
    let p0 = al * bl;
    let p1 = al * bh;
    let p2 = ah * bl;
    let p3 = ah * bh;
    let mid = (p0 >> 64) + (p1 & low) + (p2 & low);
    let lo = (p0 & low) | (mid << 64);
    let hi = p3 + (p1 >> 64) + (p2 >> 64) + (mid >> 64);
    (hi, lo)
}

/// Whether `|excess| * 10^9 > bound`, evaluated exactly without `i128` overflow.
fn exceeds_billionth(excess: Rational, bound: Rational) -> bool {
    let p = excess.numerator().unsigned_abs();
    if p == 0 {
        return false;
    }
    if bound <= Rational::ZERO {
        return true;
    }
    let q = excess.denominator().unsigned_abs();
    let r = bound.numerator().unsigned_abs();
    let s = bound.denominator().unsigned_abs();
    let (ps_hi, ps_lo) = mul_u128(p, s);
    let (rq_hi, rq_lo) = mul_u128(r, q);
    let (lo_carry, new_lo) = mul_u128(ps_lo, 1_000_000_000);
    let (hi_top, hi_low) = mul_u128(ps_hi, 1_000_000_000);
    let (new_hi, overflow) = hi_low.overflowing_add(lo_carry);
    hi_top > 0 || overflow || (new_hi, new_lo) > (rq_hi, rq_lo)
}

/// Take the rounding out of the masses that `least` and `most` give. Every range is rounded outwards on its own, so the
/// ends of all bins can together lie a hair outside the matching end of their sum. More than a billionth of that end is
/// a conflict between the ranges, and the film refuses it.
fn settle(
    inventory: &MobileSpeciesInventory,
    points: &mut BTreeMap<String, (SelectedMass, Rational, String)>,
) -> Result<()> {
    let loose = || {
        inventory
            .species()
            .iter()
            .filter(|bin| bin.origin() == MobileOrigin::ChemicalSol)
    };
    let mut has_endpoint = false;
    for bin in loose() {
        let Some((mass, ..)) = points.get(bin.id()) else {
            return Ok(()); // The selection names what is missing.
        };
        match mass {
            SelectedMass::Given(value) if !bin.bulk_mass_kg().contains(*value) => {
                return Ok(()); // FilmProblem reports the out-of-range bin directly.
            }
            SelectedMass::Given(_) => {}
            SelectedMass::Least | SelectedMass::Most => has_endpoint = true,
        }
    }
    if !has_endpoint {
        return Ok(());
    }
    let mut total = Rational::ZERO;
    for bin in loose() {
        let (mass, ..) = &points[bin.id()];
        total = total.checked_add(mass.inside(bin.bulk_mass_kg()))?;
    }
    let range = inventory.chemical_sol_mass_kg();
    if range.contains(total) {
        return Ok(());
    }
    let bound = if total < range.lo() {
        range.lo()
    } else {
        range.hi()
    };
    let Ok(mut excess) = total.checked_sub(bound) else {
        return Ok(());
    };
    if exceeds_billionth(excess, bound) {
        return Ok(());
    }
    for bin in loose() {
        let Some((mass, ..)) = points.get_mut(bin.id()) else {
            return Ok(());
        };
        if excess == Rational::ZERO || matches!(mass, SelectedMass::Given(_)) {
            continue;
        }
        let support = bin.bulk_mass_kg();
        let before = mass.inside(support);
        let after = before
            .checked_sub(excess)?
            .clamp(support.lo(), support.hi());
        excess = excess.checked_sub(before.checked_sub(after)?)?;
        *mass = SelectedMass::Given(after);
    }
    Ok(())
}

fn selection(
    id: &str,
    support: RationalInterval,
    points: &mut BTreeMap<String, (SelectedMass, Rational, String)>,
    gamma: &mut BTreeMap<String, QuantityInput>,
    boundaries: &mut BTreeMap<(String, Face), FilmBoundary>,
) -> Result<FilmSelection> {
    let (mass, diffusivity_m2_s, source) = points
        .remove(id)
        .ok_or_else(|| missing(&format!("--select for {id:?}")))?;
    let mass = mass.inside(support);
    let gamma = gamma
        .remove(id)
        .ok_or_else(|| missing(&format!("--stable-gamma for {id:?}")))?;
    let substrate = boundaries
        .remove(&(id.to_owned(), Face::Substrate))
        .ok_or_else(|| missing(&format!("substrate boundary for {id:?}")))?;
    let top = boundaries
        .remove(&(id.to_owned(), Face::Top))
        .ok_or_else(|| missing(&format!("top boundary for {id:?}")))?;
    Ok(FilmSelection {
        profile: BulkProfile::Uniform(mass),
        diffusivity_m2_s,
        gamma,
        substrate,
        top,
        source,
    })
}

#[derive(Clone, Copy)]
pub(super) enum HistoryDelimiter {
    Forbidden,
    Optional,
    Required,
}

pub(super) struct HistoryTail {
    pub boundary: usize,
    pub actions: super::film_history::HistoryActions,
}

pub fn prepare(arguments: &[String]) -> Result<(FilmEvolution, TimeControl)> {
    let (evolution, control, _) = prepare_input(arguments, None, HistoryDelimiter::Forbidden)?;
    Ok((evolution, control))
}

/// Initial standalone film evolution with an explicit ordered-history tail.
pub fn prepare_for_history(arguments: &[String]) -> Result<(FilmEvolution, TimeControl, usize)> {
    let (evolution, control, tail) = prepare_history_input(arguments)?;
    Ok((evolution, control, tail.boundary))
}

pub(super) fn prepare_history_input(
    arguments: &[String],
) -> Result<(FilmEvolution, TimeControl, HistoryTail)> {
    let (evolution, control, tail) = prepare_input(arguments, None, HistoryDelimiter::Required)?;
    let tail = tail.ok_or_else(|| missing("--history with ordered actions"))?;
    Ok((evolution, control, tail))
}

/// Use an existing conserved inventory without rebuilding its masses or source
/// declarations through command-line flags. Only new external-source bins may
/// be authored in this transport section; every retained bin needs an explicit
/// profile-mass and D selection inside the original inventory support. Declared
/// IDs remain reserved even when their original support is mathematically zero.
pub fn prepare_from_inventory(
    arguments: &[String],
    inventory: &MobileSpeciesInventory,
    declared_bin_ids: &BTreeSet<String>,
) -> Result<(FilmEvolution, TimeControl)> {
    let (evolution, control, _) = prepare_input(
        arguments,
        Some((inventory, declared_bin_ids)),
        HistoryDelimiter::Forbidden,
    )?;
    Ok((evolution, control))
}

/// Prepare exactly one initial evolution, stopping at an option-boundary
/// --history delimiter. Source values with the same spelling remain values.
/// The returned index identifies the delimiter, not a new solver invocation.
pub fn prepare_from_inventory_for_history(
    arguments: &[String],
    inventory: &MobileSpeciesInventory,
    declared_bin_ids: &BTreeSet<String>,
) -> Result<(FilmEvolution, TimeControl, usize)> {
    let (evolution, control, tail) = prepare_input(
        arguments,
        Some((inventory, declared_bin_ids)),
        HistoryDelimiter::Required,
    )?;
    let tail = tail.ok_or_else(|| missing("--history with ordered actions"))?;
    Ok((evolution, control, tail.boundary))
}

// Parse the declared options and ordered actions before reading a recipe.
// Selection against actual bins and time evolution require the inventory.
pub(super) struct FilmOptions {
    geometry: FilmGeometry,
    control: TimeControl,
    time: Rational,
    points: BTreeMap<String, (SelectedMass, Rational, String)>,
    gamma: BTreeMap<String, QuantityInput>,
    boundaries: BTreeMap<(String, Face), FilmBoundary>,
    tail: Option<HistoryTail>,
}

/// Validate only the film and optional history arguments of a recipe
/// command before the CLI captures its file. No inventory is evaluated.
pub fn validate_recipe_options(arguments: &[String]) -> Result<()> {
    parse_recipe_options(arguments, HistoryDelimiter::Optional).map(|_| ())
}

pub(super) fn parse_recipe_options(
    arguments: &[String],
    history: HistoryDelimiter,
) -> Result<(FilmOptions, Vec<ExternalDescriptor>)> {
    let (film, inventory) = parse_options(arguments, history)?;
    Ok((film, inventory.finish_external()?))
}

fn parse_options(
    arguments: &[String],
    history: HistoryDelimiter,
) -> Result<(FilmOptions, InventoryArgs)> {
    design::bounded_arguments(arguments)?;
    let mut inventory_args = InventoryArgs::default();
    let mut area = None;
    let mut thickness = None;
    let mut cells = None;
    let mut temperature = None;
    let mut time = None;
    let mut state = None;
    let mut fixed_domain = None;
    let mut geometry_source = None;
    let mut controls = None;
    let mut points = BTreeMap::new();
    let mut gamma = BTreeMap::new();
    let mut boundaries = BTreeMap::new();
    let mut cursor = 0;
    while let Some(flag) = arguments.get(cursor) {
        if !matches!(history, HistoryDelimiter::Forbidden) && flag == "--history" {
            break;
        }
        cursor += 1;
        if inventory_args.consume_external(flag, arguments, &mut cursor)?
            || inventory_args.consume(flag, arguments, &mut cursor)?
        {
            continue;
        }
        if let Some((id, face, boundary)) = consume_boundary(flag, arguments, &mut cursor)? {
            insert(&mut boundaries, (id, face), boundary, flag)?;
            continue;
        }
        match flag.as_str() {
            "--area-m2" | "--thickness-m" | "--temperature-k" | "--time-s" => {
                let value = take(arguments, &mut cursor, 1, flag)?[0].parse::<Rational>()?;
                let target = match flag.as_str() {
                    "--area-m2" => &mut area,
                    "--thickness-m" => &mut thickness,
                    "--temperature-k" => &mut temperature,
                    _ => &mut time,
                };
                set_once(target, value, flag)?;
            }
            "--cells" => {
                let word = &take(arguments, &mut cursor, 1, flag)?[0];
                let value = word.parse::<usize>().map_err(|_| {
                    invalid(format!("--cells must be a whole number, not {word:?}"))
                })?;
                set_once(&mut cells, value, flag)?;
            }
            "--state" | "--geometry-source" => {
                let value = take(arguments, &mut cursor, 1, flag)?[0].clone();
                let target = if flag == "--state" {
                    &mut state
                } else {
                    &mut geometry_source
                };
                set_once(target, value, flag)?;
            }
            "--fixed-domain" => {
                let values = take(arguments, &mut cursor, 5, flag)?;
                set_once(
                    &mut fixed_domain,
                    FixedDomain::new(
                        values[0].parse()?,
                        bounds(&values[1..3])?,
                        values[3].parse()?,
                        values[4].clone(),
                    )?,
                    flag,
                )?;
            }
            "--time-control" => {
                let values = take(arguments, &mut cursor, 7, flag)?;
                let control = TimeControl::new(
                    number(&values[0], "initial time step")?,
                    number(&values[1], "maximum time step")?,
                    number(&values[2], "minimum time step")?,
                    number(&values[3], "relative time-error tolerance")?,
                    number(&values[4], "absolute time-error tolerance in kg")?,
                    number(&values[5], "mass-balance relative tolerance")?,
                    values[6].parse::<u32>().map_err(|_| {
                        invalid(format!(
                            "--time-control: the largest number of attempts must be a whole number, not {:?}",
                            values[6]
                        ))
                    })?,
                )?;
                set_once(&mut controls, control, flag)?;
            }
            "--select" => {
                let values = take(arguments, &mut cursor, 4, flag)?;
                insert(
                    &mut points,
                    values[0].clone(),
                    (
                        SelectedMass::parse(&values[1])?,
                        values[2].parse()?,
                        values[3].clone(),
                    ),
                    flag,
                )?;
            }
            "--stable-gamma" => {
                let values = take(arguments, &mut cursor, 5, flag)?;
                insert(&mut gamma, values[0].clone(), sourced(&values[1..5])?, flag)?;
            }
            _ => return Err(invalid(format!("unknown finite-film option {flag:?}"))),
        }
    }
    let boundary = if cursor < arguments.len() {
        if cursor + 1 == arguments.len() {
            return Err(missing("at least one explicit --history action"));
        }
        Some(cursor)
    } else if matches!(history, HistoryDelimiter::Required) {
        return Err(missing("--history with ordered actions"));
    } else {
        None
    };
    let tail = match boundary {
        Some(at) => {
            // The film can take seconds to calculate. A wrong word after --history is refused first.
            let actions = super::film_history::parse_actions(&arguments[at + 1..])?;
            Some(HistoryTail {
                boundary: at,
                actions,
            })
        }
        None => None,
    };
    let geometry = FilmGeometry::new(
        area.ok_or_else(|| missing("--area-m2"))?,
        thickness.ok_or_else(|| missing("--thickness-m"))?,
        cells.ok_or_else(|| missing("--cells"))?,
        temperature.ok_or_else(|| missing("--temperature-k"))?,
        state.ok_or_else(|| missing("--state"))?,
        fixed_domain.ok_or_else(|| missing("--fixed-domain"))?,
        geometry_source.ok_or_else(|| missing("--geometry-source"))?,
    )?;
    let control = controls.ok_or_else(|| missing("--time-control"))?;
    let time = time.ok_or_else(|| missing("--time-s"))?;
    FilmEvolution::check_duration(time)?;
    let options = FilmOptions {
        geometry,
        control,
        time,
        points,
        gamma,
        boundaries,
        tail,
    };
    Ok((options, inventory_args))
}

fn prepare_input(
    arguments: &[String],
    bound_inventory: Option<(&MobileSpeciesInventory, &BTreeSet<String>)>,
    history: HistoryDelimiter,
) -> Result<(FilmEvolution, TimeControl, Option<HistoryTail>)> {
    if let Some((inventory, declared_bin_ids)) = bound_inventory {
        let options = parse_recipe_options(arguments, history)?;
        return prepare_recipe(options, inventory, declared_bin_ids);
    }
    let (film, inventory) = parse_options(arguments, history)?;
    let (inventory, external) = inventory.finish_with_external()?;
    prepare_options(film, &inventory, external)
}

pub(super) fn prepare_recipe(
    (film, external): (FilmOptions, Vec<ExternalDescriptor>),
    inventory: &MobileSpeciesInventory,
    declared_bin_ids: &BTreeSet<String>,
) -> Result<(FilmEvolution, TimeControl, Option<HistoryTail>)> {
    if let Some(item) = external.iter().find(|item| {
        declared_bin_ids.contains(&item.id)
            || inventory.species().iter().any(|bin| bin.id() == item.id)
    }) {
        return Err(invalid(format!(
            "external-only bin {:?} reuses an ID reserved by the original recipe, including mathematically absent bins",
            item.id,
        )));
    }
    prepare_options(film, inventory, external)
}

fn prepare_options(
    options: FilmOptions,
    inventory: &MobileSpeciesInventory,
    external_descriptors: Vec<ExternalDescriptor>,
) -> Result<(FilmEvolution, TimeControl, Option<HistoryTail>)> {
    let FilmOptions {
        geometry,
        control,
        time,
        mut points,
        mut gamma,
        mut boundaries,
        tail,
    } = options;
    settle(inventory, &mut points)?;
    let mut selected = BTreeMap::new();
    for bin in inventory.species() {
        selected.insert(
            bin.id().to_owned(),
            selection(
                bin.id(),
                bin.bulk_mass_kg(),
                &mut points,
                &mut gamma,
                &mut boundaries,
            )?,
        );
    }
    let mut external = Vec::with_capacity(external_descriptors.len());
    for item in external_descriptors {
        // Such a bin starts outside the film.
        let none = RationalInterval::point(Rational::ZERO);
        let selected = selection(&item.id, none, &mut points, &mut gamma, &mut boundaries)?;
        external.push(ExternalFilmBin {
            id: item.id,
            diffusion: item.diffusion,
            selection: selected,
            intake_face: Some(item.intake_face),
            bin_assumption: item.bin_assumption,
            nonreacting_source: item.nonreacting_source,
        });
    }
    if !points.is_empty() || !gamma.is_empty() || !boundaries.is_empty() {
        return Err(invalid(
            "selection, gamma or boundary declarations refer to an unknown bin",
        ));
    }
    let problem = FilmProblem::from_inventory(inventory, geometry, selected, external)?;
    let evolved = evolve(&problem, time, &control)?;
    Ok((evolved, control, tail))
}

fn evaluate(arguments: &[String]) -> Result<String> {
    design::bounded_arguments(arguments)?;
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return Ok(help_json());
    }
    let (result, control) = prepare(arguments)?;
    report(arguments, &result, &control)
}

fn coefficient(value: &SelectedCoefficient, unit: &str) -> String {
    format!(
        r#"{{"support":{},"selected":{},"selection_source":{}}}"#,
        source_json(value.support(), unit),
        rational(value.selected(), unit),
        string(value.source())
    )
}

pub fn boundary(value: &FilmBoundary) -> String {
    match value {
        FilmBoundary::Sealed { source } => {
            format!(r#"{{"kind":"sealed","source":{}}}"#, string(source))
        }
        FilmBoundary::PerfectSink { reservoir, source } => format!(
            r#"{{"kind":"perfect-sink","destination":{},"source":{}}}"#,
            string(reservoir_text(*reservoir)),
            string(source)
        ),
        FilmBoundary::Evaporating {
            transfer_m_s,
            ambient_concentration_kg_m3,
            source,
        } => format!(
            r#"{{"kind":"linear-evaporation","destination":"vapour","law":"j_out = h * c_film_face at zero ambient concentration","concentration_basis":"film-side kg/m^3","vapour_is_cumulative":true,"ambient_concentration":{},"transfer_coefficient":{},"source":{}}}"#,
            rational(*ambient_concentration_kg_m3, "kg/m^3"),
            coefficient(transfer_m_s, "m/s"),
            string(source)
        ),
        FilmBoundary::Partition {
            reservoir,
            volume_m3,
            initial_mass_kg,
            partition,
            transfer_m_s,
            source,
        } => format!(
            r#"{{"kind":"finite-partition-reservoir","destination":{},"volume":{},"initial_mass":{},"partition":{},"transfer_coefficient":{},"source":{}}}"#,
            string(reservoir_text(*reservoir)),
            rational(*volume_m3, "m^3"),
            rational(*initial_mass_kg, "kg"),
            coefficient(partition, "1"),
            coefficient(transfer_m_s, "m/s"),
            string(source)
        ),
    }
}

pub fn diffusion(value: &ConstantDiffusion) -> String {
    format!(
        r#"{{"semantics":{},"support":{},"temperature_support":{},"concentration_support":{},"state":{},"source":{}}}"#,
        string(&SlotSemantics::Diffusion(value.spec().clone()).to_text()),
        source_json(value.d_m2_s(), "m^2/s"),
        quantity(value.valid_temperature_k(), "K"),
        quantity(value.valid_concentration_kg_m3(), "kg/m^3"),
        string(value.state()),
        string(value.source())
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

pub(crate) fn grid_error_json(error: &FilmGridError) -> String {
    let length = error
        .diffusion_length_cells()
        .map_or_else(|| "null".into(), |v| v.to_string());
    let recommended = error
        .recommended_cells()
        .map_or_else(|| "null".into(), |n| n.to_string());
    format!(
        concat!(
            r#"{{"method":"richardson-2n","refined_cells":{},"bulk_error_kg":{},"substrate_error_kg":{},"top_error_kg":{},"#,
            r#""face_net_transfer_errors_kg":{},"relative_transfer_error":{},"diffusion_length_cells":{},"resolved":{},"recommended_cells":{}}}"#
        ),
        error.refined_cells(),
        error.bulk_kg(),
        error.substrate_kg(),
        error.top_kg(),
        numbers(&error.face_net_transfers_kg()),
        error.relative_transfer_error(),
        length,
        error.resolved(),
        recommended,
    )
}

pub(crate) fn grid_warning(id: &str, error: &FilmGridError) -> Option<String> {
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

pub fn report(
    arguments: &[String],
    result: &FilmEvolution,
    control: &TimeControl,
) -> Result<String> {
    let problem = result.problem();
    let inventory = problem.inventory();
    let geometry = problem.geometry();
    let bins = inventory
        .species()
        .iter()
        .map(bin_json)
        .collect::<Vec<_>>()
        .join(",");
    let selected = problem.species().iter().map(|species| {
        let s = species.selection();
        let origin = match species.origin() {
            MobileOrigin::ChemicalSol => r#"{"kind":"chemical-sol"}"#.to_owned(),
            MobileOrigin::Additive => r#"{"kind":"additive"}"#.to_owned(),
            MobileOrigin::External { face } => format!(r#"{{"kind":"external","intake_face":{},"source_only":{}}}"#, string(face_text(face)), species.is_external_source_only()),
        };
        format!(concat!(
            r#"{{"id":{},"origin":{},"initial_cell_masses_kg":{},"selected_diffusivity":{},"diffusion":{},"stable_gamma":{},"#,
            r#""substrate":{},"top":{},"selection_source":{},"bin_assumption":{},"nonreacting_source":{},"maximum_concentration":{}}}"#),
            string(species.id()), origin,
            strings(species.profile_masses_kg().iter().map(|x| x.to_string()).collect::<Vec<_>>().iter().map(String::as_str)),
            rational(s.diffusivity_m2_s,"m^2/s"), diffusion(species.diffusion()), source_json(&s.gamma,"1"),
            boundary(&s.substrate), boundary(&s.top), string(&s.source),
            string(species.bin_assumption()), string(species.nonreacting_source()),
            rational(species.maximum_concentration_kg_m3(),"kg/m^3"),
        )
    }).collect::<Vec<_>>().join(",");
    let mut warnings = Vec::new();
    let rows = result.species().iter().map(|row| {
        let audit = row.audit();
        let initial_total = audit.initial_mass_kg().iter().sum::<f64>();
        let final_total = audit.final_mass_kg().iter().sum::<f64>();
        let grid = row
            .grid_error()
            .expect("initial finite-film solve computes 2N Richardson grid error");
        if let Some(warning) = grid_warning(row.id(), grid) {
            warnings.push(string(&warning));
        }
        format!(concat!(
            r#"{{"id":{},"initial_cell_masses_kg":{},"final_cell_masses_kg":{},"film_mass_kg":{},"substrate_mass_kg":{},"top_mass_kg":{},"face_net_transfers_kg":{},"grid_error_estimate":{},"#,
            r#""mass_balance":{{"initial_accounted_mass_kg":{},"final_accounted_mass_kg":{},"residual_kg":{}}},"#,
            r#""numerics":{{"elapsed_s":{},"accepted_steps":{},"attempted_steps":{},"rejected_steps":{},"positivity_rejections":{},"bounds_rejections":{},"error_rejections":{},"mass_balance_rejections":{},"#,
            r#""maximum_accepted_step_s":{},"max_mass_balance_relative_error":{},"max_node_balance_relative_error":{},"accumulated_local_error_estimate_kg":{}}}}}"#),
            string(row.id()), numbers(row.initial_cell_masses_kg()), numbers(row.final_cell_masses_kg()),
            sum(row.final_cell_masses_kg().iter().copied()), row.substrate_mass_kg(), row.top_mass_kg(), numbers(&row.face_net_transfers_kg()),
            grid_error_json(grid),
            initial_total, final_total, final_total - initial_total,
            audit.elapsed_s(), audit.accepted_steps(), audit.attempted_steps(), audit.rejected_steps(), audit.positivity_rejections(), audit.bounds_rejections(),
            audit.error_rejections(), audit.mass_balance_rejections(), audit.maximum_accepted_step_s(),
            audit.max_mass_balance_relative_error(), audit.max_node_balance_relative_error(),
            audit.accumulated_local_error_estimate_kg(),
        )
    }).collect::<Vec<_>>().join(",");
    let grid_resolved = result.grid_resolved();
    let grid_warnings = warnings.join(",");
    Ok(format!(concat!(
        r#"{{"schema":"fchem.film-migration.v1","ok":true,"model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[],"#,
        r#""model":{{"geometry":"one-dimensional fixed film; cell-centered conservative finite volumes","partition_convention":"K = c_reservoir / c_film at equilibrium; h is the film-side transfer coefficient","#,
        r#""uncertainty":"explicit selected realization; original material and inventory supports retained but not propagated","numerical_error":"step-doubling local time-error estimate and 2N Richardson spatial grid-error estimate; no certified temporal or spatial enclosure","#,
        r#""source_documents_verified":false,"tack_verdict":false,"assumptions":{}}},"#,
        r#""inputs":{{"arguments":{},"film_mass":{},"declared_chemical_sol_mass":{},"feasible_chemical_sol_mass":{},"inventory_source":{},"bins":[{}],"selected_species":[{}],"#,
        r#""geometry":{{"area":{},"thickness":{},"cells":{},"temperature":{},"state":{},"source":{}}},"#,
        r#""fixed_domain":{{"initial_j":{},"j_support":{},"max_relative_strain":{},"relative_error_floor":{},"source":{}}},"#,
        r#""time_control":{{"initial_step_s":{},"max_step_s":{},"min_step_s":{},"relative_tolerance":{},"absolute_tolerance_kg":{},"mass_balance_relative_tolerance":{},"max_attempts":{}}}}},"#,
        r#""result":{{"duration":{},"face_order":["substrate","top"],"face_transfer_sign":"positive out of film into the face reservoir; negative into film","grid_resolved":{},"grid_warnings":[{}],"species":[{}]}}}}"#),
        strings([
            "constant mutual diffusivity at the selected T, concentration and state support",
            "positive declared thermodynamic factor; no unregularized spinodal evolution",
            "nonreacting mass bins; no stoichiometric conversion",
            "both face boundaries explicit; finite receiving reservoirs may return material to the film",
            "effective film-side linear evaporation only where declared; no vapour-pressure, gas-side transfer or thermal law inferred",
            "no moving-domain kinematics or curing reaction inferred",
        ].into_iter()),
        strings(arguments.iter().map(String::as_str)), rational(inventory.film_mass_kg(),"kg"),
        quantity(inventory.declared_chemical_sol_mass_kg(),"kg"), quantity(inventory.chemical_sol_mass_kg(),"kg"),
        string(inventory.source()), bins, selected,
        rational(geometry.area_m2(),"m^2"), rational(geometry.thickness_m(),"m"), geometry.cells(),
        rational(geometry.temperature_k(),"K"), string(geometry.state()), string(geometry.source()),
        rational(geometry.kinematics().initial_j(),"1"), quantity(geometry.kinematics().j_support(),"1"),
        rational(geometry.kinematics().max_relative_strain(),"1"), rational(geometry.kinematics().relative_error_bound(),"1"),
        string(geometry.kinematics().source()),
        control.initial_step_s(),control.max_step_s(),control.min_step_s(),control.relative_tolerance(),
        control.absolute_tolerance_kg(),control.mass_balance_relative_tolerance(),control.max_attempts(),
        rational(result.duration_s(),"s"), grid_resolved, grid_warnings, rows,
    ))
}

pub fn help_json() -> String {
    format!(r#"{{"schema":"fchem.film-migration.help.v1","ok":true,"usage":{},"notes":{}}}"#,
        strings([
            "--film-mass-kg MASS --chemical-sol-mass-kg LOW HIGH --inventory-source SOURCE",
            "--diffusion-semantics KIND FRAME BASIS",
            "--bin ID ORIGIN MASS_LOW MASS_HIGH D_LOW D_HIGH INPUT_KIND D_SOURCE",
            "--external-bin ID INTAKE_FACE D_LOW D_HIGH INPUT_KIND D_SOURCE (initially outside film; no fabricated bulk mass)",
            "--bin-support ID T_LOW T_HIGH C_LOW C_HIGH STATE SOURCE",
            "--bin-assumption ID BIN_ASSUMPTION NONREACTING_SOURCE",
            "--area-m2 AREA --thickness-m LENGTH --cells N --temperature-k T --state STATE --geometry-source SOURCE",
            "--fixed-domain INITIAL_J J_LOW J_HIGH MAX_RELATIVE_STRAIN SOURCE",
            "--select ID BULK_MASS_KG|least|most D_M2_S SOURCE (every bin; least and most are the ends of the range that the inventory leaves; external-only bulk mass must be zero)",
            "--stable-gamma ID LOW HIGH INPUT_KIND SOURCE (strictly positive full support)",
            "--sealed ID FACE SOURCE",
            "--sink ID FACE DESTINATION SOURCE",
            "--reservoir ID FACE DESTINATION VOLUME_M3 INITIAL_MASS_KG K H_M_PER_S SOURCE",
            "--evaporating ID FACE H_M_PER_S AMBIENT_C_KG_M3 SOURCE (ambient must be exactly zero)",
            "--time-s TIME --time-control INITIAL_STEP MAX_STEP MIN_STEP RTOL ATOL_KG MASS_RTOL MAX_ATTEMPTS",
        ].into_iter()),
        strings([
            "All physical values are exact rational strings. Time-control values are finite decimals, with a bounded integer attempt limit.",
            "FACE is substrate or top; each species needs both boundaries. DESTINATION is substrate, surface, counterface, external-medium or vapour.",
            "Mass, volume, time, temperature, D and h use kg, m^3, s, K, m^2/s and m/s respectively.",
            "The supported diffusion semantics are fick-mutual polymer mass-per-current-volume. INPUT_KIND is specification, measurement or illustrative.",
            "Boundary K and h are explicitly illustrative point premises sourced by the boundary SOURCE; K = c_reservoir/c_film at equilibrium.",
            "Evaporation h is an effective film-side coefficient in m/s throughout the declared T/c/state region, not a gas-side coefficient or inferred volatility. Zero ambient is explicit; escaped mass remains in the cumulative vapour ledger with no back-transfer.",
            "The selected realization must satisfy original bin, chemical-total and diffusivity supports; unselected uncertainty is retained, not silently collapsed.",
            "The model accepts late finite-film times without an early-time Fourier cutoff, while enforcing numerical budgets and positive states.",
            "The reported local time-error estimate is not a certified discretization enclosure or physical validation.",
        ].into_iter()))
}
