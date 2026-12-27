//! `fchem draft migrate recipe RECIPE`: the command for a recipe of one's own, as text for `--args`.
//!
//! These commands need some forty options, and most of them follow from the recipe: the names, what reacts, what has
//! evaporated and how much there is of each additive. `draft/foam.rs` has the commands for a foam. What only the user can know stands as `?`, and `--args` refuses a file
//! in which one is left. What the draft assumes stands as `assumed` in the place of the source, so the answer repeats it. A
//! draft is text and no result, like `fchem robot-docs`.

mod foam;

use std::path::Path;

use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::recipe::RecipePuContext;
use fchem_formulation::{BasisDecl, BoundPuBalance, QuantityInput, RecipeDecl, Role};
use fchem_rung_network::digits;

use crate::batch;
use crate::commands::of_a_recipe;
use crate::compare::of_recipe;
use crate::decide::down;
use crate::envelope::Refused;
use crate::robot::quoted;
use crate::sources::{read_file, unread};
use crate::verbs::{FileArg, VERBS};

pub(crate) const HELP: &str = "\
fchem draft migrate recipe RECIPE [--batch-g GRAMS]
fchem draft migrate recipe-history RECIPE [--batch-g GRAMS]
fchem draft meso foam RECIPE [--batch-g GRAMS]
fchem draft meso foam-coupled-recharge RECIPE [--batch-g GRAMS]
  Print the command for your own recipe file as text for --args, with a ? for each number that only you know.
  --batch-g is for a recipe in parts: the grams of all its ingredients together, also of a solvent that has left.
  To save the draft, write > FILE at the end.
";

const USAGE: &str = "Usage: fchem draft COMMAND RECIPE [--batch-g GRAMS], where COMMAND is migrate recipe, migrate recipe-history, meso foam or meso foam-coupled-recharge";

/// Global CLI markers that `words::expand` or `globals()` would intercept inside a drafted command.
const RESERVED_GLOBALS: [&str; 10] = [
    "--",
    "--args",
    "--budget-wall-s",
    "--format",
    "--help-json",
    "--json",
    "--out-receipt",
    "--quiet",
    "--schema",
    "--seed",
];

/// The command that is drafted.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Goal {
    Film,
    History,
    Foam,
    Night,
}

/// What the command line asks for.
struct Asked<'a> {
    goal: Goal,
    file: &'a str,
    batch: Option<Rational>,
    files: &'static [FileArg],
}

impl<'a> Asked<'a> {
    fn read(words: &'a [String]) -> Result<Self, Refused> {
        let usage = |what: String| Refused::usage(what, USAGE);
        let verb: Vec<_> = words.iter().take(2).map(String::as_str).collect();
        let goal = match verb[..] {
            ["migrate", "recipe"] => Goal::Film,
            ["migrate", "recipe-history"] => Goal::History,
            ["meso", "foam"] => Goal::Foam,
            ["meso", "foam-coupled-recharge"] => Goal::Night,
            [] => return Err(usage("fchem draft needs a command and a recipe".to_owned())),
            _ => {
                return Err(usage(format!(
                    "there is no draft for `fchem {}`",
                    verb.join(" ")
                )));
            }
        };
        let rest = &words[2..];
        let (mut file, mut batch) = (None, None);
        let mut rest = rest.iter();
        while let Some(word) = rest.next() {
            match word.as_str() {
                batch::OPTION if batch.is_none() => {
                    let grams = rest
                        .next()
                        .ok_or_else(|| usage(format!("a value is missing after {word}")))?;
                    batch = Some(batch::size(grams)?);
                }
                option if option.starts_with("--") => {
                    return Err(usage(format!(
                        "{option} stands twice, or fchem draft does not take it"
                    )));
                }
                _ if file.is_none() => file = Some(word.as_str()),
                other => {
                    return Err(usage(format!(
                        "fchem draft takes one recipe, not also {other:?}"
                    )));
                }
            }
        }
        let file = file.ok_or_else(|| usage("fchem draft needs a recipe file".to_owned()))?;
        if file.contains(char::is_control) {
            return Err(Refused::usage(
                format!("the path {file:?} holds a line break or another control character"),
                "Rename the file or pass a path without control characters. A draft writes each path on one line.",
            ));
        }
        let file = if file == "-" { "./-" } else { file };
        let files = VERBS
            .iter()
            .find(|entry| entry.path == verb.as_slice())
            .ok_or_else(|| Refused::internal(format!("no verb for {verb:?}")))?
            .files;
        Ok(Self {
            goal,
            file,
            batch,
            files,
        })
    }

    /// Keep a quoted value from becoming a global option or a file marker on the next invocation.
    fn check_word(&self, kind: &str, value: &str) -> Result<(), Refused> {
        if value.contains(char::is_control) {
            return Err(Refused::usage(
                format!("the {kind} {value:?} holds a line break or another control character"),
                "Rename it in the recipe. A draft writes each value on one line.",
            ));
        }
        let is_file_flag = self
            .files
            .iter()
            .any(|file| matches!(*file, FileArg::After(flag, _) if flag == value));
        if RESERVED_GLOBALS.contains(&value) || is_file_flag {
            return Err(Refused::usage(
                format!("the {kind} {value:?} matches a reserved fchem flag"),
                "Rename it in the recipe so it is not read as a flag.",
            ));
        }
        Ok(())
    }
}

/// What becomes of an ingredient.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fate {
    /// It joins the network, and some of it stays loose.
    Reacts,
    /// It is a solvent that has left.
    Evaporates,
    /// It is a solid.
    Stays,
    /// It has no part in the network and may move.
    Moves,
}

struct Ingredient {
    /// As it stands in the recipe.
    name: String,
    role: &'static str,
    grams: Rational,
    fate: Fate,
    /// The recipe gives it no reactive groups, and the command wants to hear that.
    without_groups: bool,
}

/// A recipe with the size of its batch, and what the command has to know about it.
struct Batch {
    grams: Rational,
    /// What is left of it when the solvents have gone.
    film: Rational,
    ingredients: Vec<Ingredient>,
    /// The water of the recipe with its grams, if there is any. It counts what the other ingredients hold too.
    water: Option<(String, Rational)>,
    /// The index at the nominal values, and the same as NCO groups for each active hydrogen.
    index: Rational,
    ratio: Rational,
    /// The recipe as it was read, for the drafts of a foam.
    text: String,
    declared: RecipeDecl,
    bound: BoundPuBalance,
}

/// The draft that `words` ask for.
pub(crate) fn text(words: &[String]) -> Result<String, Refused> {
    let asked = Asked::read(words)?;
    let batch = compile(&asked)?;
    let mut out = head(&asked, words);
    if matches!(asked.goal, Goal::Foam | Goal::Night) {
        out += &foam::text(&asked, &batch)?;
        return Ok(out);
    }
    out += &cure(&asked, &batch)?;
    out += &movement(&asked, &batch)?;
    // `migrate recipe` wants the part about the recipe last, and `migrate recipe-history` wants the film after it.
    if asked.goal == Goal::History {
        out += &recipe(&asked, &batch);
        out += &history(&batch);
    } else {
        out += &sink(&batch);
        out += &recipe(&asked, &batch);
    }
    Ok(out)
}

/// Read the recipe and bind it as the command will do it. So most recipes that the command cannot take are refused here already.
fn compile(asked: &Asked) -> Result<Batch, Refused> {
    let file = asked.file;
    let refused = |refusal| {
        let mut refused = of_a_recipe(of_recipe(file, &refusal));
        refused.fix = refused.fix.replace("batch_mass_g", batch::OPTION);
        refused
    };
    let bytes = read_file(Path::new(file)).map_err(|e| unread(file, &e, "Check the path."))?;
    let text = String::from_utf8(bytes)
        .map_err(|_| Refused::usage(format!("{file} is not UTF-8 text"), "Save it as UTF-8."))?;
    let declared = RecipeDecl::from_toml(&text).map_err(refused)?;
    let compiled = declared.compile().map_err(refused)?;
    if asked.batch.is_none() && *compiled.spec.entry_basis() != BasisDecl::MassGrams {
        return Err(Refused::usage(
            format!("{file} gives parts and not grams, so the draft needs the size of the batch"),
            "Add --batch-g GRAMS: the grams of all ingredients of the recipe together, also of a solvent that has left.",
        ));
    }
    for slot in &declared.slots {
        asked.check_word("name", &slot.name)?;
    }
    let without_groups = |name: &str| {
        compiled.cards.get(name).is_none_or(|card| {
            card.oh_number().is_none()
                && card.equivalent_weight().is_none()
                && card.acid_number().is_none()
        })
    };
    let outside: Vec<_> = declared
        .slots
        .iter()
        .filter(|slot| !matches!(slot.slot.role(), Role::Water | Role::Isocyanate))
        .map(|slot| slot.name.clone())
        .filter(|name| without_groups(name))
        .collect();
    // The command works at the nominal values. An OH number from 0 to 2 with the nominal 0 has no groups there.
    let acids = declared.target_index.is_some_and(|index| index.count_acids);
    let idle = |name: &str| {
        compiled.cards.get(name).is_some_and(|card| {
            let assays = [
                card.oh_number().map(|one| one.input()),
                card.acid_number().filter(|_| acids).map(|one| one.input()),
            ];
            card.equivalent_weight().is_none()
                && assays
                    .into_iter()
                    .flatten()
                    .all(|one| one.nominal().is_some_and(|value| value.is_zero()))
        })
    };
    let context = RecipePuContext {
        batch_mass_g: asked.batch,
        residual_water_g: QuantityInput::illustrative(
            RationalInterval::point(Rational::ZERO),
            "a draft",
        )?,
        inactive: outside
            .iter()
            .map(|name| (name.clone(), "a draft".to_owned()))
            .collect(),
    };
    let recipe = declared.bind_pu(&context).map_err(refused)?;
    let bound: &BoundPuBalance = recipe.bound();
    let mut ingredients = Vec::new();
    let mut film = bound.batch_mass_g();
    for slot in &declared.slots {
        let (name, role) = (&slot.name, slot.slot.role());
        let grams = bound.slot_masses_g()[name];
        if role == Role::Water || grams.is_zero() {
            continue;
        }
        let demand = bound.active_h_by_slot().get(name);
        let fate = if role == Role::Isocyanate
            || demand.is_some_and(|h| h.hi() > Rational::ZERO) && !idle(name)
        {
            Fate::Reacts
        } else if slot.slot.volatile() {
            film = film.checked_sub(grams)?;
            Fate::Evaporates
        } else if matches!(role, Role::Filler | Role::PcmCapsule | Role::Matrix) {
            Fate::Stays
        } else {
            Fate::Moves
        };
        ingredients.push(Ingredient {
            name: name.clone(),
            role: role.name(),
            grams,
            fate,
            without_groups: outside.contains(name),
        });
    }
    let index = compiled
        .achieved_index_nominal
        .as_ref()
        .ok_or_else(|| Refused::internal("a bound recipe has no index"))?
        .value
        .lo();
    let water = declared
        .slots
        .iter()
        .find(|slot| slot.slot.role() == Role::Water);
    let water = water.map(|slot| (slot.name.clone(), bound.commanded_water_mass_g()));
    Ok(Batch {
        grams: bound.batch_mass_g(),
        film,
        ingredients,
        water: water.filter(|(_, grams)| !grams.is_zero()),
        index,
        ratio: index.checked_div(Rational::integer(100))?,
        bound: bound.clone(),
        text,
        declared,
    })
}

impl Batch {
    fn of(&self, fate: Fate) -> impl Iterator<Item = &Ingredient> {
        self.ingredients.iter().filter(move |one| one.fate == fate)
    }

    /// The name of each loose part.
    fn loose(&self) -> Vec<String> {
        let moving = |one: &&Ingredient| matches!(one.fate, Fate::Reacts | Fate::Moves);
        let mut names: Vec<_> = self
            .ingredients
            .iter()
            .filter(moving)
            .map(|one| loose(&one.name))
            .collect();
        names.extend(self.water.iter().map(|(name, _)| loose(name)));
        names
    }
}

/// The name of the loose part of an ingredient. No two are the same, because the names in a recipe differ.
fn loose(name: &str) -> String {
    format!("loose-{name}")
}

/// Grams for a reader. An exact fraction would say nothing.
fn about(grams: Rational) -> String {
    let exact = digits(grams);
    if exact.len() < 9 && !exact.contains('/') {
        return exact;
    }
    let value = grams.numerator() as f64 / grams.denominator() as f64;
    let places = (3 - value.log10().floor() as i32).clamp(0, 12) as usize;
    format!("{value:.places$}")
}

fn head(asked: &Asked, words: &[String]) -> String {
    let (question, verb, article) = match asked.goal {
        Goal::Film => (
            "What can leave a coating that has not cured completely, starting from its recipe?",
            "migrate recipe",
            "coating",
        ),
        Goal::History => (
            "Where does the loose part of a coating go in use, first under a foil and then under a cloth?",
            "migrate recipe-history",
            "coating",
        ),
        Goal::Foam => (
            "What is in a foam once it has risen, starting from its recipe?",
            "meso foam",
            "foam",
        ),
        Goal::Night => (
            "How much of its cooling does a foam get back in a night, starting from its recipe?",
            "meso foam-coupled-recharge",
            "foam",
        ),
    };
    let words: Vec<&str> = words
        .iter()
        .map(|word| {
            if word == "-" {
                asked.file
            } else {
                word.as_str()
            }
        })
        .collect();
    let made = crate::robot::command_line(&words);
    format!(
        "# {question}
# This is the text of: fchem draft {made}
#
# Write a number in the place of each ? and save the file. Then run it in this folder, where the path of the recipe starts:
#
#   fchem --args FILE
#
# A number can look like 0.05, 1e-15 or 1/3. Two numbers in a row are the lowest and the highest value. If you know one
# number, write it twice. After a range stands where it comes from (illustrative, specification or measurement) and a source
# in your own words. Write yours in the place of 'no source given'.
#
# Where you read 'assumed', the draft has chosen. Check that line, change it if your {article} is different, and write your
# own reason there. The answer repeats it.

{verb}
"
    )
}

/// The cure, and what of the batch is in the film.
fn cure(asked: &Asked, batch: &Batch) -> Result<String, Refused> {
    let (whole, film) = (about(batch.grams), about(batch.film));
    let (index, factor) = (about(batch.index), about(batch.ratio));
    let nco = if batch.ratio == Rational::ONE {
        "The recipe has an index of 100, so it is the same for the NCO groups.".to_owned()
    } else {
        format!(
            "This is not the share of the NCO groups.\n# The recipe has an index of {index}. If you know the share of the NCO groups, multiply it by {factor} and write the result."
        )
    };
    let most = if batch.ratio < Rational::ONE {
        // Rounded down, because the command refuses a number above the limit.
        let limit = down(batch.ratio)?;
        format!(
            "\n# The isocyanate is not enough for more than {}.",
            limit.trim_end_matches('0')
        )
    } else {
        String::new()
    };
    let sign = if batch.ratio > Rational::ONE {
        " A result above 1 is a sign of it."
    } else {
        ""
    };
    let mut out = format!(
        "
# --- The cure -------------------------------------------------------------------------------------------------------

# The share of the OH and other active-hydrogen groups that have reacted, from 0 to 1. {nco}
# That holds if the NCO groups have reacted with nothing but this recipe. Moisture from the air uses them up too. Then the
# result is too high, and the answer shows too few loose parts.{sign}
# In that case write a range that begins lower.{most}
--conversion ? ? illustrative 'no source given'

# The amounts come from the recipe, with the nominal value of each data sheet.
--inventory-source 'the recipe and the cure'
--select-nominals
"
    );
    let size = if asked.batch.is_some() {
        " and a smaller --batch-g"
    } else {
        ""
    };
    if batch.of(Fate::Evaporates).next().is_none() {
        out += &format!(
            "
# The whole batch of {whole} g is in the film.
--film-basis retained-batch 'assumed: nothing evaporates'
"
        );
    } else {
        out += &format!(
            "
# Of the batch of {whole} g, {film} g are in the film. What --evaporated names has left completely. If some of it is still
# there, write only that much into the recipe file, with volatile = false{size}, and ask for another draft in a new file.
--film-basis dried-batch 'assumed: everything else is in the film'
"
        );
        for one in batch.of(Fate::Evaporates) {
            out += &format!(
                "--evaporated {} 'assumed: has evaporated completely'\n",
                quoted(&one.name)
            );
        }
    }
    if batch.water.is_some() {
        out += "
# The draft counts each water molecule as a link between two isocyanate groups. The command knows no other way. The CO₂ that
# it sets free still counts as a part of the film.
--water-network bifunctional-linker
";
    }
    Ok(out)
}

/// What can move in the film.
fn movement(asked: &Asked, batch: &Batch) -> Result<String, Refused> {
    let later = if asked.goal == Goal::History {
        "\n# Each later line with the loose name is needed once for each kind too."
    } else {
        ""
    };
    let mut out = format!(
        "
# --- What can move in the film, and how fast ------------------------------------------------------------------------

# The coefficients below are those of Fick's law, for movement against the polymer and mass per volume of the film.
# Nothing else can be calculated.
--diffusion-semantics fick-mutual polymer mass-per-current-volume

# A coefficient is that of the loose part in the cured film, in m²/s. It decides most of the answer. Divide a value in cm²/s by
# 10000. As a measure: if a cloth lies on a film of 50 µm, more than nine tenths of a substance have left it after a month at
# 1e-15 m²/s, and after seven hours at 1e-13 m²/s.
# The line with --bin-support says where the coefficient holds: from 288.15 to 308.15 K, from 0 to 2000 kg/m³, and in the
# state that is called cured.

# First each ingredient that reacts. A part of it is loose after the cure: single molecules, and small pieces that hang on
# nothing. Write the reactive groups per molecule in the first line and again in the second, and then the coefficient. The
# groups are a whole number. An average such as 2.7 stands for several kinds of molecule, so do not round it. Write in the
# place of the line with --functionality: --functionality-mixture NAME COUNT 'source', where COUNT is the number of kinds, and
# after it for each kind its groups, its share of the molecules and its share of the mass. Then write the three lines from
# --network-bin to --bin-assumption once for each kind, each time with a loose name of its own.{later}
# If you know only the average, take the whole numbers around it: 2.7 is 0.3 with 2 groups and 0.7 with 3. By mass that is 6/27
# and 21/27, if all kinds have the same equivalent weight.
",
    );
    let holds = |loose: &str, chemistry: &str| {
        format!(
            "--bin-support {loose} 288.15 308.15 0 2000 cured 'assumed'
--bin-assumption {loose} 'assumed: moves as whole molecules' 'assumed: {chemistry}'
"
        )
    };
    for one in batch.of(Fate::Reacts) {
        let (name, loose) = (quoted(&one.name), quoted(&loose(&one.name)));
        out += &format!(
            "
# {}: {}, {} g
--functionality {name} ? 'no source given'
--network-bin {name} ? {loose} ? ? illustrative 'no source given'
",
            one.name,
            one.role,
            about(one.grams)
        );
        out += &holds(&loose, "no longer reacts");
    }
    if let Some((name, grams)) = &batch.water {
        let loose = quoted(&loose(name));
        out += &format!(
            "
# {name}: {} g. The part of it that is loose after the cure, as water or in small pieces.
--water-bin {loose} ? ? illustrative 'no source given'
",
            about(*grams)
        );
        out += &holds(&loose, "no longer reacts");
    }
    for one in batch.of(Fate::Moves) {
        let (name, loose) = (quoted(&one.name), quoted(&loose(&one.name)));
        let mut grams = digits(one.grams);
        let mut instead = format!("write here: --immobile-remainder {name} 'your reason'");
        let mut rest = String::new();
        // Parts of a batch give long fractions, and with a few of them the command outgrows its exact numbers.
        if grams.contains('/') && one.grams > Rational::new(1, 1000)? {
            grams = down(one.grams)?;
            instead = "write your own reason in the line with --immobile-remainder.".to_owned();
            rest = format!("--immobile-remainder {name} 'less than 0.000001 g, from rounding'\n");
        }
        out += &format!(
            "
# {}: {}, {} g, outside the network. The draft lets all of it move. If it stays where it is, take out each line
# with {loose}, and {instead}
{rest}--excluded-bin {name} {loose} {grams} {grams} ? ? illustrative 'no source given'
",
            one.name,
            one.role,
            about(one.grams)
        );
        out += &holds(&loose, "does not react");
    }
    for one in batch.of(Fate::Stays) {
        out += &format!(
            "
# {}: {}, {} g, outside the network
--immobile-remainder {} 'assumed: a solid that stays where it is'
",
            one.name,
            one.role,
            about(one.grams),
            quoted(&one.name)
        );
    }
    Ok(out)
}

fn recipe(asked: &Asked, batch: &Batch) -> String {
    let mut out = format!(
        "
# --- The recipe -----------------------------------------------------------------------------------------------------

# --bound-pu begins this part.
--bound-pu
--recipe {}
",
        quoted(asked.file)
    );
    if let Some(size) = asked.batch {
        out += &format!("{} {}\n", batch::OPTION, digits(size));
    }
    out += "
# The line for water in the recipe file has to count the water that the other ingredients hold too. If it does not, change it
# there and leave this 0.
--residual-water-g 0 0 illustrative 'assumed: the recipe file counts all of it'
";
    let mut without = batch.ingredients.iter().filter(|one| one.without_groups);
    if let Some(first) = without.next() {
        out += "\n# The recipe file gives these ingredients no reactive groups.\n";
        for one in std::iter::once(first).chain(without) {
            out += &format!(
                "--exclude {} 'no reactive groups in the recipe'\n",
                quoted(&one.name)
            );
        }
    }
    out
}

/// Area and thickness of the film. Together with the mass they have to give a density that the film can have.
fn shape(batch: &Batch) -> String {
    let film = about(batch.film);
    format!(
        "
# The dry film weighs {film} g. So its area in m² is {film}, divided by its dry thickness in µm and by its density in g/cm³.
--area-m2 ?

# The thickness of the dry film in m, not of the wet coat: 50 µm is 0.00005.
--thickness-m ?

# The temperature in K, here 25 °C. The coefficients above have to hold there. The state has the name from above too.
--temperature-k 298.15
--state cured

# The film does not swell: its volume at the start, the least and the most later, as a multiple of the dry volume, and the
# error that you allow for swelling.
--fixed-domain 1 1 1 0 'assumed: does not swell'
"
    )
}

/// The film and the question of `migrate recipe`.
fn sink(batch: &Batch) -> String {
    format!(
        "
# --- The film and the time ------------------------------------------------------------------------------------------
{}
# The time in s: a day is 86400.
--time-s ?

# The loose part leaves through the top, and the face below is closed. The film can run empty (finite-slab).
--face top
--model finite-slab
--experiment-source 'assumed: a cloth takes up all that arrives'
",
        shape(batch)
    )
}

/// The film, a foil on it and then a cloth, for `migrate recipe-history`.
fn history(batch: &Batch) -> String {
    let mut out = format!(
        "
# --- The film under a foil ------------------------------------------------------------------------------------------

# --film begins this part. The calculation divides the film into 32 layers. For a substance that moves very slowly that can be
# too coarse. Try 64 and compare.
--film
--cells 32
--geometry-source 'assumed: one even coat'
{}
# How long the foil lies on the film, in s: a day is 86400. Then the steps: first, longest and shortest in s, three allowed
# errors, and the most tries.
--time-s ?
--time-control 1 43200 0.001 1e-6 1e-12 1e-12 100000

# Now each loose part. First comes its largest amount (most) and one coefficient from its range above, in m²/s. Then 1 stands
# for an ideal mixture with the film. The part below lets nothing through. On top lies the foil. In the place of the first ?
# of that line write the volume of the foil in m³, its area times its thickness. It is the same foil in each of these lines.
# In the place of the second ? write the concentration in the foil divided by that in the film when nothing moves any more.
# The foil is empty at first, and the substance crosses over with 0.000001 m/s.
# If nothing lies on the film at first, write --sealed NAME top 'your reason' instead of the line with --reservoir.
",
        shape(batch)
    );
    let parts = batch.loose();
    for part in &parts {
        let name = quoted(part);
        out += &format!(
            "
# {part}
--select {name} most ? 'the least complete cure, and one coefficient'
--stable-gamma {name} 1 1 illustrative 'assumed: an ideal mixture'
--sealed {name} substrate 'assumed: nothing goes through'
--reservoir {name} top counterface ? 0 ? 0.000001 'assumed: empty at first, crossed with 0.000001 m/s'
"
        );
    }
    out += "
# --- Then a cloth ---------------------------------------------------------------------------------------------------

# The foil comes off with what it has taken up. A cloth takes its place that never fills up.
--history
--change-boundary top 'assumed: the foil comes off, and a cloth follows'
";
    for part in &parts {
        let name = quoted(part);
        out += &format!("--sink {name} top counterface 'assumed: takes up all that arrives'\n");
    }
    out + "--end-boundary

# How long the cloth lies on the film, in s.
--advance ?
"
}
