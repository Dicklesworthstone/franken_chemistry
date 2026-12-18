//! G-VV-CG5-03 both ways (BD-062.07; plan §48.8 CG5-03, PD-41; §48.2): libm and `powi` doctrine over a would-be
//! cross-ISA crate. Planted: PD-41 (`powi` in a cross-ISA path), a platform-libm transcendental, and a `// det-ok:`
//! escape outside an oracle comparison each fail. Honest: `fs_math::det` only, with `// det-ok:` escapes inside a
//! `#[cfg(test)] mod oracle…` comparison, passes. Each planted fixture is the honest one with one line changed.
//!
//! Every arm runs the library and `cargo xtask check-det-lints` over a synthetic workspace under `CARGO_TARGET_TMPDIR`
//! and writes one §56.0 line (`bead` BD-062.07, `stage` `cg5-03/<arm>`, outcome the gate's verdict). What green does
//! NOT prove: that any real crate is clean (the real-tree run in `tests/det_lints.rs` records the OPEN finding), or
//! that `fs_math::det` is itself cross-ISA (FrankenSim's evidence).

mod det_support;

use std::time::Instant;

use det_support::{
    WOULD_BE, assert_log_valid, cli, contract, hits, krate, scratch, write_log, write_workspace,
};
use xtask::det_lints::{CrateInput, Rule, lint_crate};
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;

const FILE: &str = "src/kinetics.rs";

/// Honest: a would-be cross-ISA kinetics row using only `fs_math::det`, with an oracle comparison against platform
/// libm escaped inside a `#[cfg(test)] mod oracle_libm`.
const HONEST: &str = "//! Rate-constant unit scaling (a would-be cross-ISA operation).

/// `k · f^(1-n)` and `ln k`.
pub fn scale(k: f64, f: f64, exponent: i32) -> (f64, f64) {
    let s = k * fs_math::det::powi(f, exponent);
    let l = fs_math::det::ln(s);
    (s, l)
}

#[cfg(test)]
mod oracle_libm {
    #[test]
    fn det_agrees_with_platform_libm_within_an_ulp() {
        let (s, l) = super::scale(2.0, 10.0, -2);
        // det-ok: oracle comparison against platform powi
        let oracle_s = 2.0 * 10.0f64.powi(-2);
        let oracle_l = oracle_s.ln(); // det-ok: oracle comparison against platform ln
        assert!((s - oracle_s).abs() <= f64::EPSILON * oracle_s);
        assert!((l - oracle_l).abs() <= f64::EPSILON * oracle_l.abs().max(1.0));
    }
}
";

fn fixture(src: &str) -> CrateInput {
    krate(
        "fchem-kinetics",
        Some(contract(&[("`kinetics::scale`", WOULD_BE)])),
        &[("src/lib.rs", "pub mod kinetics;\n"), (FILE, src)],
    )
}

fn plant(from: &str, to: &str) -> String {
    assert_eq!(HONEST.matches(from).count(), 1, "`{from}` must occur once");
    HONEST.replacen(from, to, 1)
}

/// PD-41: the det `powi` replaced by platform `powi`.
fn planted_pd41() -> String {
    plant(
        "k * fs_math::det::powi(f, exponent)",
        "k * f.powi(exponent)",
    )
}

/// A platform-libm transcendental: the det `ln` replaced by `f64::ln`.
fn planted_libm() -> String {
    plant("fs_math::det::ln(s)", "s.ln()")
}

/// A `// det-ok:` escape outside the oracle module, over a platform `ln`.
fn planted_escape() -> String {
    plant(
        "    let l = fs_math::det::ln(s);",
        "    // det-ok: compared against an oracle elsewhere\n    let l = s.ln();",
    )
}

/// Run one arm through the library and the CLI; returns the gate's verdict (true when it passed) and the CLI's stderr.
fn run_arm(arm: &str, src: &str) -> (bool, Vec<(String, usize, Rule)>, String) {
    let started = Instant::now();
    let input = fixture(src);
    let v = lint_crate(&input);
    assert!(
        v.in_scope,
        "{arm}: the would-be cross-ISA crate is in scope"
    );
    let root = scratch(&format!("cg5-03-{arm}"));
    write_workspace(&root, std::slice::from_ref(&input));
    let log = root.join("cg5_03.jsonl");
    let (code, out, err) = cli(&[
        "check-det-lints",
        "--workspace-root",
        root.to_str().expect("utf-8"),
        "--log",
        log.to_str().expect("utf-8"),
    ]);
    assert_log_valid(&log, arm);
    assert_eq!(
        code == 0,
        v.is_ok(),
        "{arm}: CLI and library disagree\n{out}\n{err}"
    );
    let line = RunLine::check("BD-062.07", format!("cg5-03/{arm}"), started)
        .input(FILE, digest(src.as_bytes()))
        .input(
            "CONTRACT.md",
            digest(input.contract.as_deref().unwrap_or("").as_bytes()),
        )
        .outcome(if v.is_ok() { "PASS" } else { "FAIL" })
        .extra(
            "findings",
            format!(
                "[{}]",
                v.findings
                    .iter()
                    .map(|f| xtask::json::format_json_string(&f.to_string()))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        )
        .render()
        .unwrap_or_else(|e| panic!("{arm}: log line: {e}"));
    write_log(&format!("bd062_07_{arm}.jsonl"), &[line]);
    (v.is_ok(), hits(&v), err)
}

#[test]
fn cg5_03_planted_pd41_powi_in_cross_isa_path_fails() {
    let src = planted_pd41();
    let (ok, hits, err) = run_arm("pd41-planted", &src);
    assert!(!ok, "PD-41 accepted: CG5-03 is red");
    assert_eq!(hits, vec![(FILE.to_owned(), 5, Rule::Powi)]);
    assert!(
        err.contains("[cg5-03/powi] fchem-kinetics/src/kinetics.rs:5"),
        "{err}"
    );
}

#[test]
fn cg5_03_planted_platform_ln_in_cross_isa_path_fails() {
    let (ok, hits, err) = run_arm("libm-planted", &planted_libm());
    assert!(
        !ok,
        "a platform-libm `ln` in a would-be cross-ISA path was accepted"
    );
    assert_eq!(hits, vec![(FILE.to_owned(), 6, Rule::Libm)]);
    assert!(err.contains("platform-libm `ln`"), "{err}");
}

#[test]
fn cg5_03_planted_det_ok_outside_oracle_fails() {
    let (ok, hits, err) = run_arm("escape-planted", &planted_escape());
    assert!(
        !ok,
        "a `// det-ok:` escape outside an oracle comparison was accepted"
    );
    assert_eq!(
        hits,
        vec![
            (FILE.to_owned(), 6, Rule::EscapeOutsideOracle),
            (FILE.to_owned(), 7, Rule::Libm),
        ],
        "the escape is a finding and clears nothing"
    );
    assert!(err.contains("cg5-03/det-ok-outside-oracle"), "{err}");
}

#[test]
fn cg5_03_honest_fs_math_det_only_with_oracle_escapes_passes() {
    let (ok, hits, err) = run_arm("honest", HONEST);
    assert!(ok, "honest code refused: {hits:?}\n{err}");
    // The oracle module's platform calls are escaped, not invisible: without the escapes they are findings.
    let bare = HONEST
        .replace(
            "        // det-ok: oracle comparison against platform powi\n",
            "",
        )
        .replace(" // det-ok: oracle comparison against platform ln", "");
    let v = lint_crate(&fixture(&bare));
    let rules: Vec<Rule> = v.findings.iter().map(|f| f.rule).collect();
    assert_eq!(rules, vec![Rule::Powi, Rule::Libm], "{:?}", v.findings);
}

mod null_support;

#[test]
fn fw60_null_determinism() {
    null_support::check(
        "G-VV-CG5-03",
        include_bytes!("cg5_03.rs"),
        HONEST,
        |i| null_support::lines(HONEST, i, "// numerical fixture"),
        |text| {
            // Keep the control next to the gate: the two calls still require their escapes.
            let bare = text
                .replace(
                    "        // det-ok: oracle comparison against platform powi\n",
                    "",
                )
                .replace(" // det-ok: oracle comparison against platform ln", "");
            lint_crate(&fixture(text)).is_ok() && lint_crate(&fixture(&bare)).findings.len() == 2
        },
    );
}
