//! §7.6 `EvidenceActionPlan` and `NoKnownIdentifyingAction` (BD-066.03, BD-502.01): the `fix` a refusal value carries.
//!
//! A plan is a typed refusal's `fix`, never a claim: it carries no epistemic colour and no grant. Every cost carries
//! an expected value and a range, and every variant round-trips through §30.1 canonical byte encoding.
//!
//! Construction checks nothing beyond the types: whether a plan is resolvable (every cited id registered, every cost
//! with a range, cheapest first, contingencies and residual present, discrimination not asserted) is
//! [`super::resolvable::check`]'s, so a malformed plan can be built and shown to fail.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use fchem_elements::Rational;
use fchem_elements::codec::{Decoder, Encoder};

/// A protocol card id, `PROT-<FAMILY>-<NN>` (§23.3): `PROT-`, upper-case ASCII letters, `-`, two digits other than
/// `00`. Syntax only; whether a card of that id is registered is [`super::resolvable::check`]'s question.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProtocolId(String);

impl ProtocolId {
    /// `None` unless `text` has the `PROT-<FAMILY>-<NN>` shape.
    pub fn parse(text: &str) -> Option<Self> {
        let rest = text.strip_prefix("PROT-")?;
        let (family, number) = rest.split_once('-')?;
        let ok = !family.is_empty()
            && family.bytes().all(|b| b.is_ascii_uppercase())
            && number.len() == 2
            && number.bytes().all(|b| b.is_ascii_digit())
            && number != "00";
        ok.then(|| Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One protocol card a measurement step runs, and the control arm it runs beside, if any (§23.3: a dry-control arm
/// for dry-and-retest, a dark-control arm at matched specimen T and RH for light exposure).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtocolCitation {
    pub id: ProtocolId,
    pub control: Option<String>,
}

/// Where a cost figure comes from. The plan's cost model is "declared" (C091) but not given, so at M0 every figure is
/// `Illustrative` and printed as such.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CostBasis {
    Illustrative,
    Declared,
}

impl CostBasis {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Illustrative => "illustrative",
            Self::Declared => "declared",
        }
    }
}

/// An expected cost and its range (§7.6: cost uncertainty is printed). `range` is `None` when the source gave no
/// range; such a cost is malformed and the resolvable check rejects it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CostEstimate {
    pub unit: String,
    pub expected: Rational,
    pub range: Option<(Rational, Rational)>,
    pub basis: CostBasis,
}

impl CostEstimate {
    /// Validate that this cost carries an explicit `[lo, hi]` range containing `expected` (§7.6; BD-502.01).
    pub fn validate_has_range(&self) -> Result<(), &'static str> {
        let Some((lo, hi)) = self.range else {
            return Err("cost estimate lacks a stated [lo, hi] range (G-CLM-06)");
        };
        if lo > hi || self.expected < lo || self.expected > hi {
            return Err("cost estimate expected value lies outside [lo, hi]");
        }
        Ok(())
    }

    fn render(&self) -> String {
        let range = match self.range {
            Some((lo, hi)) => format!("[{lo}, {hi}]"),
            None => "no range".to_owned(),
        };
        format!(
            "{} {} in {range} ({})",
            self.expected,
            quote(&self.unit),
            self.basis.as_str()
        )
    }

    pub(crate) fn encode_into(&self, enc: &mut Encoder) {
        enc.str_field(&self.unit);
        enc.str_field(&self.expected.to_string());
        match self.range {
            Some((lo, hi)) => {
                enc.field(&true);
                enc.str_field(&lo.to_string());
                enc.str_field(&hi.to_string());
            }
            None => enc.field(&false),
        }
        enc.str_field(self.basis.as_str());
    }

    pub(crate) fn decode_from(dec: &mut Decoder<'_>) -> Result<Self, String> {
        let unit: String = dec.field().map_err(|e| format!("cost.unit: {e}"))?;
        let exp_s: String = dec.field().map_err(|e| format!("cost.expected: {e}"))?;
        let expected: Rational = exp_s.parse().map_err(|e| format!("cost.expected: {e}"))?;
        let has_range: bool = dec.field().map_err(|e| format!("cost.has_range: {e}"))?;
        let range = if has_range {
            let lo_s: String = dec.field().map_err(|e| format!("cost.range.lo: {e}"))?;
            let hi_s: String = dec.field().map_err(|e| format!("cost.range.hi: {e}"))?;
            Some((
                lo_s.parse().map_err(|e| format!("cost.range.lo: {e}"))?,
                hi_s.parse().map_err(|e| format!("cost.range.hi: {e}"))?,
            ))
        } else {
            None
        };
        let basis_s: String = dec.field().map_err(|e| format!("cost.basis: {e}"))?;
        let basis = match basis_s.as_str() {
            "illustrative" => CostBasis::Illustrative,
            "declared" => CostBasis::Declared,
            other => return Err(format!("cost.basis: unknown `{other}`")),
        };
        Ok(Self {
            unit,
            expected,
            range,
            basis,
        })
    }
}

/// Strategy for a [`DesignAction`] (§7.6: sequential or batched experimental design).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DesignStrategy {
    Sequential,
    Batched,
}

impl DesignStrategy {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sequential => "sequential",
            Self::Batched => "batched",
        }
    }
}

/// Experimental design action (§7.6; BD-502.01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesignAction {
    pub label: String,
    pub strategy: DesignStrategy,
    pub spec: String,
    pub cost: CostEstimate,
}

/// Software or model-code repair action (§7.6; BD-502.01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoftwareRepairAction {
    pub label: String,
    pub issue: String,
    pub cost: CostEstimate,
}

/// Decision-criterion preference elicitation action (§7.6; BD-502.01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElicitPreferenceAction {
    pub label: String,
    pub decision_criterion: String,
    pub cost: CostEstimate,
}

/// A measurement step: protocol cards run together, under one label, at one cost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeasureAction {
    pub label: String,
    pub protocols: Vec<ProtocolCitation>,
    pub cost: CostEstimate,
}

/// A planned action (§7.6; BD-502.01): Measure, Design, SoftwareRepair, or ElicitPreference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlannedAction {
    Measure(MeasureAction),
    Design(DesignAction),
    SoftwareRepair(SoftwareRepairAction),
    ElicitPreference(ElicitPreferenceAction),
}

impl PlannedAction {
    pub fn label(&self) -> &str {
        match self {
            Self::Measure(m) => &m.label,
            Self::Design(d) => &d.label,
            Self::SoftwareRepair(s) => &s.label,
            Self::ElicitPreference(e) => &e.label,
        }
    }

    pub fn cost(&self) -> &CostEstimate {
        match self {
            Self::Measure(m) => &m.cost,
            Self::Design(d) => &d.cost,
            Self::SoftwareRepair(s) => &s.cost,
            Self::ElicitPreference(e) => &e.cost,
        }
    }

    pub fn protocols(&self) -> &[ProtocolCitation] {
        match self {
            Self::Measure(m) => &m.protocols,
            _ => &[],
        }
    }
}

/// Exact structural equivalence class, confusion graph, or compatible hypothesis set (§7.6, ED-19; BD-502.01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StructuralEquivalenceOrConfusionRef {
    StructuralEquivalenceClass { id: String, law_family: String },
    ConfusionGraph { id: String, precision: String },
    CompatibleHypothesisSet { id: String, precision: String },
}

/// Sketch of the missing intervention kind that would break an equivalence or confusion (§7.6; BD-502.01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterventionSketch {
    pub kind: String,
    pub description: String,
}

/// An outcome-dependent branch: after step `after`, if `if_observed`, then `then` (§7.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contingency {
    pub after: String,
    pub if_observed: String,
    pub then: String,
}

/// The plan's expected reduction of the open hypothesis set (§7.6). At M0 nothing can estimate it, so an honest plan
/// is `NotEstimated`; `Claimed` represents a plan that asserts a discrimination anyway (it resolves the question, or
/// it does not) and exists so the resolvable check can reject it: no observability report exists before M2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiscriminationEstimate {
    NotEstimated { pending: String },
    Claimed { resolves: bool, basis: String },
}

/// What stays open even if every step runs (§7.6), and the rule or OPEN item that names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unresolved {
    pub item: String,
    pub cites: String,
}

/// §7.6 evidence-action plan: either ordered actions or an honest `NoKnownIdentifyingAction` (BD-502.01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceActionPlan {
    Actions {
        steps: Vec<PlannedAction>,
        contingencies: Vec<Contingency>,
        discrimination: DiscriminationEstimate,
        cost: CostEstimate,
        residual: Vec<Unresolved>,
    },
    NoKnownIdentifyingAction {
        equivalence: StructuralEquivalenceOrConfusionRef,
        missing: Option<InterventionSketch>,
    },
}

const PLAN_CODEC_TAG: &str = "org.franken-chemistry.evidence-action-plan.v1";

impl EvidenceActionPlan {
    pub fn steps(&self) -> &[PlannedAction] {
        match self {
            Self::Actions { steps, .. } => steps,
            Self::NoKnownIdentifyingAction { .. } => &[],
        }
    }

    pub fn contingencies(&self) -> &[Contingency] {
        match self {
            Self::Actions { contingencies, .. } => contingencies,
            Self::NoKnownIdentifyingAction { .. } => &[],
        }
    }

    pub fn discrimination(&self) -> Option<&DiscriminationEstimate> {
        match self {
            Self::Actions { discrimination, .. } => Some(discrimination),
            Self::NoKnownIdentifyingAction { .. } => None,
        }
    }

    pub fn cost(&self) -> Option<&CostEstimate> {
        match self {
            Self::Actions { cost, .. } => Some(cost),
            Self::NoKnownIdentifyingAction { .. } => None,
        }
    }

    pub fn residual(&self) -> &[Unresolved] {
        match self {
            Self::Actions { residual, .. } => residual,
            Self::NoKnownIdentifyingAction { .. } => &[],
        }
    }

    /// True if every cost estimate in an `Actions` plan carries a valid `[lo, hi]` range (G-CLM-06).
    pub fn validate_cost_ranges(&self) -> Result<(), &'static str> {
        match self {
            Self::Actions { steps, cost, .. } => {
                for s in steps {
                    s.cost().validate_has_range()?;
                }
                cost.validate_has_range()
            }
            Self::NoKnownIdentifyingAction { .. } => Ok(()),
        }
    }

    /// Every cited protocol id in step order, first occurrence only.
    pub fn cited(&self) -> Vec<ProtocolId> {
        let mut seen = BTreeSet::new();
        self.steps()
            .iter()
            .flat_map(PlannedAction::protocols)
            .filter(|c| seen.insert(c.id.clone()))
            .map(|c| c.id.clone())
            .collect()
    }

    /// The set of cited protocol ids.
    pub fn cited_set(&self) -> BTreeSet<ProtocolId> {
        self.cited().into_iter().collect()
    }

    /// The plan as canonical text, one line per part (the digest and log form).
    pub fn render(&self) -> String {
        match self {
            Self::Actions {
                steps,
                contingencies,
                discrimination,
                cost,
                residual,
            } => {
                let mut out = String::from("EvidenceActionPlan::Actions\n");
                for (i, step) in steps.iter().enumerate() {
                    match step {
                        PlannedAction::Measure(m) => {
                            let cites: Vec<String> = m
                                .protocols
                                .iter()
                                .map(|c| match &c.control {
                                    Some(control) => {
                                        format!("{} with {}", c.id.as_str(), quote(control))
                                    }
                                    None => c.id.as_str().to_owned(),
                                })
                                .collect();
                            let _ = writeln!(
                                out,
                                "step {} Measure {}: {}; cost {}",
                                i + 1,
                                quote(&m.label),
                                cites.join(", "),
                                m.cost.render()
                            );
                        }
                        PlannedAction::Design(d) => {
                            let _ = writeln!(
                                out,
                                "step {} Design {} ({}) {}; cost {}",
                                i + 1,
                                quote(&d.label),
                                d.strategy.as_str(),
                                quote(&d.spec),
                                d.cost.render()
                            );
                        }
                        PlannedAction::SoftwareRepair(s) => {
                            let _ = writeln!(
                                out,
                                "step {} SoftwareRepair {}: {}; cost {}",
                                i + 1,
                                quote(&s.label),
                                quote(&s.issue),
                                s.cost.render()
                            );
                        }
                        PlannedAction::ElicitPreference(e) => {
                            let _ = writeln!(
                                out,
                                "step {} ElicitPreference {}: {}; cost {}",
                                i + 1,
                                quote(&e.label),
                                quote(&e.decision_criterion),
                                e.cost.render()
                            );
                        }
                    }
                }
                for c in contingencies {
                    let _ = writeln!(
                        out,
                        "contingency after {}: if {} then {}",
                        quote(&c.after),
                        quote(&c.if_observed),
                        quote(&c.then)
                    );
                }
                let _ = match discrimination {
                    DiscriminationEstimate::NotEstimated { pending } => {
                        writeln!(out, "discrimination not estimated: {}", quote(pending))
                    }
                    DiscriminationEstimate::Claimed { resolves, basis } => writeln!(
                        out,
                        "discrimination claimed: resolves={resolves}: {}",
                        quote(basis)
                    ),
                };
                let _ = writeln!(out, "cost {}", cost.render());
                for r in residual {
                    let _ = writeln!(out, "residual {} ({})", quote(&r.item), r.cites);
                }
                out
            }
            Self::NoKnownIdentifyingAction {
                equivalence,
                missing,
            } => {
                let mut out = String::from("EvidenceActionPlan::NoKnownIdentifyingAction\n");
                match equivalence {
                    StructuralEquivalenceOrConfusionRef::StructuralEquivalenceClass {
                        id,
                        law_family,
                    } => {
                        let _ = writeln!(
                            out,
                            "equivalence StructuralEquivalenceClass {} {}",
                            quote(id),
                            quote(law_family)
                        );
                    }
                    StructuralEquivalenceOrConfusionRef::ConfusionGraph { id, precision } => {
                        let _ = writeln!(
                            out,
                            "equivalence ConfusionGraph {} {}",
                            quote(id),
                            quote(precision)
                        );
                    }
                    StructuralEquivalenceOrConfusionRef::CompatibleHypothesisSet {
                        id,
                        precision,
                    } => {
                        let _ = writeln!(
                            out,
                            "equivalence CompatibleHypothesisSet {} {}",
                            quote(id),
                            quote(precision)
                        );
                    }
                }
                match missing {
                    Some(m) => {
                        let _ = writeln!(
                            out,
                            "missing {} {}",
                            quote(&m.kind),
                            quote(&m.description)
                        );
                    }
                    None => out.push_str("missing none\n"),
                }
                out
            }
        }
    }

    /// Canonical §30.1 byte encoding (deterministic across runs; BD-502.01).
    pub fn encode_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.str_field(PLAN_CODEC_TAG);
        self.encode_into(&mut enc);
        enc.finish()
    }

    /// Decode §30.1 canonical bytes and verify bit-exact re-encoding.
    pub fn decode_canonical(bytes: &[u8]) -> Result<Self, String> {
        let mut dec = Decoder::new(bytes);
        let tag: String = dec.field().map_err(|e| format!("tag: {e}"))?;
        if tag != PLAN_CODEC_TAG {
            return Err(format!("tag: expected `{PLAN_CODEC_TAG}`, got `{tag}`"));
        }
        let val = Self::decode_from(&mut dec)?;
        dec.finish().map_err(|e| format!("trailing: {e}"))?;
        if val.encode_canonical() != bytes {
            return Err("non-canonical EvidenceActionPlan bytes".to_owned());
        }
        Ok(val)
    }

    pub(crate) fn encode_into(&self, enc: &mut Encoder) {
        match self {
            Self::Actions {
                steps,
                contingencies,
                discrimination,
                cost,
                residual,
            } => {
                enc.str_field("actions");
                enc.field(&(steps.len() as u64));
                for s in steps {
                    match s {
                        PlannedAction::Measure(m) => {
                            enc.str_field("measure");
                            enc.str_field(&m.label);
                            enc.field(&(m.protocols.len() as u64));
                            for p in &m.protocols {
                                enc.str_field(p.id.as_str());
                                enc.field(&p.control);
                            }
                            m.cost.encode_into(enc);
                        }
                        PlannedAction::Design(d) => {
                            enc.str_field("design");
                            enc.str_field(&d.label);
                            enc.str_field(d.strategy.as_str());
                            enc.str_field(&d.spec);
                            d.cost.encode_into(enc);
                        }
                        PlannedAction::SoftwareRepair(s) => {
                            enc.str_field("software_repair");
                            enc.str_field(&s.label);
                            enc.str_field(&s.issue);
                            s.cost.encode_into(enc);
                        }
                        PlannedAction::ElicitPreference(e) => {
                            enc.str_field("elicit_preference");
                            enc.str_field(&e.label);
                            enc.str_field(&e.decision_criterion);
                            e.cost.encode_into(enc);
                        }
                    }
                }
                enc.field(&(contingencies.len() as u64));
                for c in contingencies {
                    enc.str_field(&c.after);
                    enc.str_field(&c.if_observed);
                    enc.str_field(&c.then);
                }
                match discrimination {
                    DiscriminationEstimate::NotEstimated { pending } => {
                        enc.str_field("not_estimated");
                        enc.str_field(pending);
                    }
                    DiscriminationEstimate::Claimed { resolves, basis } => {
                        enc.str_field("claimed");
                        enc.field(resolves);
                        enc.str_field(basis);
                    }
                }
                cost.encode_into(enc);
                enc.field(&(residual.len() as u64));
                for r in residual {
                    enc.str_field(&r.item);
                    enc.str_field(&r.cites);
                }
            }
            Self::NoKnownIdentifyingAction {
                equivalence,
                missing,
            } => {
                enc.str_field("no_known_identifying_action");
                match equivalence {
                    StructuralEquivalenceOrConfusionRef::StructuralEquivalenceClass {
                        id,
                        law_family,
                    } => {
                        enc.str_field("structural_equivalence");
                        enc.str_field(id);
                        enc.str_field(law_family);
                    }
                    StructuralEquivalenceOrConfusionRef::ConfusionGraph { id, precision } => {
                        enc.str_field("confusion_graph");
                        enc.str_field(id);
                        enc.str_field(precision);
                    }
                    StructuralEquivalenceOrConfusionRef::CompatibleHypothesisSet {
                        id,
                        precision,
                    } => {
                        enc.str_field("compatible_hypothesis_set");
                        enc.str_field(id);
                        enc.str_field(precision);
                    }
                }
                match missing {
                    Some(m) => {
                        enc.field(&true);
                        enc.str_field(&m.kind);
                        enc.str_field(&m.description);
                    }
                    None => enc.field(&false),
                }
            }
        }
    }

    pub(crate) fn decode_from(dec: &mut Decoder<'_>) -> Result<Self, String> {
        let kind: String = dec.field().map_err(|e| format!("variant: {e}"))?;
        match kind.as_str() {
            "actions" => {
                let n_steps: u64 = dec.field().map_err(|e| format!("steps.len: {e}"))?;
                // Every count here is unchecked input: grow with the entries that decode, never reserve for the claim.
                let mut steps = Vec::new();
                for idx in 0..n_steps {
                    let ak: String = dec.field().map_err(|e| format!("steps[{idx}].kind: {e}"))?;
                    let action = match ak.as_str() {
                        "measure" => {
                            let label: String = dec.field().map_err(|e| format!("steps[{idx}].label: {e}"))?;
                            let np: u64 = dec.field().map_err(|e| format!("steps[{idx}].protocols.len: {e}"))?;
                            let mut protocols = Vec::new();
                            for j in 0..np {
                                let pid: String = dec.field().map_err(|e| format!("steps[{idx}].protocols[{j}].id: {e}"))?;
                                let id = ProtocolId::parse(&pid)
                                    .ok_or_else(|| format!("steps[{idx}].protocols[{j}].id: invalid `{pid}`"))?;
                                let control: Option<String> = dec.field().map_err(|e| format!("steps[{idx}].protocols[{j}].control: {e}"))?;
                                protocols.push(ProtocolCitation { id, control });
                            }
                            let cost = CostEstimate::decode_from(dec)?;
                            PlannedAction::Measure(MeasureAction { label, protocols, cost })
                        }
                        "design" => {
                            let label: String = dec.field().map_err(|e| format!("steps[{idx}].label: {e}"))?;
                            let strat_s: String = dec.field().map_err(|e| format!("steps[{idx}].strategy: {e}"))?;
                            let strategy = match strat_s.as_str() {
                                "sequential" => DesignStrategy::Sequential,
                                "batched" => DesignStrategy::Batched,
                                other => return Err(format!("steps[{idx}].strategy: unknown `{other}`")),
                            };
                            let spec: String = dec.field().map_err(|e| format!("steps[{idx}].spec: {e}"))?;
                            let cost = CostEstimate::decode_from(dec)?;
                            PlannedAction::Design(DesignAction { label, strategy, spec, cost })
                        }
                        "software_repair" => {
                            let label: String = dec.field().map_err(|e| format!("steps[{idx}].label: {e}"))?;
                            let issue: String = dec.field().map_err(|e| format!("steps[{idx}].issue: {e}"))?;
                            let cost = CostEstimate::decode_from(dec)?;
                            PlannedAction::SoftwareRepair(SoftwareRepairAction { label, issue, cost })
                        }
                        "elicit_preference" => {
                            let label: String = dec.field().map_err(|e| format!("steps[{idx}].label: {e}"))?;
                            let decision_criterion: String = dec.field().map_err(|e| format!("steps[{idx}].decision_criterion: {e}"))?;
                            let cost = CostEstimate::decode_from(dec)?;
                            PlannedAction::ElicitPreference(ElicitPreferenceAction { label, decision_criterion, cost })
                        }
                        other => return Err(format!("steps[{idx}].kind: unknown `{other}`")),
                    };
                    steps.push(action);
                }
                let nc: u64 = dec.field().map_err(|e| format!("contingencies.len: {e}"))?;
                let mut contingencies = Vec::new();
                for idx in 0..nc {
                    contingencies.push(Contingency {
                        after: dec.field().map_err(|e| format!("contingencies[{idx}].after: {e}"))?,
                        if_observed: dec.field().map_err(|e| format!("contingencies[{idx}].if_observed: {e}"))?,
                        then: dec.field().map_err(|e| format!("contingencies[{idx}].then: {e}"))?,
                    });
                }
                let dk: String = dec.field().map_err(|e| format!("discrimination.kind: {e}"))?;
                let discrimination = match dk.as_str() {
                    "not_estimated" => DiscriminationEstimate::NotEstimated {
                        pending: dec.field().map_err(|e| format!("discrimination.pending: {e}"))?,
                    },
                    "claimed" => DiscriminationEstimate::Claimed {
                        resolves: dec.field().map_err(|e| format!("discrimination.resolves: {e}"))?,
                        basis: dec.field().map_err(|e| format!("discrimination.basis: {e}"))?,
                    },
                    other => return Err(format!("discrimination.kind: unknown `{other}`")),
                };
                let cost = CostEstimate::decode_from(dec)?;
                let nr: u64 = dec.field().map_err(|e| format!("residual.len: {e}"))?;
                let mut residual = Vec::new();
                for idx in 0..nr {
                    residual.push(Unresolved {
                        item: dec.field().map_err(|e| format!("residual[{idx}].item: {e}"))?,
                        cites: dec.field().map_err(|e| format!("residual[{idx}].cites: {e}"))?,
                    });
                }
                Ok(Self::Actions {
                    steps,
                    contingencies,
                    discrimination,
                    cost,
                    residual,
                })
            }
            "no_known_identifying_action" => {
                let ek: String = dec.field().map_err(|e| format!("equivalence.kind: {e}"))?;
                let equivalence = match ek.as_str() {
                    "structural_equivalence" => {
                        StructuralEquivalenceOrConfusionRef::StructuralEquivalenceClass {
                            id: dec.field().map_err(|e| format!("equivalence.id: {e}"))?,
                            law_family: dec.field().map_err(|e| format!("equivalence.law_family: {e}"))?,
                        }
                    }
                    "confusion_graph" => StructuralEquivalenceOrConfusionRef::ConfusionGraph {
                        id: dec.field().map_err(|e| format!("equivalence.id: {e}"))?,
                        precision: dec.field().map_err(|e| format!("equivalence.precision: {e}"))?,
                    },
                    "compatible_hypothesis_set" => {
                        StructuralEquivalenceOrConfusionRef::CompatibleHypothesisSet {
                            id: dec.field().map_err(|e| format!("equivalence.id: {e}"))?,
                            precision: dec.field().map_err(|e| format!("equivalence.precision: {e}"))?,
                        }
                    }
                    other => return Err(format!("equivalence.kind: unknown `{other}`")),
                };
                let has_missing: bool = dec.field().map_err(|e| format!("missing.present: {e}"))?;
                let missing = if has_missing {
                    Some(InterventionSketch {
                        kind: dec.field().map_err(|e| format!("missing.kind: {e}"))?,
                        description: dec.field().map_err(|e| format!("missing.description: {e}"))?,
                    })
                } else {
                    None
                };
                Ok(Self::NoKnownIdentifyingAction {
                    equivalence,
                    missing,
                })
            }
            other => Err(format!("variant: unknown `{other}`")),
        }
    }
}

/// A double-quoted text with `"` and `\` escaped and control characters written as `\u{..}`.
pub(crate) fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{{{:x}}}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(text: &str) -> Rational {
        text.parse().unwrap()
    }

    fn plan() -> EvidenceActionPlan {
        EvidenceActionPlan::Actions {
            steps: vec![
                PlannedAction::Measure(MeasureAction {
                    label: "a".into(),
                    protocols: vec![
                        ProtocolCitation {
                            id: ProtocolId::parse("PROT-AGE-06").unwrap(),
                            control: Some("dark".into()),
                        },
                        ProtocolCitation {
                            id: ProtocolId::parse("PROT-DMA-01").unwrap(),
                            control: None,
                        },
                    ],
                    cost: CostEstimate {
                        unit: "lab-days".into(),
                        expected: r("2"),
                        range: Some((r("1"), r("3"))),
                        basis: CostBasis::Illustrative,
                    },
                }),
                PlannedAction::Measure(MeasureAction {
                    label: "b".into(),
                    protocols: vec![ProtocolCitation {
                        id: ProtocolId::parse("PROT-DMA-01").unwrap(),
                        control: None,
                    }],
                    cost: CostEstimate {
                        unit: "lab-days".into(),
                        expected: r("5/2"),
                        range: None,
                        basis: CostBasis::Illustrative,
                    },
                }),
            ],
            contingencies: Vec::new(),
            discrimination: DiscriminationEstimate::NotEstimated {
                pending: "M1".into(),
            },
            cost: CostEstimate {
                unit: "lab-days".into(),
                expected: r("9/2"),
                range: None,
                basis: CostBasis::Illustrative,
            },
            residual: vec![Unresolved {
                item: "x \"y\"".into(),
                cites: "MR47".into(),
            }],
        }
    }

    #[test]
    fn protocol_ids_parse_only_the_register_shape() {
        for good in ["PROT-TACK-01", "PROT-AGE-60", "PROT-DSC-04", "PROT-SURF-01"] {
            assert_eq!(ProtocolId::parse(good).unwrap().as_str(), good);
        }
        for bad in [
            "",
            "PROT-",
            "PROT-TACK",
            "PROT-TACK-1",
            "PROT-TACK-001",
            "PROT-TACK-00",
            "PROT-tack-01",
            "PROT--01",
            "prot-TACK-01",
            "PROT-TA CK-01",
            "PROT-TACK-01 ",
            "PROT-TACK-0A",
        ] {
            assert!(ProtocolId::parse(bad).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn cited_keeps_step_order_and_drops_repeats() {
        let p = plan();
        let cited = p.cited();
        let ids: Vec<&str> = cited.iter().map(|i| i.0.as_str()).collect();
        assert_eq!(ids, ["PROT-AGE-06", "PROT-DMA-01"]);
        assert_eq!(p.cited_set().len(), 2);
    }

    #[test]
    fn render_is_deterministic_and_shows_controls_ranges_and_escapes() {
        let p = plan();
        let text = p.render();
        assert_eq!(text, plan().render());
        assert!(text.contains("PROT-AGE-06 with \"dark\""), "{text}");
        assert!(text.contains("cost 5/2 \"lab-days\" in no range (illustrative)"));
        assert!(text.contains("discrimination not estimated: \"M1\""));
        assert!(text.contains("residual \"x \\\"y\\\"\" (MR47)"), "{text}");
        assert_eq!(quote("a\nb"), "\"a\\u{a}b\"");
    }
}
