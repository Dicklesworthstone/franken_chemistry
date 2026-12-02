#![forbid(unsafe_code)]
//! BD-059.07, CGR-02 manifest parity over `chem-v1.tsv` and rule 10: the kitchen header verbatim, unique `chem-*` case
//! ids, closed status and partition values, absence rows `not-applicable`, value-bearing rows complete, at least 25 %
//! hold-out per property family (exact integer comparison), every `vvreg:chem-*` reference resolving, and a seeded
//! row-order property. One §56.0 line per family and reference case (`bead` BD-059.07).
//!
//! What green does NOT prove: B5's stricter cohort rules, that a hold-out row is sealed from the agents fitting against
//! the corpus, or that a reference value is right; and the committed manifest holds no rows yet (corpus rows are
//! BD-166's), so its hold-out fraction is reported undecided, never passed.

mod chem_claims_support;

use std::collections::BTreeSet;
use std::time::Instant;

use chem_claims_support::{
    CASES, Rng, base_seed, d, details, line, live_context, log, seed_registry, seed_row,
};
use xtask::check_chem_claims::check::{self, read_corpus};
use xtask::check_chem_claims::manifest::{KITCHEN_HEADER, check_manifest};
use xtask::check_chem_claims::model::{Evidence, EvidenceKind};

const SEED: u64 = 0x5eed_0059_0007;
const TOUCH: &str = "touch/wk-pcm-composite-contact-transient/contact-temperature";

/// A parity case: name, manifest text, and the expected (check, subject) finding or none.
type Case<'a> = (&'a str, String, Option<(&'a str, &'a str)>);

fn value(id: &str, family: &str, partition: &str) -> String {
    format!(
        "1\t{id}\t{family}\tL1\tdensity\t998.2\t+-0.1\trho\tsrc:handbook\tCC-BY-4.0\tretained\tactive\t{partition}"
    )
}

fn absence(id: &str, family: &str, partition: &str) -> String {
    format!("1\t{id}\t{family}\tabsence\tnone\t-\t-\t-\t-\t-\t-\tabsent-hunt\t{partition}")
}

fn manifest(rows: &[String]) -> String {
    let mut s = format!("{KITCHEN_HEADER}\n");
    for r in rows {
        s.push_str(r);
        s.push('\n');
    }
    s
}

fn checks(text: &str) -> BTreeSet<(String, String)> {
    check_manifest(text)
        .findings
        .into_iter()
        .map(|f| (f.check.to_owned(), f.subject))
        .collect()
}

#[test]
fn cgr_02_parity_header_ids_partitions_and_the_holdout_fraction_per_family() {
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let quarter: Vec<String> = vec![
        value("chem-a1", "density", "oracle-public"),
        value("chem-a2", "density", "oracle-public"),
        value("chem-a3", "density", "oracle-public"),
        value("chem-a4", "density", "holdout-locked"),
    ];
    let mut fifth = quarter.clone();
    fifth.push(value("chem-a5", "density", "oracle-public"));
    let cases: Vec<Case> = vec![
        ("honest-quarter", manifest(&quarter), None),
        (
            "pd53-below-quarter",
            manifest(&fifth),
            Some(("holdout-fraction", "density")),
        ),
        (
            "header-drift",
            manifest(&quarter).replacen("partition", "split", 1),
            Some(("header", "chem-v1.tsv")),
        ),
        (
            "duplicate-id",
            manifest(
                &[
                    quarter.clone(),
                    vec![value("chem-a1", "density", "holdout-locked")],
                ]
                .concat(),
            ),
            Some(("duplicate-id", "chem-a1")),
        ),
        (
            "non-chem-id",
            manifest(
                &[
                    quarter.clone(),
                    vec![value("kitchen-a9", "density", "holdout-locked")],
                ]
                .concat(),
            ),
            Some(("row", "chem-v1.tsv:L6")),
        ),
        (
            "absence-partitioned",
            manifest(
                &[
                    quarter.clone(),
                    vec![absence("chem-z1", "tg", "oracle-public")],
                ]
                .concat(),
            ),
            Some(("row", "chem-z1")),
        ),
        (
            "non-finite-value",
            manifest(
                &[
                    quarter.clone(),
                    vec![value("chem-a6", "density", "holdout-locked").replace("998.2", "inf")],
                ]
                .concat(),
            ),
            Some(("row", "chem-a6")),
        ),
        (
            "open-partition",
            manifest(&[quarter.clone(), vec![value("chem-a7", "density", "train")]].concat()),
            Some(("row", "chem-a7")),
        ),
    ];
    for (name, text, want) in cases {
        let t = Instant::now();
        let got = checks(&text);
        let ok = match want {
            None => got.is_empty(),
            Some((c, s)) => got.contains(&(c.to_owned(), s.to_owned())),
        };
        if !ok {
            fail.push(format!("{name}: expected {want:?}, observed {got:?}"));
        }
        lines.push(line(
            "BD-059.07",
            &format!("cgr-02/parity/{name}"),
            &[("manifest", d(&text))],
            ok,
            t,
        ));
    }
    // A family with only absence rows, and an empty manifest: the fraction is undecided, never a pass or a finding.
    let t = Instant::now();
    let m = check_manifest(&manifest(&[absence("chem-z1", "tg", "not-applicable")]));
    let empty = check_manifest(&manifest(&[]));
    let ok = m.findings.is_empty()
        && m.families.get("tg").is_some_and(|f| f.passes().is_none())
        && !m.fraction_decided()
        && empty.findings.is_empty()
        && !empty.fraction_decided();
    if !ok {
        fail.push(format!("undecided: {m:?} / {empty:?}"));
    }
    lines.push(line(
        "BD-059.07",
        "cgr-02/parity/undecided-fraction",
        &[("family", d("tg"))],
        ok,
        t,
    ));
    log("bd059_07_parity.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn cgr_02_references_resolve_into_case_ids_and_the_corpus_reader_reads_kitchen_rows() {
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let text = manifest(&[value("chem-a1", "density", "holdout-locked")]);
    let mut ctx = live_context();
    ctx.manifest = Some(check_manifest(&text));
    ctx.corpus = Some(read_corpus(&text));
    let t = Instant::now();
    let ids_ok = ctx.corpus.as_ref() == Some(&BTreeSet::from(["vvreg:chem-a1".to_owned()]))
        && read_corpus("vvreg:chem-legacy\tx\n")
            == BTreeSet::from(["vvreg:chem-legacy".to_owned()]);
    for (name, field, reference, resolves) in [
        ("corpus-ref-known", "corpus_refs", "vvreg:chem-a1", true),
        ("corpus-ref-unknown", "corpus_refs", "vvreg:chem-zz", false),
        ("evidence-ref-known", "evidence", "vvreg:chem-a1", true),
        ("evidence-ref-unknown", "evidence", "vvreg:chem-zz", false),
    ] {
        let t = Instant::now();
        let mut r = seed_row(TOUCH);
        let rule = if field == "corpus_refs" {
            r.corpus_refs.insert(reference.into());
            "rule-10"
        } else {
            r.evidence.push(Evidence {
                kind: EvidenceKind::Vvreg,
                reference: reference.into(),
            });
            "cgr-02"
        };
        let got = details(&ctx, r, rule);
        let ok = got.is_empty() == resolves;
        if !ok {
            fail.push(format!("{name}: resolves {resolves}, observed {got:?}"));
        }
        lines.push(line(
            "BD-059.07",
            &format!("cgr-02/reference/{name}"),
            &[("ref", d(reference))],
            ok,
            t,
        ));
    }
    if !ids_ok {
        fail.push(format!("corpus reader: {:?}", ctx.corpus));
    }
    lines.push(line(
        "BD-059.07",
        "cgr-02/reference/corpus-reader",
        &[("manifest", d(&text))],
        ids_ok,
        t,
    ));
    // The committed manifest: the kitchen header and no rows, so no finding and an undecided fraction.
    let t = Instant::now();
    let live = check::check(&seed_registry(), "b3:x", &live_context());
    let ok = !live.has_rule("cgr-02")
        && live
            .undecided
            .iter()
            .any(|(r, s, _)| *r == "cgr-02" && s == "chem-v1.tsv");
    if !ok {
        fail.push(format!("committed manifest: {live}"));
    }
    lines.push(line(
        "BD-059.07",
        "cgr-02/committed-manifest",
        &[("registry", d("seed"))],
        ok,
        t,
    ));
    log("bd059_07_references.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn cgr_02_property_row_order_never_changes_the_verdict() {
    let seed = base_seed(SEED);
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let families = ["density", "tg", "modulus", "enthalpy"];
    let partitions = ["oracle-public", "holdout-locked"];
    for case in 0..CASES {
        let t = Instant::now();
        let mut rng = Rng(seed ^ case.wrapping_mul(0x3c6e_f372));
        let n = 1 + rng.below(12);
        let mut rows: Vec<String> = (0..n)
            .map(|i| {
                let id = format!("chem-p{i}");
                let fam = rng.pick(&families);
                if rng.below(5) == 0 {
                    absence(&id, fam, "not-applicable")
                } else {
                    value(&id, fam, rng.pick(&partitions))
                }
            })
            .collect();
        let before = check_manifest(&manifest(&rows));
        rng.shuffle(&mut rows);
        let after = check_manifest(&manifest(&rows));
        let set = |m: &xtask::check_chem_claims::manifest::Manifest| {
            m.findings
                .iter()
                .map(|f| (f.check, f.subject.clone(), f.detail.clone()))
                .collect::<BTreeSet<_>>()
        };
        let ok = set(&before) == set(&after)
            && before.families == after.families
            && before.vvreg_ids() == after.vvreg_ids();
        if !ok {
            fail.push(format!("seed {seed} case {case}: {before:?} vs {after:?}"));
        }
        lines.push(line(
            "BD-059.07",
            "cgr-02/property-row-order",
            &[
                ("seed", format!("seed:{seed}")),
                ("manifest", d(&rows.join("\n"))),
            ],
            ok,
            t,
        ));
    }
    log("bd059_07_row_order.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}
