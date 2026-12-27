//! NL-01 (§7.4; G-DATA-01; L1 of §7.5): no computed value is written as an `observation` row.
//!
//! Type level: `ClaimOrigin::Measured` arises only through fchem-claim's ingest capability, and [`super::check_role`]
//! takes a whole origin. Lint level, over a pack as built or on disk:
//!
//! - the role bound in the composite admits the bound origin class ([`super::check_role_class`]: an observation or
//!   reference pack takes `Measured` only, a calibrated card `Calibrated` only);
//! - a computed claim has zero observations: a `Computed` pack whose compiled claims reference an `ObservationDataset`
//!   is a rung output written as an observation row (§32.10's planted form, a rung output emitted as a
//!   `material-tsv-v1` scalar);
//! - a computed claim has run-record provenance: a `Computed` pack names its run receipt (the sidecar's input
//!   selection, or the `ClaimOrigin` the emitter was given);
//! - an undeclared or unreadable origin on a corpus pack fails closed, and so do unreadable claims on a `Computed`
//!   pack (`claims-unreadable`, `Rule::CorpusLayout`, uncatalogued): an empty claim list has no observations to find.
//!
//! The role and zero-observation arms raise `FCHEM-DATA-ROLE-DESTINATION` (§29.6: a record whose provenance roles or
//! root bar the destination); the run-provenance arm is uncatalogued (`Rule::RunProvenance`).

use super::{Check, Defect, Finding, Form, RuleId, Subject, check_role_class};
use crate::pack::PackRole;
use crate::refusal::{Refusal, Rule};
use fchem_claim::origin::OriginClass;

/// The NL-01 check.
#[derive(Clone, Copy, Debug, Default)]
pub struct Nl01;

impl Check for Nl01 {
    fn rule(&self) -> RuleId {
        RuleId::Nl01
    }

    fn check(&self, s: &Subject) -> Vec<Finding> {
        let mut out = Vec::new();
        let finding = |defect, refusal| Finding::new(RuleId::Nl01, s, defect, refusal);
        // Enforce the same boundary as check_pack_in even for direct
        // placement and root lint, which do not require a sealed corpus.
        // Transients have no corpus role. NL-08 checks their ledger path.
        if s.form != Form::ComputedTransient
            && let Some(target) = s.target.as_deref()
        {
            let inferred = s.role == Some(PackRole::LatentState);
            if let Err(refusal) = super::check_inference_target(target, inferred, &s.pack_id) {
                out.push(finding(Defect::InferencePlacement, refusal));
            }
        }
        let Some(origin) = s.origin else {
            if s.form == Form::CorpusPack {
                out.push(finding(
                    Defect::OriginUndeclared,
                    Refusal::new(
                        Rule::RoleDestination,
                        format!("{}: the pack binds no readable origin", s.pack_id),
                        "re-emit the pack; its COMPOSITE and sidecar bind the origin of every value",
                    ),
                ));
            }
            return out;
        };
        if let Some(role) = s.role
            && let Err(refusal) = check_role_class(role, origin)
        {
            out.push(finding(Defect::ComputedAsObservation, refusal));
        }
        if origin == OriginClass::Computed {
            // Unreadable claims are a finding, never an empty list that has no observations to find.
            if let Some(refusal) = s.claims_unread_refusal() {
                out.push(finding(Defect::ClaimsUnreadable, refusal));
            }
            for claim in s.claims.iter().filter(|c| c.observations > 0) {
                out.push(finding(
                    Defect::ComputedWithObservations,
                    Refusal::new(
                        Rule::RoleDestination,
                        format!(
                            "{}: computed claim {} references {} observation dataset(s)",
                            s.pack_id, claim.id, claim.observations
                        ),
                        "a computed claim has zero observations: keep it as an Estimated claim or in a computed \
                         transient pack under ledger/computed/, never as an observation row",
                    ),
                ));
            }
            if s.run_record.is_none() {
                out.push(finding(
                    Defect::ComputedWithoutRun,
                    Refusal::new(
                        Rule::RunProvenance,
                        format!("{}: computed claims name no run receipt", s.pack_id),
                        "bind the run receipt the values came from (the sidecar's input selection, run:b3:<hex64>)",
                    ),
                ));
            }
        }
        out
    }
}
