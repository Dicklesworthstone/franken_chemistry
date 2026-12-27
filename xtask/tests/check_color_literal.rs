//! CGR-03's literal rule (BD-023.01; plan §48.10 CGR-03, §47.5 `check-color`; ADR-004): a positive
//! `Color::Verified` / `Color::Validated` construction in an `fchem-*` package's `src/` outside `fchem-admit` and
//! outside test code fails; a pattern that reads a colour passes; the verdict keys on the package name, not the
//! directory; a file the scanner cannot tokenise refuses, naming the file.
//!
//! Each pair below changes one thing (construction vs pattern, `fchem-admit` vs elsewhere, `#[cfg(test)]` vs
//! production). Every test writes §56.0 lines (`bead` BD-023.01, `stage` `check-color/literal/<package>`). What green
//! does NOT prove: anything about colour minted by macro expansion, `include!` or generated code.

mod color_support;

use std::time::Instant;

use color_support::{cli, finding_lines, keep_log, krate, log_lines, repo_root, workspace};
use xtask::check_color::literal::LiteralVerdict;
use xtask::check_color::source::PackageSource;
use xtask::check_color::{Report, Rule, run_literal_sources};
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;

fn run(sources: &[PackageSource]) -> Report {
    let mut r = Report::default();
    run_literal_sources(sources, &mut r).expect("literal rule");
    r
}

fn hits(v: &LiteralVerdict) -> Vec<(String, usize, String)> {
    v.hits
        .iter()
        .map(|h| (h.file.clone(), h.line, h.variant.clone()))
        .collect()
}

const CONSTRUCTS: &str = "use fs_evidence::{Color, ValidityDomain};

pub fn mint(lo: f64, hi: f64) -> Color {
    let _v = Color::Verified { lo, hi };
    Color::Validated { regime: ValidityDomain, dataset: String::from(\"d\") }
}
";

const READS: &str = "use fs_evidence::{Color, ValidityDomain};

pub fn read(c: &Color) -> bool {
    let positive = matches!(c, Color::Verified { .. } | Color::Validated { .. });
    if let Color::Validated { regime: ValidityDomain, .. } = c {
        return true;
    }
    match c {
        Color::Verified { lo, hi } if lo <= hi => positive,
        Color::Validated { .. } | Color::Estimated { .. } => false,
        _ => positive,
    }
}
";

#[test]
fn construction_fails_and_the_same_variants_in_patterns_pass() {
    let r = run(&[
        PackageSource::new("fchem-claim", &[("src/lib.rs", CONSTRUCTS)]),
        PackageSource::new("fchem-claim-reads", &[("src/lib.rs", READS)]),
    ]);
    let (mint, read) = (&r.literal[0], &r.literal[1]);
    assert_eq!(
        hits(mint),
        vec![
            ("src/lib.rs".to_owned(), 4, "Verified".to_owned()),
            ("src/lib.rs".to_owned(), 5, "Validated".to_owned()),
        ],
        "both constructions are found, at their lines"
    );
    assert!(
        read.is_ok(),
        "patterns (matches!, if let, match arms and guards) read colour: {:?}",
        read.hits
    );
    let found = r.of(Rule::Literal);
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|f| {
        f.to_string()
            .starts_with("[cgr-03/literal] fchem-claim/src/lib.rs:")
    }));
    log_lines("bd023_01_construction_vs_pattern.jsonl", &r.lines);
}

#[test]
fn fchem_admit_is_exempt_and_the_same_text_elsewhere_fails() {
    let r = run(&[
        PackageSource::new("fchem-admit", &[("src/lib.rs", CONSTRUCTS)]),
        PackageSource::new("fchem-rung-gc", &[("src/lib.rs", CONSTRUCTS)]),
    ]);
    let (admit, rung) = (&r.literal[0], &r.literal[1]);
    assert!(
        admit.exempt && admit.is_ok(),
        "the one AdmissionVerifier mints (ADR-004)"
    );
    assert!(!rung.exempt);
    assert_eq!(
        hits(rung).len(),
        2,
        "PD-54's shape: a positive literal in a rung crate"
    );
    assert!(r.lines[0].contains("\"disposition\":\"exempt (ADR-004)\""));
    assert!(
        r.lines[1].contains("\"outcome\":\"FAIL\"")
            && r.lines[1].contains("\"colour_found\":[\"Validated\",\"Verified\"]")
    );
    log_lines("bd023_01_admit_vs_elsewhere.jsonl", &r.lines);
}

#[test]
fn cfg_test_items_and_test_only_files_pass_and_production_fails() {
    let in_test_mod = "pub fn f() {}

#[cfg(test)]
mod tests {
    use fs_evidence::Color;
    #[test]
    fn t() {
        let _c = Color::Verified { lo: 0.0, hi: 1.0 };
    }
}
";
    let test_fn_attr = "#[cfg(all(test, feature = \"x\"))]
pub fn only_in_tests() -> fs_evidence::Color {
    fs_evidence::Color::Verified { lo: 0.0, hi: 1.0 }
}
";
    let behind_decl = "#[cfg(test)]
mod fixtures;

pub fn f() {}
";
    let fixtures =
        "pub fn c() -> fs_evidence::Color { fs_evidence::Color::Verified { lo: 0.0, hi: 1.0 } }\n";
    let production = "pub fn f() {}

#[cfg(feature = \"x\")]
mod not_a_test {
    pub fn c() -> fs_evidence::Color {
        fs_evidence::Color::Verified { lo: 0.0, hi: 1.0 }
    }
}
";
    let r = run(&[
        PackageSource::new("fchem-a", &[("src/lib.rs", in_test_mod)]),
        PackageSource::new("fchem-b", &[("src/lib.rs", test_fn_attr)]),
        PackageSource::new(
            "fchem-c",
            &[("src/lib.rs", behind_decl), ("src/fixtures.rs", fixtures)],
        ),
        PackageSource::new("fchem-d", &[("src/lib.rs", production)]),
    ]);
    for v in &r.literal[..3] {
        assert!(
            v.is_ok(),
            "{}: test code may build any colour: {:?}",
            v.package,
            v.hits
        );
    }
    assert_eq!(r.literal[2].test_files, vec!["src/fixtures.rs".to_owned()]);
    assert_eq!(
        hits(&r.literal[3]),
        vec![("src/lib.rs".to_owned(), 6, "Verified".to_owned())],
        "a non-test cfg is production code"
    );
    log_lines("bd023_01_cfg_test_vs_production.jsonl", &r.lines);
}

#[test]
fn an_untokenisable_file_refuses_naming_the_file() {
    let root = workspace(
        "untokenisable",
        &[krate(
            "fchem-broken",
            "crates/fchem-broken",
            &[],
            "mod bad;\npub fn ok() {}\n",
            &[(
                "src/bad.rs",
                "pub fn bad() -> &'static str {\n    \"never closed\n}\n",
            )],
        )],
    );
    let (code, out, err, log) = color_support::check_color(&root, "literal");
    assert_eq!(code, 1, "an unreadable file never passes by default");
    let findings = finding_lines(&format!("{out}{err}"));
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert!(
        findings[0].starts_with("[cgr-03/untokenisable] fchem-broken/src/bad.rs:2:"),
        "names the package, file and line: {}",
        findings[0]
    );
    let lines = keep_log(&log, "bd023_01_untokenisable.jsonl");
    assert!(lines[0].contains("\"outcome\":\"FAIL\"") && lines[0].contains("untokenisable"));
}

#[test]
fn renaming_a_directory_without_renaming_the_package_keeps_the_verdict() {
    let rung = |dir: &str| {
        krate(
            "fchem-rung-gc",
            dir,
            &[],
            "pub fn c() -> u8 {\n    let _ = Color::Validated { regime: R, dataset: D };\n    0\n}\n",
            &[],
        )
    };
    let verifier = |dir: &str| {
        krate(
            "fchem-admit",
            dir,
            &[],
            "pub fn c() {\n    let _ = Color::Verified { lo: 0.0, hi: 1.0 };\n}\n",
            &[],
        )
    };
    let a = workspace(
        "rename-a",
        &[rung("crates/fchem-rung-gc"), verifier("crates/fchem-admit")],
    );
    // The rung now sits in a directory named like the verifier, and the verifier in one named like the rung.
    let b = workspace(
        "rename-b",
        &[rung("crates/fchem-admit"), verifier("crates/fchem-rung-gc")],
    );
    let (ca, oa, ea, la) = color_support::check_color(&a, "literal");
    let (cb, ob, eb, lb) = color_support::check_color(&b, "literal");
    let (fa, fb) = (
        finding_lines(&format!("{oa}{ea}")),
        finding_lines(&format!("{ob}{eb}")),
    );
    assert_eq!((ca, cb), (1, 1));
    assert_eq!(
        fa, fb,
        "the verdict keys on the package name from cargo metadata"
    );
    assert_eq!(fa.len(), 1);
    assert!(
        fa[0].starts_with("[cgr-03/literal] fchem-rung-gc/src/lib.rs:2:"),
        "{}",
        fa[0]
    );
    keep_log(&la, "bd023_01_rename_a.jsonl");
    keep_log(&lb, "bd023_01_rename_b.jsonl");
}

#[test]
fn the_real_workspace_has_no_positive_literal_outside_fchem_admit_and_tests() {
    let started = Instant::now();
    let repo = repo_root();
    let log = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "check-color-real-literal-{}.jsonl",
        std::process::id()
    ));
    let (code, out, err) = cli(&[
        "check-color",
        "--workspace-root",
        repo.to_str().expect("utf-8"),
        "--rules",
        "literal",
        "--log",
        log.to_str().expect("utf-8"),
    ]);
    println!("{out}{err}");
    let mut lines = keep_log(&log, "bd023_01_real_workspace.jsonl");
    assert_eq!(code, 0, "real-workspace CGR-03 literal findings:\n{err}");
    assert!(
        lines.iter().any(
            |l| l.contains("check-color/literal/fchem-admit") && l.contains("exempt (ADR-004)")
        )
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("check-color/literal/fchem-claim"))
    );
    lines.push(
        RunLine::check("BD-023.01", "check-color/literal/real-workspace", started)
            .input("stdout", digest(out.as_bytes()))
            .outcome("PASS")
            .extra("packages", lines.len().to_string())
            .render()
            .expect("line"),
    );
    log_lines("bd023_01_real_workspace_summary.jsonl", &lines);
}

#[test]
fn match_scrutinee_blocks_arm_continuations_and_let_const_arrays_cannot_hide_constructions() {
    let sneaky = "use fs_evidence::{Color, ValidityDomain};

pub fn bypass_attempts(k: u8, cond: bool, fallback: Color) -> Color {
    let _a = match { Color::Validated { regime: ValidityDomain, dataset: String::new() } } {
        Color::Verified { .. } => fallback.clone(),
        other => other,
    };
    let _b = match if cond { Color::Verified { lo: 0.0, hi: 1.0 } } else { fallback.clone() } {
        Color::Validated { .. } => fallback.clone(),
        other => other,
    };
    let _c = match k {
        0 => { 0usize } + consume(Color::Validated { regime: ValidityDomain, dataset: String::new() }),
        1 => if cond { 1usize } else { 2usize } + consume(Color::Verified { lo: 0.0, hi: 1.0 }),
        _ => 0usize,
    };
    let _arr: [u8; { let _ = Color::Verified { lo: 0.0, hi: 1.0 }; 1 }] = [0];
    let _ = _a;
    let _ = _b;
    let _ = _c;
    let _ = _arr;
    fallback
}
fn consume(_: Color) -> usize { 0 }
";
    let r = run(&[PackageSource::new(
        "fchem-sneaky",
        &[("src/lib.rs", sneaky)],
    )]);
    assert_eq!(
        hits(&r.literal[0]),
        vec![
            ("src/lib.rs".to_owned(), 4, "Validated".to_owned()),
            ("src/lib.rs".to_owned(), 8, "Verified".to_owned()),
            ("src/lib.rs".to_owned(), 13, "Validated".to_owned()),
            ("src/lib.rs".to_owned(), 14, "Verified".to_owned()),
            ("src/lib.rs".to_owned(), 17, "Verified".to_owned()),
        ],
        "block scrutinees, block+op arm continuations, and const array lengths must all be scanned as expressions (while real match-arm patterns on lines 5 and 9 stay exempt)"
    );
}
