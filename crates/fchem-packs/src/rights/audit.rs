//! `fchem-pack rights audit <artefact>` and passport `RightsProfile` (BD-550.07; plan §33.7).
//! Printed BESIDE — never inside — the evidence colour: deliberately carries ZERO colour field.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::licence::LicenseTier;
use crate::refusal::Result;
use super::eval::{FreezeLatch, UseContext, evaluate_use};
use super::join::meet_grants;
use super::tier::tier_of;
use super::types::{Condition, Date, Purpose, PurposeScope, RightsBasis, RightsRecord, RightsRecordId, bad};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PurposeAuditRow {
    pub purpose: Purpose,
    pub allowed: bool,
    pub scope: String,
    pub conditions: Vec<Condition>,
    pub basis: String,
    pub provisional_expiry: Option<Date>,
}

/// Passport rights profile printed beside (never inside) the evidence colour. Zero colour field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RightsProfile {
    pub artefact: String,
    pub record_id: RightsRecordId,
    pub basis: String,
    pub computed_tier: LicenseTier,
    pub rows: Vec<PurposeAuditRow>,
}

fn esc_tsv(s: &str) -> String {
    s.chars().map(|c| if c.is_control() { c.escape_default().to_string() } else { c.to_string() }).collect()
}

impl RightsProfile {
    pub fn format_table(&self) -> String {
        let mut out = format!(
            "artefact\t{}\nrecord_id\t{}\nbasis\t{}\tcomputed_tier\t{}\npurpose\tallowed\tscope\tconditions\tbasis\tprovisional_expiry\n",
            esc_tsv(&self.artefact), self.record_id.as_str(), esc_tsv(&self.basis), self.computed_tier
        );
        for row in &self.rows {
            let conds: Vec<String> = row.conditions.iter().map(Condition::encode_token).collect();
            let cond_str = if conds.is_empty() { "-".to_owned() } else { conds.join(",") };
            let prov = row.provisional_expiry.map_or_else(|| "-".to_owned(), |d| d.to_string());
            let _ = writeln!(out, "{}\t{}\t{}\t{}\t{}\t{}", row.purpose.as_str(), row.allowed, esc_tsv(&row.scope), cond_str, esc_tsv(&row.basis), prov);
        }
        out
    }
}

fn ancestor_frozen(rec: &RightsRecord, by_id: &BTreeMap<String, &RightsRecord>, latch: &FreezeLatch, seen: &mut BTreeSet<String>) -> bool {
    if latch.is_frozen(rec.subject.id()).is_some() || latch.is_frozen(rec.id.as_str()).is_some() {
        return true;
    }
    if !seen.insert(rec.id.as_str().to_owned()) { return false; }
    rec.inherits_from.iter().any(|pid| {
        latch.is_frozen(pid.as_str()).is_some()
            || by_id.get(pid.as_str()).is_some_and(|p| ancestor_frozen(p, by_id, latch, seen))
    })
}

fn resolve_effective<'a>(
    rec: &'a RightsRecord, by_id: &BTreeMap<String, &'a RightsRecord>, visited: &mut BTreeSet<String>,
) -> RightsRecord {
    if !visited.insert(rec.id.as_str().to_owned()) {
        let mut out = rec.clone();
        out.grants.clear();
        return out;
    }
    if rec.inherits_from.is_empty() || matches!(rec.basis, RightsBasis::FactsOnly { .. } | RightsBasis::Statute { .. }) {
        visited.remove(rec.id.as_str());
        return rec.clone();
    }
    let parents: Vec<RightsRecord> = rec.inherits_from.iter()
        .filter_map(|pid| by_id.get(pid.as_str()).map(|p| resolve_effective(p, by_id, visited)))
        .collect();
    visited.remove(rec.id.as_str());
    let mut out = rec.clone();
    if parents.len() != rec.inherits_from.len() {
        out.grants.clear();
        return out;
    }
    let mut refs: Vec<&RightsRecord> = Vec::with_capacity(parents.len() + 1);
    refs.push(rec);
    refs.extend(parents.iter());
    out.grants = meet_grants(&refs);
    for p in &parents {
        if let Some(e) = p.expiry {
            out.expiry = Some(out.expiry.map_or(e, |cur| cur.min(e)));
        }
    }
    out
}

pub fn audit_artefact(
    artefact_id: &str, records: &BTreeMap<String, RightsRecord>, as_of: Date, freeze: Option<&FreezeLatch>,
) -> Result<RightsProfile> {
    let rec = records.get(artefact_id)
        .or_else(|| records.values().find(|r| r.id.as_str() == artefact_id))
        .ok_or_else(|| bad(format!("artefact `{artefact_id}` has no RightsRecord (§33.7)"), "create a two-curator RightsRecord"))?;
    let by_id: BTreeMap<String, &RightsRecord> = records.values().map(|r| (r.id.as_str().to_owned(), r)).collect();
    let effective = resolve_effective(rec, &by_id, &mut BTreeSet::new());
    let is_frozen = freeze.is_some_and(|l| ancestor_frozen(rec, &by_id, l, &mut BTreeSet::new()));
    let basis_str = effective.basis.label();
    let mut rows = Vec::with_capacity(Purpose::ALL.len());

    for purpose in Purpose::ALL {
        let active_base = (!is_frozen && !matches!(effective.basis, RightsBasis::Unknown))
            .then(|| effective.grants.get(&purpose))
            .flatten()
            .filter(|g| g.allowed && !g.conditions.iter().any(|c| matches!(c, Condition::Expiry(d) if as_of >= *d)));
        let active_prov = (!is_frozen).then(|| effective.provisional.iter()
            .find(|pg| pg.purpose == purpose && pg.superseded_by.is_none() && as_of < pg.expiry)).flatten();
        let probe = |scopes: &[PurposeScope]| UseContext {
            purpose,
            commercial: !scopes.contains(&PurposeScope::NonCommercialOnly),
            internal: scopes.contains(&PurposeScope::InternalOnly),
            named_scope: scopes.iter().find_map(|s| match s { PurposeScope::Named(n) => Some(n.clone()), _ => None }),
            as_of,
        };
        let base_ok = active_base.and_then(|g| {
            let scopes: Vec<PurposeScope> = g.all_scopes().cloned().collect();
            evaluate_use(&effective, &probe(&scopes), freeze).ok()
                .map(|d| (true, scopes.iter().map(PurposeScope::encode_token).collect::<Vec<_>>().join("&"), d.conditions, None))
        });
        let (allowed, scope, conditions, provisional_expiry) = base_ok
            .or_else(|| active_prov.and_then(|pg| {
                evaluate_use(&effective, &probe(std::slice::from_ref(&pg.scope)), freeze).ok()
                    .map(|d| (true, pg.scope.encode_token(), d.conditions, Some(pg.expiry)))
            }))
            .unwrap_or_else(|| (false, "-".to_owned(), Vec::new(), None));
        rows.push(PurposeAuditRow { purpose, allowed, scope, conditions, basis: basis_str.clone(), provisional_expiry });
    }
    Ok(RightsProfile {
        artefact: effective.subject.id().to_owned(), record_id: effective.id.clone(),
        basis: basis_str, computed_tier: tier_of(&effective, as_of), rows,
    })
}
