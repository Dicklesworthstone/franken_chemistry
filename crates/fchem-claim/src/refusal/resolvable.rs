//! The resolvable-fix check (BD-066.04; §56.3; §7.6; §23.3) and the protocol register it reads.
//!
//! At M0 no protocol register exists (`ProtocolCard` hashing and `protocol.check` are BD-086's, M1), so the register
//! is a checked-in transcription of the §23.3 id set: one line per id, `id`, instrument row, phase and the mandatory
//! control arm (`-` for none), tab-separated, `#` comment lines and one header line allowed. BD-086.07's
//! `protocol.check` over BD-088.01's production cards supersedes it at M1.
//!
//! [`check`] accepts a plan only when it is a well-formed `EvidenceActionPlan::Actions` (the M0 default for
//! "well-formed"): at least one step; each step citing at least one protocol, every cited id registered and each
//! carrying the control arm its register row makes mandatory; every cost with an expected value inside a range, in
//! one unit, the steps cheapest first (C091) and the total equal to their sum; contingencies naming steps of the plan;
//! non-empty `contingencies` and `residual`; `discrimination` not estimated (a plan claiming to resolve the question,
//! or claiming any discrimination, is a defect: no observability report exists before M2). Every defect is reported,
//! not just the first.
//!
//! Green does NOT prove that the cited cards would decide the question or that the costs are right: the check is
//! about form and registration, and the M0 costs are illustrative.

use std::collections::BTreeMap;
use std::fmt;

use fchem_elements::Rational;

use super::plan::{DiscriminationEstimate, EvidenceActionPlan, PlannedAction, ProtocolId};

/// One register row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisterEntry {
    pub instrument: String,
    pub phase: String,
    pub mandatory_control: Option<String>,
}

/// The protocol ids a plan may cite.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ProtocolRegister {
    entries: BTreeMap<ProtocolId, RegisterEntry>,
}

/// A register file this reader refuses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisterError {
    pub line: usize,
    pub detail: String,
}

impl fmt::Display for RegisterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "protocol register line {}: {}", self.line, self.detail)
    }
}

impl std::error::Error for RegisterError {}

/// The register file's header line.
pub const REGISTER_HEADER: &str = "id\tinstrument\tphase\tmandatory_control";

impl ProtocolRegister {
    /// Read the tab-separated register (see the module documentation).
    ///
    /// # Errors
    /// A missing or wrong header, a row without exactly four non-empty cells, a malformed or repeated id.
    pub fn parse(text: &str) -> Result<Self, RegisterError> {
        let mut entries = BTreeMap::new();
        let mut header = false;
        for (i, raw) in text.lines().enumerate() {
            let line = i + 1;
            let err = |detail: String| RegisterError { line, detail };
            if raw.starts_with('#') || raw.trim().is_empty() {
                continue;
            }
            if !header {
                if raw != REGISTER_HEADER {
                    return Err(err(format!("expected the header `{REGISTER_HEADER}`")));
                }
                header = true;
                continue;
            }
            let cells: Vec<&str> = raw.split('\t').collect();
            let [id, instrument, phase, control] = cells.as_slice() else {
                return Err(err(format!("{} cells, expected 4", cells.len())));
            };
            if [id, instrument, phase, control]
                .iter()
                .any(|c| c.trim().is_empty() || c.trim() != **c)
            {
                return Err(err("an empty cell or a cell with surrounding space".into()));
            }
            let id =
                ProtocolId::parse(id).ok_or_else(|| err(format!("`{id}` is not a protocol id")))?;
            let entry = RegisterEntry {
                instrument: (*instrument).to_owned(),
                phase: (*phase).to_owned(),
                mandatory_control: (*control != "-").then(|| (*control).to_owned()),
            };
            if entries.insert(id.clone(), entry).is_some() {
                return Err(err(format!("`{}` is registered twice", id.as_str())));
            }
        }
        if !header {
            return Err(RegisterError {
                line: 0,
                detail: "no header and no rows".into(),
            });
        }
        Ok(Self { entries })
    }

    pub fn get(&self, id: &ProtocolId) -> Option<&RegisterEntry> {
        self.entries.get(id)
    }

    pub fn contains(&self, id: &ProtocolId) -> bool {
        self.entries.contains_key(id)
    }

    /// Every registered id, in order.
    pub fn ids(&self) -> impl Iterator<Item = &ProtocolId> {
        self.entries.keys()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// One reason a plan is not a resolvable fix. `step` is 1-based.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanDefect {
    NoSteps,
    StepCitesNothing {
        step: usize,
    },
    Unregistered {
        step: usize,
        id: ProtocolId,
    },
    MissingControl {
        step: usize,
        id: ProtocolId,
        control: String,
    },
    CostWithoutRange {
        step: usize,
    },
    CostOutsideRange {
        step: usize,
    },
    MixedUnits {
        step: usize,
    },
    NotCheapestFirst {
        step: usize,
    },
    TotalWithoutRange,
    CostSumOverflow {
        step: usize,
    },
    TotalMismatch,
    ContingencyNamesNoStep {
        index: usize,
    },
    NoContingencies,
    NoResidual,
    DiscriminationClaimed {
        resolves: bool,
    },
}

impl fmt::Display for PlanDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSteps => write!(f, "the plan has no step"),
            Self::StepCitesNothing { step } => write!(f, "step {step} cites no protocol"),
            Self::Unregistered { step, id } => {
                write!(
                    f,
                    "step {step} cites {}, which the register does not hold",
                    id.as_str()
                )
            }
            Self::MissingControl { step, id, control } => write!(
                f,
                "step {step} cites {} without its mandatory control arm ({control})",
                id.as_str()
            ),
            Self::CostWithoutRange { step } => write!(f, "step {step}'s cost has no range"),
            Self::CostOutsideRange { step } => {
                write!(f, "step {step}'s expected cost is outside its range")
            }
            Self::MixedUnits { step } => write!(f, "step {step}'s cost is in another unit"),
            Self::NotCheapestFirst { step } => {
                write!(
                    f,
                    "step {step} is cheaper than the step before it (cheapest first, C091)"
                )
            }
            Self::TotalWithoutRange => write!(f, "the plan's total cost has no range"),
            Self::CostSumOverflow { step } => {
                write!(
                    f,
                    "cannot check the total: exact cost arithmetic overflowed at step {step}"
                )
            }
            Self::TotalMismatch => write!(f, "the plan's total cost is not the sum of its steps"),
            Self::ContingencyNamesNoStep { index } => {
                write!(f, "contingency {index} follows no step of the plan")
            }
            Self::NoContingencies => write!(f, "the plan has no contingencies"),
            Self::NoResidual => write!(f, "the plan names no residual"),
            Self::DiscriminationClaimed { resolves } => write!(
                f,
                "the plan claims a discrimination (resolves = {resolves}); none can be estimated before M2"
            ),
        }
    }
}

/// `acc + (expected, lo, hi)`, or `None` on overflow.
fn add(
    (e, lo, hi): (Rational, Rational, Rational),
    expected: Rational,
    (l, h): (Rational, Rational),
) -> Option<(Rational, Rational, Rational)> {
    Some((
        e.checked_add(expected).ok()?,
        lo.checked_add(l).ok()?,
        hi.checked_add(h).ok()?,
    ))
}

fn in_range(expected: Rational, range: Option<(Rational, Rational)>) -> bool {
    range.is_some_and(|(lo, hi)| lo <= expected && expected <= hi)
}

/// Whether `plan` is a resolvable fix against `register`; every defect when it is not.
///
/// # Errors
/// The defects, in plan order.
pub fn check(
    plan: &EvidenceActionPlan,
    register: &ProtocolRegister,
) -> Result<(), Vec<PlanDefect>> {
    let EvidenceActionPlan::Actions {
        steps,
        contingencies,
        discrimination,
        cost: plan_cost,
        residual,
    } = plan
    else {
        return Ok(());
    };
    let mut defects = Vec::new();
    if steps.is_empty() {
        defects.push(PlanDefect::NoSteps);
    }
    let unit = &plan_cost.unit;
    let mut sum = Some((Rational::ZERO, Rational::ZERO, Rational::ZERO));
    let mut previous: Option<Rational> = None;
    for (i, step) in steps.iter().enumerate() {
        let n = i + 1;
        if let PlannedAction::Measure(m) = step {
            if m.protocols.is_empty() {
                defects.push(PlanDefect::StepCitesNothing { step: n });
            }
            for c in &m.protocols {
                match register.get(&c.id) {
                    None => defects.push(PlanDefect::Unregistered {
                        step: n,
                        id: c.id.clone(),
                    }),
                    Some(entry) => {
                        if let Some(control) = &entry.mandatory_control
                            && c.control.as_deref() != Some(control.as_str())
                        {
                            defects.push(PlanDefect::MissingControl {
                                step: n,
                                id: c.id.clone(),
                                control: control.clone(),
                            });
                        }
                    }
                }
            }
        }
        let step_cost = step.cost();
        match step_cost.range {
            None => defects.push(PlanDefect::CostWithoutRange { step: n }),
            r if !in_range(step_cost.expected, r) => {
                defects.push(PlanDefect::CostOutsideRange { step: n })
            }
            _ => {}
        }
        if &step_cost.unit != unit {
            defects.push(PlanDefect::MixedUnits { step: n });
            // Neither the ordering nor the sum is comparable across cost units.
            previous = None;
            sum = None;
            continue;
        }
        if previous.is_some_and(|p| step_cost.expected < p) {
            defects.push(PlanDefect::NotCheapestFirst { step: n });
        }
        previous = Some(step_cost.expected);
        sum = match (sum, step_cost.range) {
            (Some(acc), Some(range)) => {
                let next = add(acc, step_cost.expected, range);
                if next.is_none() {
                    defects.push(PlanDefect::CostSumOverflow { step: n });
                }
                next
            }
            _ => None,
        };
    }
    match plan_cost.range {
        None => defects.push(PlanDefect::TotalWithoutRange),
        Some((lo, hi)) if sum.is_some_and(|actual| actual != (plan_cost.expected, lo, hi)) => {
            defects.push(PlanDefect::TotalMismatch);
        }
        Some(_) => {}
    }
    let labels: Vec<&str> = steps.iter().map(PlannedAction::label).collect();
    for (i, c) in contingencies.iter().enumerate() {
        if !labels.contains(&c.after.as_str()) {
            defects.push(PlanDefect::ContingencyNamesNoStep { index: i + 1 });
        }
    }
    if contingencies.is_empty() {
        defects.push(PlanDefect::NoContingencies);
    }
    if residual.is_empty() {
        defects.push(PlanDefect::NoResidual);
    }
    if let DiscriminationEstimate::Claimed { resolves, .. } = discrimination {
        defects.push(PlanDefect::DiscriminationClaimed {
            resolves: *resolves,
        });
    }
    if defects.is_empty() {
        Ok(())
    } else {
        Err(defects)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "# a comment\nid\tinstrument\tphase\tmandatory_control\nPROT-TACK-01\tProbe tack\tM1\t-\n\
                        PROT-AGE-06\tLight exposure\tM2\tdark-control arm\n";

    #[test]
    fn the_register_reads_rows_and_controls() {
        let r = ProtocolRegister::parse(TEXT).unwrap();
        assert_eq!(r.len(), 2);
        let age = r.get(&ProtocolId::parse("PROT-AGE-06").unwrap()).unwrap();
        assert_eq!(age.mandatory_control.as_deref(), Some("dark-control arm"));
        let tack = r.get(&ProtocolId::parse("PROT-TACK-01").unwrap()).unwrap();
        assert_eq!(
            (tack.instrument.as_str(), tack.mandatory_control.as_ref()),
            ("Probe tack", None)
        );
    }

    #[test]
    fn malformed_registers_are_refused() {
        for bad in [
            "",
            "# only a comment\n",
            "PROT-TACK-01\tProbe tack\tM1\t-\n",
            &format!("{REGISTER_HEADER}\nPROT-TACK-01\tProbe tack\tM1\n"),
            &format!("{REGISTER_HEADER}\nPROT-TACK-1\tProbe tack\tM1\t-\n"),
            &format!("{REGISTER_HEADER}\nPROT-TACK-01\t\tM1\t-\n"),
            &format!("{REGISTER_HEADER}\nPROT-TACK-01\tProbe tack \tM1\t-\n"),
            &format!("{REGISTER_HEADER}\nPROT-TACK-01\tA\tM1\t-\nPROT-TACK-01\tB\tM1\t-\n"),
            &format!("{REGISTER_HEADER}\nPROT-TACK-01\tA\tM1\t-\textra\n"),
        ] {
            assert!(ProtocolRegister::parse(bad).is_err(), "{bad:?}");
        }
    }
}
