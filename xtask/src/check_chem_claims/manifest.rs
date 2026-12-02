//! G-VV-CGR-02, vv-manifest parity over `chem-v1.tsv` (§48.10, §48.5, OPEN-VV-06; BD-059.07).
//!
//! The manifest carries FrankenSim's kitchen header verbatim (`data/vv-corpus/kitchen/kitchen-v1.tsv` and
//! `xtask/src/kitchen_claims.rs` `MANIFEST_EXPECTED_HEADER` at the pinned rev), thirteen tab-separated columns per row,
//! `schema_version` 1, unique `chem-*` case ids, closed status and partition values, absence rows (`level` absence,
//! status `absent-hunt` or `refused-retention`) partitioned `not-applicable`, and value-bearing rows partitioned
//! `oracle-public` or `holdout-locked` with a metric, a finite SI reference value, a source and a licence. OPEN-VV-06's
//! default is enforced per property family (the `family` column): at least 25 % of a family's value-bearing rows are
//! `holdout-locked` (exact integer comparison, `4·holdout ≥ value_bearing`). A family with no value-bearing rows is
//! reported as such and never counted a pass on the fraction; a manifest with none at all leaves the fraction
//! undecided. Every `vvreg:chem-*` reference of the claims registry resolves to a case id, fail-closed.
//!
//! What green does NOT prove: B5's stricter cohort rules (applied on top, OPEN-VV-06), that a hold-out row is actually
//! sealed from the agents that fit against the corpus, or that a reference value is right (CG2 and CGO-03).

use std::collections::{BTreeMap, BTreeSet};

/// FrankenSim's kitchen manifest header at the pinned rev.
pub const KITCHEN_HEADER: &str = "schema_version\tcase_id\tfamily\tlevel\tmetric\treference_value_si\tacceptance\tformula\tsource\tlicense\tretention\tstatus\tpartition";
/// Status values (kitchen).
pub const STATUS_VALUES: [&str; 4] = [
    "reference-only",
    "active",
    "absent-hunt",
    "refused-retention",
];
/// Partition values (kitchen).
pub const PARTITION_VALUES: [&str; 3] = ["oracle-public", "holdout-locked", "not-applicable"];

/// One family's hold-out count.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Family {
    pub value_bearing: usize,
    pub holdout: usize,
}

impl Family {
    /// `Some(true)` at or above 25 %, `Some(false)` below, `None` with no value-bearing rows.
    #[must_use]
    pub fn passes(&self) -> Option<bool> {
        (self.value_bearing > 0).then(|| self.holdout.saturating_mul(4) >= self.value_bearing)
    }
}

/// One parity refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestFinding {
    /// `header`, `row`, `duplicate-id`, `holdout-fraction` or `unresolved-ref`.
    pub check: &'static str,
    pub subject: String,
    pub detail: String,
}

/// The parsed manifest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manifest {
    /// Case ids in file order.
    pub ids: Vec<String>,
    pub families: BTreeMap<String, Family>,
    pub findings: Vec<ManifestFinding>,
}

impl Manifest {
    /// `vvreg:` ids this manifest resolves.
    #[must_use]
    pub fn vvreg_ids(&self) -> BTreeSet<String> {
        self.ids.iter().map(|i| format!("vvreg:{i}")).collect()
    }

    /// True when some family has value-bearing rows (the fraction is decided).
    #[must_use]
    pub fn fraction_decided(&self) -> bool {
        self.families.values().any(|f| f.value_bearing > 0)
    }
}

/// Parse and check `chem-v1.tsv`.
#[must_use]
pub fn check_manifest(text: &str) -> Manifest {
    let mut m = Manifest::default();
    let push = |m: &mut Manifest, check, subject: String, detail: String| {
        m.findings.push(ManifestFinding {
            check,
            subject,
            detail,
        });
    };
    let mut lines = text.lines().enumerate();
    match lines.next() {
        Some((_, h)) if h.trim_end_matches('\r') == KITCHEN_HEADER => {}
        Some((_, h)) => {
            push(
                &mut m,
                "header",
                "chem-v1.tsv".into(),
                format!("header {h:?} is not the kitchen header {KITCHEN_HEADER:?}"),
            );
            return m;
        }
        None => {
            push(
                &mut m,
                "header",
                "chem-v1.tsv".into(),
                "the manifest is empty; it carries the kitchen header".into(),
            );
            return m;
        }
    }
    let mut seen = BTreeSet::new();
    for (n, raw) in lines {
        let line = raw.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let at = format!("chem-v1.tsv:L{}", n + 1);
        let c: Vec<&str> = line.split('\t').map(str::trim).collect();
        if c.len() != 13 {
            push(
                &mut m,
                "row",
                at,
                format!("expected 13 tab-separated columns, found {}", c.len()),
            );
            continue;
        }
        let (schema, id, family, level, metric, value) = (c[0], c[1], c[2], c[3], c[4], c[5]);
        let (source, license, status, partition) = (c[8], c[9], c[11], c[12]);
        if schema != "1" {
            push(
                &mut m,
                "row",
                at.clone(),
                format!("schema_version {schema:?}; expected \"1\""),
            );
        }
        let well_formed = id.strip_prefix("chem-").is_some_and(|t| {
            !t.is_empty()
                && t.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        });
        if !well_formed {
            push(
                &mut m,
                "row",
                at,
                format!("case_id {id:?} is not chem-[a-z0-9-]+"),
            );
            continue;
        }
        if !seen.insert(id.to_owned()) {
            push(
                &mut m,
                "duplicate-id",
                id.to_owned(),
                format!("case_id {id} appears twice"),
            );
            continue;
        }
        m.ids.push(id.to_owned());
        if family.is_empty() {
            push(
                &mut m,
                "row",
                id.to_owned(),
                "the family column is empty".into(),
            );
        }
        if !STATUS_VALUES.contains(&status) {
            push(
                &mut m,
                "row",
                id.to_owned(),
                format!("status {status:?} is outside {STATUS_VALUES:?}"),
            );
        }
        if !PARTITION_VALUES.contains(&partition) {
            push(
                &mut m,
                "row",
                id.to_owned(),
                format!("partition {partition:?} is outside {PARTITION_VALUES:?}"),
            );
        }
        let absence =
            level == "absence" || status == "absent-hunt" || status == "refused-retention";
        if absence {
            if partition != "not-applicable" {
                push(
                    &mut m,
                    "row",
                    id.to_owned(),
                    format!("an absence row has partition {partition:?}; expected not-applicable"),
                );
            }
            m.families.entry(family.to_owned()).or_default();
            continue;
        }
        let f = m.families.entry(family.to_owned()).or_default();
        f.value_bearing += 1;
        if partition == "holdout-locked" {
            f.holdout += 1;
        } else if partition != "oracle-public" {
            push(
                &mut m,
                "row",
                id.to_owned(),
                format!(
                    "a value-bearing row is oracle-public or holdout-locked, not {partition:?}"
                ),
            );
        }
        if metric.is_empty() || metric == "none" {
            push(
                &mut m,
                "row",
                id.to_owned(),
                "a value-bearing row declares a metric".into(),
            );
        }
        if !value.parse::<f64>().is_ok_and(f64::is_finite) {
            push(
                &mut m,
                "row",
                id.to_owned(),
                format!("reference_value_si {value:?} is not a finite number"),
            );
        }
        if source.is_empty() || license.is_empty() {
            push(
                &mut m,
                "row",
                id.to_owned(),
                "a value-bearing row declares its source and licence".into(),
            );
        }
    }
    let below: Vec<(String, Family)> = m
        .families
        .iter()
        .filter(|(_, f)| f.passes() == Some(false))
        .map(|(k, f)| (k.clone(), *f))
        .collect();
    for (k, f) in below {
        push(
            &mut m,
            "holdout-fraction",
            k.clone(),
            format!(
                "family {k} holds {}/{} holdout-locked value-bearing rows, below 25 % (PD-53; OPEN-VV-06)",
                f.holdout, f.value_bearing
            ),
        );
    }
    m
}

/// `vvreg:chem-*` references that do not resolve into the manifest (`None`: the manifest is absent, so none does).
#[must_use]
pub fn unresolved<'a>(
    refs: impl IntoIterator<Item = &'a str>,
    m: Option<&Manifest>,
) -> Vec<String> {
    let ids = m.map(Manifest::vvreg_ids).unwrap_or_default();
    refs.into_iter()
        .filter(|r| r.starts_with("vvreg:chem-") && !ids.contains(*r))
        .map(str::to_owned)
        .collect()
}
