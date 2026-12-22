//! FW-76.01: `fchem` gives the answers that it gave before the commands moved from example files into libraries.
//!
//! `golden/` holds two answers for each verb but `journey run`: to its documented example, and to an unknown option. A
//! file has two lines, the question and the answer. The answer is the printed text of `payload` and `refusal`, byte for
//! byte. Only the times and the revision of a log line read "varies". The rest of the envelope is not compared.
//! `journey run` prints a receipt with times, and `docs/delivery/FW-76/journey_parity.py` compares that with the
//! receipt of `xtask`.
//!
//! When an answer changes on purpose, the failing test writes the new file and names it. Read the difference first.

mod common;
mod run;

use std::collections::BTreeMap;
use std::path::Path;

use fchem_cli::json::{self, Value};
use fchem_cli::verbs::{VERBS, Verb};
use fchem_elements::codec::document_hash;
use run::{Ran, assert_valid, fchem};

/// The fields of a log line that differ between two runs of the same command.
const VARIES: [&str; 3] = ["ts", "git_rev", "elapsed_ms"];

/// `text` with the value of each varying field replaced. None of those values holds a comma or a brace.
fn masked(text: &str) -> String {
    VARIES.iter().fold(text.to_owned(), |text, field| {
        let key = format!("\"{field}\":");
        let mut parts = text.split(&key);
        let mut out = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            let end = part.find([',', '}']).unwrap_or(part.len());
            out += &format!("{key}\"varies\"{}", &part[end..]);
        }
        out
    })
}

/// The payload and the refusal of an answer, as printed.
fn answer(ran: &Ran) -> String {
    let line = ran.line.trim_end();
    let (head, tail) = line.rsplit_once(",\"provenance\":").unwrap();
    let (_, payload) = head.split_once(",\"payload\":").unwrap();
    let (_, tail) = tail.split_once(",\"refusal\":").unwrap();
    let (refusal, _) = tail.rsplit_once(",\"replay_handle\":").unwrap();
    let text = format!("{{\"payload\":{payload},\"refusal\":{refusal}}}");
    let read = Value::parse(&text).unwrap();
    assert_eq!(read.get("payload"), Some(ran.payload()));
    assert_eq!(read.get("refusal"), ran.envelope.get("refusal"));
    masked(&text)
}

struct Golden {
    args: Vec<String>,
    claim_class: String,
    blake3: String,
    answer: String,
}

fn golden(text: &str) -> Golden {
    let (asked, answer) = text.trim_end().split_once('\n').unwrap();
    let asked = Value::parse(asked).unwrap();
    let args = asked.get("args").unwrap().as_array().unwrap();
    let field = |name| asked.get(name).unwrap().as_str().unwrap().to_owned();
    Golden {
        args: args
            .iter()
            .map(|a| a.as_str().unwrap().to_owned())
            .collect(),
        claim_class: field("claim_class"),
        blake3: field("blake3"),
        answer: answer.to_owned(),
    }
}

fn goldens() -> BTreeMap<String, String> {
    std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden"))
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            (name, std::fs::read_to_string(path).unwrap())
        })
        .collect()
}

fn blake3(text: &str) -> String {
    document_hash(text.as_bytes()).to_hex()
}

/// What differs from the golden answer, starting with the verb.
fn difference(golden: &Golden, claim_class: &str, answer: &str) -> Option<String> {
    // `network` is a verb and so is `network cure-tg`: the longer path wins.
    let asked = |v: &&Verb| golden.args.iter().take(v.path.len()).eq(v.path.iter());
    let verb = VERBS.iter().filter(asked).max_by_key(|v| v.path.len());
    let name = verb.map_or("an unknown verb".to_owned(), |v| v.path.join(" "));
    if golden.claim_class != claim_class {
        return Some(format!("{name}: {claim_class}, was {}", golden.claim_class));
    }
    if golden.answer != answer {
        let same = golden.answer.bytes().zip(answer.bytes());
        let at = same.take_while(|(old, new)| old == new).count();
        let near = |text: &str| {
            let part = &text.as_bytes()[at.saturating_sub(40)..(at + 40).min(text.len())];
            String::from_utf8_lossy(part).into_owned()
        };
        let (new, old) = (near(answer), near(&golden.answer));
        return Some(format!(
            "{name}: byte {at} differs\n  now {new}\n  was {old}"
        ));
    }
    (golden.blake3 != blake3(answer)).then(|| format!("{name}: the digest is of another answer"))
}

#[test]
fn every_golden_answer_is_unchanged() {
    let goldens = goldens();
    // Two files for each verb but `journey run`, and no others.
    let names: Vec<String> = VERBS
        .iter()
        .filter(|v| v.path != ["journey", "run"])
        .flat_map(|v| {
            ["example", "refused"].map(|kind| format!("{}.{kind}.json", v.path.join("-")))
        })
        .collect();
    let mut found: Vec<&String> = goldens.keys().collect();
    let mut expected: Vec<&String> = names.iter().collect();
    found.sort();
    expected.sort();
    assert_eq!(found, expected);

    let (mut wrong, mut lines) = (Vec::new(), Vec::new());
    for (name, text) in &goldens {
        let golden = golden(text);
        let args: Vec<&str> = golden.args.iter().map(String::as_str).collect();
        let ran = fchem(&args);
        let answer = answer(&ran);
        let claim_class = ran.text("claim_class").unwrap();
        let problem = difference(&golden, claim_class, &answer);
        assert_eq!(ran.code() == "none", ran.exit == 0, "{name}");
        common::Line {
            bead: "FW-76.01",
            stage: "golden-parity",
            detail: format!("\"golden\":{},\"exit\":{}", json::string(name), ran.exit),
            inputs: format!(
                "{{\"actual\":\"b3:{}\",\"args\":\"b3:{}\",\"expected\":\"b3:{}\",\"seed\":0}}",
                blake3(&answer),
                blake3(&args.join("\n")),
                golden.blake3
            ),
            outcome: if problem.is_none() { "PASS" } else { "FAIL" },
            refusal: ran.text("refusal.code"),
            git_rev: ran.text("git_rev").filter(|rev| rev.len() == 40),
            elapsed_ms: ran.elapsed_ms,
        }
        .print();
        if let Some(problem) = problem {
            let new = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
            let asked = format!(
                "{{\"args\":{},\"claim_class\":\"{claim_class}\",\"blake3\":\"{}\"}}",
                json::strings(&args),
                blake3(&answer)
            );
            std::fs::write(&new, format!("{asked}\n{answer}\n")).unwrap();
            wrong.push(format!("{problem}\n  the new file is {}", new.display()));
        }
        lines.push(ran.line);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_valid(&lines);
}

/// Planted defects: a number of a moved function changed in its last digit, a renamed refusal code, and a stale digest.
#[test]
fn a_changed_number_or_code_names_its_verb() {
    let goldens = goldens();
    let plant = |name: &str, from: &str, to: &str| {
        let golden = golden(&goldens[name]);
        let changed = golden.answer.replacen(from, to, 1);
        assert_ne!(changed, golden.answer, "{name} has no {from}");
        difference(&golden, &golden.claim_class, &changed).unwrap()
    };
    // The honest control: the same answer passes.
    for text in goldens.values() {
        let golden = golden(text);
        assert_eq!(
            difference(&golden, &golden.claim_class, &golden.answer),
            None
        );
    }
    // The first number with a long fraction, changed by one unit in its last place.
    let answer = golden(&goldens["meso-recharge.example.json"]).answer;
    let number = answer
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .find(|part| part.len() > 12 && part.contains('.'))
        .expect("a number with a long fraction");
    let last = number.as_bytes()[number.len() - 1];
    let next = if last == b'9' {
        '8'
    } else {
        char::from(last + 1)
    };
    let changed = format!("{}{next}", &number[..number.len() - 1]);
    let said = plant("meso-recharge.example.json", number, &changed);
    assert!(said.starts_with("meso recharge: byte "), "{said}");
    // The predicted glass transition is an exact fraction.
    let said = plant("network-cure-tg.example.json", "850/3", "851/3");
    assert!(said.starts_with("network cure-tg: byte "), "{said}");
    let said = plant(
        "network.refused.json",
        "FCHEM-ID-COMPOSITION-UNCLOSED",
        "FCHEM-ID-COMPOSITION-OPEN",
    );
    assert!(said.starts_with("network: byte "), "{said}");

    let mut stale = golden(&goldens["migrate-film.example.json"]);
    let said = difference(&stale, "Refused", &stale.answer).unwrap();
    assert_eq!(said, "migrate film: Refused, was Estimated");
    stale.blake3 = blake3("");
    let said = difference(&stale, "Estimated", &stale.answer).unwrap();
    assert_eq!(said, "migrate film: the digest is of another answer");

    // Times and revisions change nothing. A number elsewhere does.
    let line = |ts, n| {
        masked(&format!(
            "{{\"ts\":{ts},\"elapsed_ms\":{ts},\"git_rev\":\"a{ts}\",\"n\":{n}}}"
        ))
    };
    assert_eq!(line(1, 5), line(22, 5));
    assert_ne!(line(1, 5), line(1, 6));
}
