//! The proxy-transfer check (BD-068.06; plan §29.6, §37.2 INV-WEDGE-05, §39.10, §40.5, §51.1 KILL-WEDGE-14, §54.0
//! rule 7): no formulation claim is published on the strength of gate results.
//!
//! A formulation-level claim names the formulation (`CandidateDesignRef`), the property it states (`ClaimKey`) and its
//! evidence chain. [`check`] decides each citation's eligibility from its provenance, never from a gate's registry tag:
//!
//! - a gate result ([`GateCitation`]) is never formulation evidence, whatever its label says: the homopolymer Tg, pure
//!   PCM and synthetic-oracle proxies, an unlabelled or unknown class, or a label that names a measured pair;
//! - a cited claim ([`MeasuredCitation`]) is an eligible formulation-level measured pair only when its origin is
//!   `Measured` (the sealed ingest witness, NL-01), its subject is the claimed formulation's design, its key is the
//!   claimed property and its form is not a refusal. Anything else (a model output, a component's or another
//!   formulation's measurement, another property) is a proxy for this purpose.
//!
//! Outcomes, in order:
//!
//! 1. no eligible pair: `FCHEM-CLM-PROXY-TRANSFER`; on a journey that declares a flagship (the §51.1 trigger, "a J-A
//!    or J-B formulation-level claim") KILL-WEDGE-14 fires: the row is withdrawn and the kill status records
//!    `CriterionNotMet`, `Inconclusive` and `Stop` with the §51.1 fallback text;
//! 2. an eligible pair beside a gate citation: `FCHEM-CLM-GATE-AS-EVIDENCE`, naming the gate citation, with no kill
//!    event (§29.6, refusal no. 959);
//! 3. an eligible pair beside a non-gate proxy claim: `FCHEM-CLM-PROXY-TRANSFER` naming that citation, with no kill
//!    event (the chain does not cite only proxies);
//! 4. otherwise the claim publishes citing only its eligible pairs; on a flagship journey KILL-WEDGE-14 is measured
//!    and does not fire (`CriterionMet`, `Inconclusive`, `Continue`).
//!
//! Gate results may stay on the audit/provenance side ([`FormulationClaim::provenance`]), which the check never reads
//! as evidence. Which journeys carry a flagship is data (`data/journeys/INDEX.toml`, INV-WEDGE-01): this crate holds no
//! journey or flagship identifier and fires the kill for every journey that declares a flagship tag. A third flagship
//! is not adopted (OPEN-WEDGE-06), so at M0 that set is exactly §51.1's two; were one adopted, firing for it is the
//! fail-closed reading until §51.1 says otherwise.
//!
//! The kill register and the ledger do not exist yet (BD-063): a fired kill is the refusal plus the [`KillStatus`]
//! record a caller writes to its JSON-lines log. From M1 the G-GYM-15 passport audit runs the same check over journey
//! receipts (BD-100).
//!
//! Green does NOT prove that an eligible pair's measurement is right, that it was taken on a specimen of this exact
//! formulation (a `Specimen` subject is not traced to its design here: fchem-specimen has no such accessor, so it is
//! refused as not formulation-level), or anything about the formulation's performance.

use crate::claim::{ChemClaim, ClaimId, ClaimKey};
use crate::evidence_bridge::ClaimValue;
use crate::form::{ClaimForm, SubjectRef};
use crate::refs::CandidateDesignRef;
use crate::refusal::{Refusal, RefusalCode};

/// The kill this check measures.
pub const KILL_ID: &str = "KILL-WEDGE-14";

/// KILL-WEDGE-14's §51.1 fallback, verbatim. No registered policy names another action, so a fired kill records
/// `Stop` with this text (§54.0 rule 7; the bead's [U] default).
pub const FALLBACK: &str =
    "Claim-integrity defect: withdraw the row, re-run the passport audit over its consumers";

/// The kill-status record's schema line.
pub const KILL_STATUS_SCHEMA: &str = "fchem.kill-status.v1";

/// The journey a formulation claim is published on, as journey data declares it (never a constant of this crate).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimJourney {
    /// The journey id.
    pub journey: String,
    /// The journey's flagship tag from its `INDEX.toml` row; `None` (or blank) for a journey with no flagship.
    pub flagship: Option<String>,
}

impl ClaimJourney {
    /// Whether the journey declares a flagship: the claims KILL-WEDGE-14 covers.
    pub fn is_flagship(&self) -> bool {
        self.flagship
            .as_deref()
            .is_some_and(|t| !t.trim().is_empty())
    }
}

/// A gate result cited in an evidence chain. Its label is recorded for the refusal text and never read to decide
/// eligibility: every gate result is non-evidence for a formulation claim (INV-WEDGE-05).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateCitation {
    /// The gate id.
    pub gate: String,
    /// The registry's proxy-class label (`homopolymer-tg`, `pure-pcm`, `synthetic-oracle`, …), if any.
    pub label: Option<String>,
    /// The digest of the gate record cited.
    pub record: [u8; 32],
}

impl GateCitation {
    fn describe(&self) -> String {
        format!(
            "gate {} ({})",
            self.gate,
            self.label.as_deref().unwrap_or("unlabelled")
        )
    }
}

/// A claim cited as a formulation-level measured pair. Built only from a real [`ChemClaim`], so its provenance facts
/// are the claim's own and cannot be asserted by a caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeasuredCitation {
    claim: ClaimId,
    measured: bool,
    design: Option<CandidateDesignRef>,
    key: ClaimKey,
    refusal_form: bool,
}

impl MeasuredCitation {
    /// The citation of `claim`.
    pub fn of<T: ClaimValue>(claim: &ChemClaim<T>) -> Self {
        Self {
            claim: claim.id(),
            measured: claim.origin().is_measured(),
            design: match claim.subject().subject {
                SubjectRef::Design(d) => Some(d),
                SubjectRef::Specimen(_) => None,
            },
            key: claim.key().clone(),
            refusal_form: matches!(claim.form(), ClaimForm::NoUsefulBound { .. }),
        }
    }

    /// The cited claim's id.
    pub fn claim(&self) -> ClaimId {
        self.claim
    }

    /// `Ok` when the citation is an independently eligible formulation-level measured pair for `design`'s `key`;
    /// otherwise why it is not.
    pub fn eligibility(&self, design: &CandidateDesignRef, key: &ClaimKey) -> Result<(), String> {
        let id = self.claim.display();
        if !self.measured {
            return Err(format!(
                "{id} is not a measurement (its origin is not Measured)"
            ));
        }
        match self.design {
            None => {
                return Err(format!(
                    "{id} is a specimen-level measurement, not traced to the formulation's design"
                ));
            }
            Some(d) if d != *design => {
                return Err(format!(
                    "{id} measures {}, not the claimed formulation {}",
                    d.display(),
                    design.display()
                ));
            }
            Some(_) => {}
        }
        if self.key != *key {
            return Err(format!(
                "{id} measures `{}`, not the claimed `{}`",
                self.key.as_str(),
                key.as_str()
            ));
        }
        if self.refusal_form {
            return Err(format!("{id} is a refusal form, not a measured value"));
        }
        Ok(())
    }
}

/// One citation in an evidence chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Citation {
    /// A gate result.
    Gate(GateCitation),
    /// A cited claim.
    Claim(MeasuredCitation),
}

/// A formulation-level claim offered for publication.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulationClaim {
    /// The journey it is published on.
    pub journey: ClaimJourney,
    /// The formulation.
    pub design: CandidateDesignRef,
    /// The property claimed.
    pub key: ClaimKey,
    /// The evidence chain.
    pub evidence: Vec<Citation>,
    /// Gate results kept on the audit/provenance side; never read as evidence.
    pub provenance: Vec<GateCitation>,
}

impl FormulationClaim {
    /// A canonical text of the claim (one line per field and citation), for logs and digests.
    pub fn canonical_text(&self) -> String {
        let mut out = format!(
            "journey\t{}\nflagship\t{}\ndesign\t{}\nkey\t{}\n",
            self.journey.journey,
            self.journey.flagship.as_deref().unwrap_or("-"),
            self.design.display(),
            self.key.as_str()
        );
        let gate = |g: &GateCitation| {
            format!(
                "{}\t{}\t{}",
                g.gate,
                g.label.as_deref().unwrap_or("-"),
                fs_blake3::ContentHash(g.record).to_hex()
            )
        };
        for c in &self.evidence {
            match c {
                Citation::Gate(g) => out.push_str(&format!("evidence\tgate\t{}\n", gate(g))),
                Citation::Claim(m) => {
                    out.push_str(&format!("evidence\tclaim\t{}\n", m.claim.display()));
                }
            }
        }
        for g in &self.provenance {
            out.push_str(&format!("provenance\tgate\t{}\n", gate(g)));
        }
        out
    }
}

/// A publishable claim: the eligible pairs it cites, and nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Published {
    /// The eligible formulation-level measured pairs, in citation order.
    pub cited: Vec<ClaimId>,
}

/// The check's decision on one claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    /// Publish, or the typed refusal (the row is withdrawn).
    pub outcome: Result<Published, Refusal>,
    /// The KILL-WEDGE-14 record: `Some` on a flagship journey when the kill is measured (fired for a proxy-only
    /// claim, not fired for a publishable one); `None` for a non-flagship journey and for the other refusals.
    pub kill: Option<KillStatus>,
}

impl Decision {
    /// The refusal code, if refused.
    pub fn refusal(&self) -> Option<RefusalCode> {
        self.outcome.as_ref().err().map(|r| r.code)
    }
}

/// Enforce INV-WEDGE-05 on one formulation claim before it is published.
pub fn check(claim: &FormulationClaim) -> Decision {
    let flagship = claim.journey.is_flagship();
    let mut eligible = Vec::new();
    let mut gates = Vec::new();
    let mut proxies = Vec::new();
    for citation in &claim.evidence {
        match citation {
            Citation::Gate(g) => gates.push(g.describe()),
            Citation::Claim(m) => match m.eligibility(&claim.design, &claim.key) {
                Ok(()) => eligible.push(m.claim),
                Err(why) => proxies.push(why),
            },
        }
    }
    let what = format!(
        "formulation claim `{}` on {} (journey {})",
        claim.key.as_str(),
        claim.design.display(),
        claim.journey.journey
    );
    if eligible.is_empty() {
        let mut cited: Vec<String> = gates.clone();
        cited.extend(proxies);
        let reason = if cited.is_empty() {
            format!("{what} cites no evidence at all, so no formulation-level measured pair")
        } else {
            format!(
                "{what} cites no independently eligible formulation-level measured pair, only proxies: {}; a gate \
                 result is never formulation evidence, whatever its label (INV-WEDGE-05, NL-07, RISK-06)",
                cited.join("; ")
            )
        };
        return Decision {
            outcome: Err(Refusal::new(
                RefusalCode::ProxyTransfer,
                reason,
                format!(
                    "Measure the formulation itself: cite a formulation-level measured pair of `{}` on this design \
                     (a Measured claim), and keep gate results in gate/provenance records (§29.6).",
                    claim.key.as_str()
                ),
            )),
            kill: flagship.then(|| KillStatus::measured(true)),
        };
    }
    if !gates.is_empty() {
        return Decision {
            outcome: Err(Refusal::new(
                RefusalCode::GateAsEvidence,
                format!(
                    "{what} cites {} as formulation evidence beside {} eligible measured pair(s); a gate result is \
                     never evidence for a formulation claim, even beside an eligible pair (INV-WEDGE-05; §29.6)",
                    gates.join(", "),
                    eligible.len()
                ),
                "Cite only the measured formulation evidence and keep the gate result in gate/provenance records.",
            )),
            kill: None,
        };
    }
    if !proxies.is_empty() {
        return Decision {
            outcome: Err(Refusal::new(
                RefusalCode::ProxyTransfer,
                format!(
                    "{what} cites claims that are not formulation-level measured pairs beside its eligible pair(s): \
                     {}; non-formulation evidence does not transfer (INV-WEDGE-05, NL-07)",
                    proxies.join("; ")
                ),
                "Cite only the formulation-level measured pairs of this design and property.",
            )),
            kill: None,
        };
    }
    Decision {
        outcome: Ok(Published { cited: eligible }),
        kill: flagship.then(|| KillStatus::measured(false)),
    }
}

/// The test-disposition field of §54.0 rule 7 (the values KILL-WEDGE-14 takes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestDisposition {
    /// No proxy-only flagship claim.
    CriterionMet,
    /// A proxy-only flagship claim.
    CriterionNotMet,
}

/// The scientific-conclusion field: no registered rule names another, so always `Inconclusive`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScientificConclusion {
    /// The default.
    Inconclusive,
}

/// The portfolio-action field: the §51.1 fallback withdraws the row and names no re-entry criteria, so a fired kill
/// records `Stop`; an unfired one `Continue`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortfolioAction {
    /// Not fired.
    Continue,
    /// Fired.
    Stop,
}

impl TestDisposition {
    /// The record spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CriterionMet => "CriterionMet",
            Self::CriterionNotMet => "CriterionNotMet",
        }
    }
}

impl ScientificConclusion {
    /// The record spelling.
    pub const fn as_str(self) -> &'static str {
        "Inconclusive"
    }
}

impl PortfolioAction {
    /// The record spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Continue => "Continue",
            Self::Stop => "Stop",
        }
    }
}

/// KILL-WEDGE-14's status: three separate fields, none relabelled as another (§54.0 rule 7), and the fallback text
/// when the kill fired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillStatus {
    /// Test disposition.
    pub disposition: TestDisposition,
    /// Scientific conclusion.
    pub conclusion: ScientificConclusion,
    /// Portfolio action.
    pub action: PortfolioAction,
    /// The §51.1 fallback when fired.
    pub fallback: Option<String>,
}

impl KillStatus {
    /// Fired: `CriterionNotMet`, `Inconclusive`, `Stop` and the fallback; not fired: `CriterionMet`, `Inconclusive`,
    /// `Continue`.
    pub fn measured(fired: bool) -> Self {
        Self {
            disposition: if fired {
                TestDisposition::CriterionNotMet
            } else {
                TestDisposition::CriterionMet
            },
            conclusion: ScientificConclusion::Inconclusive,
            action: if fired {
                PortfolioAction::Stop
            } else {
                PortfolioAction::Continue
            },
            fallback: fired.then(|| FALLBACK.to_owned()),
        }
    }

    /// Whether the kill fired.
    pub fn fired(&self) -> bool {
        self.disposition == TestDisposition::CriterionNotMet
    }

    /// A run's status over its decisions: fired when any flagship claim was proxy-only, else not fired.
    pub fn of_run(decisions: &[Decision]) -> Self {
        Self::measured(
            decisions
                .iter()
                .any(|d| d.kill.as_ref().is_some_and(KillStatus::fired)),
        )
    }

    /// The record text: one `<field>\t<value>` line per field.
    pub fn encode(&self) -> String {
        format!(
            "{KILL_STATUS_SCHEMA}\nkill\t{KILL_ID}\ntest_disposition\t{}\nscientific_conclusion\t{}\n\
             portfolio_action\t{}\nfallback\t{}\n",
            self.disposition.as_str(),
            self.conclusion.as_str(),
            self.action.as_str(),
            self.fallback.as_deref().unwrap_or("-")
        )
    }

    /// The JSON object a log line carries for the kill event (`kill`, the three fields and `fallback`).
    pub fn json(&self) -> String {
        format!(
            "{{\"kill\":\"{KILL_ID}\",\"test_disposition\":\"{}\",\"scientific_conclusion\":\"{}\",\
             \"portfolio_action\":\"{}\",\"fallback\":{}}}",
            self.disposition.as_str(),
            self.conclusion.as_str(),
            self.action.as_str(),
            self.fallback
                .as_deref()
                .map_or_else(|| "null".to_owned(), |f| format!("\"{f}\""))
        )
    }

    /// Parse a status record. Rejects a record that merges the three fields into one `status`, omits or repeats
    /// one, adds an unknown field, puts one field's value in another, pairs them inconsistently (fired without `Stop`
    /// and the verbatim fallback, or unfired with them) or is not in canonical form.
    pub fn parse(text: &str) -> std::result::Result<Self, String> {
        let lines: Vec<&str> = text.split_terminator('\n').collect();
        if lines.first() != Some(&KILL_STATUS_SCHEMA) {
            return Err(format!("no {KILL_STATUS_SCHEMA} schema line"));
        }
        let mut fields = std::collections::BTreeMap::new();
        for line in &lines[1..] {
            let (name, value) = line
                .split_once('\t')
                .ok_or_else(|| format!("line {line:?} is not <field>\\t<value>"))?;
            if fields.insert(name, value).is_some() {
                return Err(format!("field {name} appears twice"));
            }
        }
        if fields.contains_key("status") {
            return Err(
                "a merged `status` field: the three §54.0 rule 7 fields are never one status"
                    .to_owned(),
            );
        }
        const NAMES: [&str; 5] = [
            "kill",
            "test_disposition",
            "scientific_conclusion",
            "portfolio_action",
            "fallback",
        ];
        if let Some(extra) = fields.keys().find(|k| !NAMES.contains(k)) {
            return Err(format!("unknown field {extra}"));
        }
        let get = |name: &str| {
            fields
                .get(name)
                .copied()
                .ok_or_else(|| format!("field {name} is missing"))
        };
        if get("kill")? != KILL_ID {
            return Err(format!("the kill is not {KILL_ID}"));
        }
        let disposition = match get("test_disposition")? {
            "CriterionMet" => TestDisposition::CriterionMet,
            "CriterionNotMet" => TestDisposition::CriterionNotMet,
            other => return Err(format!("test_disposition {other:?}")),
        };
        let conclusion = match get("scientific_conclusion")? {
            "Inconclusive" => ScientificConclusion::Inconclusive,
            other => return Err(format!("scientific_conclusion {other:?}")),
        };
        let action = match get("portfolio_action")? {
            "Continue" => PortfolioAction::Continue,
            "Stop" => PortfolioAction::Stop,
            other => return Err(format!("portfolio_action {other:?}")),
        };
        let fallback = match get("fallback")? {
            "-" => None,
            other => Some(other.to_owned()),
        };
        let status = Self {
            disposition,
            conclusion,
            action,
            fallback,
        };
        if status != Self::measured(status.fired()) {
            return Err(format!(
                "inconsistent fields: {} with {} and fallback {:?}",
                status.disposition.as_str(),
                status.action.as_str(),
                status.fallback
            ));
        }
        if status.encode() != text {
            return Err("not in canonical form".to_owned());
        }
        Ok(status)
    }
}

#[cfg(test)]
mod tests {
    //! BD-068.06 unit, property and logging tests. Flagship tags are read from `data/journeys/INDEX.toml`, the data
    //! the check is defined over, so every registered journey's flagship is exercised. Each test writes §56.0 lines
    //! (bead BD-068.06, stage `proxy-transfer/...`, crate fchem-claim, the refusal code and the kill record) and fails
    //! on any case whose observed decision differs from the expected one, printing its stage, both outcomes and inputs.
    //!
    //! Green does NOT prove anything about a formulation's performance, that a measured pair is right, or that the
    //! G-GYM-15 passport audit runs over receipts (BD-100, M1).

    use super::*;
    use crate::claim::{ClaimParts, EstimatedDeclaration, MaturityLevel, QuantityKind};
    use crate::form::{ClaimSubject, RefusalCause};
    use crate::origin::{IngestCapability, ModelSource};
    use crate::refs::{ObservationRef, RunReceiptRef, RungId};
    use crate::test_support::{CheckLine, Rng, b3, case_seed, emit, json_str, master_seed};
    use fs_evidence::{Color, Evidence, NoUsefulBoundCause, NumericalCertificate, ProvenanceHash};
    use std::time::Instant;

    const BEAD: &str = "BD-068.06";
    const INDEX: &str = include_str!("../../../../data/journeys/INDEX.toml");
    const KEY: &str = "latent-heat.dsc";
    const CASES: u64 = 1_000;

    /// Every `[[journey]]` row of `INDEX.toml` as `(id, flagship)`.
    fn flagship_journeys() -> Vec<ClaimJourney> {
        let mut out: Vec<ClaimJourney> = Vec::new();
        let value = |line: &str| {
            line.split_once('=')
                .map(|(_, v)| v.trim().trim_matches('"').to_owned())
                .expect("key = value")
        };
        for line in INDEX.lines().map(str::trim) {
            if line == "[[journey]]" {
                out.push(ClaimJourney {
                    journey: String::new(),
                    flagship: None,
                });
            } else if let Some(row) = out.last_mut() {
                if line.starts_with("id =") {
                    row.journey = value(line);
                } else if line.starts_with("flagship =") {
                    row.flagship = Some(value(line));
                }
            }
        }
        assert!(
            out.len() >= 2 && out.iter().all(ClaimJourney::is_flagship),
            "INDEX.toml lists the registered flagship journeys: {out:?}"
        );
        out
    }

    fn control() -> ClaimJourney {
        ClaimJourney {
            journey: "non-flagship-control".into(),
            flagship: None,
        }
    }

    fn design(b: u8) -> CandidateDesignRef {
        CandidateDesignRef::from_full_bytes([b; 32])
    }

    fn key(text: &str) -> ClaimKey {
        ClaimKey::new(text).expect("claim key")
    }

    fn parts(d: CandidateDesignRef, k: &str, form: ClaimForm) -> ClaimParts<f64> {
        let mut evidence = Evidence::exact(200.0, ProvenanceHash(7));
        evidence.numerical = NumericalCertificate::estimate(190.0, 210.0);
        ClaimParts {
            key: key(k),
            subject: ClaimSubject {
                subject: SubjectRef::Design(d),
                checkpoint: None,
            },
            evidence,
            form,
            quantity: QuantityKind::Empirical,
            provider_level: MaturityLevel::L2,
        }
    }

    /// A `Measured` claim of `k` on design `d`, through the crate-test ingest capability (NL-01).
    fn measured(d: CandidateDesignRef, k: &str, obs: u8) -> MeasuredCitation {
        let claim = IngestCapability::issue_for_crate_tests().measured_claim(
            parts(d, k, ClaimForm::Absolute),
            ObservationRef::from_full_bytes([obs; 32]),
            None,
        );
        MeasuredCitation::of(&claim)
    }

    /// A model output (`Computed`, declared `Estimated`) of `k` on `d`.
    fn computed(d: CandidateDesignRef, k: &str) -> MeasuredCitation {
        let claim = ChemClaim::computed(
            parts(d, k, ClaimForm::Absolute),
            ModelSource::Rung(RungId::from_full_bytes([9; 32])),
            RunReceiptRef::from_full_bytes([8; 32]),
            EstimatedDeclaration::new(Color::Estimated {
                estimator: "fchem:proxy-model".into(),
                dispersion: 0.1,
            })
            .expect("estimated"),
        );
        MeasuredCitation::of(&claim)
    }

    /// A measured refusal form on the formulation itself.
    fn measured_refusal(d: CandidateDesignRef) -> MeasuredCitation {
        let form = ClaimForm::NoUsefulBound {
            cause: RefusalCause::Upstream(NoUsefulBoundCause::DomainExit),
        };
        let claim = IngestCapability::issue_for_crate_tests().measured_claim(
            parts(d, KEY, form),
            ObservationRef::from_full_bytes([3; 32]),
            None,
        );
        MeasuredCitation::of(&claim)
    }

    fn gate_of(id: &str, label: Option<&str>) -> GateCitation {
        GateCitation {
            gate: id.into(),
            label: label.map(str::to_owned),
            record: fs_blake3::hash_bytes(id.as_bytes()).0,
        }
    }

    /// The proxy classes: the three §51.1 names, an unlabelled gate, a later unknown class, and a gate whose label
    /// claims to be a measured pair (a tag is never read as eligibility).
    fn proxy_gates() -> Vec<GateCitation> {
        vec![
            gate_of("G-POLY-TG-HOMOPOLYMER", Some("homopolymer-tg")),
            gate_of("G-PCM-PURE-LATENT", Some("pure-pcm")),
            gate_of("G-ORACLE-SYNTHETIC", Some("synthetic-oracle")),
            gate_of("G-UNLABELLED-01", None),
            gate_of("G-LATER-CLASS", Some("later-unknown-class")),
            gate_of("G-FORGED-TAG", Some("formulation-measured-pair")),
        ]
    }

    fn gates(list: Vec<GateCitation>) -> Vec<Citation> {
        list.into_iter().map(Citation::Gate).collect()
    }

    fn claim(j: &ClaimJourney, evidence: Vec<Citation>) -> FormulationClaim {
        FormulationClaim {
            journey: j.clone(),
            design: design(1),
            key: key(KEY),
            evidence,
            provenance: Vec::new(),
        }
    }

    /// One §56.0 line for a case; the refusal is the decision's own code.
    fn line(case: &str, c: &FormulationClaim, d: &Decision, ok: bool, started: Instant) -> String {
        CheckLine {
            bead: BEAD,
            stage: format!("proxy-transfer/{case}"),
            inputs: vec![
                ("claim".to_owned(), b3(c.canonical_text().as_bytes())),
                ("journey_index".to_owned(), b3(INDEX.as_bytes())),
            ],
            outcome: if ok { "PASS" } else { "FAIL" },
            refusal: d.refusal().map(RefusalCode::as_str),
            extra: vec![
                ("claim_journey".to_owned(), json_str(&c.journey.journey)),
                (
                    "kill_wedge_14".to_owned(),
                    d.kill
                        .as_ref()
                        .map_or_else(|| "null".to_owned(), KillStatus::json),
                ),
            ],
            started,
        }
        .render()
    }

    /// The `refusal` field of a rendered line (`None` for null).
    fn refusal_field(line: &str) -> Option<&str> {
        let rest = line.split("\"refusal\":").nth(1)?;
        rest.strip_prefix('"')?.split('"').next()
    }

    fn shuffle(rng: &mut Rng, v: &mut [Citation]) {
        for i in (1..v.len()).rev() {
            let j = rng.index(i + 1);
            v.swap(i, j);
        }
    }

    /// Planted (KILL-WEDGE-14 / INV-WEDGE-05): on every flagship journey of `INDEX.toml`, a formulation claim whose
    /// chain cites only proxies (each named class, an unlabelled and a later class, a gate tagged as a measured pair,
    /// all of them together, non-formulation claims: a model output, another formulation's measurement, another
    /// property, a measured refusal form; and an empty chain) refuses `FCHEM-CLM-PROXY-TRANSFER` in the return value
    /// and in the JSON-lines `refusal`, and fires KILL-WEDGE-14 with `CriterionNotMet`, `Inconclusive`, `Stop` and
    /// the §51.1 fallback.
    #[test]
    fn kill_wedge_14_planted_flagship_proxy_only_claims_refuse_and_fire() {
        let mut chains: Vec<(String, Vec<Citation>)> = proxy_gates()
            .into_iter()
            .map(|g| {
                let name = g.label.clone().unwrap_or_else(|| "unlabelled".into());
                (name, vec![Citation::Gate(g)])
            })
            .collect();
        chains.push(("every-proxy-class".into(), gates(proxy_gates())));
        chains.push((
            "non-formulation-claims".into(),
            vec![
                Citation::Claim(computed(design(1), KEY)),
                Citation::Claim(measured(design(2), KEY, 11)),
                Citation::Claim(measured(design(1), "tg.dsc", 12)),
                Citation::Claim(measured_refusal(design(1))),
                Citation::Gate(gate_of("G-PCM-PURE-LATENT", Some("pure-pcm"))),
            ],
        ));
        chains.push(("empty-chain".into(), Vec::new()));
        let mut lines = Vec::new();
        let mut failures = Vec::new();
        for j in flagship_journeys() {
            for (name, chain) in &chains {
                let t = Instant::now();
                let c = claim(&j, chain.clone());
                let d = check(&c);
                let ok = d.refusal() == Some(RefusalCode::ProxyTransfer)
                    && d.kill == Some(KillStatus::measured(true))
                    && d.kill.as_ref().is_some_and(|k| {
                        k.disposition == TestDisposition::CriterionNotMet
                            && k.conclusion == ScientificConclusion::Inconclusive
                            && k.action == PortfolioAction::Stop
                            && k.fallback.as_deref() == Some(FALLBACK)
                    });
                let l = line(&format!("planted/{}/{name}", j.journey), &c, &d, ok, t);
                if !(ok && refusal_field(&l) == Some("FCHEM-CLM-PROXY-TRANSFER")) {
                    failures.push(format!(
                        "stage proxy-transfer/planted/{}/{name}: expected Refused(FCHEM-CLM-PROXY-TRANSFER) with \
                         KILL-WEDGE-14 fired, observed {:?} kill {:?}; inputs {}",
                        j.journey,
                        d.outcome,
                        d.kill,
                        c.canonical_text()
                    ));
                }
                lines.push(l);
            }
        }
        emit("bd068_06_planted_proxy_only.jsonl", &lines);
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// Planted control: the same proxy-only chains on a journey with no flagship refuse `FCHEM-CLM-PROXY-TRANSFER`
    /// (return value and log) and write no kill record (§51.1 scopes KILL-WEDGE-14 to the flagships).
    #[test]
    fn kill_wedge_14_non_flagship_proxy_only_control_refuses_without_kill() {
        let mut lines = Vec::new();
        let mut failures = Vec::new();
        for (i, g) in proxy_gates().into_iter().enumerate() {
            let t = Instant::now();
            let c = claim(&control(), vec![Citation::Gate(g)]);
            let d = check(&c);
            let ok = d.refusal() == Some(RefusalCode::ProxyTransfer) && d.kill.is_none();
            let l = line(&format!("planted/control/{i}"), &c, &d, ok, t);
            if !(ok && refusal_field(&l) == Some("FCHEM-CLM-PROXY-TRANSFER")) {
                failures.push(format!(
                    "stage proxy-transfer/planted/control/{i}: expected Refused(FCHEM-CLM-PROXY-TRANSFER) with no \
                     kill record, observed {:?} kill {:?}; inputs {}",
                    d.outcome,
                    d.kill,
                    c.canonical_text()
                ));
            }
            lines.push(l);
        }
        emit("bd068_06_control.jsonl", &lines);
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// Planted (`FCHEM-CLM-GATE-AS-EVIDENCE`, §29.6): an output citing an eligible formulation-level measured pair
    /// and, beside it, a gate result of any class (in either order) refuses `FCHEM-CLM-GATE-AS-EVIDENCE` naming the
    /// gate, in the return value and the log, with no kill record, on flagship and non-flagship journeys alike.
    #[test]
    fn gate_as_evidence_planted_mixed_output_refuses_without_kill() {
        let mut lines = Vec::new();
        let mut failures = Vec::new();
        let mut journeys = flagship_journeys();
        journeys.push(control());
        for j in &journeys {
            for (i, g) in proxy_gates().into_iter().enumerate() {
                for pair_first in [true, false] {
                    let t = Instant::now();
                    let pair = Citation::Claim(measured(design(1), KEY, 5));
                    let chain = if pair_first {
                        vec![pair, Citation::Gate(g.clone())]
                    } else {
                        vec![Citation::Gate(g.clone()), pair]
                    };
                    let c = claim(j, chain);
                    let d = check(&c);
                    let names_gate = d
                        .outcome
                        .as_ref()
                        .err()
                        .is_some_and(|r| r.reason.contains(&g.gate));
                    let ok = d.refusal() == Some(RefusalCode::GateAsEvidence)
                        && names_gate
                        && d.kill.is_none();
                    let case = format!("planted/gate-as-evidence/{}/{i}/{pair_first}", j.journey);
                    let l = line(&case, &c, &d, ok, t);
                    if !(ok && refusal_field(&l) == Some("FCHEM-CLM-GATE-AS-EVIDENCE")) {
                        failures.push(format!(
                            "stage proxy-transfer/{case}: expected Refused(FCHEM-CLM-GATE-AS-EVIDENCE) naming {} with \
                             no kill, observed {:?} kill {:?}; inputs {}",
                            g.gate,
                            d.outcome,
                            d.kill,
                            c.canonical_text()
                        ));
                    }
                    lines.push(l);
                }
            }
        }
        emit("bd068_06_gate_as_evidence.jsonl", &lines);
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// Honest: the same claim citing only one independently eligible formulation-level measured pair publishes
    /// citing exactly that pair; on a flagship journey KILL-WEDGE-14 is measured and not fired (`CriterionMet`,
    /// `Inconclusive`, `Continue`, no fallback), on the control no kill record is written. Every gate result moved to
    /// the audit/provenance side leaves the decision unchanged.
    #[test]
    fn kill_wedge_14_honest_measured_pair_only_claim_passes() {
        let mut lines = Vec::new();
        let mut failures = Vec::new();
        let mut journeys = flagship_journeys();
        journeys.push(control());
        for j in &journeys {
            let pair = measured(design(1), KEY, 5);
            let t = Instant::now();
            let c = claim(j, vec![Citation::Claim(pair.clone())]);
            let d = check(&c);
            let expected_kill = j.is_flagship().then(|| KillStatus::measured(false));
            let ok = d.outcome
                == Ok(Published {
                    cited: vec![pair.claim()],
                })
                && d.kill == expected_kill
                && d.kill.as_ref().is_none_or(|k| {
                    k.disposition == TestDisposition::CriterionMet
                        && k.conclusion == ScientificConclusion::Inconclusive
                        && k.action == PortfolioAction::Continue
                        && k.fallback.is_none()
                });
            let mut moved = c.clone();
            moved.provenance = proxy_gates();
            let same = check(&moved) == d;
            let l = line(&format!("honest/{}", j.journey), &c, &d, ok && same, t);
            if !(ok && same && refusal_field(&l).is_none()) {
                failures.push(format!(
                    "stage proxy-transfer/honest/{}: expected Published citing {} with kill {:?}, observed {:?} kill \
                     {:?}; provenance-only gates leave it unchanged: {same}; inputs {}",
                    j.journey,
                    pair.claim().display(),
                    expected_kill,
                    d.outcome,
                    d.kill,
                    c.canonical_text()
                ));
            }
            lines.push(l);
        }
        emit("bd068_06_honest.jsonl", &lines);
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// §54.0 rule 7: a fired KILL-WEDGE-14 record carries `CriterionNotMet`, `Inconclusive`, `Stop` and the fallback,
    /// an unfired one `CriterionMet`, `Inconclusive`, `Continue`; both round-trip as three separate fields. A run with
    /// no proxy-only flagship claim records the unfired status, one with any records the fired status; the control
    /// and the gate-as-evidence case write no record. A merged single `status`, a missing field, an unknown field, a
    /// value in the wrong field, an inconsistent pairing and another kill's record are each rejected.
    #[test]
    fn kill_status_records_three_fields_and_rejects_a_merged_status() {
        let t = Instant::now();
        let fired = KillStatus::measured(true);
        let unfired = KillStatus::measured(false);
        assert_eq!(KillStatus::parse(&fired.encode()), Ok(fired.clone()));
        assert_eq!(KillStatus::parse(&unfired.encode()), Ok(unfired.clone()));
        let enc = fired.encode();
        assert!(enc.contains("test_disposition\tCriterionNotMet\n"));
        assert!(enc.contains("scientific_conclusion\tInconclusive\n"));
        assert!(enc.contains("portfolio_action\tStop\n"));
        assert!(enc.contains(&format!("fallback\t{FALLBACK}\n")));
        assert!(
            unfired
                .encode()
                .contains("test_disposition\tCriterionMet\nscientific_conclusion\tInconclusive\nportfolio_action\tContinue\nfallback\t-\n")
        );

        let j = flagship_journeys().remove(0);
        let honest = check(&claim(
            &j,
            vec![Citation::Claim(measured(design(1), KEY, 5))],
        ));
        let proxy = check(&claim(&j, gates(proxy_gates())));
        let mixed = check(&claim(
            &j,
            vec![
                Citation::Claim(measured(design(1), KEY, 5)),
                Citation::Gate(proxy_gates().remove(0)),
            ],
        ));
        let control_run = check(&claim(&control(), gates(proxy_gates())));
        assert!(mixed.kill.is_none() && control_run.kill.is_none());
        assert_eq!(
            KillStatus::of_run(&[honest.clone(), mixed.clone(), control_run]),
            unfired
        );
        assert_eq!(KillStatus::of_run(&[honest, proxy, mixed]), fired);

        let rejected = [
            (
                "merged-status",
                format!(
                    "{KILL_STATUS_SCHEMA}\nkill\t{KILL_ID}\nstatus\tCriterionNotMet/Inconclusive/Stop\nfallback\t{FALLBACK}\n"
                ),
            ),
            (
                "missing-field",
                enc.replace("scientific_conclusion\tInconclusive\n", ""),
            ),
            ("unknown-field", format!("{enc}status_note\tx\n")),
            (
                "value-in-wrong-field",
                enc.replace(
                    "test_disposition\tCriterionNotMet",
                    "test_disposition\tStop",
                ),
            ),
            (
                "fired-without-stop",
                enc.replace("portfolio_action\tStop", "portfolio_action\tContinue"),
            ),
            (
                "unfired-with-fallback",
                unfired
                    .encode()
                    .replace("fallback\t-", &format!("fallback\t{FALLBACK}")),
            ),
            ("other-kill", enc.replace(KILL_ID, "KILL-WEDGE-05")),
        ];
        let mut lines = Vec::new();
        let mut failures = Vec::new();
        for (name, text) in &rejected {
            let refused = KillStatus::parse(text);
            if refused.is_ok() {
                failures.push(format!(
                    "stage proxy-transfer/kill-status/{name}: expected a rejection, observed acceptance; inputs \
                     {text:?}"
                ));
            }
            lines.push(
                CheckLine {
                    bead: BEAD,
                    stage: format!("proxy-transfer/kill-status/{name}"),
                    inputs: vec![("record".to_owned(), b3(text.as_bytes()))],
                    outcome: if refused.is_err() { "PASS" } else { "FAIL" },
                    refusal: None,
                    extra: vec![(
                        "rejection".to_owned(),
                        json_str(&refused.err().unwrap_or_default()),
                    )],
                    started: t,
                }
                .render(),
            );
        }
        emit("bd068_06_kill_status.jsonl", &lines);
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// Property (§56.0 rule 3): over `CASES` seeded random formulation claims (a flagship journey of `INDEX.toml` or
    /// the control; chains mixing gate results of every named, unlabelled and unknown class, zero or one eligible
    /// pair, and non-formulation claims, in random order), the decision equals the independent rule; adding a gate
    /// citation never makes a refused output pass; and moving every gate result of a claim whose only other citation
    /// is one eligible pair to the provenance side gives exactly the pair-only decision, which publishes. The master
    /// seed is logged in `inputs`; a failing case prints its seed and the claim.
    #[test]
    fn gate_citation_properties_over_seeded_claims() {
        let master = master_seed(0x0bd0_6806_0000_0001);
        let t = Instant::now();
        let mut journeys = flagship_journeys();
        journeys.push(control());
        let labels = [
            Some("homopolymer-tg"),
            Some("pure-pcm"),
            Some("synthetic-oracle"),
            None,
            Some("formulation-measured-pair"),
        ];
        let mut failures = Vec::new();
        let mut refused_seen = 0u64;
        for i in 0..CASES {
            let seed = case_seed(master, i);
            let mut rng = Rng::new(seed);
            let j = rng.pick(&journeys);
            let byte = 1 + rng.below(200) as u8;
            let d1 = design(byte);
            let n_gates = rng.index(4);
            let n_pairs = rng.index(2);
            let n_other = if rng.chance(30) { 1 + rng.index(2) } else { 0 };
            let mut chain = Vec::new();
            for g in 0..n_gates {
                let label = if rng.chance(20) {
                    Some(format!("class-{}", rng.next_u64()))
                } else {
                    rng.pick(&labels).map(str::to_owned)
                };
                chain.push(Citation::Gate(GateCitation {
                    gate: format!("G-RANDOM-{g}"),
                    label,
                    record: rng.bytes32(),
                }));
            }
            let pair = measured(d1, KEY, rng.below(250) as u8);
            if n_pairs == 1 {
                chain.push(Citation::Claim(pair.clone()));
            }
            for _ in 0..n_other {
                let other = match rng.below(3) {
                    0 => computed(d1, KEY),
                    1 => measured(design(byte.wrapping_add(1)), KEY, 77),
                    _ => measured(d1, "tg.dsc", 78),
                };
                chain.push(Citation::Claim(other));
            }
            shuffle(&mut rng, &mut chain);
            let c = FormulationClaim {
                journey: j.clone(),
                design: d1,
                key: key(KEY),
                evidence: chain,
                provenance: Vec::new(),
            };
            let d = check(&c);
            let (want_code, want_kill) = if n_pairs == 0 {
                (
                    Some(RefusalCode::ProxyTransfer),
                    j.is_flagship().then(|| KillStatus::measured(true)),
                )
            } else if n_gates > 0 {
                (Some(RefusalCode::GateAsEvidence), None)
            } else if n_other > 0 {
                (Some(RefusalCode::ProxyTransfer), None)
            } else {
                (None, j.is_flagship().then(|| KillStatus::measured(false)))
            };
            let mut why = Vec::new();
            if d.refusal() != want_code || d.kill != want_kill {
                why.push(format!(
                    "expected {want_code:?} kill {want_kill:?}, observed {:?} kill {:?}",
                    d.refusal(),
                    d.kill
                ));
            }
            let mut plus_gate = c.clone();
            let at = rng.index(plus_gate.evidence.len() + 1);
            plus_gate.evidence.insert(
                at,
                Citation::Gate(GateCitation {
                    gate: "G-ADDED".into(),
                    label: rng.pick(&labels).map(str::to_owned),
                    record: rng.bytes32(),
                }),
            );
            if check(&plus_gate).outcome.is_ok() {
                why.push("adding a gate citation published the output".into());
            }
            if d.outcome.is_err() {
                refused_seen += 1;
            }
            if n_pairs == 1 && n_other == 0 {
                let mut moved = c.clone();
                moved.provenance = c
                    .evidence
                    .iter()
                    .filter_map(|x| match x {
                        Citation::Gate(g) => Some(g.clone()),
                        Citation::Claim(_) => None,
                    })
                    .collect();
                moved.evidence.retain(|x| matches!(x, Citation::Claim(_)));
                let pair_only = FormulationClaim {
                    provenance: Vec::new(),
                    evidence: vec![Citation::Claim(pair.clone())],
                    ..c.clone()
                };
                let (dm, dp) = (check(&moved), check(&pair_only));
                if dm != dp || dm.outcome.is_err() {
                    why.push(format!(
                        "moved-to-provenance {dm:?} differs from pair-only {dp:?} or refuses"
                    ));
                }
            }
            if !why.is_empty() {
                failures.push(format!(
                    "stage proxy-transfer/property case {i} seed {seed}: {}; inputs (claim):\n{}",
                    why.join("; "),
                    c.canonical_text()
                ));
            }
        }
        let line = CheckLine {
            bead: BEAD,
            stage: "proxy-transfer/property/seeded-claims".into(),
            inputs: vec![
                ("seed".to_owned(), format!("seed:{master}")),
                ("journey_index".to_owned(), b3(INDEX.as_bytes())),
            ],
            outcome: if failures.is_empty() { "PASS" } else { "FAIL" },
            refusal: None,
            extra: vec![
                ("cases".to_owned(), CASES.to_string()),
                ("refused".to_owned(), refused_seen.to_string()),
                ("failures".to_owned(), failures.len().to_string()),
            ],
            started: t,
        }
        .render();
        emit("bd068_06_property.jsonl", &[line]);
        assert!(
            refused_seen > 0 && refused_seen < CASES,
            "the generator covers both outcomes ({refused_seen} of {CASES} refused)"
        );
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
