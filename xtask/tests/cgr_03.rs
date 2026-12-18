//! G-VV-CGR-03 both ways (BD-023.04; plan §48.10 CGR-03, PD-54; §6.9 INV-CLM-01; §7.3; DR-X1-3): `cargo xtask
//! check-color --rules literal,handle` over a synthetic workspace. Planted: PD-54 (a `Color::Validated` literal in a
//! rung crate), a public bare `AdmittedColor` field, a private bare `AdmittedColor` field, and a public raw `Color`
//! field each fail with their rule named. Honest: test code and `fchem-admit` constructing positive colour, a private
//! `ClaimAdmissionHandle`, an `EstimatedDeclaration` and pattern reads pass. Each planted fixture is the honest one
//! with one line changed.
//!
//! Every arm writes the CLI's §56.0 lines (`bead` BD-023.01 / BD-023.02, `stage` `check-color/<rule>/<package>`) and
//! one arm line (`bead` BD-023.04, `stage` `cgr-03/<arm>`). What green does NOT prove: anything about colour minted
//! by macros or generated code, or about private types.

mod color_support;

use std::time::Instant;

use color_support::{
    Krate, admit, finding_lines, fs_evidence, keep_log, krate, log_lines, workspace,
};
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;

const RUNG: &str =
    "//! An honest rung: its colour is declared Estimated; only the verifier mints a positive one.
use fs_evidence::{Color, ValidityDomain};

pub fn colour(regime: ValidityDomain) -> Color {
    let _ = regime;
    Color::Estimated { estimator: String::from(\"gc\") }
}
";

const RUNG_TEST: &str = "#[test]
fn a_test_builds_a_positive_colour() {
    let _ = fs_evidence::Color::Verified { lo: 0.0, hi: 1.0 };
}
";

const CLAIM: &str =
    "//! An honest claim crate: carries the handle, declares Estimated, reads colour in patterns.
use fchem_admit::ClaimAdmissionHandle;
use fs_evidence::{AdmittedColor, Color};

/// Declared status: the colour is private.
pub struct EstimatedDeclaration(Color);

pub struct Carried {
    handle: ClaimAdmissionHandle,
    pub decl: EstimatedDeclaration,
}

pub fn positive(c: &Color) -> bool {
    matches!(c, Color::Verified { .. } | Color::Validated { .. })
}

pub fn holds(_a: &AdmittedColor) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use fs_evidence::Color;

    #[test]
    fn tests_may_build_positive_colours() {
        assert!(super::positive(&Color::Verified { lo: 0.0, hi: 1.0 }));
    }
}
";

/// `text` with the one line `from` replaced by `to` (exactly one occurrence).
fn plant(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "plant site `{from}`");
    text.replacen(from, to, 1)
}

fn crates(rung: &str, claim: &str) -> Vec<Krate> {
    vec![
        fs_evidence(),
        admit("crates/fchem-admit"),
        krate(
            "fchem-claim",
            "crates/fchem-claim",
            &["fs-evidence", "fchem-admit"],
            claim,
            &[],
        ),
        krate(
            "fchem-rung-gc",
            "crates/fchem-rung-gc",
            &["fs-evidence"],
            rung,
            &[("tests/colour.rs", RUNG_TEST)],
        ),
    ]
}

/// Run both CGR-03 rules over the workspace; return (exit code, findings), keeping the logs.
fn arm(name: &str, rung: &str, claim: &str, honest: bool) -> (i32, Vec<String>) {
    let started = Instant::now();
    let root = workspace(&format!("cgr-03-{name}"), &crates(rung, claim));
    let (code, out, err, log) = color_support::check_color(&root, "literal,handle");
    let findings = finding_lines(&format!("{out}{err}"));
    let mut lines = keep_log(&log, &format!("bd023_04_cgr_03_{name}_cli.jsonl"));
    let as_expected = (code == 0) == honest;
    lines.push(
        RunLine::check("BD-023.04", format!("cgr-03/{name}"), started)
            .input("src/lib.rs (fchem-rung-gc)", digest(rung.as_bytes()))
            .input("src/lib.rs (fchem-claim)", digest(claim.as_bytes()))
            .outcome(if as_expected { "PASS" } else { "FAIL" })
            .extra(
                "gate_verdict",
                format!("\"{}\"", if code == 0 { "pass" } else { "fail" }),
            )
            .extra("findings", format!("{}", findings.len()))
            .render()
            .expect("arm line"),
    );
    log_lines(&format!("bd023_04_cgr_03_{name}.jsonl"), &lines);
    (code, findings)
}

#[test]
fn cgr_03_planted_pd54_validated_literal_in_rung_crate_fails() {
    let rung = plant(
        RUNG,
        "    Color::Estimated { estimator: String::from(\"gc\") }",
        "    Color::Validated { regime: ValidityDomain, dataset: String::from(\"gc\") }",
    );
    let (code, f) = arm("pd54", &rung, CLAIM, false);
    assert_eq!(code, 1);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].starts_with(
            "[cgr-03/literal] fchem-rung-gc/src/lib.rs:6: positive `Validated` construction"
        ),
        "{}",
        f[0]
    );
}

#[test]
fn cgr_03_planted_public_admitted_colour_field_fails() {
    let claim = plant(
        CLAIM,
        "    handle: ClaimAdmissionHandle,",
        "    pub colour: AdmittedColor,",
    );
    let (code, f) = arm("handle-public", RUNG, &claim, false);
    assert_eq!(code, 1);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].starts_with(
            "[cgr-03/handle] fchem-claim: `fchem_claim::Carried` field `colour` (public)"
        ),
        "{}",
        f[0]
    );
}

#[test]
fn cgr_03_planted_private_admitted_colour_field_fails() {
    let claim = plant(
        CLAIM,
        "    handle: ClaimAdmissionHandle,",
        "    colour: AdmittedColor,",
    );
    let (code, f) = arm("handle-private", RUNG, &claim, false);
    assert_eq!(code, 1);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].starts_with(
            "[cgr-03/handle] fchem-claim: `fchem_claim::Carried` field `colour` (private)"
        ),
        "{}",
        f[0]
    );
}

#[test]
fn cgr_03_planted_public_raw_colour_field_fails() {
    let claim = plant(
        CLAIM,
        "    pub decl: EstimatedDeclaration,",
        "    pub decl: Color,",
    );
    let (code, f) = arm("raw-colour", RUNG, &claim, false);
    assert_eq!(code, 1);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].starts_with(
            "[cgr-03/raw-colour] fchem-claim: `fchem_claim::Carried` field `decl` (public)"
        ),
        "{}",
        f[0]
    );
}

#[test]
fn cgr_03_honest_tests_admit_handle_and_declaration_pass() {
    let (code, f) = arm("honest", RUNG, CLAIM, true);
    assert_eq!(code, 0, "{f:?}");
    assert!(f.is_empty());
}

mod null_support;

#[test]
fn fw60_null_colours() {
    use xtask::check_color::rustdoc::{Doc, Universe};
    use xtask::check_color::source::PackageSource;
    use xtask::check_color::{handle, literal};

    // The private Carried.handle from CLAIM, projected to the v61 fields the rule reads.
    let doc = r#"{"root":0,"format_version":61,"includes_private":true,
        "index":{"0":{"crate_id":0,"name":"fchem_claim"},
        "1":{"crate_id":0,"name":"Carried","visibility":"public",
             "inner":{"struct":{"kind":{"plain":{"fields":[2],"has_stripped_fields":false}}}}},
        "2":{"crate_id":0,"name":"handle","visibility":"crate",
             "inner":{"struct_field":{"resolved_path":{"id":3,"path":"ClaimAdmissionHandle","args":null}}}}},
        "paths":{"3":{"crate_id":1,"path":["fchem_admit","ClaimAdmissionHandle"],"kind":"struct"}},
        "external_crates":{"1":{"name":"fchem_admit"}}}"#;
    let original = format!("{CLAIM}\x1e{doc}");
    null_support::check(
        "G-VV-CGR-03",
        include_bytes!("cgr_03.rs"),
        &original,
        |i| {
            let source = null_support::lines(CLAIM, i, "// control");
            let json = null_support::json(doc, i);
            format!("{source}\x1e{json}")
        },
        |text| {
            let (source, json) = text.split_once('\x1e').expect("fixture parts");
            let packages = [
                PackageSource::new("fchem-claim", &[("src/lib.rs", source)]),
                PackageSource::new("fchem-rung-gc", &[("src/lib.rs", RUNG)]),
            ];
            let v = literal::check_literals(&packages);
            let Ok(d) = Doc::parse("fchem-claim", json) else {
                return false;
            };
            v.len() == 2
                && v.iter().all(|p| p.is_ok() && p.production_files.len() == 1)
                && handle::check_package(&Universe::new(vec![d]), 0)
                    .is_ok_and(|hits| hits.is_empty())
        },
    );
}
