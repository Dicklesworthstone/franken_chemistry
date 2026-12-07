//! Per-purpose grant joins (meet) with the counsel-attributed `FactsOnly` / `Statute` exception (BD-550.03; §33.7).

use std::collections::{BTreeMap, BTreeSet};

use crate::refusal::Result;
use super::types::{Attribution, Condition, CuratorId, Date, Grant, Purpose, PurposeScope, RightsBasis, RightsRecord, RightsRecordDraft, RightsSubject, bad};

/// Compute the conjunction of two scope predicate sets, returning `None` if unrepresentable.
pub fn meet_scopes(a: &[PurposeScope], b: &[PurposeScope]) -> Option<(PurposeScope, Vec<PurposeScope>)> {
    let mut preds: BTreeSet<PurposeScope> = a.iter().chain(b.iter()).filter(|s| **s != PurposeScope::AnyUse).cloned().collect();
    if preds.is_empty() { return Some((PurposeScope::AnyUse, Vec::new())); }
    if preds.iter().any(|s| matches!(s, PurposeScope::Named(_))) && preds.len() > 1 { return None; }
    let first = preds.pop_first()?;
    Some((first, preds.into_iter().collect()))
}

fn meet_two_grants(a: &Grant, b: &Grant) -> Option<Grant> {
    if !a.allowed || !b.allowed { return None; }
    let sa: Vec<PurposeScope> = a.all_scopes().cloned().collect();
    let sb: Vec<PurposeScope> = b.all_scopes().cloned().collect();
    let (scope, conjoined_scopes) = meet_scopes(&sa, &sb)?;
    let mut conditions: Vec<Condition> = a.conditions.iter().chain(b.conditions.iter()).cloned().collect();
    conditions.sort();
    conditions.dedup();
    Some(Grant { allowed: true, scope, conjoined_scopes, conditions })
}

/// Per-purpose meet over `inputs`; adding an input never widens; any `Unknown` input yields empty grants.
pub fn meet_grants(inputs: &[&RightsRecord]) -> BTreeMap<Purpose, Grant> {
    let Some((first, rest)) = inputs.split_first() else { return BTreeMap::new(); };
    if matches!(first.basis, RightsBasis::Unknown) { return BTreeMap::new(); }
    let mut acc: BTreeMap<Purpose, Grant> = first.grants.iter().filter(|(_, g)| g.allowed).map(|(p, g)| (*p, g.clone())).collect();
    for input in rest {
        if matches!(input.basis, RightsBasis::Unknown) { return BTreeMap::new(); }
        acc = acc.into_iter().filter_map(|(p, cg)| input.grants.get(&p).and_then(|o| meet_two_grants(&cg, o)).map(|j| (p, j))).collect();
    }
    acc
}

pub struct DeriveRequest<'a> {
    pub subject_id: String,
    pub inputs: Vec<&'a RightsRecord>,
    pub basis: RightsBasis,
    pub independent_grants: Option<BTreeMap<Purpose, Grant>>,
    pub jurisdiction: Vec<String>,
    pub expiry: Option<Date>,
    pub attribution: Option<Attribution>,
    pub evidence: Vec<String>,
    pub rationale: String,
    pub signed_by: [CuratorId; 2],
}

pub fn derive_record(req: DeriveRequest<'_>) -> Result<RightsRecord> {
    if req.inputs.is_empty() {
        return Err(bad("derived RightsRecord requires >= 1 input record", "supply upstream inputs"));
    }
    let allows_override = matches!(req.basis, RightsBasis::FactsOnly { .. } | RightsBasis::Statute { .. });
    let (grants, used_override) = match req.independent_grants {
        Some(explicit) if allows_override => (explicit, true),
        Some(_) => return Err(bad("derived grants cannot be hand-set without FactsOnly or Statute basis (§33.7)", "omit independent_grants or cite FactsOnly/Statute")),
        None => (meet_grants(&req.inputs), false),
    };
    let mut expiry = req.expiry;
    if !used_override {
        for inp in &req.inputs {
            if let Some(e) = inp.expiry { expiry = Some(expiry.map_or(e, |cur| cur.min(e))); }
        }
    }
    RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::DerivedArtefact(req.subject_id),
        grants, provisional: Vec::new(), basis: req.basis, jurisdiction: req.jurisdiction, expiry,
        attribution: req.attribution, inherits_from: req.inputs.iter().map(|r| r.id.clone()).collect(),
        evidence: req.evidence, rationale: req.rationale, signed_by: req.signed_by,
    })
}
