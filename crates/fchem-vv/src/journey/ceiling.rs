//! Ceiling checks over a journey receipt (BD-067.07; §37.5, §38.8): what a journey may claim at the phase it ran.
//!
//! - **Colour.** A stage's output is `Verified` only through a K-VER admission: the record carries the admission
//!   policy fingerprint (`b3:<hex64>`) and consumed an `fchem-admit` output. `Validated` (bare or with a regime) is
//!   held to the same rule, since only `fchem-admit`'s deny-all verifier mints it (§6.0), and at M0 it is above the
//!   G-WEDGE-00 ceiling outright (§37.5: `Verified` exact arithmetic, `Estimated` Prior, or a typed refusal). The
//!   runner applies both rules to every stage report ([`verified_without_admission`], [`above_phase_ceiling`]), so a
//!   stage that claims either colour otherwise is red.
//!   A colour outside §56.0's set (`harness::log::is_colour`) is a finding, and any colour that begins `Verified` or
//!   `Validated` is held to the admission rule (fail-closed on a malformed one, such as a `Debug` rendering); the
//!   fingerprint is checked with `harness::log::is_policy`, the rule `check-log` applies.
//! - **Absent.** A stage before its `first_phase` is `Absent` with verdict neither: a record that shows such a stage
//!   run (an attempt, a consumed output, a produced key or a colour), or green, is a defect (a worker stage reported
//!   green at M0).
//!
//! The third arm, weakest wins, is the latent-budget stage's own check (`latent::weakest_wins`): it needs the cards.
//!
//! Green does NOT prove: that an admission was correct (K-VER's tests do), that a `Consumed` entry is honest (it is
//! the adapter's own report; reachability counts it, BD-064.05), or anything about stages the receipt omits.

use super::receipt::{JourneyReceipt, StageRecord};
use super::spec::JourneySpec;
use super::{Phase, StageOutcome, StageVerdict};
use crate::harness::log::{is_colour, is_policy};

/// Whether `colour` is one only an `fchem-admit` admission mints: `Verified` or `Validated` (bare or with a regime).
/// Fail-closed on a malformed one: any colour that begins with either word counts.
fn admission_minted(colour: &str) -> bool {
    colour.starts_with("Verified") || colour.starts_with("Validated")
}

/// Why `colour` is not a §56.0 colour (`Verified`, `Estimated`, `Validated`, `Validated(<regime>)`), or `None`.
#[must_use]
pub fn unknown_colour(colour: Option<&str>) -> Option<String> {
    let colour = colour.filter(|c| !is_colour(c))?;
    Some(format!(
        "claims colour `{colour}`, which is not a §56.0 colour (Verified, Estimated, Validated or \
         Validated(<regime>))"
    ))
}

/// Why a report's `Verified` (or `Validated…`) colour is not backed by an admission, or `None` when it is (or claims
/// neither). `consumed_admit` is whether the stage consumed an `fchem-admit` output.
#[must_use]
pub fn verified_without_admission(
    colour: Option<&str>,
    policy: Option<&str>,
    consumed_admit: bool,
) -> Option<String> {
    let colour = colour.filter(|c| admission_minted(c))?;
    let policy_ok = policy.is_some_and(is_policy);
    let by = if colour.starts_with("Verified") {
        "a K-VER"
    } else {
        "an fchem-admit"
    };
    match (policy_ok, consumed_admit) {
        (true, true) => None,
        (false, _) => Some(format!(
            "claims {colour} without {by} admission policy fingerprint (§37.5)"
        )),
        (true, false) => Some(format!(
            "claims {colour} but consumed no fchem-admit output (§37.5)"
        )),
    }
}

/// Why `colour` is above the `phase` ceiling, or `None`: at M0 any `Validated…` colour is (G-WEDGE-00, §37.5), whatever
/// admission backs it.
#[must_use]
pub fn above_phase_ceiling(colour: Option<&str>, phase: Phase) -> Option<String> {
    let colour = colour.filter(|c| phase == Phase::M0 && c.starts_with("Validated"))?;
    Some(format!(
        "claims {colour} at M0, above the G-WEDGE-00 ceiling (Verified exact arithmetic, Estimated Prior or a typed \
         refusal; §37.5)"
    ))
}

fn consumed_admit(r: &StageRecord) -> bool {
    r.consumed.iter().any(|c| c.krate == "fchem-admit")
}

/// The ceiling findings of `receipt` against `spec`; empty when the receipt stays under its phase's ceiling.
#[must_use]
pub fn check(spec: &JourneySpec, receipt: &JourneyReceipt) -> Vec<String> {
    let mut findings = Vec::new();
    let Some(phase) = Phase::parse(&receipt.phase) else {
        return vec![format!("receipt phase `{}` is not a phase", receipt.phase)];
    };
    for record in &receipt.stages {
        if let Some(why) = verified_without_admission(
            record.claim_colour.as_deref(),
            record.admission_policy.as_deref(),
            consumed_admit(record),
        ) {
            findings.push(format!("stage `{}` {why}", record.name));
        }
        if let Some(why) = unknown_colour(record.claim_colour.as_deref()) {
            findings.push(format!("stage `{}` {why}", record.name));
        }
        if record.admission_policy.is_some()
            && !record.claim_colour.as_deref().is_some_and(admission_minted)
        {
            findings.push(format!(
                "stage `{}` carries an admission policy without a Verified or Validated colour",
                record.name
            ));
        }
        if let Some(why) = above_phase_ceiling(record.claim_colour.as_deref(), phase) {
            findings.push(format!("stage `{}` {why}", record.name));
        }
        let Some(stage) = spec.stages.iter().find(|s| s.name == record.name) else {
            findings.push(format!("stage `{}` is not in the journey", record.name));
            continue;
        };
        if stage.absent_at(phase).is_some() {
            let absent = matches!(record.outcome, StageOutcome::Absent { .. });
            let shows_a_run = record.attempts != 0
                || !record.produced.is_empty()
                || !record.consumed.is_empty()
                || !record.spans.is_empty()
                || record.claim_colour.is_some()
                || record.admission_policy.is_some();
            if !absent || record.verdict != StageVerdict::Neither || shows_a_run {
                let run = if shows_a_run {
                    " with a run's evidence (attempts, produced, consumed, spans, colour or policy)"
                } else {
                    ""
                };
                findings.push(format!(
                    "stage `{}` first runs at {} but the {phase} receipt shows it {:?} ({:?}){run}; it must be \
                     Absent",
                    record.name, stage.first_phase, record.outcome, record.verdict
                ));
            }
        }
    }
    findings
}
