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

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;

use super::corpus::Corpus;
use super::report::SlotStatus;
use super::{CheckId, CheckRun, Finding};
use crate::journey::b3;
use crate::registry_toml::{TomlValue, parse_toml};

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

// =============================================================================
// BD-550.08: Live checks (9) and (10) (std-only; breaches fire KILL-DATA-90)
// =============================================================================

/// Minimum contiguous byte window detected by check (10) (BD-550.06 / BD-550.08).
pub const EVIDENCE_LEAK_WINDOW: usize = 8;

/// Parsed std-only grant row read from a `data/chemreg/rights/*.toml` record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedGrant {
    pub purpose: String,
    pub allowed: bool,
    pub scope: String,
    pub conjoined_scopes: Vec<String>,
    pub conditions: Vec<String>,
}

/// Parsed std-only provisional grant row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedProvisional {
    pub purpose: String,
    pub scope: String,
    pub expiry: String,
    pub reviewers: Vec<String>,
    pub superseded_by: String,
}

/// Parsed std-only `RightsRecord` read by check (9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedRightsRecord {
    pub id: String,
    pub subject_id: String,
    pub basis_kind: String,
    pub expiry: String,
    pub rationale: String,
    pub signed_by: Vec<String>,
    pub inherits_from: Vec<String>,
    pub grants: Vec<ParsedGrant>,
    pub provisional: Vec<ParsedProvisional>,
}

fn is_valid_iso_date(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return false;
    }
    let (Ok(y), Ok(m), Ok(d)) = (
        parts[0].parse::<u16>(),
        parts[1].parse::<u8>(),
        parts[2].parse::<u8>(),
    ) else {
        return false;
    };
    let leap = (y.is_multiple_of(4) && !y.is_multiple_of(100)) || y.is_multiple_of(400);
    let max_d = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    (1900..=9999).contains(&y) && d >= 1 && d <= max_d
}

fn is_valid_purpose(s: &str) -> bool {
    matches!(
        s,
        "Obtain"
            | "Retain"
            | "Compute"
            | "Train"
            | "Validate"
            | "Publish"
            | "RedistributeRaw"
            | "RedistributeDerived"
    )
}

fn is_valid_scope(s: &str) -> bool {
    matches!(s, "AnyUse" | "NonCommercialOnly" | "InternalOnly")
        || s.strip_prefix("Named:").is_some_and(|n| !n.trim().is_empty())
}

fn is_valid_basis_kind(s: &str) -> bool {
    matches!(
        s,
        "licence" | "contract" | "statute" | "exception" | "facts_only" | "unknown"
    )
}

impl ParsedRightsRecord {
    /// Parse a `fchem.rights-record.v1` TOML document (std-only).
    pub fn parse_toml(raw: &str) -> Result<Self, String> {
        let doc = parse_toml(raw).map_err(|e| format!("parse rights TOML: {e}"))?;
        let req_str = |m: &BTreeMap<String, TomlValue>, k: &str| -> Result<String, String> {
            m.get(k)
                .and_then(TomlValue::as_str)
                .map(str::to_owned)
                .ok_or_else(|| format!("missing string `{k}`"))
        };
        let strings = |m: &BTreeMap<String, TomlValue>, k: &str| -> Result<Vec<String>, String> {
            m.get(k)
                .and_then(TomlValue::as_array)
                .ok_or_else(|| format!("missing or invalid array `{k}`"))?
                .iter()
                .map(|item| {
                    item.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| format!("non-string in `{k}`"))
                })
                .collect()
        };
        if req_str(&doc, "schema")? != "fchem.rights-record.v1" {
            return Err("unexpected RightsRecord schema".to_owned());
        }
        let id = req_str(&doc, "id")?;
        if super::corpus::parse_b3(&id).is_none() {
            return Err(format!("invalid RightsRecord id `{id}` (expected b3:<64hex>)"));
        }
        let subject_id = req_str(&doc, "subject_id")?;
        if subject_id.trim().is_empty() {
            return Err("RightsRecord subject_id is blank".to_owned());
        }
        let expiry = req_str(&doc, "expiry")?;
        if !expiry.is_empty() && !is_valid_iso_date(&expiry) {
            return Err(format!("invalid RightsRecord expiry date `{expiry}`"));
        }
        let signed_by = strings(&doc, "signed_by")?;
        let inherits_from = strings(&doc, "inherits_from")?;
        for parent in &inherits_from {
            if super::corpus::parse_b3(parent).is_none() {
                return Err(format!("invalid inherits_from RightsRecord id `{parent}`"));
            }
        }
        let distinct_curators: BTreeSet<&str> = signed_by
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        if signed_by.len() != 2 || distinct_curators.len() != 2 {
            return Err("RightsRecord requires two distinct non-blank curators".to_owned());
        }
        let rationale = req_str(&doc, "rationale")?;
        if rationale.trim().is_empty() {
            return Err("RightsRecord rationale is blank".to_owned());
        }
        let basis_kind = req_str(&doc, "basis_kind")?;
        if !is_valid_basis_kind(&basis_kind) {
            return Err(format!("unknown RightsRecord basis_kind `{basis_kind}`"));
        }
        let mut grants = Vec::new();
        let mut seen_purposes = BTreeSet::new();
        if let Some(rows) = doc.get("grant") {
            let arr = rows.as_array().ok_or("expected [[grant]] tables")?;
            for item in arr {
                let tbl = item.as_table().ok_or("[[grant]] must be a table")?;
                let purpose = req_str(tbl, "purpose")?;
                if !is_valid_purpose(&purpose) {
                    return Err(format!("unknown [[grant]] purpose `{purpose}`"));
                }
                if !seen_purposes.insert(purpose.clone()) {
                    return Err(format!("duplicate [[grant]] for purpose `{purpose}`"));
                }
                let allowed = tbl
                    .get("allowed")
                    .and_then(TomlValue::as_bool)
                    .ok_or("[[grant]] missing bool `allowed`")?;
                if basis_kind == "unknown" && allowed {
                    return Err(
                        "PD-446 violation: RightsBasis::Unknown cannot carry an active grant"
                            .to_owned(),
                    );
                }
                let conditions = strings(tbl, "conditions")?;
                for c in &conditions {
                    if !matches!(c.as_str(), "attribution" | "no-derivatives" | "share-alike")
                        && !c.strip_prefix("expiry:").is_some_and(is_valid_iso_date)
                    {
                        return Err(format!("invalid [[grant]] condition `{c}`"));
                    }
                }
                let scope = req_str(tbl, "scope")?;
                let conjoined_scopes = strings(tbl, "conjoined_scopes")?;
                if !is_valid_scope(&scope) || !conjoined_scopes.iter().all(|s| is_valid_scope(s)) {
                    return Err(format!("invalid [[grant]] scope token `{scope}`"));
                }
                grants.push(ParsedGrant {
                    purpose,
                    allowed,
                    scope,
                    conjoined_scopes,
                    conditions,
                });
            }
        }
        let mut provisional = Vec::new();
        if let Some(rows) = doc.get("provisional") {
            let arr = rows.as_array().ok_or("expected [[provisional]] tables")?;
            for item in arr {
                let tbl = item.as_table().ok_or("[[provisional]] must be a table")?;
                let purpose = req_str(tbl, "purpose")?;
                if !is_valid_purpose(&purpose) {
                    return Err(format!("unknown [[provisional]] purpose `{purpose}`"));
                }
                let ev = strings(tbl, "evidence")?;
                if ev.is_empty() || !ev.iter().all(|h| super::corpus::parse_b3(h).is_some()) {
                    return Err("[[provisional]] requires >= 1 valid b3:<64hex> evidence digest".to_owned());
                }
                let p_expiry = req_str(tbl, "expiry")?;
                if !is_valid_iso_date(&p_expiry) {
                    return Err(format!("invalid [[provisional]] expiry `{p_expiry}`"));
                }
                let reviewers = strings(tbl, "reviewers")?;
                let distinct_revs: BTreeSet<&str> = reviewers
                    .iter()
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .collect();
                if reviewers.len() != 2 || distinct_revs.len() != 2 {
                    return Err("[[provisional]] requires two distinct non-blank reviewers".to_owned());
                }
                let superseded_by = req_str(tbl, "superseded_by")?;
                if !superseded_by.is_empty() && super::corpus::parse_b3(&superseded_by).is_none() {
                    return Err(format!("invalid [[provisional]] superseded_by `{superseded_by}`"));
                }
                let p_scope = req_str(tbl, "scope")?;
                if !is_valid_scope(&p_scope) {
                    return Err(format!("invalid [[provisional]] scope token `{p_scope}`"));
                }
                provisional.push(ParsedProvisional {
                    purpose,
                    scope: p_scope,
                    expiry: p_expiry,
                    reviewers,
                    superseded_by,
                });
            }
        }
        Ok(Self {
            id,
            subject_id,
            basis_kind,
            expiry,
            rationale,
            signed_by,
            inherits_from,
            grants,
            provisional,
        })
    }

    // A stored pack is a Retain use even if no journey has been declared. With
    // no consumer or date we can establish only a continuing, unscoped grant.
    fn allows_retention(&self) -> Result<(), String> {
        if self.basis_kind != "unknown"
            && self.expiry.is_empty()
            && self.grants.iter().any(|g| {
                g.purpose == "Retain"
                    && g.allowed
                    && g.scope == "AnyUse"
                    && g.conjoined_scopes.iter().all(|s| s == "AnyUse")
                    && !g.conditions.iter().any(|c| c.starts_with("expiry:"))
            })
        {
            return Ok(());
        }
        Err(format!(
            "FCHEM-DATA-RIGHTS-PURPOSE: record {} ({}) lacks a continuing Retain grant. Supply a dated Retain declaration for a scoped or time-limited grant.",
            self.id, self.subject_id
        ))
    }

    fn allows_use(&self, u: &DeclaredUse, direct: bool) -> Result<(), String> {
        if !is_valid_iso_date(&u.as_of) {
            return Err(format!("invalid DeclaredUse as_of date `{}`", u.as_of));
        }
        if !self.expiry.is_empty() && u.as_of.as_str() >= self.expiry.as_str() {
            return Err(format!("record expired on {} (as_of={})", self.expiry, u.as_of));
        }
        let scope_ok = |tok: &str| -> bool {
            match tok {
                "AnyUse" => true,
                "NonCommercialOnly" => !u.commercial,
                "InternalOnly" => u.internal,
                other => other
                    .strip_prefix("Named:")
                    .is_some_and(|n| u.named_scope.as_deref() == Some(n)),
            }
        };
        if self.basis_kind != "unknown" {
            for g in &self.grants {
                if g.purpose == u.purpose && g.allowed {
                    let cond_expired = g.conditions.iter().any(|c| {
                        c.strip_prefix("expiry:")
                            .is_some_and(|d| u.as_of.as_str() >= d)
                    });
                    if !cond_expired
                        && scope_ok(&g.scope)
                        && g.conjoined_scopes.iter().all(|s| scope_ok(s))
                    {
                        return Ok(());
                    }
                }
            }
        }
        // As in fchem-packs::rights::meet_grants, provisional authority is
        // release-specific. Only ordinary grants participate in a join.
        for pg in self.provisional.iter().filter(|_| direct) {
            let revs: BTreeSet<&str> = pg
                .reviewers
                .iter()
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .collect();
            if pg.purpose == u.purpose
                && pg.superseded_by.is_empty()
                && revs.len() == 2
                && !pg.expiry.is_empty()
                && u.as_of.as_str() < pg.expiry.as_str()
                && scope_ok(&pg.scope)
            {
                return Ok(());
            }
        }
        Err(format!(
            "FCHEM-DATA-RIGHTS-PURPOSE: record {} ({}) denies purpose {} (basis={}, commercial={}, internal={})",
            self.id, self.subject_id, u.purpose, self.basis_kind, u.commercial, u.internal
        ))
    }
}

/// One declared CI, journey, or export use audited by check (9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredUse {
    pub artefact_id: String,
    pub purpose: String,
    pub commercial: bool,
    pub internal: bool,
    pub named_scope: Option<String>,
    pub as_of: String,
}

/// One restricted `evidence/` payload registered in `evidence/MANIFEST.tsv` (check 10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceSample {
    pub payload_id: String,
    pub digest: [u8; 32],
    pub bytes: Vec<u8>,
}

/// One published artefact, log, or bundle scanned by check (10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishedArtefact {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// Inputs for live checks (9) and (10).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LiveRightsContext {
    pub records: BTreeMap<String, ParsedRightsRecord>,
    pub record_errors: Vec<(String, String)>,
    pub frozen_sources: BTreeSet<String>,
    pub declared_uses: Vec<DeclaredUse>,
    pub evidence_samples: Vec<EvidenceSample>,
    pub published_artefacts: Vec<PublishedArtefact>,
}

impl LiveRightsContext {
    /// Load `data/chemreg/rights/*.toml`, optional `freeze-latch.toml`, and optional `evidence/`
    /// manifest + payloads from `root`.
    pub fn from_workspace(root: &Path) -> Result<Self, String> {
        let mut ctx = Self::default();
        let rights_dir = root.join("data/chemreg/rights");
        if rights_dir.is_dir() {
            let mut entries = Vec::new();
            for e in std::fs::read_dir(&rights_dir)
                .map_err(|e| format!("read {}: {e}", rights_dir.display()))?
            {
                let e = e.map_err(|e| format!("entry in {}: {e}", rights_dir.display()))?;
                entries.push(e.path());
            }
            entries.sort();
            let mut dup_subjects = BTreeSet::new();
            for p in entries {
                let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if !name.ends_with(".toml") {
                    continue;
                }
                let raw = std::fs::read_to_string(&p)
                    .map_err(|e| format!("read {}: {e}", p.display()))?;
                if name == "freeze-latch.toml" {
                    let doc = parse_toml(&raw).map_err(|e| format!("parse freeze-latch: {e}"))?;
                    if doc.get("schema").and_then(TomlValue::as_str)
                        != Some("fchem.rights-freeze-latch.v1")
                    {
                        ctx.record_errors.push((
                            "data/chemreg/rights/freeze-latch.toml".to_owned(),
                            "invalid or missing freeze-latch schema".to_owned(),
                        ));
                        continue;
                    }
                    if let Some(rows) = doc.get("freeze") {
                        let Some(arr) = rows.as_array() else {
                            ctx.record_errors.push((
                                "data/chemreg/rights/freeze-latch.toml".to_owned(),
                                "expected [[freeze]] tables".to_owned(),
                            ));
                            continue;
                        };
                        for item in arr {
                            match item
                                .as_table()
                                .and_then(|t| t.get("source_id"))
                                .and_then(TomlValue::as_str)
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                            {
                                Some(sid) => {
                                    ctx.frozen_sources.insert(sid.to_owned());
                                }
                                None => ctx.record_errors.push((
                                    "data/chemreg/rights/freeze-latch.toml".to_owned(),
                                    "malformed [[freeze]] entry missing non-blank source_id"
                                        .to_owned(),
                                )),
                            }
                        }
                    }
                    continue;
                }
                match ParsedRightsRecord::parse_toml(&raw) {
                    Ok(rec) => {
                        let key = rec.subject_id.clone();
                        if dup_subjects.contains(&key) || ctx.records.insert(key.clone(), rec).is_some() {
                            dup_subjects.insert(key.clone());
                            ctx.records.remove(&key);
                            ctx.record_errors.push((
                                format!("data/chemreg/rights/{name}"),
                                format!("duplicate RightsRecord for subject `{key}`"),
                            ));
                        }
                    }
                    Err(e) => {
                        ctx.record_errors.push((format!("data/chemreg/rights/{name}"), e));
                    }
                }
            }
        }
        let ev_dir = root.join("evidence");
        let manifest = ev_dir.join("MANIFEST.tsv");
        let manifest_present = match std::fs::symlink_metadata(&manifest) {
            Ok(m) if m.is_file() => true,
            Ok(_) => return Err(format!("{} exists but is not a regular file", manifest.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
            Err(e) => return Err(format!("stat {}: {e}", manifest.display())),
        };
        if manifest_present {
            let raw = std::fs::read_to_string(&manifest)
                .map_err(|e| format!("read {}: {e}", manifest.display()))?;
            let mut lines = raw.lines();
            if lines.next() != Some("fchem.evidence-manifest.v1") {
                return Err(format!("malformed header in {}", manifest.display()));
            }
            let mut seen_ids = BTreeSet::new();
            for line in lines {
                if line.trim().is_empty() {
                    continue;
                }
                let cols: Vec<&str> = line.split('\t').collect();
                let safe_id = cols.first().is_some_and(|id| {
                    !id.is_empty()
                        && !id.starts_with('.')
                        && !id.contains('/')
                        && !id.contains('\\')
                        && !id.contains("..")
                });
                let len_ok = cols.get(2).and_then(|s| s.parse::<usize>().ok());
                let digest_ok = cols.get(3).and_then(|s| super::corpus::parse_b3(s));
                let (Some(expected_len), Some(digest)) = (len_ok, digest_ok) else {
                    return Err(format!("malformed row in {}: `{line}`", manifest.display()));
                };
                if cols.len() != 4 || !safe_id || !seen_ids.insert(cols[0].to_owned()) {
                    return Err(format!("invalid or duplicate payload row in {}", manifest.display()));
                }
                let bin_path = ev_dir.join(format!("{}.bin", cols[0]));
                let bytes = std::fs::read(&bin_path)
                    .map_err(|e| format!("read evidence payload `{}`: {e}", bin_path.display()))?;
                if bytes.len() != expected_len || b3::hash(&bytes) != digest {
                    return Err(format!("integrity mismatch for evidence payload `{}`", cols[0]));
                }
                ctx.evidence_samples.push(EvidenceSample {
                    payload_id: cols[0].to_owned(),
                    digest,
                    bytes,
                });
            }
        }
        if !ctx.evidence_samples.is_empty() {
            // Walk published workspace directories without following symlinks (deterministic order).
            for rel_root in ["docs", "data/chemdb", "data/chemreg", "ledger", "planning/evidence-bundle"] {
                let start = root.join(rel_root);
                if !std::fs::symlink_metadata(&start).is_ok_and(|m| m.is_dir()) {
                    continue;
                }
                let mut stack = vec![start];
                while let Some(dir) = stack.pop() {
                    let rd = std::fs::read_dir(&dir)
                        .map_err(|e| format!("read {}: {e}", dir.display()))?;
                    let mut children = Vec::new();
                    for entry in rd {
                        children.push(
                            entry
                                .map_err(|e| format!("entry in {}: {e}", dir.display()))?
                                .path(),
                        );
                    }
                    children.sort();
                    for p in children {
                        let Ok(meta) = std::fs::symlink_metadata(&p) else {
                            continue;
                        };
                        if meta.file_type().is_symlink() {
                            continue;
                        }
                        if meta.is_dir() {
                            stack.push(p);
                        } else if meta.is_file() {
                            let bytes = std::fs::read(&p)
                                .map_err(|e| format!("read {}: {e}", p.display()))?;
                            let rel = p
                                .strip_prefix(root)
                                .unwrap_or(&p)
                                .to_string_lossy()
                                .replace('\\', "/");
                            ctx.published_artefacts.push(PublishedArtefact { path: rel, bytes });
                        }
                    }
                }
            }
            ctx.published_artefacts.sort_by(|a, b| a.path.cmp(&b.path));
        }
        Ok(ctx)
    }
}

/// Live check (9): every source & derived pack carries a valid `RightsRecord`, and every declared
/// CI/journey/export use is within an active, unfrozen grant (breach -> KILL-DATA-90).
pub struct LiveRightsHook<'a> {
    ctx: &'a LiveRightsContext,
    held_packs: BTreeSet<String>,
    findings: Vec<Finding>,
}

impl<'a> LiveRightsHook<'a> {
    #[must_use]
    pub const fn new(ctx: &'a LiveRightsContext) -> Self {
        Self {
            ctx,
            held_packs: BTreeSet::new(),
            findings: Vec::new(),
        }
    }
}

impl RightsHook for LiveRightsHook<'_> {
    fn slot(&self) -> CheckId {
        CheckId::Rights
    }

    fn visit(&mut self, item: &HookItem) {
        if let HookItem::Record { kind, id } = item
            && matches!(*kind, "source" | "pack")
        {
            let short = id.rsplit('/').next().unwrap_or(id);
            if let Some((key, _)) = self
                .ctx
                .records
                .get_key_value(id)
                .or_else(|| self.ctx.records.get_key_value(short))
            {
                if *kind == "pack" {
                    self.held_packs.insert(key.clone());
                }
            } else {
                self.findings.push(
                    Finding::new(
                        CheckId::Rights,
                        "no-rights-record",
                        id.clone(),
                        format!("every {kind} carries a two-curator RightsRecord (§33.7)"),
                        "no RightsRecord found",
                    )
                    .with_input(b3::hash(id.as_bytes())),
                );
            }
        }
    }

    fn finish(&mut self) -> HookOutcome {
        for (path, err) in &self.ctx.record_errors {
            self.findings.push(
                Finding::new(
                    CheckId::Rights,
                    "invalid-rights-record",
                    path.clone(),
                    "valid two-curator RightsRecord with non-blank rationale",
                    err.clone(),
                )
                .with_input(b3::hash(path.as_bytes())),
            );
        }
        let mut by_id = BTreeMap::new();
        for record in self.ctx.records.values() {
            if let Some(prior) = by_id.insert(record.id.as_str(), record) {
                self.findings.push(
                    Finding::new(
                        CheckId::Rights,
                        "invalid-rights-record",
                        record.subject_id.clone(),
                        "one subject per RightsRecord id",
                        format!("id {} also used by {}", record.id, prior.subject_id),
                    )
                    .with_input(b3::hash(record.id.as_bytes())),
                );
            }
        }
        fn is_transitively_frozen(
            rec: &ParsedRightsRecord,
            by_id: &BTreeMap<&str, &ParsedRightsRecord>,
            frozen: &BTreeSet<String>,
            seen: &mut BTreeSet<String>,
        ) -> bool {
            if frozen.contains(&rec.subject_id) || frozen.contains(&rec.id) {
                return true;
            }
            if !seen.insert(rec.id.clone()) {
                return false;
            }
            rec.inherits_from.iter().any(|pid| {
                frozen.contains(pid)
                    || by_id
                        .get(pid.as_str())
                        .is_some_and(|p| is_transitively_frozen(p, by_id, frozen, seen))
            })
        }
        fn allows_lineage(
            rec: &ParsedRightsRecord,
            u: Option<&DeclaredUse>,
            by_id: &BTreeMap<&str, &ParsedRightsRecord>,
            seen: &mut BTreeSet<String>,
        ) -> Result<(), String> {
            if !seen.insert(rec.id.clone()) {
                return Err(format!(
                    "FCHEM-DATA-RIGHTS-PURPOSE: cycle in inherits_from at {}",
                    rec.id
                ));
            }
            match u {
                Some(declared) => rec.allows_use(declared, seen.len() == 1)?,
                None => rec.allows_retention()?,
            }
            if !rec.inherits_from.is_empty()
                && !matches!(rec.basis_kind.as_str(), "facts_only" | "statute")
            {
                for pid in &rec.inherits_from {
                    let Some(parent) = by_id.get(pid.as_str()) else {
                        return Err(format!(
                            "FCHEM-DATA-RIGHTS-PURPOSE: missing parent RightsRecord `{pid}`"
                        ));
                    };
                    allows_lineage(parent, u, by_id, seen)?;
                }
            }
            seen.remove(&rec.id);
            Ok(())
        }
        let mut uses = Vec::new();
        for u in &self.ctx.declared_uses {
            let record = self
                .ctx
                .records
                .get_key_value(&u.artefact_id)
                .or_else(|| self.ctx.records.iter().find(|(_, r)| r.id == u.artefact_id));
            let Some((key, rec)) = record else {
                self.findings.push(
                    Finding::new(
                        CheckId::Rights,
                        "no-rights-record",
                        u.artefact_id.clone(),
                        "declared use must cite an artefact with a RightsRecord (§33.7)",
                        format!(
                            "no RightsRecord for `{}` (purpose {})",
                            u.artefact_id, u.purpose
                        ),
                    )
                    .with_input(b3::hash(u.artefact_id.as_bytes())),
                );
                continue;
            };
            if u.purpose == "Retain" {
                self.held_packs.remove(key);
            }
            uses.push((rec, Some(u)));
        }
        for key in std::mem::take(&mut self.held_packs) {
            uses.push((&self.ctx.records[&key], None));
        }
        for (rec, u) in uses {
            let purpose = u.map_or("Retain", |declared| declared.purpose.as_str());
            if is_transitively_frozen(rec, &by_id, &self.ctx.frozen_sources, &mut BTreeSet::new()) {
                self.findings.push(
                    Finding::new(
                        CheckId::Rights,
                        "frozen-source",
                        rec.subject_id.clone(),
                        "unfrozen source cleared by counsel re-sign (§51.1)",
                        format!("source frozen under KILL-DATA-90 (purpose {purpose})"),
                    )
                    .with_input(b3::hash(rec.id.as_bytes())),
                );
                continue;
            }
            if let Err(why) = allows_lineage(rec, u, &by_id, &mut BTreeSet::new()) {
                self.findings.push(
                    Finding::new(
                        CheckId::Rights,
                        "ungranted-purpose",
                        rec.subject_id.clone(),
                        format!("active grant or unexpired ProvisionalGrant covering {purpose}"),
                        why,
                    )
                    .with_input(b3::hash(rec.id.as_bytes())),
                );
            }
        }
        HookOutcome::Live(std::mem::take(&mut self.findings))
    }
}

/// Live check (10): no restricted payload from `evidence/` is reachable from any published
/// artefact, log, or bundle (by path, digest, or >= 8-byte content window; never prints bytes).
pub struct LiveEvidenceHook<'a> {
    ctx: &'a LiveRightsContext,
    findings: Vec<Finding>,
}

impl<'a> LiveEvidenceHook<'a> {
    #[must_use]
    pub const fn new(ctx: &'a LiveRightsContext) -> Self {
        Self {
            ctx,
            findings: Vec::new(),
        }
    }
}

impl RightsHook for LiveEvidenceHook<'_> {
    fn slot(&self) -> CheckId {
        CheckId::Evidence
    }

    fn visit(&mut self, item: &HookItem) {
        if let HookItem::Artefact { path } = item
            && (path == "evidence" || path.starts_with("evidence/"))
        {
            self.findings.push(
                Finding::new(
                    CheckId::Evidence,
                    "tracked-evidence-path",
                    path.clone(),
                    "evidence/ stays outside git (§32.4)",
                    "tracked file under evidence/",
                )
                .with_input(b3::hash(path.as_bytes())),
            );
        }
    }

    fn finish(&mut self) -> HookOutcome {
        if self.ctx.evidence_samples.is_empty() {
            return HookOutcome::Live(std::mem::take(&mut self.findings));
        }
        // Build O(1) lookup tables of evidence digests and 8-byte content windows.
        let mut digest_map: BTreeMap<[u8; 32], &str> = BTreeMap::new();
        let mut windows: HashSet<[u8; EVIDENCE_LEAK_WINDOW]> = HashSet::new();
        let empty_digest = b3::hash(&[]);
        for sample in &self.ctx.evidence_samples {
            if !sample.bytes.is_empty() || sample.digest != empty_digest {
                digest_map.insert(sample.digest, sample.payload_id.as_str());
            }
            for w in sample.bytes.windows(EVIDENCE_LEAK_WINDOW) {
                let mut key = [0u8; EVIDENCE_LEAK_WINDOW];
                key.copy_from_slice(w);
                windows.insert(key);
            }
        }
        for art in &self.ctx.published_artefacts {
            let art_hash = b3::hash(&art.bytes);
            if let Some(pid) = digest_map.get(&art_hash) {
                self.findings.push(
                    Finding::new(
                        CheckId::Evidence,
                        "evidence-payload-digest-leak",
                        art.path.clone(),
                        "zero restricted evidence/ payloads in published artefacts, logs, or bundles",
                        format!("exact BLAKE3 match to evidence payload `{pid}` (bytes redacted)"),
                    )
                    .with_input(art_hash),
                );
                continue;
            }
            if !windows.is_empty()
                && art.bytes.len() >= EVIDENCE_LEAK_WINDOW
                && let Some((offset, _)) = art
                    .bytes
                    .windows(EVIDENCE_LEAK_WINDOW)
                    .enumerate()
                    .find(|(_, w)| {
                        let mut key = [0u8; EVIDENCE_LEAK_WINDOW];
                        key.copy_from_slice(w);
                        windows.contains(&key)
                    })
            {
                self.findings.push(
                    Finding::new(
                        CheckId::Evidence,
                        "evidence-payload-bytes-leak",
                        art.path.clone(),
                        "zero >=8-byte restricted evidence/ subsequences in published outputs",
                        format!(
                            "matched >=8-byte evidence payload window at offset {offset} (bytes redacted)"
                        ),
                    )
                    .with_input(art_hash),
                );
            }
        }
        HookOutcome::Live(std::mem::take(&mut self.findings))
    }
}
