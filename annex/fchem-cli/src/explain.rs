//! `fchem explain`: the §29.6 refusal catalogue, compiled in from its rendered table.

use crate::envelope::{Outcome, Refused};
use crate::json::{self, Value};
use crate::sources::Sources;

const CATALOGUE: &str = include_str!("../../../plan/rendered/sec29_6_refusal_catalogue.md");
/// The codes this program gives that §29.6 does not list yet. The contract's table says when each is given.
const CONTRACT: &str = include_str!("../CONTRACT.md");
const PROPOSED: &str = "## Codes that are not in the catalogue yet";
const PROPOSED_NOTE: &str = "Proposed: the §29.6 catalogue of the plan does not list this code yet. annex/fchem-cli/CONTRACT.md says when fchem gives it, and the refusal carries the reason and the fix.";
/// Most rows only repeat who owns the code. Those carry no advice.
const OWNER_ONLY: &str = "Refusal owned by ";
const SECTIONS_ONLY: &str = "Supply the measurement, authority, or contract required by ";

struct Row {
    code: &'static str,
    area: &'static str,
    aliases: &'static str,
    summary: &'static str,
    deciding: &'static str,
    proposed: bool,
}

/// The rows of the contract's table of proposed codes: the code, and when it is given as its summary.
fn proposed() -> impl Iterator<Item = Row> {
    let table = CONTRACT.split_once(PROPOSED).map_or("", |(_, rest)| rest);
    let table = table.split_once("\n## ").map_or(table, |(table, _)| table);
    table.lines().filter_map(|line| {
        let cells: Vec<&str> = line.strip_prefix('|')?.split('|').map(str::trim).collect();
        let [code, when, ""] = cells[..] else {
            return None;
        };
        let code = code.strip_prefix('`')?.strip_suffix('`')?;
        code.starts_with("FCHEM-").then(|| Row {
            code,
            area: code.split('-').nth(1).unwrap_or(""),
            aliases: "",
            summary: when,
            deciding: "",
            proposed: true,
        })
    })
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
            proposed: false,
        })
    })
}

/// An empty word is no code. Most rows have no alias, so it would match the first of them.
fn find(code: &str) -> Option<Row> {
    let named = |row: &Row| row.code == code || row.aliases.split(',').any(|a| a.trim() == code);
    rows().find(|row| !code.is_empty() && named(row))
}

/// A catalogued code, or else one of the proposed codes of the contract.
fn known(code: &str) -> Option<Row> {
    find(code).or_else(|| proposed().find(|row| row.code == code))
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
    let note = if row.proposed {
        json::string(PROPOSED_NOTE)
    } else if specific {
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

fn not_a_receipt(file: &str, why: &str) -> Refused {
    Refused::usage(
        format!("{file} is not an fchem envelope: {why}"),
        "Name a file written by --out-receipt.",
    )
}

/// The envelope in `file`.
pub(crate) fn saved(file: &str, sources: &Sources) -> Result<Value, Refused> {
    let text = sources.text(file).map_err(|e| {
        Refused::usage(
            format!("cannot read {file}: {e}"),
            "Name a readable receipt file.",
        )
    })?;
    let envelope = Value::parse(text.trim_end()).map_err(|why| not_a_receipt(file, &why))?;
    if envelope.get("schema").and_then(Value::as_str) != Some("fchem.cli-envelope.v1") {
        return Err(not_a_receipt(
            file,
            "its schema is not fchem.cli-envelope.v1",
        ));
    }
    Ok(envelope)
}

/// Explain one code, or the refusal inside a saved envelope.
pub(crate) fn explain(args: &[String], sources: &Sources) -> Outcome {
    let [subject] = args else {
        return Err(Refused::usage(
            "explain takes one refusal code or one receipt file",
            "Run `fchem explain FCHEM-DUR-SERVICE-LIFE`, or name a file written by --out-receipt.",
        ));
    };
    if !subject.ends_with(".json") {
        let row = known(subject)
            .or_else(|| known(&spelled(subject)))
            .ok_or_else(|| unknown(subject))?;
        return Ok(format!(
            "{{\"schema\":\"fchem.explain.v1\",{}}}",
            describe(&row)
        ));
    }
    let receipt = saved(subject, sources)?;
    let not_a_receipt = |why: &str| not_a_receipt(subject, why);
    // Replay needs the original fields to report edits. Only interpret them as
    // an answer here if the staged writer could have made this declaration.
    if receipt.get("admitted") != Some(&Value::Bool(false))
        || receipt.get("writes_to_chemdb") != Some(&Value::Bool(false))
        || !matches!(receipt.get("grants").and_then(Value::as_array), Some([]))
    {
        return Err(not_a_receipt(
            "expected admitted=false, writes_to_chemdb=false and an empty grants list",
        ));
    }
    let class = receipt.get("claim_class").and_then(Value::as_str);
    let refusal = match (class, receipt.get("refusal")) {
        (Some(class @ ("NoClaim" | "Estimated")), Some(Value::Null)) => {
            return Ok(format!(
                "{{\"schema\":\"fchem.explain.v1\",\"claim_class\":{},\"refused\":false}}",
                json::string(class)
            ));
        }
        (Some("Refused"), Some(refusal @ Value::Object(_))) => refusal,
        _ => {
            return Err(not_a_receipt(
                "its claim_class and refusal do not describe a staged answer",
            ));
        }
    };
    let part = |key: &str| refusal.get(key).and_then(Value::as_str);
    let code = part("code").ok_or_else(|| not_a_receipt("its refusal has no code"))?;
    let catalogue = known(code).map_or_else(
        || "null".to_owned(),
        |row| format!("{{{}}}", describe(&row)),
    );
    Ok(format!(
        "{{\"schema\":\"fchem.explain.v1\",\"claim_class\":\"Refused\",\"refused\":true,\"code\":{},\"what\":{},\"fix\":{},\"catalogue\":{catalogue}}}",
        json::string(code),
        json::optional(part("what")),
        json::optional(part("fix")),
    ))
}

/// What was typed, in the spelling of the catalogue: capitals, hyphens and the prefix.
fn spelled(typed: &str) -> String {
    let code = typed.trim().to_uppercase().replace('_', "-");
    if code.starts_with("FCHEM-") {
        code
    } else {
        ["FCHEM-", &code].concat()
    }
}

fn unknown(code: &str) -> Refused {
    let typed = spelled(code);
    let given = code.trim().to_uppercase().replace('_', "-");
    let whole = given
        .strip_prefix("FCHEM-")
        .is_some_and(|rest| !rest.is_empty());
    let mut near: Vec<(usize, &str)> = rows()
        .chain(proposed())
        .filter(|_| typed.len() <= 80)
        .map(|row| (crate::distance(row.code, &typed), row.code))
        // Without the `FCHEM-`, only a word that is almost a code was meant as one.
        .filter(|(far, _)| whole || *far <= 3)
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
