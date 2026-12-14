//! CGR-03's handle rule and INV-CLM-01's raw-colour check (BD-023.02; plan §48.10 CGR-03, §6.9 INV-CLM-01, §7.3;
//! DR-X1-3), read from rustdoc JSON with private items documented.
//!
//! One fixture workspace, documented once: a bare `AdmittedColor` field (public or private, directly or inside a
//! container, an enum variant or an alias) in a public type outside `fchem-admit` fails; a private
//! `ClaimAdmissionHandle` passes; a public raw `fs_evidence::Color` field fails and an `EstimatedDeclaration` passes;
//! the same `AdmittedColor` field in the package named `fchem-admit` passes even when that package sits in another
//! directory and an imposter sits in `crates/fchem-admit`. Lines: `bead` BD-023.02, `stage`
//! `check-color/handle/<package>`. What green does NOT prove: anything about private types, or fields behind a
//! disabled `cfg`.

mod color_support;

use std::sync::OnceLock;

use color_support::{admit, fs_evidence, krate, log_lines, workspace};
use xtask::check_color::rustdoc::Doc;
use xtask::check_color::{Options, Report, Rule, run, workspace_packages};

#[cfg(unix)]
#[test]
fn symlinked_scratch_locks_one_copy_of_each_path_dependency() {
    let dir = color_support::scratch("aliased-root");
    let physical = dir.join("physical");
    let alias = dir.join("alias");
    std::fs::create_dir(&physical).unwrap();
    std::os::unix::fs::symlink(&physical, &alias).unwrap();
    let root =
        color_support::write_workspace(&alias, &[fs_evidence(), admit("crates/fchem-admit")]);
    assert_eq!(root, physical.canonicalize().unwrap());
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).unwrap();
    assert_eq!(lock.matches(r#"name = "fs-evidence""#).count(), 1);
    assert_eq!(lock.matches(r#"name = "fchem-admit""#).count(), 1);
}

const PUBLIC_LEAK: &str = "use fs_evidence::AdmittedColor;

pub struct Leak {
    pub colour: AdmittedColor,
}
";

const PRIVATE_LEAK: &str = "use fs_evidence::AdmittedColor;

pub struct Leak {
    colour: AdmittedColor,
}
";

const NESTED: &str = "use fs_evidence::AdmittedColor;

type Hidden = fs_evidence::AdmittedColor;

/// A public alias the walker resolves through the crate's own document.
pub type Shown = Option<AdmittedColor>;

pub struct Nested {
    inner: Option<Vec<(u8, Box<AdmittedColor>)>>,
}

pub enum Stage {
    Pending,
    Done(AdmittedColor),
}

pub struct ViaPrivateAlias {
    h: Hidden,
}

pub struct ViaPublicAlias {
    s: Shown,
}
";

const HONEST: &str = "use fchem_admit::ClaimAdmissionHandle;
use fs_evidence::Color;

/// Declared status: the colour is private.
pub struct EstimatedDeclaration(Color);

pub struct Carried {
    handle: ClaimAdmissionHandle,
    pub decl: EstimatedDeclaration,
    pub value: f64,
}

pub enum Outcome {
    Admitted { handle: ClaimAdmissionHandle },
    Declared(EstimatedDeclaration),
}

pub fn read(c: &Color) -> bool {
    matches!(c, Color::Verified { .. })
}
";

const RAW: &str = "use fs_evidence::Color;

pub struct Raw {
    pub colour: Color,
}

pub enum Wire {
    Tagged(&'static Color),
}
";

struct Fixture {
    report: Report,
}

fn fixture() -> &'static Fixture {
    static F: OnceLock<Fixture> = OnceLock::new();
    F.get_or_init(|| {
        let root = workspace(
            "handle",
            &[
                fs_evidence(),
                // The verifier sits in a directory named otherwise; an imposter sits in `crates/fchem-admit`.
                admit("crates/the-verifier"),
                krate(
                    "fchem-public-leak",
                    "crates/fchem-admit",
                    &["fs-evidence"],
                    PUBLIC_LEAK,
                    &[],
                ),
                krate(
                    "fchem-private-leak",
                    "crates/private",
                    &["fs-evidence"],
                    PRIVATE_LEAK,
                    &[],
                ),
                krate(
                    "fchem-nested-leak",
                    "crates/nested",
                    &["fs-evidence"],
                    NESTED,
                    &[],
                ),
                krate(
                    "fchem-honest",
                    "crates/honest",
                    &["fs-evidence", "fchem-admit"],
                    HONEST,
                    &[],
                ),
                krate("fchem-raw", "crates/raw", &["fs-evidence"], RAW, &[]),
            ],
        );
        let meta = xtask::check_oracles::load_no_deps_metadata(Some(&root)).expect("metadata");
        let packages = workspace_packages(&meta);
        let mut opts = Options::all(&root);
        opts.literal = false;
        opts.promotion = false;
        // INV-CLM-02's one-verifier rule has its own fixtures (`check_color_verifier.rs`).
        opts.verifier = false;
        opts.target_dir = root.join("target");
        let report = run(&root, &packages, &opts).expect("check-color handle");
        print!("{}", report.text);
        log_lines("bd023_02_handle_fixture.jsonl", &report.lines);
        Fixture { report }
    })
}

fn findings(package: &str) -> Vec<String> {
    fixture()
        .report
        .findings
        .iter()
        .filter(|f| f.package == package)
        .map(ToString::to_string)
        .collect()
}

fn line_of(package: &str) -> String {
    let stage = format!("\"stage\":\"check-color/handle/{package}\"");
    fixture()
        .report
        .lines
        .iter()
        .find(|l| l.contains(&stage))
        .cloned()
        .expect("a line per package")
}

#[test]
fn every_package_was_documented_and_read_in_full() {
    let r = &fixture().report;
    assert!(
        r.of(Rule::Unavailable).is_empty(),
        "no refusal: {:?}",
        r.of(Rule::Unavailable)
    );
    assert_eq!(
        r.lines.len(),
        6,
        "one line per fchem-* package (fs-evidence is not first-party)"
    );
}

#[test]
fn a_public_bare_admitted_colour_field_fails() {
    let f = findings("fchem-public-leak");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].starts_with(
            "[cgr-03/handle] fchem-public-leak: `fchem_public_leak::Leak` field `colour` (public)"
        ),
        "{}",
        f[0]
    );
    assert!(line_of("fchem-public-leak").contains("\"outcome\":\"FAIL\""));
}

#[test]
fn a_private_bare_admitted_colour_field_fails() {
    let f = findings("fchem-private-leak");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].starts_with("[cgr-03/handle] fchem-private-leak: `fchem_private_leak::Leak` field `colour` (private)"), "{}", f[0]);
}

#[test]
fn admitted_colour_inside_containers_variants_and_aliases_fails() {
    let f = findings("fchem-nested-leak");
    let fields: Vec<&str> = f
        .iter()
        .filter_map(|s| s.split("field `").nth(1)?.split('`').next())
        .collect();
    assert_eq!(fields, vec!["inner", "Done.0", "h", "s"], "{f:?}");
    assert!(f.iter().all(|s| s.starts_with("[cgr-03/handle]")));
}

#[test]
fn a_private_claim_admission_handle_and_an_estimated_declaration_pass() {
    assert!(
        findings("fchem-honest").is_empty(),
        "{:?}",
        findings("fchem-honest")
    );
    assert!(line_of("fchem-honest").contains("\"outcome\":\"PASS\""));
}

#[test]
fn a_public_raw_colour_field_fails_inside_structs_and_enums() {
    let f = findings("fchem-raw");
    assert_eq!(f.len(), 2, "{f:?}");
    assert!(
        f.iter()
            .all(|s| s.starts_with("[cgr-03/raw-colour] fchem-raw: ")),
        "{f:?}"
    );
    assert!(
        f.iter()
            .any(|s| s.contains("`fchem_raw::Raw` field `colour` (public)"))
    );
    assert!(
        f.iter()
            .any(|s| s.contains("`fchem_raw::Wire` field `Tagged.0` (public)"))
    );
}

#[test]
fn the_package_named_fchem_admit_is_exempt_wherever_it_sits() {
    assert!(
        findings("fchem-admit").is_empty(),
        "the one verifier holds AdmittedColor (INV-CLM-02)"
    );
    assert!(line_of("fchem-admit").contains("AdmittedColor exempt (INV-CLM-02)"));
    assert!(
        !findings("fchem-public-leak").is_empty(),
        "the imposter in crates/fchem-admit is not exempt"
    );
}

#[test]
fn a_document_the_reader_was_not_verified_against_or_without_private_items_refuses() {
    let base = |fv: u64, private: bool| {
        format!(
            "{{\"root\":0,\"crate_version\":null,\"includes_private\":{private},\"index\":{{\"0\":{{\"id\":0,\
             \"crate_id\":0,\"name\":\"k\",\"inner\":{{\"module\":{{\"items\":[]}}}}}}}},\"paths\":{{}},\
             \"external_crates\":{{}},\"format_version\":{fv}}}"
        )
    };
    assert!(Doc::parse("fchem-k", &base(61, true)).is_ok());
    let e = Doc::parse("fchem-k", &base(62, true)).expect_err("unverified format");
    assert!(e.contains("format_version 62"), "{e}");
    let e = Doc::parse("fchem-k", &base(61, false)).expect_err("public items only");
    assert!(e.contains("--document-private-items"), "{e}");
    assert!(Doc::parse("fchem-k", "{").is_err());
}
