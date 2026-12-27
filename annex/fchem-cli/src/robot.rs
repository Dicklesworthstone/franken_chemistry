//! What a program needs to call a verb: the schema of its results, its refusal codes, and a reference page with a worked
//! example for every verb (FW-76.04).
//!
//! Each verb has one JSON Schema file in `schemas/`. The command prints it, the page lists its fields and codes, and the
//! published validator checks results against it.

use std::fmt::Write as _;

use crate::explain;
use crate::json::{self, Value};
use crate::verbs::{FileArg, VERBS, Verb};

/// `ROBOT_DOCS.md`. `tests/robot_docs.rs` compares it with a new [`page`].
pub const PAGE: &str = include_str!("../ROBOT_DOCS.md");

const INTRO: &str = "\
# `fchem` for programs

`fchem robot-docs` prints this page, and `fchem robot-docs VERB` prints one section. The page is generated from the verb
table, the schemas in `schemas/` and the output of the examples. `tests/robot_docs.rs` fails when it is out of date.

- **Output:** one line of JSON (`fchem.cli-envelope.v1`) unless standard output is a terminal. `--format json` and
  `--format table` choose. The answer is in `payload`.
- **Long commands:** `fchem --args FILE` takes a command, or a part of one, from a text file with comments. The answer holds
  the full command. `annex/fchem-cli/examples/cases/` has five such files. For your own recipe file `fchem draft
  VERB RECIPE [--batch-g GRAMS]` prints one with a `?` for each missing number; `--batch-g GRAMS` is required for
  parts (`pphp`) recipes (for example, `fchem draft meso foam crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml --batch-g 900`).
  VERB is `migrate recipe`, `migrate recipe-history`, `meso foam` or `meso foam-coupled-recharge`.
- **Schema:** `fchem --schema VERB` prints the JSON Schema of that verb's results. `fchem --schema` prints the part that
  all verbs share.
- **Exit codes:** 0 is a result, 1 a usage or file error, 2 a refusal with a reason, and 3 a run over its limits.
- **Refusals:** `refusal.code` is stable. `refusal.what` says why and `refusal.fix` says what would help. A verb returns no
  code that its section does not list. The list covers all the code that the verb calls, so some codes may never occur.
  `fchem explain CODE` quotes the catalogue.
- **Claim classes:** `NoClaim` is exact bookkeeping or stored metadata. `Estimated` is the output of a model. No result of
  this build is admitted, so none is `Verified` or `Validated`.
- **Examples:** they run from the repository root and show the table. The JSON also has the inputs, digests and
  derivations.
";

/// The JSON Schema of `verb`'s results: what every result has, and what this verb puts into it.
pub(crate) fn schema(verb: &Verb) -> String {
    format!(
        "{{\"$schema\":\"https://json-schema.org/draft/2020-12/schema\",\"title\":{},\"allOf\":[{},{}]}}\n",
        json::string(&name(verb)),
        crate::SCHEMA.trim_end(),
        verb.schema.trim_end()
    )
}

/// The refusal codes that `verb` may return, from its schema: those of all the code it calls.
#[must_use]
pub fn codes(verb: &Verb) -> Vec<String> {
    let codes = "then.properties.refusal.properties.code.enum";
    read(verb)
        .at(codes)
        .and_then(Value::as_array)
        .unwrap_or_default()
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

/// The section of [`PAGE`] about `verb`.
pub(crate) fn section_of(verb: &Verb) -> String {
    let start = heading(verb);
    PAGE.split_inclusive("\n\n## ")
        .find(|section| section.starts_with(&start))
        .map_or_else(
            || PAGE.to_owned(),
            |section| format!("## {}\n", section.trim_end_matches("\n\n## ")),
        )
}

/// The whole page. `example` runs a verb's example and returns the table it prints. The page names no commit of its own
/// build, or it would be out of date with every commit.
pub fn page(mut example: impl FnMut(&Verb) -> String) -> String {
    let mut out = INTRO.to_owned();
    for verb in VERBS {
        let _ = write!(out, "\n## {}", heading(verb));
        section(&mut out, verb, &any_build(&example(verb)));
    }
    out.push_str("\n## Refusal codes\n\n| Code | Verbs | What it means, or what would decide the question |\n|---|---|---|\n");
    let mut listed: Vec<String> = VERBS.iter().flat_map(codes).collect();
    listed.sort();
    listed.dedup();
    for code in listed {
        let users: Vec<&Verb> = VERBS.iter().filter(|v| codes(v).contains(&code)).collect();
        let users = if users.len() == VERBS.len() {
            "all".to_owned()
        } else {
            users
                .iter()
                .map(|verb| format!("`{}`", verb.path.join(" ")))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let meaning = match explain::meaning(&code) {
            None => "Not in the catalogue yet. The refusal carries the reason.".to_owned(),
            Some(text) if text.is_empty() => "The refusal carries the reason.".to_owned(),
            Some(text) => text,
        };
        let _ = writeln!(out, "| `{code}` | {users} | {meaning} |");
    }
    out
}

/// `table` without the commit of the build that printed it.
fn any_build(table: &str) -> String {
    const KEY: &str = "replayed_by.git_rev";
    let lines = table.lines().map(|line| match line.strip_prefix(KEY) {
        Some(rest) => {
            let gap = rest.len() - rest.trim_start().len();
            format!("{KEY}{}(the commit of your fchem)", &rest[..gap])
        }
        None => line.to_owned(),
    });
    lines.collect::<Vec<_>>().join("\n")
}

fn name(verb: &Verb) -> String {
    format!("fchem {}", verb.path.join(" "))
}

fn heading(verb: &Verb) -> String {
    format!("`{}`\n", name(verb))
}

fn section(out: &mut String, verb: &Verb, table: &str) {
    let reads = match (verb.files, verb.stdin) {
        ([], _) if !verb.stamp.reads.is_empty() => "files under `--root`",
        ([], _) => "its arguments only",
        ([FileArg::Receipt(_)], _) => "a saved result, if you name one",
        (_, true) => "the files you name, or standard input for one that you name `-`",
        (_, false) => "the files you name",
    };
    let codes: Vec<String> = codes(verb).iter().map(|c| format!("`{c}`")).collect();
    let _ = write!(
        out,
        "\n{}.\n\n```text\n{}\n```\n\n- **Claim class:** `{}`\n- **Regime:** {}\n- **Uncertainty:** {}\n- **Reads:** {reads}\n- **Payload:** {}\n{}- **Refuses with:** {}\n\n```console\n$ {}\n{}\n```\n",
        verb.summary,
        verb.usage,
        verb.class.as_str(),
        verb.explicits.regime,
        verb.explicits.uncertainty,
        payload_fields(verb, "else"),
        match payload_fields(verb, "then") {
            // A journey's record is the same whether it ends green or red.
            fields if fields.is_empty() || fields == payload_fields(verb, "else") => String::new(),
            fields => format!("- **Payload of a refusal:** {fields}\n"),
        },
        codes.join(", "),
        [name(verb), command_line(verb.example)]
            .join(" ")
            .trim_end(),
        table.trim_end(),
    );
}

/// The top-level fields of the payload, of an answer (`else`) or a refusal (`then`). A verb with several kinds of record
/// has one list for each. A refusal without a record of its own has none.
fn payload_fields(verb: &Verb, part: &str) -> String {
    let schema = read(verb);
    let kinds = schema.at(&format!("{part}.properties.payload.anyOf"));
    let kinds = kinds.and_then(Value::as_array).unwrap_or_default();
    let lists: Vec<String> = kinds
        .iter()
        .filter(|kind| kind.get("title").and_then(Value::as_str) != Some("help"))
        .filter_map(|kind| {
            let required = kind.get("required").and_then(Value::as_array)?;
            let Some(Value::Object(fields)) = kind.get("properties") else {
                return None;
            };
            let names: Vec<String> = fields
                .iter()
                .map(|(key, _)| {
                    let always = required
                        .iter()
                        .any(|name| name.as_str() == Some(key.as_str()));
                    format!("`{key}`{}", if always { "" } else { " (sometimes)" })
                })
                .collect();
            let title = kind.get("title").and_then(Value::as_str);
            let title = title.map_or_else(String::new, |title| format!("{title}: "));
            Some(title + &names.join(", "))
        })
        .collect();
    lists.join("; ")
}

fn read(verb: &Verb) -> Value {
    Value::parse(verb.schema).unwrap_or(Value::Null)
}

/// The words of a command as one line for a shell.
pub(crate) fn command_line<S: AsRef<str>>(words: &[S]) -> String {
    let words: Vec<String> = words.iter().map(|word| quoted(word.as_ref())).collect();
    words.join(" ")
}

/// `arg` as a shell and `--args` read it. `--args` knows no backslash.
pub(crate) fn quoted(arg: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_./=:,+%".contains(c);
    // With zsh's EQUALS option, a bare =name expands to a command path.
    if !arg.is_empty() && !arg.starts_with('=') && arg.chars().all(plain) {
        arg.to_owned()
    } else {
        format!("'{}'", arg.replace('\'', "'\"'\"'"))
    }
}
