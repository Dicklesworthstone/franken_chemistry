//! `fchem compare`: does one recipe come out higher for every value its datasheets allow, and if not, which assay
//! could tell?
//!
//! The isocyanate index, the squared gel conversion of an ideal A–B network and the latent heat per gram each have the
//! shape that [`exact`] can bound without error. This file turns recipe files and options into that shape, and the
//! bounds into words. The sol fraction has no such shape. [`sol`] bounds it by a search over the ranges.
//!
//! The library computes every equivalent. Its own index range and gel threshold are checked against this module's at
//! run time.

mod exact;
pub(crate) mod formed;
mod sol;

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::enclosure::rational_enclosure;
use fchem_elements::{Rational, RationalInterval, Refusal};
use fchem_formulation::equivalents::{eq_cooh, eq_from_ew, eq_oh, ew_nco};
use fchem_formulation::{
    AcidNumber, AmountDecl, BasisDecl, CompiledRecipe, EquivalentWeight, FormulationRefusal,
    NcoContent, OhNumber, QuantityInput, RecipeDecl, Role, SlotDecl,
};
use fchem_rung_network::{NetworkInput, NetworkSpecies, gel_point};

use crate::envelope::{FEWER_DIGITS, Outcome, Refused};
use crate::json;
use crate::sources::Sources;
use exact::{Corner, Problem, STEPS, Settled, Share, rounded_sum};
pub(crate) use sol::sol;

/// Shared inputs that can pull the ratio either way have their corners enumerated.
const MAX_ENUMERATED: usize = 10;
const PLACES: u32 = 4;
/// Decimals tried before a limit is printed as a fraction.
const MOST_PLACES: u32 = 12;
const LABELS: [&str; 2] = ["A", "B"];

pub(crate) const INDEX_USAGE: &str =
    "fchem compare index A.toml B.toml [--shared SLOT | --shared SLOT_A=SLOT_B]...";
pub(crate) const GEL_USAGE: &str = "fchem compare gel A.toml B.toml --functionality [A:|B:]SLOT=F ... [--water-network bifunctional-linker] [--shared SLOT | --shared SLOT_A=SLOT_B]...";
pub(crate) const SOL_USAGE: &str = "fchem compare sol A.toml B.toml --functionality [A:|B:]SLOT=F ... --conversion [A:|B:]LO,HI ... [--same-conversion] [--water-network bifunctional-linker] [--shared SLOT | --shared SLOT_A=SLOT_B]...";
pub(crate) const LATENT_USAGE: &str = "fchem compare latent A.toml B.toml --capsule-heat|--core-heat [A:|B:]SLOT=LO,HI ... [--shared SLOT | --shared SLOT_A=SLOT_B]...";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Quantity {
    Index,
    Gel,
    Latent,
    Sol,
}

impl Quantity {
    const fn name(self) -> &'static str {
        match self {
            Self::Index => "isocyanate index",
            Self::Gel => "gel conversion",
            Self::Latent => "latent heat per gram",
            Self::Sol => "sol fraction",
        }
    }
    const fn unit(self) -> &'static str {
        match self {
            Self::Index => "index",
            Self::Gel => "conversion of active hydrogens",
            Self::Latent => "J/g of dosed batch",
            Self::Sol => "mass fraction of the reactive ingredients",
        }
    }
    const fn ratio_means(self) -> &'static str {
        match self {
            Self::Index => "index of A divided by index of B",
            Self::Gel => "squared gel conversion of A divided by that of B",
            Self::Latent => "latent heat per gram of A divided by that of B",
            Self::Sol => "sol fraction of A divided by that of B",
        }
    }
    const fn usage(self) -> &'static str {
        match self {
            Self::Index => INDEX_USAGE,
            Self::Gel => GEL_USAGE,
            Self::Latent => LATENT_USAGE,
            Self::Sol => SOL_USAGE,
        }
    }
}

/// What an uncertain input is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Nco,
    Oh,
    Acid,
    EqWeight,
    CapsuleHeat,
    CoreHeat,
    CoreFraction,
}

impl Kind {
    const fn name(self) -> &'static str {
        match self {
            Self::Nco => "NCO content",
            Self::Oh => "OH number",
            Self::Acid => "acid number",
            Self::EqWeight => "equivalent weight",
            Self::CapsuleHeat => "capsule heat",
            Self::CoreHeat => "core heat",
            Self::CoreFraction => "core fraction",
        }
    }
    const fn unit(self) -> &'static str {
        match self {
            Self::Nco => "mass percent",
            Self::Oh | Self::Acid => "mg KOH/g",
            Self::EqWeight => "g/eq",
            Self::CapsuleHeat => "J/g of capsules",
            Self::CoreHeat => "J/g of core",
            Self::CoreFraction => "g of core per g of capsules",
        }
    }

    /// What `grams` of the slot contribute at one value: equivalents, or the value itself for a heat or a fraction.
    fn amount(self, grams: Rational, value: Rational) -> Result<Rational, Refusal> {
        let at =
            QuantityInput::specified(RationalInterval::point(value), "one value in the range")?;
        Ok(match self {
            Self::Nco => grams.checked_div(ew_nco(&NcoContent::new(at)?)?.value.lo())?,
            Self::Oh => eq_oh(grams, &OhNumber::new(at)?)?.value.lo(),
            Self::Acid => eq_cooh(grams, &AcidNumber::new(at)?)?.value.lo(),
            Self::EqWeight => eq_from_ew(grams, &EquivalentWeight::new(at)?)?.value.lo(),
            Self::CapsuleHeat | Self::CoreHeat | Self::CoreFraction => value,
        })
    }

    /// Isocyanate and heat raise a score. Active hydrogens lower it.
    const fn upper(self) -> bool {
        !matches!(self, Self::Oh | Self::Acid | Self::EqWeight)
    }
}

/// Input limit for this PCM comparison. It catches common J/kg entries without
/// inferring a unit, converting a value or asserting a universal physical bound.
const MAX_HEAT_J_PER_G: i128 = 3000;

const OVERFLOW: &str = "FCHEM-NUM-OVERFLOW";
/// Said with every answer whose sums are rounded.
const ROUNDED: &str = "The exact fractions of these recipes are too long to calculate with. So every sum is rounded outwards by less than one part in 10^10. Each range holds the exact one, and exact_lo, exact_hi and exact_ratio are rounded too. What hangs on less than one part in 10^9 is not claimed.";

fn overflowed(refusal: &Refusal) -> bool {
    refusal.code.as_str() == OVERFLOW
}

fn core(refusal: &Refusal) -> Refused {
    let fix = if overflowed(refusal) {
        FEWER_DIGITS.to_owned()
    } else {
        refusal.next_actions.join(" ")
    };
    Refused::typed(refusal.code.as_str(), refusal.reason.clone(), fix)
}

fn at_recipe(label: &str, mut error: Refused) -> Refused {
    error.what = format!("recipe {label}: {}", error.what);
    error
}

pub(crate) fn of_recipe(label: &str, refusal: &FormulationRefusal) -> Refused {
    Refused::typed(
        refusal.code.as_str(),
        format!("recipe {label}: {}", refusal.reason),
        refusal.next_actions.join(" "),
    )
}

impl From<Refusal> for Refused {
    fn from(refusal: Refusal) -> Self {
        core(&refusal)
    }
}

/// One datasheet value of one slot.
#[derive(Clone, Debug)]
struct Stated {
    slot: String,
    kind: Kind,
    grams: Rational,
    range: RationalInterval,
}

/// One recipe file, compiled, with the stated values the comparison depends on.
struct Recipe {
    decl: RecipeDecl,
    compiled: CompiledRecipe,
    water_g: Rational,
    water_eq: Rational,
    stated: Vec<Stated>,
}

impl Recipe {
    fn read(label: &str, path: &str, sources: &Sources) -> Result<Self, Refused> {
        let text = sources
            .text(path)
            .map_err(|e| Refused::usage(format!("cannot read {path}: {e}"), "Check the path."))?;
        let decl = RecipeDecl::from_toml(text).map_err(|r| of_recipe(label, &r))?;
        let compiled = decl.compile().map_err(|r| of_recipe(label, &r))?;
        Ok(Self {
            decl,
            compiled,
            water_g: Rational::ZERO,
            water_eq: Rational::ZERO,
            stated: Vec::new(),
        })
    }

    /// Collect the water and the reactive-group assays the index depends on.
    fn reactive(mut self, label: &str) -> Result<Self, Refused> {
        let (Some(target), Some(balance)) =
            (&self.compiled.target_index, &self.compiled.balance_nominal)
        else {
            return Err(Refused::typed(
                "FCHEM-ID-MISSING-AXIS",
                format!(
                    "recipe {label} declares no target index, so its counting conventions are unknown"
                ),
                "Declare target_index with its value, count_water and, where it applies, count_amines.",
            ));
        };
        crate::batch::check_dose(&self.decl).map_err(|e| at_recipe(label, e))?;
        self.water_eq = balance.water_equivalents.lo();
        for slot in &self.decl.slots {
            let grams = self.compiled.spec.amounts()[&slot.name];
            if slot.slot.role() == Role::Water {
                self.water_g = self.water_g.checked_add(grams)?;
                continue;
            }
            let Some(card) = &slot.card else { continue };
            let assays = if slot.slot.role() == Role::Isocyanate {
                vec![(Kind::Nco, card.nco_content().map(NcoContent::input))]
            } else {
                vec![
                    (Kind::Oh, card.oh_number().map(OhNumber::input)),
                    (
                        Kind::EqWeight,
                        card.equivalent_weight().map(EquivalentWeight::input),
                    ),
                    (
                        Kind::Acid,
                        card.acid_number()
                            .filter(|_| target.count_acids)
                            .map(AcidNumber::input),
                    ),
                ]
            };
            for (kind, input) in assays {
                if let Some(input) = input.filter(|_| !grams.is_zero()) {
                    self.stated.push(Stated {
                        slot: slot.name.clone(),
                        kind,
                        grams,
                        range: input.bounds(),
                    });
                }
            }
        }
        if !self.stated.iter().any(|s| s.kind == Kind::Nco) {
            return Err(Refused::typed(
                "FCHEM-ID-MISSING-AXIS",
                format!("recipe {label} contains no isocyanate"),
                "Give the isocyanate slot a positive amount.",
            ));
        }
        Ok(self)
    }

    /// Collect the heat each capsule slot stores.
    fn capsules(mut self, side: usize, heats: &[Heat]) -> Result<Self, Refused> {
        let label = LABELS[side];
        crate::batch::check_feed(&self.decl).map_err(|e| at_recipe(label, e))?;
        for slot in &self.decl.slots {
            let grams = self.compiled.spec.amounts()[&slot.name];
            if slot.slot.role() != Role::PcmCapsule || grams.is_zero() {
                continue;
            }
            let mut stated = heats
                .iter()
                .filter(|h| h.slot == slot.name && h.side.is_none_or(|s| s == side));
            let (Some(heat), None) = (stated.next(), stated.next()) else {
                return Err(Refused::typed(
                    "FCHEM-ID-MISSING-AXIS",
                    format!(
                        "capsule slot {:?} of recipe {label} needs exactly one heat of melting",
                        slot.name
                    ),
                    "Add --capsule-heat SLOT=LO,HI in J per gram of capsules, or --core-heat SLOT=LO,HI per gram of core, from a DSC scan. A recipe file has no field for it.",
                ));
            };
            let mut inputs = vec![(heat.kind, heat.range)];
            if heat.kind == Kind::CoreHeat {
                let fraction = self.compiled.core_fractions.get(&slot.name).ok_or_else(|| {
                    Refused::typed(
                        "FCHEM-ID-MISSING-AXIS",
                        format!(
                            "capsule slot {:?} of recipe {label} states no core mass fraction",
                            slot.name
                        ),
                        "State core_mass_fraction, or give the heat per gram of capsules with --capsule-heat.",
                    )
                })?;
                inputs.push((Kind::CoreFraction, fraction.input().bounds()));
            }
            for (kind, range) in inputs {
                if range.lo() <= Rational::ZERO {
                    return Err(Refused::typed(
                        "FCHEM-ID-MISSING-AXIS",
                        format!(
                            "the {} of slot {:?} in recipe {label} may be zero",
                            kind.name(),
                            slot.name
                        ),
                        "State a range that starts above zero.",
                    ));
                }
                if kind != Kind::CoreFraction && range.hi() > Rational::integer(MAX_HEAT_J_PER_G) {
                    return Err(Refused::typed(
                        "FCHEM-RUNG-OUT-OF-DOMAIN",
                        format!(
                            "the {} of slot {:?} in recipe {label} reaches {} {}, above the comparison limit of {MAX_HEAT_J_PER_G} J/g",
                            kind.name(),
                            slot.name,
                            range.hi(),
                            kind.unit()
                        ),
                        "Check the unit of the measured heat. Divide J/kg by 1000 to obtain J/g. For example, 215000 J/kg is 215 J/g.",
                    ));
                }
                self.stated.push(Stated {
                    slot: slot.name.clone(),
                    kind,
                    grams,
                    range,
                });
            }
        }
        if self.stated.is_empty() {
            return Err(Refused::typed(
                "FCHEM-ID-MISSING-AXIS",
                format!("recipe {label} contains no phase-change capsules"),
                "Compare two recipes that each have a pcm_capsule slot.",
            ));
        }
        Ok(self)
    }

    fn ingredient(&self, slot: &str) -> Option<&fchem_formulation::IngredientRef> {
        self.decl
            .slots
            .iter()
            .find(|s| s.name == slot)
            .map(|s| s.slot.ingredient())
    }

    fn is_water(&self, slot: &str) -> bool {
        let mut slots = self.decl.slots.iter();
        slots.any(|s| s.name == slot && s.slot.role() == Role::Water)
    }

    fn slots_with_assays(&self) -> BTreeSet<&str> {
        self.stated.iter().map(|s| s.slot.as_str()).collect()
    }
}

/// One assay of one lot, and the slot it describes in either recipe.
struct Lot<'a> {
    name: String,
    kind: Kind,
    range: RationalInterval,
    users: [Option<&'a Stated>; 2],
}

/// Every assay of both recipes, with a shared lot listed once.
fn lots<'a>(
    recipes: &'a [Recipe; 2],
    shared: &BTreeMap<String, String>,
) -> Result<Vec<Lot<'a>>, Refused> {
    for (a, b) in shared {
        let kinds = |side: usize, slot: &String| -> Vec<&str> {
            let mine = recipes[side].stated.iter().filter(|s| s.slot == *slot);
            mine.map(|s| s.kind.name()).collect()
        };
        let (left, right) = (kinds(0, a), kinds(1, b));
        if left != right {
            return Err(Refused::typed(
                "FCHEM-ID-SOURCE-AMBIGUOUS",
                format!(
                    "slot {a:?} is declared to be one lot, but recipe A states its {} and recipe B its {}",
                    left.join(" and "),
                    right.join(" and ")
                ),
                "State the same quantities for that lot in both recipes, or leave out --shared for this slot.",
            ));
        }
    }
    let mut found = Vec::new();
    let mut paired = BTreeSet::new();
    for a in &recipes[0].stated {
        let twin = shared.get(&a.slot).and_then(|slot| {
            recipes[1]
                .stated
                .iter()
                .find(|b| b.slot == *slot && b.kind == a.kind)
        });
        let Some(b) = twin else {
            found.push(Lot {
                name: format!("A:{}", a.slot),
                kind: a.kind,
                range: a.range,
                users: [Some(a), None],
            });
            continue;
        };
        let lo = a.range.lo().max(b.range.lo());
        let hi = a.range.hi().min(b.range.hi());
        if lo > hi {
            return Err(Refused::typed(
                "FCHEM-ID-SOURCE-AMBIGUOUS",
                format!(
                    "slot {:?} is declared to be one lot, but recipe A states its {} as {} and recipe B as {}, which have no value in common",
                    a.slot,
                    a.kind.name(),
                    a.range,
                    b.range
                ),
                "Correct the range in one file, or leave out --shared for this slot.",
            ));
        }
        paired.insert((b.slot.as_str(), b.kind));
        found.push(Lot {
            name: if a.slot == b.slot {
                format!("A+B:{}", a.slot)
            } else {
                format!("A:{}+B:{}", a.slot, b.slot)
            },
            kind: a.kind,
            range: RationalInterval::new(lo, hi)?,
            users: [Some(a), Some(b)],
        });
    }
    for b in &recipes[1].stated {
        if !paired.contains(&(b.slot.as_str(), b.kind)) {
            found.push(Lot {
                name: format!("B:{}", b.slot),
                kind: b.kind,
                range: b.range,
                users: [None, Some(b)],
            });
        }
    }
    Ok(found)
}

/// What to add to the advice to measure something when a recipe doses its isocyanate from the target index.
///
/// Measuring does not change what is in the batch. Writing the result into such a file does: the dose is worked out
/// again, and the stated limit no longer holds.
fn dose_note(recipes: &[Recipe; 2]) -> String {
    let doses = LABELS.iter().zip(recipes).filter_map(|(label, recipe)| {
        let dosed = |d: &&SlotDecl| d.amount == AmountDecl::FromIndex;
        let slot = &recipe.decl.slots.iter().find(dosed)?.name;
        let grams = decimal(recipe.compiled.spec.amounts()[slot], false);
        Some(format!("about {grams} g of {slot} in recipe {label}"))
    });
    let doses: Vec<String> = doses.collect();
    if doses.is_empty() {
        return String::new();
    }
    format!(
        " This holds only while the dose stays at {}. A file with from_index works its dose out again from a new assay, so write the grams there first.",
        doses.join(" and ")
    )
}

/// The two recipes as an exact problem.
///
/// `lower` is the part of each lower sum that no assay changes. `weight(side, slot)` weighs a slot's active hydrogens.
fn problem(
    recipes: &[Recipe; 2],
    shared: &BTreeMap<String, String>,
    scale: [Rational; 2],
    lower: [Rational; 2],
    weight: &dyn Fn(usize, &str) -> Rational,
) -> Result<Problem, Refused> {
    let mut problem = Problem::new(scale);
    for (side, fixed) in lower.into_iter().enumerate() {
        problem.term(side, false, fixed);
    }
    // One term per assay, except that a core's heat and its fraction multiply each other.
    let mut terms: BTreeMap<(usize, &str, Kind), usize> = BTreeMap::new();
    for (side, recipe) in recipes.iter().enumerate() {
        for s in &recipe.stated {
            let (kind, factor) = match s.kind {
                Kind::CoreHeat | Kind::CoreFraction => (Kind::CoreHeat, s.grams),
                Kind::CapsuleHeat => (s.kind, s.grams),
                Kind::Nco => (s.kind, Rational::ONE),
                Kind::Oh | Kind::Acid | Kind::EqWeight => (s.kind, weight(side, &s.slot)),
            };
            terms
                .entry((side, s.slot.as_str(), kind))
                .or_insert_with(|| problem.term(side, kind.upper(), factor));
        }
    }
    let share = |side: usize, s: &Stated, range: RationalInterval| -> Result<Share, Refusal> {
        let kind = if s.kind == Kind::CoreFraction {
            Kind::CoreHeat
        } else {
            s.kind
        };
        Ok(Share {
            term: terms[&(side, s.slot.as_str(), kind)],
            ends: [
                s.kind.amount(s.grams, range.lo())?,
                s.kind.amount(s.grams, range.hi())?,
            ],
        })
    };
    for lot in lots(recipes, shared)? {
        let mut shares = [None, None];
        for (side, user) in lot.users.into_iter().enumerate() {
            if let Some(stated) = user {
                shares[side] = Some(share(side, stated, lot.range)?);
            }
        }
        problem.assay(lot.name, lot.kind, lot.range, shares)?;
    }
    let problem = problem.seal();
    if problem.enumerated().len() > MAX_ENUMERATED {
        return Err(Refused::resource(
            "FCHEM-WK-BUDGET",
            format!("more than {MAX_ENUMERATED} assays are shared"),
            "Share fewer slots. Leaving one out only makes the answer more cautious.",
        ));
    }
    Ok(problem)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    AHigher,
    BHigher,
    Equal,
    NotSeparated,
    /// Only a search can end like this. The exact comparisons always decide.
    Undecided,
}

impl Verdict {
    const fn as_str(self) -> &'static str {
        match self {
            Self::AHigher => "A_higher",
            Self::BHigher => "B_higher",
            Self::Equal => "equal",
            Self::NotSeparated => "not_separated",
            Self::Undecided => "undecided",
        }
    }
    fn of(ratio: RationalInterval) -> Self {
        if ratio.lo() > Rational::ONE {
            Self::AHigher
        } else if ratio.hi() < Rational::ONE {
            Self::BHigher
        } else if ratio.lo() == ratio.hi() {
            Self::Equal
        } else {
            Self::NotSeparated
        }
    }
    fn sentence(self, quantity: &str) -> String {
        match self {
            Self::AHigher | Self::BHigher => format!(
                "Recipe {} has the higher {quantity} for every value the files allow.",
                if self == Self::AHigher { "A" } else { "B" }
            ),
            Self::Equal => {
                format!("The two recipes have the same {quantity} for every value the files allow.")
            }
            Self::NotSeparated => {
                format!("The files do not settle which recipe has the higher {quantity}.")
            }
            Self::Undecided => format!(
                "Not decided: the search ended before it could prove which recipe has the higher {quantity}, or that the files leave it open."
            ),
        }
    }
}

/// The range of the ratio and what it decides. Sums are rounded only if their exact fractions are too long.
fn decide(
    problem: Problem,
    quantity: Quantity,
) -> Result<(Problem, RationalInterval, Verdict), Refused> {
    let ratio = match problem.ratio() {
        Err(refusal) if overflowed(&refusal) && !problem.rounded => {
            return decide(problem.rounded(), quantity);
        }
        ratio => ratio?,
    };
    let verdict = Verdict::of(ratio);
    if verdict == Verdict::NotSeparated && problem.hides_a_verdict()? {
        return Err(too_close(&format!(
            "whether both recipes have the same {0}, or one of them always has the higher {0},",
            quantity.name()
        )));
    }
    Ok((problem, ratio, verdict))
}

/// Rounding leaves a question open that exact fractions would answer.
fn too_close(question: &str) -> Refused {
    Refused::typed(
        OVERFLOW,
        format!(
            "{question} hangs on less than one part in 10^9. The exact fractions of these recipes are too long to decide it"
        ),
        FEWER_DIGITS,
    )
}

/// A decimal rounded down, or up, to `PLACES`.
pub(crate) fn decimal(value: Rational, up: bool) -> String {
    decimal_to(PLACES, value, up)
}

fn decimal_to(places: u32, value: Rational, up: bool) -> String {
    let unit = 10_i128.pow(places);
    let Ok(scaled) = value.checked_mul(Rational::integer(unit)) else {
        return value.to_string();
    };
    let (n, d) = (scaled.numerator(), scaled.denominator());
    let whole = n.div_euclid(d) + i128::from(up && n.rem_euclid(d) != 0);
    let digits = whole.unsigned_abs();
    let unit = unit.unsigned_abs();
    let sign = if whole < 0 { "-" } else { "" };
    let text = format!(
        "{sign}{}.{:0width$}",
        digits / unit,
        digits % unit,
        width = places as usize
    );
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Both ends rounded into the range, with as many decimals as it takes to keep them apart.
fn inward(range: RationalInterval) -> [String; 2] {
    let number = |text: &str| text.parse::<Rational>().ok();
    (PLACES..=MOST_PLACES)
        .map(|places| {
            [
                decimal_to(places, range.lo(), true),
                decimal_to(places, range.hi(), false),
            ]
        })
        .find(|[lo, hi]| matches!((number(lo), number(hi)), (Some(lo), Some(hi)) if lo < hi))
        .unwrap_or_else(|| [range.lo(), range.hi()].map(|end| end.to_string()))
}

fn quoted(value: Rational) -> String {
    json::string(&value.to_string())
}

/// An interval, rounded outwards for reading, with its exact ends.
fn interval(value: RationalInterval) -> String {
    format!(
        "{{\"lo\":{},\"hi\":{},\"exact_lo\":{},\"exact_hi\":{}}}",
        json::string(&decimal(value.lo(), false)),
        json::string(&decimal(value.hi(), true)),
        quoted(value.lo()),
        quoted(value.hi())
    )
}

fn list(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(","))
}

/// The positional files, the shared slots and the remaining options.
struct Arguments {
    files: [String; 2],
    shared: Vec<(String, String)>,
    functionality: Vec<(Option<usize>, String, u32)>,
    water_linker: bool,
    heats: Vec<Heat>,
    /// For each recipe, the conversion of whichever kind of group runs out first.
    conversion: [Option<RationalInterval>; 2],
    same_conversion: bool,
}

/// A heat of melting from the command line. `side` is empty when it holds for both recipes.
struct Heat {
    side: Option<usize>,
    slot: String,
    kind: Kind,
    range: RationalInterval,
}

/// Split `A:slot`, `B:slot` or `slot`.
fn one_side(text: &str) -> (Option<usize>, &str) {
    match text.split_once(':') {
        Some(("A", slot)) => (Some(0), slot),
        Some(("B", slot)) => (Some(1), slot),
        _ => (None, text),
    }
}

/// `LO,HI`. A single number has no stated uncertainty, and is not taken as exact.
fn stated_range(flag: &str, text: &str, fix: &str) -> Result<RationalInterval, Refused> {
    let Some((lo, hi)) = text.split_once(',') else {
        return Err(Refused::typed(
            "FCHEM-CLM-UNSTATED-UNCERTAINTY",
            format!("{flag} {text} gives one number without a range"),
            fix,
        ));
    };
    let number = |t: &str| t.trim().parse::<Rational>().map_err(Refused::from);
    Ok(RationalInterval::new(number(lo)?, number(hi)?)?)
}

fn arguments(quantity: Quantity, args: &[String]) -> Result<Arguments, Refused> {
    let wrong = |what: String| Refused::usage(what, format!("Usage: {}", quantity.usage()));
    let [a, b, rest @ ..] = args else {
        return Err(wrong("compare takes two recipe files".to_owned()));
    };
    if let Some(flag) = [a, b].into_iter().find(|f| f.starts_with("--")) {
        return Err(wrong(format!("expected a recipe file, found {flag}")));
    }
    let mut parsed = Arguments {
        files: [a.clone(), b.clone()],
        shared: Vec::new(),
        functionality: Vec::new(),
        water_linker: false,
        heats: Vec::new(),
        conversion: [None; 2],
        same_conversion: false,
    };
    let mut rest = rest.iter();
    while let Some(flag) = rest.next() {
        let mut value = || {
            rest.next()
                .ok_or_else(|| wrong(format!("{flag} needs a value")))
        };
        match (flag.as_str(), quantity) {
            ("--shared", _) => {
                let text = value()?;
                let (a, b) = text.split_once('=').unwrap_or((text, text));
                if parsed.shared.iter().any(|(x, y)| x == a || y == b) {
                    return Err(wrong(format!("--shared {text} repeats a slot")));
                }
                parsed.shared.push((a.to_owned(), b.to_owned()));
            }
            ("--functionality", Quantity::Gel | Quantity::Sol) => {
                let text = value()?;
                let bad = || {
                    wrong(format!(
                        "--functionality {text} is not [A:|B:]SLOT=F with F from 1 to 64"
                    ))
                };
                let (slot, f) = text.split_once('=').ok_or_else(bad)?;
                let f = f
                    .parse()
                    .ok()
                    .filter(|f| (1..=64).contains(f))
                    .ok_or_else(bad)?;
                let (side, slot) = one_side(slot);
                parsed.functionality.push((side, slot.to_owned(), f));
            }
            ("--conversion", Quantity::Sol) => {
                let text = value()?;
                let (only, range) = one_side(text);
                let range = stated_range(
                    flag,
                    range,
                    "Give the range the cure supports, as LO,HI in fractions. For full conversion write 1,1.",
                )?;
                for side in [0, 1] {
                    if only.is_none_or(|s| s == side)
                        && parsed.conversion[side].replace(range).is_some()
                    {
                        return Err(wrong(format!(
                            "--conversion {text} gives recipe {} a second range",
                            LABELS[side]
                        )));
                    }
                }
            }
            ("--same-conversion", Quantity::Sol) => parsed.same_conversion = true,
            ("--water-network", Quantity::Gel | Quantity::Sol) => {
                if value()? != "bifunctional-linker" {
                    return Err(wrong(
                        "the only water model is bifunctional-linker".to_owned(),
                    ));
                }
                parsed.water_linker = true;
            }
            ("--capsule-heat" | "--core-heat", Quantity::Latent) => {
                let text = value()?;
                let (slot, range) = text
                    .split_once('=')
                    .ok_or_else(|| wrong(format!("{flag} {text} is not [A:|B:]SLOT=LO,HI")))?;
                let (side, slot) = one_side(slot);
                parsed.heats.push(Heat {
                    side,
                    slot: slot.to_owned(),
                    kind: if flag == "--core-heat" {
                        Kind::CoreHeat
                    } else {
                        Kind::CapsuleHeat
                    },
                    range: stated_range(flag, range, "Give the range the scan supports, as LO,HI. Write the same number twice only if it is exact by definition.")?,
                });
            }
            _ if !flag.starts_with("--") => {
                return Err(wrong(format!(
                    "{flag:?} is one word too many: compare takes two recipe files, then options"
                )));
            }
            _ => return Err(wrong(format!("unknown option {flag}"))),
        }
    }
    Ok(parsed)
}

fn basis(entry: &BasisDecl) -> String {
    match entry {
        BasisDecl::MassGrams => "grams".to_owned(),
        BasisDecl::MassFraction => "mass fractions".to_owned(),
        BasisDecl::Pphp { reference } => format!(
            "parts per hundred of {}",
            reference.iter().cloned().collect::<Vec<_>>().join(" + ")
        ),
    }
}

/// Check that both files count and weigh in the same way, so their numbers mean the same thing.
fn comparable(recipes: &[Recipe; 2]) -> Result<(), Refused> {
    let [a, b] = recipes;
    if a.decl.entry_basis != b.decl.entry_basis {
        return Err(Refused::typed(
            "FCHEM-ID-ESTIMAND-MISMATCH",
            format!(
                "recipe A states its amounts as {} and recipe B as {}",
                basis(&a.decl.entry_basis),
                basis(&b.decl.entry_basis)
            ),
            "Write both recipes on one basis. Nothing is converted silently.",
        ));
    }
    let acids = |r: &Recipe| r.compiled.target_index.is_some_and(|t| t.count_acids);
    if acids(a) != acids(b) {
        return Err(Refused::typed(
            "FCHEM-ID-ESTIMAND-MISMATCH",
            "only one of the recipes counts acid groups in its index",
            "Set count_acids to the same value in both files.",
        ));
    }
    Ok(())
}

/// The slots the caller says are one lot, checked against both files.
fn shared_slots(
    recipes: &[Recipe; 2],
    asked: &[(String, String)],
) -> Result<BTreeMap<String, String>, Refused> {
    for (a, b) in asked {
        for (side, slot) in [a, b].into_iter().enumerate() {
            let known = recipes[side].slots_with_assays();
            if !known.contains(slot.as_str()) {
                return Err(Refused::usage(
                    format!(
                        "recipe {} has no slot {slot:?} that enters this comparison",
                        LABELS[side]
                    ),
                    format!(
                        "Its slots are {}.",
                        known.into_iter().collect::<Vec<_>>().join(", ")
                    ),
                ));
            }
        }
        if recipes[0].ingredient(a) != recipes[1].ingredient(b) {
            return Err(Refused::typed(
                "FCHEM-ID-SOURCE-AMBIGUOUS",
                format!(
                    "--shared pairs A:{a} with B:{b}, but the files name different ingredients or specifications there"
                ),
                "Only one ingredient can come from one lot. Correct the grade or its spec hash, or leave out this pair.",
            ));
        }
    }
    Ok(asked.iter().cloned().collect())
}

/// Slots that name the same ingredient in both files and have not been declared one lot.
fn unpaired_twins(
    recipes: &[Recipe; 2],
    shared: &BTreeMap<String, String>,
) -> Vec<(String, String)> {
    let free = |side: usize| -> Vec<&str> {
        recipes[side]
            .slots_with_assays()
            .into_iter()
            .filter(|slot| !shared.iter().any(|(a, b)| [a, b][side] == slot))
            .collect()
    };
    let (left, right) = (free(0), free(1));
    let same = |a: &str, b: &str| recipes[0].ingredient(a) == recipes[1].ingredient(b);
    let mut twins = Vec::new();
    for &a in &left {
        let matches: Vec<&str> = right.iter().copied().filter(|b| same(a, b)).collect();
        // An ingredient used in two slots of one recipe has no obvious partner.
        if let [b] = matches[..]
            && left.iter().filter(|other| same(other, b)).count() == 1
        {
            twins.push((a.to_owned(), b.to_owned()));
        }
    }
    twins
}

/// What one more exact assay could do for an undecided comparison.
struct Prospect {
    index: usize,
    a_higher: Option<Settled>,
    b_higher: Option<Settled>,
    /// The part of the declared range that would settle it.
    share: Rational,
}

fn prospects(problem: &Problem) -> Result<Vec<Prospect>, Refusal> {
    let mut found = Vec::new();
    for (index, assay) in problem.assays.iter().enumerate() {
        let a_higher = problem.settled(index, true)?;
        let b_higher = problem.settled(index, false)?;
        let mut settled = Rational::ZERO;
        for part in [a_higher, b_higher].into_iter().flatten() {
            settled = settled.checked_add(part.range.hi().checked_sub(part.range.lo())?)?;
        }
        found.push(Prospect {
            index,
            a_higher,
            b_higher,
            share: settled.checked_div(assay.range.hi().checked_sub(assay.range.lo())?)?,
        });
    }
    // Stable, so equal shares keep the files' order.
    found.sort_by_key(|x| std::cmp::Reverse(x.share));
    Ok(found)
}

/// `above 21.5738` and so on: where in its range the assay would settle the comparison.
fn region(part: Settled) -> String {
    let [from, to] = inward(part.range);
    // An end that is not excluded is an end of the stated range.
    match part.excluded {
        [true, false] => format!("above {from}"),
        [false, true] => format!("below {to}"),
        [true, true] => format!("between {from} and {to}"),
        [false, false] => "anywhere in its range".to_owned(),
    }
}

fn witness(
    problem: &Problem,
    quantity: Quantity,
    ratio: Rational,
    corner: &Corner,
    largest: bool,
) -> Result<String, Refusal> {
    let mut sides = Vec::new();
    for (side, label) in LABELS.iter().enumerate() {
        let score = problem.score(side, corner, largest)?;
        sides.push(format!(
            "\"{label}\":{}",
            json::string(&reading(quantity, score))
        ));
    }
    let values = problem.assays.iter().zip(corner).map(|(assay, &high)| {
        let value = if high {
            assay.range.hi()
        } else {
            assay.range.lo()
        };
        format!(
            "{{\"assay\":{},\"value\":{},\"unit\":{}}}",
            json::string(&assay.label()),
            quoted(value),
            json::string(assay.kind.unit())
        )
    });
    Ok(format!(
        "{{{},\"exact_ratio\":{},\"at\":{}}}",
        sides.join(","),
        quoted(ratio),
        list(values)
    ))
}

/// A score as the number a formulator reads: the index itself, or the conversion whose square was compared.
fn reading(quantity: Quantity, score: Rational) -> String {
    match quantity {
        Quantity::Index | Quantity::Latent | Quantity::Sol => decimal(score, false),
        Quantity::Gel => format!("{:.4}", rational_enclosure(score).sqrt().lo()),
    }
}

fn range_json(quantity: Quantity, range: RationalInterval) -> String {
    match quantity {
        Quantity::Index | Quantity::Latent | Quantity::Sol => interval(range),
        Quantity::Gel => {
            let root = |v| rational_enclosure(v).sqrt();
            let unit = 10_f64.powi(PLACES.cast_signed());
            // One step outwards first, so the scaling cannot round a bound inwards.
            let lo = (root(range.lo()).lo() * unit).next_down().floor() / unit;
            let hi = (root(range.hi()).hi() * unit).next_up().ceil() / unit;
            format!(
                "{{\"lo\":\"{lo:.4}\",\"hi\":\"{hi:.4}\",\"exact_lo_squared\":{},\"exact_hi_squared\":{}}}",
                quoted(range.lo()),
                quoted(range.hi())
            )
        }
    }
}

/// Makes the problem for a choice of shared lots.
type Build<'a> = dyn Fn(&BTreeMap<String, String>) -> Result<Problem, Refused> + 'a;

/// The comparison itself, as a payload. It is exact unless some exact fraction is too long.
fn report(
    quantity: Quantity,
    recipes: &[Recipe; 2],
    shared: &BTreeMap<String, String>,
    build: &Build<'_>,
    extra: &str,
) -> Outcome {
    match report_with(quantity, recipes, shared, build, extra, false) {
        Err(refused) if refused.code == OVERFLOW => {
            report_with(quantity, recipes, shared, build, extra, true)
        }
        done => done,
    }
}

fn report_with(
    quantity: Quantity,
    recipes: &[Recipe; 2],
    shared: &BTreeMap<String, String>,
    build: &Build<'_>,
    extra: &str,
    rounded: bool,
) -> Outcome {
    let problem = build(shared)?;
    let problem = if rounded { problem.rounded() } else { problem };
    let (problem, ratio, verdict) = decide(problem, quantity)?;
    let mut rounded = problem.rounded;
    let (least, least_at) = problem.extreme(false, &[])?;
    let (most, most_at) = problem.extreme(true, &[])?;
    let unit = quantity.unit();
    let ranges = [problem.range(0)?, problem.range(1)?];
    let overlap = ranges[0].lo() <= ranges[1].hi() && ranges[1].lo() <= ranges[0].hi();
    let separated = matches!(verdict, Verdict::AHigher | Verdict::BHigher);
    let mut answer = verdict.sentence(quantity.name());
    if overlap && separated {
        answer.push_str(
            " Their separate ranges overlap, but a shared lot moves both recipes together, so the overlap never happens in one pair of batches.",
        );
    }

    let mut next = Vec::new();
    let mut inputs = Vec::new();
    let mut advice = String::from("Nothing more needs measuring for this question.");
    if verdict == Verdict::NotSeparated {
        for prospect in prospects(&problem)? {
            let assay = &problem.assays[prospect.index];
            let name = assay.label();
            let regions: Vec<(&str, Settled)> =
                [("A", prospect.a_higher), ("B", prospect.b_higher)]
                    .into_iter()
                    .filter_map(|(label, part)| part.map(|p| (label, p)))
                    .collect();
            let when = regions.iter().map(|(label, part)| {
                let excluded: Vec<&str> = ["lo", "hi"]
                    .into_iter()
                    .zip(part.excluded)
                    .filter_map(|(end, out)| out.then_some(end))
                    .collect();
                format!(
                    "{{\"higher\":{},\"result\":{},\"range\":{},\"excluded_ends\":{}}}",
                    json::string(label),
                    json::string(&region(*part)),
                    interval(part.range),
                    json::strings(&excluded)
                )
            });
            inputs.push(format!(
                "{{\"assay\":{},\"unit\":{},\"lo\":{},\"hi\":{},\"could_settle\":{},\"settling_share_of_range\":{},\"settles_when\":{}}}",
                json::string(&name),
                json::string(assay.kind.unit()),
                json::string(&decimal(assay.range.lo(), false)),
                json::string(&decimal(assay.range.hi(), true)),
                !regions.is_empty(),
                json::string(&decimal(prospect.share, false)),
                list(when)
            ));
            if !regions.is_empty() {
                let outcomes: Vec<String> = regions
                    .iter()
                    .map(|(label, part)| {
                        format!("recipe {label} is higher if it is {}", region(*part))
                    })
                    .collect();
                next.push(format!("{name}: {}", outcomes.join(", ")));
            }
        }
        // What a capsule stores does not depend on the dose of isocyanate.
        let note = match quantity {
            Quantity::Latent => String::new(),
            Quantity::Index | Quantity::Gel | Quantity::Sol => dose_note(recipes),
        };
        advice = match next.first() {
            Some(first) => format!("Measure {first}.{note}"),
            None => {
                let [could, open] = problem.pairs()?;
                match (could.first(), open.is_empty()) {
                    (Some(pair), _) => {
                        format!("No single assay can settle it. Measure {pair} together.{note}")
                    }
                    (None, true) => {
                        "No one or two of these assays can settle it, whatever they show."
                            .to_owned()
                    }
                    (None, false) => format!(
                        "No single assay can settle it. Not decided for these pairs: {}.",
                        open.join("; ")
                    ),
                }
            }
        };
    } else {
        for assay in &problem.assays {
            inputs.push(format!(
                "{{\"assay\":{},\"unit\":{},\"lo\":{},\"hi\":{}}}",
                json::string(&assay.label()),
                json::string(assay.kind.unit()),
                json::string(&decimal(assay.range.lo(), false)),
                json::string(&decimal(assay.range.hi(), true)),
            ));
        }
    }

    // The files name ingredients, not lots, so say what one lot of each would change.
    let twins = unpaired_twins(recipes, shared);
    let mut one_lot = "null".to_owned();
    if !twins.is_empty() {
        let mut all = shared.clone();
        all.extend(twins.iter().cloned());
        let flags: Vec<String> = twins
            .iter()
            .map(|(a, b)| {
                if a == b {
                    format!("--shared {a}")
                } else {
                    format!("--shared {a}={b}")
                }
            })
            .collect();
        let options = flags.join(" ");
        // A side question must not refuse the answer to the question that was asked.
        one_lot = match build(&all).and_then(|other| decide(other, quantity)) {
            Err(refused) => format!(
                "{{\"options\":{},\"refused\":{}}}",
                json::string(&options),
                json::string(&refused.what)
            ),
            Ok((other, ratio, then)) => {
                rounded |= other.rounded;
                if then != verdict {
                    advice.push_str(&format!(
                        " If both batches use one lot of each common ingredient, add {options}: {}",
                        then.sentence(quantity.name())
                    ));
                }
                format!(
                    "{{\"options\":{},\"verdict\":{},\"ratio\":{}}}",
                    json::string(&options),
                    json::string(then.as_str()),
                    interval(ratio)
                )
            }
        };
    }

    let difference = match quantity {
        // Gel conversions are square roots, so their difference has no exact form.
        Quantity::Gel => "null".to_owned(),
        Quantity::Index | Quantity::Latent | Quantity::Sol => {
            let (bounds, attained) = problem.difference()?;
            format!(
                "{{\"bounds\":{},\"unit\":{},\"attained\":{attained}}}",
                interval(bounds),
                json::string(unit)
            )
        }
    };
    let witnesses = match verdict {
        Verdict::NotSeparated => list([
            witness(&problem, quantity, least, &least_at, false)?,
            witness(&problem, quantity, most, &most_at, true)?,
        ]),
        _ => "[]".to_owned(),
    };
    let pairs_used = shared
        .iter()
        .map(|(a, b)| format!("{{\"A\":{},\"B\":{}}}", json::string(a), json::string(b)));
    let ids = [0, 1].map(|i| json::string(&recipes[i].compiled.spec.id().display()));
    let mut assumptions = vec![
        "Every true value lies inside its stated range.",
        "Ingredients are separate lots unless --shared says otherwise.",
        "Masses are the commanded ones. Weighing error is not included.",
        "The settling results are for an exact assay. The whole error range of a real one must clear the limit.",
        "The settling share is a share of the stated range, not a probability.",
    ];
    if rounded {
        assumptions.push(ROUNDED);
    }
    Ok(format!(
        "{{\"schema\":\"fchem.compare.v1\",\"quantity\":{},\"answer\":{},\"verdict\":{},\"advice\":{},\"ranges\":{{\"A\":{},\"B\":{},\"unit\":{}}},\"ranges_overlap\":{overlap},\"ratio\":{},\"ratio_means\":{},\"difference\":{difference},\"witnesses\":{witnesses},\"assays\":{},\"next_measurements\":{},\"shared_lots\":{},\"if_one_lot_each\":{one_lot},\"stated_as_one_value\":{},\"formulation_ids\":{{\"A\":{},\"B\":{}}},{extra}\"assumptions\":{}}}",
        json::string(quantity.name()),
        json::string(&answer),
        json::string(verdict.as_str()),
        json::string(&advice),
        range_json(quantity, ranges[0]),
        range_json(quantity, ranges[1]),
        json::string(unit),
        interval(ratio),
        json::string(quantity.ratio_means()),
        list(inputs),
        json::strings(&next),
        list(pairs_used),
        json::strings(&problem.exact),
        ids[0],
        ids[1],
        json::strings(&assumptions)
    ))
}

/// Both files, with the assays their isocyanate balance depends on.
fn both(files: &[String; 2], sources: &Sources) -> Result<[Recipe; 2], Refused> {
    let recipes = [
        Recipe::read(LABELS[0], &files[0], sources)?.reactive(LABELS[0])?,
        Recipe::read(LABELS[1], &files[1], sources)?.reactive(LABELS[1])?,
    ];
    comparable(&recipes)?;
    Ok(recipes)
}

const fn every_group_once(_side: usize, _slot: &str) -> Rational {
    Rational::ONE
}

/// Each side is `scale` times isocyanate groups over active hydrogens.
fn balance(
    recipes: &[Recipe; 2],
    shared: &BTreeMap<String, String>,
    scale: Rational,
) -> Result<Problem, Refused> {
    let water = [recipes[0].water_eq, recipes[1].water_eq];
    problem(recipes, shared, [scale; 2], water, &every_group_once)
}

/// Whether two numbers agree to within `most`, as a share of the first.
fn close(a: Rational, b: Rational, most: f64) -> bool {
    let float = |v: Rational| v.numerator() as f64 / v.denominator() as f64;
    (float(b) / float(a) - 1.0).abs() < most
}

/// Whether one side's range is the one that the library gives. If its exact fractions are too long here, the rounded
/// range must enclose the library's closely.
fn confirms(problem: &Problem, side: usize, known: RationalInterval) -> Result<bool, Refusal> {
    match problem.range(side) {
        Err(refusal) if overflowed(&refusal) => {
            let own = problem.clone().rounded().range(side)?;
            Ok(own.lo() <= known.lo()
                && known.hi() <= own.hi()
                && close(own.lo(), known.lo(), 1e-9)
                && close(own.hi(), known.hi(), 1e-9))
        }
        own => Ok(own? == known),
    }
}

pub(crate) fn index(args: &[String], sources: &Sources) -> Outcome {
    let hundred = Rational::integer(100);
    let parsed = arguments(Quantity::Index, args)?;
    let recipes = both(&parsed.files, sources)?;
    let apart = balance(&recipes, &BTreeMap::new(), hundred)?;
    for (side, recipe) in recipes.iter().enumerate() {
        let library = recipe
            .compiled
            .achieved_index_range
            .as_ref()
            .map(|c| c.value);
        let confirmed = match library {
            Some(known) => confirms(&apart, side, known)?,
            None => false,
        };
        if !confirmed {
            return Err(Refused::internal(format!(
                "recipe {} has another index range here than in `fchem formulate recipe`",
                LABELS[side]
            )));
        }
    }
    let shared = shared_slots(&recipes, &parsed.shared)?;
    let build = |s: &BTreeMap<String, String>| balance(&recipes, s, hundred);
    report(Quantity::Index, &recipes, &shared, &build, "")
}

/// The heat the capsules take up if every core melts, per gram of dosed batch.
pub(crate) fn latent(args: &[String], sources: &Sources) -> Outcome {
    let parsed = arguments(Quantity::Latent, args)?;
    let read = |side: usize| {
        Recipe::read(LABELS[side], &parsed.files[side], sources)?.capsules(side, &parsed.heats)
    };
    let recipes = [read(0)?, read(1)?];
    for heat in &parsed.heats {
        let used = [0, 1].into_iter().any(|side| {
            heat.side.is_none_or(|s| s == side)
                && recipes[side]
                    .slots_with_assays()
                    .contains(heat.slot.as_str())
        });
        if !used {
            return Err(Refused::usage(
                format!(
                    "a heat is given for {:?}, which is not a capsule slot",
                    heat.slot
                ),
                "Name a pcm_capsule slot.",
            ));
        }
    }
    let mut batch = [Rational::ZERO; 2];
    for (total, recipe) in batch.iter_mut().zip(&recipes) {
        for grams in recipe.compiled.spec.amounts().values() {
            *total = total.checked_add(*grams)?;
        }
    }
    let shared = shared_slots(&recipes, &parsed.shared)?;
    let build = |s: &BTreeMap<String, String>| {
        problem(&recipes, s, [Rational::ONE; 2], batch, &every_group_once)
    };
    report(
        Quantity::Latent,
        &recipes,
        &shared,
        &build,
        "\"model\":\"An upper limit: every capsule survives and every core melts fully. Heat per gram of everything dosed, before gas leaves. It does not say that the material melts at skin temperature, or how fast.\",",
    )
}

/// The functionality of every reactive slot of both recipes.
fn functionalities(
    recipes: &[Recipe; 2],
    parsed: &Arguments,
) -> Result<[BTreeMap<String, u32>; 2], Refused> {
    let mut found: [BTreeMap<String, u32>; 2] = Default::default();
    for (only, slot, f) in &parsed.functionality {
        let mut used = false;
        for side in [0, 1] {
            if only.is_none_or(|s| s == side)
                && recipes[side].slots_with_assays().contains(slot.as_str())
            {
                used = true;
                if found[side]
                    .insert(slot.clone(), *f)
                    .is_some_and(|old| old != *f)
                {
                    return Err(Refused::usage(
                        format!(
                            "slot {slot:?} of recipe {} has two functionalities",
                            LABELS[side]
                        ),
                        "Give each slot one. Use A:SLOT=F and B:SLOT=F when the recipes differ.",
                    ));
                }
            }
        }
        if !used {
            let mut slots = BTreeSet::new();
            for side in [0, 1] {
                if only.is_none_or(|s| s == side) {
                    slots.extend(recipes[side].slots_with_assays());
                }
            }
            let near: Vec<&str> = slots
                .iter()
                .copied()
                .filter(|known| crate::distance(slot, known) <= 2)
                .collect();
            let fix = if !near.is_empty() {
                format!("Did you mean {}?", near.join(" or "))
            } else if slots.is_empty() {
                "Neither recipe has an isocyanate or active-hydrogen assay.".to_owned()
            } else {
                let slots: Vec<&str> = slots.into_iter().collect();
                format!(
                    "Name a slot with an isocyanate or active-hydrogen assay: {}.",
                    slots.join(", ")
                )
            };
            return Err(Refused::usage(
                format!("--functionality names {slot:?}, which has no reactive-group assay"),
                fix,
            ));
        }
    }
    for side in [0, 1] {
        let missing: Vec<&str> = recipes[side]
            .slots_with_assays()
            .into_iter()
            .filter(|slot| !found[side].contains_key(*slot))
            .collect();
        if !missing.is_empty() {
            return Err(Refused::typed(
                "FCHEM-ID-MISSING-AXIS",
                format!(
                    "recipe {} does not say how many groups each molecule carries in {}",
                    LABELS[side],
                    missing.join(", ")
                ),
                "Add --functionality SLOT=F for each, from the supplier's data. A recipe file has no field for it.",
            ));
        }
    }
    Ok(found)
}

/// Whether a recipe gels at every value in its ranges.
///
/// With `N` isocyanate groups of functionality `fB`, `H` active hydrogens and `S = (fB - 1) Σ Hᵢ(fᵢ - 1)`, the squared
/// threshold conversion of the hydrogens is `N/S`. It lies below full conversion of both kinds when `N < S` and `H² < N·S`.
///
/// `S` grows with every input, so the first is hardest at the most isocyanate and the fewest hydrogens. The second is
/// hardest at the least isocyanate. There `N·S - H²` is the least, over λ, of `N·S - 2λH + λ²`, and for each λ that is
/// linear: least with the most hydrogens from every input up to some functionality and the fewest from the others. So only
/// those corners need a look.
fn always_gels(
    recipe: &Recipe,
    groups: &BTreeMap<String, u32>,
    arms: u32,
) -> Result<bool, Refused> {
    match gels_with(recipe, groups, arms, None) {
        Err(refusal) if overflowed(&refusal) => {
            let gels = gels_with(recipe, groups, arms, Some(false))?;
            if gels != gels_with(recipe, groups, arms, Some(true))? {
                return Err(too_close("whether a recipe gels at every stated value"));
            }
            Ok(gels)
        }
        done => Ok(done?),
    }
}

/// `rounded` rounds every sum against the answer "yes" (`false`) or in favour of it (`true`).
fn gels_with(
    recipe: &Recipe,
    groups: &BTreeMap<String, u32>,
    arms: u32,
    rounded: Option<bool>,
) -> Result<bool, Refusal> {
    // `helps` says whether a larger sum makes a gel more likely.
    let total = |terms: &[Rational], helps: bool| match rounded {
        Some(yes) => rounded_sum(terms, STEPS, helps == yes),
        None => terms
            .iter()
            .try_fold(Rational::ZERO, |sum, term| sum.checked_add(*term)),
    };
    let (mut isocyanate, mut hydrogens) = ([Rational::ZERO; 2], Vec::new());
    for s in &recipe.stated {
        let ends = [s.range.lo(), s.range.hi()].map(|value| s.kind.amount(s.grams, value));
        let [a, b] = ends;
        let (a, b) = (a?, b?);
        let ends = [a.min(b), a.max(b)];
        if s.kind == Kind::Nco {
            isocyanate = ends;
        } else {
            hydrogens.push((groups[&s.slot], ends));
        }
    }
    let others = |f: u32| Rational::integer(i128::from(f) - 1);
    let sums = |high_up_to: u32| {
        // A water molecule links two groups.
        let (mut h, mut s) = (vec![recipe.water_eq], vec![recipe.water_eq]);
        for (f, ends) in &hydrogens {
            let amount = ends[usize::from(*f <= high_up_to)];
            h.push(amount);
            s.push(amount.checked_mul(others(*f))?);
        }
        let s = total(&s, true)?.checked_mul(others(arms))?;
        Ok::<_, Refusal>((total(&h, false)?, s))
    };
    // More isocyanate can leave too few hydrogens, and less of it too few isocyanate groups.
    let isocyanate = [
        total(&isocyanate[..1], true)?,
        total(&isocyanate[1..], false)?,
    ];
    if isocyanate[1] >= sums(0)?.1 {
        return Ok(false);
    }
    for f in std::iter::once(0).chain(hydrogens.iter().map(|(f, _)| *f)) {
        let (h, s) = sums(f)?;
        if h.checked_mul(h)? >= isocyanate[0].checked_mul(s)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn functionality_json(groups: &[BTreeMap<String, u32>; 2]) -> String {
    let sides = LABELS.iter().zip(groups).map(|(label, groups)| {
        let each: Vec<String> = groups
            .iter()
            .map(|(slot, f)| format!("{}:{f}", json::string(slot)))
            .collect();
        format!("\"{label}\":{{{}}}", each.join(","))
    });
    sides.collect::<Vec<_>>().join(",")
}

fn water_connects(recipes: &[Recipe; 2], parsed: &Arguments) -> Result<(), Refused> {
    if !parsed.water_linker && recipes.iter().any(|r| !r.water_g.is_zero()) {
        return Err(Refused::typed(
            "FCHEM-ID-MISSING-AXIS",
            "water takes part, and the network model needs to know how it connects",
            "Add --water-network bifunctional-linker to treat each water molecule as a two-group linker.",
        ));
    }
    Ok(())
}

/// One lot of an ingredient has one functionality.
fn one_functionality(
    groups: &[BTreeMap<String, u32>; 2],
    shared: &BTreeMap<String, String>,
) -> Result<(), Refused> {
    for (a, b) in shared {
        let (left, right) = (groups[0][a], groups[1][b]);
        if left != right {
            return Err(Refused::typed(
                "FCHEM-ID-SOURCE-AMBIGUOUS",
                format!(
                    "slot {a:?} is declared to be one lot, but it has {left} groups per molecule in recipe A and {right} in recipe B"
                ),
                "Give that lot one functionality, or leave out --shared for this slot.",
            ));
        }
    }
    Ok(())
}

/// The library's squared gel threshold for one recipe at one corner of its own ranges. `short` rounds every amount to
/// nine digits first, because the library multiplies more sums than this file does.
fn library_threshold(
    recipe: &Recipe,
    groups: &BTreeMap<String, u32>,
    value: &dyn Fn(&Stated) -> Rational,
    short: bool,
) -> Result<Option<Rational>, Refusal> {
    let keep = |v: Rational| {
        if short {
            rounded_sum(&[v], 100_000_000, false)
        } else {
            Ok(v)
        }
    };
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for stated in &recipe.stated {
        let f = groups[&stated.slot];
        let molecules = stated
            .kind
            .amount(stated.grams, value(stated))?
            .checked_div(Rational::integer(f.into()))?;
        let name = format!("{} {}", stated.slot, stated.kind.name());
        let species = NetworkSpecies::new(name, f, keep(molecules)?, keep(stated.grams)?)?;
        if stated.kind == Kind::Nco {
            b.push(species)
        } else {
            a.push(species)
        }
    }
    if !recipe.water_g.is_zero() {
        let molecules = recipe.water_eq.checked_div(Rational::integer(2))?;
        a.push(NetworkSpecies::new(
            "water",
            2,
            keep(molecules)?,
            keep(recipe.water_g)?,
        )?);
    }
    let unreacted = QuantityInput::specified(
        RationalInterval::point(Rational::ZERO),
        "the unreacted mixture; its gel threshold does not depend on conversion",
    )?;
    let input = NetworkInput::new(a, b, unreacted)?;
    Ok(gel_point(&input)?.radicand)
}

/// Whether both ends of one side's range are thresholds that the network model gives too.
fn network_confirms(
    problem: &Problem,
    side: usize,
    recipe: &Recipe,
    groups: &BTreeMap<String, u32>,
) -> Result<bool, Refusal> {
    let threshold = problem.range(side)?;
    for (largest, expected) in [(false, threshold.lo()), (true, threshold.hi())] {
        let value = |s: &Stated| {
            let more_equivalents = (s.kind == Kind::Nco) == largest;
            if more_equivalents == (s.kind != Kind::EqWeight) {
                s.range.hi()
            } else {
                s.range.lo()
            }
        };
        let found = library_threshold(recipe, groups, &value, problem.rounded)?;
        let same = |known: Rational| {
            if problem.rounded {
                close(known, expected, 1e-6)
            } else {
                known == expected
            }
        };
        if !found.is_some_and(same) {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(crate) fn gel(args: &[String], sources: &Sources) -> Outcome {
    let parsed = arguments(Quantity::Gel, args)?;
    let recipes = both(&parsed.files, sources)?;
    water_connects(&recipes, &parsed)?;
    let groups = functionalities(&recipes, &parsed)?;
    let mut scale = [Rational::ONE; 2];
    for side in [0, 1] {
        let arms = recipes[side]
            .stated
            .iter()
            .find(|s| s.kind == Kind::Nco)
            .map_or(1, |s| groups[side][&s.slot]);
        if !always_gels(&recipes[side], &groups[side], arms)? {
            return Err(Refused::typed(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                format!(
                    "recipe {} does not gel at every stated value: it branches too little, or one kind of group can run out first",
                    LABELS[side]
                ),
                "Check the functionalities and the index, or narrow the ranges. A mixture that does not gel has no gel point to compare.",
            ));
        }
        scale[side] = Rational::ONE.checked_div(Rational::integer(i128::from(arms) - 1))?;
    }
    let weight = |side: usize, slot: &str| Rational::integer(i128::from(groups[side][slot]) - 1);
    let water = [recipes[0].water_eq, recipes[1].water_eq];
    let build = |s: &BTreeMap<String, String>| {
        one_functionality(&groups, s)?;
        problem(&recipes, s, scale, water, &weight)
    };
    let apart = build(&BTreeMap::new())?;
    for side in [0, 1] {
        let check =
            |problem: &Problem| network_confirms(problem, side, &recipes[side], &groups[side]);
        let confirmed = match check(&apart) {
            Err(refusal) if overflowed(&refusal) => check(&apart.clone().rounded())?,
            done => done?,
        };
        if !confirmed {
            return Err(Refused::internal(format!(
                "recipe {} has another gel threshold here than in the network model",
                LABELS[side]
            )));
        }
    }
    let shared = shared_slots(&recipes, &parsed.shared)?;
    let extra = format!(
        "\"model\":\"Flory-Stockmayer threshold of an ideal A-B network: equal reactivity, no loops. Conversion is that of the active hydrogens.\",\"declared_functionality\":{{{}}},",
        functionality_json(&groups)
    );
    report(Quantity::Gel, &recipes, &shared, &build, &extra)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_limit_gets_the_decimals_it_needs() {
        let words = |lo: &str, hi: &str| {
            inward(RationalInterval::new(lo.parse().unwrap(), hi.parse().unwrap()).unwrap())
        };
        assert_eq!(words("21.5", "22.1"), ["21.5", "22.1"]);
        assert_eq!(words("64/3", "22"), ["21.3334", "22"]);
        // Four decimals would give 0.9504 to 0.9503.
        assert_eq!(words("0.9503125", "0.95034375"), ["0.95032", "0.95034"]);
        // Closer than any number of decimals that is tried.
        let third = ["1/3", "1000000000000001/3000000000000000"];
        assert_eq!(words(third[0], third[1]), third);
    }
}
