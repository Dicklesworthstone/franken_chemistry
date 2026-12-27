//! The journeys step of `cargo xtask ci` (BD-068.01; plan §37.0, §37.1, §37.3, §47.5; D-002; INV-WEDGE-03).
//!
//! Every journey whose `INDEX.toml` cadence is `EveryMerge` runs on each candidate through `xtask journey run`, once
//! per declared profile, each writing a fresh receipt (with `crates_linked` and `crates_exercised`) under
//! `<out-root>/ledger/journeys/<id>/`. `journey run` loads the candidate's registered invalidations
//! and the installed comparison commit's previous clean receipt for the profile, hands them to the
//! target, and the target applies the outcome ratchet before printing the receipt (`fchem_vv::journey::ledger`).
//!
//! A journey is red ([`classify`]) when its receipt shows integrity `fail`, a run `cancelled`, a stage `Failed`, a
//! stage outcome outside the journey file's allowed set at the run's phase, or a stage or journey verdict `red`.
//! "Allowed" also covers the refusals the file gives the receipt's own profile (`profile_refusals`, BD-027.12) and the
//! refusal or downgrade a registered invalidation event derives: an outcome recorded in the receipt's `invalidations`
//! for that stage, while integrity passes (§37.0). `Absent` is neither green nor red, and a
//! required withdrawal is never red (INV-WEDGE-03). xtask judges the receipt independently of the target's own
//! verdict; either one saying red makes the journey red, and a red journey fails `cargo xtask ci`, naming the journey
//! and the stage, which blocks the merge. Retries and resumes are charged inside the run (the receipt's
//! `budget_used`; OPEN-OWN-02).
//!
//! What green does NOT prove: anything about a formulation's performance, that a stage stayed inside its memory or
//! core caps (cooperative at M0), or anything about journeys of another cadence.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::aggregate::{Outcome, RunEnv, StepOutput, build_path_refusal, run_process};
use crate::journey::b3::{self, digest};
use crate::journey::run::{
    bundle_files, check_invalidations, encode_bundle, event_id, ledger_event_names, profile_value,
    stage_has_claim,
};
use crate::journey::run_log::RunLine;
use crate::journey::schema::{AllowedOutcome, Cadence, JourneySpec, Phase, check_journeys_tree};
use crate::json::{JsonValue, format_json_string as jstr, parse_json_strict};
use crate::schedule::Schedule;

/// The bead every journeys-step line names.
pub const BEAD: &str = "BD-068.01";
/// The wall limit of one journey run.
pub const RUN_TIMEOUT: Duration = Duration::from_secs(1200);

/// One scheduled journey run: an `EveryMerge` journey and one of its profiles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scheduled {
    /// The journey id.
    pub id: String,
    /// The profile, when the journey declares profiles.
    pub profile: Option<String>,
    /// Its spec, as xtask reads it.
    pub spec: JourneySpec,
    /// Independent digest of the bundle selected by the index.
    pub spec_hash: String,
}

impl Scheduled {
    /// `J-A-01/known-answer`, or `J-B-01`.
    #[must_use]
    pub fn label(&self) -> String {
        match &self.profile {
            Some(p) => format!("{}/{p}", self.id),
            None => self.id.clone(),
        }
    }
}

/// Every `EveryMerge` journey of the tree, one entry per declared profile, in index order.
///
/// # Errors
/// The tree fails `journey --check-schema`, or a journey listed `EveryMerge` has no spec.
pub fn every_merge(journeys_dir: &Path, schedule: &Schedule) -> Result<Vec<Scheduled>, String> {
    let tree = check_journeys_tree(journeys_dir, schedule)?;
    if !tree.findings.is_empty() {
        let list: Vec<String> = tree.findings.iter().map(ToString::to_string).collect();
        return Err(format!(
            "the journeys tree fails --check-schema: {}",
            list.join("; ")
        ));
    }
    let index = tree.index.ok_or("the journeys tree has no INDEX.toml")?;
    let mut out = Vec::new();
    for entry in index
        .journeys
        .iter()
        .filter(|e| e.cadence == Cadence::EveryMerge)
    {
        let spec = tree
            .specs
            .iter()
            .find(|s| s.id == entry.id)
            .ok_or_else(|| {
                format!(
                    "journey `{}` is EveryMerge in INDEX.toml but has no journey.toml",
                    entry.id
                )
            })?;
        let files = bundle_files(&journeys_dir.join(&entry.dir))?;
        let spec_hash = b3::hex(&b3::hash(&encode_bundle(&files)));
        if spec.profiles.is_empty() {
            out.push(Scheduled {
                spec_hash: spec_hash.clone(),
                id: entry.id.clone(),
                profile: None,
                spec: spec.clone(),
            });
        }
        for p in &spec.profiles {
            out.push(Scheduled {
                spec_hash: spec_hash.clone(),
                id: entry.id.clone(),
                profile: Some(p.clone()),
                spec: spec.clone(),
            });
        }
    }
    Ok(out)
}

fn field<'a>(v: &'a JsonValue, path: &[&str]) -> Option<&'a JsonValue> {
    path.iter().try_fold(v, |v, k| v.as_object()?.get(*k))
}

fn text<'a>(v: &'a JsonValue, path: &[&str]) -> Option<&'a str> {
    field(v, path).and_then(JsonValue::as_str)
}

/// Read only derivations the journey event register can issue. A downgrade
/// never grants permission to evaluate. Its only legal colour is Estimated.
fn invalidations<'a>(
    receipt: &'a JsonValue,
    spec: &JourneySpec,
    id: &str,
    red: &mut Vec<String>,
) -> BTreeMap<&'a str, Vec<(&'a str, AllowedOutcome)>> {
    let mut changes: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let Some(rows) = field(receipt, &["invalidations"]).and_then(JsonValue::as_array) else {
        red.push(format!("{id}: missing invalidations array"));
        return changes;
    };
    let mut seen = BTreeSet::new();
    for row in rows {
        let name = text(row, &["stage"]).unwrap_or("?");
        let event = text(row, &["event"]).unwrap_or_default();
        let canonical = event_id(event);
        let outcome = text(row, &["derives"]).and_then(AllowedOutcome::parse);
        let valid = match (&outcome, field(row, &["downgrade"])) {
            (Some(AllowedOutcome::Refused(_)), Some(JsonValue::Null)) => true,
            (Some(AllowedOutcome::Evaluated), Some(value)) => value.as_str() == Some("Estimated"),
            _ => false,
        };
        if canonical
            && valid
            && seen.insert((name, event))
            && spec.stages.iter().any(|s| s.name == name)
            && let Some(outcome) = outcome
        {
            changes.entry(name).or_default().push((event, outcome));
        } else {
            red.push(format!(
                "{id} stage {name}: invalid or repeated invalidation {event:?}"
            ));
        }
    }
    changes
}

/// The red reasons of a receipt (empty when it is not red), each naming the journey and, where one is at fault, the
/// stage. Judged against `spec` at the receipt's phase, independently of the receipt's own verdict, which is also read.
#[must_use]
pub fn classify(receipt: &JsonValue, spec: &JourneySpec) -> Vec<String> {
    let id = text(receipt, &["journey"]).unwrap_or("?");
    let mut red = Vec::new();
    let integrity_pass = text(receipt, &["integrity", "status"]) == Some("pass");
    if !integrity_pass {
        let reasons: Vec<&str> = field(receipt, &["integrity", "reasons"])
            .and_then(JsonValue::as_array)
            .map(|a| a.iter().filter_map(JsonValue::as_str).collect())
            .unwrap_or_default();
        red.push(format!(
            "{id}: integrity {} ({})",
            text(receipt, &["integrity", "status"]).unwrap_or("missing"),
            reasons.join("; ")
        ));
    }
    if text(receipt, &["run_outcome", "status"]) != Some("completed") {
        red.push(format!(
            "{id}: run {} ({})",
            text(receipt, &["run_outcome", "status"]).unwrap_or("missing"),
            text(receipt, &["run_outcome", "reason"]).unwrap_or("")
        ));
    }
    let phase = text(receipt, &["phase"]).and_then(Phase::parse);
    if phase.is_none() {
        red.push(format!("{id}: the receipt names no phase M0..M6"));
    }
    let changes = invalidations(receipt, spec, id, &mut red);
    let stages = field(receipt, &["stages"])
        .and_then(JsonValue::as_array)
        .unwrap_or(&[]);
    if stages.is_empty() {
        red.push(format!("{id}: the receipt records no stage"));
    }
    for s in stages {
        let name = text(s, &["name"]).unwrap_or("?");
        let kind = text(s, &["outcome", "kind"]).unwrap_or("?");
        let observed = match kind {
            "Refused" => format!("Refused({})", text(s, &["outcome", "code"]).unwrap_or("?")),
            other => other.to_owned(),
        };
        if text(s, &["verdict", "colour"]) == Some("red") {
            red.push(format!(
                "{id} stage {name}: verdict red ({})",
                text(s, &["verdict", "reason"]).unwrap_or("")
            ));
        }
        let Some(stage) = spec.stages.iter().find(|st| st.name == name) else {
            red.push(format!("{id} stage {name}: not in the scheduled journey"));
            continue;
        };
        // A genuine pre-phase absence is neutral. A contradictory record is a bad receipt.
        if phase.is_some_and(|p| p < stage.first_phase) {
            if kind != "Absent"
                || text(s, &["outcome", "crate_name"]) != Some(&stage.owner_crate)
                || text(s, &["verdict", "colour"]) != Some("neither")
            {
                red.push(format!(
                    "{id} stage {name}: expected Absent for {} before {}",
                    stage.owner_crate, stage.first_phase
                ));
            }
            continue;
        }
        match kind {
            "Absent" => {
                red.push(format!(
                    "{id} stage {name}: Absent at or after its first phase"
                ));
                continue;
            }
            "Failed" => {
                red.push(format!(
                    "{id} stage {name}: Failed ({})",
                    text(s, &["outcome", "error"]).unwrap_or("")
                ));
                continue;
            }
            _ => {}
        }
        let own = text(receipt, &["profile"]).and_then(|p| stage.profile_refusals.get(p));
        let allowed: Vec<String> = [Some(&stage.allowed), own]
            .into_iter()
            .flatten()
            .filter_map(|by_phase| by_phase.get(&phase?))
            .flatten()
            .map(AllowedOutcome::to_string)
            .collect();
        // A required withdrawal wins when several events affect one stage.
        // Recheck the result even when the phase would normally allow it.
        let changes = changes.get(name).map_or(&[][..], Vec::as_slice);
        let withdrawal = changes
            .iter()
            .any(|(_, o)| matches!(o, AllowedOutcome::Refused(_)));
        // The code and attribution must come from the same event, just as in
        // the runtime ratchet. A normal phase permission cannot supply either.
        let code = text(s, &["outcome", "code"]);
        let decides = text(s, &["outcome", "decides"]).unwrap_or_default();
        let derived = integrity_pass
            && kind == "Refused"
            && changes.iter().any(|(event, o)| {
                matches!(o, AllowedOutcome::Refused(c) if Some(c.as_str()) == code)
                    && decides.contains(*event)
            });
        if withdrawal {
            if !derived || stage_has_claim(s) {
                red.push(format!(
                    "{id} stage {name}: required withdrawal did not remove the grant as derived"
                ));
            }
        } else if kind != "Evaluated" && stage_has_claim(s) {
            red.push(format!(
                "{id} stage {name}: {kind} carries a claim without an evaluation"
            ));
        } else if !changes.is_empty()
            && (kind != "Evaluated" || text(s, &["claim_colour"]) != Some("Estimated"))
        {
            red.push(format!(
                "{id} stage {name}: derived downgrade requires an Estimated evaluation"
            ));
        }
        if !allowed.contains(&observed) && !derived {
            red.push(format!(
                "{id} stage {name}: outcome {observed} is outside the allowed set {allowed:?} and no registered \
                 invalidation event in the receipt derives it with integrity pass"
            ));
        }
    }
    if text(receipt, &["verdict", "colour"]) == Some("red") && red.is_empty() {
        let reasons: Vec<&str> = field(receipt, &["verdict", "reasons"])
            .and_then(JsonValue::as_array)
            .map(|a| a.iter().filter_map(JsonValue::as_str).collect())
            .unwrap_or_default();
        red.push(format!(
            "{id}: the receipt's verdict is red ({})",
            reasons.join("; ")
        ));
    }
    red
}

/// Where the journeys step runs.
#[derive(Debug, Clone)]
pub struct JourneysConfig {
    /// The workspace the target builds in.
    pub root: PathBuf,
    /// Where `ledger/` is read and written.
    pub out_root: PathBuf,
    /// The phase the journeys run at.
    pub phase: String,
}

/// One journey run's result.
#[derive(Debug, Clone)]
pub struct JourneyOutcome {
    /// The run.
    pub scheduled: Scheduled,
    /// How it ended.
    pub outcome: Outcome,
    /// Red reasons, or the failure's cause.
    pub reasons: Vec<String>,
    /// The receipt's path and `b3:` digest, when one was written.
    pub receipt: Option<(PathBuf, String)>,
    /// `journey run`'s output.
    pub output: String,
    /// The ratchet summary the run reported, when any (JSON).
    pub ratchet: Option<String>,
}

/// Check the artifacts actually written before using the child's reported verdict.
fn check_pair(
    sch: &Scheduled,
    cfg: &JourneysConfig,
    env: &RunEnv,
    summary: &JsonValue,
    path: &Path,
    body: &str,
    receipt: &JsonValue,
) -> Result<(), String> {
    let rev = env
        .env
        .iter()
        .find(|(k, _)| k == "FCHEM_GIT_REV")
        .map(|(_, v)| v.as_str())
        .filter(|r| crate::check_gates::is_sha40(r))
        .ok_or("missing candidate git_rev")?;
    let profile = profile_value(sch.profile.as_deref());
    for record in [summary, receipt] {
        if text(record, &["journey"]) != Some(&sch.id)
            || field(record, &["profile"]) != Some(&profile)
            || text(record, &["spec_hash"]) != Some(&sch.spec_hash)
        {
            return Err("journey, profile or bundle differs from the schedule".into());
        }
    }
    if text(receipt, &["git_rev"]) != Some(rev) || text(receipt, &["phase"]) != Some(&cfg.phase) {
        return Err("receipt differs from candidate revision or phase".into());
    }
    let colour = text(receipt, &["verdict", "colour"]);
    if !matches!(colour, Some("green" | "neither" | "red"))
        || field(summary, &["result"]) != Some(receipt)
        || text(summary, &["receipt_digest"]) != Some(&digest(body.as_bytes()))
        || field(summary, &["ok"]) != Some(&JsonValue::Bool(colour != Some("red")))
        || field(summary, &["baseline_updated"]) != Some(&JsonValue::Bool(false))
        || field(summary, &["ratchet", "baseline"]).is_none()
    {
        return Err("receipt or merge baseline disagrees with the summary".into());
    }
    let sent = field(summary, &["events_sent"])
        .and_then(JsonValue::as_u64)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or("invalid events_sent count")?;
    // Merge runs read events from the candidate, even with a separate output root.
    let files = ledger_event_names(&cfg.root)?;
    check_invalidations(
        field(summary, &["ratchet"]).ok_or("missing ratchet")?,
        receipt,
        &files,
    )?;
    if sent != files.len() {
        return Err("events_sent differs from candidate invalidations".into());
    }
    let rows = field(receipt, &["stages"])
        .and_then(JsonValue::as_array)
        .ok_or("missing stages")?;
    if !rows
        .iter()
        .map(|s| (text(s, &["name"]), text(s, &["owner_crate"])))
        .eq(sch
            .spec
            .stages
            .iter()
            .map(|s| (Some(s.name.as_str()), Some(s.owner_crate.as_str()))))
    {
        return Err("receipt does not cover the scheduled stages".into());
    }
    let log_path = path.with_extension("jsonl");
    if path.parent() != Some(&cfg.out_root.join("ledger/journeys").join(&sch.id))
        || text(summary, &["log"]).map(Path::new) != Some(&log_path)
        || [path, &log_path]
            .iter()
            .any(|p| !std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file()))
    {
        return Err("receipt and log must be a regular pair in the journey directory".into());
    }
    let log = crate::read_text(&log_path)?;
    if log.is_empty()
        || text(summary, &["log_digest"]) != Some(&digest(log.as_bytes()))
        || field(summary, &["lines"]).and_then(JsonValue::as_u64)
            != Some(log.lines().count() as u64)
    {
        return Err("journey log count or digest mismatch".into());
    }
    crate::journey::run::verify_log(log.lines(), rev, receipt, body)
}

/// Run one scheduled journey through `<xtask> journey run`.
#[must_use]
pub fn run_one(
    sch: &Scheduled,
    cfg: &JourneysConfig,
    env: &RunEnv,
    timeout: Duration,
) -> JourneyOutcome {
    let mut args = vec![
        "journey".to_owned(),
        "run".to_owned(),
        sch.id.clone(),
        "--json".to_owned(),
        "--bead".to_owned(),
        BEAD.to_owned(),
        "--phase".to_owned(),
        cfg.phase.clone(),
        "--workspace-root".to_owned(),
        cfg.root.display().to_string(),
        "--out-root".to_owned(),
        cfg.out_root.display().to_string(),
        "--merge-base".to_owned(),
        std::env::var("FCHEM_MERGE_BASE").unwrap_or_default(),
    ];
    if let Some(p) = &sch.profile {
        args.extend(["--profile".to_owned(), p.clone()]);
    }
    let mut out = JourneyOutcome {
        scheduled: sch.clone(),
        outcome: Outcome::Pass,
        reasons: Vec::new(),
        receipt: None,
        output: String::new(),
        ratchet: None,
    };
    let run = match run_process(&env.xtask, &args, env, timeout) {
        Ok(run) => run,
        Err(why) => {
            out.outcome = Outcome::CannotStart(why);
            out.reasons
                .push(format!("{}: not run: {}", sch.label(), out.outcome.cause()));
            return out;
        }
    };
    out.output = format!("{}{}", run.stdout, run.stderr);
    if run.timed_out {
        out.outcome = Outcome::TimedOut(format!("journey run timeout {} s", timeout.as_secs()));
        out.reasons
            .push(format!("{}: not run: {}", sch.label(), out.outcome.cause()));
        return out;
    }
    let mut summaries = run.stdout.lines().filter(|l| l.starts_with("{\"ok\":"));
    let summary = summaries
        .next()
        .filter(|_| summaries.next().is_none())
        .and_then(|l| parse_json_strict(l).ok());
    let Some(summary) = summary.filter(|_| matches!(run.code, Some(0 | 1))) else {
        out.outcome = match build_path_refusal(&run.stdout, &run.stderr) {
            Some(line) => Outcome::Unavailable(line),
            None => Outcome::Fail {
                code: run.code.unwrap_or(-1),
            },
        };
        out.reasons.push(format!(
            "{}: journey run could not run (exit {:?}): {}",
            sch.label(),
            run.code,
            run.stderr
                .lines()
                .rev()
                .find(|l| l.starts_with("error"))
                .unwrap_or("")
        ));
        return out;
    };
    out.ratchet = field(&summary, &["ratchet"]).map(|_| {
        run.stdout
            .lines()
            .rev()
            .find(|l| l.starts_with("{\"ok\":"))
            .unwrap_or_default()
            .to_owned()
    });
    let receipt_path = text(&summary, &["receipt"]).map(PathBuf::from);
    let receipt = receipt_path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok());
    match (receipt_path, receipt) {
        (Some(path), Some(body)) => {
            out.receipt = Some((path.clone(), digest(body.as_bytes())));
            match parse_json_strict(&body) {
                Ok(json) => {
                    out.reasons.extend(classify(&json, &sch.spec));
                    if let Err(e) = check_pair(sch, cfg, env, &summary, &path, &body, &json) {
                        out.reasons.push(format!("{}: {e}", sch.label()));
                    }
                }
                Err(e) => out.reasons.push(format!(
                    "{}: receipt {} is not JSON: {e}",
                    sch.label(),
                    path.display()
                )),
            }
        }
        (path, _) => out.reasons.push(format!(
            "{}: journey run reported no readable receipt ({path:?})",
            sch.label()
        )),
    }
    if run.code == Some(1) && out.reasons.is_empty() {
        let reasons: Vec<&str> = field(&summary, &["reasons"])
            .and_then(JsonValue::as_array)
            .map(|a| a.iter().filter_map(JsonValue::as_str).collect())
            .unwrap_or_default();
        out.reasons.push(format!(
            "{}: journey run says red ({})",
            sch.label(),
            reasons.join("; ")
        ));
    }
    if !out.reasons.is_empty() {
        out.outcome = Outcome::Fail { code: 1 };
    }
    out
}

/// The journeys step: run every scheduled journey (each bounded by [`RUN_TIMEOUT`] and by `deadline`), log one §56.0
/// line per run, and fail naming every red journey and its stage.
#[must_use]
pub fn step(
    scheduled: &[Scheduled],
    cfg: &JourneysConfig,
    env: &RunEnv,
    deadline: Instant,
) -> (StepOutput, Vec<JourneyOutcome>, Vec<String>) {
    let mut outcomes = Vec::new();
    let mut lines = Vec::new();
    let mut text_out = String::new();
    let mut text_err = String::new();
    for sch in scheduled {
        let started = Instant::now();
        let left = deadline.saturating_duration_since(started);
        let o = if left.is_zero() {
            JourneyOutcome {
                scheduled: sch.clone(),
                outcome: Outcome::TimedOut(
                    "the journeys step's deadline, before the run started".to_owned(),
                ),
                reasons: vec![format!(
                    "{}: not run before the deadline (split the lane, §46.5)",
                    sch.label()
                )],
                receipt: None,
                output: String::new(),
                ratchet: None,
            }
        } else {
            run_one(sch, cfg, env, RUN_TIMEOUT.min(left))
        };
        let tag = o.outcome.log_outcome();
        let receipt = o.receipt.as_ref().map_or_else(
            || "none".to_owned(),
            |(p, d)| format!("{} {d}", p.display()),
        );
        let line = format!("{tag} journey {} receipt {receipt}\n", sch.label());
        if o.outcome.is_failure() {
            text_err.push_str(&line);
            for r in &o.reasons {
                text_err.push_str(&format!("  - {r}\n"));
            }
        } else {
            text_out.push_str(&line);
        }
        let mut l = RunLine::check(BEAD, format!("ci-journeys/{}", sch.label()), started)
            .input("journey_output", digest(o.output.as_bytes()))
            .input("spec_hash", format!("b3:{}", sch.spec_hash))
            .outcome(tag)
            .extra("journey_id", jstr(&sch.id))
            .extra(
                "profile",
                sch.profile
                    .as_deref()
                    .map_or_else(|| "null".to_owned(), jstr),
            )
            .extra("reasons", super::log::json_strs(&o.reasons))
            .extra("cause", jstr(&o.outcome.cause()));
        if let Some(s) = o.ratchet.as_deref().and_then(|s| parse_json_strict(s).ok()) {
            l = l
                .extra(
                    "baseline_rev",
                    crate::opt_jstr(text(&s, &["ratchet", "baseline", "git_rev"])),
                )
                .extra(
                    "events_sent",
                    field(&s, &["events_sent"])
                        .and_then(JsonValue::as_u64)
                        .map_or_else(|| "null".to_owned(), |n| n.to_string()),
                );
        }
        if let Some((path, d)) = &o.receipt {
            l = l
                .input("receipt", d.clone())
                .extra("receipt_path", jstr(&path.display().to_string()));
        }
        match l.render() {
            Ok(line) => lines.push(line),
            Err(e) => text_err.push_str(&format!("log line refused: {e}\n")),
        }
        outcomes.push(o);
    }
    let failed: BTreeSet<String> = outcomes
        .iter()
        .filter(|o| o.outcome.is_failure())
        .map(|o| o.scheduled.label())
        .collect();
    let blocked = outcomes
        .iter()
        .any(|o| matches!(o.outcome, Outcome::Unavailable(_)));
    let code = if !failed.is_empty() || lines.len() != scheduled.len() {
        text_err.push_str(&format!(
            "red or not run: {}\n",
            failed.into_iter().collect::<Vec<_>>().join(", ")
        ));
        1
    } else if blocked {
        3
    } else {
        0
    };
    (
        StepOutput {
            code,
            stdout: text_out,
            stderr: text_err,
        },
        outcomes,
        lines,
    )
}
