//! The journey harness execution module (BD-064.06; §37.3, §46.6 rule 5; OPEN-SUB-100, OPEN-SUB-170).
//!
//! [`run`] executes a journey's stages in order:
//!
//! - a stage before its `first_phase` is `Absent` (not run, not counted, reported as a coverage gap);
//! - each run stage executes inside `fchem_runtime::enter` and `run_bounded` under its envelope: the journey file's
//!   per-run envelope, met with RULE 1.1 and with what is left of the journey total, so retries and resumes are charged
//!   cumulatively (`budget_used`) and a stage that outlives the remaining wall is cancelled;
//! - every attempt, retries included, is reserved and charged in `fchem-runtime`'s one allocator to one lineage, the
//!   journey's `spec_hash`, under the journey total as its `ResourceContract` (§46.3 row 6, §46.7; BD-075.07). The
//!   receipt's `resources` holds the contract, the charge in each currency and every attempt;
//! - on a host class without a qualified hard boundary (`macos-dev`, and every host at M0 because no class is qualified
//!   yet) only in-process stages run, cooperatively, and the receipt says so; a child-process or worker stage refuses
//!   `FCHEM-SUB-HOST-UNQUALIFIED`;
//! - a cancelled run drains: later stages are recorded as not run (a stage before its `first_phase` stays `Absent`),
//!   the receipt is written, and the journey is red;
//! - a produced number with no `fchem-claims.json` row is withheld (never printed or passed on) and the stage is red,
//!   with the JSON-lines `refusal` left null because the plan names no code for it (§37.3);
//! - reachability ([`super::reach`]) and the no-stub check ([`super::no_stub`]) are applied to every run stage, and a
//!   produced key the journey file does not declare fails integrity;
//! - a stage's claimed colour is checked ([`super::ceiling`]): one outside §56.0's set, a `Verified` or `Validated…`
//!   without an admission policy and an `fchem-admit` consumption, or any `Validated…` at M0 turns the stage red;
//! - (BD-068.07) a stage sees the registered invalidation events ([`RunConfig::events`]); a stage whose input is
//!   missing because its producer refused under an invalidation derived from a registered event refuses with the same
//!   code, naming the event, the input and the producer (§7.3: a revocation withdraws every dependent grant). The
//!   outcome ratchet itself is [`super::ratchet::apply`];
//! - (BD-027.12) without such an event, a stage whose missing inputs were all withheld by producers that refused with
//!   one code refuses with that code and names them. It is green only where the journey allows that refusal for this
//!   profile. An input missing for any other reason fails the stage.
//!
//! The envelope is cooperative here: `run_bounded` stops a stage at a checkpoint after the deadline, and memory and
//! cores are not enforced (BD-030's). Memory is charged as the reservation, tagged estimated. Green does NOT prove a
//! stage stayed inside 16 GiB or 8 cores.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use fchem_runtime::currency::CampaignEvent;
use fchem_runtime::currency::allocator::{AttemptKind, AttemptOutcome};
use fchem_runtime::lineage::run_judged;
use fchem_runtime::profile::reserve::ProfileReservations;
use fchem_runtime::{
    Allocator, Checkpoint, ClockPrecision, Envelope, LineageId, RULE_1_1, RuntimeConfig,
    RuntimeProfile, Share, enter,
};

use super::bundle::{Bundle, hex};
use super::invalidation::EventRegister;
use super::no_stub;
use super::reach::{self, Consumed, StageTrace};
use super::receipt::{BudgetUsed, JourneyReceipt, Json, Produced, StageRecord};
use super::spec::JourneySpec;
use super::{
    Coverage, IntegrityStatus, Invalidation, Phase, RunOutcome, StageOutcome, StageVerdict,
    judge_stage,
};

/// The §29.6 SUB code a child-process or worker stage raises on a host class that cannot enforce its envelope.
/// `fchem-runtime` does not carry it yet, so the runner names it here.
pub const HOST_UNQUALIFIED: &str = "FCHEM-SUB-HOST-UNQUALIFIED";

/// Host classes with a qualified hard boundary (§46.6). None at M0 (OPEN-SUB-100, OPEN-SUB-170): every host is
/// treated as unqualified, so only in-process stages run.
pub const QUALIFIED_HOST_CLASSES: [&str; 0] = [];

/// The host class a run executes on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostClass {
    /// The owner's development host: no hard boundary (§46.6).
    MacosDev,
    /// A host class not on the qualified list.
    Unqualified(String),
    /// A request for a qualified class. Direct construction cannot bypass the allowlist.
    Qualified(String),
}

impl HostClass {
    /// `macos-dev`, `qualified:<class>` (qualified only when listed in [`QUALIFIED_HOST_CLASSES`]) or any other name
    /// (unqualified). Fail-closed: an unknown or empty name is unqualified.
    #[must_use]
    pub fn parse(text: &str) -> HostClass {
        match text {
            "macos-dev" => HostClass::MacosDev,
            _ => match text.strip_prefix("qualified:") {
                Some(class) if QUALIFIED_HOST_CLASSES.contains(&class) => {
                    HostClass::Qualified(class.to_owned())
                }
                _ => HostClass::Unqualified(text.to_owned()),
            },
        }
    }

    fn is_qualified(&self) -> bool {
        matches!(self, Self::Qualified(class) if QUALIFIED_HOST_CLASSES.contains(&class.as_str()))
    }

    /// The receipt label.
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            HostClass::MacosDev => "macos-dev".into(),
            HostClass::Unqualified(name) => format!("unqualified:{name}"),
            HostClass::Qualified(class) if self.is_qualified() => format!("qualified:{class}"),
            HostClass::Qualified(class) => format!("unqualified:qualified:{class}"),
        }
    }

    /// Whether a stage of `execution` may run here.
    #[must_use]
    pub fn admits(&self, execution: Execution) -> bool {
        execution == Execution::InProcess || self.is_qualified()
    }
}

/// How a stage executes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Execution {
    /// In the runner's process, bounded by construction.
    InProcess,
    /// In a child process.
    ChildProcess,
    /// In a worker session.
    Worker,
}

impl Execution {
    /// The receipt label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Execution::InProcess => "in-process",
            Execution::ChildProcess => "child-process",
            Execution::Worker => "worker",
        }
    }
}

/// A produced value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// A number (decimal text) and the `fchem-claims.json` row it cites (§37.3).
    Number {
        /// Decimal text.
        text: String,
        /// The row key (`subject_family/numerical_image/qoi`).
        claims_row: Option<String>,
    },
    /// An identifier.
    Id(String),
    /// A label or other text.
    Text(String),
}

impl Value {
    /// `number`, `id` or `text`.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Value::Number { .. } => "number",
            Value::Id(_) => "id",
            Value::Text(_) => "text",
        }
    }

    /// The value as text.
    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Value::Number { text, .. } | Value::Id(text) | Value::Text(text) => text,
        }
    }
}

/// What a stage sees.
pub struct StageContext<'a> {
    /// The journey files.
    pub bundle: &'a Bundle,
    /// The stage's declared input keys.
    pub inputs: &'a [String],
    /// Values earlier stages produced.
    pub values: &'a BTreeMap<String, Value>,
    /// The cooperative checkpoint (refuses after the envelope's deadline or a cancel).
    pub checkpoint: &'a mut dyn Checkpoint,
    /// The profile run, if the journey declares profiles: a stage reads its profile's data and nothing else.
    pub profile: Option<&'a str>,
    /// The sealed corpus partition, if the run names one.
    pub corpus: Option<&'a Path>,
    /// The rights ledger, if the run names one.
    pub rights: Option<&'a RightsLedger>,
    /// The registered invalidation events (BD-068.07): a stage that mints a grant checks it against them.
    pub events: &'a EventRegister,
}

impl StageContext<'_> {
    /// An input file's bytes.
    #[must_use]
    pub fn file(&self, key: &str) -> Option<&[u8]> {
        self.inputs
            .iter()
            .any(|k| k == key)
            .then(|| self.bundle.file(key))
            .flatten()
    }
}

/// A stage's report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageReport {
    /// The typed outcome.
    pub outcome: StageOutcome,
    /// Produced `(key, value)` pairs.
    pub produced: Vec<(String, Value)>,
    /// Consumed public-operation outputs.
    pub consumed: Vec<Consumed>,
    /// Crates seen in trace spans only.
    pub spans: Vec<String>,
    /// The epistemic colour of the stage's output (`Verified` only from an admission receipt, `Estimated` for a
    /// model output), `None` when it claims none.
    pub colour: Option<String>,
    /// The admission-policy fingerprint (`b3:<hex64>`) of the admission that minted `colour`; `None` on a stage that
    /// admitted nothing.
    pub policy: Option<String>,
}

/// What a stage attempt reads besides its checkpoint.
struct CtxParts<'a> {
    bundle: &'a Bundle,
    inputs: &'a [String],
    values: &'a BTreeMap<String, Value>,
    profile: Option<&'a str>,
    corpus: Option<&'a Path>,
    rights: Option<&'a RightsLedger>,
    events: &'a EventRegister,
}

/// One attempt's result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Attempt {
    /// The stage finished (with any typed outcome).
    Done(StageReport),
    /// A transient failure: retried while attempts remain, every attempt charged.
    Transient(String),
}

/// A stage implementation, keyed by `(owner crate, stage name)` in a [`Library`].
pub trait StageImpl: Send + Sync {
    /// How it executes.
    fn execution(&self) -> Execution;
    /// Run once.
    fn run(&self, ctx: &mut StageContext<'_>) -> Attempt;
}

/// Stage implementations by `(owner crate, stage name)`.
#[derive(Default)]
pub struct Library {
    entries: BTreeMap<(String, String), Box<dyn StageImpl>>,
}

impl Library {
    /// Register `imp` for `owner`'s stage `name`; a later registration replaces an earlier one.
    pub fn register(&mut self, owner: &str, name: &str, imp: Box<dyn StageImpl>) {
        self.entries
            .insert((owner.to_owned(), name.to_owned()), imp);
    }

    /// The implementation, if registered.
    #[must_use]
    pub fn get(&self, owner: &str, name: &str) -> Option<&dyn StageImpl> {
        self.entries
            .get(&(owner.to_owned(), name.to_owned()))
            .map(AsRef::as_ref)
    }
}

/// The rights ledger a corpus card outside the seal is judged against (§33.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RightsLedger {
    /// The directory of two-curator records and the freeze latch (`data/chemreg/rights`).
    pub dir: PathBuf,
    /// The date a grant's expiry is judged at.
    pub as_of: fchem_packs::rights::Date,
}

/// Run settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunConfig {
    /// The phase judged against.
    pub phase: Phase,
    /// The host class.
    pub host: HostClass,
    /// Attempts per stage (≥ 1).
    pub max_attempts: u32,
    /// `fchem-claims.json` row keys a number may cite.
    pub claims_rows: BTreeSet<String>,
    /// The outcomes registered invalidation events derive, per stage (see [`super::ratchet::invalidations`]).
    pub invalidations: Vec<Invalidation>,
    /// The registered invalidation event register (BD-068.07); empty when none is registered.
    pub events: EventRegister,
    /// The candidate revision.
    pub git_rev: String,
    /// The toolchain id.
    pub toolchain: String,
    /// The target's normal `fchem-*` dependencies (provenance).
    pub crates_linked: BTreeSet<String>,
    /// The profile run (one of the journey's declared `profiles`), if any.
    pub profile: Option<String>,
    /// The sealed corpus partition a stage resolves cards under (`data/chemdb`); `None` names none, and a stage that
    /// needs one fails.
    pub corpus: Option<PathBuf>,
    /// The rights ledger; `None` names none, and a corpus card outside the seal then fails without a rights reason.
    pub rights: Option<RightsLedger>,
}

/// Per-stage timing the caller logs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageTiming {
    /// Stage name.
    pub stage: String,
    /// The envelope it ran under (the per-run one for a stage that did not run).
    pub envelope: Envelope,
    /// Wall time charged.
    pub charged: Duration,
}

/// The lineage clock's precision. An attempt's wall is charged in whole ticks, rounded outward.
const PRECISION: ClockPrecision = ClockPrecision::MILLISECOND;

fn runtime_profile() -> RuntimeProfile {
    RuntimeProfile::m0("fchem-vv-journey", 1)
}

/// The run's account: one allocator, and the one lineage every stage attempt is charged to.
struct Account {
    allocator: Allocator,
    lineage: LineageId,
}

impl Account {
    fn open(spec: &JourneySpec) -> Account {
        let account = Account {
            allocator: Allocator::new(),
            lineage: LineageId(spec.spec_hash),
        };
        account
            .allocator
            .open_lineage(account.lineage, spec.budget.journey_total, PRECISION);
        account
    }

    /// Wall charged so far, every attempt included.
    fn charged(&self) -> Duration {
        self.allocator
            .contract(self.lineage)
            .map_or(Duration::ZERO, |c| {
                PRECISION.duration(c.wall().charged_ticks())
            })
    }

    /// Wall left of the journey total.
    fn remaining(&self) -> Duration {
        self.allocator
            .remaining_wall_ticks(self.lineage)
            .map_or(Duration::ZERO, |t| PRECISION.duration(t))
    }

    /// Attempts charged so far.
    fn attempts(&self) -> u64 {
        self.allocator
            .attempts(self.lineage)
            .map_or(0, |a| u64::try_from(a.len()).unwrap_or(u64::MAX))
    }

    /// Spends the campaign unit each attempt costs (§46.8: no free retries) and returns the receipt's `resources`.
    /// `stages` names the stage of each attempt, in order.
    fn settle(&self, stages: &[String]) -> Result<Json, String> {
        let attempts = self.attempts();
        if attempts > 0 {
            self.allocator
                .spend_campaign(self.lineage, CampaignEvent::Attempt, attempts)
                .map_err(|e| e.to_string())?;
        }
        super::receipt::resources(&self.allocator, self.lineage, stages)
    }
}

/// The class an attempt is charged under. A transient failure is a failure, whether or not it is retried.
fn judged(attempt: &Attempt) -> AttemptOutcome {
    match attempt {
        Attempt::Transient(_) => AttemptOutcome::Failed,
        Attempt::Done(report) => match report.outcome {
            StageOutcome::Failed { .. } => AttemptOutcome::Failed,
            StageOutcome::Refused { .. } => AttemptOutcome::Refused,
            _ => AttemptOutcome::Completed,
        },
    }
}

struct Ran {
    report: StageReport,
    attempts: u64,
    charged: Duration,
    envelope: Envelope,
    cancelled: Option<String>,
}

fn attempt_stage(
    spec: &JourneySpec,
    stage_name: &str,
    imp: &dyn StageImpl,
    ctx_parts: &CtxParts<'_>,
    max_attempts: u32,
    account: &Account,
) -> Ran {
    let CtxParts {
        bundle,
        inputs,
        values,
        profile,
        corpus,
        rights,
        events,
    } = *ctx_parts;
    let (charged_before, attempts_before) = (account.charged(), account.attempts());
    let ran = |report: StageReport, envelope: Envelope, cancelled: Option<String>| Ran {
        report,
        attempts: account.attempts() - attempts_before,
        charged: account.charged().saturating_sub(charged_before),
        envelope,
        cancelled,
    };
    let mut kind = AttemptKind::First;
    let mut envelope = spec.budget.per_run.meet(RULE_1_1);
    loop {
        let remaining = account.remaining();
        if remaining.is_zero() {
            return ran(
                failed("the journey total wall budget is spent"),
                envelope,
                Some("journey total wall budget spent".into()),
            );
        }
        envelope = Envelope {
            wall: envelope.wall.min(remaining),
            ..envelope
        };
        let share = Share::of_envelope(envelope, PRECISION);
        let outcome = enter(RuntimeConfig::with_profile(runtime_profile()), async |cx| {
            run_judged(
                cx,
                &account.allocator,
                account.lineage,
                kind,
                share,
                judged,
                |cp, _kb| {
                    let mut ctx = StageContext {
                        bundle,
                        inputs,
                        values,
                        checkpoint: cp,
                        profile,
                        corpus,
                        rights,
                        events,
                    };
                    // Only the scheduler can mark a future stage absent. Once an
                    // implementation has run it cannot opt out of evaluation, or
                    // pass its products on as if no attempt had taken place.
                    match imp.run(&mut ctx) {
                        Attempt::Done(StageReport {
                            outcome: StageOutcome::Absent { .. },
                            ..
                        }) => Attempt::Done(failed(&format!(
                            "scheduled stage `{stage_name}` returned Absent"
                        ))),
                        attempt => attempt,
                    }
                },
            )
        });
        kind = AttemptKind::Retry;
        let attempts = account.attempts() - attempts_before;
        if outcome.is_cancelled() {
            let why = format!("stage `{stage_name}` cancelled: {outcome:?}");
            return ran(failed(&why), envelope, Some(why));
        }
        match outcome.into_result() {
            Ok(Attempt::Done(report)) => return ran(report, envelope, None),
            Ok(Attempt::Transient(_)) if attempts < u64::from(max_attempts.max(1)) => {}
            Ok(Attempt::Transient(why)) => {
                let why = format!("transient failure after {attempts} attempts: {why}");
                return ran(failed(&why), envelope, None);
            }
            Err(e) => return ran(failed(&format!("{e:?}")), envelope, None),
        }
    }
}

pub(super) fn failed(error: &str) -> StageReport {
    StageReport {
        outcome: StageOutcome::Failed {
            error: error.to_owned(),
        },
        produced: Vec::new(),
        consumed: Vec::new(),
        spans: Vec::new(),
        colour: None,
        policy: None,
    }
}

/// A stage whose missing inputs were all withheld by producers that refused under an invalidation derived from a
/// registered event refuses with that code, naming the event, the input and the producer (§7.3; INV-WEDGE-03).
/// `None` when any missing input has another cause, or when the producer's refusal is not event-derived.
fn withdrawn_with_producer(
    missing: &[&String],
    producer_of: &BTreeMap<&str, &str>,
    outcomes: &BTreeMap<String, StageOutcome>,
    cfg: &RunConfig,
) -> Option<StageReport> {
    let mut code: Option<&str> = None;
    let mut named = Vec::new();
    for key in missing {
        let producer = producer_of.get(key.as_str())?;
        let StageOutcome::Refused { code: c, decides } = outcomes.get(*producer)? else {
            return None;
        };
        // More than one registered event may derive the same code. Carry
        // forward only a cause the producer actually named.
        let event = cfg.invalidations.iter().find(|i| {
            i.stage == *producer
                && i.downgrade.is_none()
                && i.derives == super::AllowedOutcome::Refused(c.clone())
                && cfg.events.contains(&i.event)
                && decides.contains(&i.event)
        })?;
        if code.is_some_and(|prev| prev != c.as_str()) {
            return None;
        }
        code = Some(c.as_str());
        named.push(format!(
            "input `{key}` from stage `{producer}`, refused {c} under registered invalidation event {}",
            event.event
        ));
    }
    let code = code?;
    Some(StageReport {
        outcome: StageOutcome::Refused {
            code: code.to_owned(),
            decides: format!(
                "withdrawn with its load-bearing input (§7.3; INV-WEDGE-03): {}",
                named.join("; ")
            ),
        },
        produced: Vec::new(),
        consumed: Vec::new(),
        spans: Vec::new(),
        colour: None,
        policy: None,
    })
}

/// A stage whose missing inputs were all withheld by producers that refused with one code refuses with that code, naming
/// each input and its producer, so the receipt shows the cause and not only the gap (§38.8; BD-027.12). `None` when an
/// input is missing for any other reason, or the producers refused with different codes.
fn refused_with_producer(
    missing: &[&String],
    producer_of: &BTreeMap<&str, &str>,
    outcomes: &BTreeMap<String, StageOutcome>,
) -> Option<StageReport> {
    let mut code: Option<&str> = None;
    let mut named = Vec::new();
    for key in missing {
        let producer = producer_of.get(key.as_str())?;
        let StageOutcome::Refused { code: c, .. } = outcomes.get(*producer)? else {
            return None;
        };
        if code.is_some_and(|prev| prev != c.as_str()) {
            return None;
        }
        code = Some(c.as_str());
        named.push(format!("input `{key}` from stage `{producer}`"));
    }
    let code = code?;
    Some(StageReport {
        outcome: StageOutcome::Refused {
            code: code.to_owned(),
            decides: format!(
                "not run: {code} withheld {}; the first stage that refused names what decides it",
                named.join(" and ")
            ),
        },
        produced: Vec::new(),
        consumed: Vec::new(),
        spans: Vec::new(),
        colour: None,
        policy: None,
    })
}

/// Run `spec` from `bundle` with `library` under `cfg`; returns the receipt and per-stage timing.
#[must_use]
pub fn run(
    spec: &JourneySpec,
    bundle: &Bundle,
    library: &Library,
    cfg: &RunConfig,
) -> (JourneyReceipt, Vec<StageTiming>) {
    let spec = &JourneySpec {
        stages: spec
            .stages
            .iter()
            .map(|s| s.for_profile(cfg.profile.as_deref()))
            .collect(),
        ..spec.clone()
    };
    let mut values: BTreeMap<String, Value> = BTreeMap::new();
    let account = Account::open(spec);
    let reserved =
        ProfileReservations::open(&account.allocator, account.lineage, &runtime_profile());
    // The stage of each attempt, in the order the allocator settled them.
    let mut attempted: Vec<String> = Vec::new();
    let mut records = Vec::new();
    let mut timings = Vec::new();
    let mut traces = Vec::new();
    let mut integrity = Vec::new();
    let mut absent = Vec::new();
    let mut properties = BTreeMap::new();
    let mut run_outcome = RunOutcome::Completed;
    // Producer stage of each produced key, and each run stage's outcome, for event-derived propagation.
    let mut producer_of: BTreeMap<&str, &str> = BTreeMap::new();
    let mut outcomes: BTreeMap<String, StageOutcome> = BTreeMap::new();
    for stage in &spec.stages {
        let mut execution = Execution::InProcess;
        let mut envelope = spec.budget.per_run.meet(RULE_1_1);
        let mut attempts = 0u64;
        let mut stage_charged = Duration::ZERO;
        let mut red: Vec<String> = Vec::new();
        // A stage before its first phase is `Absent` whether or not the run was cancelled: it would not have run.
        let report = if let Some(outcome) = stage.absent_at(cfg.phase) {
            absent.push(stage.name.clone());
            StageReport {
                outcome,
                produced: Vec::new(),
                consumed: Vec::new(),
                spans: Vec::new(),
                colour: None,
                policy: None,
            }
        } else if let RunOutcome::Cancelled(_) = run_outcome {
            failed("not run: the run was cancelled")
        } else if let Some(imp) = library.get(&stage.owner_crate, &stage.name) {
            execution = imp.execution();
            let missing: Vec<&String> = stage
                .inputs
                .iter()
                .filter(|k| !values.contains_key(*k) && bundle.file(k).is_none())
                .collect();
            if !missing.is_empty() {
                withdrawn_with_producer(&missing, &producer_of, &outcomes, cfg)
                    .or_else(|| refused_with_producer(&missing, &producer_of, &outcomes))
                    .unwrap_or_else(|| failed(&format!("inputs not available: {missing:?}")))
            } else if !cfg.host.admits(execution) {
                StageReport {
                    outcome: StageOutcome::Refused {
                        code: HOST_UNQUALIFIED.into(),
                        decides: format!(
                            "a {} stage needs a qualified host boundary; {} has none (§46.6 rule 5)",
                            execution.label(),
                            cfg.host.label()
                        ),
                    },
                    produced: Vec::new(),
                    consumed: Vec::new(),
                    spans: Vec::new(),
                    colour: None,
                    policy: None,
                }
            } else {
                let ran = attempt_stage(
                    spec,
                    &stage.name,
                    imp,
                    &CtxParts {
                        bundle,
                        inputs: &stage.inputs,
                        values: &values,
                        profile: cfg.profile.as_deref(),
                        corpus: cfg.corpus.as_deref(),
                        rights: cfg.rights.as_ref(),
                        events: &cfg.events,
                    },
                    cfg.max_attempts,
                    &account,
                );
                attempts = ran.attempts;
                stage_charged = ran.charged;
                envelope = ran.envelope;
                if let Some(why) = ran.cancelled {
                    run_outcome = RunOutcome::Cancelled(why);
                }
                ran.report
            }
        } else {
            failed(&format!(
                "no stage implementation registered for ({}, {})",
                stage.owner_crate, stage.name
            ))
        };
        attempted.extend((0..attempts).map(|_| stage.name.clone()));
        let ran = !matches!(report.outcome, StageOutcome::Absent { .. });
        let mut produced = Vec::new();
        let mut produced_keys = Vec::new();
        for (key, value) in &report.produced {
            if !stage.produces.contains(key) {
                integrity.push(format!(
                    "stage `{}` produced undeclared key `{key}`",
                    stage.name
                ));
            }
            let printable = match value {
                Value::Number { claims_row, .. } => claims_row
                    .as_ref()
                    .is_some_and(|row| cfg.claims_rows.contains(row)),
                Value::Id(_) | Value::Text(_) => true,
            };
            if !printable {
                red.push(format!(
                    "number `{key}` has no fchem-claims.json row (§37.3); withheld"
                ));
            } else {
                properties.insert(key.clone(), value.text().to_owned());
                values.insert(key.clone(), value.clone());
            }
            produced_keys.push(key.clone());
            produced.push(Produced {
                key: key.clone(),
                kind: value.kind().into(),
                value: printable.then(|| value.text().to_owned()),
                claims_row: match value {
                    Value::Number { claims_row, .. } => claims_row.clone(),
                    _ => None,
                },
            });
        }
        // Denial evidence belongs in produced, never in the grant fields.
        if !matches!(report.outcome, StageOutcome::Evaluated)
            && (report.colour.is_some() || report.policy.is_some())
        {
            red.push(
                "a stage without an evaluation cannot carry a claim or admission policy".into(),
            );
        }
        // §56.0: a colour outside the log schema's set is red (and `entry::execute` refuses to log it).
        if let Some(why) = super::ceiling::unknown_colour(report.colour.as_deref()) {
            red.push(why);
        }
        // §37.5: `Verified` (and `Validated…`) only through an admission (BD-067.07's colour arm).
        if let Some(why) = super::ceiling::verified_without_admission(
            report.colour.as_deref(),
            report.policy.as_deref(),
            report.consumed.iter().any(|c| c.krate == "fchem-admit"),
        ) {
            red.push(why);
        }
        // §37.5: no `Validated` at M0, admitted or not (G-WEDGE-00).
        if let Some(why) = super::ceiling::above_phase_ceiling(report.colour.as_deref(), cfg.phase)
        {
            red.push(why);
        }
        if ran && !matches!(report.outcome, StageOutcome::Failed { .. }) {
            let observables = no_stub::observables(&produced_keys, report.outcome.refusal());
            if let Err(finding) = no_stub::check(&stage.name, &stage.inputs, &observables) {
                red.push(finding.to_string());
            }
        }
        let mut verdict = judge_stage(stage, cfg.phase, &report.outcome, &cfg.invalidations);
        if !red.is_empty() && verdict != StageVerdict::Neither {
            let mut reasons = red;
            if let StageVerdict::Red(why) = &verdict {
                reasons.insert(0, why.clone());
            }
            verdict = StageVerdict::Red(reasons.join("; "));
        }
        for key in &stage.produces {
            producer_of
                .entry(key.as_str())
                .or_insert(stage.name.as_str());
        }
        outcomes.insert(stage.name.clone(), report.outcome.clone());
        traces.push(StageTrace {
            stage: stage.name.clone(),
            declared: stage.produces.clone(),
            produced: produced_keys,
            refusal: report.outcome.refusal().map(str::to_owned),
            consumed: report.consumed.clone(),
            spans: report.spans.clone(),
        });
        timings.push(StageTiming {
            stage: stage.name.clone(),
            envelope,
            charged: stage_charged,
        });
        records.push(StageRecord {
            name: stage.name.clone(),
            owner_crate: stage.owner_crate.clone(),
            execution: execution.label().into(),
            outcome: report.outcome,
            verdict,
            produced,
            consumed: report.consumed,
            spans: report.spans,
            attempts,
            charged_ms: u64::try_from(stage_charged.as_millis()).unwrap_or(u64::MAX),
            claim_colour: report.colour,
            admission_policy: report.policy,
        });
    }
    let host_note = if cfg.host.is_qualified() {
        "every stage under the host's hard boundary"
    } else {
        "in-process stages only, cooperative RULE 1.1 envelope (no qualified host boundary)"
    };
    let settled = match &reserved {
        Ok(_) => account.settle(&attempted),
        Err(refused) => Err(refused.to_string()),
    };
    let resources = match settled {
        Ok(resources) => Some(resources),
        Err(why) => {
            integrity.push(format!("the run's charges are not recorded: {why}"));
            None
        }
    };
    let receipt = JourneyReceipt {
        journey: spec.id.clone(),
        profile: cfg.profile.clone(),
        spec_hash: hex(&spec.spec_hash.0),
        git_rev: cfg.git_rev.clone(),
        toolchain: cfg.toolchain.clone(),
        phase: cfg.phase.as_str().into(),
        host: cfg.host.label(),
        execution: host_note.into(),
        stages: records,
        crates_linked: cfg.crates_linked.clone(),
        crates_exercised: reach::crates_exercised(&traces),
        properties,
        budget_used: BudgetUsed {
            wall_ms: u64::try_from(account.charged().as_millis()).unwrap_or(u64::MAX),
            attempts: account.attempts(),
            retries_charged: spec.budget.retries_charged,
            total_wall_s: spec.budget.journey_total.wall.as_secs(),
        },
        resources,
        verdicts: Vec::new(),
        null_margins: Vec::new(),
        passport: None,
        contexts: Vec::new(),
        invalidations: cfg.invalidations.clone(),
        integrity: if integrity.is_empty() {
            IntegrityStatus::Pass
        } else {
            IntegrityStatus::Fail(integrity)
        },
        coverage: if absent.is_empty() {
            Coverage::Complete
        } else {
            Coverage::Gap(absent)
        },
        replay: Vec::new(),
        run_outcome,
    };
    (receipt, timings)
}
