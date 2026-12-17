//! CGR-05, the tolerance ratchet (BD-060.01, BD-060.02; plan §48.10, §48.13; RISK-19; OPEN-VV-08).
//!
//! Every change to a gate's acceptance region in `fchem-gate-tolerances.toml`, tighter or looser, is versioned: it
//! appends a `history` row naming a bead and the evidence (rows are never edited), and it is admitted only when the
//! gate's declared honest-pass and defect-detection characteristics still hold. Numeric direction alone never decides.
//! By semantics: an `exact` bound is 0 and never changes; a `numerical` bound stays at least one decade above its
//! `error_enclosure`, the honest residual passes it and the planted residual fails it, and its `margin_class` agrees
//! with §48.13's two-decade rule; a `statistical` region carries a qualification record for that region whose
//! operating characteristics CGR-05 recomputes by exact binomial sums ([`super::binomial`]). Scope: a region scored by
//! a sealed design or a running monitor is never requalified in place, and a `TaskSpec` threshold is not an entry
//! (PD-454). A `thin-margin` gate cannot sit in a `live_default` row's battery.
//!
//! Static rules hold for every entry of the candidate file; diff rules compare it with the base.
//!
//! NOT checked here (and listed in every report, see [`NOT_CHECKED`]): the rerun of a changed gate's registered
//! `LivenessPair` under the new bound needs a liveness-harness capture (BD-058.04, BD-058.08); the CGR-80 envelope driver
//! is BD-505's (M1); whether a history row's evidence actually supports the change is a reviewer's call (only that it
//! names a bead and at least one workspace-relative path, each of which resolves to a file, is checked). A statistical
//! entry's registered characteristics never change, whether or not its region does (a removed power analysis is
//! `cgr-05/no-power-analysis`).

use std::collections::{BTreeMap, BTreeSet};

use super::Finding;
use super::bignum::Dec;
use super::binomial::{MAX_SEEDS, Rate, Recomputed, recompute};
use super::tol_file::{Entry, EntryKey, HistoryRow, OcRecord, Region, TolFile};

/// Gates the plan names as scored by a sealed design or a running monitor (§48.13 scope): their entries must declare
/// `sealed_design` or `monitor_segment`.
pub const KNOWN_SEALED: [&str; 2] = ["G-RUNG-13", "G-CLM-07"];

/// What CGR-05 does not decide, with the bead that does.
pub const NOT_CHECKED: [(&str, &str); 2] = [
    (
        "liveness rerun of the changed gate's LivenessPair under the new bound (needs a harness capture)",
        "BD-058.04/BD-058.08",
    ),
    ("CGR-80 operating-characteristic envelope driver", "BD-505"),
];

/// How an entry changed against the base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// No base to compare with.
    Unknown,
    /// Absent at the base.
    New,
    /// Same region at the base.
    Unchanged,
    /// The region changed.
    Changed,
    /// Present at the base, absent now.
    Removed,
}

impl Change {
    /// Lowercase label.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Change::Unknown => "unknown",
            Change::New => "new",
            Change::Unchanged => "unchanged",
            Change::Changed => "changed",
            Change::Removed => "removed",
        }
    }
}

/// One entry's report.
#[derive(Debug, Clone)]
pub struct EntryReport {
    pub key: EntryKey,
    pub change: Change,
    pub old_region: Option<String>,
    pub new_region: Option<String>,
    pub recomputed: Option<Recomputed>,
    pub findings: Vec<Finding>,
}

/// What CGR-05 reads besides the two files.
pub struct TolInput<'a> {
    /// The base file; `None` runs the static rules only.
    pub base: Option<&'a TolFile>,
    /// The candidate file.
    pub now: &'a TolFile,
    /// OC record texts at the base, keyed by the `oc_record` path.
    pub base_oc: &'a BTreeMap<String, String>,
    /// OC record texts in the candidate, keyed by the `oc_record` path.
    pub now_oc: &'a BTreeMap<String, String>,
    /// The closed gate register (`crates/fchem-vv/registers/gates.txt`).
    pub gates: &'a BTreeSet<String>,
    /// Gate id → keys of the `live_default: "yes"` claims rows whose battery holds it.
    pub live_default: &'a BTreeMap<String, Vec<String>>,
    /// Whether a workspace path is a file in the candidate (history evidence; a directory names no record); `None`
    /// leaves it unchecked.
    pub exists: Option<&'a dyn Fn(&str) -> bool>,
}

/// The verdict.
#[derive(Debug, Clone)]
pub struct TolVerdict {
    pub reports: Vec<EntryReport>,
    pub file_findings: Vec<Finding>,
    pub base_checked: bool,
}

impl TolVerdict {
    /// True when nothing failed.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings().next().is_none()
    }

    /// Every finding.
    pub fn findings(&self) -> impl Iterator<Item = &Finding> {
        self.file_findings
            .iter()
            .chain(self.reports.iter().flat_map(|r| r.findings.iter()))
    }

    /// True when some finding carries `rule`.
    #[must_use]
    pub fn has_rule(&self, rule: &str) -> bool {
        self.findings().any(|f| f.rule == rule)
    }

    /// The distinct rules that fired.
    #[must_use]
    pub fn rules(&self) -> BTreeSet<&'static str> {
        self.findings().map(|f| f.rule).collect()
    }

    /// The entry report for `key`.
    #[must_use]
    pub fn report(&self, key: &EntryKey) -> Option<&EntryReport> {
        self.reports.iter().find(|r| &r.key == key)
    }
}

/// `BD-<digits>` or `BD-<digits>.<digits>`.
#[must_use]
pub fn is_bead_id(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("BD-").or_else(|| s.strip_prefix("FW-")) else {
        return false;
    };
    let (a, b) = rest.split_once('.').unwrap_or((rest, "1"));
    !a.is_empty()
        && !b.is_empty()
        && a.bytes().all(|c| c.is_ascii_digit())
        && b.bytes().all(|c| c.is_ascii_digit())
}

/// §48.13's margin rule: `wide` when the bound sits at least a decade above the honest residual and the error
/// enclosure and at least a decade below the planted residual; otherwise `thin-margin`. Exact decimals.
#[must_use]
pub fn classify(bound: &Dec, enclosure: &Dec, honest: &Dec, planted: &Dec) -> &'static str {
    let floor = if honest > enclosure {
        honest
    } else {
        enclosure
    };
    if *bound >= floor.mul_small(10) && *planted >= bound.mul_small(10) {
        "wide"
    } else {
        "thin-margin"
    }
}

struct Ctx<'a, 'b> {
    input: &'b TolInput<'a>,
    out: Vec<Finding>,
    subject: String,
}

impl Ctx<'_, '_> {
    fn push(&mut self, rule: &'static str, detail: String) {
        self.out.push(Finding {
            rule,
            subject: self.subject.clone(),
            detail,
        });
    }
}

fn history_row_ok(c: &mut Ctx<'_, '_>, i: usize, row: &HistoryRow) {
    if !is_bead_id(&row.bead) {
        c.push(
            "cgr-05/history-row-malformed",
            format!(
                "history[{i}] bead `{}` is not a BD-<n>[.<m>] or FW-<n>[.<m>] id",
                row.bead
            ),
        );
    }
    // A part is a path when it holds a `/`, or when it names a file at the workspace root (`fchem-claims.json`): a
    // root-level record is as workspace-relative as a nested one, while prose ("trust me") resolves to no file.
    let paths: Vec<&str> = row
        .evidence
        .split(';')
        .map(|part| part.split("::").next().unwrap_or(part).trim())
        .filter(|p| p.contains('/') || (!p.is_empty() && c.input.exists.is_some_and(|f| f(p))))
        .collect();
    if paths.is_empty() {
        c.push(
            "cgr-05/history-evidence-unresolved",
            format!(
                "history[{i}] evidence `{}` names no workspace path (`<path>[::<test>]`, `;`-separated)",
                row.evidence
            ),
        );
    }
    for path in paths {
        if path.starts_with('/') || path.split('/').any(|s| s == "..") {
            c.push(
                "cgr-05/history-evidence-unresolved",
                format!("history[{i}] evidence path `{path}` is not a workspace-relative path"),
            );
        } else if let Some(exists) = c.input.exists
            && !exists(path)
        {
            c.push(
                "cgr-05/history-evidence-unresolved",
                format!("history[{i}] evidence path `{path}` does not exist in the candidate"),
            );
        }
    }
}

fn load_oc(c: &mut Ctx<'_, '_>, texts: &BTreeMap<String, String>, path: &str) -> Option<OcRecord> {
    let Some(text) = texts.get(path) else {
        c.push(
            "cgr-05/oc-record-missing",
            format!("oc_record `{path}` does not resolve; a statistical region needs its qualification record"),
        );
        return None;
    };
    match OcRecord::parse(text) {
        Ok(r) => Some(r),
        Err(e) => {
            c.push("cgr-05/oc-record-malformed", format!("`{path}`: {e}"));
            None
        }
    }
}

fn rate(c: &mut Ctx<'_, '_>, d: &Dec, what: &str) -> Option<Rate> {
    match Rate::from_dec(d) {
        Ok(r) => Some(r),
        Err(e) => {
            c.push("cgr-05/oc-record-malformed", format!("{what}: {e}"));
            None
        }
    }
}

/// Recompute a statistical entry's OC from its record and judge it against the registered characteristics.
fn requalify_statistical(
    c: &mut Ctx<'_, '_>,
    key: &EntryKey,
    accept_max: u64,
    rec: &OcRecord,
) -> Option<Recomputed> {
    if rec.gate != key.gate || rec.arm != key.arm {
        c.push(
            "cgr-05/oc-record-stale",
            format!(
                "the record names {}{}, not this entry",
                rec.gate,
                rec.arm
                    .as_deref()
                    .map(|a| format!("/{a}"))
                    .unwrap_or_default()
            ),
        );
    }
    if rec.accept_max != accept_max {
        c.push(
            "cgr-05/oc-record-stale",
            format!(
                "the record qualifies K <= {}, the entry accepts K <= {accept_max}: no record for the new region",
                rec.accept_max
            ),
        );
    }
    let seeds = match u32::try_from(rec.seeds) {
        Ok(s) if (1..=MAX_SEEDS).contains(&s) => s,
        _ => {
            c.push(
                "cgr-05/oc-record-malformed",
                format!("seeds {} is outside 1..={MAX_SEEDS}", rec.seeds),
            );
            return None;
        }
    };
    let null = rate(c, &rec.null_rate, "null_rate")?;
    let alt = match &rec.power {
        Some((a, _, _)) => Some(rate(c, a, "alternative_rate")?),
        None => {
            c.push(
                "cgr-05/no-power-analysis",
                "the record has no alternative rate, minimum detection or detection: a threshold change with no power analysis (PD-451)".to_owned(),
            );
            None
        }
    };
    let got = match recompute(seeds, accept_max, null, alt) {
        Ok(g) => g,
        Err(e) => {
            c.push("cgr-05/oc-record-malformed", e);
            return None;
        }
    };
    if got.false_rejection > rec.max_false_rejection {
        c.push(
            "cgr-05/oc-false-rejection",
            format!(
                "P[K > {accept_max} | n = {seeds}, p = {}] = {} exceeds the registered honest false rejection {} (PD-451)",
                rec.null_rate,
                got.false_rejection.to_fixed(10),
                rec.max_false_rejection
            ),
        );
    }
    if !got.false_rejection.agrees_with_stated(&rec.false_rejection) {
        c.push(
            "cgr-05/oc-stated-mismatch",
            format!(
                "stated false rejection {} disagrees with the exact {}",
                rec.false_rejection,
                got.false_rejection
                    .to_fixed(rec.false_rejection.scale() + 2)
            ),
        );
    }
    if let (Some((a, min, stated)), Some(det)) = (&rec.power, &got.detection) {
        if det < min {
            c.push(
                "cgr-05/oc-detection",
                format!(
                    "P[K > {accept_max} | n = {seeds}, p = {a}] = {} is below the registered detection {min}",
                    det.to_fixed(10)
                ),
            );
        }
        if !det.agrees_with_stated(stated) {
            c.push(
                "cgr-05/oc-stated-mismatch",
                format!(
                    "stated detection {stated} disagrees with the exact {}",
                    det.to_fixed(stated.scale() + 2)
                ),
            );
        }
    }
    Some(got)
}

fn check_static(c: &mut Ctx<'_, '_>, key: &EntryKey, e: &Entry) -> Option<Recomputed> {
    if !c.input.gates.contains(&key.gate) {
        c.push(
            "cgr-05/unknown-gate",
            format!(
                "{} is not in the closed GateId register; a TaskSpec threshold is a TaskSpec atom, not an entry (PD-454)",
                key.gate
            ),
        );
    }
    if KNOWN_SEALED.contains(&key.gate.as_str())
        && e.sealed_design.is_none()
        && e.monitor_segment.is_none()
    {
        c.push(
            "cgr-05/sealed-undeclared",
            "this gate is scored by a sealed design or a running monitor (§48.13); its entry must name it".to_owned(),
        );
    }
    match e.history.first() {
        Some(r) if r.change == "initial" => {}
        _ => c.push(
            "cgr-05/initial-missing",
            "the first history row must be the `initial` calibration row (OPEN-VV-08)".to_owned(),
        ),
    }
    for (i, row) in e.history.iter().enumerate().skip(1) {
        if row.change == "initial" {
            c.push(
                "cgr-05/history-row-malformed",
                format!("history[{i}]: `initial` is only the first row"),
            );
        }
    }
    let mut recomputed = None;
    match &e.region {
        Region::Exact { bound, .. } => {
            if !bound.is_zero() {
                c.push(
                    "cgr-05/exact-bound-nonzero",
                    format!("an exact entry carries bound = 0, not {bound}"),
                );
            }
        }
        Region::Numerical {
            bound,
            error_enclosure,
            honest_residual,
            planted_residual,
            margin_class,
            detection_floor,
            floor_evidence,
            ..
        } => {
            match (detection_floor, floor_evidence) {
                (None, None) => {}
                (Some(floor), Some(evidence)) => {
                    // FW-60.01: a gate that honours its bound first detects the planted defect at the sweep point
                    // 1.1 bounds; a floor at or below the bound, or coarser than 1.1 bounds, contradicts the claim.
                    if floor <= bound || floor.mul_small(10) > bound.mul_small(11) {
                        c.push(
                            "cgr-05/floor-off-bound",
                            format!(
                                "detection_floor {floor} is not in (bound, 1.1 bound] for bound {bound}: the gate \
                                 misses defects its claim catches, or rejects what it accepts"
                            ),
                        );
                    }
                    let path = evidence
                        .split("::")
                        .next()
                        .unwrap_or(evidence.as_str())
                        .trim();
                    let resolves = path.contains('/')
                        && !path.starts_with('/')
                        && !path.split('/').any(|s| s == "..")
                        && c.input.exists.is_none_or(|f| f(path));
                    if !resolves {
                        c.push(
                            "cgr-05/floor-evidence-unresolved",
                            format!("floor_evidence `{evidence}` names no workspace test path"),
                        );
                    }
                }
                _ => c.push(
                    "cgr-05/floor-incomplete",
                    "`detection_floor` and `floor_evidence` come together or not at all (FW-60.01)"
                        .to_owned(),
                ),
            }
            if *bound < error_enclosure.mul_small(10) {
                c.push(
                    "cgr-05/below-enclosure-margin",
                    format!(
                        "bound {bound} is less than one decade above its error enclosure {error_enclosure} (PD-452)"
                    ),
                );
            }
            if honest_residual > bound {
                c.push(
                    "cgr-05/honest-not-passing",
                    format!(
                        "honest residual {honest_residual} exceeds bound {bound}: open a bead, never loosen"
                    ),
                );
            }
            if planted_residual <= bound {
                c.push(
                    "cgr-05/planted-not-detected",
                    format!("planted residual {planted_residual} does not exceed bound {bound}"),
                );
            }
            let class = classify(bound, error_enclosure, honest_residual, planted_residual);
            if margin_class != class {
                c.push(
                    "cgr-05/margin-class",
                    format!("margin_class `{margin_class}` but §48.13's rule gives `{class}`"),
                );
            }
            if class == "thin-margin"
                && let Some(rows) = c.input.live_default.get(&key.gate)
            {
                let rows = rows.join(", ");
                c.push(
                    "cgr-05/thin-margin-live-default",
                    format!("a thin-margin gate sits in the battery of live_default row(s) {rows}"),
                );
            }
        }
        Region::Statistical {
            accept_max,
            oc_record,
        } => {
            let texts = c.input.now_oc;
            if let Some(rec) = load_oc(c, texts, oc_record) {
                recomputed = requalify_statistical(c, key, *accept_max, &rec);
            }
        }
    }
    recomputed
}

fn statistical_seeds(texts: &BTreeMap<String, String>, region: &Region) -> Option<u64> {
    match region {
        Region::Statistical { oc_record, .. } => texts
            .get(oc_record)
            .and_then(|t| OcRecord::parse(t).ok())
            .map(|r| r.seeds),
        _ => None,
    }
}

fn region_changed(input: &TolInput<'_>, b: &Entry, e: &Entry) -> bool {
    match (&b.region, &e.region) {
        (
            Region::Statistical { accept_max: ba, .. },
            Region::Statistical { accept_max: ea, .. },
        ) => {
            ba != ea
                || statistical_seeds(input.base_oc, &b.region)
                    != statistical_seeds(input.now_oc, &e.region)
        }
        (br, er) => br != er,
    }
}

fn check_diff(c: &mut Ctx<'_, '_>, b: &Entry, e: &Entry) -> Change {
    let prefix =
        e.history.len() >= b.history.len() && e.history[..b.history.len()] == b.history[..];
    if e.history.len() < b.history.len() {
        c.push(
            "cgr-05/history-removed",
            format!(
                "{} history row(s) at the base, {} now: rows are never removed",
                b.history.len(),
                e.history.len()
            ),
        );
    } else if !prefix {
        let i = b
            .history
            .iter()
            .zip(&e.history)
            .position(|(x, y)| x != y)
            .unwrap_or(0);
        c.push(
            "cgr-05/history-edited",
            format!("history[{i}] differs from the base: rows are appended, never edited"),
        );
    }
    let appended: &[HistoryRow] = if prefix {
        &e.history[b.history.len()..]
    } else {
        &[]
    };
    for (j, row) in appended.iter().enumerate() {
        history_row_ok(c, b.history.len() + j, row);
    }
    if b.region.semantics() != e.region.semantics() {
        c.push(
            "cgr-05/semantics-changed",
            format!(
                "semantics changed from `{}` to `{}`: not a requalification CGR-05 can admit (fail-closed)",
                b.region.semantics(),
                e.region.semantics()
            ),
        );
        return Change::Changed;
    }
    // The registered characteristics are frozen whether or not the region moves: weakening them in place first and
    // changing the region in a later commit would otherwise requalify the region against the weakened ones (PD-451
    // in two steps).
    if let (Region::Statistical { oc_record: bo, .. }, Region::Statistical { oc_record: eo, .. }) =
        (&b.region, &e.region)
    {
        characteristics_frozen(c, bo, eo);
    }
    if !region_changed(c.input, b, e) {
        return Change::Unchanged;
    }
    if appended.is_empty() {
        c.push(
            "cgr-05/no-history-row",
            "the acceptance region changed with no appended history row naming a bead and the evidence (PD-56)".to_owned(),
        );
    }
    for (field, old, new) in [
        ("sealed_design", &b.sealed_design, &e.sealed_design),
        ("monitor_segment", &b.monitor_segment, &e.monitor_segment),
    ] {
        if let Some(o) = old
            && new.as_ref().is_none_or(|n| n == o)
        {
            c.push(
                "cgr-05/sealed-in-place",
                format!(
                    "the region scored by {field} `{o}` was requalified in place; a new region applies only to a new sealed design or a fresh monitor segment"
                ),
            );
        }
    }
    match (&b.region, &e.region) {
        (Region::Exact { .. }, Region::Exact { .. }) => c.push(
            "cgr-05/exact-changed",
            "an exact entry never changes".to_owned(),
        ),
        (
            Region::Numerical {
                bound: bb,
                error_enclosure: be,
                ..
            },
            Region::Numerical {
                bound: eb,
                error_enclosure: ee,
                honest_residual: eh,
                ..
            },
        ) => {
            if ee < be {
                c.push(
                    "cgr-05/enclosure-lowered",
                    format!(
                        "error_enclosure lowered from {be} to {ee}; a lower enclosure licenses tighter bounds and cannot be requalified here (fail-closed)"
                    ),
                );
            }
            if eb > bb && eh > bb {
                c.push(
                    "cgr-05/loosened-past-honest",
                    format!(
                        "the bound was loosened from {bb} to {eb} after the honest residual {eh} grew past it: that opens a bead, never a loosening"
                    ),
                );
            }
        }
        _ => {}
    }
    Change::Changed
}

/// A statistical entry's registered characteristics (null rate, honest false-rejection bound, alternative rate and
/// minimum detection) never change, with or without a region change. A removed power analysis is already
/// `cgr-05/no-power-analysis` on the candidate record, so only a pair of power analyses is compared here.
fn characteristics_frozen(c: &mut Ctx<'_, '_>, base_path: &str, now_path: &str) {
    let base_rec = c
        .input
        .base_oc
        .get(base_path)
        .and_then(|t| OcRecord::parse(t).ok());
    let now_rec = c
        .input
        .now_oc
        .get(now_path)
        .and_then(|t| OcRecord::parse(t).ok());
    let (Some(br), Some(nr)) = (base_rec, now_rec) else {
        return;
    };
    let mut changed = Vec::new();
    if br.null_rate != nr.null_rate {
        changed.push("null_rate");
    }
    if br.max_false_rejection != nr.max_false_rejection {
        changed.push("max_false_rejection");
    }
    if let (Some((ba, bm, _)), Some((na, nm, _))) = (&br.power, &nr.power) {
        if ba != na {
            changed.push("alternative_rate");
        }
        if bm != nm {
            changed.push("min_detection");
        }
    }
    if !changed.is_empty() {
        c.push(
            "cgr-05/oc-characteristics-changed",
            format!(
                "the registered characteristics ({}) changed; a region is requalified against the declared characteristics, never new ones",
                changed.join(", ")
            ),
        );
    }
}

/// Run CGR-05.
#[must_use]
pub fn check_tolerances(input: &TolInput<'_>) -> TolVerdict {
    let mut file_findings = Vec::new();
    for t in &input.now.foreign {
        file_findings.push(Finding {
            rule: "cgr-05/taskspec-entry",
            subject: t.clone(),
            detail: format!(
                "top-level table `{t}` is not a gate entry; a task's requirement thresholds are TaskSpec atoms (PD-454)"
            ),
        });
    }
    let mut reports = Vec::new();
    for (key, e) in &input.now.entries {
        let mut c = Ctx {
            input,
            out: Vec::new(),
            subject: key.to_string(),
        };
        let recomputed = check_static(&mut c, key, e);
        let base_entry = input.base.map(|b| b.entries.get(key));
        let change = match base_entry {
            None => Change::Unknown,
            Some(None) => {
                for (i, row) in e.history.iter().enumerate() {
                    history_row_ok(&mut c, i, row);
                }
                Change::New
            }
            Some(Some(b)) => check_diff(&mut c, b, e),
        };
        reports.push(EntryReport {
            key: key.clone(),
            change,
            old_region: base_entry.flatten().map(|b| b.region.canonical()),
            new_region: Some(e.region.canonical()),
            recomputed,
            findings: c.out,
        });
    }
    if let Some(base) = input.base {
        for (key, b) in &base.entries {
            if !input.now.entries.contains_key(key) {
                reports.push(EntryReport {
                    key: key.clone(),
                    change: Change::Removed,
                    old_region: Some(b.region.canonical()),
                    new_region: None,
                    recomputed: None,
                    findings: vec![Finding {
                        rule: "cgr-05/entry-removed",
                        subject: key.to_string(),
                        detail: "a tolerance entry was removed; entries are corrected, never deleted (CGR-07)".to_owned(),
                    }],
                });
            }
        }
    }
    TolVerdict {
        reports,
        file_findings,
        base_checked: input.base.is_some(),
    }
}
