//! The working commands, called where they live. Nothing here calculates.
//!
//! The commands of the annex crates are the `cli` modules of their libraries. Three more are example files under
//! `crates/`, compiled in by path. Every command also builds as an example of its crate, so `cargo run --example` and
//! `fchem` run the same code.

use std::collections::BTreeMap;

use fchem_elements::Rational;
use fchem_formula::{Atom, Formula};
use fchem_formulation::basis::FEED;
use fchem_formulation::recipe::toml;
use fchem_formulation::{BasisDecl, LicenseTier, RecipeDecl, Role};

use crate::batch;
use crate::envelope::{FEWER_DIGITS, Outcome, Refused};
use crate::json::{self, Value};
use crate::robot::quoted;
use crate::sources::Sources;
use crate::verbs::{FileArg, Run, Verb};

use fchem_durability::cli::migrant_film;
use fchem_durability::cli::migrant_ledger;
use fchem_rung_meso::cli::coupled_recharge;
use fchem_rung_meso::cli::finite_bath_recharge;
use fchem_rung_meso::cli::foam;
use fchem_rung_meso::cli::foam_thermal;
use fchem_rung_meso::cli::j0_foam_recharge;
use fchem_rung_meso::cli::j0_thermal;
use fchem_rung_meso::cli::phase_stability;
use fchem_rung_meso::cli::recharge;
use fchem_rung_meso::cli::recharge_history;
use fchem_rung_meso::cli::recipe_coupled_recharge;
use fchem_rung_meso::cli::recipe_film_history;
use fchem_rung_meso::cli::recipe_foam_recharge;
use fchem_rung_meso::cli::recipe_network_migration;
use fchem_rung_meso::cli::thermal;
use fchem_rung_network::cli::ambiguity_gel;
use fchem_rung_network::cli::cure_tg;
use fchem_rung_network::cli::j0_network;
use fchem_rung_network::cli::network;

#[allow(dead_code)]
#[path = "../../../crates/fchem-formula/examples/formula.rs"]
mod formula;
#[allow(dead_code)]
#[path = "../../../crates/fchem-formulation/examples/pu.rs"]
mod pu;
#[allow(dead_code)]
#[path = "../../../crates/fchem-formulation/examples/recipe.rs"]
mod recipe;

const ILLUSTRATIVE: &str = "--illustrative";

/// Call a command's `execute` and read its record.
macro_rules! run {
    ($call:expr) => {{
        let done = $call;
        read_record(&done.output, done.exit_code)
    }};
}

/// Turn a command's printed record and exit code into an outcome. The record becomes the payload unchanged.
fn read_record(output: &str, exit_code: u8) -> Outcome {
    let output = output.trim_end();
    let broken =
        |e: String| Refused::internal(format!("a command printed a malformed record: {e}"));
    let mut lines = Vec::new();
    for line in output.lines() {
        lines.push(Value::parse(line).map_err(broken)?);
    }
    let Some(last @ Value::Object(fields)) = lines.last() else {
        return Err(broken("no JSON object".to_owned()));
    };
    let payload = if lines.len() == 1 {
        output.to_owned()
    } else {
        // The migrant ledger prints one line per step.
        format!(
            "{{\"records\":[{}]}}",
            output.lines().collect::<Vec<_>>().join(",")
        )
    };
    if exit_code == 0 {
        return Ok(payload);
    }
    // Most commands put the code beside the reason. The migrant commands put both in a `refusal` object.
    let refusal = match last.get("refusal") {
        Some(nested @ Value::Object(_)) => nested,
        _ => last,
    };
    let code = refusal
        .get("code")
        .or_else(|| refusal.get("refusal"))
        .and_then(Value::as_str)
        .ok_or_else(|| broken("a refusal without a code".to_owned()))?;
    let reason = refusal
        .get("reason")
        .and_then(Value::as_str)
        .unwrap_or(code);
    let actions: Vec<&str> = refusal
        .get("next_actions")
        .and_then(Value::as_array)
        .unwrap_or_default()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let more = lines.len() > 1
        || fields.iter().any(|(key, _)| {
            !matches!(
                key.as_str(),
                "schema" | "ok" | "code" | "refusal" | "reason" | "next_actions"
            )
        });
    let fix = if actions.is_empty() {
        "Run the verb with --help.".to_owned()
    } else {
        actions.join(" ")
    };
    let (reason, fix) = for_the_command_line(code, reason, fix);
    Err(Refused {
        payload: more.then_some(payload),
        ..Refused::typed(code, reason, fix)
    })
}

/// Advice of the libraries that is about an option without naming it: a part of the refusal, and what to add.
const OPTIONS: [(&str, &str); 3] = [
    (
        "needs an explicit per-slot residual-water selection",
        "The option is `--residual-water SLOT GRAMS`, before `--bound-pu`.",
    ),
    (
        "requires an explicit network connectivity model",
        "The option is `--water-network bifunctional-linker`, before `--bound-pu`.",
    ),
    (
        "has no PU accounting declaration",
        "The option is `--exclude SLOT REASON`, after `--bound-pu`.",
    ),
];

/// The libraries word a refusal for programmers. This gives the code once, names the option, and says what helps against
/// too many digits in a recipe file.
fn for_the_command_line<'a>(code: &str, reason: &'a str, fix: String) -> (&'a str, String) {
    let once = reason
        .strip_prefix(code)
        .and_then(|rest| rest.strip_prefix(": "))
        .unwrap_or(reason);
    if code == "FCHEM-NUM-OVERFLOW" {
        return (once, FEWER_DIGITS.to_owned());
    }
    let option = OPTIONS.iter().find(|(part, _)| once.contains(part));
    let fix = match option {
        Some((_, name)) => format!("{fix} {name}"),
        None => fix.replace("omit batch_mass_g", "leave out `--batch-g`"),
    };
    (once, fix)
}

/// The next option boundary after one built-in `--illustrative` option at `cursor`, if `args[cursor]` is one.
fn illustrative_step(path: &[&str], args: &[String], cursor: usize) -> Option<usize> {
    let fixed = |arity: usize| {
        let next = cursor + 1 + arity;
        (next <= args.len()).then_some(next)
    };
    let interval = |stop_help: bool| {
        let values = args[cursor + 1..]
            .iter()
            .take_while(|arg| !arg.starts_with("--") && (!stop_help || *arg != "-h"))
            .count();
        (1..=2).contains(&values).then_some(cursor + 1 + values)
    };
    match (path, args[cursor].as_str()) {
        (["network"], "--point" | "--isocyanate-functionality") => fixed(1),
        (["network"], "--conversion" | "--scission") => interval(true),
        (["meso", "foam-thermal"], "--specs" | "--specimen" | "--counterface") => fixed(1),
        (
            ["meso", "foam-thermal"],
            "--article-point"
            | "--temperature-domain"
            | "--observed-foam-temperature-domain"
            | "--observed-counterface-temperature-domain",
        ) => fixed(2),
        (["meso", "foam-thermal"], "--observed-contact-window") => fixed(3),
        (
            ["meso", "foam-thermal"],
            "--retained-co2"
            | "--bulk-k"
            | "--bulk-rho"
            | "--bulk-cp"
            | "--foam-temperature"
            | "--counterface-temperature"
            | "--time",
        ) => interval(false),
        (["meso", "foam-recharge"], "--surface") => fixed(0),
        (["meso", "foam-recharge"], "--time" | "--batch-scale") => fixed(1),
        (
            ["meso", "foam-recharge"],
            "--retained-co2" | "--enthalpy-j-g-core" | "--growth-seconds",
        ) => fixed(2),
        _ => None,
    }
}

/// Where `--illustrative` stands at an option boundary of `path`'s built-in worked case.
fn illustrative_at(path: &[&str], args: &[String]) -> Option<usize> {
    if !matches!(
        path,
        ["network"] | ["meso", "foam-thermal" | "foam-recharge"]
    ) {
        return None;
    }
    let mut cursor = 0;
    while cursor < args.len() {
        if args[cursor] == ILLUSTRATIVE {
            return Some(cursor);
        }
        cursor = illustrative_step(path, args, cursor)?;
    }
    None
}

/// `args` without `--illustrative`, when it stands at an option boundary of `path`'s built-in worked case.
fn illustrative(path: &[&str], args: &[String]) -> Option<Vec<String>> {
    let at = illustrative_at(path, args)?;
    Some([&args[..at], &args[at + 1..]].concat())
}

fn with(first: &str, rest: &[String]) -> Vec<String> {
    std::iter::once(first.to_owned())
        .chain(rest.iter().cloned())
        .collect()
}

/// The example program's flags for its two modes and its library's function, in the words of fchem's command line.
fn in_fchem_words(refused: Refused) -> Refused {
    let words = |text: &str| {
        text.replace("verify_reaction", "`fchem formula reaction`")
            .replace("--reaction", "`fchem formula reaction`")
            .replace("--balance", "`fchem formula balance`")
    };
    Refused {
        what: words(&refused.what),
        fix: words(&refused.fix),
        ..refused
    }
}

pub(crate) fn formula_parse(args: &[String], _sources: &Sources) -> Outcome {
    match args {
        [text] if !text.starts_with("--") => run!(formula::execute(args)).map_err(in_fchem_words),
        _ => Err(Refused::usage(
            "parse takes one formula",
            "Quote it as one argument: fchem formula parse 'CuSO4·5H2O'",
        )),
    }
}

pub(crate) fn formula_reaction(args: &[String], _sources: &Sources) -> Outcome {
    run!(formula::execute(&with("--reaction", args))).map_err(in_fchem_words)
}

pub(crate) fn formula_balance(args: &[String], _sources: &Sources) -> Outcome {
    run!(formula::execute(&with("--balance", args))).map_err(in_fchem_words)
}

pub(crate) fn formulate_pu(args: &[String], _sources: &Sources) -> Outcome {
    if matches!(args, [only] if only == "--help") {
        return Ok(PU_HELP.to_owned());
    }
    run!(pu::execute(args))
}

pub(crate) fn recipe_size(args: &[String]) -> Result<Option<Rational>, Refused> {
    match args {
        [option] if option.starts_with("--") && option != batch::OPTION => Err(Refused::usage(
            format!("unknown option {option:?}"),
            "Give the recipe path first. Prefix a filename starting with -- with ./.",
        )),
        [path] if path != "weighed" && path != batch::OPTION => Ok(None),
        [path, option, grams] if !path.starts_with("--") && option == batch::OPTION => {
            batch::size(grams).map(Some)
        }
        _ => Err(Refused::usage(
            "recipe takes one recipe file, and after it --batch-g with a number of grams if you want one",
            "Run `fchem formulate recipe FILE`, `fchem formulate recipe FILE --batch-g 500`, or \
             `fchem formulate weighed RECIPE RECORD`.",
        )),
    }
}

pub(crate) fn formulate_recipe(args: &[String], sources: &Sources) -> Outcome {
    if matches!(args, [only] if only == "--help") {
        return Ok(RECIPE_HELP.to_owned());
    }
    let size = recipe_size(args)?;
    // Check both ordinary and scaled doses before the wrapped command can
    // return a record. Leave syntax and file diagnostics to that command.
    if let Ok(text) = sources.text(&args[0])
        && let Ok(declaration) = RecipeDecl::from_toml(text)
    {
        batch::check_dose(&declaration)?;
    }
    let file = &sources.private(args)?[..1];
    let answer = run!(recipe::execute(file, &mut std::io::empty()))?;
    match size {
        Some(size) => batch::add(&answer, size),
        None => Ok(answer),
    }
}

pub(crate) fn formulate_weighed(args: &[String], sources: &Sources) -> Outcome {
    if matches!(args, [only] if only == "--help") {
        return Ok(WEIGHED_HELP.to_owned());
    }
    if args.len() < 2 {
        return Err(Refused::usage(
            "weighed takes a recipe file and a weighing record",
            "Run `fchem formulate weighed RECIPE RECORD [options]`.",
        ));
    }
    // Check before execute can save a point. Leave unreadable inputs to its normal diagnostics.
    if let Ok(text) = sources.text(&args[0])
        && let Ok(declaration) = RecipeDecl::from_toml(text)
    {
        batch::check_feed(&declaration)?;
    }
    let mut private = sources.private(args)?;
    if sources.replaying {
        crate::replay::omit_weighing_output(&mut private);
    }
    let done = run!(recipe::execute(
        &with("weighed", &private),
        &mut std::io::empty()
    ));
    done.map_err(|mut refused| {
        let texts = (sources.text(&args[0]), sources.text(&args[1]));
        if let (Ok(recipe), Ok(record)) = texts {
            let mut unread = Vec::new();
            if UNREAD.contains(&&refused.what[..])
                && let Ok(record) = toml::parse(record)
            {
                unread_values("", &toml::Value::Table(record), false, &mut unread);
            }
            if !unread.is_empty() {
                refused.what = format!(
                    "the weighing record has no number here: {}",
                    unread.join(", ")
                );
                refused.fix =
                    "Write a number like \"3.52\" or \"1/3\", with a point and without a unit."
                        .to_owned();
            } else if let Some(other) = other_recipe(recipe, record) {
                refused.fix = other;
            } else if let Some(more) = record_needs(recipe, record) {
                refused.fix = format!("{} {more}", refused.fix);
            }
        }
        refused
    })
}

/// The library's help is for its example program: it says to run `cargo`.
const PU_HELP: &str = r#"{"schema":"fchem.formulate-pu.help.v1","flags":["--polyol NAME GRAMS OH_LO OH_HI (once for every polyol; hydroxyl number in mg KOH/g)","--equivalent NAME GRAMS EW_LO EW_HI (once for every other ingredient with active hydrogen; g per equivalent)","--water GRAMS (required; all water that reacts, with the moisture of the ingredients; 0 says that the batch is dry)","--nco LO HI (required; NCO content of the isocyanate in percent by mass, 1 or more)","--index INDEX (required; 100 is one NCO group for every active hydrogen. 10 or more)"],"notes":["Numbers are exact: 0.06 or 5257/150.","Do not count a site twice: an ingredient is a --polyol or an --equivalent.","Acid groups are left out of the count, and the record says so."]}"#;

/// The library's help is for its example program, which also checks weighings. Here `formulate weighed` does that.
const RECIPE_HELP: &str = r#"{"schema":"fchem.formulate-recipe.help.v1","flags":["--batch-g GRAMS (also say how many grams of each ingredient a batch of this size takes)"],"notes":["FILE is a recipe in TOML; - reads it from standard input. \"Write your own recipe\" in annex/README.md explains the file.","To check a weighed batch against its recipe, run fchem formulate weighed RECIPE RECORD.","To ask whether any recipe fits limits you set, run fchem formulate limits FILE."]}"#;

/// The help that the wrapped command does not have.
const WEIGHED_HELP: &str = r#"{"schema":"fchem.formulate-weighed.help.v1","flags":["--check-command (can the recipe explain the readings within the errors of the balance)","--check-co2 (how much of the mass loss can be CO2 from water; needs [pu] and [article] in the record)","--balance-point SCALE OFFSET_G SOURCE (one reading of every ingredient; each --feed-reading follows it)","--feed-reading SLOT GRAMS (once for every ingredient)","--article-reading GRAMS (the finished article)","--empirical SOURCE (then several times --count N and a balance point, at most 64)","--count N","--save-point NEW_FILE (before --balance-point)","--save-sample NEW_FILE (before --empirical)","--replay-point FILE","--replay-sample FILE"],"notes":["annex/fchem-cli/examples/inputs/slabstock/weighed.toml is a weighing record to copy.","With a [pu] table the answer has the index that the batch reached. It needs residual_water_g and residual_water_source, and in [pu.inactive] a reason for every ingredient that does not react.","[article.partial_retention.SLOT] says how much of an ingredient stays in the article: fraction, from 0 to 1, and source, both in quotes. Such an ingredient cannot be in [article.retained] too."]}"#;

/// The fields of a weighing record that take a number, beside those that end in `_g`.
const NUMBERS: [&str; 13] = [
    "scale",
    "fraction",
    "enthalpy",
    "scan_rate_k_per_min",
    "duration_s",
    "temperature_k",
    "sample_mass_mg",
    "correction_gain",
    "window_correction_mj",
    "samples",
    "indicated_mj",
    "tau_s",
    "terminal_correction_mw",
];

/// The values of a weighing record that are no numbers, each with its name.
fn unread_values(name: &str, value: &toml::Value, number: bool, found: &mut Vec<String>) {
    match value {
        toml::Value::Str(text) if number && text.parse::<Rational>().is_err() => {
            found.push(format!("{text:?} for {name}"));
        }
        toml::Value::Array(items) => {
            for item in items {
                unread_values(name, item, number, found);
            }
        }
        toml::Value::Table(fields) => {
            for (field, value) in fields {
                let number = number || NUMBERS.contains(&&field[..]) || field.ends_with("_g");
                unread_values(field, value, number, found);
            }
        }
        _ => {}
    }
}

/// The identity that a weighing record gives, if it has the form of one.
fn named_recipe(record: &str) -> Option<String> {
    let record = toml::parse(record).ok()?;
    let Some(toml::Value::Str(id)) = record.get("formulation_id") else {
        return None;
    };
    let digits = id.strip_prefix("fchem:formulation:")?;
    let whole = digits.len() == 64
        && digits
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    whole.then(|| id.clone())
}

/// What to do with the record of another recipe. It is not told what to write: the batch was weighed by that other recipe.
fn other_recipe(recipe: &str, record: &str) -> Option<String> {
    let id = RecipeDecl::from_toml(recipe)
        .ok()?
        .compile()
        .ok()?
        .spec
        .id()
        .display();
    let named = named_recipe(record)?;
    (named != id).then(|| {
        format!(
            "The record belongs to another recipe: it names {named}, and this recipe file is {id}. Use the recipe file that \
             the batch was weighed by. A changed ingredient or amount makes another recipe."
        )
    })
}

/// What a weighing record must say to belong to this recipe, where it says something else. The reader of the record only
/// says that the two differ, and nobody can guess an identity or a total like 139578614699519/931068600063.
fn record_needs(recipe: &str, record: &str) -> Option<String> {
    let spec = RecipeDecl::from_toml(recipe).ok()?.compile().ok()?.spec;
    let named = named_recipe(record);
    let record = toml::parse(record).ok()?;
    let total_given = match record.get("programmed_total_g") {
        Some(toml::Value::Str(text)) => Some(text.as_str()),
        _ => None,
    };
    let mut needs = Vec::new();
    let mut lines = Vec::new();
    if named.is_none() {
        lines.push(format!("formulation_id = \"{}\"", spec.id().display()));
    }
    if matches!(spec.entry_basis(), BasisDecl::MassGrams) {
        let total = spec.basis_total(FEED)?;
        let written = total_given.and_then(|text| text.parse().ok());
        if written != Some(total) {
            lines.push(format!("programmed_total_g = \"{total}\""));
        }
    } else if total_given.is_none() {
        // A recipe in parts or shares has no total of its own.
        needs.push(
            "This recipe is not in grams, so programmed_total_g is the size of the batch as planned, such as \"500\"."
                .to_owned(),
        );
    }
    if !lines.is_empty() {
        needs.push(format!(
            "If the batch was weighed by this recipe file as it is now, the weighing record needs {}, above its first \
             [table]. If the recipe was changed since then, use the file from then.",
            lines.join(" and ")
        ));
    }
    if let Some(toml::Value::Table(readings)) = record.get("indicated_g") {
        let slots = spec.amounts();
        let missing: Vec<_> = slots
            .keys()
            .filter(|k| !readings.contains_key(*k))
            .collect();
        let unknown: Vec<_> = readings
            .keys()
            .filter(|k| !slots.contains_key(*k))
            .collect();
        if !missing.is_empty() {
            needs.push(format!("No reading for {missing:?}."));
        }
        if !unknown.is_empty() {
            needs.push(format!("The recipe has no ingredient {unknown:?}."));
        }
    }
    (!needs.is_empty()).then(|| needs.join(" "))
}

pub(crate) fn network(args: &[String], sources: &Sources) -> Outcome {
    match illustrative(&["network"], args) {
        Some(rest) => run!(j0_network::execute(&rest)),
        None => run!(network::execute(&sources.private(args)?)),
    }
}

pub(crate) fn network_cure_tg(args: &[String], _sources: &Sources) -> Outcome {
    run!(cure_tg::execute(args))
}

/// Without a document the program answers for ingredients of its own, which nobody asked about here.
pub(crate) fn network_gel_range(args: &[String], sources: &Sources) -> Outcome {
    match args {
        [only] if matches!(&only[..], "--help" | "-h") => Ok(format!(
            "{{\"input_format\":{}}}",
            json::string(ambiguity_gel::INPUT_FORMAT)
        )),
        [flag, _] if flag == "--input" => run!(ambiguity_gel::execute(&sources.private(args)?)),
        _ => {
            let stray = args.iter().find(|w| w.starts_with("--") && *w != "--input");
            Err(Refused::usage(
                stray.map_or_else(
                    || "this command reads one document and nothing else".to_owned(),
                    |option| format!("unknown option {option:?}"),
                ),
                "Usage: fchem network gel-range --input FILE|-. To start a document, copy annex/fchem-rung-network/examples/inputs/ambiguity-gel.input.",
            ))
        }
    }
}

pub(crate) fn meso_thermal(args: &[String], _sources: &Sources) -> Outcome {
    run!(thermal::execute(args))
}

pub(crate) fn meso_dsc(args: &[String], _sources: &Sources) -> Outcome {
    run!(fchem_rung_meso::cli::dsc::execute(args)).map_err(|refused| {
        if refused.code == "FCHEM-IO-SCHEMA-INVALID" {
            Refused::usage(
                refused.what,
                format!("Usage: fchem meso dsc {}", refused.fix),
            )
        } else {
            refused
        }
    })
}

pub(crate) fn meso_foam(args: &[String], sources: &Sources) -> Outcome {
    let answer = run!(foam::execute(&sources.private(args)?));
    answer.map_err(|refused| or_draft(refused, "meso foam"))
}

pub(crate) fn meso_foam_thermal(args: &[String], sources: &Sources) -> Outcome {
    match illustrative(&["meso", "foam-thermal"], args) {
        Some(rest) => run!(j0_thermal::execute(&rest)),
        None => run!(foam_thermal::execute(&sources.private(args)?)),
    }
}

pub(crate) fn meso_recharge(args: &[String], _sources: &Sources) -> Outcome {
    run!(recharge::execute(args))
}

pub(crate) fn meso_recharge_history(args: &[String], _sources: &Sources) -> Outcome {
    run!(recharge_history::execute(args))
}

/// The surroundings keep their temperature, or they are a receiver that warms up. The options of a receiver come first.
pub(crate) fn meso_coupled_recharge(args: &[String], _sources: &Sources) -> Outcome {
    let of_receiver = |word: &String| {
        matches!(&word[..], "--population" | "--contact-stage") || word.starts_with("--bath-")
    };
    if matches!(args, [only] if only == "--help") {
        // The help has to name every option of both forms.
        return Ok(format!(
            "{{\"receiver\":{{\"scope\":{},\"options\":{}}},{}",
            json::string(
                "Surroundings that warm up. Begin with these options, and write the others after --population, without --stage."
            ),
            json::strings(&finite_bath_recharge::RECEIVER_OPTIONS),
            &coupled_recharge::execute(args).output[1..]
        ));
    }
    if args.first().is_some_and(of_receiver) {
        run!(finite_bath_recharge::execute(args))
    } else {
        run!(coupled_recharge::execute(args))
    }
}

/// The amounts of core and foam come from the recipe or from a weighed pad, and nobody has to carry them over by hand.
pub(crate) fn meso_foam_coupled_recharge(args: &[String], sources: &Sources) -> Outcome {
    let answer = run!(recipe_coupled_recharge::execute_with_input(
        &sources.private(args)?,
        &mut std::io::empty()
    ));
    // The draft is for a recipe, and a weighed article has a record of its own.
    if args.iter().any(|word| word == "--weighed-article") {
        return answer;
    }
    answer.map_err(|refused| or_draft(refused, "meso foam-coupled-recharge"))
}

pub(crate) fn meso_foam_recharge(args: &[String], sources: &Sources) -> Outcome {
    match illustrative(&["meso", "foam-recharge"], args) {
        Some(rest) => run!(j0_foam_recharge::execute(&rest)),
        None => run!(recipe_foam_recharge::execute_with_input(
            &sources.private(args)?,
            &mut std::io::empty()
        )),
    }
}

pub(crate) fn meso_phase_stability(args: &[String], _sources: &Sources) -> Outcome {
    let (output, exit_code) = phase_stability::execute(args);
    // A missing or repeated option is told the usage of the library's own program, `phase_stability --segments ...`.
    read_record(&output, exit_code).map_err(|mut refused| {
        if let Some(options) = refused.fix.strip_prefix("phase_stability --") {
            refused.fix = format!(
                "`fchem meso phase-stability --help` lists every option. Usage: fchem meso phase-stability --{options}"
            );
        }
        refused
    })
}

pub(crate) fn migrate_recipe(args: &[String], sources: &Sources) -> Outcome {
    let answer = run!(recipe_network_migration::execute(&sources.private(args)?));
    answer.map_err(|refused| or_draft(refused, "migrate recipe"))
}

/// The masses in the film come from the recipe and the cure, and nobody has to carry them over by hand.
pub(crate) fn migrate_recipe_history(args: &[String], sources: &Sources) -> Outcome {
    let answer = run!(recipe_film_history::follow(&sources.private(args)?));
    answer.map_err(|refused| or_draft(refused, "migrate recipe-history"))
}

/// A recipe needs dozens of options here, and a refusal names one that is missing. Name the way to all of them too.
fn or_draft(mut refused: Refused, verb: &str) -> Refused {
    let without_help = refused
        .fix
        .strip_suffix("; use --help for the input schema.")
        .map(|said| format!("{said}."));
    let of_an_ingredient = refused.what.contains(" has no functionality distribution")
        || refused.what.contains(" has no PU accounting declaration");
    // What the two foam commands say if an option is missing, or stands before the part that it belongs to.
    let of_a_foam = [
        "missing --",
        "a hazard, rate or growth card names an undeclared class",
        "a coupled recharge requires a nonempty extension",
        "the next-melt allocation must cover every coupled class",
        "unknown foam option ",
        "unknown recipe-coupled option ",
    ]
    .iter()
    .any(|start| refused.what.starts_with(start));
    if without_help.is_some() || of_an_ingredient || of_a_foam {
        refused.fix = format!(
            "{} `fchem draft {verb} RECIPE` prints the command with every option that your recipe needs, and `fchem {verb} --help` lists all options.",
            without_help.unwrap_or(refused.fix)
        );
    }
    refused
}

pub(crate) fn migrate_ledger(args: &[String], sources: &Sources) -> Outcome {
    let answer = run!(migrant_ledger::execute(&sources.private(args)?))?;
    Ok(as_verb(
        args,
        answer,
        "migrant_ledger",
        "fchem migrate ledger",
    ))
}

pub(crate) fn migrate_film(args: &[String], sources: &Sources) -> Outcome {
    let answer = run!(migrant_film::execute(&sources.private(args)?))?;
    Ok(as_verb(args, answer, "migrant_film", "fchem migrate film"))
}

/// The help of a library calls its example program by name. A user has the verb.
fn as_verb(args: &[String], answer: String, program: &str, verb: &str) -> String {
    if matches!(args, [only] if only == "--help") {
        answer.replace(&format!("{program} --"), &format!("{verb} --"))
    } else {
        answer
    }
}

/// Run a verb. Many of these commands have one refusal for everything that they cannot use, and it speaks of the recipe. If
/// the command line is what is wrong, say that instead. This looks only at runs that were refused, so it stops none.
pub(crate) fn answer(verb: &Verb, typed: &[String], sources: &Sources) -> Outcome {
    if verb.path[0] == "formula"
        && let Some((what, fix)) = typed.iter().find_map(|word| two_readings(word))
    {
        return Err(Refused::typed("FCHEM-ID-FORMULA-SYNTAX", what, fix));
    }
    let mut args = typed.to_vec();
    let refused = loop {
        let outcome = (verb.run)(&args, sources);
        // An equation written as on paper, as in `H2 + O2 -> H2O`. An arrow such as `-->` is refused as an option, with exit 1.
        if outcome.is_err()
            && let Some((what, fix)) = paper_equation(verb, &args)
        {
            break Refused::typed("FCHEM-ID-FORMULA-SYNTAX", what, fix);
        }
        let refused = match outcome {
            Err(refused) if refused.exit == 2 => refused,
            Err(refused) => break refused,
            done => return done,
        };
        match unread_exponent(verb, &args, sources, &refused.what) {
            Some((at, number)) if number.parse::<Rational>().is_err() => {
                break Refused::typed(
                    "FCHEM-NUM-OVERFLOW",
                    format!("{:?} needs more digits than an exact number has", args[at]),
                    "An exact number can have about 38 digits, so 1e-38 is still possible. Check the exponent.",
                );
            }
            Some((at, number)) => args[at] = number,
            None => break explained(verb, &args, typed, sources, refused),
        }
    };
    Err(refused)
}

/// A refusal with what is wrong on the command line, if that is why the run was refused. `typed` is `args` before any number
/// with an exponent was written out.
fn explained(
    verb: &Verb,
    args: &[String],
    typed: &[String],
    sources: &Sources,
    mut refused: Refused,
) -> Refused {
    if let Some(what) = mistyped(verb, args, &refused.what) {
        let path = verb.path.join(" ");
        let fix = format!(
            "`fchem {path} --help` lists every option. Usage: {}",
            verb.usage
        );
        return Refused::usage(what, fix);
    }
    let unread = [
        "the cycle number of --class ",
        "--controls: ",
        "--time-control: ",
    ];
    if unread.iter().any(|start| refused.what.starts_with(start))
        || refused.what.contains(WHOLE_NUMBER)
    {
        let mut fix = format!("Usage: {}", verb.usage);
        if refused.what.starts_with("functionality ") {
            fix.insert_str(0, "An average such as 2.7 is a mixture. Give each part of it with --functionality-mixture. ");
        }
        return Refused::usage(refused.what, fix);
    }
    if let Some(what) = unread_number(verb, args, sources, &refused.what) {
        let fix = format!(
            "Write a number like 54.5, -3, 1/3 or 1e-15, with at most 38 digits, without a unit, a percent sign or a comma. Usage: {}",
            verb.usage
        );
        return Refused::usage(what, fix);
    }
    if let Some((what, fix)) = wrong_side(verb, args, &refused.what) {
        // The way to a draft, which `or_draft` put last in the refusal, stays.
        let draft = refused
            .fix
            .rfind("`fchem draft ")
            .map_or(String::new(), |at| format!(" {}", &refused.fix[at..]));
        return Refused::usage(what, format!("{fix}{draft} Usage: {}", verb.usage));
    }
    if let Some((option, word)) = short_option(verb, args, sources, &refused.what) {
        let shape = option_shape(verb, args, option)
            .map_or(String::new(), |shape| format!("Write it as {shape}. "));
        return Refused::usage(
            format!("{option} has too few values: {word:?} stands where it reads a number"),
            format!("{shape}Usage: {}", verb.usage),
        );
    }
    if refused.what == SWAPPED {
        let (what, fix) = swapped(verb, args, typed, sources);
        return Refused::usage(what, format!("{fix} Usage: {}", verb.usage));
    }
    // The formula reader counts bytes in a word, but does not say in which.
    if refused.what.starts_with("formula byte ") {
        let marker = format!("{}?", "H".repeat(97));
        let marker = (&marker[..], "formula byte 97:");
        let reads = |word: &str| Formula::parse(word).is_ok();
        if let Some((_, word)) = stumbles(verb, args, sources, marker, reads) {
            refused.what = format!("{word:?}: {}", refused.what);
            // A half-reaction. An electron is not a formula, and fchem has no species for it.
            if matches!(word, "e-" | "e") && verb.path != ["formula", "parse"] {
                refused.what =
                    format!("{word} is an electron, which fchem does not balance as a species");
                refused.fix = "Write the whole redox reaction, with the two half-reactions added so that the electrons cancel, as in `fchem formula balance Cr2O7-2 Fe+2 H+ --to Cr+3 Fe+3 H2O`.".to_owned();
            }
            if verb.path == ["formula", "balance"] && word.starts_with(|c: char| c.is_ascii_digit())
            {
                refused.fix =
                    "Leave the coefficients out: `fchem formula balance` finds them. An isotope is written in brackets, as in [13]CH4.".to_owned();
            }
            let at = refused
                .what
                .split(": ")
                .nth(1)
                .unwrap_or_default()
                .to_owned();
            if let Some((why, fix)) = decimal_count(word) {
                // A count written with a decimal point, as in Cu1.8S, which a full stop typed for a dot looks like.
                refused.what = format!("{word:?}: {at}: {why}");
                refused.fix = fix;
            } else if let Some((formula, why)) = meant(word) {
                // A state label, as in H2O(l), or the dot of a hydrate typed as . or *, as in CuSO4.5H2O.
                refused.what = format!("{word:?}: {at}: {why}");
                let words: Vec<String> = args
                    .iter()
                    .map(|arg| meant(arg).map_or_else(|| arg.clone(), |(formula, _)| formula))
                    .collect();
                refused.fix = if (verb.run)(&words, sources).is_ok() {
                    let shown: Vec<String> = words.iter().map(|word| quoted(word)).collect();
                    format!("Write `fchem {} {}`.", verb.path.join(" "), shown.join(" "))
                } else {
                    format!("Write {formula} for {word}.")
                };
            }
        }
    }
    of_a_recipe(refused)
}

/// What a step of `[route]` in a recipe file can say. The reader of these steps points to a section of the plan instead.
const STEPS: &str = "Begin each step with one of these words. \
mix, premix, disperse, add, blend: what goes in can follow as one word, such as add polyol+water. \
apply: the thickness in µm and wet or dry follow, such as apply 60 µm wet. \
cure, flash, condition, post-cure, postcure: a time in s, min, h or d and a temperature in K follow, such as cure 24 h 296 K or cure 24 h 296 K 0.5 RH. \
free-rise, foam, mould-rise, cut, crush: nothing follows. \
23 °C is 296.15 K. Only the commands that calculate a foam need [route].";

/// The reader of recipe files names what it does not know. This adds what it does know.
pub(crate) fn of_a_recipe(mut refused: Refused) -> Refused {
    if refused.fix.starts_with("Write each route step as ") {
        refused.fix = STEPS.to_owned();
        refused.what = refused
            .what
            .replace(
                " is not a §31.1 operation; new operations enter by the §28A.3 extension path",
                " is none of the words that a process step can begin with",
            )
            .replace(
                " has more than one input list",
                ": what goes in has to be one word",
            );
    } else if refused.fix.starts_with("Correct the recipe file;") {
        if refused.what.contains(": unknown role ") {
            let roles = Role::ALL.map(Role::name).join(", ");
            refused.fix = format!("Use one of these roles: {roles}.");
        } else if refused.what.contains(": unknown licence tier ") {
            let tiers = LicenseTier::ALL.map(LicenseTier::display_name).join(", ");
            refused.fix = format!(
                "Use one of these tiers: {tiers}. Take T-QUARANTINE if you do not know whether the datasheet may be passed on."
            );
        } else if refused.what.contains(": unknown key ") {
            refused.fix += " \"Write your own recipe\" in annex/README.md lists the fields.";
        }
    }
    refused
}

/// What to say when `fchem formula balance` or `fchem formula reaction` is given an equation written as on paper.
fn paper_equation(verb: &Verb, args: &[String]) -> Option<(String, String)> {
    let balance = match verb.path {
        ["formula", "balance"] => true,
        ["formula", "reaction"] => false,
        _ => return None,
    };
    let Some((said, reactants, products, changed)) = as_equation(args) else {
        return doubtful_equation(args);
    };
    // What was written otherwise than fchem reads it, as a state label: the command shown leaves it out.
    let changed = changed.map_or_else(String::new, |why| format!(" {why}."));
    let formulas = |side: &Side| {
        side.iter()
            .map(|(_, formula)| quoted(formula))
            .collect::<Vec<_>>()
    };
    let to_find = format!(
        "fchem formula balance {} --to {}",
        formulas(&reactants).join(" "),
        formulas(&products).join(" ")
    );
    let given = reactants
        .iter()
        .chain(&products)
        .any(|(coefficient, _)| coefficient.is_some());
    let mut pairs = Vec::new();
    for (sign, side) in [("-", &reactants), ("", &products)] {
        for (coefficient, formula) in side {
            pairs.push(format!(
                "{sign}{} {}",
                coefficient.as_deref().unwrap_or("1"),
                quoted(formula)
            ));
        }
    }
    let to_check = format!("fchem formula reaction {}", pairs.join(" "));
    if balance {
        let what = format!(
            "{said:?} is not read: `fchem formula balance` takes the reactants, then --to, then the products, each formula as one word"
        );
        let check = if given {
            format!(" It finds the coefficients itself. To check your own, write `{to_check}`.")
        } else {
            String::new()
        };
        return Some((what, format!("Write `{to_find}`.{changed}{check}")));
    }
    let what = format!(
        "{said:?} is not read: `fchem formula reaction` takes a signed coefficient before each formula, negative for what is used up"
    );
    let fix = if given {
        format!("Write `{to_check}`.{changed}")
    } else {
        format!("To have the coefficients found, write `{to_find}`.{changed}")
    };
    Some((what, fix))
}

/// An equation written as on paper that would be read but for a count with a decimal point, as in
/// `Cu1.8S + O2 = Cu2O + SO2`. fchem cannot tell which reading is meant (see `decimal_count`), so the word is named as
/// `decimal_count` names it, and no command is shown.
fn doubtful_equation(args: &[String]) -> Option<(String, String)> {
    let doubtful = |word: &str| decimal_count(word).is_some();
    let word = args
        .iter()
        .flat_map(|arg| arg.split_whitespace())
        .find(|&word| doubtful(word))?;
    // The same words with a formula that can be read in place of each doubtful one.
    let marked: Vec<String> = args
        .iter()
        .map(|arg| {
            arg.split_whitespace()
                .map(|part| if doubtful(part) { "H2" } else { part })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    as_equation(&marked)?;
    let (why, fix) = decimal_count(word)?;
    Some((format!("{word:?}: {why}"), fix))
}

/// One side of an equation written as on paper: each formula, with the coefficient written before it if there is one.
type Side = Vec<(Option<String>, String)>;

/// An equation written as on paper, `H2 + O2 -> H2O`, `2H2 + O2 = 2 H2O`, `H2 + 1/2 O2 -> H2O(l)` or the one word
/// `H2+O2=H2O`: the first sign that fchem does not read, the two sides, and why a formula was written otherwise than
/// fchem reads it, as with a state label. None unless there is one arrow, a formula on each side of it, every formula
/// can be read and every coefficient stands before one. A `+` that ends a formula that can be read, as in `H+` or
/// `Fe+2`, is its charge, not a sign between formulas.
fn as_equation(args: &[String]) -> Option<(String, Side, Side, Option<String>)> {
    const ARROWS: [&str; 9] = ["<=>", "<->", "-->", "=>", "->", "→", "⇌", "⟶", "="];
    let mut said = None;
    let mut sides: [Side; 2] = Default::default();
    let mut side = 0;
    let mut coefficient: Option<String> = None;
    let mut changed = None;
    for arg in args {
        // `OH-->H2O` may be `OH-` then `->`, or `OH` then `-->`: the reader's own refusal stands.
        let squeezed = |(at, _): (usize, &str)| at > 0 && !arg[..at].ends_with(char::is_whitespace);
        if arg.match_indices("-->").any(squeezed) {
            return None;
        }
        let mut spaced = arg.clone();
        for arrow in ARROWS {
            if spaced.contains(arrow) {
                said.get_or_insert_with(|| arrow.to_owned());
                spaced = spaced.replace(arrow, " --to ");
            }
        }
        for word in spaced.split_whitespace() {
            if word == "+" {
                said.get_or_insert_with(|| "+".to_owned());
            } else if word == "to" || word == "--to" {
                if word == "to" {
                    said.get_or_insert_with(|| "to".to_owned());
                }
                if side == 1 || coefficient.is_some() {
                    return None;
                }
                side = 1;
            } else if number(word) {
                // A coefficient as a word of its own, as in `2 H2O` or `1/2 O2`.
                if coefficient.replace(word.to_owned()).is_some() {
                    return None;
                }
            } else {
                // `H2+O2`: a plus sign between formulas, inside one word. A `+` before another `+` or at the end
                // of the word is a charge, as in `NH3+H+`.
                let mut parts: Vec<String> = Vec::new();
                for piece in word.split('+') {
                    match parts.len().checked_sub(1) {
                        Some(last) if piece.is_empty() => parts[last].push('+'),
                        _ => parts.push(piece.to_owned()),
                    }
                }
                let between = Formula::parse(word).is_err()
                    && parts.len() > 1
                    && parts.iter().all(|part| formula_after(part).is_some());
                if between {
                    said.get_or_insert_with(|| "+".to_owned());
                } else {
                    parts = vec![word.to_owned()];
                }
                for part in &parts {
                    let (formula, written, why) = formula_after(part)?;
                    let written = written.map(str::to_owned);
                    if coefficient.is_some() && written.is_some() {
                        return None;
                    }
                    if let Some(why) = why {
                        changed.get_or_insert(why);
                    }
                    sides[side].push((coefficient.take().or(written), formula));
                }
            }
        }
    }
    let [reactants, products] = sides;
    if side == 0 || coefficient.is_some() || reactants.is_empty() || products.is_empty() {
        return None;
    }
    Some((said?, reactants, products, changed))
}

/// A formula that can be read, the coefficient written before it, as in `2H2O`, `1/2O2` or `0.5O2`, and why the formula
/// was written otherwise, as in `H2O(l)` (see `meant`). Isotopes are written `[13]C`, so leading digits are a
/// coefficient, but a word that can be read whole is taken whole.
fn formula_after(word: &str) -> Option<(String, Option<&str>, Option<String>)> {
    let read = |formula: &str| {
        if Formula::parse(formula).is_ok() {
            Some((formula.to_owned(), None))
        } else {
            meant(formula).map(|(bare, why)| (bare, Some(why)))
        }
    };
    if let Some((formula, why)) = read(word) {
        return Some((formula, None, why));
    }
    let formula = word.trim_start_matches(|c: char| c.is_ascii_digit() || "./".contains(c));
    let coefficient = &word[..word.len() - formula.len()];
    if !number(coefficient) {
        return None;
    }
    let (formula, why) = read(formula)?;
    Some((formula, Some(coefficient), why))
}

/// A coefficient as written on paper: a whole number, a fraction or a decimal greater than zero, as in `2`, `1/2` or
/// `0.5`. `fchem formula reaction` reads each of them.
fn number(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_digit())
        && word
            .parse::<Rational>()
            .is_ok_and(|n| !n.is_zero() && !n.is_negative())
}

/// The formula that a word means which the formula reader cannot read, and why it cannot: a state label, as in `H2O(l)`, or
/// the dot of a hydrate or adduct typed as a full stop or an asterisk, as in `CuSO4.5H2O`. The reader takes only `·`.
fn meant(word: &str) -> Option<(String, String)> {
    if Formula::parse(word).is_ok() {
        return None;
    }
    for state in ["(aq)", "(s)", "(l)", "(g)"] {
        if let Some(bare) = word.strip_suffix(state)
            && Formula::parse(bare).is_ok()
        {
            let why = format!("{state} is a state label, which fchem does not read");
            return Some((bare.to_owned(), why));
        }
    }
    // A full stop between two digits may be a decimal point instead (see `decimal_count`).
    if doubtful_point(word).is_some() {
        return None;
    }
    let typed = if word.contains('*') { "*" } else { "." };
    let dotted = word.replace(['.', '*'], "·");
    (dotted != word && Formula::parse(&dotted).is_ok()).then(|| {
        let why =
            format!("fchem writes the dot of a hydrate or adduct as · (U+00B7), not as {typed:?}");
        (dotted, why)
    })
}

/// The number around the first full stop in `word` that stands between the count of an element or group and another
/// digit, as `1.8` in `Cu1.8S` or `2.2` in `CaCl2.2NH3`. It may be a decimal point or the dot of an adduct. Only a
/// number of waters after it, as in `CuSO4.5H2O`, makes it the dot of a hydrate, and then there is no doubt.
fn doubtful_point(word: &str) -> Option<&str> {
    let digit = |c: char| c.is_ascii_digit();
    word.match_indices('.').find_map(|(at, _)| {
        let (before, after) = (&word[..at], &word[at + 1..]);
        let head = before.trim_end_matches(digit);
        let tail = after.trim_start_matches(digit);
        let counted = head.len() < before.len()
            && head.ends_with(|c: char| c.is_ascii_alphabetic() || c == ')');
        let waters = tail.split(['.', '*', '·']).next() == Some("H2O");
        (counted && tail.len() < after.len() && !waters)
            .then(|| &word[head.len()..word.len() - tail.len()])
    })
}

/// What fchem says to a word whose full stop may be a decimal point, as in `Cu1.8S`: it reads neither a count that is
/// not whole nor a full stop as the dot of an adduct. The advice gives each reading that fchem can read, the formula
/// multiplied up to whole counts (`Cu9S5`) and the adduct (`Cu1·8S`), and guesses neither.
fn decimal_count(word: &str) -> Option<(String, String)> {
    let number = doubtful_point(word)?;
    let why = format!(
        "{number} is not read: counts are whole numbers, and fchem writes the dot of an adduct as · (U+00B7)"
    );
    let whole = whole_counts(word);
    let dotted = word.replace('.', "·");
    let adduct = Formula::parse(&dotted).is_ok().then_some(dotted);
    let fix = match (whole, adduct) {
        (Some(whole), Some(adduct)) => format!(
            "If {number} is a count, multiply the whole formula up: write {whole}. If the full stop is the dot of an adduct, write {adduct}."
        ),
        (Some(whole), None) => {
            format!("Multiply the whole formula up until every count is whole: write {whole}.")
        }
        (None, Some(adduct)) => format!(
            "If {number} is a count, multiply the whole formula up until every count is whole. If the full stop is the dot of an adduct, write {adduct}."
        ),
        (None, None) => "Multiply the whole formula up until every count is whole.".to_owned(),
    };
    Some((why, fix))
}

/// `word` with its counts multiplied up to the smallest whole numbers, `Cu9S5` for `Cu1.8S`, if it is only element
/// symbols and counts. A group, a charge or an adduct is left to the user.
fn whole_counts(word: &str) -> Option<String> {
    let mut atoms: Vec<(&str, Rational)> = Vec::new();
    let mut rest = word;
    while !rest.is_empty() {
        if !rest.starts_with(|c: char| c.is_ascii_uppercase()) {
            return None;
        }
        let symbol = rest[1..]
            .find(|c: char| !c.is_ascii_lowercase())
            .map_or(rest.len(), |at| at + 1);
        let (symbol, after) = rest.split_at(symbol);
        let count = after
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(after.len());
        let (count, after) = after.split_at(count);
        let count = if count.is_empty() {
            Rational::ONE
        } else {
            count.parse().ok()?
        };
        atoms.push((symbol, count));
        rest = after;
    }
    // The least common multiple of the denominators, one at a time.
    let mut scale = Rational::ONE;
    for (_, count) in &atoms {
        let denominator = count.checked_mul(scale).ok()?.denominator();
        scale = scale.checked_mul(Rational::integer(denominator)).ok()?;
    }
    let mut whole = String::new();
    for (symbol, count) in atoms {
        let count = count.checked_mul(scale).ok()?.numerator();
        whole.push_str(symbol);
        if count != 1 {
            whole.push_str(&count.to_string());
        }
    }
    Formula::parse(&whole).is_ok().then_some(whole)
}

/// An ion that people write one way and the formula reader reads another way. It takes the sign first: `Ca+2`. So `Ca2+` is
/// two atoms with charge +1 to it, and `SO42-` has 42 oxygen atoms. This says what both readings are and how to write each.
fn two_readings(word: &str) -> Option<(String, String)> {
    Formula::parse(word).ok()?;
    let digit = |c: char| c.is_ascii_digit();
    word.split('·').find_map(|part| {
        let part = part.trim_start_matches(digit);
        let sign = part.chars().last().filter(|c| "+-".contains(*c))?;
        let body = &part[..part.len() - 1];
        let head = body.trim_end_matches(digit);
        let count = &body[head.len()..];
        let (fewer, charge) = count.split_at(count.len().checked_sub(1)?);
        if !can_be_a_charge(head, count, sign) {
            return None;
        }
        Some((
            format!(
                "{word:?} can be read in two ways: {head}{fewer} with charge {charge}{sign}, or {head}{count} with charge 1{sign}"
            ),
            format!(
                "The sign comes before the size of the charge. Write {head}{fewer}{sign}{charge} for the first, or \
                 {head}{count}{sign}1 for the second."
            ),
        ))
    })
}

const NONMETALS: [&str; 23] = [
    "H", "He", "B", "C", "N", "O", "F", "Ne", "Si", "P", "S", "Cl", "Ar", "Ge", "As", "Se", "Br",
    "Kr", "Te", "I", "Xe", "At", "Rn",
];

/// Screen for a trailing digit that could represent a charge. Retain common count-first spellings such as
/// `NO3-`, `NH4+`, `I3-` and `C10H22+`. This notation heuristic does not establish which ions exist.
fn can_be_a_charge(head: &str, count: &str, sign: char) -> bool {
    let (fewer, last) = count.split_at(count.len() - 1);
    let Some(charge) = last.parse::<u32>().ok().filter(|charge| *charge > 0) else {
        return false;
    };
    if head.ends_with(']') {
        return charge > 1 || !fewer.is_empty();
    }
    let Ok(parts) = Formula::parse(head) else {
        return !fewer.is_empty();
    };
    let of = |symbol: &str| {
        let atoms = parts.atoms().iter();
        let same = atoms.filter(|(atom, _)| atom.element.symbol() == symbol);
        same.fold(0_i128, |sum, (_, count)| sum.saturating_add(*count))
    };
    let symbols: Vec<&str> = parts
        .atoms()
        .keys()
        .map(|atom| atom.element.symbol())
        .collect();
    let is_metal = |symbol: &&str| !NONMETALS.contains(symbol);
    let carbon = of("C");
    let all = count.parse::<i128>().unwrap_or(i128::MAX);
    // Permit common organic hydrogen counts. Ask for an explicit charge when a count such as 82 in C8H82- exceeds this.
    let most = carbon
        .saturating_mul(2)
        .saturating_add(of("N"))
        .saturating_add(3);
    if carbon > 0 && head.ends_with('H') && all <= most {
        return false;
    }
    let alone = match parts.atoms().iter().collect::<Vec<_>>()[..] {
        [(atom, 1)] => Some(atom.element.symbol()),
        _ => None,
    };
    let last_element = head
        .rfind(|c: char| c.is_ascii_uppercase())
        .map_or("", |at| &head[at..]);
    match (fewer, alone) {
        ("1", _) => false,
        ("", Some(symbol)) => lone_ion(symbol, charge, sign),
        // `C30H24N6Ru2+` and `Cl6Pt2-`, with the elements in the order of a catalogue.
        ("", None) if symbols.contains(&last_element) && is_metal(&last_element) => charge > 1,
        // `FeCl2+` and `Fe(OH)2+` are each the name of two ions. Ferrocenium is not, nor is `PbNO3+` or `Ag(NH3)2+`.
        ("", None) => {
            let organic = carbon > 0 && of("H") > 0;
            let oxyanion =
                head.ends_with('O') && symbols.iter().any(|s| *s != "O" && NONMETALS.contains(s));
            let ammine = charge == 3 && head.ends_with('H');
            let only_plus_one = symbols
                .iter()
                .any(|s| ["Li", "Na", "K", "Rb", "Cs", "Ag"].contains(s));
            sign == '+'
                && matches!(charge, 2 | 3)
                && symbols.iter().any(is_metal)
                && !(organic || oxyanion || ammine || only_plus_one)
        }
        // `H43O21+` is a proton in 21 molecules of water.
        _ if charge == 1 => {
            let water = sign == '+' && symbols == ["H", "O"];
            !water && (carbon == 0 || head.ends_with('O') && all > carbon.saturating_add(2))
        }
        _ => true,
    }
}

/// Whether one atom of this element can have this charge in a compound, so that `Ca2+` may not mean two atoms.
fn lone_ion(symbol: &str, charge: u32, sign: char) -> bool {
    if sign == '-' {
        let full = match symbol {
            "C" | "Si" | "Ge" | "Sn" | "Pb" => 4,
            "N" | "P" | "As" | "Sb" | "Bi" => 3,
            "O" | "S" | "Se" | "Te" => 2,
            _ => 1,
        };
        return charge > 1 && charge == full;
    }
    // `N2+` or `H3+` is a molecule that lost an electron.
    let molecules = [
        "H", "C", "N", "O", "F", "S", "Cl", "Br", "I", "Ne", "Ar", "Kr", "Xe",
    ];
    charge > 3 || charge > 1 && !molecules.contains(&symbol)
}

/// What the reader of numbers says, without the word that it could not read.
const UNREAD: [&str; 5] = [
    "invalid integer encoding",
    "invalid finite decimal encoding",
    "invalid or overlong rational encoding",
    "a ratio requires two integers",
    ZERO_BELOW,
];
const ZERO_BELOW: &str = "a rational denominator cannot be zero";
/// What the reader of counts says before it quotes the word.
const WHOLE_NUMBER: &str = " must be a whole number, not ";

/// The word that a reader stumbles over. Each word that `reads` does not accept is replaced by `marker` in turn. The reader
/// refuses the marker with `says`, but only where it wants such a word, so a name or a source does not show it. A run that
/// was refused did not calculate anything, so this is quick. If no word shows it, the fault is in a file.
///
/// The search starts at the end, because the reader stops at the fault. A good word that may stand for a number, such as
/// `most` after `--select`, shows the marker too if it comes before the fault, but nothing after the fault does.
fn stumbles<'a>(
    verb: &Verb,
    args: &'a [String],
    sources: &Sources,
    (marker, says): (&str, &str),
    reads: impl Fn(&str) -> bool,
) -> Option<(usize, &'a str)> {
    let files = sources.positions();
    let asked =
        |at: &usize| !args[*at].starts_with("--") && !files.contains(at) && !reads(&args[*at]);
    (0..args.len()).rev().filter(asked).find_map(|at| {
        let mut tried = args.to_vec();
        marker.clone_into(&mut tried[at]);
        let refused = (verb.run)(&tried, sources).err()?;
        refused
            .what
            .starts_with(says)
            .then_some((at, &args[at][..]))
    })
}

/// The number at which the reader stopped, if it has an exponent: its place, and the same number written out in full.
///
/// Every trial has the fault that stopped the reader, or 1/0 in its place, so none of them gives an answer or writes a file.
/// A source or a lot can be called `5E12`. The reader does not want a number there and so does not stumble over 1/0.
fn unread_exponent(
    verb: &Verb,
    args: &[String],
    sources: &Sources,
    why: &str,
) -> Option<(usize, String)> {
    if why == ZERO_BELOW || !UNREAD.contains(&why) {
        return None;
    }
    let files = sources.positions();
    let words = args.iter().enumerate();
    words
        .filter(|(at, _)| !files.contains(at))
        .find_map(|(at, word)| {
            let number = in_full(word)?;
            let mut tried = args.to_vec();
            "1/0".clone_into(&mut tried[at]);
            let refused = (verb.run)(&tried, sources).err()?;
            (refused.what == ZERO_BELOW).then_some((at, number))
        })
}

/// Run only the film declaration reader before capturing a recipe. As in
/// `unread_exponent`, probe exact operands with a zero divisor. Blindly
/// expanding every exponent would also rewrite bin IDs and source labels.
pub(crate) fn valid_recipe_film(tail: &[String]) -> bool {
    use fchem_rung_meso::cli::film_migration::validate_recipe_options;

    let Err(mut refusal) = validate_recipe_options(tail) else {
        return true;
    };
    let mut args = tail.to_vec();
    for (at, word) in tail.iter().enumerate() {
        if refusal.reason == ZERO_BELOW || !UNREAD.contains(&refusal.reason.as_str()) {
            return false;
        }
        let Some(number) = in_full(word) else {
            continue;
        };
        "1/0".clone_into(&mut args[at]);
        if validate_recipe_options(&args).is_err_and(|e| e.reason == ZERO_BELOW) {
            args[at] = number;
            match validate_recipe_options(&args) {
                Ok(()) => return true,
                Err(error) => refusal = error,
            }
        } else {
            args[at].clone_from(word);
        }
    }
    false
}

/// A number with an exponent, written out: `1e-15` as `0.000000000000001`. `None` for any other word.
pub(crate) fn in_full(word: &str) -> Option<String> {
    let (number, power) = word.split_once(['e', 'E'])?;
    let power: i32 = power.parse().ok()?;
    let unsigned = number.trim_start_matches(['+', '-']);
    let sign = &number[..number.len() - unsigned.len()];
    let (whole, part) = match unsigned.split_once('.') {
        Some((_, "")) => return None,
        Some(parts) => parts,
        None => (unsigned, ""),
    };
    // Ignore padding before the integer and after the fraction just as
    // the exact reader does. Keep its input limit before expanding a power.
    if whole.is_empty() || sign.len() > 1 || word.len() > 256 || power.unsigned_abs() > 99 {
        return None;
    }
    let whole = whole.trim_start_matches('0');
    let whole = if whole.is_empty() { "0" } else { whole };
    let digits = [whole, part.trim_end_matches('0')].concat();
    if digits.len() > 99 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // Where the point goes, counted from the first digit.
    let point = i32::try_from(whole.len()).ok()? + power;
    let zeros = |count: usize| "0".repeat(count);
    Some(match usize::try_from(point) {
        Ok(point) if point >= digits.len() => {
            format!("{sign}{digits}{}", zeros(point - digits.len()))
        }
        Ok(point) if point > 0 => format!("{sign}{}.{}", &digits[..point], &digits[point..]),
        _ => format!(
            "{sign}0.{}{digits}",
            zeros(usize::try_from(point.unsigned_abs()).ok()?)
        ),
    })
}

/// Which number on the command line could not be read.
fn unread_number(verb: &Verb, args: &[String], sources: &Sources, why: &str) -> Option<String> {
    if !UNREAD.contains(&why) {
        return None;
    }
    let marker = if why == ZERO_BELOW {
        ("x", UNREAD[0])
    } else {
        ("1/0", ZERO_BELOW)
    };
    let reads = |word: &str| word.parse::<Rational>().is_ok();
    let Some((at, word)) = stumbles(verb, args, sources, marker, reads) else {
        return unread_part(verb, args, sources, why);
    };
    let option = args[..at].iter().rfind(|word| word.starts_with("--"));
    let place = option.map_or(String::new(), |option| format!(" after {option}"));
    Some(format!("cannot read this as a number: {word:?}{place}"))
}

/// `fchem network [options] --bound-pu ...`, the foam commands and `fchem migrate recipe` read their own options before
/// `--bound-pu` and the recipe binding after it. An option of theirs after it is reported missing, and a binding option
/// before it unknown.
fn wrong_side(verb: &Verb, args: &[String], why: &str) -> Option<(String, String)> {
    const SPLIT: &str = "--bound-pu";
    let split = args.iter().position(|word| word == SPLIT);
    if let Some(option) = why
        .strip_prefix("required input ")
        .and_then(|rest| rest.strip_suffix(" is missing"))
        && let Some(at) = args.iter().rposition(|word| word == option)
        && split.is_some_and(|split| split < at)
    {
        return Some((
            format!("{option} is given after {SPLIT}, where only the recipe binding is read"),
            format!("Put {option} and its values before {SPLIT}."),
        ));
    }
    let option = why
        .strip_prefix("unknown ")?
        .split_once(" option ")?
        .1
        .strip_prefix('"')?
        .strip_suffix('"')?;
    let at = args.iter().position(|word| word == option)?;
    let binding = |text: &str| text == option || text.starts_with(&format!("{option} "));
    let texts = help_texts(verb);
    // A help list that begins with `--bound-pu`, as `recipe_flags` of `fchem migrate recipe`, names what is read after it.
    let after_split = |path: &str| {
        texts
            .iter()
            .find(|(at, _)| at == path)
            .is_some_and(|(_, first)| first.starts_with(&format!("{SPLIT} ")))
    };
    let named = texts.iter().any(|(path, text)| {
        (path.contains("bound_pu") || after_split(path))
            && (binding(text) || text.strip_prefix(&format!("{SPLIT} ")).is_some_and(binding))
    });
    (named && split.is_none_or(|split| at < split)).then(|| {
        (
            format!("{option} is an option of the recipe binding, which is read after {SPLIT}"),
            format!("Write {SPLIT} before {option}."),
        )
    })
}

/// An option given fewer values than it takes reads the next option as a number, as in `--conversion 0.9 --bound-pu`.
/// The test of `stumbles`, on the option words that it leaves out: the word is blamed only if a marker in its place
/// changes the refusal to the one the marker gets.
fn short_option<'a>(
    verb: &Verb,
    args: &'a [String],
    sources: &Sources,
    why: &str,
) -> Option<(&'a str, &'a str)> {
    if !UNREAD.contains(&why) {
        return None;
    }
    let (marker, says) = if why == ZERO_BELOW {
        ("x", UNREAD[0])
    } else {
        ("1/0", ZERO_BELOW)
    };
    // From the end, as in `stumbles`: an option word after the short one leaves the refusal as it was, while one
    // before it can be read as a value of a variadic option and blamed wrongly.
    (1..args.len())
        .rev()
        .filter(|at| args[*at].starts_with("--"))
        .find_map(|at| {
            let mut tried = args.to_vec();
            marker.clone_into(&mut tried[at]);
            let refused = (verb.run)(&tried, sources).err()?;
            let option = args[..at].iter().rfind(|word| word.starts_with("--"))?;
            refused
                .what
                .starts_with(says)
                .then_some((&option[..], &args[at][..]))
        })
}

/// Every text of a verb's help with the keys above it, as in `command_help.bound_pu.binding_flags`.
fn help_texts(verb: &Verb) -> Vec<(String, String)> {
    fn walk(value: &Value, path: &str, found: &mut Vec<(String, String)>) {
        match value {
            Value::Text(text) => found.push((path.to_owned(), text.clone())),
            Value::Array(items) => items.iter().for_each(|item| walk(item, path, found)),
            Value::Object(fields) => {
                for (key, item) in fields {
                    walk(item, &format!("{path}.{key}"), found);
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    if let Some(help) = help(verb.run).and_then(|text| Value::parse(&text).ok()) {
        walk(&help, "", &mut found);
    }
    found
}

/// How a verb's help writes an option with its values, as in `--conversion LOW HIGH KIND SOURCE`. A verb with an
/// `--illustrative` form may list the option for both forms; the one on the command line is taken.
fn option_shape(verb: &Verb, args: &[String], option: &str) -> Option<String> {
    let example = args.iter().any(|word| word == ILLUSTRATIVE);
    let prefix = format!("{option} ");
    let shapes: Vec<(bool, String)> = help_texts(verb)
        .into_iter()
        .filter(|(_, text)| text.starts_with(&prefix))
        .map(|(path, text)| (path.contains("illustrative"), text))
        .collect();
    let (_, text) = shapes
        .iter()
        .find(|(form, _)| *form == example)
        .or_else(|| shapes.first())?;
    Some(
        text.split(" (")
            .next()
            .unwrap_or(text)
            .trim_end()
            .to_owned(),
    )
}

/// The parts of a `[A:|B:]NAME=LO,HI` or `LO..HI` word that do not read as numbers. `stumbles` replaces whole words, and
/// such a word with a marker in it is refused as a malformed range, not as a number. A word is named only if putting
/// numbers in place of its unread parts stops the refusal `why`, so a name such as `2,4-diol` is not blamed.
fn unread_part(verb: &Verb, args: &[String], sources: &Sources, why: &str) -> Option<String> {
    let files = sources.positions();
    let asked = |at: &usize| !args[*at].starts_with("--") && !files.contains(at);
    (0..args.len()).filter(asked).find_map(|at| {
        let word = &args[at];
        let start = word.rfind(['=', ':']).map_or(0, |at| at + 1);
        let (name, range) = word.split_at(start);
        let sep = ["..", ","].into_iter().find(|sep| range.contains(sep))?;
        let parts: Vec<&str> = range.split(sep).collect();
        let reads = |part: &str| part.parse::<Rational>().is_ok();
        let unread: Vec<&str> = parts.iter().copied().filter(|part| !reads(part)).collect();
        if unread.is_empty() {
            return None;
        }
        let read: Vec<&str> = parts
            .iter()
            .map(|part| if reads(part) { *part } else { "1" })
            .collect();
        let mut tried = args.to_vec();
        tried[at] = format!("{name}{}", read.join(sep));
        let refused = (verb.run)(&tried, sources).err();
        if refused.is_some_and(|refused| refused.what == why) {
            return None;
        }
        let option = args[..at].iter().rfind(|word| word.starts_with("--"));
        let place = option.map_or(String::new(), |option| format!(" after {option}"));
        let parts: Vec<String> = unread.iter().map(|part| format!("{part:?}")).collect();
        Some(format!(
            "cannot read this as a number: {} in {word:?}{place}",
            parts.join(" and ")
        ))
    })
}

/// What a range says when its ends are swapped. It names neither the option nor the numbers.
const SWAPPED: &str = "interval lower endpoint exceeds upper endpoint";

/// Where a range with its higher end first may be on the command line: two neighbouring numbers, or one word that holds
/// both ends, as in `mpcm=245,215` or `0.5..0.3`. Each is swapped in turn, and one is named when its swap stops the run
/// from saying `SWAPPED`. A swap may make a run calculate, or refuse for another reason, so a place that is no range can
/// be named too: then all are named. If none is, the range is in a file, or more than one range is swapped. The numbers are
/// quoted from `typed`, so 1e-15 is not shown as `args` has it, written out.
fn swapped(verb: &Verb, args: &[String], typed: &[String], sources: &Sources) -> (String, String) {
    let files = sources.positions();
    let number = |at: usize| {
        if files.contains(&at) {
            None
        } else {
            args[at].parse::<Rational>().ok()
        }
    };
    let after = |at: usize| {
        let option = args[..at].iter().rfind(|word| word.starts_with("--"));
        option.map_or(String::new(), |option| format!(" after {option}"))
    };
    // What was typed, where, the same the right way round, and the command line with it swapped.
    let mut places: Vec<(String, String, String, Vec<String>)> = Vec::new();
    for at in 0..args.len() {
        if at > 0 && matches!((number(at - 1), number(at)), (Some(lo), Some(hi)) if lo > hi) {
            let mut tried = args.to_vec();
            tried.swap(at - 1, at);
            let [high, low] = [&typed[at - 1], &typed[at]];
            let (wrong, right) = (format!("{high} {low}"), format!("{low} {high}"));
            places.push((wrong, after(at - 1), right, tried));
        }
        if !files.contains(&at)
            && let Some(word) = swapped_word(&args[at])
        {
            let mut tried = args.to_vec();
            tried[at].clone_from(&word);
            places.push((args[at].clone(), after(at), word, tried));
        }
    }
    let clears = |place: &&(String, String, String, Vec<String>)| {
        let refused = (verb.run)(&place.3, sources).err();
        !refused.is_some_and(|refused| refused.what == SWAPPED)
    };
    let fix = "Write every range with its lower end first.".to_owned();
    match places.iter().filter(clears).collect::<Vec<_>>()[..] {
        [(wrong, at, right, _)] => (
            format!("the range \"{wrong}\"{at} has its lower end last"),
            format!("Write the lower end first: {right}."),
        ),
        [] if places.is_empty() && !files.is_empty() => (
            "a range in an input file has its lower end above its upper end".to_owned(),
            fix,
        ),
        [] => (
            "a range has its lower end above its upper end".to_owned(),
            fix,
        ),
        ref several => (
            format!(
                "a range has its lower end last; it is one of {}",
                several
                    .iter()
                    .map(|(wrong, at, ..)| format!("\"{wrong}\"{at}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            fix,
        ),
    }
}

/// `word` with its two ends swapped, if it holds a range written high end first: `A,B` or `A..B`, perhaps after
/// `NAME=` or `A:`.
fn swapped_word(word: &str) -> Option<String> {
    let start = word.rfind(['=', ':']).map_or(0, |at| at + 1);
    let (name, range) = word.split_at(start);
    let sep = ["..", ","].into_iter().find(|sep| range.contains(sep))?;
    let (lo, hi) = range.split_once(sep)?;
    let high_first = lo.parse::<Rational>().ok()? > hi.parse::<Rational>().ok()?;
    high_first.then(|| format!("{name}{hi}{sep}{lo}"))
}

/// Keep the first rejected argument from the wrapped reader. Its JSON
/// response quotes option names with Rust's debug spelling, including any
/// punctuation inside them. A later field can contain arbitrary source text.
fn rejected_recipe_flag(reason: &str) -> Option<&str> {
    if let Some(flag) = reason.strip_prefix("unknown recipe binding option ") {
        return flag.strip_suffix(
            "; chemistry, index and route come from the file and cannot be overridden",
        );
    }
    if reason.starts_with("conditions block accepts only ")
        || reason.starts_with("boundary block accepts only ")
    {
        return reason.split_once("; found ").map(|(_, flag)| flag);
    }
    reason.strip_prefix("unknown history action ").or_else(|| {
        reason
            .strip_prefix("unknown ")?
            .split_once(" option ")
            .map(|(_, flag)| flag)
    })
}

/// An option that the help of the verb does not name, or a first word that its usage line has no place for.
fn mistyped(verb: &Verb, args: &[String], reason: &str) -> Option<String> {
    let example = illustrative_at(verb.path, args).is_some();
    let example = example.then(|| illustrative_help(verb)).flatten();
    let known = match example {
        Some(help) => format!("{ILLUSTRATIVE} {help}"),
        None => format!("{} {}", verb.usage, help(verb.run).unwrap_or_default()),
    };
    let named = |option: &str| {
        known.match_indices(option).any(|(at, _)| {
            let next = known[at + option.len()..].chars().next();
            !next.is_some_and(|c| c.is_ascii_alphanumeric() || c == '-')
        })
    };
    // In the --bound-pu --recipe tail, slot names, moisture sources and
    // reasons are data even when they look like flags. Keep scanning after
    // each complete field so a real typo still names the offending option.
    let takes_recipe = verb
        .files
        .iter()
        .any(|file| matches!(file, FileArg::After("--recipe", 1)));
    if takes_recipe && let Some(reported) = rejected_recipe_flag(reason) {
        return args
            .iter()
            .find(|flag| {
                flag.len() > 2
                    && flag.starts_with("--")
                    && format!("{flag:?}") == reported
                    && !named(flag)
            })
            .map(|flag| format!("unknown option {flag:?}"));
    }
    let prefix = crate::sources::parsed_prefix_len(verb.path, args);
    let mut binding = None;
    for (at, word) in args.iter().enumerate().skip(prefix) {
        if let Some(next) = binding {
            if at < next {
                continue;
            }
            if word == "--film" && verb.path == ["migrate", "recipe-history"] {
                // The film reader already identifies unknown actions and
                // options. Its other errors must survive dashed operands.
                break;
            }
            // Widths include the option itself (bound_pu::recipe_file::compile).
            binding = match word.as_str() {
                "--batch-g" | "--expect-formulation" => Some(at + 2),
                "--exclude" => Some(at + 3),
                "--residual-water-g" => Some(at + 5),
                _ => None,
            };
        } else if takes_recipe
            && word == "--bound-pu"
            && args.get(at + 1).is_some_and(|s| s == "--recipe")
        {
            binding = Some(at + 3);
        }
        if word.len() > 2 && word.starts_with("--") && !named(word) {
            return Some(format!("unknown option {word:?}"));
        }
    }
    let given = args.first().filter(|word| !word.starts_with('-'))?;
    let first = verb.usage.split(' ').nth(1 + verb.path.len())?;
    let wants_option = first.trim_start_matches('[').starts_with("--");
    // `conductivity|contact`: one of these words. Values are in capitals.
    let words = !first.is_empty() && first.chars().all(|c| c.is_ascii_lowercase() || c == '|');
    if wants_option || words && !first.split('|').any(|word| word == given) {
        return Some(format!("{given:?} stands where {first} should"));
    }
    None
}

/// The command's own `--help` record.
pub(crate) fn help(run: Run) -> Option<String> {
    run(&["--help".to_owned()], &Sources::default()).ok()
}

/// The help of a verb's `--illustrative` form, which has options of its own.
pub(crate) fn illustrative_help(verb: &Verb) -> Option<String> {
    let args = [ILLUSTRATIVE, "--help"].map(str::to_owned);
    let has_one = verb.usage.contains(ILLUSTRATIVE);
    has_one
        .then(|| (verb.run)(&args, &Sources::default()).ok())
        .flatten()
}

/// The largest element imbalance and the charge imbalance over signed `terms`, recomputed from the formulas.
///
/// `None` when a formula does not parse or a sum overflows; the envelope then carries no residual rather than a zero.
fn imbalance(terms: &[(Rational, &str)]) -> Option<[f64; 2]> {
    let mut atoms: BTreeMap<Atom, Rational> = BTreeMap::new();
    let mut charge = Rational::ZERO;
    for (coefficient, text) in terms {
        let formula = Formula::parse(text).ok()?;
        let amount = |count: i128| coefficient.checked_mul(Rational::integer(count)).ok();
        for (atom, count) in formula.atoms() {
            let sum = atoms.entry(*atom).or_insert(Rational::ZERO);
            *sum = sum.checked_add(amount(*count)?).ok()?;
        }
        charge = charge.checked_add(amount(formula.charge())?).ok()?;
    }
    let size = |r: Rational| (r.numerator() as f64 / r.denominator() as f64).abs();
    Some([
        atoms.into_values().map(size).fold(0.0, f64::max),
        size(charge),
    ])
}

/// Atom and charge residuals of a balanced equation, from the coefficients in its record.
pub(crate) fn balance_residuals(_args: &[String], payload: &Value) -> Option<[f64; 2]> {
    let mut terms = Vec::new();
    for (side, sign) in [("reactants", "-"), ("products", "")] {
        for term in payload.get(side)?.as_array()? {
            let coefficient = term.get("coefficient")?.as_str()?;
            terms.push((
                format!("{sign}{coefficient}").parse().ok()?,
                term.get("canonical")?.as_str()?,
            ));
        }
    }
    imbalance(&terms)
}

/// Atom and charge residuals of the signed terms on the command line.
pub(crate) fn reaction_residuals(args: &[String], _payload: &Value) -> Option<[f64; 2]> {
    let (pairs, []) = args.as_chunks::<2>() else {
        return None;
    };
    let terms: Option<Vec<_>> = pairs
        .iter()
        .map(|[coefficient, formula]| {
            let number = in_full(coefficient);
            let number = number.as_deref().unwrap_or(coefficient);
            Some((number.parse().ok()?, formula.as_str()))
        })
        .collect();
    imbalance(&terms?)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::verbs::VERBS;

    fn words(items: &[&str]) -> Vec<String> {
        items.iter().map(|&word| word.to_owned()).collect()
    }

    fn repo(path: &str) -> String {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path)
            .to_str()
            .unwrap()
            .to_owned()
    }

    fn run_cli(args: &[String]) -> (u8, Value) {
        let reply = crate::run(args, &mut std::io::empty(), false);
        let envelope = Value::parse(reply.stdout.trim_end()).unwrap();
        (reply.exit, envelope)
    }

    #[test]
    fn illustrative_dispatch_honors_option_boundaries_and_preserves_legacy_layouts() {
        assert_eq!(
            illustrative(&["network"], &words(&["--illustrative", "--point", "0.5"])),
            Some(words(&["--point", "0.5"]))
        );
        assert_eq!(
            illustrative(
                &["network"],
                &words(&[
                    "--conversion",
                    "0.1",
                    "0.2",
                    "--point",
                    "0.15",
                    "--illustrative"
                ]),
            ),
            Some(words(&["--conversion", "0.1", "0.2", "--point", "0.15"]))
        );
        assert_eq!(
            illustrative(
                &["meso", "foam-thermal"],
                &words(&["--specimen", "--illustrative", "--illustrative"]),
            ),
            Some(words(&["--specimen", "--illustrative"]))
        );
        assert_eq!(
            illustrative(
                &["meso", "foam-thermal"],
                &words(&[
                    "--observed-contact-window",
                    "1",
                    "2",
                    "src",
                    "--illustrative"
                ]),
            ),
            Some(words(&["--observed-contact-window", "1", "2", "src"]))
        );
        assert_eq!(
            illustrative(
                &["meso", "foam-recharge"],
                &words(&["--surface", "--retained-co2", "0", "0.1", "--illustrative"]),
            ),
            Some(words(&["--surface", "--retained-co2", "0", "0.1"]))
        );

        for (path, args) in [
            (
                &["network"][..],
                &[
                    "--conversion",
                    "0.95",
                    "1",
                    "illustrative",
                    "--illustrative",
                    "--bound-pu",
                    "--recipe",
                    "a.toml",
                ][..],
            ),
            (
                &["network"],
                &[
                    "--bound-pu",
                    "--recipe",
                    "--illustrative",
                    "--residual-water-g",
                    "0",
                    "0",
                    "illustrative",
                    "x",
                ],
            ),
            (
                &["meso", "foam-thermal"],
                &[
                    "--specimen",
                    "--illustrative",
                    "--article-point",
                    "25",
                    "0.85",
                    "--foam",
                ],
            ),
            (
                &["meso", "foam-thermal"],
                &[
                    "--observed-contact-window",
                    "1",
                    "2",
                    "--illustrative",
                    "--observed-foam-temperature-domain",
                    "280",
                    "320",
                ],
            ),
            (
                &["meso", "foam-thermal"],
                &[
                    "--bulk-k",
                    "0.05",
                    "0.05",
                    "illustrative",
                    "--illustrative",
                    "--foam",
                ],
            ),
            (
                &["meso", "foam-recharge"],
                &[
                    "--population-binding",
                    "mpcm",
                    "id",
                    "2",
                    "--illustrative",
                    "x",
                    "--weighed-article",
                    "a.toml",
                    "b.toml",
                ],
            ),
            (
                &["meso", "foam-recharge"],
                &[
                    "--population-binding",
                    "mpcm",
                    "id",
                    "2",
                    "x",
                    "x",
                    "--weighed-article",
                    "--illustrative",
                    "b.toml",
                ],
            ),
            (&["meso", "foam"], &["--illustrative"]),
        ] {
            assert_eq!(illustrative(path, &words(args)), None, "{path:?} {args:?}");
        }
    }

    #[test]
    fn illustrative_valued_real_network_and_legacy_controls_select_intended_command() {
        let pu_recipe =
            repo("crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml");
        let network_args = |lo: &str, hi: &str, recipe: &str, source: &str| {
            words(&[
                "network",
                "--conversion",
                lo,
                hi,
                "illustrative",
                source,
                "--functionality",
                "polyester_diol",
                "2",
                "x",
                "--functionality",
                "triol",
                "3",
                "x",
                "--functionality",
                "hdi_trimer",
                "3",
                "x",
                "--select-nominals",
                "--water-network",
                "bifunctional-linker",
                "--bound-pu",
                "--recipe",
                recipe,
                "--residual-water-g",
                "0",
                "0",
                "illustrative",
                "x",
                "--exclude",
                "solvent",
                source,
                "--exclude",
                "catalyst",
                "x",
            ])
        };

        let (exit, ok_net) = run_cli(&network_args("0.95", "1", &pu_recipe, "--illustrative"));
        assert_eq!(exit, 0, "{ok_net:?}");
        assert_eq!(
            ok_net
                .at("payload.binding.conversion_a.source")
                .and_then(Value::as_str),
            Some("--illustrative")
        );
        assert_eq!(
            ok_net
                .at("payload.bound_pu.design.input_mode")
                .and_then(Value::as_str),
            Some("recipe-file")
        );

        let (exit, domain_net) = run_cli(&network_args("2", "2", &pu_recipe, "--illustrative"));
        assert_eq!(exit, 2, "{domain_net:?}");
        assert_eq!(
            domain_net.at("refusal.code").and_then(Value::as_str),
            Some("FCHEM-RUNG-OUT-OF-DOMAIN")
        );

        let (exit, file_net) = run_cli(&network_args("0.95", "1", "--illustrative", "x"));
        assert_eq!(exit, 1, "{file_net:?}");
        assert_eq!(
            file_net.at("refusal.code").and_then(Value::as_str),
            Some("FCHEM-IO-SCHEMA-INVALID")
        );
        assert!(
            file_net
                .at("refusal.what")
                .and_then(Value::as_str)
                .is_some_and(|what| what.contains("cannot read --illustrative")),
            "{file_net:?}"
        );

        let (exit, legacy_net) = run_cli(&words(&[
            "network",
            "--conversion",
            "0.95",
            "--illustrative",
        ]));
        assert_eq!(exit, 0, "{legacy_net:?}");
        assert_eq!(legacy_net.at("payload.bound_pu.design.input_mode"), None);

        let (exit, ordinary_opt) = run_cli(&words(&[
            "network",
            "--illustrative",
            "--point-conversion",
            "1/2",
        ]));
        assert_eq!(exit, 1, "{ordinary_opt:?}");
        assert_eq!(
            ordinary_opt.at("refusal.what").and_then(Value::as_str),
            Some("unknown option \"--point-conversion\"")
        );

        let (exit, missing_flag) = run_cli(&words(&["network", "--point", "1/2"]));
        assert_eq!(exit, 1, "{missing_flag:?}");
        assert_eq!(
            missing_flag.at("refusal.what").and_then(Value::as_str),
            Some("unknown option \"--point\"")
        );
    }

    #[test]
    fn illustrative_valued_real_foam_commands_and_legacy_controls_select_intended_command() {
        let foam_verb = VERBS
            .iter()
            .find(|verb| verb.path == ["meso", "foam"])
            .unwrap();
        let foam_rel = "crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml";
        let foam_recipe = repo(foam_rel);
        let (id_exit, id_env) = run_cli(&words(&["formulate", "recipe", &foam_recipe]));
        assert_eq!(id_exit, 0, "{id_env:?}");
        let id = id_env
            .at("payload.formulation_id")
            .and_then(Value::as_str)
            .unwrap();
        let mut thermal = words(&[
            "meso",
            "foam-thermal",
            "--specimen",
            "--illustrative",
            "--thermal-expect-formulation",
            id,
            "--article-point",
            "25",
            "0.85",
            "--bulk-k",
            "0.05",
            "0.05",
            "illustrative",
            "x",
            "--bulk-rho",
            "50",
            "50",
            "illustrative",
            "x",
            "--bulk-cp",
            "1500",
            "1500",
            "illustrative",
            "x",
            "--bulk-temperature-domain",
            "285",
            "310",
            "--foam",
        ]);
        thermal.extend(foam_verb.example.iter().map(|&word| {
            if word == foam_rel {
                foam_recipe.clone()
            } else {
                word.to_owned()
            }
        }));
        let (exit, ok_thermal) = run_cli(&thermal);
        assert_eq!(exit, 0, "{ok_thermal:?}");
        assert_eq!(
            ok_thermal
                .at("payload.thermal_card.specimen")
                .and_then(Value::as_str),
            Some("--illustrative")
        );
        assert_eq!(
            ok_thermal
                .at("payload.foam.bound_pu.design.input_mode")
                .and_then(Value::as_str),
            Some("recipe-file")
        );

        let (exit, legacy_thermal) = run_cli(&words(&[
            "meso",
            "foam-thermal",
            "--specimen",
            "--illustrative",
            "--illustrative",
        ]));
        assert_eq!(exit, 0, "{legacy_thermal:?}");
        assert_eq!(
            legacy_thermal
                .at("payload.thermal_card.specimen")
                .and_then(Value::as_str),
            Some("--illustrative")
        );
        assert_eq!(
            legacy_thermal.at("payload.foam.bound_pu.design.input_mode"),
            None
        );

        let coupled = VERBS
            .iter()
            .find(|verb| verb.path == ["meso", "foam-coupled-recharge"])
            .unwrap();
        let at_binding = coupled
            .example
            .iter()
            .position(|&word| word == "--population-binding")
            .unwrap();
        let capsules = coupled.example[at_binding + 2];
        let weighing = repo("docs/examples/recipe_coupled_weighing.toml");
        let recharge = words(&[
            "meso",
            "foam-recharge",
            "--population-binding",
            "mpcm",
            capsules,
            "2",
            "--illustrative",
            "x",
            "--thermal-reduction",
            "core",
            "290",
            "300",
            "0",
            "30000",
            "0.01",
            "0.01",
            "x",
            "--feedback-ratio",
            "0.001",
            "0.002",
            "illustrative",
            "x",
            "--relaxation-ratio",
            "0.001",
            "0.002",
            "illustrative",
            "x",
            "--class",
            "only",
            "1",
            "0.000005",
            "0.000005",
            "illustrative",
            "x",
            "x",
            "--growth-linear",
            "only",
            "90",
            "90",
            "illustrative",
            "x",
            "290",
            "300",
            "--stage",
            "cool",
            "60",
            "60",
            "illustrative",
            "x",
            "294",
            "294",
            "illustrative",
            "x",
            "--hazard",
            "cool",
            "only",
            "0.000005",
            "290",
            "300",
            "0.000001",
            "0.000005",
            "1/30",
            "1/30",
            "illustrative",
            "x",
            "0",
            "0",
            "illustrative",
            "x",
            "0",
            "0",
            "illustrative",
            "x",
            "--weighed-article",
            &foam_recipe,
            &weighing,
        ]);
        let (exit, ok_recharge) = run_cli(&recharge);
        assert_eq!(exit, 0, "{ok_recharge:?}");
        assert_eq!(
            ok_recharge.at("payload.schema").and_then(Value::as_str),
            Some("fchem.weighed-article-recharge.v1")
        );
        assert_eq!(
            ok_recharge
                .at("payload.population_binding.specimen_state")
                .and_then(Value::as_str),
            Some("--illustrative")
        );

        let (exit, legacy_recharge) = run_cli(&words(&[
            "meso",
            "foam-recharge",
            "--time",
            "600",
            "--illustrative",
        ]));
        assert_eq!(exit, 0, "{legacy_recharge:?}");
        assert_eq!(
            legacy_recharge.at("payload.schema").and_then(Value::as_str),
            Some("fchem.foam-recharge.v1")
        );
    }
}
