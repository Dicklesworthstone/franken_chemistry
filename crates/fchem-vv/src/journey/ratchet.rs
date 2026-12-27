//! The outcome ratchet (BD-068.07; §37.2 INV-WEDGE-03; R6X review, R02; R7 review).
//!
//! INV-WEDGE-03: for an unchanged evaluation context, a stage that has evaluated keeps evaluating, and a regression
//! cannot hide behind an honest-looking refusal. A **registered invalidation event** ([`super::invalidation`]), never
//! a free-text "evidence changed" label, changes the expected outcome of every stage in its dependency closure to the
//! refusal or downgrade the event derives; those stages' expectations are derived from the event. The receipt then
//! reports **integrity** (pass only when every affected stage withdraws or downgrades as derived; fail while any
//! still emits the former grant) and **evaluation coverage** (the share of scheduled evaluations that evaluate), which
//! falls and is reported, never red. Only an integrity `Fail` turns the journey red, and a required withdrawal is never
//! a regression.
//!
//! - [`contexts`]: a stage's evaluation context is BLAKE3 over its scope (journey, stage, owner crate, phase,
//!   profile), its input identities (a journey file's digest) and evidence lineage (an earlier stage's context, for a
//!   produced key), its admission state (the `fchem-admit` policy fingerprint and the registered events whose closure
//!   holds the stage) and the provider contract it reads (its owner crate's `CONTRACT.md` digest, supplied by the
//!   caller in [`ContextBasis`]).
//! - [`derive`]: an event's roots are the stages that produced its target value (an admission receipt id) or read a
//!   journey file whose digest is its target; its dependency closure is every stage reachable from them through
//!   produced keys ([`StageGraph::closure`]). `superseded` is recorded provenance and never widens the closure.
//! - [`apply`]: fills `contexts`, replaces `invalidations` with those the registered events derive (a runner-supplied
//!   invalidation no registered event derives, a free-text label among them, is dropped and reported, and a stage it
//!   had greened turns red), marks a regression (a stage that evaluated in the baseline, under an unchanged or
//!   unrecorded context, and does not now, with no event behind it) red, and adds the derivation's integrity
//!   failures. It never greens a stage the runner judged red.
//!
//! Out of scope (BD-068.07): the §29.7 dependency closure for claims, grants and decisions beyond journey stages. The
//! CI wiring is [`super::ledger`] (BD-068.01): `xtask journey run` loads the register and the baseline receipt, and
//! `cargo xtask ci` runs every `EveryMerge` journey that way.
//! Green does NOT prove an event's attribution (a recorded attribution, never an authenticated signature;
//! OPEN-OWN-100), that a context digest covers every input a stage actually reads (it covers the declared inputs and
//! the owner contract only), or anything about a formulation's performance.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;

use super::bundle::Bundle;
use super::invalidation::{Derivation, EventRegister};
use super::receipt::{ContextEntry, EvaluationCoverage, JourneyReceipt, StageRecord};
use super::{
    AllowedOutcome, IntegrityStatus, Invalidation, JourneyStage, Phase, StageOutcome, StageVerdict,
    judge_stage,
};

/// The context record's schema line.
pub const CONTEXT_SCHEMA: &str = "fchem.stage-context.v1";

/// Which stage consumes which: built from the journey's declared inputs and produced keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageGraph {
    order: Vec<String>,
    consumers: BTreeMap<String, BTreeSet<String>>,
}

impl StageGraph {
    /// The graph of `stages`: an edge `p -> s` when `s` declares an input key that `p` (another stage) produces.
    #[must_use]
    pub fn from_stages(stages: &[JourneyStage]) -> StageGraph {
        let mut consumers: BTreeMap<String, BTreeSet<String>> = stages
            .iter()
            .map(|s| (s.name.clone(), BTreeSet::new()))
            .collect();
        for consumer in stages {
            for producer in stages {
                if producer.name != consumer.name
                    && consumer
                        .inputs
                        .iter()
                        .any(|k| producer.produces.contains(k))
                    && let Some(set) = consumers.get_mut(&producer.name)
                {
                    set.insert(consumer.name.clone());
                }
            }
        }
        StageGraph {
            order: stages.iter().map(|s| s.name.clone()).collect(),
            consumers,
        }
    }

    /// The stages that directly consume `stage`'s produced keys.
    #[must_use]
    pub fn consumers(&self, stage: &str) -> Option<&BTreeSet<String>> {
        self.consumers.get(stage)
    }

    /// The dependency closure of `roots`: the roots and every stage reachable from them (unknown roots are ignored).
    #[must_use]
    pub fn closure(&self, roots: &BTreeSet<String>) -> BTreeSet<String> {
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut queue: VecDeque<&String> = roots
            .iter()
            .filter(|r| self.consumers.contains_key(*r))
            .collect();
        while let Some(stage) = queue.pop_front() {
            if seen.insert(stage.clone()) {
                queue.extend(self.consumers[stage].iter());
            }
        }
        seen
    }

    /// Stage names in journey order.
    #[must_use]
    pub fn order(&self) -> &[String] {
        &self.order
    }
}

/// What one registered event derives for this journey.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Derived {
    /// The event id.
    pub event: String,
    /// What it derives.
    pub derivation: Derivation,
    /// The stages that produced its target or read it as a journey file.
    pub roots: BTreeSet<String>,
    /// The dependency closure of the roots.
    pub closure: BTreeSet<String>,
}

fn file_digest(bytes: &[u8]) -> String {
    format!("b3:{}", fs_blake3::hash_bytes(bytes).to_hex())
}

/// The events of `register` that touch this journey, with their roots and closures. `records` are the stage records of
/// the run whose produced values an event's target names.
#[must_use]
pub fn derive(
    stages: &[JourneyStage],
    bundle: &Bundle,
    records: &[StageRecord],
    register: &EventRegister,
) -> Vec<Derived> {
    derive_runs(stages, bundle, records, &[], register)
}

// Baseline records preserve a withdrawal even after the producer stops
// emitting the ID. Current records catch targets first encountered on replay.
// One pass over the register gives each event a single union of roots.
fn derive_runs(
    stages: &[JourneyStage],
    bundle: &Bundle,
    records: &[StageRecord],
    current: &[StageRecord],
    register: &EventRegister,
) -> Vec<Derived> {
    let graph = StageGraph::from_stages(stages);
    let mut out = Vec::new();
    for (id, event) in register.events() {
        let mut roots = BTreeSet::new();
        for stage in stages {
            // A rendered number or label can have the same text as a target.
            // Only identifiers carry the identity the event withdraws.
            let produced_it = records.iter().chain(current).any(|r| {
                r.name == stage.name
                    && r.produced.iter().any(|p| {
                        p.kind == "id" && p.value.as_deref() == Some(event.target.as_str())
                    })
            });
            let reads_it = stage
                .inputs
                .iter()
                .filter_map(|k| bundle.file(k))
                .any(|bytes| file_digest(bytes) == event.target);
            if produced_it || reads_it {
                roots.insert(stage.name.clone());
            }
        }
        if roots.is_empty() {
            continue;
        }
        out.push(Derived {
            event: id.to_owned(),
            derivation: event.derives.clone(),
            closure: graph.closure(&roots),
            roots,
        });
    }
    out
}

/// The receipt invalidations `derived` implies: one per stage in each event's closure, in journey order.
#[must_use]
pub fn invalidations(stages: &[JourneyStage], derived: &[Derived]) -> Vec<Invalidation> {
    let mut out = Vec::new();
    for stage in stages {
        for d in derived.iter().filter(|d| d.closure.contains(&stage.name)) {
            out.push(match &d.derivation {
                Derivation::Refuse(code) => Invalidation {
                    stage: stage.name.clone(),
                    event: d.event.clone(),
                    derives: AllowedOutcome::Refused(code.clone()),
                    downgrade: None,
                },
                Derivation::Downgrade(colour) => Invalidation {
                    stage: stage.name.clone(),
                    event: d.event.clone(),
                    derives: AllowedOutcome::Evaluated,
                    downgrade: Some(colour.clone()),
                },
            });
        }
    }
    out
}

/// What a context digest reads besides the journey: provider contract digests and the admission policy.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ContextBasis {
    /// Owner crate -> its `CONTRACT.md` digest (`b3:<hex64>`); a crate missing here digests as `unrecorded`.
    pub contracts: BTreeMap<String, String>,
    /// The `fchem-admit` policy fingerprint (`b3:<hex64>`).
    pub admission_policy: String,
}

impl ContextBasis {
    /// The current `fchem-admit` policy and the given contract digests.
    #[must_use]
    pub fn with_contracts(contracts: BTreeMap<String, String>) -> ContextBasis {
        ContextBasis {
            contracts,
            admission_policy: fchem_admit::Admitter::new().policy().b3(),
        }
    }
}

/// Every stage's evaluation context, in journey order (see the module docs for what it digests).
#[must_use]
pub fn contexts(
    journey: &str,
    stages: &[JourneyStage],
    bundle: &Bundle,
    profile: Option<&str>,
    phase: Phase,
    derived: &[Derived],
    basis: &ContextBasis,
) -> Vec<ContextEntry> {
    let mut by_key: BTreeMap<&str, String> = BTreeMap::new();
    let mut out = Vec::new();
    for stage in stages {
        let mut text = format!(
            "{CONTEXT_SCHEMA}\njourney\t{journey}\nstage\t{}\nowner\t{}\nphase\t{phase}\nprofile\t{}\ncontract\t{}\n\
             admission_policy\t{}\n",
            stage.name,
            stage.owner_crate,
            profile.unwrap_or("-"),
            basis
                .contracts
                .get(&stage.owner_crate)
                .map_or("unrecorded", String::as_str),
            basis.admission_policy
        );
        for key in &stage.inputs {
            if let Some(bytes) = bundle.file(key) {
                let _ = writeln!(text, "input\t{key}\tfile\t{}", file_digest(bytes));
            } else if let Some(lineage) = by_key.get(key.as_str()) {
                let _ = writeln!(text, "input\t{key}\tlineage\t{lineage}");
            } else {
                let _ = writeln!(text, "input\t{key}\tunresolved");
            }
        }
        let mut events: Vec<&str> = derived
            .iter()
            .filter(|d| d.closure.contains(&stage.name))
            .map(|d| d.event.as_str())
            .collect();
        events.sort_unstable();
        for event in events {
            let _ = writeln!(text, "event\t{event}");
        }
        let digest = file_digest(text.as_bytes());
        for key in &stage.produces {
            by_key.entry(key.as_str()).or_insert_with(|| digest.clone());
        }
        out.push(ContextEntry {
            stage: stage.name.clone(),
            context: digest,
        });
    }
    out
}

/// What the ratchet found.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RatchetReport {
    /// The registered events that touch the journey.
    pub derived: Vec<Derived>,
    /// Runner-supplied invalidations no registered event derives (dropped): `stage <- event`.
    pub rejected: Vec<String>,
    /// Regressions (each also turns its stage red).
    pub regressions: Vec<String>,
    /// Integrity failures added to the receipt.
    pub integrity: Vec<String>,
    /// Scheduled stages in a closure that withdrew or downgraded as derived.
    pub withdrawn: BTreeSet<String>,
    /// Evaluation coverage of the baseline, if one was given.
    pub coverage_before: Option<EvaluationCoverage>,
    /// Evaluation coverage of the run.
    pub coverage_after: EvaluationCoverage,
    /// Stages that evaluated in the baseline and do not now.
    pub lost: BTreeSet<String>,
}

fn add_red(verdict: &mut StageVerdict, why: String) {
    *verdict = match std::mem::replace(verdict, StageVerdict::Neither) {
        StageVerdict::Red(prev) => StageVerdict::Red(format!("{prev}; {why}")),
        _ => StageVerdict::Red(why),
    };
}

/// The integrity verdict for one scheduled stage in one or more closures: `Ok` when it withdrew or downgraded as
/// derived, else the failure. `former` is the colour the stage's output carried before the event.
fn check_derived(
    record: &StageRecord,
    derived: &[&Derived],
    former: Option<&str>,
) -> Result<(), String> {
    let refusals: Vec<(&str, &str)> = derived
        .iter()
        .filter_map(|d| match &d.derivation {
            Derivation::Refuse(code) => Some((code.as_str(), d.event.as_str())),
            Derivation::Downgrade(_) => None,
        })
        .collect();
    let still_grants = record.claim_colour.is_some() && record.claim_colour.as_deref() == former;
    let observed = match &record.outcome {
        StageOutcome::Refused { code, .. } => format!("Refused({code})"),
        other => other.label().to_owned(),
    };
    let observed = format!(
        "{observed} with colour {}",
        record.claim_colour.as_deref().unwrap_or("none")
    );
    if !refusals.is_empty() {
        let ok = match &record.outcome {
            StageOutcome::Refused { code, decides } => {
                record.claim_colour.is_none()
                    && record.admission_policy.is_none()
                    && refusals
                        .iter()
                        .any(|(c, event)| *c == code.as_str() && decides.contains(*event))
            }
            _ => false,
        };
        return if ok {
            Ok(())
        } else if still_grants {
            Err(format!(
                "stage `{}` still emits the former grant `{}` after event(s) {} ({observed})",
                record.name,
                former.unwrap_or_default(),
                refusals
                    .iter()
                    .map(|(_, e)| *e)
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        } else {
            Err(format!(
                "stage `{}` did not withdraw as derived: expected {} naming the event, observed {observed}",
                record.name,
                refusals
                    .iter()
                    .map(|(c, e)| format!("Refused({c}) by {e}"))
                    .collect::<Vec<_>>()
                    .join(" or ")
            ))
        };
    }
    let colours: Vec<&str> = derived
        .iter()
        .filter_map(|d| match &d.derivation {
            Derivation::Downgrade(colour) => Some(colour.as_str()),
            Derivation::Refuse(_) => None,
        })
        .collect();
    let ok = record.outcome == StageOutcome::Evaluated
        && record
            .claim_colour
            .as_deref()
            .is_some_and(|c| colours.contains(&c));
    if ok {
        Ok(())
    } else if still_grants {
        Err(format!(
            "stage `{}` still emits the former grant `{}` after a derived downgrade to {} ({observed})",
            record.name,
            former.unwrap_or_default(),
            colours.join(" or ")
        ))
    } else {
        Err(format!(
            "stage `{}` did not downgrade as derived: expected Evaluated with colour {}, observed {observed}",
            record.name,
            colours.join(" or ")
        ))
    }
}

/// The ratchet over stage records, given each run's contexts: the core of [`apply`], exposed for tests and for a
/// caller that holds records without a receipt. Updates `current`'s verdicts and returns the report (its `integrity`
/// is what the receipt's integrity must add).
#[must_use]
pub fn judge(
    stages: &[JourneyStage],
    phase: Phase,
    baseline: Option<(&[StageRecord], &[ContextEntry])>,
    current: &mut [StageRecord],
    current_contexts: &[ContextEntry],
    derived: &[Derived],
    supplied: &[Invalidation],
) -> RatchetReport {
    let derived_invs = invalidations(stages, derived);
    let mut report = RatchetReport {
        derived: derived.to_vec(),
        ..RatchetReport::default()
    };
    // Some callers supply records directly, without going through the
    // receipt decoder. Never let the order of duplicate rows decide a grant.
    if let Err(why) = super::receipt::check_stage_keys(current, current_contexts) {
        report.integrity.push(format!("current receipt: {why}"));
    }
    if let Some((records, contexts)) = baseline
        && let Err(why) = super::receipt::check_stage_keys(records, contexts)
    {
        report.integrity.push(format!("baseline receipt: {why}"));
    }
    // Only the current run must cover this specification. The installed
    // baseline may predate a stage addition or removal.
    let mut expected: BTreeMap<_, _> = stages.iter().map(|s| (s.name.as_str(), s)).collect();
    if expected.len() != stages.len() {
        report
            .integrity
            .push("duplicate stage in specification".into());
    }
    if !report.integrity.is_empty() {
        return report;
    }
    for inv in supplied {
        if !derived_invs.contains(inv) {
            report.rejected.push(format!(
                "{} <- {} ({}): not derived from a registered invalidation event; the ratchet stays in force",
                inv.stage, inv.event, inv.derives
            ));
        }
    }
    let context_of = |entries: &[ContextEntry], stage: &str| {
        entries
            .iter()
            .find(|c| c.stage == stage)
            .map(|c| c.context.clone())
    };
    for record in current.iter_mut() {
        let Some(stage) = expected.remove(record.name.as_str()) else {
            report
                .integrity
                .push(format!("unexpected current stage: {}", record.name));
            continue;
        };
        let scheduled = match &record.outcome {
            StageOutcome::Absent { .. } => stage.absent_at(phase).as_ref() == Some(&record.outcome),
            _ => phase >= stage.first_phase,
        };
        if record.owner_crate != stage.owner_crate || !scheduled {
            report.integrity.push(format!(
                "stage {} disagrees with the owner or schedule",
                record.name
            ));
            continue;
        }
        if matches!(record.outcome, StageOutcome::Absent { .. }) {
            continue;
        }
        // A green that rested on an invalidation no registered event derives turns red; the ratchet never greens.
        if record.verdict == StageVerdict::Green
            && let StageVerdict::Red(why) =
                judge_stage(stage, phase, &record.outcome, &derived_invs)
        {
            record.verdict = StageVerdict::Red(format!(
                "{why} (the invalidation that allowed it is not derived from a registered event)"
            ));
        }
        let affecting: Vec<&Derived> = derived
            .iter()
            .filter(|d| d.closure.contains(&record.name))
            .collect();
        let base_record =
            baseline.and_then(|(records, _)| records.iter().find(|r| r.name == record.name));
        if affecting.is_empty() {
            if let Some((_, base_contexts)) = baseline
                && let Some(base) = base_record
                && base.outcome == StageOutcome::Evaluated
                && record.outcome != StageOutcome::Evaluated
            {
                let before = context_of(base_contexts, &record.name);
                let now = context_of(current_contexts, &record.name);
                // Only a pair of recorded contexts can establish a change.
                if before.is_none() || now.is_none() || before == now {
                    let why = format!(
                        "regression (INV-WEDGE-03): stage `{}` evaluated under context {} and is now {} under the \
                         same context with no registered invalidation event behind it",
                        record.name,
                        before.as_deref().unwrap_or("unrecorded"),
                        match &record.outcome {
                            StageOutcome::Refused { code, .. } => format!("Refused({code})"),
                            other => other.label().to_owned(),
                        }
                    );
                    add_red(&mut record.verdict, why.clone());
                    report.regressions.push(why);
                }
            }
        } else {
            let former = base_record
                .and_then(|b| b.claim_colour.as_deref())
                .or(record.claim_colour.as_deref())
                .map(str::to_owned);
            match check_derived(record, &affecting, former.as_deref()) {
                Ok(()) => {
                    report.withdrawn.insert(record.name.clone());
                }
                Err(why) => report.integrity.push(why),
            }
        }
    }
    for name in expected.keys() {
        report
            .integrity
            .push(format!("missing current stage: {name}"));
    }
    report
}

/// Apply the outcome ratchet to `current` (a run of `stages` from `bundle`) against `baseline` (an earlier run of the
/// same journey and profile, ratchet applied, or `None` for the first run) under `register`. Fills `contexts` and
/// `invalidations`, updates stage verdicts and integrity, and returns the report.
#[must_use]
pub fn apply(
    stages: &[JourneyStage],
    bundle: &Bundle,
    baseline: Option<&JourneyReceipt>,
    current: &mut JourneyReceipt,
    register: &EventRegister,
    basis: &ContextBasis,
) -> RatchetReport {
    let phase = Phase::parse(&current.phase).unwrap_or(Phase::M0);
    let stages: Vec<JourneyStage> = stages
        .iter()
        .map(|s| s.for_profile(current.profile.as_deref()))
        .collect();
    let stages = stages.as_slice();
    let prior = baseline.map_or(&[][..], |b| b.stages.as_slice());
    let derived = derive_runs(stages, bundle, prior, &current.stages, register);
    current.contexts = contexts(
        &current.journey,
        stages,
        bundle,
        current.profile.as_deref(),
        phase,
        &derived,
        basis,
    );
    let supplied = std::mem::take(&mut current.invalidations);
    let contexts = current.contexts.clone();
    let mut report = judge(
        stages,
        phase,
        baseline.map(|b| (b.stages.as_slice(), b.contexts.as_slice())),
        &mut current.stages,
        &contexts,
        &derived,
        &supplied,
    );
    current.invalidations = invalidations(stages, &derived);
    if !report.integrity.is_empty() {
        current.integrity = match std::mem::replace(&mut current.integrity, IntegrityStatus::Pass) {
            IntegrityStatus::Pass => IntegrityStatus::Fail(report.integrity.clone()),
            IntegrityStatus::Fail(mut reasons) => {
                reasons.extend(report.integrity.iter().cloned());
                IntegrityStatus::Fail(reasons)
            }
        };
    }
    report.coverage_before = baseline.map(JourneyReceipt::evaluation_coverage);
    report.coverage_after = current.evaluation_coverage();
    if let Some(b) = baseline {
        report.lost = b
            .stages
            .iter()
            .filter(|s| s.outcome == StageOutcome::Evaluated)
            .filter(|s| {
                current
                    .stages
                    .iter()
                    .any(|c| c.name == s.name && c.outcome != StageOutcome::Evaluated)
            })
            .map(|s| s.name.clone())
            .collect();
    }
    report
}

#[cfg(test)]
mod tests;
