//! Journey types and outcome rules (BD-064.01; plan §37.1–§37.3, INV-WEDGE-03, -05, -06).
//!
//! A journey is the thinnest complete path through every product crate on a flagship's route, and the unit of
//! progress (§37.1). This module holds the M0 types the `xtask journey` runner and the `journeys` test target share
//! (the M1 `fchem-gym` harness owns them later) and the outcome rules:
//!
//! - a stage's typed outcome is green when the journey file allows it at the current phase, or a registered
//!   invalidation event derives it (INV-WEDGE-03); any other typed outcome is red;
//! - `Absent` (a stage before its `first_phase`) is neither green nor red: not run, not counted;
//! - `Failed` is red, and so is a cancelled run (`RunOutcome::Cancelled`), which still writes its receipt;
//! - integrity and coverage are reported separately, and only `IntegrityStatus::Fail` turns the journey red.
//!
//! No crate, module, type or feature here names a flagship (INV-WEDGE-01): flagship specifics are data under
//! `data/journeys/`. Verdicts, null margins and the passport need `fchem-arena` (M1); at M0 the receipt carries
//! them empty, so a green journey here is a green path, never a scientific verdict (INV-WEDGE-06).

pub mod bundle;
pub mod cards;
pub mod ceiling;
pub mod durability_refusal;
pub mod entry;
pub mod identity;
pub mod invalidation;
pub mod latent;
pub mod ledger;
pub mod no_stub;
pub mod ratchet;
pub mod reach;
pub mod receipt;
pub mod recipe;
pub mod runner;
pub mod spec;
pub mod stages;
pub mod stoichiometry;

use std::collections::BTreeMap;
use std::fmt;

/// A milestone phase, `M0`…`M6` (§54).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Phase {
    /// M0.
    M0,
    /// M1.
    M1,
    /// M2.
    M2,
    /// M3.
    M3,
    /// M4.
    M4,
    /// M5.
    M5,
    /// M6.
    M6,
}

impl Phase {
    /// Every phase in order.
    pub const ALL: [Phase; 7] = [
        Phase::M0,
        Phase::M1,
        Phase::M2,
        Phase::M3,
        Phase::M4,
        Phase::M5,
        Phase::M6,
    ];

    /// Parse `M0`…`M6` exactly.
    #[must_use]
    pub fn parse(text: &str) -> Option<Phase> {
        Phase::ALL.into_iter().find(|p| p.as_str() == text)
    }

    /// `M0`…`M6`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Phase::M0 => "M0",
            Phase::M1 => "M1",
            Phase::M2 => "M2",
            Phase::M3 => "M3",
            Phase::M4 => "M4",
            Phase::M5 => "M5",
            Phase::M6 => "M6",
        }
    }
}

impl fmt::Display for Phase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// An outcome a journey file allows for a stage at a phase (BD-018.02's `allowed` grammar).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AllowedOutcome {
    /// `Evaluated`.
    Evaluated,
    /// `Refused(<FCHEM code>)`: only that code.
    Refused(String),
    /// `Indeterminate`.
    Indeterminate,
}

impl AllowedOutcome {
    /// Parse `Evaluated`, `Indeterminate` or `Refused(FCHEM-<AREA>-<CODE>)`.
    #[must_use]
    pub fn parse(text: &str) -> Option<AllowedOutcome> {
        match text {
            "Evaluated" => Some(AllowedOutcome::Evaluated),
            "Indeterminate" => Some(AllowedOutcome::Indeterminate),
            _ => text
                .strip_prefix("Refused(")
                .and_then(|r| r.strip_suffix(')'))
                .filter(|code| is_refusal_code(code))
                .map(|code| AllowedOutcome::Refused(code.to_owned())),
        }
    }
}

impl fmt::Display for AllowedOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AllowedOutcome::Evaluated => f.write_str("Evaluated"),
            AllowedOutcome::Refused(code) => write!(f, "Refused({code})"),
            AllowedOutcome::Indeterminate => f.write_str("Indeterminate"),
        }
    }
}

/// True for `FCHEM-<AREA>-<CODE>` with an upper-case area and an upper-case, digit and single-dash code.
#[must_use]
pub fn is_refusal_code(code: &str) -> bool {
    let Some((area, rest)) = code.strip_prefix("FCHEM-").and_then(|r| r.split_once('-')) else {
        return false;
    };
    let word = |w: &str| {
        !w.is_empty()
            && w.split('-').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
            })
    };
    word(area) && !area.contains('-') && word(rest)
}

/// One stage of a journey (§37.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneyStage {
    /// Stage name, unique within the journey.
    pub name: String,
    /// The crate whose public operations the stage runs (it has a creation-schedule row, §44).
    pub owner_crate: String,
    /// The first phase at which the stage runs; before it the stage is `Absent`.
    pub first_phase: Phase,
    /// Input keys: journey files or earlier stages' produced keys.
    pub inputs: Vec<String>,
    /// The keys the stage may produce.
    pub produces: Vec<String>,
    /// Allowed outcomes per phase.
    pub allowed: BTreeMap<Phase, Vec<AllowedOutcome>>,
    /// Refusals one named profile may also end in, per phase (§38.8; BD-027.12). No other profile gains them.
    pub profile_refusals: BTreeMap<String, BTreeMap<Phase, Vec<AllowedOutcome>>>,
    /// A known-answer fixture id, if any.
    pub known_answer: Option<String>,
}

impl JourneyStage {
    /// The outcomes allowed at `phase` (empty when the file names none for that phase).
    #[must_use]
    pub fn allowed_at(&self, phase: Phase) -> &[AllowedOutcome] {
        self.allowed.get(&phase).map_or(&[], Vec::as_slice)
    }

    /// The stage as `profile` runs it: `allowed` also holds that profile's own refusals. A stage nobody resolved is
    /// judged without them, so forgetting this call is stricter, never looser.
    #[must_use]
    pub fn for_profile(&self, profile: Option<&str>) -> JourneyStage {
        let mut stage = self.clone();
        if let Some(own) = profile.and_then(|p| self.profile_refusals.get(p)) {
            for (phase, refusals) in own {
                stage
                    .allowed
                    .entry(*phase)
                    .or_default()
                    .extend(refusals.iter().cloned());
            }
        }
        stage
    }

    /// `Some(Absent)` when `phase` precedes the stage's `first_phase`: the stage is not run.
    #[must_use]
    pub fn absent_at(&self, phase: Phase) -> Option<StageOutcome> {
        (phase < self.first_phase).then(|| StageOutcome::Absent {
            crate_name: self.owner_crate.clone(),
        })
    }
}

/// A stage's typed outcome (§37.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageOutcome {
    /// The stage ran and produced its quantities.
    Evaluated,
    /// The stage refused with a typed code; `decides` says what the refusal decides.
    Refused {
        /// The canonical code.
        code: String,
        /// What the refusal decides.
        decides: String,
    },
    /// The stage could not decide; `flipping` names the inputs that would flip it.
    Indeterminate {
        /// Inputs that would decide it.
        flipping: Vec<String>,
    },
    /// Not run before the stage's first phase: neither green nor red.
    Absent {
        /// The owner crate.
        crate_name: String,
    },
    /// The stage failed: red.
    Failed {
        /// What failed.
        error: String,
    },
}

impl StageOutcome {
    /// The §56.0 `outcome` label.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            StageOutcome::Evaluated => "Evaluated",
            StageOutcome::Refused { .. } => "Refused",
            StageOutcome::Indeterminate { .. } => "Indeterminate",
            StageOutcome::Absent { .. } => "Absent",
            StageOutcome::Failed { .. } => "Failed",
        }
    }

    /// The allowed-set entry this outcome matches, or `None` for `Absent` and `Failed` (never allowable).
    #[must_use]
    pub fn as_allowed(&self) -> Option<AllowedOutcome> {
        match self {
            StageOutcome::Evaluated => Some(AllowedOutcome::Evaluated),
            StageOutcome::Refused { code, .. } => Some(AllowedOutcome::Refused(code.clone())),
            StageOutcome::Indeterminate { .. } => Some(AllowedOutcome::Indeterminate),
            StageOutcome::Absent { .. } | StageOutcome::Failed { .. } => None,
        }
    }

    /// The refusal code, if any.
    #[must_use]
    pub fn refusal(&self) -> Option<&str> {
        match self {
            StageOutcome::Refused { code, .. } => Some(code),
            _ => None,
        }
    }
}

/// A registered invalidation event that derives an outcome for a stage (INV-WEDGE-03): a derived refusal is then
/// green although the journey file does not list it. No other unlisted outcome is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalidation {
    /// The stage it applies to.
    pub stage: String,
    /// The registered event id.
    pub event: String,
    /// The outcome it derives.
    pub derives: AllowedOutcome,
    /// For a derived downgrade (BD-068.07): the colour the stage's output is lowered to while it still evaluates
    /// (`derives` is then `Evaluated`); `None` for a derived refusal or outcome.
    pub downgrade: Option<String>,
}

/// A stage's colour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageVerdict {
    /// Allowed (or derived by an invalidation event).
    Green,
    /// Not allowed, failed, cancelled, or a journey rule broken; the reason.
    Red(String),
    /// `Absent`: neither.
    Neither,
}

impl StageVerdict {
    /// `green`, `red` or `neither`.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            StageVerdict::Green => "green",
            StageVerdict::Red(_) => "red",
            StageVerdict::Neither => "neither",
        }
    }
}

/// The outcome rule for one stage at `phase` (§37.1, §37.2, INV-WEDGE-03).
#[must_use]
pub fn judge_stage(
    stage: &JourneyStage,
    phase: Phase,
    outcome: &StageOutcome,
    invalidations: &[Invalidation],
) -> StageVerdict {
    match outcome {
        StageOutcome::Absent { .. } => StageVerdict::Neither,
        StageOutcome::Failed { error } => StageVerdict::Red(format!("failed: {error}")),
        _ => {
            let Some(seen) = outcome.as_allowed() else {
                return StageVerdict::Red("unclassifiable outcome".into());
            };
            // A withdrawal may require an otherwise unexpected refusal.
            // A downgrade only lowers the colour of an allowed evaluation.
            let withdrawal = matches!(seen, AllowedOutcome::Refused(_))
                && invalidations
                    .iter()
                    .any(|i| i.stage == stage.name && i.derives == seen && i.downgrade.is_none());
            if stage.allowed_at(phase).contains(&seen) || withdrawal {
                StageVerdict::Green
            } else {
                StageVerdict::Red(format!("{seen} is outside the allowed set at {phase}"))
            }
        }
    }
}

/// Whether the receipt's own evidence holds together (§37.2; R7 review). Only `Fail` turns a journey red.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntegrityStatus {
    /// Consistent.
    Pass,
    /// Inconsistent: the reasons.
    Fail(Vec<String>),
}

/// Which stages ran at this phase. A gap is reported, never red.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Coverage {
    /// Every stage ran.
    Complete,
    /// These stages were `Absent`.
    Gap(Vec<String>),
}

/// How the run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunOutcome {
    /// Every stage was attempted.
    Completed,
    /// Cancelled (deadline, budget or parent): drained, finalised, receipt written, red.
    Cancelled(String),
}

/// A journey's colour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JourneyVerdict {
    /// No red stage, integrity holds, not cancelled, and at least one stage green.
    Green,
    /// The reasons.
    Red(Vec<String>),
    /// Nothing ran (every stage `Absent`) and nothing is red.
    Neither,
}

impl JourneyVerdict {
    /// `green`, `red` or `neither`.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            JourneyVerdict::Green => "green",
            JourneyVerdict::Red(_) => "red",
            JourneyVerdict::Neither => "neither",
        }
    }
}

/// Fold stage verdicts, integrity and the run outcome. Coverage is not an argument: a gap is never red.
#[must_use]
pub fn journey_verdict(
    stages: &[(String, StageVerdict)],
    integrity: &IntegrityStatus,
    run: &RunOutcome,
) -> JourneyVerdict {
    let mut red: Vec<String> = stages
        .iter()
        .filter_map(|(name, v)| match v {
            StageVerdict::Red(why) => Some(format!("{name}: {why}")),
            _ => None,
        })
        .collect();
    if let IntegrityStatus::Fail(reasons) = integrity {
        red.extend(reasons.iter().map(|r| format!("integrity: {r}")));
    }
    if let RunOutcome::Cancelled(why) = run {
        red.push(format!("cancelled: {why}"));
    }
    if !red.is_empty() {
        JourneyVerdict::Red(red)
    } else if stages.iter().any(|(_, v)| *v == StageVerdict::Green) {
        JourneyVerdict::Green
    } else {
        JourneyVerdict::Neither
    }
}
