//! The one place that reads what a verb works on (FW-81.01).
//!
//! Each input is read once, before the verb runs. The digests in the result and the calculation use those bytes. So a
//! file that changes meanwhile cannot give the digest of one version with the result of another.
//!
//! A verb of this crate takes the text from here. The wrapped commands and the pack and journey readers open paths
//! themselves. They get a private copy that holds the captured inputs and nothing else, so an input that a verb does not
//! declare is missing there.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::io::{Error, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use fchem_elements::codec::document_hash;

use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::passport::{Stamp, Which};
use crate::verbs::{FileArg, Verb};

/// The most that one input may hold. Each command's own limit is lower.
const MAX_INPUT_BYTES: u64 = 16 << 20;
/// The most that all file arguments may hold together. Only a verb that takes any number of files can reach it.
pub(crate) const MAX_FILES_BYTES: u64 = 3 * MAX_INPUT_BYTES;
/// No folder of the repository that a verb reads is deeper than 6.
const MAX_DEPTH: usize = 16;
/// The most entries that a `--root` capture may inspect across its declared trees.
const MAX_ROOT_ENTRIES: usize = 4096;

/// The private copies that exist now.
static COPIES: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// What one run reads.
#[derive(Default)]
pub(crate) struct Sources {
    /// Recompute a saved command from its inputs without repeating its output file writes.
    pub(crate) replaying: bool,
    /// By path as given. `-` is standard input.
    files: BTreeMap<String, Vec<u8>>,
    /// The positions of the file arguments.
    at: Vec<usize>,
    /// Verb path of this capture, so `private` blocks uncaptured file positions during retries.
    verb_path: &'static [&'static str],
    /// `--root` as given.
    root: PathBuf,
    /// What the verb's stamp `reads` under the root, each folder before its entries.
    entries: Vec<Entry>,
    /// What the stamp's `surroundings` said when the inputs were read.
    surroundings: String,
    copy: OnceCell<Copy>,
}

struct Entry {
    /// The path below the root.
    path: PathBuf,
    /// The path that the stamp names, or the name in its folder.
    name: String,
    kind: Kind,
}

enum Kind {
    /// With the number of entries that count.
    Folder(usize),
    File(Vec<u8>),
    Absent,
    /// A baseline of the journey ledger that cannot be read. Only its own journey needs it.
    Unreadable(Refused),
}

/// A private folder. It goes when the run ends.
struct Copy(PathBuf);

impl Drop for Copy {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
        if let Ok(mut copies) = COPIES.lock() {
            copies.retain(|path| *path != self.0);
        }
    }
}

/// Remove the copies of a run that is still going, before the program ends without it.
pub(crate) fn remove_copies() {
    let copies = COPIES.lock().map(|mut copies| std::mem::take(&mut *copies));
    for path in copies.unwrap_or_default() {
        let _ = std::fs::remove_dir_all(path);
    }
}

/// For pack, catalog and journey, every option takes one value. A literal
/// `--root` in a property or profile must not select a folder to read.
fn corpus_root(args: &[String]) -> &Path {
    let mut words = args.iter().map(String::as_str);
    while let Some(word) = words.next() {
        if word == "--root" {
            return Path::new(words.next().unwrap_or("."));
        }
        if word.starts_with("--") {
            words.next();
        }
    }
    Path::new(".")
}

/// Fixed-arity option tables for the seven wrapped verbs that delimit `--bound-pu`, `--foam`,
/// or `--weighed-article` only at option boundaries.
const NET_COMMON: &[(&str, usize)] = &[
    ("--conversion", 4),
    ("--functionality", 3),
    ("--select-nominals", 0),
    ("--select-equivalents", 2),
    ("--residual-water", 2),
    ("--water-network", 1),
    ("--scission", 4),
    ("--scission-model", 1),
];

const NETWORK_EXTRA: &[(&str, usize)] = &[
    ("--gel-assay-range", 0),
    ("--point-conversion", 1),
    ("--dry-volume-m3", 4),
    ("--dry-mass-g", 4),
    ("--plateau-scope", 1),
    ("--temperature-k", 4),
    ("--frequency-hz", 2),
    ("--tg-k", 5),
    ("--plateau-margin-k", 1),
    ("--face-normal-stress", 9),
    ("--deformed-shear", 14),
    ("--equilibrium-young", 11),
    ("--entanglement-plateau-pa", 4),
    ("--entanglement-h", 4),
    ("--entanglement-reference", 6),
    ("--entanglement-linear-slot", 2),
    ("--entanglement-topology-source", 1),
];

const MIG_INV: &[(&str, usize)] = &[
    ("--diffusion-semantics", 3),
    ("--network-bin", 7),
    ("--water-bin", 5),
    ("--excluded-bin", 8),
    ("--immobile-remainder", 2),
    ("--evaporated", 2),
    ("--bin-support", 7),
    ("--bin-assumption", 3),
    ("--inventory-source", 1),
    ("--film-basis", 2),
];

const MIG_TRANS: &[(&str, usize)] = &[
    ("--model", 1),
    ("--point", 0),
    ("--area-m2", 1),
    ("--thickness-m", 1),
    ("--temperature-k", 1),
    ("--time-s", 1),
    ("--max-fourier-number", 1),
    ("--state", 1),
    ("--experiment-source", 1),
    ("--face", 1),
    ("--fixed-domain", 5),
];

const FOAM: &[(&str, usize)] = &[
    ("--whole-batch-at-foam", 2),
    ("--water-reaction", 1),
    ("--loss-model", 1),
    ("--retained-co2-fraction", 4),
    ("--joint-latent-segment", 8),
    ("--dsc-point-j-g-core", 1),
    ("--point", 2),
    ("--reaction-point", 6),
];

const FOAM_THERMAL: &[(&str, usize)] = &[
    ("--thermal-expect-formulation", 1),
    ("--article-point", 2),
    ("--specimen", 1),
    ("--counterface", 1),
    ("--foam-temperature-k", 4),
    ("--counterface-temperature-k", 4),
    ("--contact-time-s", 4),
    ("--observed-contact-window", 3),
    ("--observed-foam-temperature-domain", 2),
    ("--observed-counterface-temperature-domain", 2),
    ("--bulk-k", 4),
    ("--bulk-rho", 4),
    ("--bulk-cp", 4),
    ("--bulk-temperature-domain", 2),
    ("--counterface-k", 4),
    ("--counterface-rho", 4),
    ("--counterface-cp", 4),
    ("--counterface-temperature-domain", 2),
];

const FOAM_RECHARGE: &[(&str, usize)] = &[
    ("--population-binding", 5),
    ("--class", 7),
    ("--growth-linear", 7),
    ("--growth-instantaneous", 2),
    ("--stage-growth-linear", 8),
    ("--stage", 9),
    ("--hazard", 19),
    ("--thermal-reduction", 8),
    ("--feedback-ratio", 4),
    ("--relaxation-ratio", 4),
];

const FOAM_COUPLED: &[(&str, usize)] = &[
    ("--balance-point", 7),
    ("--feed-reading", 2),
    ("--population-binding", 5),
    ("--physical-point", 5),
    ("--segment-point", 4),
    ("--thermal-point", 3),
    ("--specific-sensible-capacity", 4),
    ("--sensible-capacity-assumption", 1),
    ("--crystallization-transfer", 1),
    ("--melting-share", 2),
    ("--bath-capacity-j-k", 4),
    ("--bath-initial-temperature-k", 4),
    ("--bath-temperature-domain", 2),
    ("--bath-assumption", 1),
    ("--contact-stage", 9),
    ("--initial-temperature-k", 4),
    ("--melting-onset-k", 4),
    ("--relaxation-ratio", 4),
    ("--temperature-domain", 2),
    ("--relaxation-limit", 1),
    ("--thermal-assumption", 1),
    ("--energy-allocation", 1),
    ("--initial-state", 1),
    ("--growth", 1),
    ("--controls", 6),
    ("--class", 7),
    ("--hazard", 15),
    ("--growth-clock", 10),
    ("--volume-rate", 5),
    ("--surface-rate", 5),
    ("--nucleant-rate", 5),
    ("--stage", 13),
];

#[derive(Clone, Copy)]
enum Section {
    Network,
    MigrateRecipe,
    MigrateHistory,
    Foam,
    FoamThermal,
    FoamRecharge,
    FoamCoupled,
}

fn advance(args: &[String], cursor: usize, count: usize) -> Option<usize> {
    cursor.checked_add(count).filter(|&next| next <= args.len())
}

fn fixed_arity(tables: &[&[(&str, usize)]], flag: &str) -> Option<usize> {
    for &table in tables {
        for &(name, arity) in table {
            if name == flag {
                return Some(arity);
            }
        }
    }
    None
}

fn step_functionality_mixture(args: &[String], after: usize) -> Option<usize> {
    let head = advance(args, after, 3)?;
    let count: usize = args[after + 1].parse().ok()?;
    if !(1..=65).contains(&count) {
        return None;
    }
    advance(args, head, count * 3)
}

fn step_dsc(args: &[String], after: usize) -> Option<usize> {
    let comp = advance(args, after, 11)?;
    let extra = match args.get(comp).map(String::as_str) {
        Some("molecule") => 2,
        Some("polymer") if args.get(comp + 1).is_some_and(|w| w == "id") => 3,
        Some("grade") => 6,
        _ => return None,
    };
    advance(args, comp, extra)
}

fn step_class_growth(args: &[String], after: usize) -> Option<usize> {
    let arity = match args.get(after + 1).map(String::as_str) {
        Some("instantaneous") => 3,
        Some("linear") => 8,
        _ => return None,
    };
    advance(args, after, arity)
}

fn step_empirical(args: &[String], after: usize) -> Option<usize> {
    let mut cursor = advance(args, after, 1)?;
    let mut rows = 0usize;
    while args.get(cursor).is_some_and(|w| w == "--count") {
        let count = args.get(cursor + 1)?;
        if !count.bytes().all(|b| b.is_ascii_digit()) || count.parse::<u32>().is_err() {
            return None;
        }
        if args.get(cursor + 2).map(String::as_str) != Some("--balance-point") {
            return None;
        }
        cursor = advance(args, cursor + 3, 7)?;
        while args.get(cursor).is_some_and(|w| w == "--feed-reading") {
            cursor = advance(args, cursor + 1, 2)?;
        }
        rows += 1;
    }
    (rows > 0).then_some(cursor)
}

fn step_section(section: Section, args: &[String], cursor: usize) -> Option<usize> {
    let flag = args[cursor].as_str();
    let after = cursor + 1;
    let tables: &[&[(&str, usize)]] = match section {
        Section::Network => &[NET_COMMON, NETWORK_EXTRA],
        Section::MigrateRecipe => &[NET_COMMON, MIG_INV, MIG_TRANS],
        Section::MigrateHistory => &[NET_COMMON, MIG_INV],
        Section::Foam => &[FOAM],
        Section::FoamThermal => &[FOAM_THERMAL],
        Section::FoamRecharge => &[FOAM_RECHARGE],
        Section::FoamCoupled => &[FOAM_COUPLED],
    };
    if let Some(arity) = fixed_arity(tables, flag) {
        return advance(args, after, arity);
    }
    match (section, flag) {
        (
            Section::Network | Section::MigrateRecipe | Section::MigrateHistory,
            "--functionality-mixture",
        ) => step_functionality_mixture(args, after),
        (Section::Foam, "--core-dsc") | (Section::FoamCoupled, "--crystallization-dsc") => {
            step_dsc(args, after)
        }
        (Section::FoamCoupled, "--class-growth") => step_class_growth(args, after),
        (Section::FoamCoupled, "--empirical") => step_empirical(args, after),
        _ => None,
    }
}

fn normalize_exponent(word: &str) -> String {
    crate::commands::in_full(word).unwrap_or_else(|| word.to_owned())
}

/// Slice `[--recipe, FILE, ...]` up to an option-boundary `--film` (when required) and expand
/// only its numeric option operands the same way `commands::answer` expands exponents, leaving
/// paths, slot names and source text untouched (even when identical to `--film` or an exponent).
fn normalized_recipe_binding(
    args: &[String],
    after_bound_pu: usize,
    need_film: bool,
) -> Option<Vec<String>> {
    if args.get(after_bound_pu).map(String::as_str) != Some("--recipe")
        || after_bound_pu + 1 >= args.len()
    {
        return None;
    }
    let mut normalized = vec![
        args[after_bound_pu].clone(),
        args[after_bound_pu + 1].clone(),
    ];
    let mut cursor = after_bound_pu + 2;
    while let Some(flag) = args.get(cursor) {
        if need_film && flag == "--film" {
            return (cursor + 1 < args.len()).then_some(normalized);
        }
        let after = cursor + 1;
        let (arity, numeric) = match flag.as_str() {
            "--batch-g" => (1, 1),
            "--expect-formulation" => (1, 0),
            "--exclude" => (2, 0),
            "--residual-water-g" => (4, 2),
            _ => return None,
        };
        if after + arity > args.len() {
            return None;
        }
        normalized.push(flag.clone());
        for i in 0..arity {
            let word = &args[after + i];
            if i < numeric {
                normalized.push(normalize_exponent(word));
            } else {
                normalized.push(word.clone());
            }
        }
        cursor = after + arity;
    }
    (!need_film).then_some(normalized)
}

fn recipe_tail(args: &[String], after_bound_pu: usize, need_film: bool) -> Vec<usize> {
    let Some(binding) = normalized_recipe_binding(args, after_bound_pu, need_film) else {
        return vec![];
    };
    if fchem_rung_network::cli::bound_pu::recipe_file::validate_options(&binding).is_err() {
        return vec![];
    }
    if need_film {
        // The normalized binding keeps the original token count. A literal
        // "--film" in a filename, source or rationale is not the boundary.
        let film_start = after_bound_pu + binding.len() + 1;
        if !crate::commands::valid_recipe_film(&args[film_start..]) {
            return vec![];
        }
    }
    vec![after_bound_pu + 1]
}

fn valid_checks(tail: &[String]) -> bool {
    match tail {
        [] => true,
        [one] => matches!(one.as_str(), "--check-command" | "--check-co2"),
        [a, b] => matches!(
            (a.as_str(), b.as_str()),
            ("--check-command", "--check-co2") | ("--check-co2", "--check-command")
        ),
        _ => false,
    }
}

fn weighed_tail(args: &[String], after_weighed: usize) -> Vec<usize> {
    if after_weighed + 2 <= args.len() && valid_checks(&args[after_weighed + 2..]) {
        vec![after_weighed, after_weighed + 1]
    } else {
        vec![]
    }
}

// Stop at the binding (or the first unknown/incomplete option). Consume
// whole fields so their values, even adjacent "--bound-pu" and "--recipe"
// strings, cannot become option names during capture or diagnostics.
fn wrapped_prefix(path: &[&str], args: &[String]) -> Option<(Section, usize)> {
    let mut section = match path {
        ["network"] => Section::Network,
        ["migrate", "recipe"] => Section::MigrateRecipe,
        ["migrate", "recipe-history"] => Section::MigrateHistory,
        ["meso", "foam"] => Section::Foam,
        ["meso", "foam-thermal"] => Section::FoamThermal,
        ["meso", "foam-recharge"] => Section::FoamRecharge,
        ["meso", "foam-coupled-recharge"] => Section::FoamCoupled,
        _ => return None,
    };
    let mut cursor = 0;
    while let Some(flag) = args.get(cursor) {
        if matches!(
            section,
            Section::FoamThermal | Section::FoamRecharge | Section::FoamCoupled
        ) && flag == "--foam"
        {
            section = Section::Foam;
            cursor += 1;
        } else if let Some(next) = step_section(section, args, cursor) {
            cursor = next;
        } else {
            break;
        }
    }
    Some((section, cursor))
}

pub(crate) fn parsed_prefix_len(path: &[&str], args: &[String]) -> usize {
    wrapped_prefix(path, args).map_or(0, |(_, cursor)| cursor)
}

fn walk_wrapped(path: &[&str], args: &[String]) -> Vec<usize> {
    let Some((section, cursor)) = wrapped_prefix(path, args) else {
        return vec![];
    };
    match (section, args.get(cursor).map(String::as_str)) {
        (
            Section::Network | Section::MigrateRecipe | Section::MigrateHistory | Section::Foam,
            Some("--bound-pu"),
        ) => recipe_tail(args, cursor + 1, matches!(section, Section::MigrateHistory)),
        (Section::FoamRecharge | Section::FoamCoupled, Some("--weighed-article")) => {
            weighed_tail(args, cursor + 1)
        }
        _ => vec![],
    }
}

/// File positions of `--replay-sample` / `--replay-point` in `formulate weighed`, resolved at
/// option boundaries so literal slot names or sources inside `--balance-point`, `--empirical`,
/// `--save-point`, or `--save-sample` stay data.
fn weighed_replay_positions(args: &[String]) -> Vec<usize> {
    let check = |word: &str| matches!(word, "--check-command" | "--check-co2");
    let at = match args {
        [recipe, record, a, b, ..]
            if !recipe.starts_with("--")
                && !record.starts_with("--")
                && check(a)
                && check(b)
                && a != b =>
        {
            4
        }
        [recipe, record, a, ..]
            if !recipe.starts_with("--") && !record.starts_with("--") && check(a) =>
        {
            3
        }
        [recipe, record, ..] if !recipe.starts_with("--") && !record.starts_with("--") => 2,
        [recipe, flag, path]
            if !recipe.starts_with("--")
                && matches!(flag.as_str(), "--replay-sample" | "--replay-point")
                && !path.starts_with("--") =>
        {
            return vec![2];
        }
        _ => return vec![],
    };
    let mut positions = Vec::new();
    let mut cursor = at;
    while let Some([flag, path, ..]) = args.get(cursor..)
        && matches!(flag.as_str(), "--replay-sample" | "--replay-point")
    {
        if !path.starts_with("--") {
            positions.push(cursor + 1);
        }
        cursor += 2;
    }
    if cursor == args.len() {
        positions
    } else {
        vec![]
    }
}

/// File arguments resolved by exact option-boundary grammar so `--`-prefixed filenames are captured
/// while literal values equal to option flags stay data.
fn flagged_file_positions(path: &[&str], args: &[String]) -> Vec<usize> {
    match path {
        ["formulate", "weighed"] => weighed_replay_positions(args),
        ["network", "gel-range"] | ["migrate", "ledger"] if matches!(args, [flag, _] if flag == "--input") =>
        {
            vec![1]
        }
        ["migrate", "film"] if matches!(args, [a, _, b, _] if a == "--ledger" && b == "--transport") =>
        {
            vec![1, 3]
        }
        _ => walk_wrapped(path, args),
    }
}

pub(crate) fn file_positions(verb: &Verb, args: &[String]) -> Vec<usize> {
    // These verbs parse their options before consulting any trace. Keep that
    // order here too, or an invalid request can wait for stdin until timeout.
    match (verb.path, args) {
        (["score"], _) if crate::score::input_paths(args).is_err() => return vec![],
        (["formulate", "recipe"], _) if crate::commands::recipe_size(args).is_err() => {
            return vec![];
        }
        (["formulate", "limits"], _) if crate::limits::request(args).is_err() => return vec![],
        (["formulate", "weighed"], _) if args.len() < 2 => return vec![],
        (["polymer", "mwd"], [path, flags @ ..])
            if path.starts_with("--") || crate::polymer::mwd_options(flags).is_err() =>
        {
            return vec![];
        }
        (["screen", "liquidus"], _) if crate::screen::fusion::liquidus::request(args).is_err() => {
            return vec![];
        }
        (["screen", "fusion"], _) if crate::screen::fusion::request(args).is_err() => {
            return vec![];
        }
        (["polymer", "uptake"], _) if crate::polymer::uptake::request(args).is_err() => {
            return vec![];
        }
        (["polymer", "solution"], [_, flags @ ..])
            if crate::polymer::solution::read(flags).is_err() =>
        {
            return vec![];
        }
        (["network", "formed"], _) if !crate::compare::formed::takes_input(args) => return vec![],
        (["meso", "touch"], _) if !crate::touch::takes_scan(args) => return vec![],
        (["decide", "touch", "joint"], _) if !crate::duty::takes_inputs(args) => return vec![],
        (["durability", "screen"], _) if crate::durability::screen_arguments(args).is_err() => {
            return vec![];
        }
        (["durability", "crossing"], _) if crate::crossing::input_path(args).is_none() => {
            return vec![];
        }
        (["durability", "retention"], _) if !crate::retention::takes_input(args) => return vec![],
        (["tack", "trace"], _) if !crate::tack::takes_inputs(args, false) => return vec![],
        (["tack", "panel"], _) if !crate::tack::takes_inputs(args, true) => return vec![],
        _ => {}
    }
    let mut at: Vec<usize> = verb
        .files
        .iter()
        .flat_map(|file| match *file {
            FileArg::At(i) => vec![i],
            FileArg::Receipt(i) => match args.get(i) {
                Some(arg) if arg.ends_with(".json") => vec![i],
                _ => vec![],
            },
            FileArg::After(
                "--recipe" | "--weighed-article" | "--input" | "--ledger" | "--transport"
                | "--replay-sample" | "--replay-point",
                _,
            ) => vec![],
            FileArg::After(flag, n) => args
                .iter()
                .enumerate()
                .filter(|(_, arg)| *arg == flag)
                .map(|(i, _)| i + n)
                .collect(),
            FileArg::From(i) => (i..args.len()).collect(),
        })
        .filter(|&i| i < args.len() && !args[i].starts_with("--"))
        .collect();
    at.extend(flagged_file_positions(verb.path, args));
    at.sort_unstable();
    at.dedup();
    at
}

/// Probe one byte beyond whichever bound is tighter. The per-input
/// diagnostic wins on a tie; the caller charges the aggregate budget.
fn read_some(reader: &mut dyn Read, remaining: u64) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader
        .take(remaining.min(MAX_INPUT_BYTES) + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_INPUT_BYTES {
        return Err(Error::new(
            ErrorKind::FileTooLarge,
            "it is larger than 16 MiB",
        ));
    }
    Ok(bytes)
}

fn ensure_regular(meta: &std::fs::Metadata) -> std::io::Result<()> {
    if !meta.is_file() {
        return Err(Error::other("it is not a regular file"));
    }
    Ok(())
}

fn read_opened_regular(file: &mut std::fs::File, remaining: u64) -> std::io::Result<Vec<u8>> {
    ensure_regular(&file.metadata()?)?;
    #[cfg(test)]
    tests::OPENED.set(tests::OPENED.get() + 1);
    read_some(file, remaining)
}

pub(crate) fn read_file(path: &Path) -> std::io::Result<Vec<u8>> {
    read_file_within(path, MAX_INPUT_BYTES)
}

fn read_file_within(path: &Path, remaining: u64) -> std::io::Result<Vec<u8>> {
    // Opening a pipe can wait for ever, so this looks first; checking the opened handle
    // refuses a non-regular file (such as a device) substituted between stat and open.
    ensure_regular(&std::fs::metadata(path)?)?;
    let mut file = std::fs::File::open(path)?;
    read_opened_regular(&mut file, remaining)
}

/// The refusal for an input that could not be read.
pub(crate) fn unread(what: &str, why: &Error, fix: &str) -> Refused {
    let why_not = format!("cannot read {what}: {why}");
    if why.kind() == ErrorKind::FileTooLarge {
        return Refused::resource("FCHEM-WK-BUDGET", why_not, "Use a smaller file.");
    }
    Refused::usage(why_not, fix)
}

fn as_text(bytes: &[u8]) -> std::io::Result<&str> {
    std::str::from_utf8(bytes)
        .map_err(|_| Error::new(ErrorKind::InvalidData, "stream did not contain valid UTF-8"))
}

#[derive(Clone, Copy)]
struct CaptureBudget {
    bytes: u64,
    max_bytes: u64,
    entries: usize,
    max_entries: usize,
}

impl CaptureBudget {
    const fn new(max_bytes: u64, max_entries: usize) -> Self {
        Self {
            bytes: 0,
            max_bytes,
            entries: 0,
            max_entries,
        }
    }

    const fn remaining(&self) -> u64 {
        self.max_bytes - self.bytes
    }

    fn charge_bytes(&mut self, bytes: usize) -> Result<(), Refused> {
        let total = u64::try_from(bytes)
            .ok()
            .and_then(|size| self.bytes.checked_add(size))
            .filter(|&total| total <= self.max_bytes)
            .ok_or_else(|| {
                Refused::resource(
                    "FCHEM-WK-BUDGET",
                    "the files are larger than 48 MiB together",
                    "Name fewer or smaller files.",
                )
            })?;
        self.bytes = total;
        Ok(())
    }

    fn charge_entry(&mut self) -> Result<(), Refused> {
        let total = self
            .entries
            .checked_add(1)
            .filter(|&total| total <= self.max_entries)
            .ok_or_else(|| {
                Refused::resource(
                    "FCHEM-WK-BUDGET",
                    format!("the root holds more than {MAX_ROOT_ENTRIES} entries together"),
                    "Use a smaller --root directory.",
                )
            })?;
        self.entries = total;
        Ok(())
    }
}

/// The position of an argument, and the bytes that stand for it in a digest.
pub(crate) type Part<'a> = (usize, &'a [u8]);

impl Sources {
    /// Diagnostic trials must leave exactly the captured file arguments alone.
    pub(crate) fn positions(&self) -> &[usize] {
        &self.at
    }

    /// Read everything that `verb` works on.
    pub(crate) fn read(
        verb: &Verb,
        args: &[String],
        stdin: &mut dyn Read,
    ) -> Result<Self, Refused> {
        Self::read_with_limits(verb, args, stdin, MAX_FILES_BYTES, MAX_ROOT_ENTRIES)
    }

    fn read_with_limits(
        verb: &Verb,
        args: &[String],
        stdin: &mut dyn Read,
        max_bytes: u64,
        max_entries: usize,
    ) -> Result<Self, Refused> {
        let mut sources = Self {
            at: file_positions(verb, args),
            verb_path: verb.path,
            ..Self::default()
        };
        validate_stdin(verb, args, &sources.at)?;
        let mut budget = CaptureBudget::new(max_bytes, max_entries);
        // A missing companion already decides the request. Capture named files before
        // waiting for a writer, keeping the original argument order for parts and replay.
        let mut pipe = None;
        for &at in &sources.at {
            let path = &args[at];
            if path == "-" {
                pipe = Some(at); // validate_stdin permits at most one.
            } else if let std::collections::btree_map::Entry::Vacant(slot) =
                sources.files.entry(path.clone())
            {
                let bytes = read_file_within(Path::new(path), budget.remaining())
                    .map_err(|why| unread(path, &why, "Check the path."))?;
                budget.charge_bytes(bytes.len())?;
                slot.insert(bytes);
            }
        }
        if let Some(at) = pipe {
            let bytes = piped(is_binary_stdin(verb, args, at), stdin, &mut budget)?;
            sources.files.insert(args[at].clone(), bytes);
        }
        if !verb.stamp.reads.is_empty() {
            sources.root = corpus_root(args).to_owned();
            for (name, which) in verb.stamp.reads {
                budget.charge_entry()?;
                sources.take(
                    PathBuf::from(name),
                    (*name).to_owned(),
                    *which,
                    0,
                    &mut budget,
                )?;
            }
        }
        if let Some(surroundings) = verb.stamp.surroundings {
            sources.surroundings = surroundings();
        }
        Ok(sources)
    }

    /// Read `path` below the root, and what it holds.
    ///
    /// Only a named input that is not there at all counts as absent, and the verb then says what is missing. Everything
    /// else that cannot be read is refused here. A verb that saw it as absent could take a freeze that it cannot read
    /// for no freeze.
    fn take(
        &mut self,
        path: PathBuf,
        name: String,
        which: Which,
        depth: usize,
        budget: &mut CaptureBudget,
    ) -> Result<(), Refused> {
        match self.take_entry(path.clone(), name.clone(), which, depth, budget) {
            Err(refused) if which == Which::Baselines && depth > 0 && refused.exit != 3 => {
                let kind = Kind::Unreadable(refused);
                self.entries.push(Entry { path, name, kind });
                Ok(())
            }
            other => other,
        }
    }

    /// Why the baseline at `path` below the root could not be read, if it is there and could not.
    pub(crate) fn unreadable(&self, path: &Path) -> Option<&Refused> {
        self.entries.iter().find_map(|entry| match &entry.kind {
            Kind::Unreadable(refused) if path.starts_with(&entry.path) => Some(refused),
            _ => None,
        })
    }

    /// Whether the captured entry at `path` below the root was absent.
    pub(crate) fn is_absent(&self, path: &Path) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.path == path && matches!(entry.kind, Kind::Absent))
    }

    /// Whether the captured entry at `path` below the root is a folder.
    pub(crate) fn is_dir(&self, path: &Path) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.path == path && matches!(entry.kind, Kind::Folder(_)))
    }

    /// Check that every existing ancestor of `path` below `self.root` is a readable folder, so a file or broken
    /// symlink at an ancestor such as `ledger` is refused instead of treated as absent.
    fn check_ancestors(&self, path: &Path, fix: &str) -> Result<(), Refused> {
        let mut ancestor = PathBuf::new();
        if let Some(parent) = path.parent() {
            for part in parent.components() {
                ancestor.push(part);
                let place = self.root.join(&ancestor);
                let unreadable = |why: &dyn std::fmt::Display| {
                    Refused::usage(format!("cannot read {}: {why}", place.display()), fix)
                };
                match std::fs::symlink_metadata(&place) {
                    Err(why) if why.kind() == ErrorKind::NotFound => return Ok(()),
                    Err(why) => return Err(unreadable(&why)),
                    Ok(meta) if meta.is_symlink() => {
                        let target = std::fs::metadata(&place).map_err(|why| unreadable(&why))?;
                        if !target.is_dir() {
                            return Err(unreadable(&"it is not a directory"));
                        }
                    }
                    Ok(meta) if !meta.is_dir() => {
                        return Err(unreadable(&"it is not a directory"));
                    }
                    Ok(_) => {}
                }
            }
        }
        Ok(())
    }

    fn take_entry(
        &mut self,
        path: PathBuf,
        name: String,
        which: Which,
        depth: usize,
        budget: &mut CaptureBudget,
    ) -> Result<(), Refused> {
        let place = self.root.join(&path);
        let fix = "Repair it, or pass --root with an intact copy of the repository.";
        let unreadable = |why: &dyn std::fmt::Display| {
            Refused::usage(format!("cannot read {}: {why}", place.display()), fix)
        };
        let meta = match std::fs::symlink_metadata(&place) {
            Err(why) if depth == 0 && why.kind() == ErrorKind::NotFound => {
                self.check_ancestors(&path, fix)?;
                self.entries.push(Entry {
                    path,
                    name,
                    kind: Kind::Absent,
                });
                return Ok(());
            }
            Err(why) if depth == 0 && why.kind() == ErrorKind::NotADirectory => {
                self.check_ancestors(&path, fix)?;
                return Err(unreadable(&why));
            }
            // The journey reader refuses links, and a copy would hide them from it.
            Ok(meta) if meta.is_symlink() && depth > 0 => {
                return Err(unreadable(&"it is a symbolic link"));
            }
            Ok(meta) if meta.is_symlink() => std::fs::metadata(&place),
            other => other,
        };
        let meta = meta.map_err(|why| unreadable(&why))?;
        let ledger_dir = (depth == 0
            && (which == Which::Baselines || path == Path::new("ledger/invalidations")))
            || (which == Which::Baselines && depth == 1);
        if !meta.is_dir() {
            if ledger_dir {
                return Err(unreadable(&"it is not a directory"));
            }
            let bytes = read_file_within(&place, budget.remaining())
                .map_err(|why| unread(&place.display().to_string(), &why, fix))?;
            budget.charge_bytes(bytes.len())?;
            self.entries.push(Entry {
                path,
                name,
                kind: Kind::File(bytes),
            });
            return Ok(());
        }
        if (which == Which::Baselines && depth >= 2)
            || (depth == 1
                && path.parent() == Some(Path::new("ledger/invalidations"))
                && name.ends_with(".event"))
        {
            return Err(unreadable(&"it is not a regular file"));
        }
        if depth == MAX_DEPTH {
            return Err(unreadable(&"it is too deep"));
        }
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&place).map_err(|why| unreadable(&why))? {
            budget.charge_entry()?;
            let entry = entry.map_err(|why| unreadable(&why))?;
            let name = entry.file_name().into_string();
            let name = name.map_err(|_| unreadable(&"it holds a name that is not UTF-8"))?;
            // Under `ledger/journeys`, every basename sits in a journey-folder slot so a file collision
            // becomes an unreadable placeholder for that journey only, without reading its bytes.
            // Inside a journey folder, only `baseline*` entries can name a baseline file.
            let take = if which == Which::Baselines {
                depth == 0 || name.starts_with("baseline")
            } else {
                // A link that leads nowhere may stand for a folder.
                let folder = entry.path().is_dir() || entry.path().is_symlink();
                which.takes(&name, folder)
            };
            if take {
                names.push(name);
            }
        }
        names.sort();
        self.entries.push(Entry {
            path: path.clone(),
            name,
            kind: Kind::Folder(names.len()),
        });
        for name in names {
            self.take(path.join(&name), name, which, depth + 1, budget)?;
        }
        Ok(())
    }

    /// The contents of the file arguments, by position.
    pub(crate) fn parts<'a>(&'a self, args: &[String]) -> Vec<Part<'a>> {
        self.at
            .iter()
            .filter_map(|&at| Some((at, self.files.get(&args[at])?.as_slice())))
            .collect()
    }

    /// A digest of `inputs`, of what the stamp `reads`, and of the verb's surroundings.
    pub(crate) fn with_corpus(&self, inputs: &str, stamp: &Stamp) -> String {
        if stamp.reads.is_empty() {
            return inputs.to_owned();
        }
        let mut whole = inputs.as_bytes().to_vec();
        let mut part = |kind: u8, bytes: &[u8]| {
            whole.push(kind);
            whole.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
            whole.extend_from_slice(bytes);
        };
        for entry in &self.entries {
            part(b'n', entry.name.as_bytes());
            match &entry.kind {
                Kind::Folder(entries) => part(b'd', &(*entries as u64).to_le_bytes()),
                Kind::File(bytes) => part(b'f', bytes),
                Kind::Absent => part(b'x', &[]),
                Kind::Unreadable(_) => part(b'u', &[]),
            }
        }
        whole.extend_from_slice(self.surroundings.as_bytes());
        format!("b3:{}", document_hash(&whole).to_hex())
    }

    /// What the stamp's `surroundings` said when the inputs were read.
    pub(crate) fn surroundings(&self) -> &str {
        &self.surroundings
    }

    /// The text of a file argument, or of standard input for `-`.
    pub(crate) fn text(&self, path: &str) -> std::io::Result<&str> {
        let bytes = self.files.get(path);
        as_text(bytes.ok_or_else(|| Error::other("it is not one of the files of this command"))?)
    }

    /// The text of a file that a captured input names together with its digest. `None` if the file has another digest.
    pub(crate) fn text_with_digest(path: &Path, blake3: &str) -> std::io::Result<Option<String>> {
        let bytes = read_file(path)?;
        if format!("b3:{}", document_hash(&bytes).to_hex()) != blake3 {
            return Ok(None);
        }
        as_text(&bytes).map(|text| Some(text.to_owned()))
    }

    /// `args` with each file, and `-` for standard input, replaced by its private copy.
    pub(crate) fn private(&self, args: &[String]) -> Result<Vec<String>, Refused> {
        // Diagnostic trials must parse the *earlier* options before reporting
        // which range is reversed. If a trial now reaches an uncaptured recipe,
        // pass an empty path: the binding parser rejects it before any open.
        let mut out = args.to_vec();
        for at in flagged_file_positions(self.verb_path, args) {
            if !self.at.contains(&at) {
                out[at].clear();
            }
        }
        for &at in &self.at {
            let place = self
                .files
                .keys()
                .position(|path| *path == args[at])
                .ok_or_else(|| {
                    Refused::usage(
                        "the revised command needs an input that was not captured",
                        "Correct the arguments and run the command again.",
                    )
                })?;
            out[at] = self.folder()?.join(file_name(place)).display().to_string();
        }
        Ok(out)
    }

    /// The private copy of the root. `given` is the root as the verb reads its arguments.
    pub(crate) fn private_root(&self, given: &Path) -> Result<PathBuf, Refused> {
        if given != self.root {
            return Err(Refused::usage(
                "--root stands where another option needs its value",
                "Give every option its value.",
            ));
        }
        Ok(self.folder()?.join(ROOT))
    }

    fn folder(&self) -> Result<&Path, Refused> {
        if let Some(copy) = self.copy.get() {
            return Ok(&copy.0);
        }
        let copy = self.write().map_err(|why| {
            Refused::usage(
                format!(
                    "cannot copy the inputs to {}: {why}",
                    std::env::temp_dir().display()
                ),
                "Set TMPDIR to a folder that you can write to, with a few megabytes free.",
            )
        })?;
        Ok(&self.copy.get_or_init(|| copy).0)
    }

    fn write(&self) -> std::io::Result<Copy> {
        let copy = Copy(new_folder()?);
        for (i, bytes) in self.files.values().enumerate() {
            std::fs::write(copy.0.join(file_name(i)), bytes)?;
        }
        let root = copy.0.join(ROOT);
        std::fs::create_dir(&root)?;
        for entry in &self.entries {
            let place = root.join(&entry.path);
            // A named input can lie some folders deep.
            if let Some(folder) = place.parent()
                && !matches!(entry.kind, Kind::Absent)
            {
                std::fs::create_dir_all(folder)?;
            }
            match &entry.kind {
                Kind::Folder(_) => std::fs::create_dir(place)?,
                Kind::File(bytes) => std::fs::write(place, bytes)?,
                // `unreadable` says so before anything looks for it in the copy.
                Kind::Absent | Kind::Unreadable(_) => {}
            }
        }
        Ok(copy)
    }

    /// `outcome` with the paths that the caller gave in place of those of the private copy.
    pub(crate) fn as_given(&self, outcome: Outcome) -> Outcome {
        let Some(Copy(folder)) = self.copy.get() else {
            return outcome;
        };
        let root = self.root.display().to_string();
        let mut names = vec![(folder.join(ROOT), root.trim_end_matches('/').to_owned())];
        for (i, path) in self.files.keys().enumerate() {
            names.push((folder.join(file_name(i)), path.clone()));
        }
        let plain = |text: String| {
            names.iter().fold(text, |text, (copy, given)| {
                text.replace(&*copy.to_string_lossy(), given)
            })
        };
        let quoted = |text: String| {
            names.iter().fold(text, |text, (copy, given)| {
                let copy = json::string(&copy.to_string_lossy());
                let given = json::string(given);
                text.replace(&copy[1..copy.len() - 1], &given[1..given.len() - 1])
            })
        };
        match outcome {
            Ok(payload) => Ok(quoted(payload)),
            Err(refused) => Err(Refused {
                what: plain(refused.what),
                fix: plain(refused.fix),
                payload: refused.payload.map(quoted),
                ..refused
            }),
        }
    }
}

const ROOT: &str = "root";

/// All names are equally long, so that none is the start of another.
fn file_name(i: usize) -> String {
    format!("input-{i:04}")
}

fn validate_stdin(verb: &Verb, args: &[String], positions: &[usize]) -> Result<(), Refused> {
    let count = positions.iter().filter(|&&at| args[at] == "-").count();
    if count > 0 && !verb.stdin {
        return Err(Refused::usage(
            format!(
                "`fchem {}` does not read standard input",
                verb.path.join(" ")
            ),
            "Save the input to a file and pass its path, so the result can record what it read.",
        ));
    }
    if count > 1 {
        return Err(Refused::usage(
            "only one input can be standard input",
            "Pass the other as a file.",
        ));
    }
    Ok(())
}

/// Binary weighing replays carry raw digests and integers, not UTF-8 text.
fn is_binary_stdin(verb: &Verb, args: &[String], at: usize) -> bool {
    verb.path == ["formulate", "weighed"]
        && at >= 3
        && matches!(
            args.get(at - 1).map(String::as_str),
            Some("--replay-sample" | "--replay-point")
        )
}

fn piped(
    binary: bool,
    stdin: &mut dyn Read,
    budget: &mut CaptureBudget,
) -> Result<Vec<u8>, Refused> {
    // One excess byte decides the refusal even if the writer leaves the pipe open.
    let bytes = read_some(stdin, budget.remaining())
        .map_err(|why| unread("standard input", &why, "Pipe a file in."))?;
    budget.charge_bytes(bytes.len())?;
    if !binary && as_text(&bytes).is_err() {
        return Err(Refused::usage(
            "standard input is not valid UTF-8",
            "Pipe in a UTF-8 file.",
        ));
    }
    Ok(bytes)
}

/// A new folder that only this user can open.
fn new_folder() -> std::io::Result<PathBuf> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    let mut tries = 0;
    loop {
        let next = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("fchem-{}-{next}", std::process::id()));
        // It fails if anything has this name, a link included.
        match builder.create(&path) {
            Ok(()) => {
                if let Ok(mut copies) = COPIES.lock() {
                    copies.push(path.clone());
                }
                return Ok(path);
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists && tries < 100 => tries += 1,
            Err(e) => return Err(e),
        }
    }
}

#[cfg(test)]
mod tests;
