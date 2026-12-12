//! LOC budget thresholds (80 % / 100 % / ceiling), merge-class admission (ADR-118; PD-252),
//! and KILL-SUB-04 §54.0 rule 7 three-field reporting (BD-021.03, BD-021.04; plan §44.4, §51.1).

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};

use crate::json::{JsonValue, format_json_string};
use crate::loc::records::{AmendmentRecord, DebtCategory, DebtRecord, DebtStatus, UtcDate};

const BAND_NAMES: &[&str] = &[
    "normal",
    "warn-80",
    "needs-amend-100",
    "at-ceiling",
    "over-ceiling",
];
const LOC_RULE_CODES: &[&str] = &[
    "G-SUB-07/warn-80",
    "G-SUB-07/amend-required-100",
    "G-SUB-07/ceiling-feature-overrun",
    "G-SUB-07/debt-overdue",
    "G-SUB-07/fix-missing-debt-record",
    "G-SUB-07/fixture-bytes-overrun",
    "KILL-SUB-04",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ThresholdBand {
    Normal,
    Warn80,
    NeedsAmend100,
    AtCeiling,
    OverCeiling,
}

impl ThresholdBand {
    #[must_use]
    pub fn classify(loc: u64, target_high: u64, ceiling: u64) -> Self {
        if target_high == 0 {
            return if loc == 0 {
                Self::Normal
            } else {
                Self::OverCeiling
            };
        }
        if loc > ceiling {
            Self::OverCeiling
        } else if loc == ceiling {
            Self::AtCeiling
        } else if loc >= target_high {
            Self::NeedsAmend100
        } else if u128::from(loc) * 100 >= u128::from(target_high) * 80 {
            Self::Warn80
        } else {
            Self::Normal
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        BAND_NAMES[self as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeclaredMergeKind {
    Deletion,
    TestFix,
    NetNegativeRefactor,
    CorrectnessFix,
    SecurityFix,
    DataIntegrityFix,
    FeatureGrowth,
}

impl DeclaredMergeKind {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "deletion" => Ok(Self::Deletion),
            "test-fix" => Ok(Self::TestFix),
            "net-negative-refactor" => Ok(Self::NetNegativeRefactor),
            "correctness-fix" => Ok(Self::CorrectnessFix),
            "security-fix" => Ok(Self::SecurityFix),
            "data-integrity-fix" => Ok(Self::DataIntegrityFix),
            "feature-growth" => Ok(Self::FeatureGrowth),
            _ => Err(format!("unknown merge kind `{raw}`")),
        }
    }

    #[must_use]
    pub const fn expected_debt_category(self) -> Option<DebtCategory> {
        match self {
            Self::CorrectnessFix => Some(DebtCategory::Correctness),
            Self::SecurityFix => Some(DebtCategory::Security),
            Self::DataIntegrityFix => Some(DebtCategory::DataIntegrity),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateMergeDelta {
    pub crate_name: String,
    pub non_test_loc_delta: i64,
    pub touched_paths: Vec<String>,
    pub declared_kind: Option<DeclaredMergeKind>,
    pub debt_id: Option<String>,
    pub amendment_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EffectiveMergeClass {
    Untouched,
    Deletion,
    TestFix,
    NetNegativeRefactor,
    DebtRecordedFix {
        debt_id: String,
        category: DebtCategory,
    },
    FeatureGrowth,
}

impl EffectiveMergeClass {
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Untouched => "untouched",
            Self::Deletion => "deletion",
            Self::TestFix => "test-fix",
            Self::NetNegativeRefactor => "net-negative-refactor",
            Self::DebtRecordedFix { .. } => "debt-recorded-fix",
            Self::FeatureGrowth => "feature-growth",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LocRuleKind {
    Warn80,
    AmendRequired100,
    CeilingFeatureOverrun,
    DebtOverdue,
    FixMissingDebtRecord,
    FixtureBytesOverrun,
    KillSub04,
}

impl LocRuleKind {
    #[must_use]
    pub const fn code(self) -> &'static str {
        LOC_RULE_CODES[self as usize]
    }
}

impl fmt::Display for LocRuleKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocFinding {
    pub rule: LocRuleKind,
    pub crate_name: String,
    pub blocking: bool,
    pub detail: String,
}

impl fmt::Display for LocFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let k = if self.blocking { "FAIL" } else { "WARN" };
        write!(
            f,
            "{k} [{}] crate `{}`: {}",
            self.rule, self.crate_name, self.detail
        )
    }
}

pub const VALID_DISPOSITIONS: &[&str] = &[
    "CriterionMet",
    "CriterionNotMet",
    "Pending",
    "NotApplicable",
    "Underpowered",
    "Unavailable",
    "AwaitingAcquisition",
    "OperationallyBlocked",
    "Superseded",
];
pub const VALID_CONCLUSIONS: &[&str] = &[
    "Inconclusive",
    "EvidenceOfNoMaterialBenefit",
    "CounterexampleFound",
    "Disproven",
];
pub const VALID_ACTIONS: &[&str] = &["Continue", "Stop", "Shelve", "Reopen"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TestDisposition {
    CriterionMet,
    CriterionNotMet,
    Pending,
    NotApplicable,
    Underpowered,
    Unavailable,
    AwaitingAcquisition,
    OperationallyBlocked,
    Superseded,
}

impl TestDisposition {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        VALID_DISPOSITIONS[self as usize]
    }

    /// Parse a §54.0 rule 7 test disposition from its exact canonical string.
    ///
    /// # Errors
    /// Fails for any value outside the closed 9-value §54.0 rule 7 vocabulary.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "CriterionMet" => Ok(Self::CriterionMet),
            "CriterionNotMet" => Ok(Self::CriterionNotMet),
            "Pending" => Ok(Self::Pending),
            "NotApplicable" => Ok(Self::NotApplicable),
            "Underpowered" => Ok(Self::Underpowered),
            "Unavailable" => Ok(Self::Unavailable),
            "AwaitingAcquisition" => Ok(Self::AwaitingAcquisition),
            "OperationallyBlocked" => Ok(Self::OperationallyBlocked),
            "Superseded" => Ok(Self::Superseded),
            _ => Err(format!(
                "invalid §54.0 rule 7 test_disposition `{raw}` (expected one of {})",
                VALID_DISPOSITIONS.join(", ")
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ScientificConclusion {
    Inconclusive,
    EvidenceOfNoMaterialBenefit,
    CounterexampleFound,
    Disproven,
}

impl ScientificConclusion {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        VALID_CONCLUSIONS[self as usize]
    }

    /// Parse a §54.0 rule 7 scientific conclusion from its exact canonical string.
    ///
    /// # Errors
    /// Fails for any value outside the closed 4-value §54.0 rule 7 vocabulary.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "Inconclusive" => Ok(Self::Inconclusive),
            "EvidenceOfNoMaterialBenefit" => Ok(Self::EvidenceOfNoMaterialBenefit),
            "CounterexampleFound" => Ok(Self::CounterexampleFound),
            "Disproven" => Ok(Self::Disproven),
            _ => Err(format!(
                "invalid §54.0 rule 7 scientific_conclusion `{raw}` (expected one of {})",
                VALID_CONCLUSIONS.join(", ")
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PortfolioAction {
    Continue,
    Stop,
    Shelve,
    Reopen,
}

impl PortfolioAction {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        VALID_ACTIONS[self as usize]
    }

    /// Parse a §54.0 rule 7 portfolio action from its exact canonical string.
    ///
    /// # Errors
    /// Fails for any value outside the closed 4-value §54.0 rule 7 vocabulary.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "Continue" => Ok(Self::Continue),
            "Stop" => Ok(Self::Stop),
            "Shelve" => Ok(Self::Shelve),
            "Reopen" => Ok(Self::Reopen),
            _ => Err(format!(
                "invalid §54.0 rule 7 portfolio_action `{raw}` (expected one of {})",
                VALID_ACTIONS.join(", ")
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KillSub04Report {
    pub kill_id: String,
    pub fired: bool,
    pub program_total_loc: u64,
    pub summed_ceilings: u64,
    pub test_disposition: TestDisposition,
    pub scientific_conclusion: ScientificConclusion,
    pub portfolio_action: PortfolioAction,
    pub re_entry_criterion: Option<String>,
    pub new_frontier_crates_frozen: bool,
    pub blocks_correctness_fixes: bool,
}

impl KillSub04Report {
    #[must_use]
    pub fn evaluate(program_total_loc: u64, summed_ceilings: u64) -> Self {
        let fired = program_total_loc > summed_ceilings;
        Self {
            kill_id: "KILL-SUB-04".to_string(),
            fired,
            program_total_loc,
            summed_ceilings,
            test_disposition: if fired {
                TestDisposition::CriterionNotMet
            } else {
                TestDisposition::CriterionMet
            },
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: if fired {
                PortfolioAction::Shelve
            } else {
                PortfolioAction::Continue
            },
            re_entry_criterion: fired
                .then(|| "until the operator's architecture review reports".to_string()),
            new_frontier_crates_frozen: fired,
            blocks_correctness_fixes: false,
        }
    }

    #[must_use]
    pub fn to_json_object(&self) -> String {
        let re = self
            .re_entry_criterion
            .as_deref()
            .map_or_else(|| "null".to_string(), format_json_string);
        let id = format_json_string(&self.kill_id);
        let td = format_json_string(self.test_disposition.as_str());
        let sc = format_json_string(self.scientific_conclusion.as_str());
        let pa = format_json_string(self.portfolio_action.as_str());
        let mut out = String::new();
        let _ = write!(
            out,
            "{{\"kill_id\":{id},\"fired\":{},\"program_total_loc\":{},\"summed_ceilings\":{},\"test_disposition\":{td},\"scientific_conclusion\":{sc},\"portfolio_action\":{pa},\"re_entry_criterion\":{re},\"new_frontier_crates_frozen\":{},\"blocks_correctness_fixes\":{}}}",
            self.fired,
            self.program_total_loc,
            self.summed_ceilings,
            self.new_frontier_crates_frozen,
            self.blocks_correctness_fixes,
        );
        out
    }
}

/// Validate a rendered KILL-SUB-04 JSON object against §54.0 rule 7.
pub fn validate_kill_sub_04_json(val: &JsonValue) -> Result<(), String> {
    let obj = val.as_object().ok_or("KILL-SUB-04 must be a JSON object")?;
    if obj.contains_key("status") {
        return Err("KILL-SUB-04 violates §54.0 rule 7: must not merge into `status`".into());
    }
    let check = |k: &str, allowed: &[&str]| -> Result<&str, String> {
        let s = obj
            .get(k)
            .and_then(JsonValue::as_str)
            .ok_or_else(|| format!("missing `{k}`"))?;
        allowed
            .contains(&s)
            .then_some(s)
            .ok_or_else(|| format!("invalid `{k}` `{s}`"))
    };
    let _ = check("test_disposition", VALID_DISPOSITIONS)?;
    let _ = check("scientific_conclusion", VALID_CONCLUSIONS)?;
    let action = check("portfolio_action", VALID_ACTIONS)?;
    if action == "Shelve"
        && obj
            .get("re_entry_criterion")
            .and_then(JsonValue::as_str)
            .unwrap_or("")
            .trim()
            .is_empty()
    {
        return Err("KILL-SUB-04 `Shelve` requires non-empty `re_entry_criterion`".into());
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrateEvalTarget<'a> {
    pub crate_name: &'a str,
    pub measured_loc: u64,
    pub target_high: u64,
    pub ceiling: u64,
}

/// Evaluate one crate's LOC and optional merge delta against thresholds, debts, and amendments.
#[must_use]
pub fn evaluate_crate_threshold(
    target: CrateEvalTarget<'_>,
    eval_date: UtcDate,
    debts: &[DebtRecord],
    amendments: &[AmendmentRecord],
    merge: Option<&CrateMergeDelta>,
) -> (ThresholdBand, EffectiveMergeClass, Vec<LocFinding>) {
    let CrateEvalTarget {
        crate_name,
        measured_loc: loc,
        target_high: hi,
        ceiling: ceil,
    } = target;
    let band = ThresholdBand::classify(loc, hi, ceil);
    let mut findings = Vec::new();
    let mk = |rule, blocking, detail| LocFinding {
        rule,
        crate_name: crate_name.to_string(),
        blocking,
        detail,
    };

    if band == ThresholdBand::Warn80 {
        let msg = format!("non-test LOC {loc} >= 80% of target_high {hi} (ceiling {ceil})");
        findings.push(mk(LocRuleKind::Warn80, false, msg));
    }
    let Some(delta) = merge else {
        if hi == 0 && loc > 0 {
            let msg = format!("reserved crate has {loc} LOC > 0 ceiling (KILL-PORT-01)");
            findings.push(mk(LocRuleKind::CeilingFeatureOverrun, true, msg));
        }
        return (band, EffectiveMergeClass::Untouched, findings);
    };

    let c_debts: BTreeMap<&str, &DebtRecord> = debts
        .iter()
        .filter(|d| d.crate_name == crate_name)
        .map(|d| (d.id.as_str(), d))
        .collect();
    let c_amends: BTreeMap<&str, &AmendmentRecord> = amendments
        .iter()
        .filter(|a| a.crate_name == crate_name)
        .map(|a| (a.id.as_str(), a))
        .collect();

    if delta.non_test_loc_delta < 0 {
        let cls = if delta.declared_kind == Some(DeclaredMergeKind::NetNegativeRefactor) {
            EffectiveMergeClass::NetNegativeRefactor
        } else {
            EffectiveMergeClass::Deletion
        };
        return (band, cls, findings);
    }

    let all_test =
        !delta.touched_paths.is_empty() && delta.touched_paths.iter().all(|p| is_test_path(p));
    if delta.non_test_loc_delta == 0
        && (all_test
            || (delta.touched_paths.is_empty()
                && delta.declared_kind == Some(DeclaredMergeKind::TestFix)))
    {
        return (band, EffectiveMergeClass::TestFix, findings);
    }
    if delta.non_test_loc_delta == 0
        && delta.touched_paths.is_empty()
        && delta.declared_kind.is_none()
    {
        return (band, EffectiveMergeClass::Untouched, findings);
    }

    let fix_cat = delta
        .declared_kind
        .and_then(DeclaredMergeKind::expected_debt_category);
    if fix_cat.is_some() || delta.debt_id.is_some() {
        let matched = delta
            .debt_id
            .as_deref()
            .and_then(|id| c_debts.get(id).copied());
        if let Some(d) = matched
            && fix_cat.is_none_or(|c| c == d.category)
            && d.status == DebtStatus::Open
            && d.delta == delta.non_test_loc_delta
            && eval_date >= d.opened_date
            && !d.is_overdue(eval_date)
        {
            let cls = EffectiveMergeClass::DebtRecordedFix {
                debt_id: d.id.clone(),
                category: d.category,
            };
            return (band, cls, findings);
        }
        let msg = format!(
            "positive-LOC fix (+{}; LOC={loc}, target_high={hi}, ceiling={ceil}) lacks active DEBT-nnn (ADR-118; PD-252)",
            delta.non_test_loc_delta
        );
        findings.push(mk(LocRuleKind::FixMissingDebtRecord, true, msg));
        return (band, EffectiveMergeClass::FeatureGrowth, findings);
    }

    if delta.non_test_loc_delta > 0 {
        for d in c_debts
            .values()
            .filter(|d| d.status == DebtStatus::Open && d.is_overdue(eval_date))
        {
            let msg = format!(
                "open debt `{}` due {} (eval_date={eval_date}); feature growth (+{}) blocked (PD-252)",
                d.id, d.due_date, delta.non_test_loc_delta
            );
            findings.push(mk(LocRuleKind::DebtOverdue, true, msg));
        }
    }

    if matches!(band, ThresholdBand::AtCeiling | ThresholdBand::OverCeiling) {
        let msg = format!(
            "feature growth (+{} LOC) blocked at ceiling (LOC={loc}, target_high={hi}, ceiling={ceil})",
            delta.non_test_loc_delta
        );
        findings.push(mk(LocRuleKind::CeilingFeatureOverrun, true, msg));
        return (band, EffectiveMergeClass::FeatureGrowth, findings);
    }

    if band == ThresholdBand::NeedsAmend100 {
        let ok = delta
            .amendment_id
            .as_deref()
            .and_then(|id| c_amends.get(id))
            .is_some_and(|a| {
                a.opened_date <= eval_date
                    && a.delta >= delta.non_test_loc_delta
                    && a.changed_fields.iter().any(|field| field == "target_high")
            });
        if !ok {
            let msg = format!(
                "crate >= 100% of target_high (LOC={loc}, hi={hi}, ceil={ceil}) requires BUDGET-AMEND-nnn"
            );
            findings.push(mk(LocRuleKind::AmendRequired100, true, msg));
        }
    }
    (band, EffectiveMergeClass::FeatureGrowth, findings)
}

fn is_test_path(path: &str) -> bool {
    let n = path.replace('\\', "/");
    n.contains("/tests/")
        || n.starts_with("tests/")
        || n.contains("/benches/")
        || n.starts_with("benches/")
        || n.ends_with("_test.rs")
        || n.ends_with("_tests.rs")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse_json;
    use crate::loc::records::DebtRecord;

    fn sample_debt(id: &str, crate_name: &str, delta: i64, opened: &str, due: &str) -> DebtRecord {
        DebtRecord {
            id: id.to_string(),
            crate_name: crate_name.to_string(),
            category: DebtCategory::Correctness,
            delta,
            rationale: "Correctness bug fix".to_string(),
            opened_date: UtcDate::parse(opened).unwrap(),
            repayment: "Refactor within 30d".to_string(),
            due_date: UtcDate::parse(due).unwrap(),
            status: DebtStatus::Open,
            repayment_commit: None,
            amendment_id: None,
        }
    }

    #[test]
    fn threshold_arithmetic_at_five_points() {
        assert_eq!(
            ThresholdBand::classify(790, 1000, 1150),
            ThresholdBand::Normal
        );
        assert_eq!(
            ThresholdBand::classify(799, 1000, 1150),
            ThresholdBand::Normal
        );
        assert_eq!(
            ThresholdBand::classify(800, 1000, 1150),
            ThresholdBand::Warn80
        );
        assert_eq!(
            ThresholdBand::classify(999, 1000, 1150),
            ThresholdBand::Warn80
        );
        assert_eq!(
            ThresholdBand::classify(1000, 1000, 1150),
            ThresholdBand::NeedsAmend100
        );
        assert_eq!(
            ThresholdBand::classify(1149, 1000, 1150),
            ThresholdBand::NeedsAmend100
        );
        assert_eq!(
            ThresholdBand::classify(1150, 1000, 1150),
            ThresholdBand::AtCeiling
        );
        assert_eq!(
            ThresholdBand::classify(1151, 1000, 1150),
            ThresholdBand::OverCeiling
        );
    }

    #[test]
    fn merge_classes_at_ceiling_and_100_percent() {
        let eval = UtcDate::parse("2026-12-10").unwrap();
        let debt = sample_debt("DEBT-001", "fchem-elements", 25, "2026-12-10", "2026-12-30");
        let amend = AmendmentRecord {
            id: "BUDGET-AMEND-001".to_string(),
            crate_name: "fchem-elements".to_string(),
            category: "budget-amendment".to_string(),
            delta: 300,
            rationale: "Approved growth".to_string(),
            opened_date: eval,
            owner_approval: "OWNER-RULING-001".to_string(),
            changed_fields: vec!["target_high".to_string(), "ceiling".to_string()],
        };
        let tgt = |loc| CrateEvalTarget {
            crate_name: "fchem-elements",
            measured_loc: loc,
            target_high: 1000,
            ceiling: 1150,
        };
        let feat_100 = CrateMergeDelta {
            crate_name: "fchem-elements".to_string(),
            non_test_loc_delta: 10,
            touched_paths: vec!["crates/fchem-elements/src/exact.rs".to_string()],
            declared_kind: Some(DeclaredMergeKind::FeatureGrowth),
            debt_id: None,
            amendment_id: None,
        };
        let (_, _, f_no) = evaluate_crate_threshold(tgt(1000), eval, &[], &[], Some(&feat_100));
        assert!(
            f_no.iter()
                .any(|f| f.blocking && f.rule == LocRuleKind::AmendRequired100)
        );

        let mut feat_ok = feat_100.clone();
        feat_ok.amendment_id = Some("BUDGET-AMEND-001".to_string());
        let mut other = amend.clone();
        other.crate_name = "fchem-claim".to_owned();
        let mut small = amend.clone();
        small.delta = 9;
        let mut future = amend.clone();
        future.opened_date = UtcDate::parse("2026-12-11").unwrap();
        for (record, change) in [
            (&amend, &feat_100),
            (&other, &feat_ok),
            (&small, &feat_ok),
            (&future, &feat_ok),
        ] {
            let (_, _, findings) = evaluate_crate_threshold(
                tgt(1000),
                eval,
                &[],
                std::slice::from_ref(record),
                Some(change),
            );
            assert!(
                findings
                    .iter()
                    .any(|f| f.blocking && f.rule == LocRuleKind::AmendRequired100)
            );
        }
        let (_, _, f_yes) =
            evaluate_crate_threshold(tgt(1000), eval, &[], &[amend], Some(&feat_ok));
        assert!(f_yes.iter().all(|f| !f.blocking));

        let del = CrateMergeDelta {
            non_test_loc_delta: -15,
            declared_kind: Some(DeclaredMergeKind::Deletion),
            ..feat_100.clone()
        };
        let (_, cls, f) = evaluate_crate_threshold(tgt(1150), eval, &[], &[], Some(&del));
        assert_eq!(cls, EffectiveMergeClass::Deletion);
        assert!(f.iter().all(|x| !x.blocking));

        let tf = CrateMergeDelta {
            non_test_loc_delta: 0,
            touched_paths: vec!["crates/fchem-elements/tests/exact.rs".to_string()],
            declared_kind: Some(DeclaredMergeKind::TestFix),
            ..feat_100.clone()
        };
        let (_, cls, f) = evaluate_crate_threshold(tgt(1150), eval, &[], &[], Some(&tf));
        assert_eq!(cls, EffectiveMergeClass::TestFix);
        assert!(f.iter().all(|x| !x.blocking));

        let rf = CrateMergeDelta {
            non_test_loc_delta: -5,
            declared_kind: Some(DeclaredMergeKind::NetNegativeRefactor),
            ..feat_100.clone()
        };
        let (_, cls, f) = evaluate_crate_threshold(tgt(1150), eval, &[], &[], Some(&rf));
        assert_eq!(cls, EffectiveMergeClass::NetNegativeRefactor);
        assert!(f.iter().all(|x| !x.blocking));

        let fx = CrateMergeDelta {
            non_test_loc_delta: 25,
            declared_kind: Some(DeclaredMergeKind::CorrectnessFix),
            debt_id: Some("DEBT-001".to_string()),
            ..feat_100.clone()
        };
        let (_, cls, f) = evaluate_crate_threshold(tgt(1151), eval, &[debt], &[], Some(&fx));
        assert!(matches!(cls, EffectiveMergeClass::DebtRecordedFix { .. }));
        assert!(f.iter().all(|x| !x.blocking));

        let (_, _, f) = evaluate_crate_threshold(tgt(1150), eval, &[], &[], Some(&feat_100));
        assert!(
            f.iter()
                .any(|x| x.blocking && x.rule == LocRuleKind::CeilingFeatureOverrun)
        );
    }

    #[test]
    fn kill_sub_04_three_fields_and_correctness_fix_still_merges() {
        let unfired = KillSub04Report::evaluate(9_999, 10_000);
        assert!(!unfired.fired && unfired.portfolio_action == PortfolioAction::Continue);
        assert!(validate_kill_sub_04_json(&parse_json(&unfired.to_json_object()).unwrap()).is_ok());

        let fired = KillSub04Report::evaluate(10_001, 10_000);
        assert!(fired.fired && fired.test_disposition == TestDisposition::CriterionNotMet);
        assert_eq!(
            fired.scientific_conclusion,
            ScientificConclusion::Inconclusive
        );
        assert_eq!(fired.portfolio_action, PortfolioAction::Shelve);
        assert!(
            fired
                .re_entry_criterion
                .as_deref()
                .is_some_and(|s| s.contains("until") && s.contains("reports"))
        );
        assert!(fired.new_frontier_crates_frozen && !fired.blocks_correctness_fixes);
        assert!(validate_kill_sub_04_json(&parse_json(&fired.to_json_object()).unwrap()).is_ok());

        let eval = UtcDate::parse("2026-12-10").unwrap();
        let debt = sample_debt("DEBT-009", "fchem-elements", 10, "2026-12-10", "2026-12-30");
        let fix = CrateMergeDelta {
            crate_name: "fchem-elements".to_string(),
            non_test_loc_delta: 10,
            touched_paths: vec!["crates/fchem-elements/src/exact.rs".to_string()],
            declared_kind: Some(DeclaredMergeKind::CorrectnessFix),
            debt_id: Some("DEBT-009".to_string()),
            amendment_id: None,
        };
        let target = CrateEvalTarget {
            crate_name: "fchem-elements",
            measured_loc: 3500,
            target_high: 3000,
            ceiling: 3450,
        };
        let (_, cls, f) = evaluate_crate_threshold(target, eval, &[debt], &[], Some(&fix));
        assert!(
            matches!(cls, EffectiveMergeClass::DebtRecordedFix { .. })
                && f.iter().all(|x| !x.blocking)
        );

        assert!(
            validate_kill_sub_04_json(
                &parse_json(r#"{"kill_id":"KILL-SUB-04","status":"Shelve"}"#).unwrap()
            )
            .is_err()
        );
        assert!(validate_kill_sub_04_json(&parse_json(r#"{"kill_id":"KILL-SUB-04","test_disposition":"CriterionNotMet","scientific_conclusion":"Inconclusive","portfolio_action":""}"#).unwrap()).is_err());
    }

    #[test]
    fn property_date_monotonicity_1000_seeded_cases() {
        const MASTER_SEED: u64 = 0xFC00_0214_2026_1130;
        let mut state = MASTER_SEED;
        let mut next_u64 = || -> u64 {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        let epoch_2025 = UtcDate::parse("2025-01-01").unwrap().days_since_epoch();
        let feat = CrateMergeDelta {
            crate_name: "fchem-elements".to_string(),
            non_test_loc_delta: 20,
            touched_paths: vec!["crates/fchem-elements/src/exact.rs".to_string()],
            declared_kind: Some(DeclaredMergeKind::FeatureGrowth),
            debt_id: None,
            amendment_id: None,
        };
        let target = CrateEvalTarget {
            crate_name: "fchem-elements",
            measured_loc: 500,
            target_high: 3000,
            ceiling: 3450,
        };
        for case_idx in 0..1_000 {
            let opened = UtcDate::from_days_since_epoch(epoch_2025 + (next_u64() % 1_826) as i64);
            let due = opened.add_days((next_u64() % 31) as i64);
            let debt = DebtRecord {
                id: format!("DEBT-{:04}", case_idx + 1),
                crate_name: "fchem-elements".to_string(),
                category: [
                    DebtCategory::Correctness,
                    DebtCategory::Security,
                    DebtCategory::DataIntegrity,
                ][case_idx % 3],
                delta: 15,
                rationale: "seeded property case".to_string(),
                opened_date: opened,
                repayment: "refactor".to_string(),
                due_date: due,
                status: DebtStatus::Open,
                repayment_commit: None,
                amendment_id: None,
            };
            let (a, b) = ((next_u64() % 51) as i64 - 5, (next_u64() % 51) as i64 - 5);
            let (d1, d2) = (opened.add_days(a.min(b)), opened.add_days(a.max(b)));
            let (_, _, f1) =
                evaluate_crate_threshold(target, d1, std::slice::from_ref(&debt), &[], Some(&feat));
            let (_, _, f2) =
                evaluate_crate_threshold(target, d2, std::slice::from_ref(&debt), &[], Some(&feat));
            let (fail1, fail2) = (f1.iter().any(|x| x.blocking), f2.iter().any(|x| x.blocking));
            assert!(
                !(fail1 && !fail2),
                "seed={MASTER_SEED:#x} case={case_idx} d1={d1} d2={d2}"
            );
            assert_eq!(
                fail1,
                d1 > due,
                "seed={MASTER_SEED:#x} case={case_idx} d1={d1}"
            );
            assert_eq!(
                fail2,
                d2 > due,
                "seed={MASTER_SEED:#x} case={case_idx} d2={d2}"
            );
        }
    }
}
