//! Evaluator for `xtask check-journey-coverage` (BD-068.02; G-SUB-06, KILL-WEDGE-10).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::loc::records::UtcDate;

use super::{FREEZE_DAYS, JourneyCoverageInput};

/// Rule identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    KillWedge10,
}

impl Rule {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Rule::KillWedge10 => "KILL-WEDGE-10",
        }
    }
}

/// Blocking coverage freeze violation with §54.0 rule 7 three-field disposition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: Rule,
    pub crate_name: String,
    pub absent_days: i64,
    pub added_pub_items: Vec<String>,
    pub test_disposition: String,
    pub scientific_conclusion: String,
    pub portfolio_action: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: `{}` frozen ({}d without genuine journey exercise) added {} public item(s) [{}] | test_disposition=\"{}\" | scientific_conclusion=\"{}\" | portfolio_action=\"{}\"",
            self.rule.as_str(),
            self.crate_name,
            self.absent_days,
            self.added_pub_items.len(),
            self.added_pub_items.join(", "),
            self.test_disposition,
            self.scientific_conclusion,
            self.portfolio_action
        )
    }
}

/// Coverage verdict.
#[derive(Debug, Clone, Default)]
pub struct Verdict {
    pub crates_checked: usize,
    pub exercised_crates: BTreeSet<String>,
    pub frozen_crates: BTreeSet<String>,
    pub linked_only_crates: BTreeSet<String>,
    pub findings: Vec<Finding>,
}

impl Verdict {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }
}

/// Evaluate the 14-day `crates_exercised` freeze and §54.0 rule 7 verdict.
#[must_use]
pub fn evaluate(input: &JourneyCoverageInput) -> Verdict {
    let mut v = Verdict::default();
    let mut latest_exercised: BTreeMap<String, UtcDate> = BTreeMap::new();
    let mut all_linked = BTreeSet::new();

    for r in &input.receipts {
        all_linked.extend(r.crates_linked.iter().cloned());
        for c in &r.genuinely_exercised {
            v.exercised_crates.insert(c.clone());
            latest_exercised
                .entry(c.clone())
                .and_modify(|prev| {
                    if r.recorded_on > *prev {
                        *prev = r.recorded_on;
                    }
                })
                .or_insert(r.recorded_on);
        }
    }

    for k in &all_linked {
        if !v.exercised_crates.contains(k) {
            v.linked_only_crates.insert(k.clone());
        }
    }

    for c in &input.crates {
        v.crates_checked += 1;
        if c.exempt_14d_freeze {
            continue;
        }
        let anchor = latest_exercised
            .get(&c.name)
            .copied()
            .unwrap_or(c.created_on);
        let absent_days = anchor.days_until(input.eval_date);
        if absent_days < FREEZE_DAYS {
            continue;
        }
        v.frozen_crates.insert(c.name.clone());

        let added: Vec<String> = c
            .candidate_pub_items
            .difference(&c.base_pub_items)
            .cloned()
            .collect();
        if !added.is_empty() && !c.has_recorded_debt_fix {
            v.findings.push(Finding {
                rule: Rule::KillWedge10,
                crate_name: c.name.clone(),
                absent_days,
                added_pub_items: added,
                test_disposition: format!("CriterionNotMet: {} frozen without genuine journey exercise for {absent_days} days; new public items rejected", c.name),
                scientific_conclusion: "Inconclusive".to_owned(),
                portfolio_action: "Continue (defrost by exercising crate in a journey stage feeding a quantity/refusal) or Shelve/MergeRow (BET-03)".to_owned(),
            });
        }
    }

    v
}
