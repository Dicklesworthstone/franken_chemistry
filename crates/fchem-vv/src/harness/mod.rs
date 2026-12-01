//! The liveness harness (BD-058.04; plan §48.2, §48.10 CGR-06; INV-VV-01; RISK-18).
//!
//! For every registered gate arm: the planted test exists, is not `#[ignore]`d and fails the gate; the honest control
//! passes. A planted arm that passes, an ignored or missing planted test, a failing honest control, and
//! `NotApplicable` on either arm each turn the gate red, and a row whose battery holds a red gate is `ungated` with no
//! manual step. An arm that never ran is `PENDING`, never live: nothing goes green before its oracle runs (§50.0). An
//! arm whose gate has no planted defect in the plan is listed and never counted live.
//!
//! Evidence comes from three places, combined by [`Observer`]: the static source scan ([`source`]: deleted, renamed or
//! ignored tests), a captured libtest run ([`libtest`]: what passed, failed or was ignored), and in-process audit
//! verdicts (a gate's own [`ChemAudit`] on the arm's state). A stochastic gate's seeded fixtures run here only as
//! code-path checks; its OC envelope is BD-505's (CGR-80).

pub mod libtest;
pub mod log;
pub mod source;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use crate::gauntlet::{AuditVerdict, ChemAudit, FixtureRef, GateId, StateView};
use crate::planted::{LivenessPair, PlantedArm, Registry};
use libtest::{Capture, TestOutcome};
use source::SourceState;

/// What was observed for one arm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ArmEvidence {
    /// A registered test's libtest result. A planted test passes when its gate catches the defect; an honest test
    /// passes when its gate passes honest code.
    Test(TestOutcome),
    /// The gate's in-process verdict on the arm's state.
    Verdict(AuditVerdict),
    /// Not run (a desk check, or a crate absent from the capture): `PENDING`.
    NotRun,
}

/// The planted arm's result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PlantedResult {
    /// The gate failed the planted defect (live direction).
    Caught,
    /// The planted defect passed the gate (PD-57's second form).
    Escaped,
    /// The planted test is `#[ignore]`d (PD-57's first form).
    Ignored,
    /// The planted test is missing.
    Missing,
    /// The gate said `NotApplicable`: not a catch.
    NotApplicable,
    /// Not run.
    NotRun,
}

/// The honest arm's result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HonestResult {
    /// The gate passed honest code.
    Passed,
    /// The gate failed honest code.
    Failed,
    /// The honest test is `#[ignore]`d.
    Ignored,
    /// The honest test is missing.
    Missing,
    /// The gate said `NotApplicable`: not a pass.
    NotApplicable,
    /// Not run.
    NotRun,
}

/// Classify the planted arm.
#[must_use]
pub fn classify_planted(ev: ArmEvidence) -> PlantedResult {
    match ev {
        ArmEvidence::Test(TestOutcome::Passed)
        | ArmEvidence::Verdict(AuditVerdict::Fail { .. }) => PlantedResult::Caught,
        ArmEvidence::Test(TestOutcome::Failed) | ArmEvidence::Verdict(AuditVerdict::Pass) => {
            PlantedResult::Escaped
        }
        ArmEvidence::Test(TestOutcome::Ignored) => PlantedResult::Ignored,
        ArmEvidence::Test(TestOutcome::Missing) => PlantedResult::Missing,
        ArmEvidence::Verdict(AuditVerdict::NotApplicable { .. }) => PlantedResult::NotApplicable,
        ArmEvidence::NotRun => PlantedResult::NotRun,
    }
}

/// Classify the honest arm.
#[must_use]
pub fn classify_honest(ev: ArmEvidence) -> HonestResult {
    match ev {
        ArmEvidence::Test(TestOutcome::Passed) | ArmEvidence::Verdict(AuditVerdict::Pass) => {
            HonestResult::Passed
        }
        ArmEvidence::Test(TestOutcome::Failed)
        | ArmEvidence::Verdict(AuditVerdict::Fail { .. }) => HonestResult::Failed,
        ArmEvidence::Test(TestOutcome::Ignored) => HonestResult::Ignored,
        ArmEvidence::Test(TestOutcome::Missing) => HonestResult::Missing,
        ArmEvidence::Verdict(AuditVerdict::NotApplicable { .. }) => HonestResult::NotApplicable,
        ArmEvidence::NotRun => HonestResult::NotRun,
    }
}

/// Why a gate arm is red.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RedReason {
    /// The planted defect passed the gate.
    PlantedPassed,
    /// The planted test is ignored.
    PlantedIgnored,
    /// The planted test is missing.
    PlantedMissing,
    /// The gate said `NotApplicable` to the planted defect.
    PlantedNotApplicable,
    /// The honest control failed.
    HonestFailed,
    /// The honest test is ignored.
    HonestIgnored,
    /// The honest test is missing.
    HonestMissing,
    /// The gate said `NotApplicable` to honest code: not a pass.
    HonestNotApplicable,
}

impl RedReason {
    /// Stable slug.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            RedReason::PlantedPassed => "planted-passed",
            RedReason::PlantedIgnored => "planted-ignored",
            RedReason::PlantedMissing => "planted-missing",
            RedReason::PlantedNotApplicable => "planted-not-applicable",
            RedReason::HonestFailed => "honest-failed",
            RedReason::HonestIgnored => "honest-ignored",
            RedReason::HonestMissing => "honest-missing",
            RedReason::HonestNotApplicable => "honest-not-applicable",
        }
    }
}

/// One arm's (or gate's) liveness state.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PairState {
    /// Planted caught and honest passed.
    Live,
    /// At least one liveness condition failed.
    Red(Vec<RedReason>),
    /// Something did not run, and nothing is red.
    Pending,
    /// The plan gives the arm no planted defect: listed, never live.
    NotLive,
}

impl PairState {
    /// `PASS` (live), `FAIL` (red) or `PENDING` (pending, not live).
    #[must_use]
    pub const fn outcome(&self) -> &'static str {
        match self {
            PairState::Live => "PASS",
            PairState::Red(_) => "FAIL",
            PairState::Pending | PairState::NotLive => "PENDING",
        }
    }

    /// True only for `Live`.
    #[must_use]
    pub const fn is_live(&self) -> bool {
        matches!(self, PairState::Live)
    }
}

/// Judge one arm from its two results.
#[must_use]
pub fn judge(planted: PlantedResult, honest: HonestResult) -> PairState {
    let mut red = Vec::new();
    match planted {
        PlantedResult::Escaped => red.push(RedReason::PlantedPassed),
        PlantedResult::Ignored => red.push(RedReason::PlantedIgnored),
        PlantedResult::Missing => red.push(RedReason::PlantedMissing),
        PlantedResult::NotApplicable => red.push(RedReason::PlantedNotApplicable),
        PlantedResult::Caught | PlantedResult::NotRun => {}
    }
    match honest {
        HonestResult::Failed => red.push(RedReason::HonestFailed),
        HonestResult::Ignored => red.push(RedReason::HonestIgnored),
        HonestResult::Missing => red.push(RedReason::HonestMissing),
        HonestResult::NotApplicable => red.push(RedReason::HonestNotApplicable),
        HonestResult::Passed | HonestResult::NotRun => {}
    }
    if !red.is_empty() {
        PairState::Red(red)
    } else if planted == PlantedResult::NotRun || honest == HonestResult::NotRun {
        PairState::Pending
    } else {
        PairState::Live
    }
}

/// The two observed arms of one gate arm: the state G-VV-CGR-06 audits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmPair {
    /// The planted arm's evidence.
    pub planted: ArmEvidence,
    /// The honest arm's evidence.
    pub honest: ArmEvidence,
}

impl ArmPair {
    /// The arm's state.
    #[must_use]
    pub fn state(&self) -> PairState {
        judge(classify_planted(self.planted), classify_honest(self.honest))
    }
}

/// G-VV-CGR-06 as a gate: an observed arm pair passes when it is live. Residual = the number of violated liveness
/// conditions, against the exact bound 0 from `fchem-gate-tolerances.toml`. A pending pair is `NotApplicable`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LivenessRule {
    bound: f64,
}

impl LivenessRule {
    /// The rule with the `G-VV-CGR-06` entry's bound.
    pub fn from_tolerances(
        tol: &crate::gauntlet::tolerances::ToleranceFile,
    ) -> Result<LivenessRule, String> {
        tol.get(&crate::gauntlet::tolerances::TolKey::gate(
            GateId::G_VV_CGR_06,
        ))
        .map(|e| LivenessRule { bound: e.bound() })
        .ok_or_else(|| "no G-VV-CGR-06 tolerance entry".to_owned())
    }
}

impl ChemAudit for LivenessRule {
    fn audit(&self, s: &StateView) -> AuditVerdict {
        let StateView::Arms(pair) = s else {
            return AuditVerdict::NotApplicable {
                reason: "G-VV-CGR-06 audits an observed arm pair",
            };
        };
        match pair.state() {
            PairState::Live => AuditVerdict::Pass,
            PairState::Red(reasons)
                if crate::gauntlet::exceeds(reasons.len() as f64, self.bound) =>
            {
                AuditVerdict::Fail {
                    gate: GateId::G_VV_CGR_06,
                    residual: reasons.len() as f64,
                    bound: self.bound,
                }
            }
            PairState::Red(_) => AuditVerdict::NotApplicable {
                reason: "a red arm within the bound cannot occur for an exact bound",
            },
            PairState::Pending => AuditVerdict::NotApplicable {
                reason: "an arm did not run (PENDING, never PASS)",
            },
            PairState::NotLive => AuditVerdict::NotApplicable {
                reason: "no planted defect in the plan",
            },
        }
    }
}

/// Where arm evidence comes from.
#[derive(Debug, Clone, Default)]
pub struct Observer {
    /// The workspace `crates/` directory, for the static source scan (`<root>/<krate>/<file>`).
    pub source_root: Option<PathBuf>,
    /// Source texts supplied directly, keyed `(krate, file)`; they take precedence over `source_root`.
    pub sources: BTreeMap<(String, String), String>,
    /// A captured libtest run.
    pub capture: Option<Capture>,
    /// In-process verdicts keyed by fixture.
    pub verdicts: BTreeMap<FixtureRef, AuditVerdict>,
}

impl Observer {
    fn source_text(&self, f: &FixtureRef) -> Option<String> {
        if let Some(t) = self.sources.get(&(f.krate.to_owned(), f.file.to_owned())) {
            return Some(t.clone());
        }
        let root = self.source_root.as_ref()?;
        // A crate directory that exists with the file absent means the file was deleted: an empty text, so the test
        // reads as missing. No crate directory means the scan cannot speak.
        let dir = root.join(f.krate);
        if !dir.is_dir() {
            return None;
        }
        Some(std::fs::read_to_string(dir.join(f.file)).unwrap_or_default())
    }

    /// The static source state of `f`, if a source is available.
    #[must_use]
    pub fn source_state(&self, f: &FixtureRef) -> Option<SourceState> {
        self.source_text(f)
            .map(|text| source::scan_test_fn(&text, f.fn_name()))
    }

    /// The combined evidence for `f`: a deleted, renamed, non-test or ignored function in source wins; then an
    /// in-process verdict; then the capture; else not run.
    #[must_use]
    pub fn evidence(&self, f: &FixtureRef) -> ArmEvidence {
        match self.source_state(f) {
            Some(SourceState::Missing | SourceState::NotATest) => {
                return ArmEvidence::Test(TestOutcome::Missing);
            }
            Some(SourceState::Ignored) => return ArmEvidence::Test(TestOutcome::Ignored),
            Some(SourceState::Present) | None => {}
        }
        if let Some(v) = self.verdicts.get(f) {
            return ArmEvidence::Verdict(*v);
        }
        match self.capture.as_ref().and_then(|c| c.outcome(f)) {
            Some(o) => ArmEvidence::Test(o),
            None => ArmEvidence::NotRun,
        }
    }
}

/// One evaluated arm.
#[derive(Debug, Clone, PartialEq)]
pub struct PairReport {
    /// The registered pair.
    pub pair: LivenessPair,
    /// Planted evidence (`NotRun` for a `NoneInPlan` arm).
    pub planted: ArmEvidence,
    /// Honest evidence.
    pub honest: ArmEvidence,
    /// The arm's state.
    pub state: PairState,
}

/// A row's state (CGR-06): `Gated` only when every gate of its battery is live.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowState {
    /// Every battery gate is live.
    Gated,
    /// At least one battery gate is not live; each is named with its state.
    Ungated(Vec<(GateId, PairState)>),
}

/// A row and the gates of its battery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The row id.
    pub id: String,
    /// Its battery.
    pub battery: BTreeSet<GateId>,
}

/// One harness run over a registry.
#[derive(Debug, Clone, PartialEq)]
pub struct Evaluation {
    /// Every arm, in registry order.
    pub arms: Vec<PairReport>,
}

impl Evaluation {
    /// Run every registered arm through `observer`.
    #[must_use]
    pub fn run(registry: &Registry, observer: &Observer) -> Evaluation {
        let arms = registry
            .pairs()
            .iter()
            .map(|pair| {
                let honest = observer.evidence(&pair.honest);
                let (planted, state) = match pair.planted {
                    PlantedArm::NoneInPlan { .. } => (ArmEvidence::NotRun, PairState::NotLive),
                    PlantedArm::Defect { test, .. } | PlantedArm::Described { test, .. } => {
                        let planted = observer.evidence(&test);
                        (planted, ArmPair { planted, honest }.state())
                    }
                };
                PairReport {
                    pair: *pair,
                    planted,
                    honest,
                    state,
                }
            })
            .collect();
        Evaluation { arms }
    }

    /// Each gate's state: red if any arm is red (reasons merged); else pending if any arm is pending; else not-live if
    /// no arm can be live; else live.
    #[must_use]
    pub fn gate_states(&self) -> BTreeMap<GateId, PairState> {
        let mut by_gate: BTreeMap<GateId, Vec<&PairState>> = BTreeMap::new();
        for a in &self.arms {
            by_gate.entry(a.pair.gate).or_default().push(&a.state);
        }
        by_gate
            .into_iter()
            .map(|(g, states)| {
                let mut reasons: Vec<RedReason> = states
                    .iter()
                    .filter_map(|s| match s {
                        PairState::Red(r) => Some(r.clone()),
                        _ => None,
                    })
                    .flatten()
                    .collect();
                reasons.sort();
                reasons.dedup();
                let state = if !reasons.is_empty() {
                    PairState::Red(reasons)
                } else if states.iter().any(|s| **s == PairState::Pending) {
                    PairState::Pending
                } else if states.iter().all(|s| **s == PairState::NotLive) {
                    PairState::NotLive
                } else {
                    PairState::Live
                };
                (g, state)
            })
            .collect()
    }

    /// The row's state: `Ungated` names every battery gate that is not live, including a gate with no registered arm
    /// (reported as `Pending`).
    #[must_use]
    pub fn row_state(&self, row: &Row) -> RowState {
        let gates = self.gate_states();
        let not_live: Vec<(GateId, PairState)> = row
            .battery
            .iter()
            .filter_map(|g| match gates.get(g) {
                Some(PairState::Live) => None,
                Some(s) => Some((*g, s.clone())),
                None => Some((*g, PairState::Pending)),
            })
            .collect();
        if not_live.is_empty() {
            RowState::Gated
        } else {
            RowState::Ungated(not_live)
        }
    }

    /// True when every arm that can be live is live.
    #[must_use]
    pub fn all_live(&self) -> bool {
        self.arms
            .iter()
            .all(|a| a.state.is_live() || a.state == PairState::NotLive)
    }
}

/// A label for evidence in logs.
#[must_use]
pub fn evidence_label(ev: &ArmEvidence) -> String {
    match ev {
        ArmEvidence::Test(o) => format!("test:{}", o.label()),
        ArmEvidence::Verdict(v) => format!("verdict:{}", v.label()),
        ArmEvidence::NotRun => "not-run".to_owned(),
    }
}
