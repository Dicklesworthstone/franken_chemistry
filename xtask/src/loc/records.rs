//! UTC date arithmetic and `[[debt]]` / `[[amendment]]` / `[[owner_ruling]]` record validation
//! (BD-021.04; plan §44.4 DESIGN, R5 review; PD-252).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::registry_toml::TomlValue;

pub const MAX_DEBT_DAYS: i64 = 30;
pub const ALLOWED_AMENDMENT_FIELDS: &[&str] =
    &["target_low", "target_high", "ceiling", "slice_by_row"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UtcDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl UtcDate {
    pub fn from_ymd(year: i32, month: u8, day: u8) -> Result<Self, String> {
        if !(1..=12).contains(&month) {
            return Err(format!("invalid month `{month}`"));
        }
        let max_d = days_in_month(year, month);
        if !(1..=max_d).contains(&day) {
            return Err(format!("invalid day `{day}` for {year:04}-{month:02}"));
        }
        Ok(Self { year, month, day })
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        let b = raw.as_bytes();
        let ok = b.len() == 10
            && b[4] == b'-'
            && b[7] == b'-'
            && b[0..4].iter().all(u8::is_ascii_digit)
            && b[5..7].iter().all(u8::is_ascii_digit)
            && b[8..10].iter().all(u8::is_ascii_digit);
        if !ok {
            return Err(format!("invalid UTC date `{raw}` (expected YYYY-MM-DD)"));
        }
        let y: i32 = raw[0..4].parse().map_err(|_| format!("bad year `{raw}`"))?;
        let m: u8 = raw[5..7]
            .parse()
            .map_err(|_| format!("bad month `{raw}`"))?;
        let d: u8 = raw[8..10].parse().map_err(|_| format!("bad day `{raw}`"))?;
        Self::from_ymd(y, m, d).map_err(|e| format!("invalid UTC date `{raw}`: {e}"))
    }

    #[must_use]
    pub fn today_utc() -> Self {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        Self::from_days_since_epoch((secs / 86_400) as i64)
    }

    #[must_use]
    pub fn days_since_epoch(self) -> i64 {
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = (y - era * 400) as u64;
        let (m, d) = (u64::from(self.month), u64::from(self.day));
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + (doe as i64) - 719_468
    }

    #[must_use]
    pub fn from_days_since_epoch(days: i64) -> Self {
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = (z - era * 146_097) as u64;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = (yoe as i64) + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u8;
        let year = (y + i64::from(month <= 2)) as i32;
        Self { year, month, day }
    }

    #[must_use]
    pub fn days_until(self, other: Self) -> i64 {
        other.days_since_epoch() - self.days_since_epoch()
    }

    #[must_use]
    pub fn add_days(self, delta_days: i64) -> Self {
        Self::from_days_since_epoch(self.days_since_epoch() + delta_days)
    }
}

impl fmt::Display for UtcDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn days_in_month(y: i32, m: u8) -> u8 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        _ => 0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DebtCategory {
    Correctness,
    Security,
    DataIntegrity,
}

impl DebtCategory {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "correctness" => Ok(Self::Correctness),
            "security" => Ok(Self::Security),
            "data-integrity" => Ok(Self::DataIntegrity),
            _ => Err(format!("invalid debt category `{raw}`")),
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Correctness => "correctness",
            Self::Security => "security",
            Self::DataIntegrity => "data-integrity",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DebtStatus {
    Open,
    Repaid,
    Amended,
}

impl DebtStatus {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "open" => Ok(Self::Open),
            "repaid" => Ok(Self::Repaid),
            "amended" => Ok(Self::Amended),
            _ => Err(format!("invalid debt status `{raw}`")),
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Repaid => "repaid",
            Self::Amended => "amended",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerRulingRecord {
    pub id: String,
    pub approved_by: String,
    pub approved_date: UtcDate,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebtRecord {
    pub id: String,
    pub crate_name: String,
    pub category: DebtCategory,
    pub delta: i64,
    pub rationale: String,
    pub opened_date: UtcDate,
    pub repayment: String,
    pub due_date: UtcDate,
    pub status: DebtStatus,
    pub repayment_commit: Option<String>,
    pub amendment_id: Option<String>,
}

impl DebtRecord {
    #[must_use]
    pub fn is_overdue(&self, eval_date: UtcDate) -> bool {
        self.status == DebtStatus::Open && eval_date > self.due_date
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmendmentRecord {
    pub id: String,
    pub crate_name: String,
    pub category: String,
    pub delta: i64,
    pub rationale: String,
    pub opened_date: UtcDate,
    pub owner_approval: String,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordValidationError {
    pub record_id: String,
    pub field: String,
    pub detail: String,
}

impl RecordValidationError {
    #[must_use]
    pub fn new(id: impl Into<String>, field: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            record_id: id.into(),
            field: field.into(),
            detail: detail.into(),
        }
    }
}

impl fmt::Display for RecordValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "record `{}` field `{}`: {}",
            self.record_id, self.field, self.detail
        )
    }
}

impl std::error::Error for RecordValidationError {}

type Tbl = BTreeMap<String, TomlValue>;

fn table_entries<'a>(
    root: &'a Tbl,
    key: &str,
) -> Result<Vec<(String, &'a Tbl)>, RecordValidationError> {
    let Some(val) = root.get(key) else {
        return Ok(Vec::new());
    };
    let arr = val
        .as_array()
        .ok_or_else(|| RecordValidationError::new(key, key, "expected array"))?;
    arr.iter()
        .enumerate()
        .map(|(i, item)| {
            let fb = format!("{key}[{i}]");
            let t = item
                .as_table()
                .ok_or_else(|| RecordValidationError::new(&fb, "table", "expected table"))?;
            Ok((fb, t))
        })
        .collect()
}

fn req_date(tbl: &Tbl, key: &str, id: &str) -> Result<UtcDate, RecordValidationError> {
    UtcDate::parse(&req_str(tbl, key, id)?).map_err(|e| RecordValidationError::new(id, key, e))
}

pub fn parse_owner_rulings(root: &Tbl) -> Result<Vec<OwnerRulingRecord>, RecordValidationError> {
    table_entries(root, "owner_ruling")?
        .into_iter()
        .map(|(fb, t)| {
            let id = req_str(t, "id", &fb)?;
            if !is_valid_family_id(&id, "OWNER-RULING-") {
                return Err(RecordValidationError::new(
                    &id,
                    "id",
                    "expected OWNER-RULING-<digits>",
                ));
            }
            Ok(OwnerRulingRecord {
                approved_by: req_str(t, "approved_by", &id)?,
                approved_date: req_date(t, "approved_date", &id)?,
                summary: req_str(t, "summary", &id)?,
                id,
            })
        })
        .collect()
}

pub fn parse_debts(root: &Tbl) -> Result<Vec<DebtRecord>, RecordValidationError> {
    table_entries(root, "debt")?
        .into_iter()
        .map(|(fb, t)| {
            let id = req_str(t, "id", &fb)?;
            Ok(DebtRecord {
                crate_name: req_str(t, "crate", &id)?,
                category: DebtCategory::parse(&req_str(t, "category", &id)?)
                    .map_err(|e| RecordValidationError::new(&id, "category", e))?,
                delta: req_i64(t, "delta", &id)?,
                rationale: req_str(t, "rationale", &id)?,
                opened_date: req_date(t, "opened_date", &id)?,
                repayment: req_str(t, "repayment", &id)?,
                due_date: req_date(t, "due_date", &id)?,
                status: DebtStatus::parse(&req_str(t, "status", &id)?)
                    .map_err(|e| RecordValidationError::new(&id, "status", e))?,
                repayment_commit: opt_str(t, "repayment_commit", &id)?,
                amendment_id: opt_str(t, "amendment_id", &id)?,
                id,
            })
        })
        .collect()
}

pub fn parse_amendments(root: &Tbl) -> Result<Vec<AmendmentRecord>, RecordValidationError> {
    table_entries(root, "amendment")?
        .into_iter()
        .map(|(fb, t)| {
            let id = req_str(t, "id", &fb)?;
            Ok(AmendmentRecord {
                crate_name: req_str(t, "crate", &id)?,
                category: req_str(t, "category", &id)?,
                delta: req_i64(t, "delta", &id)?,
                rationale: req_str(t, "rationale", &id)?,
                opened_date: req_date(t, "opened_date", &id)?,
                owner_approval: req_str(t, "owner_approval", &id)?,
                changed_fields: req_str_array(t, "changed_fields", &id)?,
                id,
            })
        })
        .collect()
}

/// Validate all `[[owner_ruling]]`, `[[amendment]]`, and `[[debt]]` records fail-closed.
pub fn validate_records(
    known_crates: &BTreeSet<String>,
    owner_rulings: &[OwnerRulingRecord],
    amendments: &[AmendmentRecord],
    debts: &[DebtRecord],
) -> Result<(), Vec<RecordValidationError>> {
    let mut errs = Vec::new();
    let mut err = |id: &str, f: &str, msg: &str| errs.push(RecordValidationError::new(id, f, msg));

    let mut ruling_ids = BTreeSet::new();
    for r in owner_rulings {
        if !is_valid_family_id(&r.id, "OWNER-RULING-") {
            err(&r.id, "id", "expected OWNER-RULING-<digits>");
        }
        if !ruling_ids.insert(r.id.clone()) {
            err(&r.id, "id", "duplicate owner ruling id");
        }
        for (f, v) in [("approved_by", &r.approved_by), ("summary", &r.summary)] {
            if v.trim().is_empty() {
                err(&r.id, f, "must be non-empty");
            }
        }
    }

    let mut seen_ids = BTreeSet::new();
    let mut amends_by_id: BTreeMap<&str, &AmendmentRecord> = BTreeMap::new();
    for a in amendments {
        if !is_valid_family_id(&a.id, "BUDGET-AMEND-") {
            err(&a.id, "id", "expected BUDGET-AMEND-<digits>");
        }
        if !seen_ids.insert(a.id.clone()) {
            err(&a.id, "id", "duplicate family ID");
        }
        if !known_crates.contains(&a.crate_name) {
            err(&a.id, "crate", &format!("unknown crate `{}`", a.crate_name));
        }
        for (f, v) in [("category", &a.category), ("rationale", &a.rationale)] {
            if v.trim().is_empty() {
                err(&a.id, f, "must be non-empty");
            }
        }
        if a.delta == 0 {
            err(&a.id, "delta", "must be non-zero");
        }
        if !is_valid_family_id(&a.owner_approval, "OWNER-RULING-")
            || !ruling_ids.contains(&a.owner_approval)
        {
            err(
                &a.id,
                "owner_approval",
                &format!("unresolvable ruling `{}`", a.owner_approval),
            );
        }
        if a.changed_fields.is_empty() {
            err(&a.id, "changed_fields", "must name >= 1 changed field");
        }
        let mut seen_f = BTreeSet::new();
        for f in &a.changed_fields {
            if !ALLOWED_AMENDMENT_FIELDS.contains(&f.as_str()) || !seen_f.insert(f.as_str()) {
                err(
                    &a.id,
                    "changed_fields",
                    &format!("invalid/duplicate field `{f}`"),
                );
            }
        }
        amends_by_id.insert(a.id.as_str(), a);
    }

    for d in debts {
        if !is_valid_family_id(&d.id, "DEBT-") {
            err(&d.id, "id", "expected DEBT-<digits>");
        }
        if !seen_ids.insert(d.id.clone()) {
            err(&d.id, "id", "duplicate family ID");
        }
        if !known_crates.contains(&d.crate_name) {
            err(&d.id, "crate", &format!("unknown crate `{}`", d.crate_name));
        }
        if d.delta == 0 {
            err(&d.id, "delta", "must be non-zero");
        }
        for (f, v) in [("rationale", &d.rationale), ("repayment", &d.repayment)] {
            if v.trim().is_empty() {
                err(&d.id, f, "must be non-empty");
            }
        }
        let span = d.opened_date.days_until(d.due_date);
        if !(0..=MAX_DEBT_DAYS).contains(&span) {
            err(
                &d.id,
                "due_date",
                &format!("span {span}d outside 0..={MAX_DEBT_DAYS}"),
            );
        }
        fn non_blank(o: &Option<String>) -> Option<&str> {
            o.as_deref().map(str::trim).filter(|s| !s.is_empty())
        }
        match d.status {
            DebtStatus::Open => {
                if non_blank(&d.repayment_commit).is_some() {
                    err(
                        &d.id,
                        "repayment_commit",
                        "open debt must not set repayment_commit",
                    );
                }
                if non_blank(&d.amendment_id).is_some() {
                    err(&d.id, "amendment_id", "open debt must not set amendment_id");
                }
            }
            DebtStatus::Repaid if non_blank(&d.repayment_commit).is_none() => {
                err(
                    &d.id,
                    "repayment_commit",
                    "repaid debt requires repayment_commit",
                );
            }
            DebtStatus::Repaid => {}
            DebtStatus::Amended => match non_blank(&d.amendment_id) {
                Some(aid) => match amends_by_id.get(aid) {
                    None => err(&d.id, "amendment_id", &format!("unresolvable `{aid}`")),
                    Some(a) if a.crate_name != d.crate_name => {
                        err(
                            &d.id,
                            "amendment_id",
                            &format!("`{aid}` targets `{}`", a.crate_name),
                        );
                    }
                    Some(_) => {}
                },
                None => err(&d.id, "amendment_id", "amended debt requires amendment_id"),
            },
        }
    }
    if errs.is_empty() { Ok(()) } else { Err(errs) }
}

#[must_use]
pub fn is_valid_family_id(id: &str, prefix: &str) -> bool {
    id.strip_prefix(prefix)
        .is_some_and(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit()))
}

fn req_str(t: &Tbl, k: &str, id: &str) -> Result<String, RecordValidationError> {
    let s = t
        .get(k)
        .and_then(TomlValue::as_str)
        .ok_or_else(|| RecordValidationError::new(id, k, "missing string"))?;
    if s.trim().is_empty() {
        return Err(RecordValidationError::new(id, k, "must be non-empty"));
    }
    Ok(s.to_string())
}

fn opt_str(t: &Tbl, k: &str, id: &str) -> Result<Option<String>, RecordValidationError> {
    t.get(k)
        .map(|v| {
            v.as_str()
                .map(ToString::to_string)
                .ok_or_else(|| RecordValidationError::new(id, k, "expected string"))
        })
        .transpose()
}

fn req_i64(t: &Tbl, k: &str, id: &str) -> Result<i64, RecordValidationError> {
    t.get(k)
        .and_then(TomlValue::as_i64)
        .ok_or_else(|| RecordValidationError::new(id, k, "missing signed integer"))
}

fn req_str_array(t: &Tbl, k: &str, id: &str) -> Result<Vec<String>, RecordValidationError> {
    let arr = t
        .get(k)
        .and_then(TomlValue::as_array)
        .ok_or_else(|| RecordValidationError::new(id, k, "missing string array"))?;
    arr.iter()
        .map(|v| {
            v.as_str()
                .map(ToString::to_string)
                .ok_or_else(|| RecordValidationError::new(id, k, "element must be string"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry_toml::parse_toml;

    fn crates(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|s| (*s).to_string()).collect()
    }

    fn base_ruling() -> OwnerRulingRecord {
        OwnerRulingRecord {
            id: "OWNER-RULING-001".to_string(),
            approved_by: "jemanuel".to_string(),
            approved_date: UtcDate::parse("2026-12-01").unwrap(),
            summary: "Approved M0 amendment".to_string(),
        }
    }

    fn base_debt(opened: &str, due: &str, status: DebtStatus) -> DebtRecord {
        DebtRecord {
            id: "DEBT-001".to_string(),
            crate_name: "fchem-elements".to_string(),
            category: DebtCategory::Correctness,
            delta: 40,
            rationale: "Checked overflow guard".to_string(),
            opened_date: UtcDate::parse(opened).unwrap(),
            repayment: "Refactor parser tables".to_string(),
            due_date: UtcDate::parse(due).unwrap(),
            status,
            repayment_commit: None,
            amendment_id: None,
        }
    }

    fn base_amendment() -> AmendmentRecord {
        AmendmentRecord {
            id: "BUDGET-AMEND-001".to_string(),
            crate_name: "fchem-elements".to_string(),
            category: "budget-amendment".to_string(),
            delta: 500,
            rationale: "Expand exact codec tests".to_string(),
            opened_date: UtcDate::parse("2026-12-01").unwrap(),
            owner_approval: "OWNER-RULING-001".to_string(),
            changed_fields: vec!["target_high".to_string(), "ceiling".to_string()],
        }
    }

    #[test]
    fn utc_date_round_trip_and_leap_years() {
        for raw in [
            "1970-01-01",
            "2000-02-29",
            "2024-02-29",
            "2026-11-30",
            "2026-12-31",
        ] {
            let d = UtcDate::parse(raw).unwrap();
            assert_eq!(d.to_string(), raw);
            assert_eq!(UtcDate::from_days_since_epoch(d.days_since_epoch()), d);
        }
        for bad in ["2026-02-29", "2026-04-31", "2026-13-01", "2026-1-01"] {
            assert!(UtcDate::parse(bad).is_err());
        }
        let d0 = UtcDate::parse("2026-12-01").unwrap();
        assert_eq!(d0.add_days(30), UtcDate::parse("2026-12-31").unwrap());
        assert_eq!(d0.days_until(d0.add_days(30)), 30);
    }

    #[test]
    fn rejects_missing_field_on_parse() {
        let toml = "[[debt]]\nid = \"DEBT-001\"\ncrate = \"fchem-elements\"\ncategory = \"correctness\"\ndelta = 12\nopened_date = \"2026-12-01\"\nrepayment = \"refactor\"\ndue_date = \"2026-12-15\"\nstatus = \"open\"\n";
        let root = parse_toml(toml).unwrap();
        let err = parse_debts(&root).expect_err("missing rationale must fail");
        assert_eq!(err.record_id, "DEBT-001");
        assert_eq!(err.field, "rationale");
    }

    #[test]
    fn rejects_duplicate_family_id_due_beyond_30_closed_without_closure_and_unapproved_amendment() {
        let known = crates(&["fchem-elements"]);
        let rulings = vec![base_ruling()];

        let dup = vec![
            base_debt("2026-12-01", "2026-12-31", DebtStatus::Open),
            base_debt("2026-12-02", "2026-12-20", DebtStatus::Open),
        ];
        assert!(
            validate_records(&known, &rulings, &[], &dup)
                .unwrap_err()
                .iter()
                .any(|e| e.record_id == "DEBT-001" && e.field == "id")
        );

        assert!(
            validate_records(
                &known,
                &rulings,
                &[],
                &[base_debt("2026-12-01", "2026-12-01", DebtStatus::Open)]
            )
            .is_ok()
        );
        assert!(
            validate_records(
                &known,
                &rulings,
                &[],
                &[base_debt("2026-12-01", "2026-12-31", DebtStatus::Open)]
            )
            .is_ok()
        );
        let bad_31 = vec![base_debt("2026-12-01", "2027-01-01", DebtStatus::Open)];
        assert!(
            validate_records(&known, &rulings, &[], &bad_31)
                .unwrap_err()
                .iter()
                .any(|e| e.field == "due_date")
        );

        let bad_rep = vec![base_debt("2026-12-01", "2026-12-15", DebtStatus::Repaid)];
        assert!(
            validate_records(&known, &rulings, &[], &bad_rep)
                .unwrap_err()
                .iter()
                .any(|e| e.field == "repayment_commit")
        );

        let bad_amd = vec![base_debt("2026-12-01", "2026-12-15", DebtStatus::Amended)];
        assert!(
            validate_records(&known, &rulings, &[], &bad_amd)
                .unwrap_err()
                .iter()
                .any(|e| e.field == "amendment_id")
        );

        let mut good_rep = base_debt("2026-12-01", "2026-12-15", DebtStatus::Repaid);
        good_rep.repayment_commit = Some("abc12345".to_string());
        assert!(validate_records(&known, &rulings, &[], &[good_rep]).is_ok());

        let mut good_amd_debt = base_debt("2026-12-01", "2026-12-15", DebtStatus::Amended);
        good_amd_debt.amendment_id = Some("BUDGET-AMEND-001".to_string());
        assert!(validate_records(&known, &rulings, &[base_amendment()], &[good_amd_debt]).is_ok());

        let mut bad_amend = base_amendment();
        bad_amend.owner_approval = "OWNER-RULING-999".to_string();
        assert!(
            validate_records(&known, &rulings, &[bad_amend], &[])
                .unwrap_err()
                .iter()
                .any(|e| e.field == "owner_approval")
        );
    }
}
