//! Checks (9) and (10) as the hooks BD-550 makes live; never reported as passed at M0 (BD-054.07; plan §33.6,
//! §33.7).
//!
//! (9): every record and every derived artefact carries a `RightsRecord`, and each use in CI, journeys and exports is
//! a purpose that record grants. (10): no restricted payload from `evidence/` is reachable from a published artefact,
//! log or bundle. A breach of either is KILL-DATA-90 once live (`FCHEM-DATA-RIGHTS-PURPOSE` for a purpose refusal).
//! `RightsRecord`, purpose grants, the `evidence/` store, `fchem-pack rights audit`, G-DATA-93 and KILL-DATA-90 are
//! BD-550's.
//!
//! The interface ([U] default): a [`RightsHook`] is visited with every record and every artefact of the corpus, then
//! asked for its outcome. The M0 implementation, [`NotLiveHook`], returns [`HookOutcome::NotLive`] naming BD-550; the
//! harness then reports the slot `not live` and never counts it as passed, whatever the hook visited.

use super::corpus::Corpus;
use super::report::SlotStatus;
use super::{CheckId, CheckRun, Finding};

/// What a hook is shown.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum HookItem {
    /// A record: a register source, a pack, a quarantine receipt, or a role-marked data manifest.
    Record { kind: &'static str, id: String },
    /// An artefact: a pack file or a tracked path.
    Artefact { path: String },
}

/// A hook's verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HookOutcome {
    /// The slot holds no logic yet; `owner` is the bead that makes it live.
    NotLive { owner: &'static str },
    /// The slot ran; its findings (none means it passed).
    Live(Vec<Finding>),
}

/// The interface BD-550 fills for slots (9) and (10).
pub trait RightsHook {
    /// [`CheckId::Rights`] or [`CheckId::Evidence`].
    fn slot(&self) -> CheckId;
    /// Called once per record and artefact.
    fn visit(&mut self, item: &HookItem);
    /// Called after every item.
    fn finish(&mut self) -> HookOutcome;
}

/// The M0 hook: visits nothing of substance and reports not live (BD-550).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotLiveHook {
    slot: CheckId,
}

impl NotLiveHook {
    #[must_use]
    pub const fn new(slot: CheckId) -> Self {
        Self { slot }
    }
}

impl RightsHook for NotLiveHook {
    fn slot(&self) -> CheckId {
        self.slot
    }

    fn visit(&mut self, _item: &HookItem) {}

    fn finish(&mut self) -> HookOutcome {
        HookOutcome::NotLive { owner: "BD-550" }
    }
}

/// Every record and artefact of the corpus, in a fixed order.
#[must_use]
pub fn items(corpus: &Corpus) -> Vec<HookItem> {
    let mut out = Vec::new();
    if let Some(reg) = corpus.register.value() {
        out.extend(reg.sources.iter().map(|s| HookItem::Record {
            kind: "source",
            id: s.id.clone(),
        }));
    }
    for p in &corpus.packs {
        out.push(HookItem::Record {
            kind: "pack",
            id: p.dir.clone(),
        });
        out.extend(p.files.iter().map(|f| HookItem::Artefact {
            path: format!("{}/{}", p.dir, f.name),
        }));
    }
    out.extend(corpus.quarantine.receipts.iter().map(|r| HookItem::Record {
        kind: "quarantine-receipt",
        id: r.path.clone(),
    }));
    out.extend(corpus.data_manifests.iter().map(|m| HookItem::Record {
        kind: "data-manifest",
        id: m.path.clone(),
    }));
    out.extend(
        corpus
            .tracked
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(|t| HookItem::Artefact {
                path: t.path.clone(),
            }),
    );
    out.sort();
    out.dedup();
    out
}

/// Run one hook over the corpus. A hook for a slot other than (9) or (10) is a harness defect and reported as such.
pub fn run_hook(hook: &mut dyn RightsHook, corpus: &Corpus) -> (SlotStatus, CheckRun) {
    let slot = hook.slot();
    let all = items(corpus);
    for item in &all {
        hook.visit(item);
    }
    let mut run = CheckRun {
        cases: all.len(),
        ..CheckRun::default()
    };
    if !matches!(slot, CheckId::Rights | CheckId::Evidence) {
        run.findings.push(Finding::new(
            CheckId::Harness,
            "hook-slot",
            slot.label(),
            "hooks fill slots (9) and (10) only",
            "a hook registered for another slot",
        ));
        return (SlotStatus::Live, run);
    }
    match hook.finish() {
        HookOutcome::NotLive { owner } => {
            run.notes.push(format!(
                "check ({}) not live ({owner}): {}",
                slot.label(),
                slot.title()
            ));
            (SlotStatus::NotLive { owner }, run)
        }
        HookOutcome::Live(findings) => {
            run.findings = findings;
            (SlotStatus::Live, run)
        }
    }
}
