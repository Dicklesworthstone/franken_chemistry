#![forbid(unsafe_code)]
//! G-VV-CGR-02, vv-manifest parity both ways (plan §48.10, OPEN-VV-06; BD-059.10). PD-53: a property family whose
//! hold-out fraction is below 25 % fails `check-chem-claims`; the honest manifest, the same family at exactly 25 %,
//! passes. Both run the binary over a manifest written under `CARGO_TARGET_TMPDIR` (`--corpus`), and each logs one
//! §56.0 line (`cgr-02/pd53/<planted|honest>`).
//!
//! What green does NOT prove: B5's stricter cohort rules, that a hold-out row is sealed from the agents fitting against
//! the corpus, or anything about the committed manifest, which holds no rows yet (its fraction is reported undecided).

mod chem_claims_support;

use std::process::Command;
use std::time::Instant;

use chem_claims_support::{claims_before_any_run, d, line, log, root, scratch, write};
use xtask::check_chem_claims::manifest::KITCHEN_HEADER;

fn manifest(oracle_public: usize, holdout: usize) -> String {
    let mut s = format!("{KITCHEN_HEADER}\n");
    for i in 0..oracle_public + holdout {
        let partition = if i < holdout {
            "holdout-locked"
        } else {
            "oracle-public"
        };
        s.push_str(&format!(
            "1\tchem-density-{i}\tdensity\tL1\tdensity\t998.2\t+-0.1\trho\tsrc:handbook\tCC-BY-4.0\tretained\tactive\t{partition}\n"
        ));
    }
    s
}

fn run(name: &str, text: &str) -> (Option<i32>, String) {
    let dir = scratch(name);
    write(&dir, "chem-v1.tsv", text);
    write(&dir, "fchem-claims.json", &claims_before_any_run());
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(root())
        .args(["check-chem-claims", "--no-base", "--claims"])
        .arg(dir.join("fchem-claims.json"))
        .arg("--corpus")
        .arg(dir.join("chem-v1.tsv"))
        .output()
        .expect("run xtask");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr),
    )
}

#[test]
fn cgr_02_planted_pd53_holdout_below_a_quarter_fails() {
    let t = Instant::now();
    let text = manifest(4, 1);
    let (code, out) = run("cgr02-pd53-planted", &text);
    let ok = code == Some(1)
        && out.contains("[cgr-02] density: holdout-fraction")
        && out.contains("1/5");
    log(
        "cgr_02_pd53_planted.jsonl",
        &[line(
            "BD-059.10",
            "cgr-02/pd53/planted",
            &[("manifest", d(&text))],
            ok,
            t,
        )],
    );
    assert!(ok, "PD-53 was not refused: {out}");
}

#[test]
fn cgr_02_honest_pd53_holdout_at_a_quarter_passes() {
    let t = Instant::now();
    let text = manifest(3, 1);
    let (code, out) = run("cgr02-pd53-honest", &text);
    let ok = code == Some(0) && !out.contains("[cgr-02]") && !out.contains("undecided [cgr-02]");
    log(
        "cgr_02_pd53_honest.jsonl",
        &[line(
            "BD-059.10",
            "cgr-02/pd53/honest",
            &[("manifest", d(&text))],
            ok,
            t,
        )],
    );
    assert!(ok, "the honest manifest did not pass: {out}");
}

mod null_support;

#[test]
fn fw60_null_holdout() {
    use xtask::check_chem_claims::manifest::check_manifest;

    // Eight rows give 8! orders while staying exactly on the 25% boundary.
    let original = manifest(6, 2);
    let expected = check_manifest(&original);
    let rows: Vec<_> = original.lines().skip(1).collect();
    null_support::check(
        "G-VV-CGR-02",
        include_bytes!("cgr_02.rs"),
        &original,
        |mut rank| {
            let mut order = rows.clone();
            for k in 0..order.len() {
                let choices = order.len() - k;
                order.swap(k, k + rank % choices);
                rank /= choices;
            }
            format!("{KITCHEN_HEADER}\n{}\n", order.join("\n"))
        },
        |text| {
            let m = check_manifest(text);
            m.findings.is_empty()
                && m.fraction_decided()
                && m.families == expected.families
                && m.vvreg_ids() == expected.vvreg_ids()
        },
    );
}
