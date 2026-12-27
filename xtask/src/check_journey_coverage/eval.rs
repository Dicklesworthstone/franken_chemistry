//! Evaluator for `xtask check-journey-coverage` (BD-068.02; G-SUB-06, KILL-WEDGE-10).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::loc::records::UtcDate;

use super::{FREEZE_DAYS, JourneyCoverageInput, WARN_DAYS};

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

/// §54.0 rule 7 three-field KILL-WEDGE-10 status emitted per non-exempt evaluated crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateRecord {
    pub crate_name: String,
    pub frozen: bool,
    pub absent_days: i64,
    pub test_disposition: String,
    pub scientific_conclusion: String,
    pub portfolio_action: String,
    pub reentry_criterion: Option<String>,
}

/// Blocking coverage freeze violation with §54.0 rule 7 three-field disposition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: Rule,
    pub crate_name: String,
    pub absent_days: i64,
    pub added_pub_items: Vec<String>,
    pub detail: String,
    pub test_disposition: String,
    pub scientific_conclusion: String,
    pub portfolio_action: String,
    pub reentry_criterion: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: `{}` frozen ({}d without genuine journey exercise): {} | test_disposition=\"{}\" | scientific_conclusion=\"{}\" | portfolio_action=\"{}\" | reentry=\"{}\"",
            self.rule.as_str(),
            self.crate_name,
            self.absent_days,
            self.detail,
            self.test_disposition,
            self.scientific_conclusion,
            self.portfolio_action,
            self.reentry_criterion
        )
    }
}

/// Non-blocking early warning emitted when a non-exempt crate reaches `WARN_DAYS..FREEZE_DAYS`
/// (`10..14`) days without genuine journey exercise (`KILL-WEDGE-10`, BD-068.12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApproachingFreezeWarning {
    pub crate_name: String,
    pub absent_days: i64,
    pub days_remaining: i64,
}

impl fmt::Display for ApproachingFreezeWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "approaching-freeze (KILL-WEDGE-10): `{}` has {}d without genuine journey exercise ({}d remaining before day-{} freeze)",
            self.crate_name,
            self.absent_days,
            self.days_remaining,
            FREEZE_DAYS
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
    pub approaching_freeze: Vec<ApproachingFreezeWarning>,
    pub records: Vec<CrateRecord>,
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

    // Historical evaluations can see newer runs in the same ledger. They cannot
    // contribute linkage, exercise or a later freeze anchor until their run date.
    for r in input
        .receipts
        .iter()
        .filter(|r| r.recorded_on <= input.eval_date)
    {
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
        // Floor the anchor at `created_on` so a pre-creation receipt can never pull `anchor`
        // earlier than creation (otherwise removing a consumption would shrink the frozen set; BD-068.04).
        let anchor = latest_exercised
            .get(&c.name)
            .copied()
            .map_or(c.created_on, |d| d.max(c.created_on));
        // The current manifest may also postdate an evaluation of an older ledger.
        let absent_days = anchor.days_until(input.eval_date).max(0);
        let reentry =
            "re-enter a journey receipt's crates_exercised or obtain operator row ruling (BET-03)"
                .to_owned();
        if absent_days < FREEZE_DAYS {
            if absent_days >= WARN_DAYS {
                v.approaching_freeze.push(ApproachingFreezeWarning {
                    crate_name: c.name.clone(),
                    absent_days,
                    days_remaining: FREEZE_DAYS - absent_days,
                });
            }
            v.records.push(CrateRecord {
                crate_name: c.name.clone(),
                frozen: false,
                absent_days,
                test_disposition: "CriterionMet".to_owned(),
                scientific_conclusion: "Inconclusive".to_owned(),
                portfolio_action: "Continue".to_owned(),
                reentry_criterion: None,
            });
            continue;
        }
        v.frozen_crates.insert(c.name.clone());
        v.records.push(CrateRecord {
            crate_name: c.name.clone(),
            frozen: true,
            absent_days,
            test_disposition: "CriterionNotMet".to_owned(),
            scientific_conclusion: "Inconclusive".to_owned(),
            portfolio_action: "Shelve".to_owned(),
            reentry_criterion: Some(reentry.clone()),
        });

        let added: Vec<String> = c
            .candidate_pub_items
            .difference(&c.base_pub_items)
            .cloned()
            .collect();
        // §44.4 / ADR-118: neither `DEBT-nnn` nor anything else permits adding a public item to a frozen crate.
        if !added.is_empty() {
            v.findings.push(Finding {
                rule: Rule::KillWedge10,
                crate_name: c.name.clone(),
                absent_days,
                detail: format!(
                    "added {} public item(s) [{}]",
                    added.len(),
                    added.join(", ")
                ),
                added_pub_items: added,
                test_disposition: "CriterionNotMet".to_owned(),
                scientific_conclusion: "Inconclusive".to_owned(),
                portfolio_action: "Shelve".to_owned(),
                reentry_criterion: reentry.clone(),
            });
        }
        // Positive-LOC non-test edits on a frozen crate require a recorded DEBT-nnn (test fixes & net-LOC<=0 refactors need none).
        if c.positive_loc_non_test_change && !c.has_recorded_debt_fix {
            v.findings.push(Finding {
                rule: Rule::KillWedge10,
                crate_name: c.name.clone(),
                absent_days,
                added_pub_items: Vec::new(),
                detail: "positive non-test LOC change on frozen crate without recorded DEBT-nnn (§44.4/ADR-118)".to_owned(),
                test_disposition: "CriterionNotMet".to_owned(),
                scientific_conclusion: "Inconclusive".to_owned(),
                portfolio_action: "Shelve".to_owned(),
                reentry_criterion: reentry,
            });
        }
    }

    v
}
