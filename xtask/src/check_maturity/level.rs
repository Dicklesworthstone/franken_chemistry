//! The capability-maturity registry, its schema document and the level lint (BD-024.01, BD-024.02; plan §6.6, §37.5,
//! §47.5; DR-X2-10).
//!
//! FrankenSim's five levels are used verbatim, as written in the pinned FrankenSim source
//! (`docs/MATURITY_LEVELS.md` at the workspace's fs-* rev, lines 33, 44, 55, 64, 77: "### L1 — Experimental
//! component" … "### L5 — Supported product"). A level labels a capability, never a claim, and is never evidence for
//! one; "L3-RANK" and "L4-COUPON" are not levels (rank skill is a claim attribute, DR-X2-10).
//!
//! The registry (`registries/capability-maturity.json`):
//! `{"schema": "fchem.capability-maturity/1", "note"?: string, "levels": {L1..L5 → verbatim name},
//! "capabilities": [{"id", "level", "level_name"?, "evidence": [ref, …], "owner_crate"}]}`. The reader is strict
//! (a repeated key refuses), unknown keys refuse, ids are unique, and each `evidence` list names at least one receipt
//! or gate ref (recorded, not resolved: receipts need the ledger). The JSON Schema document beside it
//! (`capability-maturity.schema.json`) states the same layout and is checked against these constants.

use std::collections::{BTreeMap, BTreeSet};

use super::{Finding, Rule};
use crate::json::{JsonValue, parse_json_strict};

/// FrankenSim's levels and their verbatim names.
pub const LEVELS: [(&str, &str); 5] = [
    ("L1", "Experimental component"),
    ("L2", "Numerically verified"),
    ("L3", "Integrated workflow"),
    ("L4", "Experimentally validated"),
    ("L5", "Supported product"),
];

/// Where the names were read.
pub const LEVEL_SOURCE: &str = "FrankenSim docs/MATURITY_LEVELS.md at rev dca8bbb841e4f1303660983800cd6b8f6343fa16 \
(the workspace's pinned fs-* rev), lines 33, 44, 55, 64, 77";

/// The two B5 strings the plan refuses explicitly (DR-X2-10).
pub const RANK_STRINGS: [&str; 2] = ["L3-RANK", "L4-COUPON"];

/// The registry, relative to the root (§44.1 tree).
pub const REGISTRY_PATH: &str = "registries/capability-maturity.json";
/// The schema document beside it.
pub const SCHEMA_DOC_PATH: &str = "registries/capability-maturity.schema.json";
/// The registry's schema id (also the schema document's `$id`).
pub const SCHEMA_ID: &str = "fchem.capability-maturity/1";
/// Required entry fields.
pub const REQUIRED_FIELDS: [&str; 4] = ["id", "level", "evidence", "owner_crate"];
/// Optional entry fields.
pub const OPTIONAL_FIELDS: [&str; 1] = ["level_name"];

/// Why a string is not a level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelError {
    /// "L3-RANK" or "L4-COUPON" (DR-X2-10).
    Rank,
    /// Anything else outside L1–L5 ("L6", "l3", " L3").
    NotALevel,
}

/// Parse a level: exactly `L1`…`L5`, case and whitespace included. Returns its verbatim name.
///
/// # Errors
/// [`LevelError::Rank`] for the two DR-X2-10 strings, [`LevelError::NotALevel`] otherwise.
pub fn parse_level(s: &str) -> Result<&'static str, LevelError> {
    if let Some((_, name)) = LEVELS.iter().find(|(l, _)| *l == s) {
        return Ok(name);
    }
    if RANK_STRINGS.contains(&s) {
        Err(LevelError::Rank)
    } else {
        Err(LevelError::NotALevel)
    }
}

/// Check the root README's public maturity vocabulary (BD-074.05).
pub(super) fn check_readme(file: &str, text: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (index, line) in text.lines().enumerate() {
        for word in RANK_STRINGS {
            if line.contains(word)
                && let Some(mut finding) = level_finding(file, "README", word)
            {
                finding.line = index + 1;
                findings.push(finding);
            }
        }
    }
    findings
}

fn level_finding(file: &str, subject: &str, s: &str) -> Option<Finding> {
    match parse_level(s) {
        Ok(_) => None,
        Err(LevelError::Rank) => Some(Finding {
            rule: Rule::RankLevel,
            file: file.to_owned(),
            line: 0,
            subject: subject.to_owned(),
            detail: format!(
                "level `{s}` is not a maturity level: rank skill is a claim attribute (DR-X2-10; §37.5), and \
                 FrankenSim's levels are L1–L5 verbatim (§6.6)"
            ),
        }),
        Err(LevelError::NotALevel) => Some(Finding {
            rule: Rule::Level,
            file: file.to_owned(),
            line: 0,
            subject: subject.to_owned(),
            detail: format!(
                "level `{s}` is outside L1–L5 (FrankenSim's levels, verbatim and case-sensitive; §6.6)"
            ),
        }),
    }
}

fn schema(file: &str, subject: &str, detail: String) -> Finding {
    Finding {
        rule: Rule::Schema,
        file: file.to_owned(),
        line: 0,
        subject: subject.to_owned(),
        detail,
    }
}

/// Check the registry text. Returns the findings (sorted) and the number of capability entries read.
#[must_use]
pub fn check_registry(file: &str, text: &str) -> (Vec<Finding>, usize) {
    let root = match parse_json_strict(text) {
        Ok(v) => v,
        Err(e) => {
            return (
                vec![Finding {
                    rule: Rule::Malformed,
                    file: file.to_owned(),
                    line: e.line,
                    subject: "registry".to_owned(),
                    detail: format!(
                        "malformed JSON at line {} column {}: {}; the check never passes an unreadable registry",
                        e.line, e.col, e.message
                    ),
                }],
                0,
            );
        }
    };
    let mut out = Vec::new();
    let Some(o) = root.as_object() else {
        out.push(schema(
            file,
            "registry",
            "the root is not an object".to_owned(),
        ));
        return (out, 0);
    };
    for k in o.keys() {
        if !matches!(k.as_str(), "schema" | "note" | "levels" | "capabilities") {
            out.push(schema(
                file,
                "registry",
                format!("unknown top-level key `{k}`"),
            ));
        }
    }
    match o.get("schema").and_then(JsonValue::as_str) {
        Some(SCHEMA_ID) => {}
        other => out.push(schema(
            file,
            "registry",
            format!("`schema` is {other:?}, not `{SCHEMA_ID}`"),
        )),
    }
    if o.get("note").is_some_and(|n| n.as_str().is_none()) {
        out.push(schema(
            file,
            "registry",
            "`note` is not a string".to_owned(),
        ));
    }
    match o.get("levels").and_then(JsonValue::as_object) {
        None => out.push(schema(
            file,
            "levels",
            "`levels` is missing or not an object (FrankenSim's L1–L5 with their verbatim names)"
                .to_owned(),
        )),
        Some(levels) => {
            for (k, v) in levels {
                let subject = format!("levels.{k}");
                if let Some(f) = level_finding(file, &subject, k) {
                    out.push(f);
                    continue;
                }
                let want = parse_level(k).unwrap_or_default();
                if v.as_str() != Some(want) {
                    out.push(Finding {
                        rule: Rule::LevelName,
                        file: file.to_owned(),
                        line: 0,
                        subject,
                        detail: format!(
                            "name {v:?} is not FrankenSim's verbatim \"{want}\" ({LEVEL_SOURCE})"
                        ),
                    });
                }
            }
            for (l, name) in LEVELS {
                if !levels.contains_key(l) {
                    out.push(Finding {
                        rule: Rule::LevelName,
                        file: file.to_owned(),
                        line: 0,
                        subject: format!("levels.{l}"),
                        detail: format!(
                            "missing: the table holds all five levels verbatim ({l} \"{name}\")"
                        ),
                    });
                }
            }
        }
    }
    let mut entries = 0;
    match o.get("capabilities").and_then(JsonValue::as_array) {
        None => out.push(schema(
            file,
            "capabilities",
            "`capabilities` is missing or not an array".to_owned(),
        )),
        Some(caps) => {
            let mut ids: BTreeMap<String, usize> = BTreeMap::new();
            for (i, c) in caps.iter().enumerate() {
                entries += 1;
                let Some(e) = c.as_object() else {
                    out.push(schema(
                        file,
                        &format!("capabilities[{i}]"),
                        "not an object".to_owned(),
                    ));
                    continue;
                };
                let id = e
                    .get("id")
                    .and_then(JsonValue::as_str)
                    .filter(|s| !s.trim().is_empty());
                let subject = id.map_or_else(
                    || format!("capabilities[{i}]"),
                    |id| format!("capability `{id}`"),
                );
                if let Some(id) = id
                    && let Some(prev) = ids.insert(id.to_owned(), i)
                {
                    out.push(schema(
                        file,
                        &subject,
                        format!("duplicate id (entries {prev} and {i}): one entry per capability"),
                    ));
                }
                for k in e.keys() {
                    if !REQUIRED_FIELDS.contains(&k.as_str())
                        && !OPTIONAL_FIELDS.contains(&k.as_str())
                    {
                        out.push(schema(file, &subject, format!("unknown field `{k}`")));
                    }
                }
                for k in REQUIRED_FIELDS {
                    if !e.contains_key(k) {
                        out.push(schema(file, &subject, format!("missing field `{k}`")));
                    }
                }
                if e.contains_key("id") && id.is_none() {
                    out.push(schema(
                        file,
                        &subject,
                        "`id` is not a non-empty string".to_owned(),
                    ));
                }
                let level = e.get("level");
                let parsed = match level {
                    None => None,
                    Some(JsonValue::String(s)) => {
                        if let Some(f) = level_finding(file, &subject, s) {
                            out.push(f);
                            None
                        } else {
                            parse_level(s).ok()
                        }
                    }
                    Some(other) => {
                        out.push(schema(
                            file,
                            &subject,
                            format!("`level` is {other:?}, not a string"),
                        ));
                        None
                    }
                };
                if let Some(n) = e.get("level_name") {
                    match (n.as_str(), parsed) {
                        (None, _) => out.push(schema(file, &subject, "`level_name` is not a string".to_owned())),
                        (Some(got), Some(want)) if got != want => out.push(Finding {
                            rule: Rule::LevelName,
                            file: file.to_owned(),
                            line: 0,
                            subject: subject.clone(),
                            detail: format!(
                                "level_name \"{got}\" is not FrankenSim's verbatim \"{want}\" for its level ({LEVEL_SOURCE})"
                            ),
                        }),
                        _ => {}
                    }
                }
                match e.get("evidence") {
                    None => {}
                    Some(JsonValue::Array(a))
                        if !a.is_empty()
                            && a.iter()
                                .all(|r| r.as_str().is_some_and(|s| !s.trim().is_empty())) => {}
                    Some(_) => out.push(schema(
                        file,
                        &subject,
                        "`evidence` must list at least one non-empty receipt or gate ref"
                            .to_owned(),
                    )),
                }
                if e.contains_key("owner_crate")
                    && !e
                        .get("owner_crate")
                        .and_then(JsonValue::as_str)
                        .is_some_and(|s| !s.trim().is_empty())
                {
                    out.push(schema(
                        file,
                        &subject,
                        "`owner_crate` is not a non-empty string".to_owned(),
                    ));
                }
            }
        }
    }
    out.sort();
    (out, entries)
}

fn doc_finding(file: &str, subject: &str, detail: String) -> Finding {
    Finding {
        rule: Rule::SchemaDoc,
        file: file.to_owned(),
        line: 0,
        subject: subject.to_owned(),
        detail,
    }
}

fn at<'a>(v: &'a JsonValue, path: &[&str]) -> Option<&'a JsonValue> {
    path.iter()
        .try_fold(v, |cur, k| cur.as_object().and_then(|o| o.get(*k)))
}

fn strings(v: Option<&JsonValue>) -> Option<Vec<String>> {
    v?.as_array()?
        .iter()
        .map(|s| s.as_str().map(str::to_owned))
        .collect()
}

/// Check the schema document against the validator's constants: the `$id`, the registry layout, the level enum,
/// FrankenSim's five names verbatim (in the levels table and in one `if`/`then` per level), and the entry fields.
#[must_use]
pub fn check_schema_doc(file: &str, text: &str) -> Vec<Finding> {
    let root = match parse_json_strict(text) {
        Ok(v) => v,
        Err(e) => {
            return vec![doc_finding(
                file,
                "schema document",
                format!("malformed JSON: {e}"),
            )];
        }
    };
    let mut out = Vec::new();
    let want_levels: Vec<String> = LEVELS.iter().map(|(l, _)| (*l).to_owned()).collect();
    if at(&root, &["$schema"])
        .and_then(JsonValue::as_str)
        .is_none()
    {
        out.push(doc_finding(file, "$schema", "missing".to_owned()));
    }
    for path in [&["$id"][..], &["properties", "schema", "const"][..]] {
        if at(&root, path).and_then(JsonValue::as_str) != Some(SCHEMA_ID) {
            out.push(doc_finding(
                file,
                &path.join("."),
                format!("is not `{SCHEMA_ID}`"),
            ));
        }
    }
    if at(&root, &["additionalProperties"]) != Some(&JsonValue::Bool(false)) {
        out.push(doc_finding(
            file,
            "additionalProperties",
            "the root must refuse unknown keys".to_owned(),
        ));
    }
    let req: Option<BTreeSet<String>> =
        strings(at(&root, &["required"])).map(|v| v.into_iter().collect());
    let want_req: BTreeSet<String> = ["schema", "levels", "capabilities"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    if req.as_ref() != Some(&want_req) {
        out.push(doc_finding(
            file,
            "required",
            format!("is {req:?}, not {want_req:?}"),
        ));
    }
    match at(&root, &["$defs", "level", "enum"]).and_then(|v| strings(Some(v))) {
        Some(v) if v == want_levels => {}
        other => out.push(doc_finding(
            file,
            "$defs.level.enum",
            format!(
                "is {other:?}, not exactly {want_levels:?} (DR-X2-10: no L3-RANK, no L4-COUPON)"
            ),
        )),
    }
    let table = ["properties", "levels"];
    match strings(at(&root, &["properties", "levels", "required"])) {
        Some(v) if v == want_levels => {}
        other => out.push(doc_finding(
            file,
            "properties.levels.required",
            format!("is {other:?}, not {want_levels:?}"),
        )),
    }
    if at(&root, &[table[0], table[1], "additionalProperties"]) != Some(&JsonValue::Bool(false)) {
        out.push(doc_finding(
            file,
            "properties.levels.additionalProperties",
            "the levels table must refuse any other key".to_owned(),
        ));
    }
    for (l, name) in LEVELS {
        if at(&root, &["properties", "levels", "properties", l, "const"])
            .and_then(JsonValue::as_str)
            != Some(name)
        {
            out.push(doc_finding(
                file,
                &format!("properties.levels.properties.{l}.const"),
                format!("is not FrankenSim's verbatim \"{name}\" ({LEVEL_SOURCE})"),
            ));
        }
    }
    let cap = ["$defs", "capability"];
    let creq: Option<BTreeSet<String>> =
        strings(at(&root, &[cap[0], cap[1], "required"])).map(|v| v.into_iter().collect());
    let want_creq: BTreeSet<String> = REQUIRED_FIELDS.iter().map(|s| (*s).to_owned()).collect();
    if creq.as_ref() != Some(&want_creq) {
        out.push(doc_finding(
            file,
            "$defs.capability.required",
            format!("is {creq:?}, not {want_creq:?}"),
        ));
    }
    let cprops: Option<BTreeSet<String>> = at(&root, &[cap[0], cap[1], "properties"])
        .and_then(JsonValue::as_object)
        .map(|o| o.keys().cloned().collect());
    let want_cprops: BTreeSet<String> = REQUIRED_FIELDS
        .iter()
        .chain(OPTIONAL_FIELDS.iter())
        .map(|s| (*s).to_owned())
        .collect();
    if cprops.as_ref() != Some(&want_cprops) {
        out.push(doc_finding(
            file,
            "$defs.capability.properties",
            format!("names {cprops:?}, not {want_cprops:?}"),
        ));
    }
    if at(&root, &[cap[0], cap[1], "additionalProperties"]) != Some(&JsonValue::Bool(false)) {
        out.push(doc_finding(
            file,
            "$defs.capability.additionalProperties",
            "an entry must refuse unknown fields".to_owned(),
        ));
    }
    let mut pairs: BTreeMap<String, String> = BTreeMap::new();
    for rule in at(&root, &[cap[0], cap[1], "allOf"])
        .and_then(JsonValue::as_array)
        .unwrap_or(&[])
    {
        let lvl = at(rule, &["if", "properties", "level", "const"]).and_then(JsonValue::as_str);
        let name =
            at(rule, &["then", "properties", "level_name", "const"]).and_then(JsonValue::as_str);
        if let (Some(l), Some(n)) = (lvl, name) {
            pairs.insert(l.to_owned(), n.to_owned());
        }
    }
    let want_pairs: BTreeMap<String, String> = LEVELS
        .iter()
        .map(|(l, n)| ((*l).to_owned(), (*n).to_owned()))
        .collect();
    if pairs != want_pairs {
        out.push(doc_finding(
            file,
            "$defs.capability.allOf",
            format!(
                "level → level_name pairs are {pairs:?}, not FrankenSim's verbatim {want_pairs:?} ({LEVEL_SOURCE})"
            ),
        ));
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_parser_accepts_exactly_l1_to_l5() {
        for (l, name) in LEVELS {
            assert_eq!(parse_level(l), Ok(name));
        }
        assert_eq!(parse_level("L3-RANK"), Err(LevelError::Rank));
        assert_eq!(parse_level("L4-COUPON"), Err(LevelError::Rank));
        for bad in [
            "L6",
            "l3",
            "L0",
            " L3",
            "L3 ",
            "",
            "Integrated workflow",
            "L3-rank",
        ] {
            assert_eq!(parse_level(bad), Err(LevelError::NotALevel), "{bad:?}");
        }
    }
}
