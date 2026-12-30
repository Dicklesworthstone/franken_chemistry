//! FW-76.09: `fchem catalog query` prints the sealed measurements, all of them, and nothing from a pack that changed.
//!
//! `docs/rigor/citations/numbers.json` is the other side of the comparison. `planning/tools/check_cited_numbers.py`
//! wrote it from the tables of the articles, and it holds one entry for each sealed value.
#![forbid(unsafe_code)]

mod common;
mod run;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use fchem_cli::json::{self, Value};
use fchem_elements::codec::document_hash;
use fchem_packs::rights::types::RightsRecordDraft;
use fchem_packs::rights::{Purpose, PurposeScope, RIGHTS_DIR, RightsRecord};
use fchem_packs::seal::{Partition, SealedCorpus};
use run::{Ran, assert_valid, fchem};

const PCM: &str = "fchem-pcm-ma11101896";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn query(args: &[&str]) -> Ran {
    fchem(&[&["catalog", "query"], args].concat())
}

fn table(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(["catalog", "query"])
        .args(args)
        .args(["--format", "table"])
        .current_dir(repository())
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && err.is_empty(), "{args:?}: {err}");
    String::from_utf8(out.stdout).unwrap()
}

fn measurements(ran: &Ran) -> &[Value] {
    ran.payload()
        .get("measurements")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("no measurements: {}", ran.line))
}

fn arr<'a>(ran: &'a Ran, key: &str) -> &'a [Value] {
    ran.payload().get(key).unwrap().as_array().unwrap()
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

    // The same digit, with the recorded digest made to fit. Only the compiled pack still has the old value, so the corpus
    // cannot be sealed again either.
    edit(&pack.join("COMPOSITE"), &before, &digest(&table));
    let reason = "source does not reproduce the declared pack";
    let chemdb = root.join("data/chemdb");
    let unsealed = SealedCorpus::scan(&chemdb, Partition::Root).unwrap_err();
    assert!(unsealed.reason.contains(reason), "{}", unsealed.reason);
    refuses(&ask("bulk_density"), "FCHEM-DATA-PACK-RULE", reason);
}

fn set_publish(root: &Path, allowed: bool, scope: PurposeScope) {
    let path = root.join(RIGHTS_DIR).join(format!("{PCM}.toml"));
    let record = RightsRecord::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let mut grants = record.grants;
    let grant = grants.get_mut(&Purpose::Publish).unwrap();
    grant.allowed = allowed;
    grant.scope = scope;
    let revised = RightsRecord::build(RightsRecordDraft {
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
    std::fs::write(&path, revised.encode()).unwrap();
}

#[test]
fn a_pack_that_may_not_be_published_shows_nothing() {
    let root = new_root("rights");
    let at = root.to_str().unwrap();
    set_publish(&root, false, PurposeScope::AnyUse);
    refuses(
        &query(&["--property", "bulk_density", "--root", at]),
        "FCHEM-DATA-RIGHTS-PURPOSE",
        "does not allow Publish",
    );
    // Another pack is still allowed when it is named.
    let other = ["--pack", "fchem-pcm-polym13121987", "--root", at];
    assert_eq!(query(&other).exit, 0);
}

/// fc-bd-001-0f1r7: `--property "thermal conductivity"` was refused, because the names join their words with `_`.
#[test]
fn words_of_a_property_name_may_be_joined_by_a_space_or_a_hyphen() {
    let joined = query(&["--property", "thermal_conductivity"]);
    assert_eq!(joined.exit, 0, "{}", joined.line);
    let expected = printed(measurements(&joined));
    assert!(!expected.is_empty(), "{}", joined.line);
    for typed in ["thermal conductivity", "Thermal-Conductivity"] {
        let ran = query(&["--property", typed]);
        assert_eq!(ran.exit, 0, "{typed}: {}", ran.line);
        assert_eq!(printed(measurements(&ran)), expected, "{typed}");
    }
}

#[test]
fn scoped_publication_cannot_supply_an_unrestricted_catalogue() {
    let root = new_root("scoped");
    let at = root.to_str().unwrap();
    let all = ["--property", "bulk_density", "--root", at];
    for scope in [
        PurposeScope::Named("fixture-only".into()),
        PurposeScope::InternalOnly,
        PurposeScope::NonCommercialOnly,
    ] {
        set_publish(&root, true, scope);
        for request in [&all, &["--pack", PCM, "--root", at]] {
            refuses(
                &query(request),
                "FCHEM-DATA-RIGHTS-PURPOSE",
                "unrestricted query",
            );
        }
    }
    set_publish(&root, true, PurposeScope::AnyUse);
    assert_eq!(query(&all).exit, 0);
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

/// Independent FW-50 staging check: emitted `IndirectUnderModel` `(pack, property, sample)` keys.
fn staged_modeled() -> BTreeSet<(String, String, String)> {
    let mut out = BTreeSet::new();
    for pack in [
        PCM,
        "fchem-pcm-polym13121987",
        "fchem-pu-polym13081255",
        "fchem-pu-ijms23147904",
    ] {
        let path = repository()
            .join("docs/delivery/FW-50/staged-packs")
            .join(pack)
            .join("provenance_ext.json");
        let doc = Value::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        for claim in doc.get("claims").unwrap().as_array().unwrap() {
            let prop = text(claim, "property");
            if text(claim, "origin_tag") == "IndirectUnderModel"
                && prop != "specific_heat_capacity_apparent_melting"
            {
                let sample = text(claim, "claim_id").rsplit_once('.').unwrap().0;
                assert!(out.insert((pack.to_owned(), prop.to_owned(), sample.to_owned())));
            }
        }
    }
    out
}

#[test]
fn fw50_model_derived_rows_are_distinguished_from_direct_and_pcm_reference() {
    const EQ4: &str = "Eq. 4 DSC enthalpy ratio";
    const DMA1: &str = "affine elasticity at 1 Hz";
    const DMA10: &str = "affine elasticity at 10 Hz";
    const FLORY: &str = "Flory-Rehner in toluene at 295 K";
    let uint = |v: Option<&Value>| match v {
        Some(Value::Number(s)) => s.parse::<usize>().ok(),
        _ => None,
    };

    let all = query(&["--property", ""]);
    let summary = query(&[]);
    let eq4 = query(&["--property", "pcm_mass_fraction_dsc_eq4"]);
    let dma = query(&[
        "--pack",
        "fchem-pu-polym13081255",
        "--property",
        "crosslink_density_dma_affine",
    ]);
    let supur = query(&[
        "--pack",
        "fchem-pu-ijms23147904",
        "--property",
        "Crosslink_DENSITY",
    ]);
    let thermal = query(&["--property", "thermal_conductivity"]);
    let pe = query(&["--pack", "fchem-pcm-polym13121987", "--property", ""]);
    for ran in [&all, &summary, &eq4, &dma, &supur, &thermal, &pe] {
        assert_eq!(ran.exit, 0, "{}", ran.line);
        assert!(!ran.line.contains("Validated"), "{}", ran.line);
    }

    // All 28 FW-50 IndirectUnderModel identities match staged provenance 1-to-1; excluded cp stays refused.
    let (mut actual, mut labels) = (BTreeSet::new(), BTreeSet::new());
    for row in measurements(&all) {
        match row.get("model").expect("mixed query carries model") {
            Value::Text(basis) => {
                labels.insert(basis.as_str());
                assert!(actual.insert((
                    text(row, "pack").to_owned(),
                    text(row, "property").to_owned(),
                    text(row, "sample").to_owned()
                )));
            }
            Value::Null => {}
            other => panic!("unexpected model {other:?}"),
        }
    }
    assert_eq!(actual.len(), 28);
    assert_eq!(actual, staged_modeled());
    assert_eq!(labels, BTreeSet::from([EQ4, DMA1, DMA10, FLORY]));
    refuses(
        &query(&["--property", "specific_heat_capacity_apparent_melting"]),
        "FCHEM-IO-SCHEMA-INVALID",
        "specific_heat_capacity_apparent_melting",
    );

    // PCM control under the same property key, plus 1 Hz / 10 Hz DMA and Flory-Rehner separation.
    let eq4_rows = measurements(&eq4);
    assert_eq!(eq4_rows.len(), 6);
    assert_eq!(
        eq4_rows
            .iter()
            .filter(|r| r.get("model").and_then(Value::as_str) == Some(EQ4))
            .count(),
        5
    );
    let pcm = eq4_rows
        .iter()
        .find(|r| r.get("model") == Some(&Value::Null))
        .unwrap();
    assert_eq!(
        (
            text(pcm, "sample"),
            number(pcm.get("value")),
            pcm.get("plus_minus")
        ),
        ("PCM", Some(1.0), Some(&Value::Null))
    );
    assert_eq!(measurements(&dma).len(), 5);
    assert!(
        measurements(&dma)
            .iter()
            .all(|r| text(r, "sample") != "D1" && text(r, "model") == DMA1)
    );
    let supur1: BTreeMap<&str, (&str, f64)> = measurements(&supur)
        .iter()
        .filter(|r| text(r, "sample") == "SUPUR-1")
        .map(|r| {
            (
                text(r, "property"),
                (text(r, "model"), number(r.get("value")).unwrap()),
            )
        })
        .collect();
    assert_eq!(
        supur1.get("crosslink_density_dma_10Hz_affine"),
        Some(&(DMA10, 3900.0))
    );
    assert_eq!(
        supur1.get("crosslink_density_flory_rehner_toluene"),
        Some(&(FLORY, 2200.0))
    );

    // Summary counts/labels, scope limitation, and unaltered ordinary queries.
    let props = arr(&summary, "properties");
    assert_eq!(
        props
            .iter()
            .map(|g| uint(g.get("model_values")).unwrap())
            .sum::<usize>(),
        28
    );
    let eq4_g = props
        .iter()
        .find(|g| text(g, "property") == "pcm_mass_fraction_dsc_eq4")
        .unwrap();
    assert_eq!(
        (uint(eq4_g.get("values")), uint(eq4_g.get("model_values"))),
        (Some(6), Some(5))
    );
    assert_eq!(
        eq4_g.get("models"),
        Some(&Value::Array(vec![Value::Text(EQ4.to_owned())]))
    );
    let therm_g = props
        .iter()
        .find(|g| text(g, "property") == "thermal_conductivity_kd2pro")
        .unwrap();
    assert_eq!(
        (uint(therm_g.get("model_values")), therm_g.get("models")),
        (Some(0), Some(&Value::Array(Vec::new())))
    );
    let limits = arr(&eq4, "limitations");
    assert!(limits.len() == 4 && limits[3].as_str().unwrap().contains("carry no admission"));
    for plain in [&thermal, &pe] {
        assert!(
            arr(plain, "properties")
                .iter()
                .all(|g| g.get("model_values").is_none() && g.get("models").is_none())
        );
        assert!(measurements(plain).iter().all(|r| r.get("model").is_none()));
        assert_eq!(arr(plain, "limitations").len(), 3);
    }

    // Human table output: aligned, marks modeled rows, preserves unflagged PCM and thermal queries.
    let eq4_t = table(&["--property", "pcm_mass_fraction_dsc_eq4"]);
    assert!(!eq4_t.contains("measurements[0].") && !eq4_t.contains("Validated"));
    assert!(eq4_t.contains("model_values") && eq4_t.contains("carry no admission"));
    let lines: Vec<&str> = eq4_t
        .lines()
        .filter(|l| l.contains("DSC_PerkinElmer_Diamond_5K_per_min"))
        .collect();
    assert_eq!(lines.len(), 6, "{eq4_t}");
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.contains("PUF-") && l.contains(EQ4))
            .count(),
        5
    );
    let pcm_line = lines.iter().find(|l| !l.contains("PUF-")).unwrap();
    assert!(
        pcm_line.contains(" PCM ") && !pcm_line.contains(EQ4) && pcm_line.ends_with("not given")
    );
    let supur_t = table(&[
        "--pack",
        "fchem-pu-ijms23147904",
        "--property",
        "Crosslink_DENSITY",
    ]);
    assert!(
        !supur_t.contains("measurements[0].") && supur_t.contains(DMA10) && supur_t.contains(FLORY)
    );
    let sum_t = table(&[]);
    assert!(
        !sum_t.contains("properties[0].")
            && [EQ4, DMA1, DMA10, FLORY].iter().all(|m| sum_t.contains(m))
    );
    assert!(!table(&["--property", "thermal_conductivity"]).contains("model_values"));

    assert_valid(&[
        all.line,
        summary.line,
        eq4.line,
        dma.line,
        supur.line,
        thermal.line,
        pe.line,
    ]);
}

#[test]
fn detached_sealed_identity_is_not_classified_by_name() {
    let digest = |p: &Path| document_hash(std::fs::read(p).unwrap()).to_hex();
    let root = new_root("detached-prov");
    let at = root.to_str().unwrap();
    let pack = root.join("data/chemdb").join(PCM);
    let prov = pack.join("provenance_ext.bin");
    let old = digest(&prov);
    // Keep pack_id, pack.bin and properties.tsv identical, change provenance_ext and reseal.
    edit(
        &prov,
        "b3:2a19a2f4e24fc5e69270d804331b8728e013a4521145232072febe87411cba20",
        "b3:3a19a2f4e24fc5e69270d804331b8728e013a4521145232072febe87411cba20",
    );
    edit(&pack.join("COMPOSITE"), &old, &digest(&prov));
    SealedCorpus::scan(&root.join("data/chemdb"), Partition::Root)
        .unwrap()
        .write_seal_file()
        .unwrap();

    let args = [
        "--pack",
        PCM,
        "--property",
        "pcm_mass_fraction_dsc_eq4",
        "--root",
        at,
    ];
    let ran = query(&args);
    assert_eq!((ran.exit, measurements(&ran).len()), (0, 6), "{}", ran.line);
    assert!(measurements(&ran).iter().all(|r| r.get("model").is_none()));
    let group = &arr(&ran, "properties")[0];
    assert!(group.get("model_values").is_none() && group.get("models").is_none());
    assert_eq!(arr(&ran, "limitations").len(), 3);
    assert!(!table(&args).contains("Eq. 4 DSC enthalpy ratio"));
    assert_valid(&[ran.line]);
}

/// fc-bd-001-kgnfu: a date in another format was refused as a missing right, with exit 2.
#[test]
fn a_date_that_does_not_parse_is_a_usage_error() {
    for date in ["25/12/2026", "2026-12-5", "2026-02-30"] {
        let ran = fchem(&["pack", "rights", PCM, "--date", date]);
        assert_eq!(ran.exit, 1, "{}", ran.line);
        assert_eq!(ran.code(), "FCHEM-IO-SCHEMA-INVALID", "{}", ran.line);
        let what = ran.text("refusal.what").unwrap();
        assert!(
            what.starts_with("--date: ") && what.contains(date),
            "{what}"
        );
        assert_eq!(
            ran.text("refusal.fix"),
            Some("Write the date as YYYY-MM-DD, such as 2026-12-25.")
        );
        assert_valid(&[ran.line]);
    }
    let dated = fchem(&["pack", "rights", PCM, "--date", "2026-12-25"]);
    assert_eq!(dated.exit, 0, "{}", dated.line);
    assert_eq!(dated.text("payload.as_of"), Some("2026-12-25"));
}
