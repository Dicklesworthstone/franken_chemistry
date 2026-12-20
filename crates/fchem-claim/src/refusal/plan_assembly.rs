//! Measurement-plan assembly (BD-066.04; §7.6, §39.8, C091): the refusal's `fix` from a declared plan.
//!
//! A [`PlanDeclaration`] is the plan as data declares it: measurement steps in the declared cost model's order, each
//! citing protocol cards by id with any control arm, at an expected cost with its range, and the contingencies
//! between them. [`assemble`] keeps the declared order (cheapest first is the declaration's claim, which
//! [`super::resolvable::check`] verifies, never a re-sort that would hide a mis-ordered declaration), totals the
//! cost, records `discrimination` as not estimated, and fills `residual` with what no step resolves: the MR47 rule's
//! residual for the requirement (the field-time mapping; behaviour below the lowest tested temperature) and every
//! owner input the requirement declares unset, with its OPEN id. The plan therefore never claims to resolve them.
//!
//! Assembly checks nothing: a malformed declaration assembles into a malformed plan, which the resolvable check
//! rejects.

use fchem_elements::Rational;

use super::mr47::{Screen, screen};
use super::plan::{
    Contingency, CostBasis, CostEstimate, DiscriminationEstimate, EvidenceActionPlan,
    MeasureAction, PlannedAction, Unresolved,
};
use super::requirement::{OwnerInputStatus, Requirement};

/// What a plan's `discrimination` records at M0.
pub const NOT_ESTIMATED: &str = "not estimated: no forward operator (BD-502, M1) and no ObservabilityReport (§27.4, \
                                 M2) exists, so the plan claims no discrimination";

/// A plan as declared: ordered measurement steps and their contingencies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanDeclaration {
    pub steps: Vec<MeasureAction>,
    pub contingencies: Vec<Contingency>,
}

/// The plan's total: the sum of the steps' expected costs and of their range ends. The total has a range only when
/// every step has one in the same unit; it is `Declared` only when every step is.
fn total(steps: &[MeasureAction]) -> CostEstimate {
    let unit = steps
        .first()
        .map(|s| s.cost.unit.clone())
        .unwrap_or_default();
    let same_unit = steps.iter().all(|s| s.cost.unit == unit);
    let basis = if steps.iter().all(|s| s.cost.basis == CostBasis::Declared) {
        CostBasis::Declared
    } else {
        CostBasis::Illustrative
    };
    let mut expected = Some(Rational::ZERO);
    let mut range = same_unit.then_some((Rational::ZERO, Rational::ZERO));
    for s in steps {
        expected = expected.and_then(|e| e.checked_add(s.cost.expected).ok());
        range = match (range, s.cost.range) {
            (Some((lo, hi)), Some((l, h))) => lo.checked_add(l).ok().zip(hi.checked_add(h).ok()),
            _ => None,
        };
    }
    CostEstimate {
        unit: if same_unit {
            unit
        } else {
            "mixed units".to_owned()
        },
        // An overflowing total has no range, so the resolvable check rejects it.
        range: if expected.is_some() { range } else { None },
        expected: expected.unwrap_or(Rational::ZERO),
        basis,
    }
}

/// The residual the requirement leaves whatever the plan measures.
pub fn residual(requirement: &Requirement) -> Vec<Unresolved> {
    let mut out = match screen(requirement) {
        Screen::Refuse { residual, .. } => residual,
        Screen::Clear => Vec::new(),
    };
    for input in requirement.owner_inputs() {
        if let OwnerInputStatus::Unset { open } = &input.status {
            out.push(Unresolved {
                item: format!("owner input `{}` is unset", input.name),
                cites: open.clone(),
            });
        }
    }
    out
}

/// The `Actions` plan for `requirement` from `declaration`, in the declared order.
pub fn assemble(declaration: &PlanDeclaration, requirement: &Requirement) -> EvidenceActionPlan {
    EvidenceActionPlan::Actions {
        steps: declaration
            .steps
            .iter()
            .cloned()
            .map(PlannedAction::Measure)
            .collect(),
        contingencies: declaration.contingencies.clone(),
        discrimination: DiscriminationEstimate::NotEstimated {
            pending: NOT_ESTIMATED.to_owned(),
        },
        cost: total(&declaration.steps),
        residual: residual(requirement),
    }
}

#[cfg(test)]
mod tests {
    use super::super::plan::{ProtocolCitation, ProtocolId};
    use super::*;

    fn r(text: &str) -> Rational {
        text.parse().unwrap()
    }

    fn step(
        label: &str,
        unit: &str,
        e: &str,
        range: Option<(&str, &str)>,
        basis: CostBasis,
    ) -> MeasureAction {
        MeasureAction {
            label: label.into(),
            protocols: vec![ProtocolCitation {
                id: ProtocolId::parse("PROT-TACK-01").unwrap(),
                control: None,
            }],
            cost: CostEstimate {
                unit: unit.into(),
                expected: r(e),
                range: range.map(|(l, h)| (r(l), r(h))),
                basis,
            },
        }
    }

    fn req(extra: &str) -> Requirement {
        Requirement::parse(&format!(
            "(task TASK-T-01 (mode bounds-only) (source \"q\") (horizon over-time) {extra} \
             (requirement (atom a (<= (obs probe_tack_work :after E) W_max))))"
        ))
        .unwrap()
    }

    #[test]
    fn the_total_sums_expected_and_range_ends_exactly() {
        let d = PlanDeclaration {
            steps: vec![
                step("a", "u", "1/2", Some(("1/4", "1")), CostBasis::Declared),
                step("b", "u", "3", Some(("2", "5")), CostBasis::Illustrative),
            ],
            contingencies: Vec::new(),
        };
        let plan = assemble(&d, &req(""));
        assert_eq!(
            plan.cost(),
            Some(&CostEstimate {
                unit: "u".into(),
                expected: r("7/2"),
                range: Some((r("9/4"), r("6"))),
                basis: CostBasis::Illustrative,
            })
        );
        assert_eq!(plan.steps().len(), 2);
        assert_eq!(plan.steps()[0].label(), "a", "the declared order is kept");
    }

    #[test]
    fn a_missing_range_or_mixed_units_leave_the_total_without_a_range() {
        for d in [
            vec![
                step("a", "u", "1", Some(("1", "1")), CostBasis::Declared),
                step("b", "u", "1", None, CostBasis::Declared),
            ],
            vec![
                step("a", "u", "1", Some(("1", "1")), CostBasis::Declared),
                step("b", "v", "1", Some(("1", "1")), CostBasis::Declared),
            ],
        ] {
            let plan = assemble(
                &PlanDeclaration {
                    steps: d,
                    contingencies: Vec::new(),
                },
                &req(""),
            );
            assert_eq!(plan.cost().expect("cost").range, None);
        }
    }

    #[test]
    fn residual_names_the_rule_then_every_unset_owner_input_and_never_a_set_one() {
        let plan = assemble(
            &PlanDeclaration {
                steps: vec![step("a", "u", "1", Some(("1", "1")), CostBasis::Declared)],
                contingencies: Vec::new(),
            },
            &req(
                "(owner-input thresholds unset OPEN-OWN-11) (owner-input polyol-class set \"ester\") \
                  (owner-input duty unset OPEN-OWN-11)",
            ),
        );
        let cites: Vec<&str> = plan.residual().iter().map(|u| u.cites.as_str()).collect();
        assert_eq!(
            cites[0],
            "MR47; DUR4 (§9.6) is the only route to a duty bound"
        );
        assert_eq!(&cites[1..], ["OPEN-OWN-11", "OPEN-OWN-11"]);
        assert!(plan.residual()[1].item.contains("`thresholds`"));
        assert!(plan.residual().iter().all(|u| !u.item.contains("polyol")));
        assert!(matches!(
            plan.discrimination(),
            Some(DiscriminationEstimate::NotEstimated { .. })
        ));
    }
}
