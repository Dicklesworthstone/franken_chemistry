//! Grant composition (NL-07; §6.7 Permission row; INV-CLM-06, INV-CLM-07, INV-RUNG-05; BD-450.06).
//!
//! "The composite holds only grants that every load-bearing input supports, each carried by a registered implication
//! rule (§6.4) or declared monotone map, then intersected with the consuming law's own grant." Here:
//! - a refusal on any load-bearing input absorbs: the composite is refused with it (INV-CLM-07);
//! - `PriorUse` survives by IR-1 when every load-bearing input holds some grant;
//! - a `RankGrant` survives only when every load-bearing input holds one in the same family, scored quantity, risk
//!   contract and input-coordinate map scope, and the step declares a monotone map that is monotone on its declared
//!   domain (checked on its grid), with any other input fixed or bounded; it retains the largest input separation,
//!   carried in input coordinates, basis the map. A missing map refuses a later `Rank` use with
//!   `FCHEM-CLM-NO-MONOTONE-MAP` when the step crosses scales; a map that reverses or ties on its grid, a
//!   non-monotone map, or a multi-input map drops the composite to `Prior`;
//! - no implication rule carries a contrast or a threshold through a composition step: those come only from the
//!   composite's own GR-3 record or (M2, BD-459) its own `EndpointValidation` (GR-8, NL-70), which is uninhabited here;
//! - the result is intersected with the kinds the consuming law accepts.
//!
//! Declared maps arrive as an argument, so this crate never depends on the slot registry (`SlotSpec.monotone_maps`,
//! BD-048); the wiring is exercised at BD-136.

use super::UsePermission;
use super::endpoint::{
    EndpointQueryContext, EndpointValidation, check_endpoint_inputs_gr0, check_endpoint_scope,
    endpoint_scope_refusal, parse_policy_fingerprint_b3,
};
use super::types::{
    GrantBasis, GrantEntry, GrantSet, OperationGrant, PriorUse, Withheld, exceeded, no_implication,
};
use crate::claim::ClaimId;
use crate::refs::MonotoneMapRef;
use crate::refusal::{Refusal, RefusalCode, Result};

/// One input's grants, or its refusal.
#[derive(Clone, Copy, Debug)]
pub enum GrantInput<'a> {
    Granted(&'a GrantSet),
    Refused(&'a Refusal),
}

/// One input of a composition step.
#[derive(Clone, Copy, Debug)]
pub struct GrantInputLink<'a> {
    pub input: GrantInput<'a>,
    pub load_bearing: bool,
}

/// A map the step declares monotone on `domain`; composition samples it on `grid` evenly spaced points and refuses on
/// any reversal or tie [U: the parent's default: sampled over the declared domain at the fixture's grid].
#[derive(Clone, Copy)]
pub struct DeclaredMonotoneMap<'a> {
    pub id: MonotoneMapRef,
    pub increasing: bool,
    pub domain: (f64, f64),
    pub grid: u32,
    pub eval: &'a dyn Fn(f64) -> f64,
}

impl std::fmt::Debug for DeclaredMonotoneMap<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeclaredMonotoneMap")
            .field("id", &self.id)
            .field("increasing", &self.increasing)
            .field("domain", &self.domain)
            .field("grid", &self.grid)
            .finish_non_exhaustive()
    }
}

impl DeclaredMonotoneMap<'_> {
    /// `Err(x)` at the first grid point where the map is not strictly monotone in its declared direction.
    pub fn check(&self) -> std::result::Result<(), f64> {
        let (lo, hi) = self.domain;
        if !(lo.is_finite() && hi.is_finite() && lo < hi) || self.grid < 2 {
            return Err(lo);
        }
        let steps = f64::from(self.grid - 1);
        let mut previous = (self.eval)(lo);
        for i in 1..self.grid {
            let x = lo + (hi - lo) * f64::from(i) / steps;
            let y = (self.eval)(x);
            let ok = y.is_finite()
                && previous.is_finite()
                && if self.increasing {
                    y > previous
                } else {
                    y < previous
                };
            if !ok {
                return Err(x);
            }
            previous = y;
        }
        Ok(())
    }
}

/// One composition step's grant-axis declaration.
#[derive(Clone, Copy, Debug)]
pub struct GrantStep<'a> {
    /// The composite claim the result is bound to.
    pub composite: ClaimId,
    /// The map the step declares monotone, if any.
    pub map: Option<DeclaredMonotoneMap<'a>>,
    /// Whether the step crosses scales (a rank use across scales needs a declared monotone map, INV-CLM-06).
    pub crosses_scale: bool,
    /// Whether every load-bearing input but one is fixed or bounded (INV-RUNG-05).
    pub others_fixed_or_bounded: bool,
    /// The consuming law's own grant: the kinds it accepts.
    pub law_accepts: &'a [UsePermission],
    /// GR-8 for the composite's own validated endpoint (NL-70): uninhabited before BD-459.
    pub endpoint_validation: Option<&'a EndpointValidation>,
}

fn monotone_refusal(crosses: bool, why: String) -> Refusal {
    if crosses {
        Refusal::new(
            RefusalCode::NoMonotoneMap,
            format!("Rank crosses scales {why}; the composite drops to Prior (INV-CLM-06)"),
            "Declare a monotone map for the step (SlotSpec.monotone_maps), monotone on its domain, with other inputs \
             fixed or bounded.",
        )
    } else {
        no_implication(
            UsePermission::Rank,
            &format!("the step's map {why}: the composite drops to Prior (§6.7)"),
        )
    }
}

/// NL-07 composition of grants (module docs). `Err` when a load-bearing input is refused (it absorbs), when no input
/// is load-bearing, or when the inputs were granted under different permission policies.
pub fn compose_grants(inputs: &[GrantInputLink<'_>], step: &GrantStep<'_>) -> Result<GrantSet> {
    compose_grants_inner(inputs, step, None)
}

/// NL-07 composition of grants with an explicit GR-8 [`EndpointQueryContext`] when
/// `step.endpoint_validation` is `Some(...)` (BD-459.02). Refused load-bearing inputs absorb first
/// (GR-0 preservation); a matching `EndpointValidation` attaches ONLY to `step.composite` and
/// mutates no input component `GrantSet`.
pub fn compose_grants_with_endpoint(
    inputs: &[GrantInputLink<'_>],
    step: &GrantStep<'_>,
    query: &EndpointQueryContext<'_>,
) -> Result<GrantSet> {
    compose_grants_inner(inputs, step, Some(query))
}

fn compose_grants_inner(
    inputs: &[GrantInputLink<'_>],
    step: &GrantStep<'_>,
    endpoint_query: Option<&EndpointQueryContext<'_>>,
) -> Result<GrantSet> {
    let mut sets = Vec::new();
    for link in inputs.iter().filter(|l| l.load_bearing) {
        match link.input {
            GrantInput::Refused(refusal) => return Err(refusal.clone()),
            GrantInput::Granted(set) => sets.push(set),
        }
    }
    if let Some(eq) = endpoint_query {
        check_endpoint_inputs_gr0(eq.input_states)?;
    }
    let first = *sets.first().ok_or_else(|| {
        no_implication(
            UsePermission::SeedPrior,
            "a composite with no load-bearing input has no support",
        )
    })?;
    if sets
        .iter()
        .any(|s| s.policy_fingerprint() != first.policy_fingerprint())
    {
        return Err(exceeded(
            "the load-bearing inputs were granted under different permission policies",
            "Re-grant every input under one policy before composing.",
        ));
    }
    let policy = first.policy_fingerprint().to_owned();
    let law = |kind: UsePermission| step.law_accepts.contains(&kind);
    let outside_law = |kind: UsePermission| {
        Withheld::new(
            kind,
            exceeded(
                format!(
                    "the consuming law's own grant does not accept {kind} (NL-07 intersection)"
                ),
                "Request a kind the consuming law accepts.",
            ),
        )
    };
    let mut entries = Vec::new();
    let mut withheld = Vec::new();
    // PriorUse, IR-1.
    if sets.iter().all(|s| !s.is_empty()) {
        if law(UsePermission::SeedPrior) {
            entries.push(GrantEntry::new(
                OperationGrant::PriorUse(PriorUse::new()),
                GrantBasis::Ir1,
            ));
        } else {
            withheld.push(outside_law(UsePermission::SeedPrior));
        }
    } else {
        for kind in UsePermission::KINDS {
            withheld.push(Withheld::new(
                kind,
                no_implication(
                    kind,
                    "a load-bearing input holds no grant, so the composite holds none (NL-07)",
                ),
            ));
        }
    }
    // Rank, through a declared monotone map only.
    let ranks: Vec<_> = sets
        .iter()
        .map(|s| {
            s.of_kind(UsePermission::Rank)
                .find_map(|e| match e.grant() {
                    OperationGrant::RankGrant(r) => Some(r.clone()),
                    _ => None,
                })
        })
        .collect();
    if ranks.iter().all(Option::is_some) {
        let ranks: Vec<_> = ranks.into_iter().flatten().collect();
        let family = ranks[0].family();
        let intersection = ranks[1..]
            .iter()
            .try_fold(ranks[0].clone(), |current, rank| current.intersection(rank));
        let verdict = if ranks.iter().any(|r| r.family() != family) {
            Err(no_implication(
                UsePermission::Rank,
                "the inputs' RankGrants are for different families",
            ))
        } else if intersection.is_none() {
            Err(no_implication(
                UsePermission::Rank,
                "the inputs' RankGrants have incompatible scored quantities, risk contracts or input-coordinate \
                 map scopes; no registered rule joins these scopes (NL-07)",
            ))
        } else if sets.len() > 1 && !step.others_fixed_or_bounded {
            Err(monotone_refusal(
                step.crosses_scale,
                "through a multi-input map with other inputs free".into(),
            ))
        } else {
            match &step.map {
                None => Err(monotone_refusal(
                    step.crosses_scale,
                    "without a declared monotone map".into(),
                )),
                Some(map) => match map.check() {
                    Err(x) => Err(monotone_refusal(
                        step.crosses_scale,
                        format!(
                            "through a map declared monotone that is not monotone on its domain (at x = {x})"
                        ),
                    )),
                    Ok(()) => Ok((
                        map.id,
                        intersection.expect("an incompatible rank scope was refused above"),
                    )),
                },
            }
        };
        match verdict {
            Ok((map, rank)) if law(UsePermission::Rank) => entries.push(GrantEntry::new(
                OperationGrant::RankGrant(rank.through_map(map)),
                GrantBasis::MonotoneMap(map),
            )),
            Ok(_) => withheld.push(outside_law(UsePermission::Rank)),
            Err(refusal) => withheld.push(Withheld::new(UsePermission::Rank, refusal)),
        }
    } else {
        withheld.push(Withheld::new(
            UsePermission::Rank,
            no_implication(
                UsePermission::Rank,
                "a load-bearing input holds no RankGrant (NL-07)",
            ),
        ));
    }
    for kind in [
        UsePermission::AnchoredDelta,
        UsePermission::AbsoluteThreshold,
    ] {
        withheld.push(Withheld::new(
            kind,
            no_implication(
                kind,
                "no implication rule carries it through a composition step; only the composite's own record (GR-3) or \
                 its own EndpointValidation (GR-8, NL-70) grants it",
            ),
        ));
    }
    let mut endpoint_rung_out = None;
    if let Some(validation) = step.endpoint_validation {
        let query = endpoint_query.ok_or_else(|| {
            endpoint_scope_refusal(
                "EndpointValidation offered to compose_grants without EndpointQueryContext (use compose_grants_with_endpoint)"
                    .into(),
                "Call compose_grants_with_endpoint with an EndpointQueryContext naming all six bound axes.",
            )
        })?;
        let active_fp = parse_policy_fingerprint_b3(&policy)?;
        check_endpoint_scope(validation, step.composite, active_fp, query)
            .map_err(|mismatch| mismatch.refusal)?;
        entries.push(GrantEntry::with_guarantee(
            OperationGrant::ThresholdGrant(validation.to_threshold_grant()),
            GrantBasis::Gr8,
            validation.guarantee().id(),
        ));
        endpoint_rung_out = Some(validation.endpoint_rung().clone());
    }
    let mut assembled = GrantSet::assemble(step.composite, policy, entries, withheld);
    if let Some(er_rung) = endpoint_rung_out {
        assembled = assembled.with_endpoint_rung(er_rung);
    }
    Ok(assembled)
}

#[cfg(test)]
mod tests;
