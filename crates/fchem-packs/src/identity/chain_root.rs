//! §36.8 typed `ChainRoot` kinds beside BD-555's measurement identities (`fchem-packs`; BD-557.02).
//!
//! `LabAcquisition`, `ReportedEvent`, and `EvaluatedReference` are the three admissible root classes
//! for `data/chemdb` chains (INV-DATA-160). A `ReportedEvent` or `EvaluatedReference` root caps its
//! claims at ER-E1 (§34.6); an `EvaluatedReference` must share its `DependenceGroupId` with the
//! primary events it evaluates; a rootless value (`None` / `SecondaryCompilation`) is refused
//! `FCHEM-DATA-ROLE-DESTINATION`.

use super::{DependenceGroupId, ExtractionOccurrenceId, PhysicalMeasurementEventId};
use crate::{Refusal, Result, Rule};
use fchem_claim::refs::SpecimenRef;
use std::fmt::Write as _;

/// 32-byte BLAKE3 reference to an authenticated raw lab payload (`LabAcquisition.raw`; §36.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RawPayloadRef(pub [u8; 32]);

/// 32-byte BLAKE3 reference to an evaluation `MeasurementModel` (`EvaluatedReference.evaluation`; §36.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MeasurementModelRef(pub [u8; 32]);

/// Evidence-rung cap imposed by a [`ChainRoot`] (§34.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RootEvidenceCap {
    /// Lab acquisition with raw payload and seal-bound specimen: eligible up to ER-V (subject to admission).
    UpToErV,
    /// Literature reported event or evaluated reference: capped at ER-E1 (§34.6).
    CappedAtErE1,
}

/// The three §36.8 provenance chain roots (INV-DATA-160).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChainRoot {
    LabAcquisition {
        raw: RawPayloadRef,
        specimen: SpecimenRef,
    },
    ReportedEvent {
        event: PhysicalMeasurementEventId,
        occurrence: ExtractionOccurrenceId,
    },
    EvaluatedReference {
        evaluation: MeasurementModelRef,
        group: DependenceGroupId,
    },
}

impl ChainRoot {
    pub const fn kind_name(&self) -> &'static str {
        match self {
            Self::LabAcquisition { .. } => "lab-acquisition",
            Self::ReportedEvent { .. } => "reported-event",
            Self::EvaluatedReference { .. } => "evaluated-reference",
        }
    }

    /// Evidence-rung cap for claims descending from this root (§34.6).
    pub const fn evidence_cap(&self) -> RootEvidenceCap {
        match self {
            Self::LabAcquisition { .. } => RootEvidenceCap::UpToErV,
            Self::ReportedEvent { .. } | Self::EvaluatedReference { .. } => {
                RootEvidenceCap::CappedAtErE1
            }
        }
    }

    /// Canonical `fchem.chain-root.v1` serialization.
    pub fn encode(&self) -> String {
        match self {
            Self::LabAcquisition { raw, specimen } => format!(
                "fchem.chain-root.v1\nkind\tlab-acquisition\nraw\t{}\nspecimen\t{}\n",
                hex32(&raw.0),
                hex32(specimen.id().as_bytes()),
            ),
            Self::ReportedEvent { event, occurrence } => format!(
                "fchem.chain-root.v1\nkind\treported-event\nevent\t{}\noccurrence\t{}\n",
                hex32(event.as_bytes()),
                hex32(occurrence.as_bytes()),
            ),
            Self::EvaluatedReference { evaluation, group } => format!(
                "fchem.chain-root.v1\nkind\tevaluated-reference\nevaluation\t{}\ngroup\t{}\n",
                hex32(&evaluation.0),
                hex32(group.as_bytes()),
            ),
        }
    }

    /// Parse canonical `fchem.chain-root.v1` text.
    pub fn parse(text: &str) -> Result<Self> {
        let mut lines = text.lines();
        if lines.next() != Some("fchem.chain-root.v1") {
            return Err(role_refusal("missing fchem.chain-root.v1 header"));
        }
        let next_kv = |it: &mut std::str::Lines<'_>, expected: &str| -> Result<String> {
            let line = it
                .next()
                .ok_or_else(|| role_refusal(format!("missing `{expected}` field")))?;
            let (k, v) = line
                .split_once('\t')
                .ok_or_else(|| role_refusal(format!("malformed `{expected}` line")))?;
            if k != expected {
                return Err(role_refusal(format!("expected `{expected}`, got `{k}`")));
            }
            Ok(v.to_owned())
        };
        let kind = next_kv(&mut lines, "kind")?;
        let root = match kind.as_str() {
            "lab-acquisition" => Self::LabAcquisition {
                raw: RawPayloadRef(unhex32(&next_kv(&mut lines, "raw")?)?),
                specimen: SpecimenRef::from_full_bytes(unhex32(&next_kv(&mut lines, "specimen")?)?),
            },
            "reported-event" => Self::ReportedEvent {
                event: PhysicalMeasurementEventId::from_full_bytes(unhex32(&next_kv(
                    &mut lines, "event",
                )?)?),
                occurrence: ExtractionOccurrenceId::from_full_bytes(unhex32(&next_kv(
                    &mut lines,
                    "occurrence",
                )?)?),
            },
            "evaluated-reference" => Self::EvaluatedReference {
                evaluation: MeasurementModelRef(unhex32(&next_kv(&mut lines, "evaluation")?)?),
                group: DependenceGroupId::from_full_bytes(unhex32(&next_kv(&mut lines, "group")?)?),
            },
            other => return Err(role_refusal(format!("unknown ChainRoot kind `{other}`"))),
        };
        if lines.any(|l| !l.is_empty()) {
            return Err(role_refusal("unexpected trailing lines in ChainRoot"));
        }
        Ok(root)
    }
}

/// Admit a typed [`ChainRoot`] and enforce INV-DATA-160 (rootless refusal), §34.6 ER-E1 cap,
/// and shared [`DependenceGroupId`] for [`ChainRoot::EvaluatedReference`].
pub fn admit_chain_root(
    root: Option<&ChainRoot>,
    primary_event_groups: &[DependenceGroupId],
) -> Result<RootEvidenceCap> {
    let Some(root) = root else {
        return Err(role_refusal(
            "rootless SecondaryCompilation / handbook value has no typed ChainRoot (INV-DATA-160)",
        ));
    };
    if let ChainRoot::EvaluatedReference { group, .. } = root {
        if primary_event_groups.is_empty() || primary_event_groups.iter().any(|g| g != group) {
            return Err(role_refusal(format!(
                "EvaluatedReference group {} does not match all primary-event DependenceGroupIds (§36.8)",
                hex32(group.as_bytes())
            )));
        }
    }
    Ok(root.evidence_cap())
}

fn role_refusal(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        Rule::RoleDestination,
        reason,
        "supply a typed ChainRoot (LabAcquisition, ReportedEvent, or EvaluatedReference sharing its primary events' DependenceGroupId)",
    )
}

fn hex32(bytes: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn unhex32(hex: &str) -> Result<[u8; 32]> {
    if hex.len() != 64 {
        return Err(role_refusal("expected 64-char hex digest"));
    }
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16)
            .map_err(|_| role_refusal("invalid hex byte in ChainRoot"))?;
    }
    Ok(out)
}
