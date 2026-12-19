//! CGR-08, closure evidence (BD-060.04; plan §48.10 G-VV-CGR-08, §56.0 rule 1, §51.1 KILL-VV-05; FrankenSim
//! `check-closures`).
//!
//! Reads the tracked tracker export `.beads/issues.jsonl` (never the disposable SQLite DB) and the defect-disposition
//! registry `fchem-defect-dispositions.json` beside `fchem-claims.json` ([U] default of BD-060.04 step 3).
//!
//! - Every closed bead's close reason is its own and cites evidence (§56.0 rule 1): a reason naming no test, gate record
//!   (a `docs/delivery/` record, or a `DISP-<n>` that resolves in the disposition registry) or receipt hash (or ADR,
//!   which rule 1 also accepts) is generic, and a reason identical to another closed bead's is shared; both fail
//!   (PD-59). A cited `DISP-<n>` that does not resolve fails.
//! - A closed bug bead (issue type `bug`; every first-party crate counts as gated, fail-closed) cites a regression test
//!   or a disposition id that resolves in the registry.
//! - Each in-scope disposition records its eligible gate family, pre-fix revision, detection stage and a pre-fix replay
//!   receipt or a named exception, including a defect CI caught before any bead closed (no bead).
//! - Eligible-incident and attributed-catch counts per gate family are published to `registries/cgr08_counts.json` for
//!   KILL-VV-05; a stale or missing published file fails.
//!
//! A disposition is eligible when it is in scope, names a register gate family, a 40-hex pre-fix revision and a replay
//! receipt (§51.1: "falls in an already-required gate family and replays against its pre-fix revision"); it is an
//! attributed catch when it was detected at `ci-gate` by a gate of its own family before the fix.
//!
//! NOT checked: whether the cited test or receipt exists or supports the closure (a reviewer's call; BD-137's month-6
//! review adjudicates eligibility), KILL-VV-05's verdict itself (BD-137), and §56.0 rule 1's other two clauses (no
//! bead closes over an open blocker; no close reason cites a gate before its record exists in `docs/delivery/`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use super::Finding;
use crate::json::{JsonValue, format_json_string as jstr, parse_json};

/// The disposition registry, beside `fchem-claims.json`.
pub const DISPOSITIONS: &str = "fchem-defect-dispositions.json";
/// Its schema line.
pub const DISPOSITIONS_SCHEMA: &str = "franken-chemistry-defect-dispositions-v1";
/// The published counts.
pub const COUNTS: &str = "registries/cgr08_counts.json";
/// Their schema line.
pub const COUNTS_SCHEMA: &str = "franken-chemistry-cgr08-counts-v1";
/// Detection stages; `ci-gate` is a pre-fix catch by a gate.
pub const STAGES: [&str; 5] = ["ci-gate", "ci-other", "review", "manual", "field"];

/// What CGR-08 does not decide, with the bead that does.
pub const NOT_CHECKED: [(&str, &str); 4] = [
    (
        "whether a cited test, record or receipt exists and supports the closure",
        "reviewer",
    ),
    ("KILL-VV-05's month-6 verdict over the counts", "BD-137"),
    // §56.0 rule 1's other two clauses, which this check does not implement.
    (
        "that no bead closed over an open blocker (§56.0 rule 1)",
        "reviewer",
    ),
    (
        "that a cited gate's record existed in docs/delivery/ when the bead closed (§56.0 rule 1)",
        "reviewer",
    ),
];

/// One tracker row (the fields CGR-08 reads).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub id: String,
    pub issue_type: String,
    pub status: String,
    pub close_reason: Option<String>,
}

fn obj_str(o: &BTreeMap<String, JsonValue>, k: &str) -> Option<String> {
    o.get(k).and_then(JsonValue::as_str).map(str::to_owned)
}

/// Parse `.beads/issues.jsonl`.
pub fn parse_issues(jsonl: &str) -> Result<Vec<Issue>, String> {
    let mut out = Vec::new();
    for (i, line) in jsonl
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        let v = parse_json(line).map_err(|e| format!("line {}: {e}", i + 1))?;
        let o = v
            .as_object()
            .ok_or_else(|| format!("line {}: not an object", i + 1))?;
        let need =
            |k: &str| obj_str(o, k).ok_or_else(|| format!("line {}: no string `{k}`", i + 1));
        out.push(Issue {
            id: need("id")?,
            issue_type: need("issue_type")?,
            status: need("status")?,
            close_reason: obj_str(o, "close_reason"),
        });
    }
    Ok(out)
}

/// One defect disposition; missing record fields are findings, not parse errors.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Disposition {
    pub id: String,
    pub bead: Option<String>,
    pub in_scope: Option<String>,
    pub gate_family: Option<String>,
    pub pre_fix_rev: Option<String>,
    pub detection_stage: Option<String>,
    pub detected_by: Option<String>,
    pub replay_receipt: Option<String>,
    pub exception: Option<String>,
}

const DISPOSITION_FIELDS: [&str; 9] = [
    "id",
    "bead",
    "in_scope",
    "gate_family",
    "pre_fix_rev",
    "detection_stage",
    "detected_by",
    "replay_receipt",
    "exception",
];

/// Parse the disposition registry. Structure errors (schema, unknown fields, non-string values) are refused.
pub fn parse_dispositions(text: &str) -> Result<Vec<Disposition>, String> {
    let v = parse_json(text).map_err(|e| e.to_string())?;
    let o = v.as_object().ok_or("root must be an object")?;
    if obj_str(o, "schema").as_deref() != Some(DISPOSITIONS_SCHEMA) {
        return Err(format!("schema is not `{DISPOSITIONS_SCHEMA}`"));
    }
    if let Some(k) = o
        .keys()
        .find(|k| !matches!(k.as_str(), "schema" | "dispositions"))
    {
        return Err(format!("unknown top-level key `{k}`"));
    }
    let items = o
        .get("dispositions")
        .and_then(JsonValue::as_array)
        .ok_or("`dispositions` must be an array")?;
    let mut out = Vec::new();
    for (i, it) in items.iter().enumerate() {
        let d = it
            .as_object()
            .ok_or_else(|| format!("dispositions[{i}] is not an object"))?;
        if let Some(k) = d.keys().find(|k| !DISPOSITION_FIELDS.contains(&k.as_str())) {
            return Err(format!("dispositions[{i}]: unknown field `{k}`"));
        }
        let field = |k: &str| -> Result<Option<String>, String> {
            match d.get(k) {
                None | Some(JsonValue::Null) => Ok(None),
                Some(JsonValue::String(s)) => Ok(Some(s.clone())),
                Some(_) => Err(format!("dispositions[{i}].{k} must be a string or null")),
            }
        };
        out.push(Disposition {
            id: field("id")?.ok_or_else(|| format!("dispositions[{i}] has no `id`"))?,
            bead: field("bead")?,
            in_scope: field("in_scope")?,
            gate_family: field("gate_family")?,
            pre_fix_rev: field("pre_fix_rev")?,
            detection_stage: field("detection_stage")?,
            detected_by: field("detected_by")?,
            replay_receipt: field("replay_receipt")?,
            exception: field("exception")?,
        });
    }
    Ok(out)
}

/// A gate id's family: the id without its last `-<n>` segment (`G-VV-CG0-05` → `G-VV-CG0`, `G-RUNG-13` → `G-RUNG`).
#[must_use]
pub fn family(gate: &str) -> &str {
    gate.rsplit_once('-').map_or(gate, |(f, _)| f)
}

fn is_hex(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn hex_prefix_len(s: &str) -> usize {
    s.bytes().take_while(u8::is_ascii_hexdigit).count()
}

fn is_b3(s: &str) -> bool {
    s.strip_prefix("b3:").is_some_and(|h| {
        h.len() == 64
            && h.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

fn tokens(reason: &str) -> Vec<&str> {
    reason
        .split(|c: char| {
            c.is_whitespace()
                || matches!(
                    c,
                    ',' | ';' | '(' | ')' | '[' | ']' | '{' | '}' | '\'' | '"' | '`'
                )
        })
        .map(|t| t.trim_end_matches(['.', ':']))
        .filter(|t| !t.is_empty())
        .collect()
}

// The site's tests are Bun files, `web/{src,browser}/**/<name>.test.ts`. Their titles are prose, so the file is the citation,
// as it is for a Rust `tests/<name>.rs`.
fn web_test(token: &str) -> bool {
    token
        .strip_prefix("web/src/")
        .or_else(|| token.strip_prefix("web/browser/"))
        .and_then(|p| p.strip_suffix(".test.ts"))
        .is_some_and(|p| {
            p.split('/').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            })
        })
}

// Delivery also ships Python reference controls, and the plan and evidence checkers have their own suite. Require a
// specific unittest method so a validator script, notebook or module path alone cannot qualify.
// As with Rust citations, checking what the method proves belongs to review.
fn python_unittest(token: &str) -> bool {
    fn identifier(name: &str) -> bool {
        name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    }
    let Some((path, name)) = token.split_once("::") else {
        return false;
    };
    let Some((class, method)) = name.split_once("::") else {
        return false;
    };
    let Some(relative) = path
        .strip_prefix("docs/delivery/")
        .or_else(|| path.strip_prefix("planning/tools/"))
    else {
        return false;
    };
    let mut parts = relative.rsplit('/');
    let file = parts.next().unwrap_or_default();
    file.strip_suffix(".py")
        .is_some_and(|stem| stem.starts_with("test_") && stem.len() > 5 && identifier(stem))
        && parts.all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        })
        && identifier(class)
        && method.starts_with("test_")
        && method.len() > 5
        && identifier(method)
}

/// The kinds of evidence a close reason names: `test`, `gate-record`, `adr`, `receipt-hash`.
#[must_use]
pub fn cited_evidence(reason: &str) -> BTreeSet<&'static str> {
    let toks = tokens(reason);
    let mut out = BTreeSet::new();
    for (i, t) in toks.iter().enumerate() {
        if (t.contains(".rs") && (t.contains("tests/") || t.contains(".rs::")))
            || python_unittest(t)
            || web_test(t)
        {
            out.insert("test");
        }
        // A record under `docs/delivery/`, not the bare directory ("see docs/delivery/" names no record).
        if t.split_once("docs/delivery/").is_some_and(|(_, rest)| {
            rest.trim_end_matches(['/', '.', ':'])
                .bytes()
                .any(|b| b.is_ascii_alphanumeric())
        }) {
            out.insert("gate-record");
        }
        if t.strip_prefix("ADR-")
            .is_some_and(|r| r.bytes().next().is_some_and(|b| b.is_ascii_digit()))
        {
            out.insert("adr");
        }
        let after_b3 = t.strip_prefix("b3:").map_or(0, hex_prefix_len);
        let named = i > 0
            && matches!(
                toks[i - 1].to_ascii_lowercase().as_str(),
                "blake3" | "b3" | "digest"
            )
            && hex_prefix_len(t) >= 8;
        if after_b3 >= 8 || (t.len() == 64 && is_hex(t)) || named {
            out.insert("receipt-hash");
        }
    }
    out
}

/// `DISP-<digits>` tokens in a reason.
#[must_use]
pub fn cited_dispositions(reason: &str) -> Vec<String> {
    tokens(reason)
        .into_iter()
        .filter(|t| {
            t.strip_prefix("DISP-")
                .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        })
        .map(str::to_owned)
        .collect()
}

fn normalized(reason: &str) -> String {
    reason.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Per-family counts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FamilyCount {
    pub eligible_incidents: u64,
    pub attributed_catches: u64,
}

/// One checked bead or disposition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    /// `bead` or `disposition`.
    pub kind: &'static str,
    pub id: String,
    pub findings: Vec<Finding>,
}

/// The verdict.
#[derive(Debug, Clone, Default)]
pub struct ClosureVerdict {
    pub checked: Vec<Checked>,
    pub counts: BTreeMap<String, FamilyCount>,
    pub dispositions_digest: Option<String>,
    pub file_findings: Vec<Finding>,
}

impl ClosureVerdict {
    /// Every finding.
    pub fn findings(&self) -> impl Iterator<Item = &Finding> {
        self.file_findings
            .iter()
            .chain(self.checked.iter().flat_map(|c| c.findings.iter()))
    }

    /// True when nothing failed.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings().next().is_none()
    }

    /// True when some finding carries `rule`.
    #[must_use]
    pub fn has_rule(&self, rule: &str) -> bool {
        self.findings().any(|f| f.rule == rule)
    }

    /// Findings about `id`.
    pub fn about<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a Finding> + 'a {
        self.findings().filter(move |f| f.subject == id)
    }

    /// The counts file, deterministic.
    #[must_use]
    pub fn counts_json(&self) -> String {
        let (e, a) = self.counts.values().fold((0, 0), |(e, a), c| {
            (e + c.eligible_incidents, a + c.attributed_catches)
        });
        let mut s = String::from("{\n");
        let _ = writeln!(s, "  \"schema\": {},", jstr(COUNTS_SCHEMA));
        let _ = writeln!(
            s,
            "  \"source\": {},",
            jstr(
                "G-VV-CGR-08 (§48.10) for KILL-VV-05 (§51.1); written by cargo xtask check-closures --write-counts"
            )
        );
        let _ = writeln!(
            s,
            "  \"dispositions\": {},",
            jstr(self.dispositions_digest.as_deref().unwrap_or("absent"))
        );
        let _ = writeln!(s, "  \"eligible_incidents_total\": {e},");
        let _ = writeln!(s, "  \"attributed_catches_total\": {a},");
        s.push_str("  \"families\": {\n");
        let rows: Vec<String> = self
            .counts
            .iter()
            .map(|(f, c)| {
                format!(
                    "    {}: {{ \"eligible_incidents\": {}, \"attributed_catches\": {} }}",
                    jstr(f),
                    c.eligible_incidents,
                    c.attributed_catches
                )
            })
            .collect();
        s.push_str(&rows.join(",\n"));
        s.push_str("\n  }\n}\n");
        s
    }
}

/// What CGR-08 reads.
pub struct ClosureInput<'a> {
    pub issues: &'a [Issue],
    /// The disposition registry, `None` when the file does not exist.
    pub dispositions: Option<&'a [Disposition]>,
    /// Its digest (`b3:…`), when it exists.
    pub dispositions_digest: Option<&'a str>,
    /// The closed gate register.
    pub gates: &'a BTreeSet<String>,
    /// The published counts file's text, `None` when it does not exist.
    pub published_counts: Option<&'a str>,
}

fn f(rule: &'static str, subject: &str, detail: impl Into<String>) -> Finding {
    Finding {
        rule,
        subject: subject.to_owned(),
        detail: detail.into(),
    }
}

fn check_disposition(
    d: &Disposition,
    gates: &BTreeSet<String>,
    families: &BTreeSet<&str>,
    issue_ids: &BTreeSet<&str>,
) -> (Vec<Finding>, Option<(String, bool)>) {
    let id = d.id.as_str();
    let mut out = Vec::new();
    if !d
        .id
        .strip_prefix("DISP-")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    {
        out.push(f(
            "cgr-08/disposition-malformed",
            id,
            "id must be DISP-<digits>",
        ));
    }
    if let Some(b) = &d.bead
        && !issue_ids.contains(b.as_str())
    {
        out.push(f(
            "cgr-08/disposition-bead-unknown",
            id,
            format!("bead `{b}` is not in the tracker"),
        ));
    }
    match d.in_scope.as_deref() {
        Some("no") => return (out, None),
        Some("yes") => {}
        other => {
            out.push(f(
                "cgr-08/disposition-malformed",
                id,
                format!("in_scope must be \"yes\" or \"no\", not {other:?}"),
            ));
            return (out, None);
        }
    }
    let fam = match d.gate_family.as_deref() {
        None => {
            out.push(f(
                "cgr-08/disposition-no-family",
                id,
                "an in-scope disposition names its eligible gate family",
            ));
            None
        }
        Some(x) if families.contains(x) => Some(x.to_owned()),
        Some(x) => {
            out.push(f(
                "cgr-08/disposition-no-family",
                id,
                format!("gate family `{x}` is not a family of the gate register"),
            ));
            None
        }
    };
    let rev_ok = d.pre_fix_rev.as_deref().is_some_and(|r| {
        r.len() == 40
            && r.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    });
    if !rev_ok {
        out.push(f(
            "cgr-08/disposition-no-pre-fix-rev",
            id,
            format!(
                "pre_fix_rev must be a 40-hex revision, got {:?}",
                d.pre_fix_rev
            ),
        ));
    }
    let stage = d.detection_stage.as_deref();
    if !stage.is_some_and(|s| STAGES.contains(&s)) {
        out.push(f(
            "cgr-08/disposition-no-stage",
            id,
            format!("detection_stage must be one of {STAGES:?}, got {stage:?}"),
        ));
    }
    let mut attributed = false;
    if stage == Some("ci-gate") && d.gate_family.is_some() {
        match d.detected_by.as_deref() {
            Some(g) if gates.contains(g) && d.gate_family.as_deref() == Some(family(g)) => {
                attributed = true;
            }
            other => out.push(f(
                "cgr-08/catch-misattributed",
                id,
                format!(
                    "a ci-gate catch names a register gate of its own family in detected_by, got {other:?}"
                ),
            )),
        }
    }
    let receipt_ok = d.replay_receipt.as_deref().is_some_and(is_b3);
    match (&d.replay_receipt, &d.exception) {
        (None, None) => out.push(f(
            "cgr-08/disposition-no-replay-receipt",
            id,
            "an in-scope disposition carries a pre-fix replay receipt or a named exception",
        )),
        (Some(_), Some(_)) => out.push(f(
            "cgr-08/disposition-malformed",
            id,
            "a replay receipt and an exception are exclusive",
        )),
        (Some(r), None) if !receipt_ok => out.push(f(
            "cgr-08/disposition-no-replay-receipt",
            id,
            format!("replay_receipt `{r}` is not b3:<64 lowercase hex>"),
        )),
        _ => {}
    }
    let eligible = fam.is_some() && rev_ok && receipt_ok;
    (out, fam.filter(|_| eligible).map(|f| (f, attributed)))
}

/// Run CGR-08.
#[must_use]
pub fn check_closures(input: &ClosureInput<'_>) -> ClosureVerdict {
    let mut v = ClosureVerdict {
        dispositions_digest: input.dispositions_digest.map(str::to_owned),
        ..ClosureVerdict::default()
    };
    let families: BTreeSet<&str> = input.gates.iter().map(|g| family(g)).collect();
    for fam in &families {
        v.counts.insert((*fam).to_owned(), FamilyCount::default());
    }
    let issue_ids: BTreeSet<&str> = input.issues.iter().map(|i| i.id.as_str()).collect();
    let disp_ids: BTreeSet<&str> = input
        .dispositions
        .unwrap_or_default()
        .iter()
        .map(|d| d.id.as_str())
        .collect();
    let closed: Vec<&Issue> = input
        .issues
        .iter()
        .filter(|i| i.status == "closed")
        .collect();
    let mut by_reason: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for i in &closed {
        if let Some(r) = i
            .close_reason
            .as_deref()
            .map(normalized)
            .filter(|r| !r.is_empty())
        {
            by_reason.entry(r).or_default().push(i.id.as_str());
        }
    }
    for i in closed {
        let mut out = Vec::new();
        let reason = i.close_reason.as_deref().unwrap_or("").trim();
        let ev = cited_evidence(reason);
        let cites = cited_dispositions(reason);
        let unresolved: Vec<&String> = cites
            .iter()
            .filter(|c| !disp_ids.contains(c.as_str()))
            .collect();
        let resolved = cites.len() > unresolved.len();
        if reason.is_empty() || (ev.is_empty() && !resolved) {
            out.push(f(
                "cgr-08/generic-reason",
                &i.id,
                "the close reason names no test, gate record, ADR, receipt hash or resolving disposition (§56.0 rule 1; PD-59)",
            ));
        }
        for c in &unresolved {
            out.push(f(
                "cgr-08/disposition-unresolved",
                &i.id,
                format!("cited disposition {c} is not in {DISPOSITIONS}"),
            ));
        }
        if let Some(others) = by_reason.get(&normalized(reason))
            && others.len() > 1
        {
            let rest: Vec<&str> = others.iter().copied().filter(|o| *o != i.id).collect();
            out.push(f(
                "cgr-08/shared-reason",
                &i.id,
                format!(
                    "the close reason is shared with {} (§56.0 rule 1; PD-59)",
                    rest.join(", ")
                ),
            ));
        }
        if i.issue_type == "bug" && !ev.contains("test") && !resolved {
            out.push(f(
                "cgr-08/bug-no-citation",
                &i.id,
                "a closed bug bead in a gated crate cites a regression test or a disposition",
            ));
        }
        v.checked.push(Checked {
            kind: "bead",
            id: i.id.clone(),
            findings: out,
        });
    }
    let mut seen = BTreeSet::new();
    for d in input.dispositions.unwrap_or_default() {
        let (mut out, counted) = check_disposition(d, input.gates, &families, &issue_ids);
        if !seen.insert(d.id.as_str()) {
            out.push(f(
                "cgr-08/disposition-malformed",
                &d.id,
                "duplicate disposition id",
            ));
        }
        if let Some((fam, attributed)) = counted
            && let Some(c) = v.counts.get_mut(&fam)
        {
            c.eligible_incidents += 1;
            c.attributed_catches += u64::from(attributed);
        }
        v.checked.push(Checked {
            kind: "disposition",
            id: d.id.clone(),
            findings: out,
        });
    }
    let rendered = v.counts_json();
    match input.published_counts {
        None => v.file_findings.push(f(
            "cgr-08/counts-unpublished",
            COUNTS,
            "the per-family counts KILL-VV-05 reads are not published (run with --write-counts)",
        )),
        Some(p) if p != rendered => v.file_findings.push(f(
            "cgr-08/counts-stale",
            COUNTS,
            "the published counts differ from the recomputation (run with --write-counts)",
        )),
        Some(_) => {}
    }
    v
}
