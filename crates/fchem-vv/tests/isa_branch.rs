//! BD-062.02: the single-ISA branch record, the CG5-02 obligations it generates, the deferred cross-ISA capability,
//! and the branch's declaration rule over every crate's `CONTRACT.md` (plan §45.4, §45.5, §54.0 rules 2 and 7,
//! §54.10, §56.0 rules 3 and 4; ADR-113; OPEN-SUB-102).
//!
//! Unit: with a matrix lacking aarch64 the cross-ISA arm is deferred with owner, date and acquisition, and no record
//! shows it `PASS` or live; `Pending` and `NotApplicable` never coerce to `CriterionMet`; a would-be `cross-isa` row is
//! refused unless declared `same-isa` with single-ISA portability. Property: 200 seeded matrices; adding aarch64 turns
//! the arm live and never removes an x86-64 arm. Real tree: the branch record's matrix and deferred entry, one §56.0
//! line per obligation, and the declarations of every crate (findings exactly the recorded OPEN list).
//!
//! What green does NOT prove: that the recorded matrix matches today's fleet (the record is dated), or that any live
//! arm passed (CG5-02's run).

mod support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

use fchem_vv::gauntlet::det::isa_branch::{
    ArmState, Branch, CG5_02_CROSS_ISA, Disposition, GateRecord, Isa, IsaMatrix, Obligation,
    all_met, check_declarations, check_records, obligations, record, record_entry,
};
use fchem_vv::gauntlet::det::rows::{self, CrossClaim};
use fchem_vv::harness::log::{LogLine, b3, json_str};
use support::{Log, Rng, base_seed, case_seed, seed_input};

const RECORD: &str = "docs/delivery/SINGLE_ISA_BRANCH.md";
const CI_MATRIX: &str = "docs/delivery/CI.md";

fn ws() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn ws_text(rel: &str) -> String {
    std::fs::read_to_string(ws().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// Every crate with a `CONTRACT.md`: `crates/*/` and `xtask/`.
fn contracts() -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(ws().join("crates"))
        .expect("crates dir")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join("CONTRACT.md").is_file())
        .collect();
    dirs.sort();
    for d in dirs {
        let name = d
            .file_name()
            .and_then(|n| n.to_str())
            .expect("utf-8")
            .to_owned();
        let rel = format!("crates/{name}/CONTRACT.md");
        out.push((name, rel.clone(), ws_text(&rel)));
    }
    out.push((
        "xtask".to_owned(),
        "xtask/CONTRACT.md".to_owned(),
        ws_text("xtask/CONTRACT.md"),
    ));
    out
}

fn arm<'a>(obs: &'a [Obligation], name: &str) -> &'a Obligation {
    obs.iter()
        .find(|o| o.arm == name)
        .unwrap_or_else(|| panic!("no arm {name}"))
}

#[test]
fn a_matrix_without_aarch64_defers_the_cross_isa_arm_and_no_record_shows_it_pass() {
    let m = IsaMatrix::new(&[(Isa::X86_64, 16), (Isa::Aarch64, 0)]);
    assert_eq!(m.branch(), Branch::SingleIsa(Isa::X86_64));
    let obs = obligations(&m);
    for live in ["x86_64/debug", "x86_64/release"] {
        assert_eq!(arm(&obs, live).state, ArmState::Live, "{live}");
        assert_eq!(arm(&obs, live).initial(), Disposition::Pending);
    }
    let cross = arm(&obs, "cross-isa");
    assert_eq!(cross.state, ArmState::Deferred(CG5_02_CROSS_ISA));
    assert_eq!(cross.initial(), Disposition::NotApplicable);
    for c in [
        CG5_02_CROSS_ISA.owner,
        CG5_02_CROSS_ISA.date,
        CG5_02_CROSS_ISA.acquisition,
    ] {
        assert!(!c.trim().is_empty());
    }
    // Recording the deferred arm as met, failed or pending is refused; only NotApplicable, never counted live.
    for d in [
        Disposition::CriterionMet,
        Disposition::CriterionNotMet,
        Disposition::Pending,
    ] {
        let e =
            record(cross, d).expect_err("a deferred arm is never recorded met, failed or pending");
        assert!(e.contains("G-VV-100") && e.contains("never"), "{e}");
    }
    let na = record(cross, Disposition::NotApplicable).expect("NotApplicable");
    assert!(!na.counted_live && !na.disposition.counts_as_pass());
    // A hand-built record that counts the deferred arm live or PASS is a finding.
    for bad in [
        GateRecord {
            arm: "cross-isa".into(),
            disposition: Disposition::CriterionMet,
            counted_live: false,
        },
        GateRecord {
            arm: "cross-isa".into(),
            disposition: Disposition::NotApplicable,
            counted_live: true,
        },
    ] {
        let f = check_records(&obs, std::slice::from_ref(&bad));
        assert!(
            f.iter().any(|f| f.contains("counted live or PASS")),
            "{bad:?}: {f:?}"
        );
    }
    assert!(check_records(&obs, &[na]).is_empty());
    // A live arm is never hidden as NotApplicable.
    assert!(record(arm(&obs, "x86_64/debug"), Disposition::NotApplicable).is_err());
}

#[test]
fn pending_and_not_applicable_never_coerce_to_criterion_met() {
    use Disposition::{CriterionMet, CriterionNotMet, NotApplicable, Pending};
    assert!(CriterionMet.counts_as_pass());
    for d in [CriterionNotMet, Pending, NotApplicable] {
        assert!(!d.counts_as_pass(), "{d:?}");
        assert_ne!(d.outcome(), "PASS", "{d:?} logs as {}", d.outcome());
    }
    assert!(all_met(&[CriterionMet, CriterionMet]));
    assert!(!all_met(&[CriterionMet, NotApplicable]));
    assert!(!all_met(&[CriterionMet, Pending]));
    assert!(!all_met(&[]), "an empty fold is not a pass");
}

fn contract(prose: &str, rows: &[(&str, &str, &str)]) -> String {
    let mut s = format!(
        "# c\n\n## Determinism class\n\n{prose}\n\n| Operation | Numerical semantics | Bound provenance | Replay scope | \
         Stochastic estimand | Portability |\n|---|---|---|---|---|---|\n"
    );
    for (op, r, p) in rows {
        s.push_str(&format!(
            "| {op} | ExactValue | Proof | {r} | none | {p} |\n"
        ));
    }
    s
}

#[test]
fn a_would_be_cross_isa_row_is_refused_unless_same_isa_with_single_isa_portability() {
    let single = Branch::SingleIsa(Isa::X86_64);
    let marker = "Single-ISA branch (BD-062.02; OPEN-SUB-102): every `cross-isa` here fails closed to `same-isa` \
                  (`DeterministicPerIsa`), single-ISA portability (the x86-64 rch workers).";
    let rows = [
        ("`a`", "`cross-isa`", "shown: rch worker ISA"),
        (
            "`b`",
            "cross-isa (fails closed to same-isa until OPEN-SUB-102)",
            "shown: rch x86_64 Linux workers",
        ),
        (
            "`c`",
            "cross-isa (fails closed to same-isa until OPEN-SUB-102)",
            "shown: x86_64 and macOS arm64",
        ),
        (
            "`d`",
            "cross-isa (fails closed to same-isa until OPEN-SUB-102)",
            "n/a",
        ),
        ("`e`", "same-isa (platform ln)", "anything"),
    ];
    let f = check_declarations(
        "fchem-demo",
        &rows::parse(&contract("Per operation.", &rows)),
        single,
    );
    let got: Vec<(String, &str)> = f.iter().map(|f| (f.operation.clone(), f.rule)).collect();
    assert_eq!(
        got,
        vec![
            ("a".to_owned(), "isa-branch/cross-isa-minted"),
            ("c".to_owned(), "isa-branch/portability-not-single-isa"),
            ("d".to_owned(), "isa-branch/portability-not-single-isa"),
        ]
    );
    // With the branch marker, the bare `cross-isa` row is a would-be row declared same-isa.
    let s = rows::parse(&contract(marker, &rows));
    assert_eq!(s.rows[0].cross, CrossClaim::WouldBe);
    let f = check_declarations("fchem-demo", &s, single);
    assert!(f.iter().all(|f| f.operation != "a"), "{f:?}");
    // Off the single-ISA branch nothing is refused here (CG5-02's live cross-ISA arm mints the claim).
    let dual = IsaMatrix::new(&[(Isa::X86_64, 2), (Isa::Aarch64, 1)]).branch();
    assert!(check_declarations("fchem-demo", &rows::parse(&contract("x", &rows)), dual).is_empty());
}

/// Property (200 seeded matrices, §56.0 rule 3): adding aarch64 lanes turns the cross-ISA arm and the aarch64 arms
/// live and never removes or defers an x86-64 arm.
#[test]
fn adding_an_aarch64_lane_turns_the_arm_live_and_never_removes_x86_64() {
    let base = base_seed();
    let mut log = Log::new("bd062_02_property.jsonl");
    for i in 0..200 {
        let seed = case_seed(base, i);
        let mut rng = Rng::new(seed);
        let x86 = u32::try_from(rng.inclusive(1, 24)).expect("small");
        let before = IsaMatrix::new(&[(Isa::X86_64, x86)]);
        let added = u32::try_from(rng.inclusive(1, 4)).expect("small");
        let after = IsaMatrix::new(&[(Isa::X86_64, x86), (Isa::Aarch64, added)]);
        let (ob, oa) = (obligations(&before), obligations(&after));
        let t = Instant::now();
        let ok = arm(&ob, "cross-isa").is_deferred()
            && !arm(&oa, "cross-isa").is_deferred()
            && after.branch() == Branch::DualIsa
            && ["x86_64/debug", "x86_64/release"]
                .iter()
                .all(|a| !arm(&ob, a).is_deferred() && !arm(&oa, a).is_deferred())
            && ["aarch64/debug", "aarch64/release"]
                .iter()
                .all(|a| arm(&ob, a).is_deferred() && !arm(&oa, a).is_deferred())
            && ob.iter().all(|o| oa.iter().any(|p| p.arm == o.arm));
        log.push(
            LogLine::check("BD-062.02", format!("isa-branch/property/{i}"), t)
                .input("seed", seed_input(seed))
                .outcome(if ok { "PASS" } else { "FAIL" }),
        );
        assert!(ok, "seed {seed} (case {i}): x86 {x86}, aarch64 +{added}");
    }
    log.finish();
}

/// The matrix in force: BD-027's `docs/delivery/CI.md` when it carries the table, else the branch record's (BD-027
/// OPEN).
fn matrix() -> (IsaMatrix, &'static str, String) {
    if let Ok(text) = std::fs::read_to_string(ws().join(CI_MATRIX))
        && let Ok(m) = IsaMatrix::parse(&text)
    {
        return (m, CI_MATRIX, text);
    }
    let text = ws_text(RECORD);
    (
        IsaMatrix::parse(&text).expect("the branch record's matrix"),
        RECORD,
        text,
    )
}

#[test]
fn real_branch_record_holds_the_deferred_entry_and_logs_each_obligation() {
    let (m, source, text) = matrix();
    println!("ISA matrix from {source}: {:?}", m.lanes);
    assert_eq!(
        m.branch(),
        Branch::SingleIsa(Isa::X86_64),
        "the recorded matrix has no aarch64 lane"
    );
    let record_text = ws_text(RECORD);
    let entry = record_entry(&record_text).expect("deferred-capability entry");
    assert_eq!(entry["owner"], CG5_02_CROSS_ISA.owner);
    assert_eq!(entry["date"], CG5_02_CROSS_ISA.date);
    assert_eq!(entry["acquisition"], CG5_02_CROSS_ISA.acquisition);
    assert_eq!(entry.get("gate").map(String::as_str), Some("G-VV-CG5-02"));
    assert_eq!(entry.get("arm").map(String::as_str), Some("cross-isa"));
    assert!(record_text.contains("OPEN-SUB-102") && record_text.contains("BD-027"));
    let mut log = Log::new("bd062_02_obligations.jsonl");
    for o in obligations(&m) {
        let t = Instant::now();
        let d = o.initial();
        assert_ne!(
            d.outcome(),
            "PASS",
            "{}: no obligation is PASS before its arm runs",
            o.arm
        );
        let state = if o.is_deferred() { "deferred" } else { "live" };
        let mut line = LogLine::check("BD-062.02", format!("isa-branch/{}/{state}", o.arm), t)
            .input("matrix", b3(text.as_bytes()))
            .outcome(d.outcome())
            .extra("disposition", json_str(d.token()))
            .extra("gate", json_str(o.gate));
        if let ArmState::Deferred(c) = o.state {
            line = line
                .extra("owner", json_str(c.owner))
                .extra("date", json_str(c.date))
                .extra("acquisition", json_str(c.acquisition));
        }
        log.push(line);
    }
    log.finish();
}

/// Declarations on the real tree that the branch rule refuses, each recorded OPEN against its owner:
/// `(crate, operation, rule, why it stays open)`. A new finding fails this test; so does one that disappears.
const OPEN_DECLARATIONS: &[(&str, &str, &str, &str)] = &[];

#[test]
fn real_tree_declarations_match_the_recorded_open_list() {
    let (m, _, _) = matrix();
    let mut log = Log::new("bd062_02_declarations.jsonl");
    let mut seen = BTreeSet::new();
    for (krate, rel, text) in contracts() {
        let t = Instant::now();
        let section = rows::parse(&text);
        let f = check_declarations(&krate, &section, m.branch());
        for x in &f {
            println!("{x}");
            seen.insert((x.krate.clone(), x.operation.clone(), x.rule));
        }
        let findings: Vec<String> = f.iter().map(|x| json_str(&x.to_string())).collect();
        log.push(
            LogLine::check("BD-062.02", format!("isa-branch/declarations/{krate}"), t)
                .input(&rel, b3(text.as_bytes()))
                .outcome(if f.is_empty() { "PASS" } else { "FAIL" })
                .extra("findings", format!("[{}]", findings.join(","))),
        );
    }
    log.finish();
    let open: BTreeSet<(String, String, &str)> = OPEN_DECLARATIONS
        .iter()
        .map(|(k, o, r, _)| ((*k).to_owned(), (*o).to_owned(), *r))
        .collect();
    for (k, o, r, why) in OPEN_DECLARATIONS {
        println!("OPEN: [{r}] {k} `{o}`: {why}");
    }
    assert_eq!(
        seen, open,
        "real-tree branch declarations differ from the recorded OPEN list"
    );
}
