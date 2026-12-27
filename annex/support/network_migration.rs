//! User-recipe transport with explicit precursor maps and complete retained-mass accounting.

use std::collections::{BTreeMap, BTreeSet};

use super::bound_pu;
use super::bound_pu::design::{self, missing, string, strings, take, whole};
use super::bound_pu::pu::quantity;
use super::bound_pu::{set_once, sourced};
use super::migration_input::{
    bin_json, bounds, diffusion_spec, face, face_text, interval, invalid, rational, source_json,
};
use super::network_input::{self, NetworkArgs};
use fchem_claim::slot::{DiffusionSpec, SlotSemantics};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::migration::network::{NetworkMobileAssignment, NetworkMobileInventory};
use fchem_rung_meso::migration::{
    AccumulationResult, ConstantDiffusion, Face, FixedDomain, MobileOrigin, MobileSpecies,
    SinkExperiment, SinkModel, accumulate, point_accumulation,
};
use fchem_rung_network::bound::BoundNetwork;
use fchem_rung_network::recursion::NetworkRegime;
use fchem_rung_network::{RandomBondScission, ReverseGelPoint, digits, solve, solve_scission};

fn text(value: &str, label: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > 512 {
        return Err(invalid(format!(
            "{label} needs nonblank text of at most 512 bytes"
        )));
    }
    Ok(())
}

/// A name as it has to be typed on a command line.
fn typed(name: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.');
    if name.chars().all(plain) {
        name.to_owned()
    } else {
        format!("'{}'", name.replace('\'', r"'\''"))
    }
}

/// Grams as they have to be typed. If only a fraction is exact, a decimal below it stands beside it.
fn grams(value: Rational) -> (String, String) {
    let exact = digits(value);
    let about = if exact.contains('/') {
        let value = value.numerator() as f64 / value.denominator() as f64;
        let places = (3 - value.log10().floor() as i32).clamp(3, 12);
        let scale = 10_f64.powi(places);
        let below = (value * scale).floor() / scale;
        let places = places as usize;
        format!(
            " (a little more than {below:.places$} g, and a fraction can be typed as it stands)"
        )
    } else {
        String::new()
    };
    (exact, about)
}

/// What to do about a solvent that has left in part. The film holds the rest, so the recipe has to say how much that is.
const PARTLY: &str = "If only a part of an ingredient has evaporated, do not name it with --evaporated: write into the recipe file only as much of it as is left, and lower --batch-g, if it is there, by the grams that have evaporated.";

/// A premise about the film that cannot stand, with what to write instead.
fn premise(reason: impl Into<String>, repair: &str) -> Refusal {
    Refusal::new(RefusalCode::SourceUnresolved, reason, repair)
}

fn insert<T>(map: &mut BTreeMap<String, T>, key: &str, value: T, flag: &str) -> Result<()> {
    if map.insert(key.to_owned(), value).is_some() {
        return Err(invalid(format!("{flag} repeats {key:?}")));
    }
    Ok(())
}

#[derive(Default)]
struct ScissionArgs {
    fraction: Option<QuantityInput>,
    uniform_ab: Option<()>,
}

impl ScissionArgs {
    fn consume(&mut self, flag: &str, arguments: &[String], cursor: &mut usize) -> Result<bool> {
        match flag {
            "--scission" => set_once(
                &mut self.fraction,
                sourced(take(arguments, cursor, 4, flag)?)?,
                flag,
            )?,
            "--scission-model" => {
                let model = &take(arguments, cursor, 1, flag)?[0];
                if model != "uniform-independent-ab" {
                    return Err(invalid(
                        "only uniform-independent-ab scission is supported; selective cleavage requires a bond-resolved provider",
                    ));
                }
                set_once(&mut self.uniform_ab, (), flag)?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn finish(self) -> Result<Option<RandomBondScission>> {
        match (self.fraction, self.uniform_ab) {
            (None, None) => Ok(None),
            (None, Some(())) => Err(missing("--scission")),
            (Some(_), None) => Err(missing("--scission-model")),
            (Some(fraction), Some(())) => {
                Ok(Some(RandomBondScission::uniform_independent_ab(fraction)?))
            }
        }
    }
}

struct BinDeclaration {
    id: String,
    diffusion: QuantityInput,
}

struct Support {
    temperature: RationalInterval,
    concentration: RationalInterval,
    state: String,
    source: String,
}

#[derive(Default)]
struct MobileArgs {
    semantics: Option<DiffusionSpec>,
    ids: BTreeSet<String>,
    network: BTreeMap<(String, u32), BinDeclaration>,
    water: Option<BinDeclaration>,
    excluded: BTreeMap<String, (RationalInterval, BinDeclaration)>,
    remainders: BTreeMap<String, String>,
    evaporated: BTreeMap<String, String>,
    supports: BTreeMap<String, Support>,
    assumptions: BTreeMap<String, (String, String)>,
}

struct ExcludedMobile {
    mass_g: RationalInterval,
    assignment: NetworkMobileAssignment,
}

struct MobileBindings {
    network: BTreeMap<(String, u32), NetworkMobileAssignment>,
    water: Option<NetworkMobileAssignment>,
    excluded: BTreeMap<String, ExcludedMobile>,
    remainders: BTreeMap<String, String>,
    evaporated: BTreeMap<String, String>,
}

struct BoundMobiles {
    assignments: BTreeMap<String, NetworkMobileAssignment>,
    supplements: Vec<MobileSpecies>,
    excluded_slots: Vec<ExcludedSlot>,
    evaporated_slots: Vec<EvaporatedSlot>,
}

/// The remainder is coupled to its mobile mass by `retained = mobile + remainder`.
/// It is retained in the film and declared immobile, never evaporated implicitly.
pub struct ExcludedSlot {
    pub slot: String,
    pub retained_mass_g: Rational,
    pub mobile_bin: Option<String>,
    pub mobile_mass_g: RationalInterval,
    pub immobile_remainder_g: RationalInterval,
    pub immobile_source: Option<String>,
}

/// An ingredient outside the network that is declared to have left completely before the film is calculated.
pub struct EvaporatedSlot {
    pub slot: String,
    pub mass_g: Rational,
    pub source: String,
}

impl MobileArgs {
    fn declaration(&mut self, id: &str, diffusion: &[String]) -> Result<BinDeclaration> {
        if !self.ids.insert(id.to_owned()) {
            return Err(invalid(format!("mobile-bin identifier {id:?} is reused")));
        }
        Ok(BinDeclaration {
            id: id.to_owned(),
            diffusion: sourced(diffusion)?,
        })
    }

    fn consume(&mut self, flag: &str, arguments: &[String], cursor: &mut usize) -> Result<bool> {
        match flag {
            "--diffusion-semantics" => set_once(
                &mut self.semantics,
                diffusion_spec(take(arguments, cursor, 3, flag)?)?,
                flag,
            )?,
            "--network-bin" => {
                let fields = take(arguments, cursor, 7, flag)?;
                let functionality: u32 =
                    whole(&fields[1], "the functionality of --network-bin (0 to 64)")?;
                if functionality > 64 {
                    return Err(invalid("network-bin functionality must be in 0..=64"));
                }
                let declaration = self.declaration(&fields[2], &fields[3..])?;
                let key = (fields[0].clone(), functionality);
                if self.network.insert(key.clone(), declaration).is_some() {
                    return Err(invalid(format!("duplicate network-bin selector {key:?}")));
                }
            }
            "--water-bin" => {
                let fields = take(arguments, cursor, 5, flag)?;
                let declaration = self.declaration(&fields[0], &fields[1..])?;
                set_once(&mut self.water, declaration, flag)?;
            }
            "--excluded-bin" => {
                let fields = take(arguments, cursor, 8, flag)?;
                let mass = bounds(&fields[2..4])?;
                if mass.lo() < Rational::ZERO || mass.hi() <= Rational::ZERO {
                    return Err(premise(
                        "an excluded-slot mobile bin needs nonnegative grams with a positive upper bound",
                        &format!(
                            "Give the grams that can move. If none of it can move, write --immobile-remainder {slot} SOURCE instead of the bin. If all of it has evaporated, write --evaporated {slot} SOURCE instead of the bin, and dried-batch after --film-basis. In both cases take out the --bin-support and --bin-assumption of the bin too.",
                            slot = typed(&fields[0])
                        ),
                    ));
                }
                let declaration = self.declaration(&fields[1], &fields[4..])?;
                insert(&mut self.excluded, &fields[0], (mass, declaration), flag)?;
            }
            "--immobile-remainder" => {
                let fields = take(arguments, cursor, 2, flag)?;
                text(&fields[1], "immobile-remainder premise")?;
                insert(&mut self.remainders, &fields[0], fields[1].clone(), flag)?;
            }
            "--evaporated" => {
                let fields = take(arguments, cursor, 2, flag)?;
                text(&fields[1], "the source of --evaporated")?;
                insert(&mut self.evaporated, &fields[0], fields[1].clone(), flag)?;
            }
            "--bin-support" => {
                let fields = take(arguments, cursor, 7, flag)?;
                insert(
                    &mut self.supports,
                    &fields[0],
                    Support {
                        temperature: bounds(&fields[1..3])?,
                        concentration: bounds(&fields[3..5])?,
                        state: fields[5].clone(),
                        source: fields[6].clone(),
                    },
                    flag,
                )?;
            }
            "--bin-assumption" => {
                let fields = take(arguments, cursor, 3, flag)?;
                insert(
                    &mut self.assumptions,
                    &fields[0],
                    (fields[1].clone(), fields[2].clone()),
                    flag,
                )?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn assignment(
        &mut self,
        declaration: BinDeclaration,
        semantics: &DiffusionSpec,
    ) -> Result<NetworkMobileAssignment> {
        let id = &declaration.id;
        let support = self
            .supports
            .remove(id)
            .ok_or_else(|| missing(&format!("--bin-support for {id:?}")))?;
        let (fragment, nonreacting) = self
            .assumptions
            .remove(id)
            .ok_or_else(|| missing(&format!("--bin-assumption for {id:?}")))?;
        NetworkMobileAssignment::new(
            declaration.id,
            ConstantDiffusion::new(
                semantics.clone(),
                declaration.diffusion,
                support.temperature,
                support.concentration,
                support.state,
                support.source,
            )?,
            fragment,
            nonreacting,
        )
    }

    fn finish(mut self) -> Result<MobileBindings> {
        let semantics = self
            .semantics
            .take()
            .ok_or_else(|| missing("--diffusion-semantics"))?;
        let mut network = BTreeMap::new();
        for (key, declaration) in std::mem::take(&mut self.network) {
            network.insert(key, self.assignment(declaration, &semantics)?);
        }
        let water = self
            .water
            .take()
            .map(|declaration| self.assignment(declaration, &semantics))
            .transpose()?;
        let mut excluded = BTreeMap::new();
        for (slot, (mass_g, declaration)) in std::mem::take(&mut self.excluded) {
            excluded.insert(
                slot,
                ExcludedMobile {
                    mass_g,
                    assignment: self.assignment(declaration, &semantics)?,
                },
            );
        }
        let mut without_bin = self.supports.keys().chain(self.assumptions.keys());
        if let Some(bin) = without_bin.next() {
            return Err(premise(
                format!("a bin support or assumption refers to an undeclared mobile bin: {bin:?}"),
                &format!(
                    "Take out the --bin-support and --bin-assumption of {bin}, or declare the bin with --network-bin, --water-bin or --excluded-bin.",
                    bin = typed(bin)
                ),
            ));
        }
        Ok(MobileBindings {
            network,
            water,
            excluded,
            remainders: self.remainders,
            evaporated: self.evaporated,
        })
    }
}

impl MobileBindings {
    fn bind(mut self, bound: &BoundNetwork) -> Result<BoundMobiles> {
        let mut assignments = BTreeMap::new();
        for population in bound.input().a().iter().chain(bound.input().b()) {
            let assignment = if let Some(slot) = bound.species_slots().get(population.name()) {
                self.network
                    .remove(&(slot.clone(), population.functionality()))
                    .ok_or_else(|| invalid(format!(
                        "missing --network-bin for slot {slot:?}, functionality {}; every generated precursor requires an explicit transport mapping",
                        population.functionality(),
                    )))?
            } else if population.name() == "participating-water" {
                self.water.take().ok_or_else(|| {
                    invalid(
                        "participating water requires an explicit --water-bin transport mapping",
                    )
                })?
            } else {
                return Err(invalid(
                    "the network emitted a population with no recipe-slot or water attribution",
                ));
            };
            assignments.insert(population.name().to_owned(), assignment);
        }
        if !self.network.is_empty() || self.water.is_some() {
            return Err(invalid(
                "a network-bin selector or water-bin has no generated precursor population",
            ));
        }
        let outside: Vec<_> = bound
            .excluded_mass_g()
            .keys()
            .map(|name| format!("{name:?}"))
            .collect();
        let outside = outside.join(", ");
        for slot in self.excluded.keys().chain(self.remainders.keys()) {
            if !bound.excluded_mass_g().contains_key(slot) {
                return Err(premise(
                    format!(
                        "excluded-bin or immobile-remainder refers to slot {slot:?} outside the network-excluded mass inventory"
                    ),
                    &if outside.is_empty() {
                        "Every ingredient of this recipe takes part in the network. Take out --excluded-bin and --immobile-remainder."
                            .to_owned()
                    } else {
                        format!(
                            "Only an ingredient outside the network can be named here: {outside}."
                        )
                    },
                ));
            }
        }
        for slot in self.evaporated.keys() {
            if !bound.excluded_mass_g().contains_key(slot) {
                let why = if bound.pu().slot_masses_g().contains_key(slot) {
                    "which takes part in the network"
                } else {
                    "but the recipe has no ingredient of that name"
                };
                let repair = if outside.is_empty() {
                    "Every ingredient of this recipe takes part in the network. Take out --evaporated, and write retained-batch after --film-basis."
                        .to_owned()
                } else {
                    format!("Only an ingredient outside the network can evaporate here: {outside}.")
                };
                return Err(premise(
                    format!("--evaporated names {slot:?}, {why}"),
                    &repair,
                ));
            }
            if self.excluded.contains_key(slot) || self.remainders.contains_key(slot) {
                let (exact, about) = grams(bound.excluded_mass_g()[slot]);
                let basis = if self.evaporated.len() == 1 {
                    ", and write retained-batch after --film-basis"
                } else {
                    ""
                };
                return Err(premise(
                    format!("{slot:?} is declared both evaporated and part of the film"),
                    &format!(
                        "If all of it has left, take out its --excluded-bin with the --bin-support and --bin-assumption of that bin, and its --immobile-remainder. If it is still in the film, take out --evaporated {name}{basis}. If only a part has left, do the same, write into the recipe file only as much as is left, and lower --batch-g, if it is there, by the grams that have evaporated. The batch holds {exact} g of it{about}.",
                        name = typed(slot)
                    ),
                ));
            }
        }
        let some_evaporated = !self.evaporated.is_empty();
        let mut evaporated_slots = Vec::new();
        let mut supplements = Vec::new();
        let mut excluded_slots = Vec::new();
        let kg_per_g = RationalInterval::point(Rational::new(1, 1000)?);
        for (slot, retained_mass_g) in bound.excluded_mass_g() {
            if let Some(source) = self.evaporated.remove(slot) {
                evaporated_slots.push(EvaporatedSlot {
                    slot: slot.clone(),
                    mass_g: *retained_mass_g,
                    source,
                });
                continue;
            }
            let mut mobile_bin = None;
            let mobile_mass_g = if let Some(mobile) = self.excluded.remove(slot) {
                if mobile.mass_g.hi() > *retained_mass_g {
                    let (exact, about) = grams(*retained_mass_g);
                    return Err(premise(
                        format!(
                            "mobile mass for excluded slot {slot:?} exceeds its retained physical recipe mass"
                        ),
                        &format!(
                            "The batch holds {exact} g of it{about}. Neither limit of its --excluded-bin can be more than that."
                        ),
                    ));
                }
                let assignment = mobile.assignment;
                mobile_bin = Some(assignment.bin_id().to_owned());
                supplements.push(MobileSpecies::new(
                    assignment.bin_id(),
                    MobileOrigin::Additive,
                    mobile.mass_g.checked_mul(kg_per_g)?,
                    assignment.diffusion().clone(),
                    assignment.fragment_assumption(),
                    assignment.nonreacting_source(),
                )?);
                mobile.mass_g
            } else {
                RationalInterval::point(Rational::ZERO)
            };
            let remainder = RationalInterval::new(
                retained_mass_g.checked_sub(mobile_mass_g.hi())?,
                retained_mass_g.checked_sub(mobile_mass_g.lo())?,
            )?;
            let immobile_source = self.remainders.remove(slot);
            if remainder.hi() > Rational::ZERO && immobile_source.is_none() {
                let basis = if some_evaporated {
                    ""
                } else {
                    ", with dried-batch instead of retained-batch after --film-basis"
                };
                let (exact, about) = grams(*retained_mass_g);
                let name = typed(slot);
                let repair = if mobile_bin.is_some() {
                    format!(
                        "Its --excluded-bin does not say where all of the {exact} g{about} are. Before --bound-pu, add --immobile-remainder {name} SOURCE for what cannot move, or write {exact} for both limits of the bin if all of it can. {PARTLY}"
                    )
                } else {
                    format!(
                        "Write one of these before --bound-pu. If all of it has evaporated: --evaporated {name} SOURCE{basis}. If it is in the film and cannot move: --immobile-remainder {name} SOURCE. If some of it can move: --excluded-bin with the grams that can, and --immobile-remainder {name} SOURCE for the rest. The batch holds {exact} g of it{about}. {PARTLY} Then it is in the film."
                    )
                };
                return Err(premise(
                    format!(
                        "retained mass in excluded slot {slot:?} needs --immobile-remainder or a full-mass --excluded-bin; chemical inactivity does not establish immobility"
                    ),
                    &repair,
                ));
            }
            excluded_slots.push(ExcludedSlot {
                slot: slot.clone(),
                retained_mass_g: *retained_mass_g,
                mobile_bin,
                mobile_mass_g,
                immobile_remainder_g: remainder,
                immobile_source,
            });
        }
        Ok(BoundMobiles {
            assignments,
            supplements,
            excluded_slots,
            evaporated_slots,
        })
    }
}

#[derive(Default)]
struct TransportArgs {
    area: Option<Rational>,
    thickness: Option<Rational>,
    temperature: Option<Rational>,
    time: Option<Rational>,
    state: Option<String>,
    face: Option<Face>,
    model: Option<String>,
    max_fourier: Option<Rational>,
    fixed_domain: Option<FixedDomain>,
    experiment_source: Option<String>,
    point: bool,
}

struct TransportInput {
    experiment: SinkExperiment,
    time: Rational,
    point: bool,
}

impl TransportArgs {
    fn consume(&mut self, flag: &str, arguments: &[String], cursor: &mut usize) -> Result<bool> {
        match flag {
            "--model" => {
                let value = &take(arguments, cursor, 1, flag)?[0];
                if !matches!(value.as_str(), "early-time" | "finite-slab") {
                    return Err(invalid("--model must be early-time or finite-slab"));
                }
                set_once(&mut self.model, value.clone(), flag)?;
            }
            "--point" => {
                if self.point {
                    return Err(invalid("--point may occur only once"));
                }
                self.point = true;
            }
            "--area-m2"
            | "--thickness-m"
            | "--temperature-k"
            | "--time-s"
            | "--max-fourier-number" => {
                let value = take(arguments, cursor, 1, flag)?[0].parse::<Rational>()?;
                let target = match flag {
                    "--area-m2" => &mut self.area,
                    "--thickness-m" => &mut self.thickness,
                    "--temperature-k" => &mut self.temperature,
                    "--time-s" => &mut self.time,
                    _ => &mut self.max_fourier,
                };
                set_once(target, value, flag)?;
            }
            "--state" | "--experiment-source" => {
                let value = take(arguments, cursor, 1, flag)?[0].clone();
                let target = match flag {
                    "--state" => &mut self.state,
                    _ => &mut self.experiment_source,
                };
                set_once(target, value, flag)?;
            }
            "--face" => set_once(
                &mut self.face,
                face(&take(arguments, cursor, 1, flag)?[0])?,
                flag,
            )?,
            "--fixed-domain" => {
                let values = take(arguments, cursor, 5, flag)?;
                set_once(
                    &mut self.fixed_domain,
                    FixedDomain::new(
                        values[0].parse()?,
                        bounds(&values[1..3])?,
                        values[3].parse()?,
                        values[4].clone(),
                    )?,
                    flag,
                )?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn finish(self) -> Result<TransportInput> {
        let model = match self.model.as_deref().unwrap_or("early-time") {
            "finite-slab" => {
                if self.max_fourier.is_some() {
                    return Err(invalid(
                        "--max-fourier-number applies only to --model early-time",
                    ));
                }
                SinkModel::FiniteSlab
            }
            _ => SinkModel::EarlyTime {
                max_fourier_number: self
                    .max_fourier
                    .ok_or_else(|| missing("--max-fourier-number"))?,
            },
        };
        let time = self.time.ok_or_else(|| missing("--time-s"))?;
        if time < Rational::ZERO {
            return Err(invalid("transport time must be nonnegative"));
        }
        Ok(TransportInput {
            experiment: SinkExperiment::with_model(
                self.area.ok_or_else(|| missing("--area-m2"))?,
                self.thickness.ok_or_else(|| missing("--thickness-m"))?,
                self.temperature.ok_or_else(|| missing("--temperature-k"))?,
                self.state.ok_or_else(|| missing("--state"))?,
                self.face.ok_or_else(|| missing("--face"))?,
                model,
                self.fixed_domain.ok_or_else(|| missing("--fixed-domain"))?,
                self.experiment_source
                    .ok_or_else(|| missing("--experiment-source"))?,
            )?,
            time,
            point: self.point,
        })
    }
}

/// The original recipe and process record stays attached to the exact physical
/// batch and the selected network realization; no process command predicts conversion.
pub struct PreparedMigration {
    pub design_record: String,
    pub route: bound_pu::InputRoute,
    pub film_basis_source: String,
    pub excluded_slots: Vec<ExcludedSlot>,
    pub evaporated_slots: Vec<EvaporatedSlot>,
    pub bridge: NetworkMobileInventory,
    pub result: AccumulationResult,
    pub point: bool,
}

/// Complete recipe-bound mobile inventory before choosing a transport model.
/// This carries the original sourced recipe and excluded-slot accounting. A
/// finite-film consumer selects a realization inside these retained supports;
/// it never substitutes a separately authored inventory for the recipe.
pub struct PreparedInventory {
    pub design_record: String,
    pub(crate) route: bound_pu::InputRoute,
    pub film_basis_source: String,
    pub excluded_slots: Vec<ExcludedSlot>,
    pub evaporated_slots: Vec<EvaporatedSlot>,
    pub bridge: NetworkMobileInventory,
}

impl PreparedInventory {
    /// Exact-zero network-sol bins may be absent from the active inventory,
    /// but their declared names still belong to the original recipe binding.
    pub fn declared_bin_ids(&self) -> BTreeSet<String> {
        self.bridge
            .assignments()
            .values()
            .map(|item| item.bin_id())
            .chain(self.bridge.declared_non_sol().iter().map(|item| item.id()))
            .map(str::to_owned)
            .collect()
    }
}

/// What of the batch is in the film.
struct FilmBasis {
    /// Not the whole batch: the ingredients that `--evaporated` names have left.
    dried: bool,
    source: String,
}

impl FilmBasis {
    /// The basis and the list of evaporated ingredients must say the same.
    fn agrees_with(&self, evaporated: &BTreeMap<String, String>) -> Result<()> {
        if self.dried && evaporated.is_empty() {
            return Err(premise(
                "--film-basis dried-batch does not say what has evaporated",
                &format!(
                    "Add --evaporated SLOT SOURCE for each ingredient that has left completely. If none has, write retained-batch after --film-basis. {PARTLY}"
                ),
            ));
        }
        if let (false, Some(slot)) = (self.dried, evaporated.keys().next()) {
            return Err(premise(
                format!(
                    "--film-basis retained-batch keeps the whole batch in the film, but --evaporated names {slot:?}"
                ),
                &format!(
                    "If all of it has evaporated, write dried-batch after --film-basis. If it is in the film, take out --evaporated. {PARTLY}"
                ),
            ));
        }
        Ok(())
    }
}

#[derive(Default)]
struct RecipeInventoryArgs {
    network: NetworkArgs,
    scission: ScissionArgs,
    mobile: MobileArgs,
    inventory_source: Option<String>,
    film_basis: Option<FilmBasis>,
}

impl RecipeInventoryArgs {
    fn consume(&mut self, flag: &str, arguments: &[String], cursor: &mut usize) -> Result<bool> {
        if self.network.consume(flag, arguments, cursor)?
            || self.scission.consume(flag, arguments, cursor)?
            || self.mobile.consume(flag, arguments, cursor)?
        {
            return Ok(true);
        }
        match flag {
            "--inventory-source" => set_once(
                &mut self.inventory_source,
                take(arguments, cursor, 1, flag)?[0].clone(),
                flag,
            )?,
            "--film-basis" => {
                let values = take(arguments, cursor, 2, flag)?;
                let dried = match values[0].as_str() {
                    "retained-batch" => false,
                    "dried-batch" => true,
                    other => {
                        return Err(premise(
                            format!(
                                "--film-basis takes retained-batch or dried-batch, not {other:?}"
                            ),
                            &format!(
                                "After --film-basis, write retained-batch if the whole batch is in the film. If a solvent has evaporated completely, write dried-batch there, and add --evaporated SLOT SOURCE. {PARTLY}"
                            ),
                        ));
                    }
                };
                text(&values[1], "the source of --film-basis")?;
                let basis = FilmBasis {
                    dried,
                    source: values[1].clone(),
                };
                set_once(&mut self.film_basis, basis, flag)?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn finish(self, pu_args: &[String]) -> Result<PreparedInventory> {
        self.finish_with(pu_args, || Ok(()))
            .map(|(inventory, ())| inventory)
    }

    fn finish_with<T>(
        self,
        pu_args: &[String],
        before_read: impl FnOnce() -> Result<T>,
    ) -> Result<(PreparedInventory, T)> {
        if pu_args.first().is_none_or(|flag| flag != "--recipe") {
            return Err(invalid(
                "--bound-pu must be followed by --recipe FILE and its physical binding declarations",
            ));
        }
        let binding = self.network.finish()?;
        let scission = self.scission.finish()?;
        let mobile = self.mobile.finish()?;
        let inventory_source = self
            .inventory_source
            .ok_or_else(|| missing("--inventory-source"))?;
        let film_basis = self.film_basis.ok_or_else(|| {
            missing(if mobile.evaporated.is_empty() {
                "--film-basis retained-batch SOURCE"
            } else {
                "--film-basis dried-batch SOURCE"
            })
        })?;
        film_basis.agrees_with(&mobile.evaporated)?;
        let options = before_read()?;
        let input = bound_pu::compile_input(pu_args)?;
        let bound = binding.compile(&input.bound)?;
        let BoundMobiles {
            assignments,
            supplements,
            excluded_slots,
            evaporated_slots,
        } = mobile.bind(&bound)?;
        let film_mass_kg = input
            .bound
            .batch_mass_g()
            .checked_sub(evaporated_g(&evaporated_slots)?)?
            .checked_div(Rational::integer(1000))?;
        let bridge = match scission {
            Some(declaration) => NetworkMobileInventory::from_scission(
                &bound,
                &solve_scission(bound.input(), &declaration)?,
                film_mass_kg,
                assignments,
                supplements,
                inventory_source,
            )?,
            None => NetworkMobileInventory::from_network(
                &bound,
                &solve(bound.input())?,
                film_mass_kg,
                assignments,
                supplements,
                inventory_source,
            )?,
        };
        Ok((
            PreparedInventory {
                design_record: input.design_record,
                route: input.route,
                film_basis_source: film_basis.source,
                excluded_slots,
                evaporated_slots,
                bridge,
            },
            options,
        ))
    }
}

fn evaporated_g(slots: &[EvaporatedSlot]) -> Result<Rational> {
    slots
        .iter()
        .try_fold(Rational::ZERO, |sum, slot| sum.checked_add(slot.mass_g))
}

/// Prepare a conserved recipe-derived inventory without imposing an analytic
/// sink experiment. All recipe binding flags follow the final --bound-pu.
pub fn prepare_inventory(arguments: &[String]) -> Result<PreparedInventory> {
    design::bounded_arguments(arguments)?;
    let mut inventory = RecipeInventoryArgs::default();
    let mut cursor = 0;
    loop {
        let flag = arguments
            .get(cursor)
            .ok_or_else(|| missing("--bound-pu --recipe FILE"))?;
        cursor += 1;
        if flag == "--bound-pu" {
            return inventory.finish(&arguments[cursor..]);
        }
        if !inventory.consume(flag, arguments, &mut cursor)? {
            return Err(invalid(format!("unknown recipe inventory option {flag:?}")));
        }
    }
}

/// Locate the finite-film section only at an option boundary. Source text,
/// slot names and file paths equal to "--film" remain values. The recipe-file
/// binding grammar owns its complete prefix and rejects chemistry overrides.
pub fn prepare_inventory_for_film<T>(
    arguments: &[String],
    parse_film: impl FnOnce(&[String]) -> Result<T>,
) -> Result<(PreparedInventory, usize, T)> {
    design::bounded_arguments(arguments)?;
    let mut inventory = RecipeInventoryArgs::default();
    let mut cursor = 0;
    let pu_start = loop {
        let flag = arguments
            .get(cursor)
            .ok_or_else(|| missing("--bound-pu --recipe FILE"))?;
        cursor += 1;
        if flag == "--bound-pu" {
            break cursor;
        }
        if !inventory.consume(flag, arguments, &mut cursor)? {
            return Err(invalid(format!("unknown recipe inventory option {flag:?}")));
        }
    };
    if arguments.get(cursor).is_none_or(|flag| flag != "--recipe") {
        return Err(invalid("--bound-pu must begin with --recipe FILE"));
    }
    cursor += 1;
    take(arguments, &mut cursor, 1, "--recipe")?;
    loop {
        let boundary = cursor;
        let flag = arguments
            .get(cursor)
            .ok_or_else(|| missing("--film followed by finite-film declarations"))?;
        cursor += 1;
        if flag == "--film" {
            if cursor == arguments.len() {
                return Err(missing("finite-film declarations after --film"));
            }
            let binding = &arguments[pu_start..boundary];
            let (inventory, options) = inventory.finish_with(binding, || {
                bound_pu::recipe_file::validate_options(binding)?;
                parse_film(&arguments[cursor..])
            })?;
            return Ok((inventory, boundary, options));
        }
        let count = match flag.as_str() {
            "--batch-g" | "--expect-formulation" => 1,
            "--residual-water-g" => 4,
            "--exclude" => 2,
            _ => {
                return Err(invalid(format!(
                    "unknown recipe binding option {flag:?}; chemistry, index and route come from the file and cannot be overridden",
                )));
            }
        };
        take(arguments, &mut cursor, count, flag)?;
    }
}

pub fn prepare(arguments: &[String]) -> Result<PreparedMigration> {
    design::bounded_arguments(arguments)?;
    let mut inventory = RecipeInventoryArgs::default();
    let mut transport = TransportArgs::default();
    let mut cursor = 0;
    let pu_args = loop {
        let flag = arguments
            .get(cursor)
            .ok_or_else(|| missing("--bound-pu --recipe FILE"))?;
        cursor += 1;
        if flag == "--bound-pu" {
            break &arguments[cursor..];
        }
        if !inventory.consume(flag, arguments, &mut cursor)?
            && !transport.consume(flag, arguments, &mut cursor)?
        {
            return Err(invalid(format!(
                "unknown recipe-network migration option {flag:?}"
            )));
        }
    };
    let transport = transport.finish()?;
    let PreparedInventory {
        design_record,
        route,
        film_basis_source,
        excluded_slots,
        evaporated_slots,
        bridge,
    } = inventory.finish(pu_args)?;
    let result = if transport.point {
        point_accumulation(bridge.inventory(), &transport.experiment, transport.time)?
    } else {
        accumulate(bridge.inventory(), &transport.experiment, transport.time)?
    };
    Ok(PreparedMigration {
        design_record,
        route,
        film_basis_source,
        excluded_slots,
        evaporated_slots,
        bridge,
        result,
        point: transport.point,
    })
}

fn diffusion_json(diffusion: &ConstantDiffusion) -> String {
    format!(
        concat!(
            r#"{{"semantics":{},"value":{},"valid_temperature":{},"valid_concentration":{},"#,
            r#""state":{},"support_source":{}}}"#
        ),
        string(&SlotSemantics::Diffusion(diffusion.spec().clone()).to_text()),
        source_json(diffusion.d_m2_s(), "m^2/s"),
        quantity(diffusion.valid_temperature_k(), "K"),
        quantity(diffusion.valid_concentration_kg_m3(), "kg/m^3"),
        string(diffusion.state()),
        string(diffusion.source()),
    )
}

fn scission_json(bridge: &NetworkMobileInventory) -> String {
    let Some(result) = bridge.scission() else {
        return r#"{"status":"absent","reason":"no declared bond-scission support; original network used"}"#.into();
    };
    let reverse_gel = match result.reverse_gel() {
        ReverseGelPoint::NoInitialNetwork => {
            r#"{"status":"absent","reason":"no infinite network at any supported initial conversion"}"#.into()
        }
        ReverseGelPoint::Threshold {
            fraction,
            exact_fraction,
            includes_initial_no_network,
        } => format!(
            r#"{{"status":"estimated","scission_fraction":{},"exact_fraction":{},"includes_initial_no_network":{},"meaning":"fraction of initially formed A-B bonds lost at disappearance of the ideal infinite network"}}"#,
            interval(fraction, "1"),
            exact_fraction.map_or_else(|| "null".into(), |value| rational(value, "1")),
            includes_initial_no_network,
        ),
    };
    format!(
        concat!(
            r#"{{"status":"estimated","model":"uniform-independent-ab","bond_population":"all initially formed A-B bonds","#,
            r#""initial_conversion_a":{},"initial_conversion_b":{},"fraction_cleaved":{},"#,
            r#""occupied_bond_probability_a":{},"occupied_bond_probability_b":{},"reverse_gel":{},"#,
            r#""uncertainty":"full Cartesian support of original conversion and scission; no statistical independence of their uncertainties asserted","#,
            r#""assumptions":{},"service_time":null}}"#
        ),
        source_json(result.initial().conversion_a(), "1"),
        quantity(result.initial().conversion_b(), "1"),
        source_json(result.scission().fraction(), "1"),
        quantity(result.occupied_bond_probability_a(), "1"),
        quantity(result.occupied_bond_probability_b(), "1"),
        reverse_gel,
        strings([
            "same independent survival probability for every initially formed A-B bond",
            "precursor molecules remain intact; no new bonds, chemical products, mass loss or reaction stoichiometry",
            "post-scission precursor contributions use explicitly declared fragment pseudobins and diffusivities; no fragment-size prediction",
            "scission is a declared state sensitivity, not inferred from exposure time, process commands or a degradation mechanism",
        ].into_iter()),
    )
}

fn network_json(bridge: &NetworkMobileInventory) -> Result<String> {
    let bound = bridge.bound();
    let solution = bridge.solution();
    let (probability_a, probability_b, state_basis) = if bridge.scission().is_some() {
        (
            "occupied_bond_probability_a",
            "occupied_bond_probability_b",
            "surviving connectivity after declared scission; original chemical conversion retained in binding",
        )
    } else {
        (
            "conversion_a",
            "conversion_b",
            "original declared chemical conversion",
        )
    };
    let populations = bound
        .input()
        .a()
        .iter()
        .chain(bound.input().b())
        .map(|population| {
            let assignment = &bridge.assignments()[population.name()];
            let share = &solution.species_sol()[population.name()];
            format!(
                concat!(
                    r#"{{"precursor":{},"slot":{},"functionality":{},"initial_mass_fraction":{},"sol_share":{},"#,
                    r#""mobile_bin":{},"fragment_assumption":{},"nonreacting_source":{},"diffusion":{}}}"#
                ),
                string(population.name()),
                bound.species_slots().get(population.name()).map_or_else(|| "null".into(), |slot| string(slot)),
                population.functionality(),
                rational(share.initial_mass_fraction(), "1"),
                interval(share.sol_fraction(), "1"),
                string(assignment.bin_id()),
                string(assignment.fragment_assumption()),
                string(assignment.nonreacting_source()),
                diffusion_json(assignment.diffusion()),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let endpoint_numerics = [solution.low_conversion(), solution.high_conversion()]
        .into_iter()
        .map(|point| {
            let receipt = point.receipt();
            format!(
                r#"{{{}:{},{}:{},"iterations":{},"root_width":{},"residual_upper":{}}}"#,
                string(probability_a),
                rational(point.conversion_a(), "1"),
                string(probability_b),
                rational(point.conversion_b(), "1"),
                receipt.steps,
                receipt.survival_root_width,
                receipt.midpoint_residual_upper,
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let gel = fchem_rung_network::gel_point(bound.input())?;
    Ok(format!(
        concat!(
            r#"{{"model":"ideal A-B step-growth with optional declared bond deletion","state_basis":{},"conversion_from_route":false,"binding":{},"scission":{},"regime":{},"#,
            r#""gel_point":{{"context":"initial undamaged network","squared_conversion":{},"conversion":{},"maximum_feasible_conversion_a":{},"threshold_reachable":{}}},"#,
            r#""sol_fraction":{},"mass_basis":"participating precursor inventory","correlation_status":{},"populations":[{}],"#,
            r#""endpoint_numerics":[{}],"assumptions":{}}}"#
        ),
        string(state_basis),
        network_input::binding_json(bound),
        scission_json(bridge),
        string(match solution.regime() {
            NetworkRegime::NoGel => "no-gel",
            NetworkRegime::GelThroughout => "gel-throughout",
            NetworkRegime::CrossesGel => "crosses-gel",
        }),
        gel.radicand.map_or_else(|| "null".into(), |value| rational(value, "1")),
        gel.root.map_or_else(|| "null".into(), |value| interval(value, "1")),
        rational(gel.maximum_conversion_a, "1"),
        gel.reachable,
        interval(solution.sol_fraction(), "1"),
        string(bridge.correlation_status()),
        populations,
        endpoint_numerics,
        strings([
            "equal reactivity within each family; independent branches; no intramolecular cycles",
            "one declared equivalent-count realization inside each PU property support; full property-box uncertainty is not propagated",
            "precursor masses are conserved; the optional water linker model includes no CO2 or other mass loss",
            "precursor attribution is not an identified molecular fragment-size distribution",
            "conversion is independently declared; recorded process commands are not executed",
        ].into_iter()),
    ))
}

fn excluded_json(slots: &[ExcludedSlot]) -> String {
    let rows = slots
        .iter()
        .map(|slot| {
            format!(
                concat!(
                    r#"{{"slot":{},"retained_mass":{},"mobile_bin":{},"mobile_mass":{},"immobile_remainder":{},"#,
                    r#""immobile_source":{},"relation":"retained_mass = mobile_mass + immobile_remainder; these intervals are coupled"}}"#
                ),
                string(&slot.slot),
                rational(slot.retained_mass_g, "g"),
                slot.mobile_bin.as_deref().map_or_else(|| "null".into(), string),
                quantity(slot.mobile_mass_g, "g"),
                quantity(slot.immobile_remainder_g, "g"),
                slot.immobile_source.as_deref().map_or_else(|| "null".into(), string),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("[{rows}]")
}

/// The field that lists what evaporated, or nothing if the whole batch is in the film.
fn evaporated_json(slots: &[EvaporatedSlot]) -> String {
    if slots.is_empty() {
        return String::new();
    }
    let rows: Vec<_> = slots
        .iter()
        .map(|slot| {
            format!(
                r#"{{"slot":{},"mass":{},"source":{}}}"#,
                string(&slot.slot),
                rational(slot.mass_g, "g"),
                string(&slot.source),
            )
        })
        .collect();
    format!(r#""evaporated":[{}],"#, rows.join(","))
}

fn transport_json(result: &AccumulationResult, point: bool) -> String {
    let experiment = result.experiment();
    let domain = experiment.kinematics();
    let rows = result
        .species()
        .iter()
        .map(|row| {
            format!(
                concat!(
                    r#"{{"id":{},"initial_mass":{},"fraction_transferred":{},"transferred_mass":{},"#,
                    r#""remaining_mobile_bulk_mass":{},"accumulation_kg_m2":{},"fourier_number":{}}}"#
                ),
                string(row.id()),
                quantity(row.initial_mass_kg(), "kg"),
                interval(row.fraction_transferred(), "1"),
                interval(row.transferred_mass_kg(), "kg"),
                interval(row.bulk_mass_kg(), "kg"),
                interval(row.accumulation_kg_m2(), "kg/m^2"),
                interval(row.fourier_number(), "1"),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        concat!(
            r#"{{"operation":{},"model":{},"law":{},"area":{},"thickness":{},"temperature":{},"time":{},"state":{},"face":{},"#,
            r#""source":{},"early_time_max_fourier_number":{},"numerical_method":{},"#,
            r#""fixed_domain":{{"initial_j":{},"j_support":{},"max_relative_strain":{},"source":{},"kinematic_relative_error_floor":{}}},"#,
            r#""underidentified":{},"species":[{}],"transferred_mass":{},"remaining_mobile_bulk_mass":{},"accumulation_kg_m2":{},"#,
            r#""max_fourier_number":{},"assay_recommendation":{},"product_prediction":false,"tack_verdict":false}}"#
        ),
        string(if point {
            "point-accumulation"
        } else {
            "extremal-accumulation"
        }),
        string(experiment.model().name()),
        string(experiment.model().law()),
        rational(experiment.area_m2(), "m^2"),
        rational(experiment.thickness_m(), "m"),
        rational(experiment.temperature_k(), "K"),
        rational(result.time_s(), "s"),
        string(experiment.state()),
        string(face_text(experiment.face())),
        string(experiment.source()),
        experiment
            .max_fourier_number()
            .map_or_else(|| "null".into(), |value| rational(value, "1")),
        string(match experiment.model() {
            SinkModel::EarlyTime { .. } =>
                "outward arithmetic on the semi-infinite approximation; the Fourier cutoff is a premise, not a finite-film error certificate",
            SinkModel::FiniteSlab =>
                "outward finite-slab eigenfunction series and small-time image bounds, with omitted tails enclosed; empirical model discrepancy remains unassessed",
        }),
        rational(domain.initial_j(), "1"),
        quantity(domain.j_support(), "1"),
        rational(domain.max_relative_strain(), "1"),
        string(domain.source()),
        rational(result.kinematic_relative_error_bound(), "1"),
        result.is_underidentified(),
        rows,
        interval(result.transferred_mass_kg(), "kg"),
        interval(result.bulk_mass_kg(), "kg"),
        interval(result.accumulation_kg_m2(), "kg/m^2"),
        interval(result.max_fourier_number(), "1"),
        result
            .assay_recommendation()
            .map_or_else(|| "null".into(), string),
    )
}

fn inventory_fields(
    arguments: &[String],
    design_record: &str,
    route: &bound_pu::InputRoute,
    film_basis_source: &str,
    excluded_slots: &[ExcludedSlot],
    evaporated_slots: &[EvaporatedSlot],
    bridge: &NetworkMobileInventory,
) -> Result<String> {
    let inventory = bridge.inventory();
    let bound = bridge.bound();
    let route_id = match route {
        bound_pu::InputRoute::Recipe(route) => route
            .as_ref()
            .map_or_else(|| "null".into(), |route| string(&route.id().display())),
        bound_pu::InputRoute::Declared(_) => {
            return Err(invalid(
                "recipe-network migration requires the original recipe-file route record",
            ));
        }
    };
    let excluded_mass = bound
        .excluded_mass_g()
        .values()
        .try_fold(Rational::ZERO, |sum, value| sum.checked_add(*value))?
        .checked_sub(evaporated_g(evaporated_slots)?)?;
    let film_basis = if evaporated_slots.is_empty() {
        "retained-batch"
    } else {
        "dried-batch"
    };
    let bins = inventory
        .species()
        .iter()
        .map(bin_json)
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        concat!(
            r#""arguments":{},"bound_pu":{},"physical_binding":{{"film_basis":"{}","mass_premise":{},"batch_mass":{},"#,
            r#""participating_precursor_mass":{},"retained_network_excluded_mass":{},"film_mass":{},{}"excluded_slots":{},"route_id":{},"route_executed":false}},"#,
            r#""network":{},"mobile_inventory":{{"source":{},"film_mass":{},"declared_chemical_sol_mass":{},"feasible_chemical_sol_mass":{},"#,
            r#""chemical_sol_fraction_of_full_film":{},"underidentified":{},"bins":[{}]}}"#
        ),
        strings(arguments.iter().map(String::as_str)),
        bound_pu::balance_json(bound.pu(), design_record.to_owned()),
        film_basis,
        string(film_basis_source),
        rational(bound.pu().batch_mass_g(), "g"),
        rational(bound.input().total_mass_g(), "g"),
        rational(excluded_mass, "g"),
        rational(inventory.film_mass_kg(), "kg"),
        evaporated_json(evaporated_slots),
        excluded_json(excluded_slots),
        route_id,
        network_json(bridge)?,
        string(inventory.source()),
        rational(inventory.film_mass_kg(), "kg"),
        quantity(inventory.declared_chemical_sol_mass_kg(), "kg"),
        quantity(inventory.chemical_sol_mass_kg(), "kg"),
        quantity(inventory.chemical_sol_fraction()?, "1"),
        inventory.is_underidentified(),
        bins,
    ))
}

/// Complete original binding and uncertainty support, independent of a later
/// transport scenario. Selecting profiles never upgrades these model outputs.
pub fn inventory_report(arguments: &[String], prepared: &PreparedInventory) -> Result<String> {
    Ok(format!(
        r#"{{"schema":"fchem.recipe-network-inventory.v1","ok":true,"model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[],{},"scope_limits":{}}}"#,
        inventory_fields(arguments, &prepared.design_record, &prepared.route,
            &prepared.film_basis_source, &prepared.excluded_slots, &prepared.evaporated_slots, &prepared.bridge)?,
        strings([
            if prepared.evaporated_slots.is_empty() {
                "the full physical recipe batch defines the initial film; no initial drying, gas escape or implicit aliquot scaling"
            } else {
                "the recipe batch without the evaporated ingredients defines the initial film; they are declared to have left completely before it starts, and no gas escape or implicit aliquot scaling"
            },
            "all excluded physical slots retain explicit mobile and immobile mass accounting",
            "precursor mass boxes and their shared sol total are an outer relaxation of the original conversion and scission correlations",
            "scission changes connectivity before transport and preserves original chemical conversion and precursor mass; no continuing reaction, kinetic or fragment-size law is inferred",
            "transport selections are conditional scenarios inside this retained support; source text establishes no empirical admission",
        ].into_iter()),
    ))
}

pub fn report(arguments: &[String], prepared: &PreparedMigration) -> Result<String> {
    let film = prepared.result.experiment();
    Ok(format!(
        r#"{{"schema":"fchem.recipe-network-migration.v1","ok":true,"model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[],{},"transport":{},"film_density":{},"scope_limits":{}}}"#,
        inventory_fields(arguments, &prepared.design_record, &prepared.route,
            &prepared.film_basis_source, &prepared.excluded_slots, &prepared.evaporated_slots, &prepared.bridge)?,
        transport_json(&prepared.result, prepared.point),
        rational(super::recipe_network_migration::film_density(
            prepared.bridge.inventory().film_mass_kg(), film.area_m2(), film.thickness_m())?, "kg/m^3"),
        strings([
            if prepared.evaporated_slots.is_empty() {
                "the whole physical recipe batch remains in the film; no evaporation, gas escape, drying or implicit aliquot scaling"
            } else {
                "the evaporated ingredients are declared to have left completely before the film is calculated; the rest of the recipe batch is the film, with no gas escape or implicit aliquot scaling"
            },
            "PU-excluded ingredients require separate mobile-bin or immobile-remainder assumptions; chemical inactivity is not immobility",
            "network precursor boxes plus the shared sol total relax the original conversion and, when declared, scission correlations; no hidden midpoint is selected",
            "optional scission changes connectivity before transport; its sourced fraction is not an exposure-time law or a hydrolysis reaction, and no mass disappears",
            "fragment and diffusivity declarations apply to the transported state, including its declared damage; no continuing scission during transport",
            "one perfect absorbing face and the opposite face sealed; initially uniform concentrations; fixed domain; no influx or reaction during transport",
            "no partitioning, moving-domain evolution, empirical model admission or tack prediction; declared source documents are not independently verified",
        ].into_iter()),
    ))
}

pub fn help_json() -> String {
    format!(
        r#"{{"schema":"fchem.recipe-network-migration.help.v1","ok":true,"network_flags":{},"transport_flags":{},"recipe_flags":{},"notes":{}}}"#,
        strings(network_input::HELP.iter().copied().chain([
            "--scission LOW HIGH KIND SOURCE (optional fraction of initially formed A-B bonds cleaved before transport)",
            "--scission-model uniform-independent-ab (required with --scission; both flags must be present together)",
        ])),
        strings([
            "--film-basis retained-batch|dried-batch SOURCE (required: retained-batch keeps the entire physical recipe batch in the film, dried-batch leaves out what --evaporated names. The batch size is that of the whole batch in both)",
            "--evaporated SLOT SOURCE (required with dried-batch, one per ingredient that has left completely before the film is calculated, such as a solvent; only ingredients outside the network. If only a part has left, do not name the ingredient here: write into the recipe file only as much of it as is left, and lower the batch size by the grams that have evaporated)",
            "--inventory-source SOURCE",
            "--model early-time|finite-slab (default early-time); --max-fourier-number MAX (required only for early-time)",
            "--area-m2 AREA --thickness-m LENGTH --temperature-k T --time-s TIME --state STATE --face top|substrate",
            "--fixed-domain INITIAL_J J_LOW J_HIGH MAX_RELATIVE_STRAIN SOURCE --experiment-source SOURCE",
            "--diffusion-semantics fick-mutual polymer mass-per-current-volume",
            "--network-bin SLOT FUNCTIONALITY BIN D_LOW D_HIGH KIND D_SOURCE (one for each generated slot/functionality population)",
            "--water-bin BIN D_LOW D_HIGH KIND D_SOURCE (required when the selected network contains participating water)",
            "--excluded-bin SLOT BIN MASS_LOW_G MASS_HIGH_G D_LOW D_HIGH KIND D_SOURCE (optional, one per network-excluded physical slot)",
            "--immobile-remainder SLOT SOURCE (required whenever retained excluded-slot mass is not wholly assigned to its mobile bin)",
            "--bin-support BIN T_LOW T_HIGH C_LOW C_HIGH STATE SOURCE (required for every bin)",
            "--bin-assumption BIN FRAGMENT_ASSUMPTION NONREACTING_SOURCE (required for every bin)",
            "--point (optional; refuses an underidentified inventory)",
        ].into_iter()),
        strings([
            "--bound-pu --recipe FILE (required final section; - reads one bounded UTF-8 recipe document from stdin)",
            "--residual-water-g LOW HIGH KIND SOURCE (required; excludes commanded water slots)",
            "--exclude SLOT REASON (PU inactivity only; separate transport accounting is required)",
            "--batch-g GRAMS (required for ratio recipes; must match the resolved total for mass_g recipes)",
            "--expect-formulation FULL_FORMULATION_ID (optional identity check)",
        ].into_iter()),
        strings([
            "Numbers are exact rationals; D is m^2/s, concentration is kg/m^3, excluded-bin masses are grams, time is seconds and temperature kelvin.",
            "KIND is specification, measurement or illustrative; declarations are retained but source documents are not independently verified.",
            "Functionality selects a population within a named recipe slot; no generated slot index must be guessed. Every generated precursor, including water and zero-sol populations, needs an explicit assignment.",
            "Conversion is a sourced network input, never inferred from the recorded process route; property ranges require explicit supported equivalent-count selections.",
            "Scission retains the original chemical conversion and all precursor mass. Surviving occupied-bond probabilities are distinct from chemical conversion; no kinetics, hydrolysis stoichiometry, mass loss or fragment-size distribution is inferred.",
            "When scission is declared, every fragment-bin, nonreacting and diffusion premise applies to the post-scission state. Declared source text does not independently validate that state.",
            "The film mass is the full physical PU batch converted from grams to kilograms, without what --evaporated names; participating-precursor mass alone scales the network sol shares.",
            "No diffusivity, fragment-size distribution, absent solvent or nonmobile ingredient is silently assumed. Outputs remain Estimated and unadmitted.",
        ].into_iter()),
    )
}
