//! NL-08 (§7.4, §32.7 item 4, §32.8; DR-X3-10): computed transient packs carry a `fchem.sidecar.v1` (origin, role,
//! wire version, input selection) and are refused as observations, holdout data or positive endpoints, including on
//! worker re-import. This is the pack-side check; the worker-side re-import guard (`fchem-wire`, §43) is out of scope.
//!
//! - Every corpus pack carries a sidecar that parses and agrees with its `COMPOSITE` on origin and role.
//! - A computed transient pack carries a sidecar with origin `Computed`, role `computed-transient` and an input
//!   selection that names its run receipt (`run:b3:<hex64>`), and is offered only at a `ledger/computed` target
//!   outside every corpus partition (§32.7 item 4).
//! - Computed material (a computed transient pack, a worker trace, or any `Computed` origin) offered as an observation
//!   (explicitly, or by an observation or reference role), as holdout data or as a positive endpoint is a finding,
//!   one per use.
//!
//! The plan names no §29.6 code for NL-08: sidecar findings are `Rule::Sidecar`, use findings `Rule::ComputedUse`,
//! both uncatalogued.

use super::{Check, Defect, Finding, Form, Part, RuleId, Subject, Use, is_chemdb};
use crate::pack::computed::is_ledger_computed;
use crate::pack::{PackRole, SidecarRole, hex};
use crate::refusal::{Refusal, Rule};
use fchem_claim::origin::OriginClass;
use std::collections::BTreeSet;

/// A worker reply offered for import: the run it came from, the protocol it answered and the digest of its trace.
/// Worker replies are `ProtocolTrace` plus evidence, never a pack (§7.4 NL-08 type level).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerTrace {
    pub run: [u8; 32],
    pub protocol: String,
    pub trace: [u8; 32],
}

impl Subject {
    /// A worker trace offered for import into `pack_id` (a holdout row, an observation, …; add the use with
    /// [`Subject::with_use`]).
    pub fn worker_trace(pack_id: &str, trace: &WorkerTrace) -> Self {
        Self {
            pack_id: pack_id.to_owned(),
            form: Form::WorkerTrace,
            origin: Some(OriginClass::Computed),
            role: None,
            claims: Vec::new(),
            claims_unread: None,
            run_record: Some(trace.run),
            rights: None,
            citation: None,
            target: None,
            provenance: Part::Absent,
            sidecar: Part::Absent,
            uses: BTreeSet::new(),
        }
    }
}

fn sidecar_refusal(why: String) -> Refusal {
    Refusal::new(
        Rule::Sidecar,
        why,
        "regenerate the pack with its fchem.sidecar.v1 (origin, role, wire version, consumer, input selection)",
    )
}

/// The NL-08 check.
#[derive(Clone, Copy, Debug, Default)]
pub struct Nl08;

impl Check for Nl08 {
    fn rule(&self) -> RuleId {
        RuleId::Nl08
    }

    fn check(&self, s: &Subject) -> Vec<Finding> {
        let mut out = Vec::new();
        let finding = |defect, refusal| Finding::new(RuleId::Nl08, s, defect, refusal);
        if s.form != Form::WorkerTrace {
            match &s.sidecar {
                Part::Absent => out.push(finding(
                    Defect::SidecarMissing,
                    sidecar_refusal(format!("{}: no fchem.sidecar.v1", s.pack_id)),
                )),
                Part::Malformed(why) => out.push(finding(
                    Defect::SidecarMalformed,
                    sidecar_refusal(format!("{}: {why}", s.pack_id)),
                )),
                Part::Present(sidecar) => match s.form {
                    Form::ComputedTransient => {
                        if sidecar.origin != OriginClass::Computed
                            || sidecar.role != SidecarRole::ComputedTransient
                        {
                            out.push(finding(
                                Defect::SidecarDisagrees,
                                sidecar_refusal(format!(
                                    "{}: a computed transient's sidecar says {} / {}",
                                    s.pack_id,
                                    sidecar.origin.as_str(),
                                    sidecar.role.as_str()
                                )),
                            ));
                        }
                        if sidecar.run().is_none() {
                            out.push(finding(
                                Defect::SidecarMalformed,
                                sidecar_refusal(format!(
                                    "{}: input selection {:?} names no run receipt",
                                    s.pack_id, sidecar.input_selection
                                )),
                            ));
                        }
                    }
                    _ => {
                        let agrees = Some(sidecar.origin) == s.origin
                            && s.role.map(SidecarRole::Pack) == Some(sidecar.role);
                        if !agrees {
                            out.push(finding(
                                Defect::SidecarDisagrees,
                                sidecar_refusal(format!(
                                    "{}: sidecar says {} / {}, the composite {} / {}",
                                    s.pack_id,
                                    sidecar.origin.as_str(),
                                    sidecar.role.as_str(),
                                    s.origin.map_or("-", OriginClass::as_str),
                                    s.role.map_or("-", PackRole::as_str)
                                )),
                            ));
                        }
                    }
                },
            }
        }
        // A computed transient lives only under ledger/computed/ (§32.7 item 4), never in a corpus partition: its
        // claims.tsv has no COMPOSITE, so at a chemdb target nothing else (the seal scan excepted) would stop it.
        if s.form == Form::ComputedTransient
            && let Some(target) = &s.target
            && (!is_ledger_computed(target) || is_chemdb(target))
        {
            out.push(finding(
                Defect::ComputedOutsideLedger,
                Refusal::new(
                    Rule::ComputedUse,
                    format!(
                        "{}: a computed transient pack offered at {}, not ledger/computed",
                        s.pack_id,
                        target.display()
                    ),
                    "place computed transient packs under ledger/computed/ only (§32.7 item 4); never in a corpus \
                     partition",
                ),
            ));
        }
        if s.computed() {
            let mut uses = s.uses.clone();
            if matches!(s.role, Some(PackRole::Observation | PackRole::Reference)) {
                uses.insert(Use::Observation);
            }
            for offered in uses {
                let defect = match offered {
                    Use::Observation => Defect::ComputedOfferedAsObservation,
                    Use::Holdout => Defect::ComputedOfferedAsHoldout,
                    Use::PositiveEndpoint => Defect::ComputedOfferedAsPositiveEndpoint,
                };
                let what = match s.form {
                    Form::WorkerTrace => "a worker trace",
                    Form::ComputedTransient => "a computed transient pack",
                    Form::CorpusPack => "a computed pack",
                };
                out.push(finding(
                    defect,
                    Refusal::new(
                        Rule::ComputedUse,
                        format!(
                            "{}: {what} (run {}) offered as {}",
                            s.pack_id,
                            s.run_record.map_or("unnamed".to_owned(), |r| format!("b3:{}", hex(&r))),
                            offered.as_str()
                        ),
                        "computed values are never observations, holdout data or positive endpoints: keep them in \
                         ledger/computed and score them against measured data",
                    ),
                ));
            }
        }
        out
    }
}
