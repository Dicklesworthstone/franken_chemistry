//! `fchem explain`: the §29.6 refusal catalogue, compiled in from its rendered table.

use crate::envelope::{Outcome, Refused};
use crate::json::{self, Value};

const CATALOGUE: &str = include_str!("../../../plan/rendered/sec29_6_refusal_catalogue.md");
/// Most rows only repeat who owns the code. Those carry no advice.
const OWNER_ONLY: &str = "Refusal owned by ";
const SECTIONS_ONLY: &str = "Supply the measurement, authority, or contract required by ";

struct Row {
    code: &'static str,
    area: &'static str,
    aliases: &'static str,
    summary: &'static str,
    deciding: &'static str,
}

fn rows() -> impl Iterator<Item = Row> {
    CATALOGUE.lines().filter_map(|line| {
        let cells: Vec<&str> = line.strip_prefix('|')?.split('|').map(str::trim).collect();
        let [code, area, aliases, summary, deciding, ""] = cells[..] else {
            return None;
        };
        code.starts_with("FCHEM-").then_some(Row {
            code,
            area,
            aliases,
            summary,
            deciding,
        })
    })
}

fn find(code: &str) -> Option<Row> {
    rows().find(|row| row.code == code || row.aliases.split(',').any(|a| a.trim() == code))
}

/// Whether §29.6 lists `code`.
#[must_use]
pub fn is_catalogued(code: &str) -> bool {
    rows().any(|row| row.code == code)
}

/// The catalogue's deciding measurement, unless the row only points at plan sections.
#[must_use]
pub fn specific_measurement(code: &str) -> Option<String> {
    find(code)
        .filter(|row| !row.deciding.starts_with(SECTIONS_ONLY))
        .map(|row| row.deciding.to_owned())
}

/// What the catalogue says about `code`: its summary, then what would decide the question. `None` for a code that is not
/// listed, and empty for a row that names only the owner and the plan sections.
#[must_use]
pub fn meaning(code: &str) -> Option<String> {
    let row = find(code)?;
    let says = [(row.summary, OWNER_ONLY), (row.deciding, SECTIONS_ONLY)];
    let specific: Vec<&str> = says
        .iter()
        .filter(|(text, generic)| !text.is_empty() && !text.starts_with(generic))
        .map(|(text, _)| *text)
        .collect();
    Some(specific.join(". Decided by: "))
}

/// How many codes the catalogue lists.
#[must_use]
pub fn catalogue_size() -> usize {
    rows().count()
}

fn describe(row: &Row) -> String {
    let specific = !row.summary.starts_with(OWNER_ONLY);
    let aliases: Vec<&str> = row
        .aliases
        .split(',')
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .collect();
    let note = if specific {
        "null".to_owned()
    } else {
        json::string(
            "The catalogue records only the owner and the plan sections for this code. The refusal itself carries the reason and the fix.",
        )
    };
    format!(
        "\"code\":{},\"area\":{},\"aliases\":{},\"summary\":{},\"deciding_measurement\":{},\"note\":{note}",
        json::string(row.code),
        json::string(row.area),
        json::strings(&aliases),
        json::string(row.summary),
        json::string(row.deciding),
    )
}

/// Explain one code, or the refusal inside a saved envelope.
pub(crate) fn explain(args: &[String], _stdin: Option<&str>) -> Outcome {
    let [subject] = args else {
        return Err(Refused::usage(
            "explain takes one refusal code or one receipt file",
            "Run `fchem explain FCHEM-DUR-SERVICE-LIFE`, or name a file written by --out-receipt.",
        ));
    };
    if !subject.ends_with(".json") {
        let row = find(subject).ok_or_else(|| unknown(subject))?;
        return Ok(format!(
            "{{\"schema\":\"fchem.explain.v1\",{}}}",
            describe(&row)
        ));
    }
    let text = std::fs::read_to_string(subject).map_err(|e| {
        Refused::usage(
            format!("cannot read {subject}: {e}"),
            "Name a readable receipt file.",
        )
    })?;
    let not_a_receipt = |why: String| {
        Refused::usage(
            format!("{subject} is not an fchem envelope: {why}"),
            "Name a file written by --out-receipt.",
        )
    };
    let receipt = Value::parse(text.trim_end()).map_err(not_a_receipt)?;
    let field = |key: &str| receipt.get(key).and_then(Value::as_str);
    if field("schema") != Some("fchem.cli-envelope.v1") {
        return Err(not_a_receipt(
            "its schema is not fchem.cli-envelope.v1".into(),
        ));
    }
    let class =
        field("claim_class").ok_or_else(|| not_a_receipt("it has no claim_class".into()))?;
    let Some(refusal) = receipt.get("refusal").filter(|r| **r != Value::Null) else {
        return Ok(format!(
            "{{\"schema\":\"fchem.explain.v1\",\"claim_class\":{},\"refused\":false}}",
            json::string(class)
        ));
    };
    let part = |key: &str| refusal.get(key).and_then(Value::as_str);
    let code = part("code").ok_or_else(|| not_a_receipt("its refusal has no code".into()))?;
    let catalogue = find(code).map_or_else(
        || "null".to_owned(),
        |row| format!("{{{}}}", describe(&row)),
    );
    Ok(format!(
        "{{\"schema\":\"fchem.explain.v1\",\"claim_class\":{},\"refused\":true,\"code\":{},\"what\":{},\"fix\":{},\"catalogue\":{catalogue}}}",
        json::string(class),
        json::string(code),
        json::optional(part("what")),
        json::optional(part("fix")),
    ))
}

fn unknown(code: &str) -> Refused {
    let mut near: Vec<(usize, &str)> = rows()
        .filter(|_| code.starts_with("FCHEM-"))
        .map(|row| (crate::distance(row.code, code), row.code))
        .collect();
    near.sort_unstable();
    let near: Vec<&str> = near.into_iter().take(3).map(|(_, code)| code).collect();
    let fix = if near.is_empty() {
        "Codes look like FCHEM-DUR-SERVICE-LIFE. plan/rendered/sec29_6_refusal_catalogue.md lists them all."
            .to_owned()
    } else {
        format!("The closest codes are {}.", near.join(", "))
    };
    Refused::usage(
        format!(
            "{code:?} is not one of the {} catalogued refusal codes",
            catalogue_size()
        ),
        fix,
    )
}
