//! Default-deny purpose evaluation and KILL-DATA-90 freeze latch (BD-550.02, BD-550.08).
//! Closes L20 (§7.5) through INV-DATA-93; tier never enters evaluation; `Unknown` defaults to empty grants (PD-446).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::refusal::{Refusal, Result, Rule};
use super::types::{Condition, CuratorId, Date, Purpose, PurposeScope, RightsBasis, RightsRecord, RightsRecordId, bad, q, unquote};

pub const FREEZE_LATCH_SCHEMA: &str = "fchem.rights-freeze-latch.v1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseContext {
    pub purpose: Purpose,
    pub commercial: bool,
    pub internal: bool,
    pub named_scope: Option<String>,
    pub as_of: Date,
}

impl UseContext {
    pub fn commercial(purpose: Purpose, as_of: Date) -> Self {
        Self { purpose, commercial: true, internal: false, named_scope: None, as_of }
    }
    pub fn non_commercial(purpose: Purpose, as_of: Date) -> Self {
        Self { purpose, commercial: false, internal: false, named_scope: None, as_of }
    }
    pub fn internal_ci(purpose: Purpose, commercial: bool, as_of: Date) -> Self {
        Self { purpose, commercial, internal: true, named_scope: None, as_of }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FreezeEntry {
    pub source_id: String,
    pub kill_id: String,
    pub reason: String,
    pub latched_on: Date,
}

/// Freeze latch read FIRST before any grant or provisional-grant lookup (§51.1 KILL-DATA-90).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FreezeLatch { pub frozen: BTreeMap<String, FreezeEntry> }

impl FreezeLatch {
    pub fn new() -> Self { Self::default() }

    pub fn latch_kill_data_90(&mut self, source_id: impl Into<String>, reason: impl Into<String>, latched_on: Date) {
        let source_id = source_id.into();
        self.frozen.insert(source_id.clone(), FreezeEntry {
            source_id, kill_id: "KILL-DATA-90".to_owned(), reason: reason.into(), latched_on,
        });
    }

    pub fn is_frozen(&self, key: &str) -> Option<&FreezeEntry> { self.frozen.get(key) }

    /// Clear ONLY on explicit counsel re-sign attribution with two distinct curators and non-blank rationale (§51.1, §47.3).
    pub fn clear_by_counsel(&mut self, source_id: &str, counsel_ref: &str, curators: &[CuratorId; 2], rationale: &str) -> Result<()> {
        if counsel_ref.trim().is_empty() {
            return Err(bad(format!("source `{source_id}` stays frozen: clearing KILL-DATA-90 requires counsel re-sign (§51.1)"), "obtain counsel re-sign"));
        }
        if curators[0].as_str() == curators[1].as_str() || rationale.trim().is_empty() {
            return Err(bad(format!("source `{source_id}` stays frozen: requires two distinct curators and rationale"), "attribute with two curators"));
        }
        self.frozen.remove(source_id);
        Ok(())
    }

    pub fn encode(&self) -> String {
        let mut out = format!("schema = {}\n", q(FREEZE_LATCH_SCHEMA));
        for e in self.frozen.values() {
            let _ = write!(out, "\n[[freeze]]\nsource_id = {}\nkill_id = {}\nreason = {}\nlatched_on = {}\n",
                q(&e.source_id), q(&e.kill_id), q(&e.reason), q(&e.latched_on.to_string()));
        }
        out
    }

    pub fn parse(text: &str) -> Result<Self> {
        let (mut latch, mut schema_ok, mut cur) = (Self::new(), false, None::<BTreeMap<String, String>>);
        let flush = |cur: &mut Option<BTreeMap<String, String>>, latch: &mut Self| -> Result<()> {
            if let Some(m) = cur.take() {
                for k in m.keys() {
                    if !matches!(k.as_str(), "source_id" | "kill_id" | "reason" | "latched_on") {
                        return Err(bad(format!("unknown freeze-latch key `{k}`"), "remove unknown field"));
                    }
                }
                let get = |k: &str| m.get(k).ok_or_else(|| bad(format!("freeze entry missing `{k}`"), "repair freeze-latch.toml")).and_then(|v| unquote(v));
                let (source_id, kill_id, reason) = (get("source_id")?, get("kill_id")?, get("reason")?);
                if source_id.trim().is_empty() || kill_id.trim().is_empty() || reason.trim().is_empty() {
                    return Err(bad("freeze entry has blank source_id, kill_id, or reason", "populate all freeze fields"));
                }
                let entry = FreezeEntry { source_id, kill_id, reason, latched_on: Date::parse(&get("latched_on")?)? };
                if latch.frozen.insert(entry.source_id.clone(), entry).is_some() {
                    return Err(bad("duplicate freeze-latch entry for same source_id", "keep one entry per source"));
                }
            }
            Ok(())
        };
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            if line == "[[freeze]]" { flush(&mut cur, &mut latch)?; cur = Some(BTreeMap::new()); continue; }
            let (k, v) = line.split_once('=').ok_or_else(|| bad(format!("bad freeze-latch line `{line}`"), "fix TOML"))?;
            let (k, v) = (k.trim(), v.trim());
            if let Some(ref mut m) = cur {
                if m.insert(k.to_owned(), v.to_owned()).is_some() { return Err(bad(format!("duplicate freeze-latch key `{k}`"), "remove duplicate")); }
            } else if k == "schema" {
                if schema_ok { return Err(bad("duplicate freeze-latch schema", "keep one schema key")); }
                if unquote(v)? != FREEZE_LATCH_SCHEMA { return Err(bad("wrong freeze-latch schema", "use fchem.rights-freeze-latch.v1")); }
                schema_ok = true;
            } else {
                return Err(bad(format!("unknown top-level freeze-latch key `{k}`"), "remove unknown key"));
            }
        }
        flush(&mut cur, &mut latch)?;
        if !schema_ok { return Err(bad("freeze-latch.toml missing valid schema", "set schema = \"fchem.rights-freeze-latch.v1\"")); }
        Ok(latch)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrantDecision {
    pub record_id: RightsRecordId,
    pub purpose: Purpose,
    pub via_provisional: bool,
    pub conditions: Vec<Condition>,
}

pub(crate) fn scope_allows(scope: &PurposeScope, ctx: &UseContext) -> bool {
    match scope {
        PurposeScope::AnyUse => true,
        PurposeScope::NonCommercialOnly => !ctx.commercial,
        PurposeScope::InternalOnly => ctx.internal,
        PurposeScope::Named(n) => ctx.named_scope.as_deref() == Some(n.as_str()),
    }
}

fn deny(record: &RightsRecord, purpose: Purpose, detail: &str) -> Refusal {
    Refusal::new(
        Rule::RightsPurpose,
        format!("record {} ({}) denies purpose {}: {detail}", record.id.as_str(), record.subject.id(), purpose.as_str()),
        format!("obtain a verified basis or unexpired ProvisionalGrant covering {} for {}", purpose.as_str(), record.subject.id()),
    )
}

/// Default-deny purpose evaluation (INV-DATA-93; BD-550.02 & BD-550.08).
pub fn evaluate_use(record: &RightsRecord, ctx: &UseContext, freeze: Option<&FreezeLatch>) -> Result<GrantDecision> {
    if let Some(latch) = freeze
        && let Some(fe) = latch.is_frozen(record.subject.id())
            .or_else(|| latch.is_frozen(record.id.as_str()))
            .or_else(|| record.inherits_from.iter().find_map(|a| latch.is_frozen(a.as_str())))
    {
        return Err(deny(record, ctx.purpose, &format!("frozen to deny-all by {} on {} ({}) until counsel re-signs", fe.kill_id, fe.latched_on, fe.reason)));
    }
    if let Some(exp) = record.expiry && ctx.as_of >= exp {
        return Err(deny(record, ctx.purpose, &format!("record expired on {exp} (evaluated at {})", ctx.as_of)));
    }
    if !matches!(record.basis, RightsBasis::Unknown)
        && let Some(grant) = record.grants.get(&ctx.purpose)
        && grant.allowed
        && !grant.conditions.iter().any(|c| matches!(c, Condition::Expiry(d) if ctx.as_of >= *d))
        && grant.all_scopes().all(|sc| scope_allows(sc, ctx))
    {
        return Ok(GrantDecision {
            record_id: record.id.clone(), purpose: ctx.purpose, via_provisional: false, conditions: grant.conditions.clone(),
        });
    }
    for pg in &record.provisional {
        if pg.purpose == ctx.purpose && pg.superseded_by.is_none() && ctx.as_of < pg.expiry && scope_allows(&pg.scope, ctx) {
            return Ok(GrantDecision {
                record_id: record.id.clone(), purpose: ctx.purpose, via_provisional: true, conditions: vec![Condition::Expiry(pg.expiry)],
            });
        }
    }
    let missing = if matches!(record.basis, RightsBasis::Unknown) {
        "RightsBasis::Unknown defaults to empty grants (no unexpired ProvisionalGrant covers purpose)"
    } else if record.grants.contains_key(&ctx.purpose) {
        "grant scope/conditions/expiry do not cover requested commercial/internal use"
    } else {
        "no active grant or unexpired ProvisionalGrant covers this purpose"
    };
    Err(deny(record, ctx.purpose, missing))
}
