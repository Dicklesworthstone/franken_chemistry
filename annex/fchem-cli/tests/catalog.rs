//! FW-76.09: `fchem catalog query` prints the sealed measurements, all of them, and nothing from a pack that changed.
//!
//! `docs/rigor/citations/numbers.json` is the other side of the comparison. `planning/tools/check_cited_numbers.py`
//! wrote it from the tables of the articles, and it holds one entry for each sealed value.
#![forbid(unsafe_code)]

mod common;
mod run;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use fchem_cli::json::{self, Value};
use fchem_elements::codec::document_hash;
use fchem_packs::rights::types::RightsRecordDraft;
use fchem_packs::rights::{Purpose, RIGHTS_DIR, RightsRecord};
use fchem_packs::seal::{Partition, SealedCorpus};
use run::{Ran, assert_valid, fchem};

const PCM: &str = "fchem-pcm-ma11101896";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn query(args: &[&str]) -> Ran {
    fchem(&[&["catalog", "query"], args].concat())
}

fn measurements(ran: &Ran) -> &[Value] {
    ran.payload()
        .get("measurements")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("no measurements: {}", ran.line))
}

fn text<'a>(row: &'a Value, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap()
}

fn number(value: Option<&Value>) -> Option<f64> {
    match value {
        Some(Value::Number(text) | Value::Text(text)) => Some(text.parse().unwrap()),
        _ => None,
    }
}

/// Pack, property, sample, value and spread.
type Entry = (String, String, String, f64, Option<f64>);

fn sorted(mut entries: Vec<Entry>) -> Vec<Entry> {
    entries.sort_by(|a, b| {
        (&a.0, &a.1, &a.2)
            .cmp(&(&b.0, &b.1, &b.2))
            .then(a.3.total_cmp(&b.3))
    });
    entries
}

fn printed(rows: &[Value]) -> Vec<Entry> {
    sorted(
        rows.iter()
            .map(|row| {
                (
                    text(row, "pack").to_owned(),
                    text(row, "property").to_owned(),
                    text(row, "sample").to_owned(),
                    number(row.get("value")).unwrap(),
                    number(row.get("plus_minus")),
                )
            })
            .collect(),
    )
}

/// The entries that were checked against the articles, for the packs in `data/chemdb`.
fn checked() -> Vec<Entry> {
    let path = repository().join("docs/rigor/citations/numbers.json");
    let numbers = Value::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
    let Some(Value::Object(packs)) = numbers.get("entries") else {
        panic!("numbers.json has no entries");
    };
    let mut out = Vec::new();
    for (pack, entry) in packs {
        if !repository().join("data/chemdb").join(pack).is_dir() {
            continue;
        }
        for row in entry.get("values").unwrap().as_array().unwrap() {
            let cells = row.as_array().unwrap();
            let word = |at: usize| cells[at].as_str().unwrap().to_owned();
            out.push((
                pack.clone(),
                word(2),
                word(1),
                number(cells.get(3)).unwrap(),
                number(cells.get(4)),
            ));
        }
    }
    sorted(out)
}

/// What differs, beyond the 12 digits that the command prints.
fn difference(printed: &[Entry], checked: &[Entry]) -> Option<String> {
    let near = |a: f64, b: f64| (a - b).abs() <= 6e-12 * b.abs();
    if printed.len() != checked.len() {
        return Some(format!("{} rows, not {}", printed.len(), checked.len()));
    }
    printed.iter().zip(checked).find_map(|(a, b)| {
        let spread = match (a.4, b.4) {
            (Some(a), Some(b)) => near(a, b),
            (None, None) => true,
            _ => false,
        };
        let same = (&a.0, &a.1, &a.2) == (&b.0, &b.1, &b.2) && near(a.3, b.3) && spread;
        (!same).then(|| format!("{a:?} is not {b:?}"))
    })
}

#[test]
fn every_sealed_value_is_printed_as_it_was_checked_against_its_article() {
    let all = query(&["--property", ""]);
    assert_eq!(all.exit, 0, "{}", all.line);
    assert_eq!(all.text("claim_class"), Some("NoClaim"));
    let (rows, wanted) = (printed(measurements(&all)), checked());
    assert_eq!(rows.len(), 344);
    assert_eq!(difference(&rows, &wanted), None);
    // 209 values have no spread. None of them may be given one.
    assert_eq!(rows.iter().filter(|row| row.4.is_none()).count(), 209);

    // Planted: a changed digit, a spread that nobody stated, another sample, a missing row.
    let mut planted = rows.clone();
    planted[7].3 *= 1.001;
    assert!(difference(&planted, &wanted).is_some());
    planted.clone_from(&rows);
    planted.iter_mut().find(|row| row.4.is_none()).unwrap().4 = Some(0.1);
    assert!(difference(&planted, &wanted).is_some());
    planted.clone_from(&rows);
    planted[7].2.push('x');
    assert!(difference(&planted, &wanted).is_some());
    planted.clone_from(&rows);
    planted.pop();
    assert!(difference(&planted, &wanted).is_some());

    let mut packs: BTreeMap<&str, usize> = BTreeMap::new();
    for row in measurements(&all) {
        for key in ["method", "place", "unit"] {
            assert!(!text(row, key).trim().is_empty(), "{row:?}");
        }
        *packs.entry(text(row, "pack")).or_default() += 1;
    }
    for (pack, values) in &packs {
        let table = repository()
            .join("data/chemdb")
            .join(pack)
            .join("properties.tsv");
        let digest = document_hash(std::fs::read(table).unwrap()).to_hex();
        common::Line {
            bead: "FW-76.09",
            stage: "catalog",
            detail: format!("\"pack\":{},\"values\":{values}", json::string(pack)),
            inputs: format!("{{\"properties\":\"b3:{digest}\",\"seed\":0}}"),
            outcome: "PASS",
            refusal: None,
            git_rev: all.text("git_rev").filter(|rev| rev.len() == 40),
            elapsed_ms: all.elapsed_ms,
        }
        .print();
    }
    assert_valid(&[all.line]);
}

#[test]
fn the_filters_only_leave_rows_out() {
    let all = query(&["--property", ""]);
    let everything = printed(measurements(&all));
    let one = query(&["--pack", PCM, "--property", ""]);
    let kept: Vec<Entry> = everything
        .iter()
        .filter(|row| row.0 == PCM)
        .cloned()
        .collect();
    assert_eq!(printed(measurements(&one)), kept);
    let gel = query(&["--property", "GEL_content"]);
    let kept: Vec<Entry> = everything
        .iter()
        .filter(|row| row.1.contains("gel_content"))
        .cloned()
        .collect();
    assert!(!kept.is_empty());
    assert_eq!(printed(measurements(&gel)), kept);
    // The order of the options changes nothing.
    let turned = query(&["--property", "", "--pack", PCM]);
    assert_eq!(turned.payload(), one.payload());

    // Without a property the command lists the names, with counts and ends that agree with the rows.
    let names = query(&[]);
    assert_eq!(names.payload().get("measurements"), Some(&Value::Null));
    let listed = names
        .payload()
        .get("properties")
        .unwrap()
        .as_array()
        .unwrap();
    let mut total = 0;
    for line in listed {
        let group: Vec<f64> = everything
            .iter()
            .filter(|row| row.0 == text(line, "pack") && row.1 == text(line, "property"))
            .map(|row| row.3)
            .collect();
        assert_eq!(number(line.get("values")), Some(group.len() as f64));
        let lowest = group.iter().copied().fold(f64::INFINITY, f64::min);
        let highest = group.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert_eq!(number(line.get("lowest")), Some(lowest), "{line:?}");
        assert_eq!(number(line.get("highest")), Some(highest), "{line:?}");
        total += group.len();
    }
    assert_eq!(total, everything.len());
    // Only the articles behind the shown values are cited, each with its licence.
    for ran in [&one, &names] {
        for source in ran.payload().get("sources").unwrap().as_array().unwrap() {
            assert_eq!(text(source, "licence"), "CC-BY-4.0");
            assert!(text(source, "citation").contains("https://doi.org/10.3390/"));
        }
    }
    let sources = one.payload().get("sources").unwrap().as_array().unwrap();
    assert_eq!(sources.len(), 1);
    assert_valid(&[one.line, gel.line, names.line]);
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &to.join(name));
        } else {
            // `fs::copy` would keep the permissions, and an export can be read-only.
            std::fs::write(to.join(name), std::fs::read(entry.path()).unwrap()).unwrap();
        }
    }
}

fn new_root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("catalog-{}-{name}", std::process::id()));
    for part in ["data/chemdb", "data/chemreg", "data/inferred"] {
        copy(&repository().join(part), &root.join(part));
    }
    root
}

fn edit(path: &Path, from: &str, to: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    assert_eq!(text.matches(from).count(), 1, "{}: {from}", path.display());
    std::fs::write(path, text.replace(from, to)).unwrap();
}

/// It refuses with `code`, says `why` and prints no value.
fn refuses(ran: &Ran, code: &str, why: &str) {
    assert_ne!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.code(), code, "{}", ran.line);
    assert_eq!(ran.payload(), &Value::Null);
    let what = ran.text("refusal.what").unwrap();
    assert!(what.contains(why), "{what}");
}

#[test]
fn a_changed_pack_shows_nothing() {
    let root = new_root("digit");
    let at = root.to_str().unwrap();
    let ask = |property| query(&["--property", property, "--root", at]);
    let honest = ask("bulk_density");
    assert_eq!(honest.exit, 0, "{}", honest.line);

    // One digit of one density.
    let pack = root.join("data/chemdb").join(PCM);
    let table = pack.join("properties.tsv");
    let digest = |path: &Path| document_hash(std::fs::read(path).unwrap()).to_hex();
    let before = digest(&table);
    edit(&table, "\tbulk_density\t103.0\t", "\tbulk_density\t108.0\t");
    let changed = ask("bulk_density");
    refuses(
        &changed,
        changed.code(),
        "does not match its recorded digest",
    );
    // Other properties of the same corpus are not shown either.
    assert_ne!(ask("gel_content").exit, 0);

    // The same digit, with every recorded digest made to fit. Only the compiled pack still has the old value.
    edit(&pack.join("COMPOSITE"), &before, &digest(&table));
    let chemdb = root.join("data/chemdb");
    let corpus = SealedCorpus::scan(&chemdb, Partition::Root).unwrap();
    corpus.write_seal_file().unwrap();
    refuses(
        &ask("bulk_density"),
        "FCHEM-DATA-PACK-RULE",
        "does not compile to the sealed pack",
    );
}

#[test]
fn a_pack_that_may_not_be_published_shows_nothing() {
    let root = new_root("rights");
    let at = root.to_str().unwrap();
    let path = root.join(RIGHTS_DIR).join(format!("{PCM}.toml"));
    let record = RightsRecord::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let mut grants = record.grants;
    grants.get_mut(&Purpose::Publish).unwrap().allowed = false;
    let denied = RightsRecord::build(RightsRecordDraft {
        subject: record.subject,
        grants,
        provisional: record.provisional,
        basis: record.basis,
        jurisdiction: record.jurisdiction,
        expiry: record.expiry,
        attribution: record.attribution,
        inherits_from: record.inherits_from,
        evidence: record.evidence,
        rationale: record.rationale,
        signed_by: record.signed_by,
    })
    .unwrap();
    std::fs::write(&path, denied.encode()).unwrap();
    refuses(
        &query(&["--property", "bulk_density", "--root", at]),
        "FCHEM-DATA-RIGHTS-PURPOSE",
        "does not allow Publish",
    );
    // Another pack is still allowed when it is named.
    let other = ["--pack", "fchem-pcm-polym13121987", "--root", at];
    assert_eq!(query(&other).exit, 0);
}

#[test]
fn a_question_that_no_pack_answers_is_refused() {
    const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";
    refuses(
        &query(&["--property", "viscosity"]),
        USAGE,
        "no property name in any pack contains \"viscosity\"",
    );
    refuses(
        &query(&["--property", "viscosity", "--pack", PCM]),
        USAGE,
        "no property name in fchem-pcm-ma11101896 contains \"viscosity\"",
    );
    refuses(&query(&["viscosity"]), USAGE, "unexpected argument");
    refuses(&query(&["--property"]), USAGE, "needs a value");
    refuses(
        &query(&["--pack", PCM, "--pack", PCM]),
        USAGE,
        "is given twice",
    );
    let unknown = query(&["--pack", "fchem-pcm-nowhere"]);
    refuses(&unknown, unknown.code(), "fchem-pcm-nowhere");
}

/// fc-bd-001-xeapp: an id with a digit missing was answered with advice for the curator who seals a pack.
#[test]
fn a_mistyped_pack_id_names_the_sealed_one() {
    const TYPED: &str = "fchem-pcm-ma1110189";
    const LISTS: &str = "Run `fchem pack verify` to list the sealed packs.";
    let near = format!("Did you mean {PCM}?");
    let inspect: &[&str] = &["pack", "inspect"];
    let rights: &[&str] = &["pack", "rights"];
    for (verb, what, far) in [
        (inspect, "is not sealed in data/chemdb", LISTS),
        (
            &["catalog", "query", "--pack"],
            "is not sealed in data/chemdb",
            LISTS,
        ),
        (
            rights,
            "has no RightsRecord",
            "The files in data/chemreg/rights are named for the artefacts that have a record. A new artefact needs a two-curator record there.",
        ),
    ] {
        for (id, fix) in [(TYPED, near.as_str()), ("nothing-here", far)] {
            let ran = fchem(&[verb, &[id]].concat());
            assert_eq!(ran.exit, 2, "{}", ran.line);
            refuses(&ran, ran.code(), what);
            assert!(ran.text("refusal.what").unwrap().contains(id));
            assert_eq!(ran.text("refusal.fix"), Some(fix), "{verb:?} {id}");
            assert_valid(&[ran.line]);
        }
        let sealed = fchem(&[verb, &[PCM]].concat());
        assert_eq!(sealed.exit, 0, "{}", sealed.line);
    }
    let code = |verb: &[&str]| fchem(&[verb, &[TYPED]].concat()).code().to_owned();
    assert_eq!(code(inspect), "FCHEM-DATA-PACK-RULE");
}
