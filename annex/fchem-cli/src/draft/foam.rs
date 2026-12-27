//! The drafts for a foam: what is in it once it has risen, and how much of its cooling comes back in a night.

use std::collections::BTreeMap;

use fchem_elements::{Rational, RationalInterval, Refusal};
use fchem_formulation::recipe::toml::{self, Value};
use fchem_formulation::{FoamComposition, FoamGasSupport, Operation, QuantityInput, WaterReaction};
use fchem_rung_network::digits;

use super::{Asked, Batch, Fate, Goal, about, recipe};
use crate::compare::of_recipe;
use crate::envelope::Refused;
use crate::robot::quoted;

/// What a command has to know about the capsules of a recipe.
struct Capsules {
    slot: String,
    id: String,
    /// The core in the words of a scan.
    core: String,
    /// The share of the core in the mass of a capsule, and the value to calculate with if the recipe gives one.
    range: RationalInterval,
    share: Option<Rational>,
}

/// The part of the draft after the first lines.
pub(super) fn text(asked: &Asked, batch: &Batch) -> Result<String, Refused> {
    let refused = |refusal: Refusal| of_recipe(asked.file, &refusal.into());
    let (step, label) = rise(asked.file, batch)?;
    // The draft assumes that no CO2 is left in the foam.
    let none = QuantityInput::illustrative(RationalInterval::point(Rational::ZERO), "a draft")?;
    let gas = FoamGasSupport::from_bound(&batch.bound, WaterReaction::ExhaustLimitingReagent, none)
        .map_err(refused)?;
    let (slot, _) = FoamComposition::from_batch(&gas).map_err(refused)?;
    let capsules = slot
        .map(|slot| Capsules::of(asked, batch, slot))
        .transpose()?;
    let co2 = span(gas.escaped_co2_mass_g())?;
    let mut out = String::new();
    if asked.goal == Goal::Night {
        let capsules = capsules.as_ref().ok_or_else(|| {
            Refused::usage(
                format!("{} holds no capsules, so nothing in this foam solidifies at night", asked.file),
                "Describe the capsules in the recipe file. \"Write your own recipe\" in annex/README.md shows how. `fchem draft meso foam RECIPE` also takes a foam without capsules.",
            )
        })?;
        out += &night(asked, batch, capsules, &co2);
    }
    out += &foam(asked, batch, capsules.as_ref(), &co2, (step, label));
    out += &recipe(asked, batch);
    Ok(out)
}

/// The one step in which the foam rises, counted from 0, and its word.
fn rise<'a>(file: &str, batch: &'a Batch) -> Result<(usize, &'a str), Refused> {
    let steps = batch
        .declared
        .route
        .as_ref()
        .map_or(&[][..], |route| route.ops());
    let mut rises = steps
        .iter()
        .enumerate()
        .filter_map(|(at, step)| match step {
            Operation::Foam { label } => Some((at, label.as_str())),
            _ => None,
        });
    let first = rises.next().ok_or_else(|| {
        Refused::usage(
            format!("{file} has no process step in which the foam rises"),
            "Write free-rise, foam or mould-rise as a step of its own into ops in [route]. If the file has no [route], write [route] in a line at its end and ops = [\"mix\", \"foam\"] in the next one.",
        )
    })?;
    if rises.next().is_some() {
        return Err(Refused::usage(
            format!("the foam of {file} rises in more than one process step"),
            "Leave one of these steps in the recipe file: free-rise, foam or mould-rise.",
        ));
    }
    Ok(first)
}

impl Capsules {
    fn of(asked: &Asked, batch: &Batch, slot: &str) -> Result<Self, Refused> {
        let held = batch.bound.formulation().slots().get(slot);
        let share = batch.declared.core_fractions.get(slot);
        let (Some(held), Some(share)) = (held, share) else {
            return Err(Refused::internal(format!("{slot:?} has no core")));
        };
        let range = share.input().bounds();
        let only = (range.lo() == range.hi()).then_some(range.lo());
        Ok(Self {
            slot: slot.to_owned(),
            id: held.ingredient().id().display(),
            core: core(asked, &batch.text, slot)?,
            range,
            share: share.input().nominal().or(only),
        })
    }
}

fn table(value: &Value) -> Option<&BTreeMap<String, Value>> {
    match value {
        Value::Table(table) => Some(table),
        _ => None,
    }
}

fn word<'a>(table: &'a BTreeMap<String, Value>, key: &str) -> Option<&'a str> {
    match table.get(key) {
        Some(Value::Str(word)) => Some(word),
        _ => None,
    }
}

/// The core of the capsules in the words of a scan. A recipe that has been read keeps only the id of the core, so this looks
/// into the file once more.
fn core(asked: &Asked, text: &str, slot: &str) -> Result<String, Refused> {
    let root = toml::parse(text).map_err(|refusal| of_recipe(asked.file, &refusal))?;
    let lines = match root.get("slot") {
        Some(Value::Array(lines)) => &lines[..],
        _ => &[],
    };
    let core = lines
        .iter()
        .filter_map(table)
        .find(|line| word(line, "name") == Some(slot))
        .and_then(|line| {
            let all = table(root.get("subassembly")?)?;
            table(all.get(word(line, "subassembly")?)?)?.get("core")
        })
        .ok_or_else(|| Refused::internal(format!("{slot:?} has no core in {}", asked.file)))?;
    let core = match core {
        Value::Table(core) => core,
        Value::Str(id) if id.starts_with("fchem:polymer:") => {
            return Ok(format!("polymer id {}", quoted(id)));
        }
        _ => return Ok("molecule ?".to_owned()),
    };
    if let Some(smiles) = word(core, "smiles") {
        return Ok(format!("molecule {}", quoted(smiles)));
    }
    if let Some(id) = word(core, "polymer") {
        return Ok(format!("polymer id {}", quoted(id)));
    }
    let Some(grade) = word(core, "grade") else {
        // The recipe has the id of a molecule, and a scan takes its SMILES.
        return Ok("molecule ?".to_owned());
    };
    let Some(supplier) = word(core, "supplier") else {
        return Err(Refused::usage(
            format!(
                "the core of {slot:?} is a grade without a supplier, and a scan has to name one"
            ),
            "Add supplier = \"...\" to the core in the recipe file, or name a pure compound with smiles.",
        ));
    };
    let said = |key: &str| word(core, key).unwrap_or_default();
    let digest = said("spec").trim_start_matches("blake3:");
    let values = [supplier, grade, said("spec_revision"), digest, said("tier")];
    for value in values {
        asked.check_word("core value", value)?;
    }
    let words = values.map(quoted);
    Ok(format!("grade {}", words.join(" ")))
}

/// The two ends of a range and its middle, with as few decimals as keep nearly all of it. The ends are rounded inwards, so
/// that each of the three lies in the range. For a single value the ends are rounded, and only the middle is exact.
fn span(range: RationalInterval) -> Result<[String; 3], Refused> {
    let within = |places: u32| -> Result<_, Refusal> {
        let unit = Rational::integer(10_i128.pow(places));
        let floor = |value: Rational| {
            let scaled = value.checked_mul(unit)?;
            Rational::integer(scaled.numerator().div_euclid(scaled.denominator())).checked_div(unit)
        };
        let least = floor(range.lo().checked_neg()?)?.checked_neg()?;
        let most = floor(range.hi())?;
        Ok((least, most, most.checked_sub(least)?))
    };
    let (_, _, whole) = within(6)?;
    let nearly = whole.checked_mul(Rational::new(99, 100)?)?;
    for places in 0..=6 {
        let (least, most, kept) = within(places)?;
        if kept > Rational::ZERO && kept >= nearly {
            let middle = least.checked_add(most)?.checked_div(Rational::integer(2))?;
            return Ok([least, most, middle].map(digits));
        }
    }
    let only = about(range.lo());
    Ok([only.clone(), only, digits(range.lo())])
}

/// A scan of the core. Only its core follows from the recipe. The first scan of a draft explains the places.
fn scan(capsules: &Capsules, melts: bool, first: bool) -> String {
    let (flag, branch, heat, run) = if melts {
        ("--core-dsc", "melting", "takes up when it melts", "heating")
    } else {
        (
            "--crystallization-dsc",
            "crystallization",
            "gives off when it solidifies",
            "cooling",
        )
    };
    let core = &capsules.core;
    let last = if core.ends_with('?') {
        "The recipe names the core by its id. Write its SMILES in the last line."
    } else {
        "The core in the last line is the one of the recipe."
    };
    let mut out = format!(
        "
# The heat that the core of the capsules {heat}, from a {run} scan (DSC)."
    );
    if first {
        let share = capsules
            .share
            .map(|share| format!(" of {}", digits(share)))
            .unwrap_or_default();
        out += &format!(
            "
# First the lowest and the highest value in J per gram of core. Divide a value per gram of capsule by the core share{share}.
# In the second line come the 64 digits that `b3sum FILE` prints for the file with the scan, how many K/min it ran at, and
# which {run} it was, such as 2. T-QUARANTINE says that the file may not be passed on.
# {last}"
        );
    } else {
        out += "
# The places are those of --crystallization-dsc further up.";
    }
    out += &format!(
        "
{flag} J/g-core ? ? 'no source given' 'no revision given'
  ? T-QUARANTINE {branch} ? ? 'no history given'
  {core}
"
    );
    out
}

/// What the capsules do between two uses.
fn night(asked: &Asked, batch: &Batch, capsules: &Capsules, co2: &[String; 3]) -> String {
    let [least, most, middle] = co2;
    let (slot, id) = (quoted(&capsules.slot), &capsules.id);
    let grams = about(batch.grams);
    let size = if asked.batch.is_some() {
        "\n# For an article of another size ask for another draft with its grams after --batch-g."
    } else {
        ""
    };
    let gas = if least == most {
        format!("\n# With this recipe it is {least}.")
    } else {
        format!(
            "\n# With this recipe it is {least} to {most}, as the part about the foam explains. The draft takes the middle."
        )
    };
    let (share, taken) = match capsules.share {
        Some(share) => (digits(share), "It is the one of the recipe.".to_owned()),
        None => (
            "?".to_owned(),
            format!(
                "The recipe leaves it open from {} to {}.",
                digits(capsules.range.lo()),
                digits(capsules.range.hi())
            ),
        ),
    };
    let mut out = format!(
        "
# --- The capsules at night ------------------------------------------------------------------------------------------

# The batch of {grams} g makes one article here, such as one pad. It is lighter than the batch by the CO₂ that leaves. The watts
# further below are for all of it.{size}

# The capsules of the recipe. The 1 says which time they solidify. It only stands in the answer.
--population-binding {slot} {id} 1
  'assumed: the whole article, its core melted before' 'assumed: it takes up the same heat each time'
"
    );
    out += &scan(capsules, false, true);
    out += &format!(
        "--crystallization-transfer 'assumed: the scan holds for this night'

# The heat that warms one gram of the finished foam by one kelvin while nothing melts, in J/(g K). Divide J/(kg K) by 1000.
--specific-sensible-capacity ? ? illustrative 'no source given'
--sensible-capacity-assumption 'assumed: the same at each temperature of the night'

# The command calculates one case out of all these ranges. The first number says how many grams of CO₂ have left.{gas}
# If you write a share that stays after --retained-co2-fraction, multiply these grams by 1 minus that share.
# The second number is the share of the core in a capsule. {taken}
# Then write one value from --crystallization-dsc and one from --specific-sensible-capacity.
--physical-point {middle} {share} ? ? 'assumed: one value from each range'

# --- The start and the limits of the model --------------------------------------------------------------------------

# At the start all of the core is melted. There is one kind of capsule, and one that begins to solidify is done at once.
--melting-share capsules 1
--initial-state fully-remelted
--growth instantaneous
--energy-allocation 'assumed: one kind of capsule'

# The temperature of the foam at the start, twice. All temperatures are in kelvin: 23 °C is 296.15 K. It is below the one at
# which the core begins to melt: the calculation starts when the foam has cooled that far after its use.
--initial-temperature-k ? ? illustrative 'no source given'

# The temperature at which the core begins to melt, twice.
--melting-onset-k ? ? illustrative 'no source given'

# The lowest and the highest temperature that the foam may have. Three temperatures lie between them: the one at the start,
# the one of the room, and the one at which the rate in --volume-rate was measured. The highest is below the one at which the
# core begins to melt. The capsules warm the foam when they solidify. The command refuses if it could get warmer than the
# highest temperature.
--temperature-domain ? ?

# The foam has one temperature in this model. That holds if it evens out its own temperature much faster than the room or the
# capsules change it. Fill in this line last: it needs the rate, the kelvin and the watts from below. Divide the first time by
# the second and write the result twice.
# The first time: L²/(10 a) for a foam that is L m thick and cools on both sides, and L²/(2.5 a) if it cools on one side, such
# as on a mattress. Here a is its conductivity in W/(m K), divided by its density in kg/m³ and by its heat capacity in J/(kg K).
# The second time is the smaller one of two: the heat capacity of the article in J/K divided by the watts per kelvin in
# --stage, and 1 divided by the rate at which the capsules solidify at the temperature of the room. That rate is the one in
# --volume-rate times 2.718 to the power of N. For N subtract the temperature of the room from the one at which the rate was
# measured, and divide by the kelvin in the second line of --hazard.
# Above the limit the command refuses, because one temperature no longer describes the foam well. The limit of 0.1 is assumed,
# and a foam of more than a few millimetres is often above it. You can raise it, and the answer is less exact then: against
# calculations with 20 layers, the share of solid capsules was off by about 0.05 in the worst foams with a ratio below 0.1, by
# 0.15 below 0.3 and by 0.4 below 1.
--relaxation-ratio ? ? illustrative 'no source given'
--relaxation-limit 0.1
--thermal-assumption 'assumed: one temperature in the whole foam'

# --- How fast the capsules solidify ---------------------------------------------------------------------------------

# The radius of a capsule is assumed. It changes nothing as long as it is the same number here and three times in --hazard.
--class capsules 1 0.000005 0.000005 illustrative 'assumed: 5 µm' 'assumed: intact and completely melted'

# How often per second a melted capsule begins to solidify, twice. This number and the watts in --stage decide how much comes
# back in the night, and only a measurement on your capsules can give it. If half of them are solid after t seconds at one
# temperature, it is 0.693 divided by t. For 600 s write 0.001155.
--volume-rate capsules ? ? illustrative 'no source given'
--surface-rate capsules 0 0 illustrative 'assumed: all of it is in --volume-rate'
--nucleant-rate capsules 0 0 illustrative 'assumed: all of it is in --volume-rate'

# First the temperature at which this rate was measured, twice. In the second line, by how many kelvin it has to be warmer for
# the rate to fall to 0.37 of it, twice. That takes a second measurement at another temperature: divide the difference of the
# two temperatures by the natural logarithm of the larger rate divided by the smaller one. If you have only one measurement,
# try a small and a large number, such as 1 and 8, each with its own --relaxation-ratio, and compare the answers. In the third
# line the two temperatures of --temperature-domain.
--hazard capsules 0.000005
  ? ? illustrative 'no source given'
  ? ? illustrative 'no source given'
  ? ? 0.000005 0.000005 'assumed: the rate falls by the same factor with each kelvin'

# --- The night ------------------------------------------------------------------------------------------------------

# How long in seconds. In the second line the temperature of the room, twice. In the third line how many watts leave the foam
# for each kelvin between it and the room, twice: the area in m² that gives off heat, divided by the thermal resistance in
# m² K/W of what lies over it. For a pad on a mattress take only the top. To the resistance of a blanket add about 0.1 for the
# air above it. For a night in several stages write such lines for each, with another name.
--stage night 28800 28800 illustrative 'assumed: eight hours'
  ? ? illustrative 'no source given'
  ? ? illustrative 'no source given'

# How exactly the command calculates: the longest and the shortest step in seconds, the errors allowed in K, in the solid share
# and in J, and the most work. The draft has chosen these numbers.
--controls 60 0.000001 0.000001 0.000001 0.000001 1000000

# --foam begins the part about the foam.
--foam
"
    );
    out
}

/// What is in the foam once it has risen.
fn foam(
    asked: &Asked,
    batch: &Batch,
    capsules: Option<&Capsules>,
    [least, most, _]: &[String; 3],
    (step, label): (usize, &str),
) -> String {
    let (co2, why) = if least == most {
        (least.clone(), "")
    } else if batch.ratio < Rational::ONE {
        (
            format!("{least} to {most}"),
            " The isocyanate is not enough for all, and it is open how much of\n# it the water gets.",
        )
    } else {
        (
            format!("{least} to {most}"),
            " The ranges of the data sheets leave that open.",
        )
    };
    let mut out = "
# --- The foam -------------------------------------------------------------------------------------------------------

# The reaction goes on until the isocyanate or the reactive groups are used up. A molecule of water takes two NCO groups and
# sets one CO₂ free. Nothing else leaves the batch.
--water-reaction exhaust-limiting-reagent
--loss-model co2-only
"
    .to_owned();
    let size = if asked.batch.is_some() {
        ", make --batch-g smaller by as much"
    } else {
        ""
    };
    for one in batch.of(Fate::Evaporates) {
        out += &format!(
            "
# The recipe says that {} evaporates. This command counts its {} g as a part of the foam. If it has left,
# take its line out of the recipe file{size} and ask for another draft in a new file.
",
            one.name,
            about(one.grams)
        );
    }
    out += &format!(
        "
# The batch sets {co2} g of CO₂ free.{why}
# Below stand the least and the greatest share of it that is still in the foam, from 0 to 1.
--retained-co2-fraction 0 0 illustrative 'assumed: air has taken its place'

# The step of the process in which the foam rises, counted from 0. Here it is {label}.
--whole-batch-at-foam {step} 'assumed: the whole batch is in the mixer before the foam rises'
"
    );
    if let Some(capsules) = capsules {
        out += &scan(capsules, true, asked.goal != Goal::Night);
    }
    out
}
