//! The ledger inputs of a journey run and the outcome ratchet applied before its receipt is written (BD-068.01; plan
//! §37.0, §37.2 INV-WEDGE-03, §47.3).
//!
//! `xtask journey run` (std-only, no `fchem-*` dependency) reads the run's ledger and hands it to the `journeys` target
//! in the environment, beside the bundle:
//!
//! | Variable | Meaning |
//! |---|---|
//! | `FCHEM_JOURNEY_EVENTS` | every `*.event` file of `<out-root>/ledger/invalidations/`, as `<hex name>:<hex bytes>` joined by `,` (empty: none) |
//! | `FCHEM_JOURNEY_BASELINE` | hex of the journey's previous clean receipt for this profile (empty: none) |
//!
//! [`inputs_from_env`] writes the event files, bytes and names unchanged, into a fresh scratch directory and loads it
//! with [`EventRegister::load_dir`], so a record the register rejects (free text, unattributed, misnamed, non-canonical)
//! is reported and derives nothing, exactly as a register directory read in place. [`execute`] derives the
//! invalidations the registered events yield against the baseline's stage records ([`ratchet::derive`]), hands the
//! register and those invalidations to the runner (`RunConfig::events`, `RunConfig::invalidations`) and applies
//! [`ratchet::apply`] against the baseline before any log line is built ([`entry::execute_with`]), so the receipt and
//! its lines carry the ratchet's contexts, derived invalidations, regressions and integrity. [`print`] prints the
//! lines and the receipt as [`entry::print`] does, then one `fchem-journey-ratchet <JSON>` line (not a §56.0 line)
//! summarising what the ratchet loaded, rejected and found.
//!
//! The baseline is the journey's last receipt for this profile that was not red, had integrity `pass` and carried no
//! invalidation ([U] default, BD-068.01: the last clean run). A receipt with derived invalidations never becomes the
//! baseline, so a target the clean run produced stays derivable on later runs. The final check also covers targets
//! newly emitted by this run, even if no event matched the baseline before execution. xtask keeps the baseline
//! (`ledger/journeys/<id>/baseline[.<profile>].json`).
//!
//! Green does NOT prove an event's attribution (a recorded attribution, never an authenticated signature;
//! OPEN-OWN-100), that the baseline xtask sent is the one an auditor would pick, or anything about a formulation.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;

use super::entry::{self, Executed, Request};
use super::invalidation::{EventRegister, EventRejection};
use super::ratchet::{self, ContextBasis, RatchetReport};
use super::receipt::JourneyReceipt;
use super::runner::Library;
use super::spec::JourneySpec;
use crate::harness::log::{b3, json_str};

/// The events variable.
pub const EVENTS_VAR: &str = "FCHEM_JOURNEY_EVENTS";
/// The baseline variable.
pub const BASELINE_VAR: &str = "FCHEM_JOURNEY_BASELINE";
/// The ratchet summary line's prefix.
pub const RATCHET_PREFIX: &str = "fchem-journey-ratchet ";

/// What the ledger handed the run.
#[derive(Debug, Clone, Default)]
pub struct LedgerInputs {
    /// The registered events.
    pub register: EventRegister,
    /// The files the register rejected, with why.
    pub rejected: Vec<(String, EventRejection)>,
    /// The previous clean receipt of this journey and profile.
    pub baseline: Option<JourneyReceipt>,
}

/// Decode lower-case hex.
///
/// # Errors
/// An odd length or a character outside `0-9a-f`.
pub fn unhex(text: &str) -> Result<Vec<u8>, String> {
    let text = text.trim();
    if !text.len().is_multiple_of(2) {
        return Err("odd hex length".into());
    }
    let digit = |b: u8| match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    };
    text.as_bytes()
        .chunks(2)
        .map(|p| match (digit(p[0]), digit(p[1])) {
            (Some(h), Some(l)) => Ok(h << 4 | l),
            _ => Err("non lower-case hex".to_owned()),
        })
        .collect()
}

// Check both the wire form and callers that already have a file list. A
// register replayed on a case-insensitive volume must see the same inputs.
fn check_event_names(files: &[(String, Vec<u8>)]) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for (name, _) in files {
        if !name.ends_with(".event")
            || name.contains(['/', '\\', '\0', ':'])
            || name.starts_with('.')
        {
            return Err(format!(
                "{EVENTS_VAR}: {name:?} is not a plain `*.event` file name"
            ));
        }
        if !seen.insert(name.to_lowercase()) {
            return Err(format!("{EVENTS_VAR}: repeated event file {name:?}"));
        }
    }
    Ok(())
}

/// The event files of `text` (`<hex name>:<hex bytes>` joined by `,`), in order.
///
/// # Errors
/// A malformed entry, a non-plain `*.event` file name, or colliding names.
pub fn decode_events(text: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut out = Vec::new();
    for entry in text.split(',').map(str::trim).filter(|e| !e.is_empty()) {
        let (name, bytes) = entry
            .split_once(':')
            .ok_or_else(|| format!("{EVENTS_VAR}: entry without `:`"))?;
        let name = String::from_utf8(unhex(name)?)
            .map_err(|_| format!("{EVENTS_VAR}: a name is not UTF-8"))?;
        out.push((name, unhex(bytes)?));
    }
    check_event_names(&out)?;
    Ok(out)
}

/// Load `files` through [`EventRegister::load_dir`] from a fresh scratch directory under `scratch`.
///
/// # Errors
/// The names collide, are not plain event names, or scratch I/O fails.
pub fn load_events(
    files: &[(String, Vec<u8>)],
    scratch: &Path,
) -> Result<(EventRegister, Vec<(String, EventRejection)>), String> {
    check_event_names(files)?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = scratch.join(format!(
        "fchem-journey-events-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(scratch).map_err(|e| format!("create {}: {e}", scratch.display()))?;
    std::fs::create_dir(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
    for (name, bytes) in files {
        std::fs::File::create_new(dir.join(name))
            .and_then(|mut f| f.write_all(bytes))
            .map_err(|e| format!("write event file {name}: {e}"))?;
    }
    let loaded = EventRegister::load_dir(&dir).map_err(|e| format!("load the event register: {e}"));
    // The scratch copy is this function's own; the ledger it came from is untouched.
    let _ = std::fs::remove_dir_all(&dir);
    loaded
}

/// The ledger inputs from `events` and `baseline` (the two variables' values; `None` or blank means none).
///
/// # Errors
/// A malformed variable, an unreadable scratch directory, or a baseline that is not a receipt.
pub fn inputs_from(
    events: Option<&str>,
    baseline: Option<&str>,
    scratch: &Path,
) -> Result<LedgerInputs, String> {
    let files = decode_events(events.unwrap_or(""))?;
    let (register, rejected) = load_events(&files, scratch)?;
    let baseline = match baseline.map(str::trim).filter(|b| !b.is_empty()) {
        None => None,
        Some(hex) => {
            let text =
                String::from_utf8(unhex(hex)?).map_err(|_| format!("{BASELINE_VAR}: not UTF-8"))?;
            Some(
                JourneyReceipt::parse(&text)
                    .map_err(|e| format!("{BASELINE_VAR}: not a journey receipt: {e}"))?,
            )
        }
    };
    Ok(LedgerInputs {
        register,
        rejected,
        baseline,
    })
}

/// The ledger inputs `xtask journey run` put in the environment (scratch: the system temporary directory).
///
/// # Errors
/// See [`inputs_from`].
pub fn inputs_from_env() -> Result<LedgerInputs, String> {
    let events = std::env::var(EVENTS_VAR).ok();
    let baseline = std::env::var(BASELINE_VAR).ok();
    inputs_from(
        events.as_deref(),
        baseline.as_deref(),
        &std::env::temp_dir(),
    )
}

/// Each stage owner's `CONTRACT.md` digest in the workspace the target was built in (a crate without one is left out
/// and digests as `unrecorded`).
#[must_use]
pub fn contracts(spec: &JourneySpec) -> BTreeMap<String, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    spec.stages
        .iter()
        .filter_map(|s| {
            let bytes = std::fs::read(root.join(&s.owner_crate).join("CONTRACT.md")).ok()?;
            Some((s.owner_crate.clone(), b3(&bytes)))
        })
        .collect()
}

/// A run with the ratchet applied.
#[derive(Debug, Clone)]
pub struct Ratcheted {
    /// The receipt and lines.
    pub executed: Executed,
    /// What the ratchet found.
    pub report: RatchetReport,
    /// Events the register holds.
    pub events: Vec<String>,
    /// Files the register rejected, with why.
    pub rejected: Vec<(String, String)>,
    /// The baseline's `spec_hash` and `git_rev`, when one was given.
    pub baseline: Option<(String, String)>,
}

/// Run `request` under `inputs` with the ratchet applied before the lines are built (see the module docs).
///
/// # Errors
/// The journey does not run ([`entry::execute`]), or the baseline names another journey or profile.
pub fn execute(
    request: &Request,
    library: &Library,
    inputs: &LedgerInputs,
) -> Result<Ratcheted, String> {
    let spec = JourneySpec::from_bundle(&request.bundle).map_err(|e| e.to_string())?;
    if let Some(b) = &inputs.baseline
        && (b.journey != spec.id || b.profile != request.config.profile)
    {
        return Err(format!(
            "the baseline receipt is journey `{}` profile {:?}; this run is `{}` profile {:?}",
            b.journey, b.profile, spec.id, request.config.profile
        ));
    }
    let source = inputs
        .baseline
        .as_ref()
        .map_or(&[][..], |b| b.stages.as_slice());
    let derived = ratchet::derive(&spec.stages, &request.bundle, source, &inputs.register);
    let mut req = request.clone();
    req.config.events = inputs.register.clone();
    req.config.invalidations = ratchet::invalidations(&spec.stages, &derived);
    let basis = ContextBasis::with_contracts(contracts(&spec));
    let mut report = RatchetReport::default();
    let executed = entry::execute_with(&req, library, |receipt| {
        report = ratchet::apply(
            &spec.stages,
            &req.bundle,
            inputs.baseline.as_ref(),
            receipt,
            &inputs.register,
            &basis,
        );
    })?;
    Ok(Ratcheted {
        executed,
        report,
        events: inputs
            .register
            .events()
            .map(|(id, _)| id.to_owned())
            .collect(),
        rejected: inputs
            .rejected
            .iter()
            .map(|(f, why)| (f.clone(), why.to_string()))
            .collect(),
        baseline: inputs
            .baseline
            .as_ref()
            .map(|b| (b.spec_hash.clone(), b.git_rev.clone())),
    })
}

fn strs<'a>(items: impl IntoIterator<Item = &'a String>) -> String {
    format!(
        "[{}]",
        items
            .into_iter()
            .map(|s| json_str(s))
            .collect::<Vec<_>>()
            .join(",")
    )
}

/// The ratchet summary as one JSON object.
#[must_use]
pub fn summary_json(r: &Ratcheted) -> String {
    let rep = &r.report;
    let rejected: Vec<String> = r
        .rejected
        .iter()
        .map(|(f, why)| format!("{{\"file\":{},\"why\":{}}}", json_str(f), json_str(why)))
        .collect();
    let derived: Vec<String> = rep
        .derived
        .iter()
        .map(|d| {
            format!(
                "{{\"event\":{},\"derives\":{},\"roots\":{},\"closure\":{}}}",
                json_str(&d.event),
                json_str(&d.derivation.to_string()),
                strs(&d.roots),
                strs(&d.closure)
            )
        })
        .collect();
    let coverage = |c: &super::receipt::EvaluationCoverage| {
        format!(
            "{{\"scheduled\":{},\"evaluated\":{}}}",
            c.scheduled, c.evaluated
        )
    };
    format!(
        "{{\"events\":{},\"rejected\":[{}],\"baseline\":{},\"derived\":[{}],\"dropped\":{},\"regressions\":{},\
         \"integrity\":{},\"withdrawn\":{},\"lost\":{},\"coverage_before\":{},\"coverage_after\":{}}}",
        strs(&r.events),
        rejected.join(","),
        r.baseline.as_ref().map_or_else(
            || "null".to_owned(),
            |(h, g)| format!(
                "{{\"spec_hash\":{},\"git_rev\":{}}}",
                json_str(h),
                json_str(g)
            )
        ),
        derived.join(","),
        strs(&rep.rejected),
        strs(&rep.regressions),
        strs(&rep.integrity),
        strs(&rep.withdrawn),
        strs(&rep.lost),
        rep.coverage_before
            .as_ref()
            .map_or_else(|| "null".to_owned(), coverage),
        coverage(&rep.coverage_after)
    )
}

/// Print the lines, the log digest and the receipt line ([`entry::print`]), then the ratchet line.
///
/// # Errors
/// A line that does not render.
pub fn print(r: &Ratcheted) -> Result<(), String> {
    entry::print(&r.executed)?;
    println!("{RATCHET_PREFIX}{}", summary_json(r));
    Ok(())
}
