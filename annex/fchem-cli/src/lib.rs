//! The staged `fchem` command line (FW-51.08).
//!
//! One binary over commands that already work: formulas, structures, recipes, network statistics, thermal and recharge
//! models, migrant bookkeeping, the sealed data packs and the refusal catalogue. Each verb runs an existing command and
//! puts its record in one `fchem.cli-envelope.v1` result. See `CONTRACT.md` for what a result does and does not say.
#![forbid(unsafe_code)]

mod batch;
mod catalog;
mod commands;
mod compare;
mod crossing;
mod decide;
mod draft;
mod durability;
mod duty;
pub mod envelope;
mod explain;
mod journey;
pub mod json;
pub mod limits;
mod melt_window;
mod options;
mod pack;
pub mod passport;
mod polymer;
mod replay;
mod retention;
pub mod robot;
pub mod score;
mod screen;
mod sources;
mod structure;
mod tack;
mod touch;
pub mod verbs;
mod words;

use std::cell::Cell;
use std::io::{IsTerminal as _, Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use fchem_elements::codec::document_hash;
use fchem_runtime::{
    Envelope as Limits, LineageId, RULE_1_1, RuntimeConfig, RuntimeProfile, ensure_thread_env,
    enter, run_bounded,
};

pub use explain::is_catalogued;

use envelope::{ClaimClass, Envelope, Outcome, PROVENANCE, Refused, Residual};
use json::Value;
use passport::Stamp;
use sources::{Part, Sources};
use verbs::{NO_VERB, NOT_STAGED, VERBS, Verb};

/// `docs/delivery/FW-51/fchem_envelope_v1.schema.json`, as `--schema` prints it.
pub const SCHEMA: &str = include_str!("../../../docs/delivery/FW-51/fchem_envelope_v1.schema.json");

const MAX_WALL_S: u64 = 3600;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Json,
    Table,
}

/// The flags every verb takes, and the rest of the command line.
#[derive(Default)]
struct Globals {
    format: Option<Format>,
    seed: Option<u64>,
    /// `None`: the limit of the verb.
    wall_s: Option<u64>,
    out_receipt: Option<PathBuf>,
    help_json: bool,
    schema: bool,
    rest: Vec<String>,
}

const GLOBAL_FLAGS: [(&str, &str); 10] = [
    (
        "--args FILE",
        "read a command, or a part of one, from FILE: words as you would type them, and # starts a comment",
    ),
    (
        "--format json|table",
        "json unless standard output is a terminal; --json is short for --format json",
    ),
    (
        "--out-receipt FILE",
        "also save the JSON result to a new file",
    ),
    (
        "--budget-wall-s N",
        "stop after N seconds and refuse, at most 3600 (default 60 for structure inspect and polymer inspect, 3600 for the others)",
    ),
    (
        "--seed N",
        "recorded for replay; no staged verb draws random numbers",
    ),
    ("--quiet", "accepted; staged verbs print no progress"),
    ("--help-json", "this help, for programs"),
    (
        "--version",
        "the version, the commit and the compiler of this program",
    ),
    (
        "--schema",
        "the JSON schema of a result; with a verb, of that verb's results",
    ),
    (
        "--",
        "pass everything after this to the verb, not to fchem; a last --help still prints the verb's help",
    ),
];

impl Globals {
    fn format(&self, terminal: bool) -> Format {
        self.format.unwrap_or(if terminal {
            Format::Table
        } else {
            Format::Json
        })
    }
}

fn asks_version(arg: &str) -> bool {
    matches!(arg, "--version" | "-V" | "version")
}

fn asks_help(arg: &str) -> bool {
    matches!(arg, "--help" | "-h" | "help")
}

/// Consume each global flag with its operand, even if that operand looks like a flag.
fn next_global<'a>(
    args: &mut impl Iterator<Item = &'a String>,
) -> Option<(&'a str, Option<&'a str>)> {
    let arg = args.next()?.as_str();
    let operand = match arg {
        "--format" | "--seed" | "--budget-wall-s" | "--out-receipt" => {
            args.next().map(String::as_str)
        }
        _ => None,
    };
    Some((arg, operand))
}

fn globals(args: &[String]) -> Result<Globals, Refused> {
    let mut out = Globals::default();
    let mut args = args.iter();
    while let Some((arg, operand)) = next_global(&mut args) {
        let value = || {
            operand
                .ok_or_else(|| Refused::usage(format!("{arg} needs a value"), "Run fchem --help."))
        };
        match arg {
            "--format" => {
                out.format = Some(match value()? {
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
            "--json" => out.format = Some(Format::Json),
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
                out.wall_s = Some(seconds);
            }
            "--out-receipt" => out.out_receipt = Some(PathBuf::from(value()?)),
            "--quiet" => {}
            "--help-json" => out.help_json = true,
            "--schema" => out.schema = true,
            "--" => out.rest.extend(args.by_ref().cloned()),
            _ => out.rest.push(arg.to_owned()),
        }
    }
    // `fchem help VERB` and `fchem --help VERB` ask for the same as `fchem VERB --help`.
    if out.rest.len() > 1 && asks_help(&out.rest[0]) {
        out.rest.remove(0);
        out.rest.push("--help".to_owned());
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
    let claimed = Arc::new(AtomicBool::new(false));
    let mine = Cell::new(false);
    let claim = || {
        if !mine.replace(true) && claimed.swap(true, Ordering::SeqCst) {
            // The limit has passed and `watch` is printing the refusal. It ends the program.
            loop {
                std::thread::park();
            }
        }
    };
    let reply = match (threads, args) {
        (Err(e), args) => refuse(
            &args.unwrap_or_default(),
            terminal,
            Instant::now(),
            Refused::resource(
                "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
                format!("the thread limit could not be set: {e}"),
                "Set RAYON_NUM_THREADS to a number from 1 to 8 and run again.",
            ),
        ),
        (Ok(_), Err(_)) => refuse(
            &[],
            terminal,
            Instant::now(),
            Refused::usage("an argument is not valid UTF-8", "Pass UTF-8 text."),
        ),
        (Ok(_), Ok(args)) => run_with_watch(
            &args,
            terminal,
            Instant::now(),
            &claimed,
            spawn_watch,
            |args, started| {
                let mut input = std::io::stdin().lock();
                run_since(&args, &mut input, terminal, started, &claim)
            },
        ),
    };
    claim();
    ExitCode::from(print(&reply))
}

/// Expand `--args`, start the wall-limit watch for a recognized executing verb, and only then run `work`.
fn run_with_watch<S, F>(
    args: &[String],
    terminal: bool,
    started: Instant,
    claimed: &Arc<AtomicBool>,
    spawn: S,
    work: F,
) -> Reply
where
    S: FnOnce(Box<dyn FnOnce() + Send>) -> std::io::Result<()>,
    F: FnOnce(Arc<[String]>, Instant) -> Reply,
{
    let args = match words::expand(args) {
        Ok(args) => Arc::<[String]>::from(args),
        Err(e) => return refuse(args, terminal, started, e),
    };
    let _running = match watch_with(&args, terminal, started, claimed, spawn) {
        Ok(running) => running,
        Err(reply) => return reply,
    };
    work(args, started)
}

/// Print a reply. Returns the exit code.
fn print(reply: &Reply) -> u8 {
    let mut stdout = std::io::stdout().lock();
    let printed = stdout
        .write_all(reply.stdout.as_bytes())
        .and_then(|()| stdout.flush());
    if printed.is_ok() { reply.exit } else { 1 }
}

struct WatchPlan {
    globals: Globals,
    verb: &'static Verb,
    wall_s: u64,
}

impl WatchPlan {
    fn verb_args(&self) -> &[String] {
        self.globals
            .rest
            .get(self.verb.path.len()..)
            .unwrap_or_default()
    }
}

/// A last `--help` or `-h` asks for the help of the verb, whatever stands before it, `--` included.
fn is_help_only(verb_args: &[String]) -> bool {
    matches!(verb_args, [.., last] if matches!(last.as_str(), "--help" | "-h"))
}

/// The recognized executing verb that `args` will run, if any.
///
/// Help, version, schema, `robot-docs`, malformed flags and unknown verbs return without reading inputs or running a
/// verb, so they need no wall-limit watch.
fn watch_plan(args: &[String]) -> Option<WatchPlan> {
    let globals = globals(args).ok()?;
    if globals.help_json
        || globals.schema
        || globals.rest.first().map(String::as_str) == Some("robot-docs")
    {
        return None;
    }
    let (verb, verb_args) = find(&globals.rest).ok()?;
    if is_help_only(verb_args) {
        return None;
    }
    let wall_s = globals.wall_s.unwrap_or(verb.wall_s());
    Some(WatchPlan {
        globals,
        verb,
        wall_s,
    })
}

fn spawn_watch(task: Box<dyn FnOnce() + Send>) -> std::io::Result<()> {
    std::thread::Builder::new().spawn(task)?;
    Ok(())
}

fn watch_refusal(
    args: &[String],
    plan: &WatchPlan,
    started: Instant,
    terminal: bool,
    refused: Refused,
) -> Reply {
    let (record, reply) = finish(
        args,
        plan.verb.path,
        plan.globals.seed,
        &digest(plan.verb.path, plan.verb_args(), &[], &[], None),
        None,
        &plan.verb.explicits,
        plan.verb.class,
        &[],
        plan.verb.shows,
        Err(refused),
        started,
        plan.wall_s,
        plan.globals.format(terminal),
    );
    deliver(
        plan.globals.out_receipt.as_deref(),
        args,
        terminal,
        started,
        &record,
        reply,
    )
}

/// A verb that is only a little late returns by itself. `bounded` then refuses it with the digest of its inputs.
const WATCH_GRACE: Duration = Duration::from_secs(1);

/// Remaining wait before the wall-limit watch fires, counting elapsed time since `started`.
fn watch_wait(wall: Duration, spent: Duration) -> Duration {
    wall.saturating_add(WATCH_GRACE).saturating_sub(spent)
}

/// End the program with a refusal when its verb is still running at the wall limit. The commands do not poll a clock.
///
/// Returns `Ok(None)` when `args` does not execute a verb, `Ok(Some(running))` while the watch is live (dropping
/// `running` ends it), and `Err(reply)` when the wall limit already elapsed during `--args` expansion or the watch
/// cannot start, so the caller refuses before reading stdin or running the verb. Whoever sets `claimed` first saves
/// and prints.
fn watch_with<S>(
    args: &Arc<[String]>,
    terminal: bool,
    started: Instant,
    claimed: &Arc<AtomicBool>,
    spawn: S,
) -> Result<Option<mpsc::Sender<()>>, Reply>
where
    S: FnOnce(Box<dyn FnOnce() + Send>) -> std::io::Result<()>,
{
    let Some(plan) = watch_plan(args).map(Arc::new) else {
        return Ok(None);
    };
    let wall = Duration::from_secs(plan.wall_s);
    if started.elapsed() >= wall {
        return Err(watch_refusal(
            args,
            &plan,
            started,
            terminal,
            too_late(wall),
        ));
    }
    let (running, stopped) = mpsc::channel();
    let (args_for_watch, plan_for_watch, claimed) =
        (Arc::clone(args), Arc::clone(&plan), Arc::clone(claimed));
    let task: Box<dyn FnOnce() + Send> = Box::new(move || {
        let wall = Duration::from_secs(plan_for_watch.wall_s);
        let waited = stopped.recv_timeout(watch_wait(wall, started.elapsed()));
        if waited != Err(RecvTimeoutError::Timeout) || claimed.swap(true, Ordering::SeqCst) {
            return;
        }
        let reply = watch_refusal(
            &args_for_watch,
            &plan_for_watch,
            started,
            terminal,
            too_late(wall),
        );
        sources::remove_copies();
        std::process::exit(print(&reply).into());
    });
    match spawn(task) {
        Ok(()) => Ok(Some(running)),
        Err(error) => Err(watch_refusal(
            args,
            &plan,
            started,
            terminal,
            watch_unavailable(&error),
        )),
    }
}

const WATCH_UNAVAILABLE: &str = "the wall-limit watch could not start";

fn watch_unavailable(error: &std::io::Error) -> Refused {
    Refused::resource(
        "FCHEM-WK-BUDGET",
        format!("{WATCH_UNAVAILABLE}: {error}"),
        "Free thread capacity and run the command again.",
    )
}

/// How the refusal of a run that reached its wall limit starts.
const TOO_LATE: &str = "the run took longer than its limit";

fn too_late(wall: Duration) -> Refused {
    Refused::resource(
        "FCHEM-WK-BUDGET",
        format!("{TOO_LATE} of {} s", wall.as_secs_f64()),
        "Raise --budget-wall-s, or give a smaller problem.",
    )
}

/// Save the record if a file was named, and return what to print.
fn deliver(
    path: Option<&Path>,
    args: &[String],
    terminal: bool,
    started: Instant,
    record: &str,
    reply: Reply,
) -> Reply {
    match path.map(|path| (path, save(path, record))) {
        Some((path, Err(e))) => refuse(
            args,
            terminal,
            started,
            Refused::usage(
                format!("the result was not saved to {}: {e}", path.display()),
                "Name a new file in a directory you can write to. Existing files are never replaced.",
            ),
        ),
        _ => reply,
    }
}

/// A refusal before any verb ran.
fn refuse(args: &[String], terminal: bool, started: Instant, refused: Refused) -> Reply {
    // Even after a malformed option, honour the last valid format before `--`.
    let mut words = words::for_refusal(args);
    let mut table = terminal;
    while let Some((arg, operand)) = next_global(&mut words) {
        match (arg, operand) {
            ("--", _) => break,
            ("--format", Some("table")) => table = true,
            ("--json", _) | ("--format", Some("json")) => table = false,
            _ => {}
        }
    }
    finish(
        args,
        &[],
        None,
        &digest(&["none"], args, &[], &[], None),
        None,
        &NO_VERB,
        ClaimClass::NoClaim,
        &[],
        &[],
        Err(refused),
        started,
        MAX_WALL_S,
        if table { Format::Table } else { Format::Json },
    )
    .1
}

/// Run one command line.
pub fn run(args: &[String], stdin: &mut dyn Read, terminal: bool) -> Reply {
    run_at(args, stdin, terminal, Instant::now())
}

fn run_at(args: &[String], stdin: &mut dyn Read, terminal: bool, started: Instant) -> Reply {
    match words::expand(args) {
        Ok(args) => run_since(&args, stdin, terminal, started, &|| {}),
        Err(e) => refuse(args, terminal, started, e),
    }
}

/// `claim` is called before the result is saved. It does not return if the refusal of the wall limit is already on its way.
fn run_since(
    args: &[String],
    stdin: &mut dyn Read,
    terminal: bool,
    started: Instant,
    claim: &dyn Fn(),
) -> Reply {
    let globals = match globals(args) {
        Ok(globals) => globals,
        Err(e) => return refuse(args, terminal, started, e),
    };
    let plain = |stdout: String| Reply { stdout, exit: 0 };
    let rest = &globals.rest;
    if globals.schema && rest.is_empty() {
        return plain(SCHEMA.to_owned());
    }
    let only_help = !rest.is_empty() && rest.iter().all(|arg| asks_help(arg));
    if globals.help_json || (only_help && globals.format == Some(Format::Json)) {
        return plain(help_json());
    }
    if only_help {
        return plain(help(VERBS));
    }
    if matches!(&rest[..], [first, others @ ..] if asks_version(first) && others.iter().all(|arg| asks_help(arg)))
    {
        return plain(version(globals.format == Some(Format::Json)));
    }
    if let [first, named @ ..] = &rest[..]
        && first == "robot-docs"
    {
        return match (named, find(named)) {
            ([], _) => plain(robot::PAGE.to_owned()),
            ([only], _) if asks_help(only) => plain(
                "fchem robot-docs [VERB]\n  The reference page of every command, or of one, in Markdown\n"
                    .to_owned(),
            ),
            (_, Ok((verb, []))) => plain(robot::section_of(verb)),
            (_, Ok((_, [extra, ..]))) => refuse(
                args,
                terminal,
                started,
                Refused::usage(
                    format!("robot-docs takes one verb, not also {extra:?}"),
                    "Run fchem robot-docs, or fchem robot-docs VERB.",
                ),
            ),
            (_, Err(group)) => refuse(args, terminal, started, not_a_verb(named, &group)),
        };
    }
    if let [first, words @ ..] = &rest[..]
        && first == "draft"
    {
        if words.last().is_some_and(|last| asks_help(last)) {
            return plain(draft::HELP.to_owned());
        }
        let text = if globals.out_receipt.is_some() {
            Err(Refused::usage(
                "a draft is text and no result, so --out-receipt cannot save it",
                "Leave --out-receipt out and write > FILE at the end.",
            ))
        } else {
            draft::text(words)
        };
        return text.map_or_else(|e| refuse(args, terminal, started, e), plain);
    }
    let (verb, verb_args) = match find(rest) {
        Ok(found) => found,
        Err(group) => {
            if let ([_, last], [_, ..]) = (&rest[..], &group[..])
                && asks_help(last)
            {
                return plain(help_for(&group));
            }
            return refuse(args, terminal, started, not_a_verb(rest, &group));
        }
    };
    if globals.schema {
        return plain(robot::schema(verb));
    }
    let format = globals.format(terminal);
    let (record, reply) = answer(
        args, &globals, verb, verb_args, stdin, format, started, false,
    );
    claim();
    deliver(
        globals.out_receipt.as_deref(),
        args,
        terminal,
        started,
        &record,
        reply,
    )
}

/// The record that the command line `rest` gives now, for a verb that already runs inside [`bounded`].
///
/// Standard input counts as empty.
fn answer_within(rest: &[String]) -> Result<String, Refused> {
    let started = Instant::now();
    let (verb, verb_args) = find(rest).map_err(|group| not_a_verb(rest, &group))?;
    let (globals, stdin) = (Globals::default(), &mut std::io::empty());
    let answered = answer(
        rest,
        &globals,
        verb,
        verb_args,
        stdin,
        Format::Json,
        started,
        true,
    );
    Ok(answered.0)
}

/// Run one verb and return its JSON record and what to print. A replay already runs within [`bounded`].
#[allow(clippy::too_many_arguments)]
fn answer(
    args: &[String],
    globals: &Globals,
    verb: &Verb,
    verb_args: &[String],
    stdin: &mut dyn Read,
    format: Format,
    started: Instant,
    replaying: bool,
) -> (String, Reply) {
    let wall_s = globals.wall_s.unwrap_or(verb.wall_s());
    // A last `--help` asks for the help of the verb, whatever stands before it, `--` included. No verb takes such a value.
    let help_only = is_help_only(verb_args);
    let [mut inputs, mut canonical] = [String::new(), String::new()];
    let outcome = if help_only {
        inputs = digest(verb.path, verb_args, &[], &[], None);
        Ok(verb_help(verb))
    } else {
        let wall = Duration::from_secs(wall_s);
        if !replaying && started.elapsed() >= wall {
            Err(too_late(wall))
        } else {
            Sources::read(verb, verb_args, stdin)
                .map_err(|refused| {
                    // Reading the inputs counts towards the wall limit even when reading fails.
                    if !replaying && started.elapsed() >= wall {
                        too_late(wall)
                    } else {
                        refused
                    }
                })
                .and_then(|mut sources| {
                    sources.replaying = replaying;
                    let files = sources.parts(verb_args);
                    let sorted = digest(
                        verb.path,
                        verb_args,
                        &files,
                        verb.stamp.unordered,
                        verb.set_from(),
                    );
                    inputs = digest(verb.path, verb_args, &files, &[], None);
                    canonical = sources.with_corpus(&sorted, &verb.stamp);
                    let work = || commands::answer(verb, verb_args, &sources);
                    let outcome = if replaying {
                        work()
                    } else {
                        bounded(wall, started.elapsed(), &inputs, work)
                    };
                    sources.as_given(outcome)
                })
        }
    };
    if inputs.is_empty() {
        // An input could not be read, so only the arguments identify the run.
        inputs = digest(verb.path, verb_args, &[], &[], None);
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
    finish(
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
        wall_s,
        format,
    )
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
    let near = near(first);
    let fix = if near.is_empty() {
        "Run fchem --help for the verbs.".to_owned()
    } else {
        format!("Did you mean {}?", names(&near))
    };
    Refused::usage(format!("`{first}` is not a verb"), fix)
}

/// The verbs that `typed` may mean: those that have it in their name, else those whose summary has it, else those with a
/// name that differs by a slip of the keyboard. With two slips in three letters, `sol` was offered for `gel`.
fn near(typed: &str) -> Vec<&'static Verb> {
    let typed = typed.to_lowercase();
    let typed = typed.as_str();
    let letters = typed.chars().count();
    let starts = |word: &str| word == typed || letters > 2 && word.starts_with(typed);
    let slipped = |word: &str| distance(word, typed) <= if letters > 3 { 2 } else { 1 };
    let named = |verb: &Verb, fits: &dyn Fn(&str) -> bool| {
        let mut words = verb.path.iter();
        words.any(|word| fits(word) || word.split('-').any(fits))
    };
    let described = |verb: &Verb| {
        let mut words = verb.summary.split(|c: char| !c.is_alphanumeric());
        words.any(|word| starts(&word.to_lowercase()))
    };
    let choose =
        |fits: &dyn Fn(&Verb) -> bool| VERBS.iter().filter(|v| fits(v)).collect::<Vec<_>>();
    [
        choose(&|verb| named(verb, &starts)),
        choose(&described),
        choose(&|verb| named(verb, &slipped)),
    ]
    .into_iter()
    .find(|found| !found.is_empty())
    .unwrap_or_default()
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

/// The positions of the arguments, with each `unordered` option and its values moved to the end and sorted. So is each
/// argument from position `set` on. A file sorts by its content, anything else by its text. Two command lines that differ
/// only in the order of those give the same sequence.
fn canonical_order(
    args: &[String],
    files: &[Part<'_>],
    unordered: &[(&str, usize)],
    set: Option<usize>,
) -> Vec<usize> {
    let (mut fixed, mut options) = (Vec::new(), Vec::new());
    let mut at = 0;
    while at < args.len() {
        let taken = unordered.iter().find(|(flag, _)| *flag == args[at]);
        let end = taken.map_or(at + 1, |(_, values)| (at + 1 + values).min(args.len()));
        // Count positional arguments only. A leading flag must not turn
        // the schedule of a tack panel into an unordered trace.
        if taken.is_some() || set.is_some_and(|set| fixed.len() >= set) {
            options.push(at..end);
        } else {
            fixed.push(at);
        }
        at = end;
    }
    let bytes = |at: usize| match files.iter().find(|(i, _)| *i == at) {
        Some((_, content)) => *content,
        None => args[at].as_bytes(),
    };
    options.sort_by(|a, b| a.clone().map(bytes).cmp(b.clone().map(bytes)));
    fixed
        .into_iter()
        .chain(options.into_iter().flatten())
        .collect()
}

/// BLAKE3 over the verb, its arguments and its files. A file counts by content, not by path. The order of `unordered`
/// options and of the files from position `set` on does not count.
fn digest(
    verb: &[&str],
    args: &[String],
    files: &[Part<'_>],
    unordered: &[(&str, usize)],
    set: Option<usize>,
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
    for at in canonical_order(args, files, unordered, set) {
        match files.iter().find(|(i, _)| *i == at) {
            Some((_, bytes)) => part(b'f', bytes),
            None => part(b'a', args[at].as_bytes()),
        }
    }
    format!("b3:{}", document_hash(&whole).to_hex())
}

/// Run `work` inside the runtime's bounded region (contract §1), as the run that `inputs` identifies.
///
/// The commands do not poll for cancellation, so the wall limit is checked here when they return. `watch` ends the
/// program if they do not. The time `spent` on reading the inputs counts towards the limit.
pub fn bounded(
    wall: Duration,
    spent: Duration,
    inputs: &str,
    work: impl FnOnce() -> Outcome,
) -> Outcome {
    let left = wall.saturating_sub(spent);
    if left.is_zero() {
        return Err(too_late(wall));
    }
    let limits = Limits {
        wall: left,
        ..RULE_1_1
    };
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
        return Err(too_late(wall));
    }
    outcome
        .into_result()
        .unwrap_or_else(|e| Err(Refused::internal(format!("the run ended early: {e:?}"))))
}

/// What `fchem --version` prints. A result says the same under `git_rev` and `toolchain`.
fn version(as_json: bool) -> String {
    let number = env!("CARGO_PKG_VERSION");
    let (commit, compiler) = (envelope::git_rev(), envelope::toolchain());
    if as_json {
        format!(
            "{{\"schema\":\"fchem.cli-version.v1\",\"version\":{},\"provenance\":{},\"git_rev\":{},\"toolchain\":{}}}\n",
            json::string(number),
            json::string(PROVENANCE),
            json::string(commit),
            json::string(compiler)
        )
    } else {
        format!("fchem {number} (staged build)\ncommit {commit}\ncompiler {compiler}\n")
    }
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
    out += "Try:\n  fchem formula balance C3H8 O2 --to CO2 H2O\n  fchem network --illustrative\n  fchem VERB --help\n  fchem robot-docs VERB\n  fchem draft migrate recipe RECIPE\n  fchem draft meso foam RECIPE\n";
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

/// `fchem VERB --help`: this verb, its arguments, then the wrapped command's own flags.
fn verb_help(verb: &Verb) -> String {
    format!(
        "{{\"schema\":\"fchem.cli-verb-help.v1\",{},\"arguments\":{},\"command_help\":{},\"illustrative_help\":{}}}",
        verb_json(verb),
        json::strings(options::explained(verb.path)),
        commands::help(verb.run).unwrap_or_else(|| "null".to_owned()),
        commands::illustrative_help(verb).unwrap_or_else(|| "null".to_owned())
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct PanicReader;

    impl Read for PanicReader {
        fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
            panic!("stdin must not be read when the watch fails to start");
        }
    }

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|&word| word.to_owned()).collect()
    }

    fn require_verb(rest: &[String]) -> (&'static Verb, &[String]) {
        find(rest).unwrap_or_else(|_| panic!("expected a registered verb for {rest:?}"))
    }

    fn fail_spawn(
        spawns: Arc<AtomicUsize>,
    ) -> impl FnOnce(Box<dyn FnOnce() + Send>) -> std::io::Result<()> {
        move |_task| {
            spawns.fetch_add(1, Ordering::SeqCst);
            Err(std::io::Error::new(
                std::io::ErrorKind::WouldBlock,
                "simulated thread limit",
            ))
        }
    }

    #[test]
    fn refusal_format_obeys_option_boundaries_and_precedence() {
        for (tail, terminal, json) in [
            ("-- --format table", false, true),
            ("-- --json", true, false),
            ("--format table -- --json", false, false),
            ("--format table --format json", false, true),
            ("--format json --format table", true, false),
            ("--json --format table", false, false),
            ("--format table --json", true, true),
            ("--seed bad --format table", false, false),
            ("--budget-wall-s --format table", false, true),
            ("--out-receipt --json", true, false),
            ("--out-receipt -- --format table", false, false),
        ] {
            let mut args = words(&["no-such-verb"]);
            args.extend(tail.split_whitespace().map(str::to_owned));
            let reply = run(&args, &mut PanicReader, terminal);
            assert_eq!(reply.exit, 1, "{tail}: {}", reply.stdout);
            if json {
                let env = Value::parse(reply.stdout.trim_end()).unwrap();
                assert_eq!(
                    env.get("claim_class").and_then(Value::as_str),
                    Some("Refused"),
                    "{tail}"
                );
            } else {
                assert!(
                    reply.stdout.starts_with("fchem\nRefused"),
                    "{tail}: {}",
                    reply.stdout
                );
            }
        }
    }

    #[test]
    fn args_file_names_are_opaque_even_when_expansion_fails() {
        // No actual path is opened while rendering an expansion error.
        for flags in [
            "--format json --out-receipt --args --format table",
            "--args --format table",
            "--format table --args -- --json",
        ] {
            let args: Vec<_> = flags.split_whitespace().map(str::to_owned).collect();
            let reply = refuse(
                &args,
                false,
                Instant::now(),
                Refused::usage("missing file", "check the path"),
            );
            assert!(
                Value::parse(reply.stdout.trim_end()).is_ok(),
                "{flags}: {}",
                reply.stdout
            );
        }
        // Expansion stopped at the literal `--`, which is also a receipt name.
        let parsed = globals(&words(&["--out-receipt", "--", "--args", "foo"])).unwrap();
        assert_eq!(parsed.rest, ["--args", "foo"]);
    }

    #[test]
    fn watch_spawn_failure_refuses_before_stdin_and_honors_receipt() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let receipt =
            std::env::temp_dir().join(format!("fchem-watch-{}-{stamp}.json", std::process::id()));
        let args = words(&[
            "formulate",
            "recipe",
            "-",
            "--budget-wall-s",
            "1",
            "--out-receipt",
            receipt.to_str().unwrap(),
        ]);
        let (spawns, ran_work, claimed) = (
            Arc::new(AtomicUsize::new(0)),
            Cell::new(false),
            Arc::new(AtomicBool::new(false)),
        );
        let reply = run_with_watch(
            &args,
            false,
            Instant::now(),
            &claimed,
            fail_spawn(Arc::clone(&spawns)),
            |expanded, started| {
                ran_work.set(true);
                run_since(&expanded, &mut PanicReader, false, started, &|| {})
            },
        );
        assert_eq!((spawns.load(Ordering::SeqCst), ran_work.get()), (1, false));
        assert_eq!(reply.exit, 3, "{}", reply.stdout);
        let env = Value::parse(reply.stdout.trim_end()).unwrap();
        assert_eq!(
            env.get("claim_class").and_then(Value::as_str),
            Some("Refused")
        );
        assert_eq!(env.get("admitted"), Some(&Value::Bool(false)));
        assert_eq!(
            env.at("budget_used.limit_wall_s"),
            Some(&Value::Number("1".to_owned()))
        );
        assert_eq!(
            env.at("refusal.code").and_then(Value::as_str),
            Some("FCHEM-WK-BUDGET")
        );
        assert!(
            env.at("refusal.what")
                .and_then(Value::as_str)
                .is_some_and(|w| w.contains("wall-limit watch could not start"))
        );
        let saved = String::from_utf8(sources::read_file(&receipt).unwrap()).unwrap();
        assert_eq!(saved, reply.stdout);

        // No input was read. Replay must not say stdin was consumed or a file changed.
        let replay = run(
            &words(&["replay", receipt.to_str().unwrap()]),
            &mut PanicReader,
            false,
        );
        let result = Value::parse(replay.stdout.trim_end()).unwrap();
        assert_eq!(replay.exit, 2, "{}", replay.stdout);
        assert_eq!(
            result.at("refusal.code").and_then(Value::as_str),
            Some("FCHEM-GYM-REPLAY-INCOMPLETE")
        );
        assert!(
            result
                .at("refusal.what")
                .and_then(Value::as_str)
                .unwrap()
                .contains("never started")
        );

        // Existing --out-receipt path is never overwritten on spawn failure.
        let again = run_with_watch(
            &args,
            false,
            Instant::now(),
            &claimed,
            fail_spawn(spawns),
            |expanded, started| run_since(&expanded, &mut PanicReader, false, started, &|| {}),
        );
        assert_eq!(again.exit, 1, "{}", again.stdout);
        assert_eq!(
            Value::parse(again.stdout.trim_end())
                .unwrap()
                .at("refusal.code")
                .and_then(Value::as_str),
            Some("FCHEM-IO-SCHEMA-INVALID")
        );
        assert_eq!(
            String::from_utf8(sources::read_file(&receipt).unwrap()).unwrap(),
            saved
        );
    }

    #[test]
    fn help_and_usage_bypass_watch_while_guarded_verb_runs() {
        let (spawns, claimed) = (
            Arc::new(AtomicUsize::new(0)),
            Arc::new(AtomicBool::new(false)),
        );
        for list in [
            &["--help"][..],
            &["--help-json", "formulate", "recipe", "-"][..],
            &["--version"][..],
            &["formulate", "recipe", "--schema"][..],
            &["formulate", "recipe", "-", "--help"][..],
            &["robot-docs", "formula", "parse"][..],
        ] {
            let reply = run_with_watch(
                &words(list),
                false,
                Instant::now(),
                &claimed,
                fail_spawn(Arc::clone(&spawns)),
                |expanded, started| run_since(&expanded, &mut PanicReader, false, started, &|| {}),
            );
            assert_eq!(reply.exit, 0, "{list:?}: {}", reply.stdout);
        }
        for (list, exit, code) in [
            (&[][..], 1, "FCHEM-IO-SCHEMA-INVALID"),
            (
                &["--format", "bogus", "formulate", "recipe", "-"][..],
                1,
                "FCHEM-IO-SCHEMA-INVALID",
            ),
            (
                &["formulate", "recipe", "-", "--budget-wall-s", "4000"][..],
                3,
                "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
            ),
        ] {
            let reply = run_with_watch(
                &words(list),
                false,
                Instant::now(),
                &claimed,
                fail_spawn(Arc::clone(&spawns)),
                |expanded, started| run_since(&expanded, &mut PanicReader, false, started, &|| {}),
            );
            assert_eq!(reply.exit, exit, "{list:?}: {}", reply.stdout);
            assert_eq!(
                Value::parse(reply.stdout.trim_end())
                    .unwrap()
                    .at("refusal.code")
                    .and_then(Value::as_str),
                Some(code)
            );
        }
        assert_eq!(spawns.load(Ordering::SeqCst), 0);

        let reply = run_with_watch(
            &words(&["formula", "parse", "H2O"]),
            false,
            Instant::now(),
            &claimed,
            spawn_watch,
            |expanded, started| {
                run_since(&expanded, &mut PanicReader, false, started, &|| {
                    assert!(!claimed.swap(true, Ordering::SeqCst))
                })
            },
        );
        assert_eq!(reply.exit, 0, "{}", reply.stdout);
        assert!(claimed.load(Ordering::SeqCst));
        assert_eq!(
            Value::parse(reply.stdout.trim_end())
                .unwrap()
                .at("payload.canonical")
                .and_then(Value::as_str),
            Some("H2O")
        );
    }

    #[test]
    fn failed_read_past_wall_limit_refuses_budget_unless_replaying() {
        struct SlowFail {
            delay: Duration,
        }

        impl Read for SlowFail {
            fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
                let wait = std::mem::take(&mut self.delay);
                if !wait.is_zero() {
                    std::thread::sleep(wait);
                }
                Err(std::io::Error::new(
                    std::io::ErrorKind::BrokenPipe,
                    "simulated read failure",
                ))
            }
        }

        let raw = words(&["formulate", "recipe", "-", "--budget-wall-s", "1"]);
        let parsed = globals(&raw).unwrap();
        let (verb, verb_args) = require_verb(&parsed.rest);
        let expected_digest = digest(verb.path, verb_args, &[], &[], None);

        let started = Instant::now();
        let (_, late) = answer(
            &raw,
            &parsed,
            verb,
            verb_args,
            &mut SlowFail {
                delay: Duration::from_millis(1100),
            },
            Format::Json,
            started,
            false,
        );
        assert_eq!(late.exit, 3, "{}", late.stdout);
        let late_env = Value::parse(late.stdout.trim_end()).unwrap();
        assert_eq!(
            late_env.at("refusal.code").and_then(Value::as_str),
            Some("FCHEM-WK-BUDGET")
        );
        assert!(
            late_env
                .at("refusal.what")
                .and_then(Value::as_str)
                .is_some_and(|w| w.starts_with(TOO_LATE)),
            "{}",
            late.stdout
        );
        assert_eq!(
            late_env.get("inputs_blake3").and_then(Value::as_str),
            Some(expected_digest.as_str())
        );

        // Replaying leaves wall-limit enforcement to the outer bounded region.
        let (_, replaying) = answer(
            &raw,
            &parsed,
            verb,
            verb_args,
            &mut SlowFail {
                delay: Duration::ZERO,
            },
            Format::Json,
            started,
            true,
        );
        assert_eq!(replaying.exit, 1, "{}", replaying.stdout);
        let replay_env = Value::parse(replaying.stdout.trim_end()).unwrap();
        assert_eq!(
            replay_env.at("refusal.code").and_then(Value::as_str),
            Some("FCHEM-IO-SCHEMA-INVALID")
        );
        assert!(
            replay_env
                .at("refusal.what")
                .and_then(Value::as_str)
                .is_some_and(|w| w.contains("simulated read failure")),
            "{}",
            replaying.stdout
        );
        assert_eq!(
            replay_env.get("inputs_blake3").and_then(Value::as_str),
            Some(expected_digest.as_str())
        );

        // Help-only never reads inputs and never trips the wall limit.
        let help_raw = words(&["formulate", "recipe", "-", "--help", "--budget-wall-s", "1"]);
        let help_parsed = globals(&help_raw).unwrap();
        let (help_verb, help_args) = require_verb(&help_parsed.rest);
        let (_, help) = answer(
            &help_raw,
            &help_parsed,
            help_verb,
            help_args,
            &mut PanicReader,
            Format::Json,
            started,
            false,
        );
        assert_eq!(help.exit, 0, "{}", help.stdout);
        let help_env = Value::parse(help.stdout.trim_end()).unwrap();
        assert_eq!(
            help_env.get("claim_class").and_then(Value::as_str),
            Some("NoClaim")
        );
    }

    #[test]
    fn args_expansion_elapsed_time_counts_on_cli_and_library_paths() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let temp = |name: &str| {
            std::env::temp_dir().join(format!("fchem-args-{name}-{}-{stamp}", std::process::id()))
        };
        let write_file = |name: &str, body: &str| -> String {
            let path = temp(name);
            std::fs::write(&path, body).unwrap();
            path.to_str().unwrap().to_owned()
        };
        let ago = |ms: u64| {
            Instant::now()
                .checked_sub(Duration::from_millis(ms))
                .expect("monotonic clock supports test offset")
        };
        let wall_ms = |env: &Value| -> u128 {
            let Some(Value::Number(text)) = env.at("budget_used.wall_ms") else {
                panic!("missing wall_ms: {}", env.to_json());
            };
            text.parse().unwrap()
        };

        assert_eq!(
            watch_wait(Duration::from_secs(1), Duration::from_millis(600)),
            Duration::from_millis(1400)
        );
        assert_eq!(
            watch_wait(Duration::from_secs(1), Duration::from_millis(2500)),
            Duration::ZERO
        );

        let claimed = Arc::new(AtomicBool::new(false));
        let spawns = Arc::new(AtomicUsize::new(0));
        let ran_work = Cell::new(false);
        let run_cli =
            |args: &[String], started: Instant, spawns: &Arc<AtomicUsize>, allow_watch: bool| {
                let spawns = Arc::clone(spawns);
                run_with_watch(
                    args,
                    false,
                    started,
                    &claimed,
                    move |task| {
                        spawns.fetch_add(1, Ordering::SeqCst);
                        if allow_watch {
                            drop(task);
                            Ok(())
                        } else {
                            Err(std::io::Error::new(
                                std::io::ErrorKind::WouldBlock,
                                "unexpected watch spawn",
                            ))
                        }
                    },
                    |expanded, started| {
                        ran_work.set(true);
                        run_since(&expanded, &mut PanicReader, false, started, &|| {})
                    },
                )
            };

        // 1. Over-limit expansion on CLI and library paths refuses exit 3 without watch or stdin.
        let recipe_args = write_file("recipe.args", "formulate recipe - --budget-wall-s 1\n");
        let recipe_cli = words(&["--args", &recipe_args]);
        let expected_digest = digest(&["formulate", "recipe"], &["-".to_owned()], &[], &[], None);
        let cli_late = run_cli(&recipe_cli, ago(1100), &spawns, false);
        assert_eq!((spawns.load(Ordering::SeqCst), ran_work.get()), (0, false));
        let lib_late = run_at(&recipe_cli, &mut PanicReader, false, ago(1100));
        for (label, reply) in [("cli-late", cli_late), ("lib-late", lib_late)] {
            assert_eq!(reply.exit, 3, "{label}: {}", reply.stdout);
            let env = Value::parse(reply.stdout.trim_end()).unwrap();
            assert_eq!(
                env.at("refusal.code").and_then(Value::as_str),
                Some("FCHEM-WK-BUDGET")
            );
            assert!(
                env.at("refusal.what")
                    .and_then(Value::as_str)
                    .is_some_and(|w| w.starts_with(TOO_LATE))
            );
            assert_eq!(
                env.get("inputs_blake3").and_then(Value::as_str),
                Some(expected_digest.as_str())
            );
            assert_eq!(env.get("passport"), Some(&Value::Null));
            assert!(wall_ms(&env) >= 1100, "{label}: {}", reply.stdout);
        }

        // 2. Honest control: under-limit expansion (500 ms < 2 s) executes and charges elapsed time.
        let parse_args = write_file("parse.args", "formula parse H2O --budget-wall-s 2\n");
        let parse_cli = words(&["--args", &parse_args]);
        let ok_spawns = Arc::new(AtomicUsize::new(0));
        for (label, reply) in [
            ("cli-ok", run_cli(&parse_cli, ago(500), &ok_spawns, true)),
            (
                "lib-ok",
                run_at(&parse_cli, &mut PanicReader, false, ago(500)),
            ),
        ] {
            assert_eq!(reply.exit, 0, "{label}: {}", reply.stdout);
            let env = Value::parse(reply.stdout.trim_end()).unwrap();
            assert_eq!(
                env.at("payload.canonical").and_then(Value::as_str),
                Some("H2O")
            );
            assert!(wall_ms(&env) >= 500, "{label}: {}", reply.stdout);
        }
        assert_eq!(ok_spawns.load(Ordering::SeqCst), 1);

        // 3. Help and usage errors are preserved even when started > wall ago.
        for (name, body, expected_exit, expected_what) in [
            (
                "verb-help.args",
                "formulate recipe - --help --budget-wall-s 1\n",
                0,
                None,
            ),
            ("top-help.args", "--help --budget-wall-s 1\n", 0, None),
            (
                "unknown.args",
                "no-such-verb --budget-wall-s 1\n",
                1,
                Some("is not a verb"),
            ),
            (
                "open.args",
                "formula parse ? --budget-wall-s 1\n",
                1,
                Some("open place"),
            ),
        ] {
            let file = write_file(name, body);
            let cli = words(&["--args", &file]);
            for reply in [
                run_cli(&cli, ago(1100), &spawns, false),
                run_at(&cli, &mut PanicReader, false, ago(1100)),
            ] {
                assert_eq!(reply.exit, expected_exit, "{name}: {}", reply.stdout);
                if let Some(part) = expected_what {
                    let env = Value::parse(reply.stdout.trim_end()).unwrap();
                    assert_eq!(
                        env.at("refusal.code").and_then(Value::as_str),
                        Some("FCHEM-IO-SCHEMA-INVALID")
                    );
                    assert!(
                        env.at("refusal.what")
                            .and_then(Value::as_str)
                            .is_some_and(|w| w.contains(part))
                    );
                    assert!(wall_ms(&env) >= 1100, "{name}: {}", reply.stdout);
                }
            }
        }
        assert_eq!(spawns.load(Ordering::SeqCst), 0);

        // 4. Replay and --out-receipt: outer expansion counts, timed-out receipt saves and replays
        // as incomplete, and inner replay stays governed by the outer limit.
        let good_receipt = temp("good.json").to_str().unwrap().to_owned();
        assert_eq!(
            run(
                &words(&["formula", "parse", "H2O", "--out-receipt", &good_receipt]),
                &mut PanicReader,
                false,
            )
            .exit,
            0
        );
        let replay_args = write_file(
            "replay.args",
            &format!("replay \"{good_receipt}\" --budget-wall-s 2\n"),
        );
        let replay_cli = words(&["--args", &replay_args]);
        let replay_spawns = Arc::new(AtomicUsize::new(0));
        for reply in [
            run_cli(&replay_cli, ago(500), &replay_spawns, true),
            run_at(&replay_cli, &mut PanicReader, false, ago(500)),
        ] {
            assert_eq!(reply.exit, 0, "{}", reply.stdout);
            let env = Value::parse(reply.stdout.trim_end()).unwrap();
            assert_eq!(env.at("payload.same"), Some(&Value::Bool(true)));
            assert!(wall_ms(&env) >= 500, "{}", reply.stdout);
        }
        assert_eq!(replay_spawns.load(Ordering::SeqCst), 1);
        for reply in [
            run_cli(&replay_cli, ago(2100), &spawns, false),
            run_at(&replay_cli, &mut PanicReader, false, ago(2100)),
        ] {
            assert_eq!(reply.exit, 3, "{}", reply.stdout);
            let env = Value::parse(reply.stdout.trim_end()).unwrap();
            assert_eq!(
                env.at("refusal.code").and_then(Value::as_str),
                Some("FCHEM-WK-BUDGET")
            );
            assert!(wall_ms(&env) >= 2100, "{}", reply.stdout);
        }

        let late_receipt = temp("late.json");
        let late_receipt_str = late_receipt.to_str().unwrap().to_owned();
        let saved_late = run_cli(
            &words(&["--args", &parse_args, "--out-receipt", &late_receipt_str]),
            ago(2100),
            &spawns,
            false,
        );
        assert_eq!(saved_late.exit, 3, "{}", saved_late.stdout);
        assert_eq!(
            String::from_utf8(sources::read_file(&late_receipt).unwrap()).unwrap(),
            saved_late.stdout
        );
        let replayed_late = run(
            &words(&["replay", &late_receipt_str]),
            &mut PanicReader,
            false,
        );
        assert_eq!(replayed_late.exit, 2, "{}", replayed_late.stdout);
        let replayed_env = Value::parse(replayed_late.stdout.trim_end()).unwrap();
        assert_eq!(
            replayed_env.at("refusal.code").and_then(Value::as_str),
            Some("FCHEM-GYM-REPLAY-INCOMPLETE")
        );
        assert!(
            replayed_env
                .at("refusal.what")
                .and_then(Value::as_str)
                .is_some_and(|w| w.contains("time limit"))
        );
        assert_eq!(spawns.load(Ordering::SeqCst), 0);

        let raw_parse = words(&["formula", "parse", "H2O", "--budget-wall-s", "1"]);
        let parsed = globals(&raw_parse).unwrap();
        let (verb, verb_args) = require_verb(&parsed.rest);
        let (_, inner) = answer(
            &raw_parse,
            &parsed,
            verb,
            verb_args,
            &mut PanicReader,
            Format::Json,
            ago(1100),
            true,
        );
        assert_eq!(inner.exit, 0, "{}", inner.stdout);
    }
}
