//! The staged `fchem` command line (FW-51.08).
//!
//! One binary over commands that already work: formulas, recipes, network statistics, thermal and recharge models,
//! migrant bookkeeping, the sealed data packs and the refusal catalogue. Each verb runs an existing command and puts
//! its record in one `fchem.cli-envelope.v1` result. See `CONTRACT.md` for what a result does and does not say.
#![forbid(unsafe_code)]

mod catalog;
mod commands;
mod compare;
mod decide;
mod durability;
pub mod envelope;
mod explain;
mod journey;
pub mod json;
mod pack;
pub mod passport;
pub mod robot;
pub mod score;
mod screen;
pub mod verbs;

use std::io::{IsTerminal as _, Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use fchem_elements::codec::document_hash;
use fchem_runtime::{
    Envelope as Limits, LineageId, RULE_1_1, RuntimeConfig, RuntimeProfile, ensure_thread_env,
    enter, run_bounded,
};

pub use explain::is_catalogued;

use envelope::{ClaimClass, Envelope, Outcome, PROVENANCE, Refused, Residual};
use json::Value;
use passport::{Stamp, Which};
use verbs::{FileArg, NO_VERB, NOT_STAGED, VERBS, Verb};

/// `docs/delivery/FW-51/fchem_envelope_v1.schema.json`, as `--schema` prints it.
pub const SCHEMA: &str = include_str!("../../../docs/delivery/FW-51/fchem_envelope_v1.schema.json");

/// The most a verb reads from one file or from standard input for the digest. Each command's own limit is lower.
const MAX_INPUT_BYTES: u64 = 16 << 20;
const MAX_WALL_S: u64 = 3600;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Json,
    Table,
}

/// The flags every verb takes, and the rest of the command line.
struct Globals {
    format: Option<Format>,
    seed: Option<u64>,
    wall_s: u64,
    out_receipt: Option<PathBuf>,
    help_json: bool,
    schema: bool,
    rest: Vec<String>,
}

const GLOBAL_FLAGS: [(&str, &str); 8] = [
    (
        "--format json|table",
        "json unless standard output is a terminal",
    ),
    (
        "--out-receipt FILE",
        "also save the JSON result to a new file",
    ),
    (
        "--budget-wall-s N",
        "refuse a result that took longer than N seconds, at most 3600",
    ),
    (
        "--seed N",
        "recorded for replay; no staged verb draws random numbers",
    ),
    ("--quiet", "accepted; staged verbs print no progress"),
    ("--help-json", "this help, for programs"),
    (
        "--schema",
        "the JSON schema of a result; with a verb, of that verb's results",
    ),
    (
        "--",
        "pass everything after this to the verb, not to fchem; a last --help still prints the verb's help",
    ),
];

fn globals(args: &[String]) -> Result<Globals, Refused> {
    let mut out = Globals {
        format: None,
        seed: None,
        wall_s: MAX_WALL_S,
        out_receipt: None,
        help_json: false,
        schema: false,
        rest: Vec::new(),
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| Refused::usage(format!("{arg} needs a value"), "Run fchem --help."))
        };
        match arg.as_str() {
            "--format" => {
                out.format = Some(match value()?.as_str() {
                    "json" => Format::Json,
                    "table" => Format::Table,
                    other => {
                        return Err(Refused::usage(
                            format!("--format {other:?} is not json or table"),
                            "Pass --format json or --format table.",
                        ));
                    }
                });
            }
            "--seed" => {
                out.seed = Some(whole("--seed", value()?)?);
            }
            "--budget-wall-s" => {
                let seconds = whole("--budget-wall-s", value()?)?;
                if !(1..=MAX_WALL_S).contains(&seconds) {
                    return Err(Refused::resource(
                        "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
                        format!("a wall limit of {seconds} s is outside 1 to {MAX_WALL_S} s"),
                        "Pass a limit between 1 and 3600 seconds.",
                    ));
                }
                out.wall_s = seconds;
            }
            "--out-receipt" => out.out_receipt = Some(PathBuf::from(value()?)),
            "--quiet" => {}
            "--help-json" => out.help_json = true,
            "--schema" => out.schema = true,
            "--" => out.rest.extend(args.by_ref().cloned()),
            _ => out.rest.push(arg.clone()),
        }
    }
    Ok(out)
}

fn whole(flag: &str, text: &str) -> Result<u64, Refused> {
    text.parse().map_err(|_| {
        Refused::usage(
            format!("{flag} {text:?} is not a whole number"),
            "Pass a non-negative whole number.",
        )
    })
}

/// What to print and how to exit.
pub struct Reply {
    pub stdout: String,
    pub exit: u8,
}

/// The binary's `main`: thread limits, then the arguments, then one bounded run (contract §1).
#[must_use]
pub fn main_entry() -> ExitCode {
    let terminal = std::io::stdout().is_terminal();
    // The first step of every fchem process: it may re-execute this binary once, before anything has started.
    let threads = ensure_thread_env(RULE_1_1.cores);
    let args: Result<Vec<String>, _> = std::env::args_os()
        .skip(1)
        .map(std::ffi::OsString::into_string)
        .collect();
    let reply = match (threads, args) {
        (Err(e), args) => refuse(
            &args.unwrap_or_default(),
            terminal,
            Refused::resource(
                "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
                format!("the thread limit could not be set: {e}"),
                "Set RAYON_NUM_THREADS to a number from 1 to 8 and run again.",
            ),
        ),
        (Ok(_), Err(_)) => refuse(
            &[],
            terminal,
            Refused::usage("an argument is not valid UTF-8", "Pass UTF-8 text."),
        ),
        (Ok(_), Ok(args)) => run(&args, &mut std::io::stdin().lock(), terminal),
    };
    let mut stdout = std::io::stdout().lock();
    let printed = stdout
        .write_all(reply.stdout.as_bytes())
        .and_then(|()| stdout.flush());
    ExitCode::from(if printed.is_ok() { reply.exit } else { 1 })
}

/// A refusal before any verb ran.
fn refuse(args: &[String], terminal: bool, refused: Refused) -> Reply {
    // Honour --format even when another argument is wrong.
    let asked = args.windows(2).find(|w| w[0] == "--format").map(|w| &w[1]);
    let table = asked.map_or(terminal, |format| format == "table");
    finish(
        args,
        &[],
        None,
        &digest(&["none"], args, &[], &[]),
        None,
        &NO_VERB,
        ClaimClass::NoClaim,
        &[],
        &[],
        Err(refused),
        Instant::now(),
        MAX_WALL_S,
        if table { Format::Table } else { Format::Json },
    )
    .1
}

/// Run one command line.
pub fn run(args: &[String], stdin: &mut dyn Read, terminal: bool) -> Reply {
    let started = Instant::now();
    let globals = match globals(args) {
        Ok(globals) => globals,
        Err(e) => return refuse(args, terminal, e),
    };
    let plain = |stdout: String| Reply { stdout, exit: 0 };
    let rest = &globals.rest;
    let asks_help = |arg: &String| matches!(arg.as_str(), "--help" | "-h" | "help");
    if globals.schema && rest.is_empty() {
        return plain(SCHEMA.to_owned());
    }
    if globals.help_json || matches!(&rest[..], [a, b] if a == "--help" && b == "--json") {
        return plain(help_json());
    }
    if matches!(&rest[..], [only] if asks_help(only)) {
        return plain(help(VERBS));
    }
    if let [first, named @ ..] = &rest[..]
        && first == "robot-docs"
    {
        return match (named, find(named)) {
            ([], _) => plain(robot::PAGE.to_owned()),
            (_, Ok((verb, []))) => plain(robot::section_of(verb)),
            (_, Ok((_, [extra, ..]))) => refuse(
                args,
                terminal,
                Refused::usage(
                    format!("robot-docs takes one verb, not also {extra:?}"),
                    "Run fchem robot-docs, or fchem robot-docs VERB.",
                ),
            ),
            (_, Err(group)) => refuse(args, terminal, not_a_verb(named, &group)),
        };
    }
    let (verb, verb_args) = match find(rest) {
        Ok(found) => found,
        Err(group) => {
            if let ([_, last], [_, ..]) = (&rest[..], &group[..])
                && asks_help(last)
            {
                return plain(help_for(&group));
            }
            return refuse(args, terminal, not_a_verb(rest, &group));
        }
    };
    if globals.schema {
        return plain(robot::schema(verb));
    }
    let format = globals.format.unwrap_or(if terminal {
        Format::Table
    } else {
        Format::Json
    });
    // A last `--help` asks for the help of the verb, whatever stands before it, `--` included. No verb takes such a value.
    let help_only = matches!(verb_args, [.., last] if matches!(last.as_str(), "--help" | "-h"));
    let [mut inputs, mut canonical] = [String::new(), String::new()];
    let outcome = if help_only {
        inputs = digest(verb.path, verb_args, &[], &[]);
        Ok(verb_help(verb))
    } else {
        read_inputs(verb, verb_args, stdin).and_then(|([given, sorted], text)| {
            (inputs, canonical) = (given, sorted);
            let wall = Duration::from_secs(globals.wall_s);
            bounded(wall, &inputs, || (verb.run)(verb_args, text.as_deref()))
        })
    };
    if inputs.is_empty() {
        // An input could not be read, so only the arguments identify the run.
        inputs = digest(verb.path, verb_args, &[], &[]);
    }
    let residuals = match (&outcome, verb.residuals) {
        (Ok(payload), Some(compute)) if !help_only => Value::parse(payload)
            .ok()
            .and_then(|payload| compute(verb_args, &payload))
            .map(|[atoms, charge]| {
                vec![
                    Residual {
                        name: "element_balance_inf",
                        value: atoms,
                        unit: "atom",
                        tolerance: 0.0,
                    },
                    Residual {
                        name: "charge_balance",
                        value: charge,
                        unit: "elementary_charge",
                        tolerance: 0.0,
                    },
                ]
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    let class = if help_only {
        ClaimClass::NoClaim
    } else {
        verb.class
    };
    let (record, reply) = finish(
        args,
        verb.path,
        globals.seed,
        &inputs,
        (!help_only).then_some((&verb.stamp, &canonical)),
        &verb.explicits,
        class,
        &residuals,
        if help_only { &[] } else { verb.shows },
        outcome,
        started,
        globals.wall_s,
        format,
    );
    match globals.out_receipt {
        Some(path) => match save(&path, &record) {
            Ok(()) => reply,
            Err(e) => refuse(
                args,
                terminal,
                Refused::usage(
                    format!("the result was not saved to {}: {e}", path.display()),
                    "Name a new file in a directory you can write to. Existing files are never replaced.",
                ),
            ),
        },
        None => reply,
    }
}

/// Build the envelope and print it. Returns the JSON record too.
#[allow(clippy::too_many_arguments)]
fn finish(
    args: &[String],
    command: &[&str],
    seed: Option<u64>,
    inputs: &str,
    passport: Option<(&Stamp, &String)>,
    explicits: &envelope::Explicits,
    class: ClaimClass,
    residuals: &[Residual],
    shows: &[&str],
    outcome: Outcome,
    started: Instant,
    limit_wall_s: u64,
    format: Format,
) -> (String, Reply) {
    let argv: Vec<String> = std::iter::once("fchem".to_owned())
        .chain(args.iter().cloned())
        .collect();
    let command = if command.is_empty() {
        &["fchem"]
    } else {
        command
    };
    let envelope = Envelope {
        argv: &argv,
        command,
        seed,
        inputs,
        class,
        explicits: *explicits,
        stamp: passport.map(|(stamp, _)| stamp),
        canonical_inputs: passport.map_or(inputs, |(_, canonical)| canonical.as_str()),
        residuals,
        outcome: &outcome,
        shows,
        wall_ms: started.elapsed().as_millis(),
        limit_wall_s,
    };
    let record = envelope.json() + "\n";
    let stdout = match format {
        Format::Json => record.clone(),
        Format::Table => envelope.table(),
    };
    let exit = outcome.as_ref().err().map_or(0, |refused| refused.exit);
    (record, Reply { stdout, exit })
}

/// Save `record` under a new name in one step, without replacing anything.
fn save(path: &Path, record: &str) -> std::io::Result<()> {
    let name = path
        .file_name()
        .ok_or_else(|| std::io::Error::other("it is not a file name"))?;
    let mut part = std::ffi::OsString::from(".");
    part.push(name);
    part.push(format!(".{}.part", std::process::id()));
    let part = path.with_file_name(part);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&part)?;
    let linked = file
        .write_all(record.as_bytes())
        .and_then(|()| file.sync_all())
        // A hard link fails when `path` exists, so a receipt is never overwritten.
        .and_then(|()| std::fs::hard_link(&part, path));
    std::fs::remove_file(&part)?;
    linked
}

/// The verb at the start of `rest` and its arguments, or the verbs that share its first word.
fn find(rest: &[String]) -> Result<(&'static Verb, &[String]), Vec<&'static Verb>> {
    let starts = |verb: &&Verb| {
        verb.path.len() <= rest.len() && verb.path.iter().zip(rest).all(|(a, b)| a == b)
    };
    // `network cure-tg` before `network`.
    if let Some(verb) = VERBS.iter().filter(starts).max_by_key(|v| v.path.len()) {
        return Ok((verb, &rest[verb.path.len()..]));
    }
    Err(VERBS
        .iter()
        .filter(|v| rest.first().is_some_and(|first| v.path[0] == first))
        .collect())
}

fn not_a_verb(rest: &[String], group: &[&'static Verb]) -> Refused {
    let Some(first) = rest.first() else {
        return Refused::usage(
            "no verb given",
            "Run fchem --help for the verbs, or start with: fchem formula balance C3H8 O2 --to CO2 H2O",
        );
    };
    if let Some(later) = NOT_STAGED.iter().find(|v| v.name == first) {
        return Refused::usage(
            format!(
                "`fchem {first}` does not exist yet. Work item {} delivers it",
                later.bead
            ),
            later.instead,
        );
    }
    let names = |verbs: &[&Verb]| {
        verbs
            .iter()
            .map(|v| format!("`fchem {}`", v.path.join(" ")))
            .collect::<Vec<_>>()
            .join(", ")
    };
    if !group.is_empty() {
        let asked = rest.get(1).map_or_else(
            || format!("`fchem {first}` needs a second word"),
            |second| format!("`fchem {first} {second}` is not a verb"),
        );
        return Refused::usage(asked, format!("Use {}.", names(group)));
    }
    let near: Vec<&Verb> = VERBS
        .iter()
        .filter(|v| v.path.iter().any(|word| distance(word, first) <= 2))
        .collect();
    let fix = if near.is_empty() {
        "Run fchem --help for the verbs.".to_owned()
    } else {
        format!("Did you mean {}?", names(&near))
    };
    Refused::usage(format!("`{first}` is not a verb"), fix)
}

/// Levenshtein distance.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let replace = diagonal + usize::from(x != *y);
            diagonal = row[j + 1];
            row[j + 1] = replace.min(diagonal + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

/// The positions of the verb's file arguments that are present.
fn file_positions(verb: &Verb, args: &[String]) -> Vec<usize> {
    let mut at: Vec<usize> = verb
        .files
        .iter()
        .flat_map(|file| match *file {
            FileArg::At(i) => vec![i],
            FileArg::Receipt(i) => match args.get(i) {
                Some(arg) if arg.ends_with(".json") => vec![i],
                _ => vec![],
            },
            FileArg::After(flag, n) => args
                .iter()
                .enumerate()
                .filter(|(_, arg)| *arg == flag)
                .map(|(i, _)| i + n)
                .collect(),
        })
        .filter(|&i| i < args.len() && !args[i].starts_with("--"))
        .collect();
    at.sort_unstable();
    at.dedup();
    at
}

/// Read what the verb will read: the digests of its arguments and files, as given and in canonical order, and the text
/// of standard input if used.
fn read_inputs(
    verb: &Verb,
    args: &[String],
    stdin: &mut dyn Read,
) -> Result<([String; 2], Option<String>), Refused> {
    let mut contents: Vec<(usize, Vec<u8>)> = Vec::new();
    let mut piped = None;
    for at in file_positions(verb, args) {
        let path = &args[at];
        let bytes = if path == "-" {
            if !verb.stdin {
                return Err(Refused::usage(
                    format!(
                        "`fchem {}` does not read standard input",
                        verb.path.join(" ")
                    ),
                    "Save the input to a file and pass its path, so the result can record what it read.",
                ));
            }
            if piped.is_some() {
                return Err(Refused::usage(
                    "only one input can be standard input",
                    "Pass the other as a file.",
                ));
            }
            let bytes = read_some(stdin).map_err(|e| {
                Refused::usage(
                    format!("cannot read standard input: {e}"),
                    "Pipe a file in.",
                )
            })?;
            let text = String::from_utf8(bytes.clone()).map_err(|_| {
                Refused::usage("standard input is not valid UTF-8", "Pipe in a UTF-8 file.")
            })?;
            piped = Some(text);
            bytes
        } else {
            let unreadable = |why: String| {
                Refused::usage(format!("cannot read {path}: {why}"), "Check the path.")
            };
            let meta = std::fs::metadata(path).map_err(|e| unreadable(e.to_string()))?;
            if !meta.is_file() {
                // A pipe can be read once, and the digest and the command each need the bytes.
                return Err(unreadable("it is not a regular file".to_owned()));
            }
            std::fs::File::open(path)
                .and_then(|mut file| read_some(&mut file))
                .map_err(|e| unreadable(e.to_string()))?
        };
        contents.push((at, bytes));
    }
    let digests = [&[][..], verb.stamp.unordered]
        .map(|unordered| digest(verb.path, args, &contents, unordered));
    let [given, mut sorted] = digests;
    if !verb.stamp.reads.is_empty() {
        sorted = with_corpus(&sorted, args, &verb.stamp);
    }
    Ok(([given, sorted], piped))
}

fn read_some(reader: &mut dyn Read) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(MAX_INPUT_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_INPUT_BYTES {
        return Err(std::io::Error::other("it is larger than 16 MiB"));
    }
    Ok(bytes)
}

/// A digest of `inputs`, of the files that the stamp `reads` under `--root` or under the working directory, and of the
/// verb's surroundings.
///
/// What cannot be read counts as unreadable. The verb itself then refuses, or says what is missing.
fn with_corpus(inputs: &str, args: &[String], stamp: &Stamp) -> String {
    fn add(whole: &mut Vec<u8>, path: &Path, name: &str, which: Which) {
        let mut part = |kind: u8, bytes: &[u8]| {
            whole.push(kind);
            whole.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
            whole.extend_from_slice(bytes);
        };
        part(b'n', name.as_bytes());
        if let Ok(entries) = std::fs::read_dir(path) {
            let mut names: Vec<String> = entries
                .flatten()
                .map(|entry| (entry.file_name(), entry.path().is_dir()))
                .map(|(name, folder)| (name.to_string_lossy().into_owned(), folder))
                .filter(|(name, folder)| which.takes(name, *folder))
                .map(|(name, _)| name)
                .collect();
            names.sort();
            part(b'd', &(names.len() as u64).to_le_bytes());
            for child in names {
                add(whole, &path.join(&child), &child, which);
            }
        } else {
            match std::fs::read(path) {
                Ok(bytes) => part(b'f', &bytes),
                Err(_) => part(b'x', &[]),
            }
        }
    }
    let root = args.windows(2).find(|pair| pair[0] == "--root");
    let root = Path::new(root.map_or(".", |pair| &pair[1]));
    let mut whole = inputs.as_bytes().to_vec();
    for (name, which) in stamp.reads {
        add(&mut whole, &root.join(name), name, *which);
    }
    if let Some(surroundings) = stamp.surroundings {
        whole.extend_from_slice(surroundings().as_bytes());
    }
    format!("b3:{}", document_hash(&whole).to_hex())
}

/// The positions of the arguments, with each `unordered` option and its values moved to the end and sorted by text. Two
/// command lines that differ only in the order of those options give the same sequence of arguments.
fn canonical_order(args: &[String], unordered: &[(&str, usize)]) -> Vec<usize> {
    let (mut fixed, mut options) = (Vec::new(), Vec::new());
    let mut at = 0;
    while at < args.len() {
        let taken = unordered.iter().find(|(flag, _)| *flag == args[at]);
        let end = taken.map_or(at + 1, |(_, values)| (at + 1 + values).min(args.len()));
        if taken.is_some() {
            options.push(at..end);
        } else {
            fixed.push(at);
        }
        at = end;
    }
    options.sort_by(|a, b| args[a.clone()].cmp(&args[b.clone()]));
    fixed
        .into_iter()
        .chain(options.into_iter().flatten())
        .collect()
}

/// BLAKE3 over the verb, its arguments and its files. A file counts by content, not by path. The order of `unordered`
/// options does not count.
fn digest(
    verb: &[&str],
    args: &[String],
    files: &[(usize, Vec<u8>)],
    unordered: &[(&str, usize)],
) -> String {
    let mut whole = Vec::new();
    let mut part = |kind: u8, bytes: &[u8]| {
        whole.push(kind);
        whole.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        whole.extend_from_slice(bytes);
    };
    part(b's', b"fchem.cli-inputs.v1");
    for word in verb {
        part(b'v', word.as_bytes());
    }
    for at in canonical_order(args, unordered) {
        match files.iter().find(|(i, _)| *i == at) {
            Some((_, bytes)) => part(b'f', bytes),
            None => part(b'a', args[at].as_bytes()),
        }
    }
    format!("b3:{}", document_hash(&whole).to_hex())
}

/// Run `work` inside the runtime's bounded region (contract §1), as the run that `inputs` identifies.
///
/// The commands do not poll for cancellation, so the wall limit is checked when they return: a late result is
/// refused, not interrupted.
pub fn bounded(wall: Duration, inputs: &str, work: impl FnOnce() -> Outcome) -> Outcome {
    let limits = Limits { wall, ..RULE_1_1 };
    let lineage = LineageId(document_hash(inputs));
    let outcome = enter(
        RuntimeConfig::with_profile(RuntimeProfile::m0("fchem-cli", 1)),
        async |cx| {
            run_bounded(cx, &lineage, limits, cx.budget(), |checkpoint, _| {
                let done = work();
                // The refusal is sticky, and `run_bounded` turns it into a cancelled outcome.
                let _ = checkpoint.checkpoint();
                done
            })
        },
    );
    if outcome.is_cancelled() {
        return Err(Refused::resource(
            "FCHEM-WK-BUDGET",
            format!(
                "the run took longer than its limit of {} s",
                wall.as_secs_f64()
            ),
            "Raise --budget-wall-s, or give a smaller problem.",
        ));
    }
    outcome
        .into_result()
        .unwrap_or_else(|e| Err(Refused::internal(format!("the run ended early: {e:?}"))))
}

fn help(verbs: &[Verb]) -> String {
    let mut out = String::from(
        "fchem: chemistry bookkeeping and unadmitted model estimates (staged build)\n\nUsage: fchem VERB [arguments] [--format json|table]\n\nVerbs\n",
    );
    let width = verbs
        .iter()
        .map(|v| v.path.join(" ").len())
        .max()
        .unwrap_or(0);
    for verb in verbs {
        out += &format!("  {:<width$}  {}\n", verb.path.join(" "), verb.summary);
    }
    out += "\nOptions for every verb\n";
    for (flag, meaning) in GLOBAL_FLAGS {
        out += &format!("  {flag:<20}  {meaning}\n");
    }
    out += "\nExit codes: 0 result, 1 usage or file error, 2 refused with a reason, 3 over a resource limit\n\n";
    out += "Try:\n  fchem formula balance C3H8 O2 --to CO2 H2O\n  fchem network --illustrative\n  fchem VERB --help\n  fchem robot-docs VERB\n";
    out
}

fn help_for(group: &[&Verb]) -> String {
    group
        .iter()
        .map(|verb| format!("{}\n  {}\n", verb.usage, verb.summary))
        .collect()
}

fn verb_json(verb: &Verb) -> String {
    format!(
        "\"command\":{},\"usage\":{},\"summary\":{},\"example\":{},\"claim_class\":{},\"reads_stdin\":{},\"refusal_codes\":{}",
        json::strings(verb.path),
        json::string(verb.usage),
        json::string(verb.summary),
        json::strings(&[&["fchem"], verb.path, verb.example].concat()),
        json::string(verb.class.as_str()),
        verb.stdin,
        json::strings(&robot::codes(verb))
    )
}

/// `fchem VERB --help`: this verb, then the wrapped command's own flags.
fn verb_help(verb: &Verb) -> String {
    format!(
        "{{\"schema\":\"fchem.cli-verb-help.v1\",{},\"command_help\":{}}}",
        verb_json(verb),
        commands::help(verb.run).unwrap_or_else(|| "null".to_owned())
    )
}

fn help_json() -> String {
    let verbs: Vec<String> = VERBS
        .iter()
        .map(|v| format!("{{{}}}", verb_json(v)))
        .collect();
    let later: Vec<String> = NOT_STAGED
        .iter()
        .map(|v| {
            format!(
                "{{\"command\":[{}],\"work_item\":{},\"note\":{}}}",
                json::string(v.name),
                json::string(v.bead),
                json::string(v.instead)
            )
        })
        .collect();
    let flags: Vec<String> = GLOBAL_FLAGS
        .iter()
        .map(|(flag, meaning)| {
            format!(
                "{{\"flag\":{},\"meaning\":{}}}",
                json::string(flag),
                json::string(meaning)
            )
        })
        .collect();
    format!(
        "{{\"schema\":\"fchem.cli-help.v1\",\"version\":{},\"provenance\":{},\"result_schema\":\"fchem.cli-envelope.v1\",\"verbs\":[{}],\"not_yet\":[{}],\"global_flags\":[{}],\"exit_codes\":{{\"0\":\"result\",\"1\":\"usage or file error\",\"2\":\"refused with a reason\",\"3\":\"over a resource limit\"}}}}\n",
        json::string(env!("CARGO_PKG_VERSION")),
        json::string(PROVENANCE),
        verbs.join(","),
        later.join(","),
        flags.join(",")
    )
}
