//! The `journeys` target's entry (BD-064.06): read the request `xtask journey run` put in the environment, run the
//! journey, and print the §56.0 JSON lines and the receipt on stdout for `xtask` to collect.
//!
//! Environment (all optional except the bundle):
//!
//! | Variable | Meaning |
//! |---|---|
//! | `FCHEM_JOURNEY_BUNDLE` | hex of the journey directory's canonical encoding ([`super::bundle`]) |
//! | `FCHEM_JOURNEY_ID` | the requested id; a different `journey.toml` id fails integrity |
//! | `FCHEM_JOURNEY_PHASE` | `M0`…`M6` (default `M0`) |
//! | `FCHEM_JOURNEY_HOST` | host class override (default: `macos-dev` on macOS, else `unqualified:<os>`) |
//! | `FCHEM_JOURNEY_CLAIMS_ROWS` | comma- or newline-separated `fchem-claims.json` row keys (`family/image/qoi`) |
//! | `FCHEM_JOURNEY_LINKED` | comma-separated normal `fchem-*` dependencies of the target |
//! | `FCHEM_JOURNEY_MAX_ATTEMPTS` | attempts per stage (default 2) |
//! | `FCHEM_JOURNEY_TOOLCHAIN` | toolchain id (default `unrecorded`) |
//! | `FCHEM_JOURNEY_PROFILE` | the profile to run; required when `journey.toml` declares `profiles`, refused otherwise |
//! | `FCHEM_JOURNEY_BEAD` | `BD-<n>` or `BD-<n>.<m>`, named by every log line of the run (default: the harness's own) |
//! | `FCHEM_GIT_REV` | candidate revision (default `unrecorded`) |
//!
//! The sealed corpus partition a stage resolves corpus cards under is always the workspace's `data/chemdb`
//! ([`workspace_corpus`]).
//!
//! The host class is the machine the target runs on (an rch worker when offloaded), never the machine that asked; no
//! host name is recorded, only `macos-dev` or `unqualified:<os>`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

use fchem_packs::rights::Date;

use super::bundle::Bundle;
use super::receipt::JourneyReceipt;
use super::runner::{self, HostClass, Library, RightsLedger, RunConfig, StageTiming};
use super::spec::JourneySpec;
use super::{IntegrityStatus, Phase};
use crate::harness::log::{LogLine, b3, emit, git_rev};

/// The line prefix carrying the receipt: `fchem-journey-receipt <relative path> <canonical JSON>`.
pub const RECEIPT_PREFIX: &str = "fchem-journey-receipt ";

/// A request read from the environment.
#[derive(Debug, Clone)]
pub struct Request {
    /// The journey files.
    pub bundle: Bundle,
    /// The requested id, if given.
    pub id: Option<String>,
    /// Run settings.
    pub config: RunConfig,
    /// The bead every log line of the run names (`FCHEM_JOURNEY_BEAD`); `None` keeps the harness's own bead per line
    /// (`BD-064.0x`).
    pub bead: Option<String>,
}

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

/// The host class this process runs on.
#[must_use]
pub fn local_host() -> HostClass {
    match var("FCHEM_JOURNEY_HOST") {
        Some(name) => HostClass::parse(&name),
        None if cfg!(target_os = "macos") => HostClass::MacosDev,
        None => HostClass::Unqualified(std::env::consts::OS.to_owned()),
    }
}

/// Read the request; `Ok(None)` when no bundle was given.
pub fn request_from_env() -> Result<Option<Request>, String> {
    let Some(hex) = var("FCHEM_JOURNEY_BUNDLE") else {
        return Ok(None);
    };
    let bundle = Bundle::from_hex(&hex).map_err(|e| e.to_string())?;
    let phase = match var("FCHEM_JOURNEY_PHASE") {
        Some(p) => Phase::parse(&p).ok_or_else(|| format!("FCHEM_JOURNEY_PHASE `{p}`"))?,
        None => Phase::M0,
    };
    let max_attempts = match var("FCHEM_JOURNEY_MAX_ATTEMPTS") {
        Some(n) => n
            .parse::<u32>()
            .ok()
            .filter(|n| (1..=10).contains(n))
            .ok_or_else(|| format!("FCHEM_JOURNEY_MAX_ATTEMPTS `{n}` is not 1..=10"))?,
        None => 2,
    };
    let claims_rows: BTreeSet<String> = var("FCHEM_JOURNEY_CLAIMS_ROWS")
        .unwrap_or_default()
        .split(['\n', ','])
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect();
    let crates_linked: BTreeSet<String> = var("FCHEM_JOURNEY_LINKED")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect();
    Ok(Some(Request {
        bundle,
        id: var("FCHEM_JOURNEY_ID"),
        config: RunConfig {
            phase,
            host: local_host(),
            max_attempts,
            claims_rows,
            invalidations: Vec::new(),
            events: super::invalidation::EventRegister::new(),
            git_rev: git_rev(),
            toolchain: var("FCHEM_JOURNEY_TOOLCHAIN").unwrap_or_else(|| "unrecorded".into()),
            crates_linked,
            profile: var("FCHEM_JOURNEY_PROFILE"),
            corpus: Some(workspace_corpus()),
            rights: Some(workspace_rights()),
        },
        bead: match var("FCHEM_JOURNEY_BEAD") {
            Some(b) if bead_shaped(&b) => Some(b),
            Some(b) => {
                return Err(format!(
                    "FCHEM_JOURNEY_BEAD `{b}` is not BD-<n> or BD-<n>.<m>"
                ));
            }
            None => None,
        },
    }))
}

/// The workspace's sealed corpus partition, `data/chemdb`, as the target was built (a missing directory is an empty
/// partition to fchem-packs, so a card cited there does not resolve).
#[must_use]
pub fn workspace_corpus() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/chemdb")
}

/// The workspace's rights ledger, `data/chemreg/rights`, judged at today's UTC date.
#[must_use]
pub fn workspace_rights() -> RightsLedger {
    RightsLedger {
        dir: Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/chemreg/rights"),
        as_of: utc_date(std::time::SystemTime::now()),
    }
}

/// The UTC calendar date of `at` (a time before 1970 counts as 1970-01-01).
fn utc_date(at: std::time::SystemTime) -> Date {
    let secs = at
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let z = secs / 86_400 + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    let small = |n: u64| u8::try_from(n).unwrap_or(u8::MAX);
    Date::new(
        u16::try_from(year).unwrap_or(u16::MAX),
        small(month),
        small(day),
    )
    .expect("a civil date")
}

/// `BD-<digits>` or `BD-<digits>.<digits>`.
fn bead_shaped(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("BD-") else {
        return false;
    };
    let mut parts = rest.split('.');
    let digits =
        |p: Option<&str>| p.is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    let head = digits(parts.next());
    match parts.next() {
        None => head,
        Some(tail) => head && digits(Some(tail)) && parts.next().is_none(),
    }
}

/// The result of one run: the receipt, the JSON lines and the log digest.
#[derive(Debug, Clone)]
pub struct Executed {
    /// The receipt.
    pub receipt: JourneyReceipt,
    /// The §56.0 lines.
    pub lines: Vec<String>,
}

fn started_before(charged: std::time::Duration) -> Instant {
    let now = Instant::now();
    now.checked_sub(charged).unwrap_or(now)
}

/// Run `request` with `library` and build its log lines.
pub fn execute(request: &Request, library: &Library) -> Result<Executed, String> {
    execute_with(request, library, |_| {})
}

/// [`execute`], with `ratchet` applied to the receipt after the run and before any log line is built, so the lines
/// (stage verdicts, the receipt digest) describe the receipt as finally written (BD-068.01: the outcome ratchet,
/// [`super::ledger::execute`]).
pub fn execute_with(
    request: &Request,
    library: &Library,
    ratchet: impl FnOnce(&mut JourneyReceipt),
) -> Result<Executed, String> {
    let t0 = Instant::now();
    let spec = JourneySpec::from_bundle(&request.bundle).map_err(|e| e.to_string())?;
    match (&request.config.profile, spec.profiles.is_empty()) {
        (Some(p), false) if !spec.profiles.contains(p) => {
            return Err(format!("profile `{p}` is not one of {:?}", spec.profiles));
        }
        (None, false) => {
            return Err(format!(
                "journey `{}` declares profiles {:?}; name one",
                spec.id, spec.profiles
            ));
        }
        (Some(p), true) => {
            return Err(format!("profile `{p}` given but the journey declares none"));
        }
        _ => {}
    }
    let bead = |own: &'static str| request.bead.clone().unwrap_or_else(|| own.to_owned());
    let (mut receipt, timings) = runner::run(&spec, &request.bundle, library, &request.config);
    if let Some(want) = &request.id
        && *want != spec.id
    {
        let reason = format!(
            "requested journey `{want}` but journey.toml is `{}`",
            spec.id
        );
        receipt.integrity = match receipt.integrity {
            IntegrityStatus::Pass => IntegrityStatus::Fail(vec![reason]),
            IntegrityStatus::Fail(mut r) => {
                r.push(reason);
                IntegrityStatus::Fail(r)
            }
        };
    }
    ratchet(&mut receipt);
    let spec_input = format!("b3:{}", receipt.spec_hash);
    let mut lines = Vec::new();
    let mut push = |line: LogLine| -> Result<(), String> {
        lines.push(line.render().map_err(|e| e.to_string())?);
        Ok(())
    };
    // The profile a run selected (BD-067.08): one journey's profiles share its id, so their lines are told apart here.
    let profile = request
        .config
        .profile
        .as_deref()
        .map_or_else(|| "null".to_owned(), crate::harness::log::json_str);
    push(
        LogLine::check(&bead("BD-064.02"), "spec-hash", t0)
            .journey(&spec.id, "fchem-vv")
            .outcome("Evaluated")
            .input("spec_hash", spec_input.clone())
            .extra("profile", profile.clone()),
    )?;
    for (record, timing) in receipt.stages.iter().zip(&timings) {
        let StageTiming {
            envelope, charged, ..
        } = timing;
        let record_digest = b3(format!("{record:?}").as_bytes());
        push(
            LogLine::check(
                &bead("BD-064.06"),
                record.name.clone(),
                started_before(*charged),
            )
            .journey(&spec.id, &record.owner_crate)
            .outcome(record.outcome.label())
            .refusal(record.outcome.refusal())
            .colour(record.claim_colour.as_deref())?
            .policy(record.admission_policy.as_deref())?
            .budget(
                envelope.wall.as_secs(),
                envelope.mem_bytes >> 20,
                u64::from(envelope.cores),
            )
            .input("spec_hash", spec_input.clone())
            .input("stage_record", record_digest.clone())
            .extra("verdict", format!("\"{}\"", record.verdict.label()))
            .extra("attempts", record.attempts.to_string()),
        )?;
        let counted = record
            .consumed
            .iter()
            .filter(|c| receipt.crates_exercised.contains(&c.krate))
            .count();
        push(
            LogLine::check(&bead("BD-064.04"), format!("reach/{}", record.name), t0)
                .input("stage_record", record_digest.clone())
                .extra("journey_id", format!("\"{}\"", spec.id))
                .extra("consumed", record.consumed.len().to_string())
                .extra("counted", counted.to_string()),
        )?;
        let ran = !matches!(
            record.outcome,
            super::StageOutcome::Absent { .. } | super::StageOutcome::Failed { .. }
        );
        let produced: Vec<String> = record.produced.iter().map(|p| p.key.clone()).collect();
        let inputs = spec
            .stages
            .iter()
            .find(|s| s.name == record.name)
            .map_or(&[][..], |s| s.inputs.as_slice());
        let stub = ran
            && super::no_stub::check(
                &record.name,
                inputs,
                &super::no_stub::observables(&produced, record.outcome.refusal()),
            )
            .is_err();
        push(
            LogLine::check(&bead("BD-064.05"), format!("no-stub/{}", record.name), t0)
                .outcome(match (ran, stub) {
                    (false, _) => "Unavailable",
                    (true, true) => "FAIL",
                    (true, false) => "PASS",
                })
                .input("stage_record", record_digest)
                .extra("journey_id", format!("\"{}\"", spec.id)),
        )?;
    }
    let rendered = receipt.render();
    push(
        LogLine::check(&bead("BD-064.02"), "receipt", t0)
            .journey(&spec.id, "fchem-vv")
            .outcome("Evaluated")
            .input("spec_hash", spec_input)
            .input("receipt", b3(rendered.as_bytes()))
            .extra("verdict", format!("\"{}\"", receipt.verdict().label()))
            .extra("profile", profile),
    )?;
    Ok(Executed { receipt, lines })
}

/// Print the lines, the log digest and the receipt line.
pub fn print(executed: &Executed) -> Result<(), String> {
    emit(None, "journey_run.jsonl", &executed.lines).map_err(|e| e.to_string())?;
    println!(
        "{RECEIPT_PREFIX}{} {}",
        executed.receipt.relative_path(),
        executed.receipt.render()
    );
    Ok(())
}
