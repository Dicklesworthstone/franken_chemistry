//! The CGR-04 no-promotion lint (BD-023.03; plan §48.10 CGR-04, §47.5 `check-color`): public functions of
//! numerical-only packages (the rung and L3 numerical crates `registries/schedule.toml` places on the layers named in
//! `registries/authority_types.toml`) return no authority-bearing type, directly or inside `Option`, `Result`, `Vec`,
//! tuples, boxes, closures, `impl Trait` bindings or aliases; plain numerical returns pass; the empty set at M0
//! passes and never fails for absence; scope keys on the package name, not the directory.
//!
//! Lines: `bead` BD-023.03, `stage` `no-promotion/<package>` (or `no-promotion/scope` with outcome PENDING and
//! disposition NotApplicable when the set is empty). What green does NOT prove: that a returned struct holds no
//! authority inside it, or anything about protocol-kernel modules (no `fchem-protocol` yet).

mod color_support;

use std::sync::OnceLock;

use color_support::{admit, fs_evidence, keep_log, krate, log_lines, repo_root, workspace};
use xtask::check_color::no_promotion::{AuthorityConfig, numerical_packages};
use xtask::check_color::{Options, Report, Rule, run, workspace_packages};
use xtask::schedule::Schedule;

const PROMOTING: &str = "use fchem_admit::{Admission, ClaimAdmissionHandle, Minted, Refusal};
use fs_evidence::AdmittedColor;

/// An alias the walker resolves.
pub type Promoted = Option<Admission>;

pub fn direct() -> ClaimAdmissionHandle { unimplemented!() }
pub fn in_option() -> Option<AdmittedColor> { None }
pub fn in_result() -> Result<f64, Refusal> { Ok(0.0) }
pub fn in_vec() -> Vec<Minted> { Vec::new() }
pub fn in_tuple() -> (f64, ClaimAdmissionHandle) { unimplemented!() }
pub fn in_closure() -> Box<dyn Fn() -> Admission> { unimplemented!() }
pub fn in_iterator() -> impl Iterator<Item = ClaimAdmissionHandle> { std::iter::empty() }
pub fn aliased() -> Promoted { None }

pub struct Rung;

impl Rung {
    pub fn method(&self) -> Option<Admission> { None }
}

pub trait Kernel {
    type Out;
    fn run(&self) -> Self::Out;
}

impl Kernel for Rung {
    type Out = Admission;
    fn run(&self) -> Admission { unimplemented!() }
}

// Plain numerical returns, and functions no other crate can call.
pub fn energy(x: f64) -> f64 { x * x }
pub fn fit(xs: &[f64]) -> Result<Vec<(f64, u32)>, String> { Ok(xs.iter().map(|x| (*x, 1)).collect()) }
fn private_mint() -> Option<Admission> { None }
pub(crate) fn crate_mint() -> Option<Admission> { None }
";

const HONEST: &str = "pub struct Network { pub k: f64 }

impl Network {
    pub fn rate(&self, c: f64) -> Option<f64> { Some(self.k * c) }
}

pub fn equivalents(n: &[u32]) -> Vec<(u32, f64)> { n.iter().map(|x| (*x, 1.0)).collect() }
";

const NOT_NUMERICAL: &str = "pub fn admitted() -> Option<fchem_admit::Admission> { None }\n";

fn fixture() -> &'static Report {
    static F: OnceLock<Report> = OnceLock::new();
    F.get_or_init(|| {
        let root = workspace(
            "no-promotion",
            &[
                fs_evidence(),
                admit("crates/verifier"),
                // The rung sits in a directory not named after it; a non-numerical package sits in `crates/fchem-rung-gc`.
                krate(
                    "fchem-rung-gc",
                    "crates/gc",
                    &["fs-evidence", "fchem-admit"],
                    PROMOTING,
                    &[],
                ),
                krate("fchem-rung-network", "crates/net", &[], HONEST, &[]),
                krate(
                    "fchem-claim",
                    "crates/fchem-rung-gc",
                    &["fchem-admit"],
                    NOT_NUMERICAL,
                    &[],
                ),
            ],
        );
        let meta = xtask::check_oracles::load_no_deps_metadata(Some(&root)).expect("metadata");
        let mut opts = Options::all(&repo_root());
        opts.literal = false;
        opts.handle = false;
        // INV-CLM-02's one-verifier rule has its own fixtures (`check_color_verifier.rs`).
        opts.verifier = false;
        opts.target_dir = root.join("target");
        let report = run(&root, &workspace_packages(&meta), &opts).expect("no-promotion");
        print!("{}", report.text);
        log_lines("bd023_03_no_promotion_fixture.jsonl", &report.lines);
        report
    })
}

fn items(package: &str) -> Vec<String> {
    fixture()
        .findings
        .iter()
        .filter(|f| f.package == package && f.rule == Rule::NoPromotion)
        .filter_map(|f| f.detail.split('`').nth(1).map(str::to_owned))
        .collect()
}

#[test]
fn scope_is_the_schedule_layers_keyed_on_package_name() {
    let r = fixture();
    assert_eq!(
        r.numerical,
        vec!["fchem-rung-gc".to_owned(), "fchem-rung-network".to_owned()]
    );
    assert!(
        r.of(Rule::Unavailable).is_empty(),
        "{:?}",
        r.of(Rule::Unavailable)
    );
    assert!(
        items("fchem-claim").is_empty(),
        "fchem-claim is not numerical-only, whatever its directory"
    );
    assert!(
        r.lines
            .iter()
            .any(|l| l.contains("\"stage\":\"no-promotion/fchem-rung-gc\"")
                && l.contains("\"outcome\":\"FAIL\""))
    );
}

#[test]
fn authority_returned_directly_or_inside_any_container_fails() {
    let got = items("fchem-rung-gc");
    for f in [
        "fchem_rung_gc::direct",
        "fchem_rung_gc::in_option",
        "fchem_rung_gc::in_result",
        "fchem_rung_gc::in_vec",
        "fchem_rung_gc::in_tuple",
        "fchem_rung_gc::in_closure",
        "fchem_rung_gc::in_iterator",
        "fchem_rung_gc::aliased",
        "fchem_rung_gc::Rung::method",
        "fchem_rung_gc::Rung::run",
        "fchem_rung_gc::Rung::Out (associated type)",
    ] {
        assert!(got.iter().any(|g| g == f), "`{f}` not found in {got:?}");
    }
    assert!(
        fixture()
            .findings
            .iter()
            .all(|f| f.rule != Rule::NoPromotion
                || f.to_string().starts_with("[cgr-04/no-promotion] ")),
        "every finding names the rule"
    );
}

#[test]
fn plain_numerical_returns_and_uncallable_functions_pass() {
    let got = items("fchem-rung-gc");
    for f in ["energy", "fit", "private_mint", "crate_mint"] {
        assert!(
            !got.iter().any(|g| g.ends_with(&format!("::{f}"))),
            "`{f}` must pass: {got:?}"
        );
    }
    assert!(items("fchem-rung-network").is_empty());
    assert!(fixture().lines.iter().any(|l| {
        l.contains("\"stage\":\"no-promotion/fchem-rung-network\"")
            && l.contains("\"outcome\":\"PASS\"")
    }));
}

#[test]
fn the_empty_numerical_set_passes_and_never_fails_for_absence() {
    let root = workspace(
        "no-promotion-empty",
        &[krate(
            "fchem-claim",
            "crates/claim",
            &[],
            "pub fn f() -> u8 { 0 }\n",
            &[],
        )],
    );
    let (code, out, err, log) = color_support::check_color(&root, "no-promotion");
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("PASS no-promotion: empty set"), "{out}");
    assert!(
        !root.join("target").exists(),
        "no rustdoc is run for an empty set"
    );
    let lines = keep_log(&log, "bd023_03_empty_set.jsonl");
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].contains("\"stage\":\"no-promotion/scope\"")
            && lines[0].contains("\"outcome\":\"PENDING\"")
    );
    assert!(lines[0].contains("NotApplicable"));
}

#[test]
fn the_real_registries_parse_and_the_m0_numerical_set_is_empty() {
    let repo = repo_root();
    let config = AuthorityConfig::load(&repo.join("registries/authority_types.toml"))
        .expect("authority registry");
    assert_eq!(config.layers, vec!["L2".to_owned(), "L3".to_owned()]);
    assert!(config.crates.contains(&"fchem_admit".to_owned()));
    assert!(
        config
            .types
            .contains(&("fs_evidence".to_owned(), "AdmittedColor".to_owned()))
    );
    let schedule = Schedule::parse(
        &std::fs::read_to_string(repo.join("registries/schedule.toml")).expect("schedule"),
    )
    .expect("schedule parses");
    let meta = xtask::check_oracles::load_no_deps_metadata(Some(&repo)).expect("metadata");
    let present: Vec<String> = workspace_packages(&meta)
        .into_iter()
        .map(|p| p.name)
        .collect();
    let set = numerical_packages(&schedule, &config, &present);
    println!(
        "numerical-only packages present: {set:?} (of {} fchem-* packages)",
        present.len()
    );
    // The schedule names the rungs; none is created at M0 (BD-017's schedule), so the lint passes on the empty set.
    assert!(
        set.is_empty(),
        "a numerical-only package now exists; the real-workspace no-promotion run covers it: {set:?}"
    );
    let hypothetical = numerical_packages(
        &schedule,
        &config,
        &["fchem-rung-gc".to_owned(), "fchem-claim".to_owned()],
    );
    assert_eq!(
        hypothetical,
        vec!["fchem-rung-gc".to_owned()],
        "the schedule's L2 rung is in scope by name"
    );
}

#[test]
fn a_malformed_authority_registry_refuses() {
    let ok = "schema = \"fchem.authority-types.v1\"\n[numerical_only]\nlayers = [\"L2\"]\n\
              [[authority_type]]\nid = \"fs-evidence::AdmittedColor\"\ncrate = \"fs-evidence\"\nname = \"AdmittedColor\"\n";
    assert!(AuthorityConfig::parse(ok).is_ok());
    for (bad, needle) in [
        (ok.replace("v1", "v0"), "schema"),
        (
            ok.replace(
                "id = \"fs-evidence::AdmittedColor\"",
                "id = \"fs-evidence::Other\"",
            ),
            "is not",
        ),
        (ok.replace("layers = [\"L2\"]", "layers = []"), "layers"),
        (ok.replace("name = \"AdmittedColor\"\n", ""), "no `name`"),
    ] {
        let e = AuthorityConfig::parse(&bad).expect_err(needle);
        assert!(e.contains(needle), "{e}");
    }
}
