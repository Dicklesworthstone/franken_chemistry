//! G-VV-CGR-07, non-deletion and contract shrink (plan §48.10, D21; BD-060.06): PD-58, a deleted gate id, fails for the
//! right reason against the base tree, and the honest control (a replaced claims row kept with `superseded_by`, and a
//! mis-declared gate corrected in place) passes.
//!
//! The library half injects base and candidate trees built from the real registers. The CLI half writes both trees
//! under `CARGO_TARGET_TMPDIR` and runs `cargo xtask check-non-deletion --base-dir` (no git: the `--base REV` arm is
//! local-only), validating the §56.0 line per registry and contract it writes. What green does not prove: that the
//! committed tree has deleted nothing since HEAD (the local run does that).

mod ratchet_support;

use std::collections::BTreeSet;
use std::time::Instant;

use ratchet_support::{
    Tree, add_claims_row, case_line, claims_row_spans, cli, js, scratch, seed_tree, swap,
    write_log, write_tree,
};
use xtask::journey::b3::digest;
use xtask::ratchet::non_deletion::check_non_deletion;

const GATES: &str = "crates/fchem-vv/registers/gates.txt";
const CLAIMS: &str = "fchem-claims.json";

/// PD-58: the G-VV-CGR-07 line deleted from the closed gate register.
fn planted_pd58(t: &Tree) -> Tree {
    let mut now = t.clone();
    let line = t[GATES]
        .lines()
        .find(|l| l.starts_with("G-VV-CGR-07"))
        .expect("CGR-07 line")
        .to_owned();
    now.insert(
        GATES.to_owned(),
        swap(&t[GATES], &format!("\n{line}\n"), "\n"),
    );
    now
}

/// Honest: claims row 0 replaced by a new row and kept with `superseded_by`; a gate's kind corrected in place.
fn honest_supersede(t: &Tree) -> Tree {
    let mut now = t.clone();
    let added = add_claims_row(&t[CLAIMS], "sr0-ciaaw-pack-v2");
    let (s, e) = claims_row_spans(&added)[1];
    let row = swap(
        &added[s..e],
        "\"superseded_by\": null",
        "\"superseded_by\": {\"subject_family\": \"elements\", \"numerical_image\": \"sr0-ciaaw-pack-v2\", \"qoi\": \"standard-atomic-weight-interval\"}",
    );
    now.insert(
        CLAIMS.to_owned(),
        format!("{}{row}{}", &added[..s], &added[e..]),
    );
    let line = t[GATES]
        .lines()
        .find(|l| l.starts_with("G-VV-CGR-08"))
        .expect("CGR-08 line")
        .to_owned();
    now.insert(
        GATES.to_owned(),
        swap(
            &t[GATES],
            &format!("\n{line}\n"),
            "\nG-VV-CGR-08 DeterministicInvariant\n",
        ),
    );
    now
}

#[test]
fn cgr_07_planted_pd58_deleted_gate_id_fails() {
    let t = seed_tree();
    let v = check_non_deletion(&t, &planted_pd58(&t), "base");
    let rules: BTreeSet<(&str, &str)> =
        v.findings().map(|f| (f.rule, f.subject.as_str())).collect();
    assert_eq!(rules, BTreeSet::from([("cgr-07/id-deleted", GATES)]));
    let r = v
        .registries
        .iter()
        .find(|r| r.path == GATES)
        .expect("gates");
    assert_eq!(r.removed, vec!["G-VV-CGR-07".to_owned()]);
}

#[test]
fn cgr_07_honest_superseded_row_and_corrected_gate_pass() {
    let t = seed_tree();
    let v = check_non_deletion(&t, &honest_supersede(&t), "base");
    let fs: Vec<String> = v.findings().map(ToString::to_string).collect();
    assert!(fs.is_empty(), "{fs:#?}");
    let claims = v
        .registries
        .iter()
        .find(|r| r.path == CLAIMS)
        .expect("claims");
    assert!(
        claims.now_ids > claims.base_ids,
        "the replacement row is added, the superseded row kept"
    );
}

#[test]
fn cgr_07_cli_runs_both_arms_on_disk_and_logs_each_registry_and_contract() {
    let base = seed_tree();
    let mut lines = Vec::new();
    for (arm, now, honest) in [
        ("pd58-planted", planted_pd58(&base), false),
        ("pd58-honest", honest_supersede(&base), true),
    ] {
        let started = Instant::now();
        let dir = scratch(&format!("cgr07-{arm}"));
        let (bd, nd) = (dir.join("base"), dir.join("candidate"));
        write_tree(&bd, &base);
        write_tree(&nd, &now);
        let log = dir.join("cgr07.jsonl");
        let (code, out, err) = cli(&[
            "check-non-deletion",
            "--workspace-root",
            nd.to_str().expect("utf-8"),
            "--base-dir",
            bd.to_str().expect("utf-8"),
            "--log",
            log.to_str().expect("utf-8"),
        ]);
        let all = format!("{out}{err}");
        assert_eq!(code == 0, honest, "{arm}: exit {code}\n{out}\n{err}");
        if !honest {
            assert!(
                all.contains("[cgr-07/id-deleted] crates/fchem-vv/registers/gates.txt"),
                "{arm}:\n{all}"
            );
            assert!(
                all.contains("G-VV-CGR-07"),
                "{arm}: the removed id is named\n{out}"
            );
        }
        let text = std::fs::read_to_string(&log).expect("log written");
        ratchet_support::assert_log_valid(&log, arm);
        let stages: BTreeSet<String> = text
            .lines()
            .filter_map(|l| l.split("\"stage\":\"").nth(1))
            .filter_map(|s| s.split('"').next())
            .map(str::to_owned)
            .collect();
        for p in [
            GATES,
            CLAIMS,
            "registries/fixture_rows.toml",
            "crates/fchem-demo/CONTRACT.md",
        ] {
            assert!(
                stages.contains(&format!("cgr-07/{p}")),
                "{arm}: no line for {p}: {stages:?}"
            );
        }
        let gate_line = text
            .lines()
            .find(|l| l.contains(&format!("\"stage\":\"cgr-07/{GATES}\"")))
            .expect("gates line");
        assert_eq!(
            gate_line.contains("\"outcome\":\"FAIL\""),
            !honest,
            "{arm}: {gate_line}"
        );
        let tree_digest: String = now
            .iter()
            .map(|(k, t)| format!("{k}={}\n", digest(t.as_bytes())))
            .collect();
        lines.push(case_line(
            "BD-060.06",
            &format!("cgr-07/{arm}"),
            started,
            code == 0,
            &[
                ("candidate_tree", tree_digest.as_bytes()),
                ("cli_log", text.as_bytes()),
            ],
            &[
                ("expected", js(if honest { "PASS" } else { "FAIL" })),
                (
                    "reason",
                    if honest {
                        "null".to_owned()
                    } else {
                        js("cgr-07/id-deleted")
                    },
                ),
            ],
        ));
    }
    write_log("cgr_07.jsonl", &lines);
}

mod null_support;

#[test]
fn fw60_null_non_deletion() {
    let base = seed_tree();
    let mut now = honest_supersede(&base);
    let original = now[CLAIMS].clone();
    let expected = xtask::check_chem_claims::model::Registry::parse(&original).expect("claims");
    null_support::check(
        "G-VV-CGR-07",
        include_bytes!("cgr_07.rs"),
        &original,
        |i| null_support::json(&original, i),
        |text| {
            now.insert(CLAIMS.to_owned(), text.to_owned());
            let v = check_non_deletion(&base, &now, "base");
            v.findings().next().is_none()
                && v.registries
                    .iter()
                    .any(|r| r.path == CLAIMS && r.now_ids > r.base_ids)
                && xtask::check_chem_claims::model::Registry::parse(text)
                    .is_ok_and(|r| r == expected)
        },
    );
}
