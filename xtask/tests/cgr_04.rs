//! G-VV-CGR-04 both ways (BD-023.04; plan §48.10 CGR-04, PD-55): `cargo xtask check-color --rules no-promotion`
//! over a synthetic workspace whose rung (`fchem-rung-gc`, L2 in `registries/schedule.toml`) is numerical-only.
//! Planted: PD-55, a rung API returning an authority-bearing type (`fchem_admit::ClaimAdmissionHandle` inside an
//! `Option`), fails with the rule named. Honest: the same rung returning plain numbers passes, and `fchem-admit`
//! returning its own types is out of scope. The planted fixture is the honest one with one line changed.
//!
//! Each arm writes the CLI's §56.0 lines (`bead` BD-023.03, `stage` `no-promotion/<package>`) and one arm line
//! (`bead` BD-023.04, `stage` `cgr-04/<arm>`). What green does NOT prove: that a returned struct holds no authority
//! inside it, or anything about protocol kernels (no `fchem-protocol` yet).

mod color_support;

use std::time::Instant;

use color_support::{admit, finding_lines, fs_evidence, keep_log, krate, log_lines, workspace};
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;

const RUNG: &str = "//! An honest rung: numbers in, numbers out.
pub struct Fit {
    pub k: f64,
}

impl Fit {
    pub fn predict(&self, x: f64) -> Option<f64> {
        Some(self.k * x)
    }
}

pub fn energies(xs: &[f64]) -> Result<Vec<(f64, u32)>, String> {
    Ok(xs.iter().map(|x| (x * x, 1)).collect())
}

pub fn certify(_fit: &Fit) -> Option<f64> {
    None
}
";

fn arm(name: &str, rung: &str, honest: bool) -> (i32, Vec<String>) {
    let started = Instant::now();
    let root = workspace(
        &format!("cgr-04-{name}"),
        &[
            fs_evidence(),
            admit("crates/fchem-admit"),
            krate(
                "fchem-rung-gc",
                "crates/fchem-rung-gc",
                &["fchem-admit"],
                rung,
                &[],
            ),
        ],
    );
    let (code, out, err, log) = color_support::check_color(&root, "no-promotion");
    let findings = finding_lines(&format!("{out}{err}"));
    let mut lines = keep_log(&log, &format!("bd023_04_cgr_04_{name}_cli.jsonl"));
    assert!(
        lines
            .iter()
            .any(|l| l.contains("\"stage\":\"no-promotion/fchem-rung-gc\"")),
        "the rung is in scope by the schedule's L2 row"
    );
    let as_expected = (code == 0) == honest;
    lines.push(
        RunLine::check("BD-023.04", format!("cgr-04/{name}"), started)
            .input("src/lib.rs (fchem-rung-gc)", digest(rung.as_bytes()))
            .outcome(if as_expected { "PASS" } else { "FAIL" })
            .extra(
                "gate_verdict",
                format!("\"{}\"", if code == 0 { "pass" } else { "fail" }),
            )
            .extra("findings", format!("{}", findings.len()))
            .render()
            .expect("arm line"),
    );
    log_lines(&format!("bd023_04_cgr_04_{name}.jsonl"), &lines);
    (code, findings)
}

#[test]
fn cgr_04_planted_pd55_rung_api_returning_authority_type_fails() {
    let from = "pub fn certify(_fit: &Fit) -> Option<f64> {";
    assert_eq!(RUNG.matches(from).count(), 1);
    let rung = RUNG.replacen(
        from,
        "pub fn certify(_fit: &Fit) -> Option<fchem_admit::ClaimAdmissionHandle> {",
        1,
    );
    let (code, f) = arm("pd55", &rung, false);
    assert_eq!(code, 1);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].starts_with(
            "[cgr-04/no-promotion] fchem-rung-gc: `fchem_rung_gc::certify` returns authority-bearing \
             `fchem_admit::ClaimAdmissionHandle`"
        ),
        "{}",
        f[0]
    );
}

#[test]
fn cgr_04_honest_rung_returning_plain_numbers_passes() {
    let (code, f) = arm("honest", RUNG, true);
    assert_eq!(code, 0, "{f:?}");
    assert!(f.is_empty());
}

mod null_support;

#[test]
fn fw60_null_no_promotion() {
    use xtask::check_color::no_promotion::{AuthorityConfig, AuthoritySet, check_package};
    use xtask::check_color::rustdoc::{Doc, Universe};

    // Public numerical return, in the rustdoc v61 shape consumed by check_package.
    let original = r#"{"root":0,"format_version":61,"includes_private":true,
        "index":{"0":{"crate_id":0,"name":"fchem_rung_gc"},
        "1":{"crate_id":0,"name":"predict","visibility":"public",
             "inner":{"function":{"sig":{"inputs":[],"output":{"primitive":"f64"}}}}}},
        "paths":{"2":{"crate_id":1,"path":["fchem_admit","ClaimAdmissionHandle"],"kind":"struct"}},
        "external_crates":{"1":{"name":"fchem_admit"}}}"#;
    let config = AuthorityConfig::parse(include_str!("../../registries/authority_types.toml"))
        .expect("authority types");
    let inspect = |text: &str| {
        let doc = Doc::parse("fchem-rung-gc", text).expect("v61 fixture");
        let u = Universe::new(vec![doc]);
        check_package(&u, 0, &AuthoritySet::new(&config, &u)).expect("complete signature")
    };
    let bad = original.replace(
        r#"{"primitive":"f64"}"#,
        r#"{"resolved_path":{"id":2,"path":"ClaimAdmissionHandle","args":null}}"#,
    );
    assert_eq!(inspect(&bad).len(), 1, "the public return must be in scope");
    null_support::check(
        "G-VV-CGR-04",
        include_bytes!("cgr_04.rs"),
        original,
        |i| null_support::json(original, i),
        |text| inspect(text).is_empty(),
    );
}
