//! The M0 form of §7.6's `EvidenceActionPlan` (BD-066.03): the `fix` a refusal value carries.
//!
//! §56.3 gives `EvidenceActionPlan` to BD-502 (M1), a descendant of the refusal journey's bead, so the M0 form is
//! defined here with §7.6's field names: `Actions { steps, contingencies, discrimination, cost, residual }`. At M0 a
//! step is `Measure` (one or more protocol cards, cited by id, each with any control arm it runs beside) and
//! `discrimination` is never asserted: it records "not estimated" until BD-502's forward operators (M1) and the
//! `ObservabilityReport` (§27.4, M2). BD-502.01 adds `NoKnownIdentifyingAction` and the `Design`, `SoftwareRepair`
//! and `ElicitPreference` actions.
//!
//! Construction checks nothing beyond the types: whether a plan is resolvable (every cited id registered, every cost
//! with a range, cheapest first, contingencies and residual present, discrimination not asserted) is
//! [`super::resolvable::check`]'s, so a malformed plan can be built and shown to fail.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use fchem_elements::Rational;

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
}

/// A measurement step: protocol cards run together, under one label, at one cost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeasureAction {
    pub label: String,
    pub protocols: Vec<ProtocolCitation>,
    pub cost: CostEstimate,
}

/// A planned action (§7.6). M0 has `Measure` only; BD-502 adds the others.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlannedAction {
    Measure(MeasureAction),
}

impl PlannedAction {
    pub fn label(&self) -> &str {
        match self {
            Self::Measure(m) => &m.label,
        }
    }

    pub fn cost(&self) -> &CostEstimate {
        match self {
            Self::Measure(m) => &m.cost,
        }
    }

    pub fn protocols(&self) -> &[ProtocolCitation] {
        match self {
            Self::Measure(m) => &m.protocols,
        }
    }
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

/// §7.6's evidence-action plan, M0 form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceActionPlan {
    Actions {
        steps: Vec<PlannedAction>,
        contingencies: Vec<Contingency>,
        discrimination: DiscriminationEstimate,
        cost: CostEstimate,
        residual: Vec<Unresolved>,
    },
}

impl EvidenceActionPlan {
    pub fn steps(&self) -> &[PlannedAction] {
        match self {
            Self::Actions { steps, .. } => steps,
        }
    }

    pub fn contingencies(&self) -> &[Contingency] {
        match self {
            Self::Actions { contingencies, .. } => contingencies,
        }
    }

    pub fn discrimination(&self) -> &DiscriminationEstimate {
        match self {
            Self::Actions { discrimination, .. } => discrimination,
        }
    }

    pub fn cost(&self) -> &CostEstimate {
        match self {
            Self::Actions { cost, .. } => cost,
        }
    }

    pub fn residual(&self) -> &[Unresolved] {
        match self {
            Self::Actions { residual, .. } => residual,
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
        let mut out = String::from("EvidenceActionPlan::Actions\n");
        for (i, step) in self.steps().iter().enumerate() {
            let PlannedAction::Measure(m) = step;
            let cites: Vec<String> = m
                .protocols
                .iter()
                .map(|c| match &c.control {
                    Some(control) => format!("{} with {}", c.id.as_str(), quote(control)),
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
        for c in self.contingencies() {
            let _ = writeln!(
                out,
                "contingency after {}: if {} then {}",
                quote(&c.after),
                quote(&c.if_observed),
                quote(&c.then)
            );
        }
        let _ = match self.discrimination() {
            DiscriminationEstimate::NotEstimated { pending } => {
                writeln!(out, "discrimination not estimated: {}", quote(pending))
            }
            DiscriminationEstimate::Claimed { resolves, basis } => writeln!(
                out,
                "discrimination claimed: resolves={resolves}: {}",
                quote(basis)
            ),
        };
        let _ = writeln!(out, "cost {}", self.cost().render());
        for r in self.residual() {
            let _ = writeln!(out, "residual {} ({})", quote(&r.item), r.cites);
        }
        out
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
