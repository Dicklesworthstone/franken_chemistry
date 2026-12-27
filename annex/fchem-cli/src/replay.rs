//! `fchem replay`: whether a saved answer still comes out (FW-76.11).
//!
//! Each answer holds the command line that gave it and a digest of what that command read. This runs the command line again
//! and compares the two answers. It reads one file, not the run ledger, so replay capsules (plan §29.7) stay with BD-110.

use crate::envelope::{Outcome, PROVENANCE, Refused};
use crate::explain;
use crate::json::{self, Value};
use crate::sources::Sources;

pub(crate) const USAGE: &str = "fchem replay RESULT.json";

const INCOMPLETE: &str = "FCHEM-GYM-REPLAY-INCOMPLETE";
const DIFFERS: &str = "FCHEM-GYM-REPLAY-DIFFERS";

/// The parts of an envelope that belong to one build and one run. All others are compared.
const OF_THE_RUN: [&str; 4] = ["budget_used", "fchem_version", "git_rev", "replay_handle"];
/// The parts that describe the answer. A new build may word them differently, so a change is listed and not refused.
const DESCRIPTION: [&str; 2] = ["five_explicits", "passport"];
/// The fields of `passport` that state authority or the answer itself. Other fields describe the answer.
const PASSPORT_ANSWER: [&str; 5] = ["authority", "grants", "guarantee", "policy", "value"];
/// The fields of a log line inside a payload that say when, for how long and by which build it was written.
const STAMPS: [&str; 3] = ["ts", "elapsed_ms", "git_rev"];
/// A log line has these as well. An object without them can have a field of its own that is called `ts`.
const LOGGED: [&str; 2] = ["crate", "stage"];
const MOST_LISTED: usize = 20;
const LONGEST_VALUE: usize = 200;

/// One place where two answers differ. `None`: the field is not there.
struct Difference {
    path: String,
    saved: Option<String>,
    now: Option<String>,
}

/// Add every difference between two values. The order of an object's fields does not count.
fn compare(path: &str, saved: &Value, now: &Value, found: &mut Vec<Difference>) {
    match (saved, now) {
        (Value::Object(before), Value::Object(after)) => {
            let mut marks = STAMPS.iter().chain(&LOGGED);
            let logged = marks.all(|key| saved.get(key).is_some() && now.get(key).is_some());
            let new = after.iter().filter(|(key, _)| saved.get(key).is_none());
            for (key, _) in before.iter().chain(new) {
                if logged && STAMPS.contains(&key.as_str()) {
                    continue;
                }
                let path = match path {
                    "" => key.clone(),
                    _ => format!("{path}.{key}"),
                };
                match (saved.get(key), now.get(key)) {
                    (Some(one), Some(other)) => compare(&path, one, other, found),
                    (one, other) => found.push(Difference {
                        path,
                        saved: one.map(short),
                        now: other.map(short),
                    }),
                }
            }
        }
        (Value::Array(before), Value::Array(after)) if before.len() == after.len() => {
            for (i, (one, other)) in before.iter().zip(after).enumerate() {
                compare(&format!("{path}.{i}"), one, other, found);
            }
        }
        _ if saved == now => {}
        _ => found.push(Difference {
            path: path.to_owned(),
            saved: Some(short(saved)),
            now: Some(short(now)),
        }),
    }
}

/// A value as JSON, cut after [`LONGEST_VALUE`] characters.
fn short(value: &Value) -> String {
    let text = value.to_json();
    match text.char_indices().nth(LONGEST_VALUE) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text,
    }
}

fn incomplete(why: impl Into<String>, fix: impl Into<String>) -> Refused {
    Refused::typed(INCOMPLETE, why, fix)
}

/// Only the private execution copy changes. The digest and the displayed command still name the original destination.
/// In `recipe::execute` the two inputs and optional checks precede the selection. A later flag can be a source label.
/// Leave malformed saves to the recipe parser so a missing or mismatched selection cannot become a valid one.
pub(crate) fn omit_weighing_output(args: &mut Vec<String>) {
    // As in Checks::take, stop on the first duplicate so its original refusal survives.
    let check = |s: &str| matches!(s, "--check-command" | "--check-co2");
    let at = match args.as_slice() {
        [_, _, a, b, ..] if check(a) && check(b) && a != b => 4,
        [_, _, a, ..] if check(a) => 3,
        _ => 2,
    };
    // With just a bare --balance-point the parser's diagnostic depends on the save flag.
    let Some([flag, path, selection, _, ..]) = args.get(at..) else {
        return;
    };
    if matches!(
        (flag.as_str(), selection.as_str()),
        ("--save-point", "--balance-point") | ("--save-sample", "--empirical")
    ) && !path.is_empty()
        && !path.starts_with('-')
        && path.len() <= 4096
    {
        args.drain(at..at + 2);
    }
}

/// The saved command without global options (including `--out-receipt`), and the files it reads.
fn command_line(file: &str, saved: &Value) -> Result<(Vec<String>, Vec<String>), Refused> {
    let edited = |why: &str| {
        Refused::usage(
            format!("{file} cannot be replayed: {why}"),
            "Name a file as --out-receipt wrote it.",
        )
    };
    let made_by = saved.get("provenance").and_then(Value::as_str);
    if made_by != Some(PROVENANCE) {
        return Err(edited(&format!(
            "its provenance is {}, and this program is {PROVENANCE}",
            made_by.unwrap_or("not given")
        )));
    }
    // A startup refusal binds only the arguments. Comparing input digests would
    // imply a change to files that the first invocation never opened.
    if saved.at("refusal.code").and_then(Value::as_str) == Some("FCHEM-WK-BUDGET")
        && saved
            .at("refusal.what")
            .and_then(Value::as_str)
            .is_some_and(|what| what.starts_with(crate::WATCH_UNAVAILABLE))
    {
        return Err(incomplete(
            "the command never started because its wall-limit watch was unavailable",
            "Free thread capacity and run the original command again.",
        ));
    }
    let argv: Option<Vec<String>> = saved
        .at("replay_handle.argv")
        .and_then(Value::as_array)
        .and_then(|words| words.iter().map(|w| Some(w.as_str()?.to_owned())).collect());
    let args = match argv.as_deref() {
        Some([program, args @ ..]) if program == "fchem" => args,
        _ => return Err(edited("it has no command line that starts with fchem")),
    };
    let rest = crate::globals(args).map_err(|e| edited(&e.what))?.rest;
    let (verb, verb_args) = crate::find(&rest)
        .map_err(|_| edited("its command line names no command of this program"))?;
    match verb.path {
        ["replay"] => {
            return Err(Refused::usage(
                format!("{file} is itself the result of a replay"),
                "Replay the file that is named in its command line.",
            ));
        }
        ["journey", ..] => {
            return Err(incomplete(
                "the record of a journey holds the times of its stages, which differ in every run",
                "Run the journey again. It compares itself with the recorded baseline, if there is one.",
            ));
        }
        _ => {}
    }
    let files: Vec<String> = crate::sources::file_positions(verb, verb_args)
        .into_iter()
        .map(|at| verb_args[at].clone())
        .collect();
    if files.iter().any(|name| name == "-") {
        return Err(incomplete(
            "the command read standard input, and the answer holds only a digest of that",
            "Run the command again with the input in a file, and save that answer.",
        ));
    }
    Ok((rest, files))
}

/// The build that gave an answer.
fn build(envelope: &Value) -> String {
    let field = |path| json::optional(envelope.at(path).and_then(Value::as_str));
    format!(
        "{{\"fchem_version\":{},\"git_rev\":{},\"toolchain\":{}}}",
        field("fchem_version"),
        field("git_rev"),
        field("replay_handle.toolchain"),
    )
}

/// Whether both answers come from one known, clean revision and one toolchain. Then they should be the same.
fn one_build(saved: &Value, now: &Value) -> bool {
    let known = |rev: &str| rev.len() == 40;
    let revision = saved.get("git_rev").and_then(Value::as_str);
    revision.is_some_and(known)
        && ["git_rev", "replay_handle.toolchain"]
            .iter()
            .all(|path| saved.at(path) == now.at(path))
}

fn changed_inputs(files: &[String]) -> Refused {
    if let Some(missing) = files
        .iter()
        .find(|name| !std::path::Path::new(name).exists())
    {
        return incomplete(
            format!("the command read \"{missing}\", which is not there"),
            "Run fchem replay in the directory where the answer was made, with the same files.",
        );
    }
    if files.is_empty() {
        return incomplete(
            "the digest of the command line is not the one in the answer",
            "The file was changed after it was saved, or another version of fchem made the digest. Run the command again.",
        );
    }
    incomplete(
        format!(
            "the command does not read what it read for this answer. A file has changed: {}",
            files.join(", ")
        ),
        "Put back the files as they were, or run the command again for a new answer.",
    )
}

/// The command line and the present answer of a saved result of `verb`, for a command that builds on it.
///
/// The file is only compared with the present answer. Everything that says what the answer is or what it may be used for
/// must be the same, so an edited file gives nothing. Files, times and options of the first run are not touched.
pub(crate) fn confirmed(
    file: &str,
    verb: &[&str],
    sources: &Sources,
) -> Result<(Vec<String>, Value), Refused> {
    let saved = explain::saved(file, sources)?;
    let (rest, _) = command_line(file, &saved)?;
    // This comes before the command runs, so a file cannot start another command.
    let named = crate::find(&rest).ok().map(|(found, _)| found.path);
    if named != Some(verb) {
        return Err(Refused::usage(
            format!("{file} is not a result of fchem {}", verb.join(" ")),
            format!(
                "Save one with fchem {} ... --out-receipt FILE.",
                verb.join(" ")
            ),
        ));
    }
    let again = crate::answer_within(&rest)?;
    let now = Value::parse(again.trim_end()).map_err(Refused::internal)?;
    let mut found = Vec::new();
    compare(
        "result",
        &without(&saved, &OF_THE_RUN),
        &without(&now, &OF_THE_RUN),
        &mut found,
    );
    match found.first() {
        None => Ok((rest, now)),
        Some(first) => Err(Refused::typed(
            DIFFERS,
            format!(
                "{file} is not what its command gives now. The first difference, {}, was {} and is {}",
                first.path,
                first.saved.as_deref().unwrap_or("not there"),
                first.now.as_deref().unwrap_or("not there"),
            ),
            format!(
                "Run fchem {} again and save the new result.",
                rest.join(" ")
            ),
        )),
    }
}

/// An envelope without some of its fields.
fn without(envelope: &Value, left_out: &[&str]) -> Value {
    match envelope {
        Value::Object(fields) => {
            let kept = fields
                .iter()
                .filter(|(key, _)| !left_out.contains(&key.as_str()));
            Value::Object(kept.cloned().collect())
        }
        other => other.clone(),
    }
}

/// Descriptions follow the same rule as answers for the order of object keys.
fn description_changed(before: Option<&Value>, after: Option<&Value>) -> bool {
    let (Some(one), Some(other)) = (before, after) else {
        return before != after;
    };
    let mut drift = Vec::new();
    compare("", one, other, &mut drift);
    !drift.is_empty()
}

/// Split a passport into the answer and its description. A missing or malformed passport
/// differs as a whole. Reordering fields in either part is immaterial.
fn compare_passport(saved: &Value, now: &Value, found: &mut Vec<Difference>) -> bool {
    let pair = (saved.get("passport"), now.get("passport"));
    let (Some(Value::Object(before)), Some(Value::Object(after))) = pair else {
        if pair.0 != pair.1 {
            found.push(Difference {
                path: "passport".to_owned(),
                saved: pair.0.map(short),
                now: pair.1.map(short),
            });
        }
        return false;
    };
    let split = |fields: &[(String, Value)]| {
        let (answer, description) = fields
            .iter()
            .cloned()
            .partition(|(key, _)| PASSPORT_ANSWER.contains(&key.as_str()));
        (Value::Object(answer), Value::Object(description))
    };
    let (old_answer, old_description) = split(before);
    let (answer, description) = split(after);
    compare("passport", &old_answer, &answer, found);
    description_changed(Some(&old_description), Some(&description))
}

/// Run the command line of a saved answer again, and compare the two answers.
pub(crate) fn replay(args: &[String], sources: &Sources) -> Outcome {
    let [file] = args else {
        return Err(Refused::usage(
            "replay takes one saved result",
            format!("Usage: {USAGE}. Save a result with --out-receipt."),
        ));
    };
    if file.starts_with("--") {
        return Err(Refused::usage(
            format!("unknown option {file}"),
            format!("Usage: {USAGE}"),
        ));
    }
    let saved = explain::saved(file, sources)?;
    let (rest, files) = command_line(file, &saved)?;
    let said = saved.at("refusal.what").and_then(Value::as_str);
    if said.is_some_and(|what| what.starts_with(crate::TOO_LATE)) {
        return Err(incomplete(
            "a time limit ended that run, so there is no answer to compare",
            "Run the command again with a larger --budget-wall-s.",
        ));
    }

    let again = crate::answer_within(&rest)?;
    let now = Value::parse(again.trim_end()).map_err(Refused::internal)?;
    if saved.get("inputs_blake3") != now.get("inputs_blake3") {
        return Err(changed_inputs(&files));
    }

    let answer = |envelope: &Value| without(&without(envelope, &OF_THE_RUN), &DESCRIPTION);
    let mut found = Vec::new();
    compare("", &answer(&saved), &answer(&now), &mut found);
    let mut described = Vec::new();
    if description_changed(saved.get("five_explicits"), now.get("five_explicits")) {
        described.push("five_explicits");
    }
    if compare_passport(&saved, &now, &mut found) {
        described.push("passport");
    }
    let listed: Vec<String> = found
        .iter()
        .take(MOST_LISTED)
        .map(|difference| {
            format!(
                "{{\"path\":{},\"saved\":{},\"now\":{}}}",
                json::string(&difference.path),
                json::optional(difference.saved.as_deref()),
                json::optional(difference.now.as_deref())
            )
        })
        .collect();
    let words: Vec<&str> = std::iter::once("fchem")
        .chain(rest.iter().map(String::as_str))
        .collect();
    let class = saved.get("claim_class").and_then(Value::as_str);
    let record = format!(
        "{{\"schema\":\"fchem.replay.v1\",\"same\":{},\"command_line\":{},\"claim_class\":{},\"saved_by\":{},\"replayed_by\":{},\"difference_count\":{},\"differences\":[{}],\"description_changed\":{}}}",
        found.is_empty(),
        json::strings(&words),
        json::optional(class),
        build(&saved),
        build(&now),
        found.len(),
        listed.join(","),
        json::strings(&described),
    );
    let Some(first) = found.first() else {
        return Ok(record);
    };
    let none = "not there";
    let mut refused = Refused::typed(
        DIFFERS,
        format!(
            "the command now gives another answer. {} {}. The first, {}, was {} and is {}",
            found.len(),
            if found.len() == 1 {
                "value differs"
            } else {
                "values differ"
            },
            first.path,
            first.saved.as_deref().unwrap_or(none),
            first.now.as_deref().unwrap_or(none),
        ),
        if one_build(&saved, &now) {
            "One build gave both answers, so the file was changed, data that the command reads was changed, or fchem does not repeat itself. Report the last."
        } else {
            "Another build may have given the saved answer, or data that the command reads has changed. Read the differences, then keep one of the two answers."
        },
    );
    refused.payload = Some(record);
    Err(refused)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(saved: &str, now: &str) -> Vec<String> {
        let mut found = Vec::new();
        let read = |text: &str| Value::parse(text).unwrap();
        compare("", &read(saved), &read(now), &mut found);
        found
            .into_iter()
            .map(|difference| difference.path)
            .collect()
    }

    /// The time of a log line changes with every run. A part that someone calls `ts` is a value like any other.
    #[test]
    fn only_a_log_line_has_times_that_do_not_count() {
        let line = |ts: u32, stage: &str| {
            format!(
                r#"{{"record":{{"ts":{ts},"elapsed_ms":{ts},"git_rev":"{ts}","crate":"c","stage":"{stage}"}}}}"#
            )
        };
        assert_eq!(paths(&line(1, "a"), &line(2, "a")), [""; 0]);
        assert_eq!(paths(&line(1, "a"), &line(2, "b")), ["record.stage"]);
        let parts = |ts: u32| format!(r#"{{"grams":{{"ts":{ts},"elapsed_ms":1,"git_rev":1}}}}"#);
        assert_eq!(paths(&parts(1), &parts(2)), ["grams.ts"]);
        // Someone took the mark of a log line out of the saved file.
        let bare = r#"{"record":{"ts":1,"elapsed_ms":1,"git_rev":"1","crate":"c"}}"#;
        assert_eq!(paths(bare, &line(1, "a")), ["record.stage"]);
    }

    #[test]
    fn passport_comparison_separates_authority_and_value_from_description() {
        let base = Value::parse(
            r#"{"passport":{"authority":{"admitted":null,"declared":"Estimated"},"grants":[],"guarantee":null,"policy":null,"value":{"path":"payload.tm_K","q":"326.5","unit":"K"},"provenance":"b3:aaaa","selection":"old"}}"#,
        )
        .unwrap();
        let cosmetic = Value::parse(
            r#"{"passport":{"authority":{"declared":"Estimated","admitted":null},"grants":[],"guarantee":null,"policy":null,"value":{"path":"payload.tm_K","q":"326.5","unit":"K"},"provenance":"b3:bbbb","selection":"new"}}"#,
        )
        .unwrap();
        let mut found = Vec::new();
        assert!(compare_passport(&cosmetic, &base, &mut found));
        assert!(found.is_empty());

        let forged = Value::parse(
            r#"{"passport":{"authority":{"admitted":"b3:0000","declared":"Estimated"},"grants":[],"guarantee":null,"policy":null,"value":{"path":"payload.tm_K","q":"326.5","unit":"K"},"provenance":"b3:aaaa","selection":"old"}}"#,
        )
        .unwrap();
        assert!(!compare_passport(&forged, &base, &mut found));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, "passport.authority.admitted");

        found.clear();
        let none = Value::parse("{}").unwrap();
        assert!(!compare_passport(&none, &none, &mut found));
        assert!(found.is_empty());

        let null_passport = Value::parse(r#"{"passport":null}"#).unwrap();
        assert!(!compare_passport(
            &null_passport,
            &null_passport,
            &mut found
        ));
        assert!(found.is_empty());
    }
}
