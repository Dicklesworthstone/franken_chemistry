#![forbid(unsafe_code)]
//! BD-059.03, the structural rules that read more than one row: rule 4 (replay scope by the weakest owner, with a seeded
//! property over owner sets of size 1..=8), rule 9's chaotic-trajectory code, rule 14's `dur_rung` on durability rows,
//! the §49.5 notes and proxy-row checks, and the month-6 freeze. Each planted and honest; one §56.0 line per case.
//!
//! What green does NOT prove: that an owner's `## Determinism class` table is true of its code (CG5-01), that a notes
//! sentence without digits makes no claim, that a gate record's stated subject is the one it ran on, or that any freeze
//! record exists (none does: KILL-VV-01 and KILL-WEDGE-06 have not fired).

mod chem_claims_support;

use std::collections::BTreeMap;
use std::time::Instant;

use chem_claims_support::{
    CASES, Rng, base_seed, d, details, line, live_context, log, seed_registry, seed_row,
};
use xtask::check_chem_claims::check;
use xtask::check_chem_claims::model::{
    ClaimClass, ClaimForm, Determinism, DurRung, NumericalKind, PropositionKind,
};
use xtask::check_chem_claims::structural::{
    self, FreezeRecord, OwnerDet, Provenance, Rule4, compose, owner_det,
};

const SEED: u64 = 0x5eed_0059_0003;
const SCOPES: [Determinism; 4] = [
    Determinism::None,
    Determinism::OneHost,
    Determinism::SameIsa,
    Determinism::CrossIsa,
];
const ELEMENTS: &str = "elements/sr0-ciaaw-pack/standard-atomic-weight-interval";
const TOUCH: &str = "touch/wk-pcm-composite-contact-transient/contact-temperature";

fn contract(scopes: &[&str], single_isa: bool) -> String {
    let mut s = String::from("# c\n\n## Determinism class\n\n");
    if single_isa {
        s.push_str("Single-ISA branch (OPEN-SUB-102): the declared replay scope is `same-isa` until a second-ISA run exists.\n\n");
    }
    s.push_str("| Operation | Replay scope | Stochastic estimand |\n|---|---|---|\n");
    for (i, sc) in scopes.iter().enumerate() {
        s.push_str(&format!("| op{i} | `{sc}` | none |\n"));
    }
    s.push_str("\n## Next\n\n| Replay scope |\n|---|\n| `none` |\n");
    s
}

#[test]
fn rule_4_owner_tables_parse_to_their_weakest_scope() {
    let t = Instant::now();
    let cases = [
        (
            contract(&["cross-isa", "cross-isa"], false),
            Determinism::CrossIsa,
        ),
        (
            contract(&["cross-isa", "cross-isa"], true),
            Determinism::SameIsa,
        ),
        (
            contract(&["cross-isa", "one-host (FMA)"], false),
            Determinism::OneHost,
        ),
        (
            contract(&["same-isa", "fast-mode"], false),
            Determinism::None,
        ),
        (String::from("# no table\n"), Determinism::None),
    ];
    let got: Vec<Determinism> = cases.iter().map(|(c, _)| owner_det(c).ceiling).collect();
    let want: Vec<Determinism> = cases.iter().map(|(_, w)| *w).collect();
    let ok = got == want;
    log(
        "bd059_03_rule_4_tables.jsonl",
        &[line(
            "BD-059.03",
            "chem-claims/rule-4/owner-tables",
            &[("cases", d(&format!("{want:?}")))],
            ok,
            t,
        )],
    );
    assert_eq!(got, want);
}

#[test]
fn rule_4_property_composed_scope_is_the_weakest_owners() {
    let seed = base_seed(SEED);
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let base = seed_row(TOUCH);
    for case in 0..CASES {
        let t = Instant::now();
        let mut rng = Rng(seed ^ case.wrapping_mul(0x2545_f491));
        let n = 1 + rng.below(8);
        let scopes: Vec<Determinism> = (0..n).map(|_| rng.pick(&SCOPES)).collect();
        let weakest = *scopes.iter().min().expect("non-empty");
        let mut owners = BTreeMap::new();
        let mut row = base.clone();
        row.owner_crates = (0..n).map(|i| format!("fchem-owner-{i}")).collect();
        for (i, s) in scopes.iter().enumerate() {
            owners.insert(
                format!("fchem-owner-{i}"),
                OwnerDet {
                    ceiling: *s,
                    stochastic: false,
                },
            );
        }
        row.stochastic_estimand = None;
        row.determinism = rng.pick(&SCOPES);
        let composed = compose(&scopes) == weakest;
        let verdict = structural::rule4(&row, &owners);
        let decided = match &verdict {
            Rule4::Fail(_) => row.determinism > weakest,
            Rule4::Pass => row.determinism <= weakest,
            Rule4::Undecided(_) => false,
        };
        // One owner absent: never a pass above `none` unless already refused by the existing owners.
        let mut partial = owners.clone();
        let dropped = format!("fchem-owner-{}", rng.below(n));
        partial.remove(&dropped);
        let known = row
            .owner_crates
            .iter()
            .filter_map(|o| partial.get(o).map(|x| x.ceiling))
            .min()
            .unwrap_or(Determinism::CrossIsa);
        let pv = structural::rule4(&row, &partial);
        let partial_ok = match &pv {
            Rule4::Fail(_) => row.determinism > known,
            Rule4::Undecided(a) => {
                row.determinism <= known
                    && row.determinism != Determinism::None
                    && a == &vec![dropped.clone()]
            }
            Rule4::Pass => row.determinism == Determinism::None,
        };
        let ok = composed && decided && partial_ok;
        if !ok {
            fail.push(format!(
                "seed {seed} case {case}: scopes {scopes:?}, declared {}, full {verdict:?}, without {dropped} {pv:?}",
                row.determinism
            ));
        }
        lines.push(line(
            "BD-059.03",
            "chem-claims/rule-4/property-weakest-owner",
            &[
                ("seed", format!("seed:{seed}")),
                ("owners", d(&format!("{scopes:?}"))),
            ],
            ok,
            t,
        ));
    }
    log("bd059_03_rule_4_property.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn rule_4_live_owners_fail_a_scope_above_the_weakest_and_list_absent_owners_undecided() {
    let t = Instant::now();
    let ctx = live_context();
    let honest = check::check(&seed_registry(), "b3:x", &ctx);
    let mut planted = seed_row(ELEMENTS);
    planted.determinism = Determinism::CrossIsa;
    let got = details(&ctx, planted, "rule-4");
    let undecided: Vec<&String> = honest
        .undecided
        .iter()
        .filter(|(r, _, _)| *r == "rule-4")
        .map(|(_, s, _)| s)
        .collect();
    let ok = !honest.has_rule("rule-4")
        && got.len() == 1
        && got[0].contains("exceeds the weakest owner's ceiling same-isa")
        && undecided.iter().any(|s| s.starts_with("viscoelastic/"))
        && !undecided.iter().any(|s| s.starts_with("md-alkane/"));
    log(
        "bd059_03_rule_4_live.jsonl",
        &[line(
            "BD-059.03",
            "chem-claims/rule-4/live",
            &[("row", d(ELEMENTS))],
            ok,
            t,
        )],
    );
    assert!(ok, "planted {got:?}; undecided {undecided:?}; {honest}");
}

fn refusal_row(image: &str, class: ClaimClass) -> xtask::check_chem_claims::model::Row {
    let mut r = seed_row(TOUCH);
    r.key.subject_family = "md-alkane".into();
    r.key.numerical_image = image.into();
    r.key.qoi = "trajectory".into();
    r.proposition_kind = PropositionKind::Refusal;
    r.claim_class = class;
    r.claim_form = ClaimForm::NoUsefulBound;
    r.numerical_kind = NumericalKind::NoClaim;
    r.permitted_uses.clear();
    r.evidence_action_plan = Some("NoKnownIdentifyingAction".into());
    r
}

#[test]
fn rule_9_and_14_chaotic_code_refusal_names_and_durability_rungs() {
    let ctx = live_context();
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let mut durability = seed_row(TOUCH);
    durability.key.qoi = "durability-cycles".into();
    let mut durable_ok = durability.clone();
    durable_ok.dur_rung = Some(DurRung::Dur1);
    let cases = [
        (
            "rule-9",
            "chaotic-on-its-code",
            refusal_row(
                "refusal-gym-chaotic-target",
                ClaimClass::ExactLongChaoticTrajectory,
            ),
            false,
        ),
        (
            "rule-9",
            "chaotic-on-another-code",
            refusal_row(
                "refusal-dur-service-life",
                ClaimClass::ExactLongChaoticTrajectory,
            ),
            true,
        ),
        (
            "rule-9",
            "refusal-names-its-code",
            refusal_row("refusal-dur-service-life", ClaimClass::None),
            false,
        ),
        (
            "rule-9",
            "refusal-without-a-code",
            refusal_row("md-trajectory-refusal", ClaimClass::None),
            true,
        ),
        (
            "rule-9",
            "retired-or-unknown-area",
            refusal_row("refusal-zzz-anything", ClaimClass::None),
            true,
        ),
        ("rule-14", "durability-without-dur-rung", durability, true),
        ("rule-14", "durability-with-dur-rung", durable_ok, false),
    ];
    for (rule, name, r, refused) in cases {
        let t = Instant::now();
        let got = details(&ctx, r, rule);
        let ok = got.is_empty() != refused;
        if !ok {
            fail.push(format!(
                "{rule} {name}: refused {refused}, observed {got:?}"
            ));
        }
        lines.push(line(
            "BD-059.03",
            &format!("chem-claims/{rule}/{name}"),
            &[("case", d(name))],
            ok,
            t,
        ));
    }
    log("bd059_03_rule_9_14.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn notes_numbers_must_be_carried_by_a_field_and_identifiers_are_not_numbers() {
    let ctx = live_context();
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let cases = [
        ("modulus 26.5 MPa at room temperature", true),
        ("bound 1e-9 per step", true),
        ("ratio 1/2 of the dose", true),
        ("GF-05 and ER-E1 under §49.3 at 1hz, CG3-07", false),
        ("budget measured at 16 GiB", false),
        ("no numbers at all", false),
    ];
    for (i, (notes, refused)) in cases.iter().enumerate() {
        let t = Instant::now();
        let mut r = seed_row(TOUCH);
        r.notes = (*notes).into();
        if notes.contains("16 GiB") {
            r.budget_row = Some(xtask::check_chem_claims::model::BudgetRow {
                ram_gib: "16".into(),
                cores: "8".into(),
                wall_s: "3600".into(),
                receipt: "b3:r".into(),
            });
        }
        let got = details(&ctx, r, "notes");
        let ok = got.is_empty() != *refused;
        if !ok {
            fail.push(format!(
                "notes {notes:?}: refused {refused}, observed {got:?}"
            ));
        }
        lines.push(line(
            "BD-059.03",
            &format!("chem-claims/notes/{i}"),
            &[("notes", d(notes))],
            ok,
            t,
        ));
    }
    let honest = check::check(&seed_registry(), "b3:x", &ctx);
    if honest.has_rule("notes") {
        fail.push(format!("seed notes: {honest}"));
    }
    log("bd059_03_notes.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn proxy_rows_are_classified_from_provenance_never_from_the_tag() {
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let p = |tested: &str, target: &str| {
        Some(Provenance {
            tested: Some(tested.into()),
            target: Some(target.into()),
        })
    };
    let row = |notes: &str, family: &str, journeys: bool| {
        let mut r = seed_row(TOUCH);
        r.notes = notes.into();
        r.key.subject_family = family.into();
        if !journeys {
            r.journeys.clear();
        }
        r
    };
    let cases = [
        (
            "untagged-proxy",
            row("a surrogate", "pcm-proxy", true),
            vec![p("pcm-proxy", "touch")],
            true,
        ),
        (
            "tagged-proxy",
            row("proxy for touch", "pcm-proxy", true),
            vec![p("pcm-proxy", "touch")],
            false,
        ),
        (
            "tag-without-proxy",
            row("proxy", "touch", true),
            vec![p("touch", "touch")],
            true,
        ),
        (
            "mislabelled-subject",
            row("proxy for touch", "touch", true),
            vec![p("pcm-proxy", "touch")],
            true,
        ),
        (
            "proxy-without-journeys",
            row("proxy", "pcm-proxy", false),
            vec![p("pcm-proxy", "touch")],
            true,
        ),
        (
            "unresolved-provenance",
            row("plain", "touch", true),
            vec![None],
            true,
        ),
        (
            "direct-evidence",
            row("plain", "touch", true),
            vec![p("touch", "touch")],
            false,
        ),
        (
            "no-executed-evidence",
            row("plain", "touch", true),
            vec![],
            false,
        ),
    ];
    for (name, r, records, refused) in cases {
        let t = Instant::now();
        let got = structural::proxy_failures(&r, &records);
        let ok = got.is_empty() != refused;
        if !ok {
            fail.push(format!("{name}: refused {refused}, observed {got:?}"));
        }
        lines.push(line(
            "BD-059.03",
            &format!("chem-claims/proxy-rows/{name}"),
            &[("case", d(name))],
            ok,
            t,
        ));
    }
    log("bd059_03_proxy.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn month_6_freeze_refuses_added_rows_while_in_force_and_fails_closed_without_a_base() {
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let base = seed_registry();
    let mut added = base.clone();
    let mut extra = seed_row(TOUCH);
    extra.key.qoi = "contact-temperature-added".into();
    added.rows.push(extra);
    let fired = |kill: &str, cleared: Option<&str>| FreezeRecord {
        kill: kill.into(),
        fired: "delivery/kill-vv-01/fired.json".into(),
        cleared_by: cleared.map(str::to_owned),
    };
    let mut ctx = live_context();
    let cases: [(
        &str,
        Vec<FreezeRecord>,
        bool,
        &xtask::check_chem_claims::model::Registry,
        bool,
    ); 6] = [
        (
            "kill-vv-01-added-row",
            vec![fired("KILL-VV-01", None)],
            true,
            &added,
            true,
        ),
        (
            "kill-wedge-06-added-row",
            vec![fired("KILL-WEDGE-06", None)],
            true,
            &added,
            true,
        ),
        (
            "in-force-no-base",
            vec![fired("KILL-VV-01", None)],
            false,
            &base,
            true,
        ),
        (
            "in-force-no-addition",
            vec![fired("KILL-VV-01", None)],
            true,
            &base,
            false,
        ),
        (
            "cleared-added-row",
            vec![fired(
                "KILL-VV-01",
                Some("delivery/kill-vv-01/cleared.json"),
            )],
            true,
            &added,
            false,
        ),
        ("unset-added-row", vec![], true, &added, false),
    ];
    for (name, records, with_base, reg, refused) in cases {
        let t = Instant::now();
        ctx.freeze = records;
        ctx.base = with_base.then(|| base.clone());
        let v = check::check(reg, "b3:x", &ctx);
        let ok = v.has_rule("month-6-freeze") == refused;
        if !ok {
            fail.push(format!("{name}: refused {refused}, observed {v}"));
        }
        lines.push(line(
            "BD-059.03",
            &format!("chem-claims/month-6-freeze/{name}"),
            &[("case", d(name))],
            ok,
            t,
        ));
    }
    let t = Instant::now();
    let parsed = structural::parse_freeze(
        "schema = \"fchem-row-freeze-v1\"\n[[record]]\nkill = \"KILL-VV-01\"\nfired = \"delivery/f.json\"\n",
    );
    let refused_kill = structural::parse_freeze(
        "schema = \"fchem-row-freeze-v1\"\n[[record]]\nkill = \"KILL-VV-02\"\nfired = \"delivery/f.json\"\n",
    );
    let ok = parsed
        .as_ref()
        .is_ok_and(|r| r.len() == 1 && r[0].cleared_by.is_none())
        && refused_kill.is_err();
    if !ok {
        fail.push(format!(
            "freeze record reader: {parsed:?} / {refused_kill:?}"
        ));
    }
    lines.push(line(
        "BD-059.03",
        "chem-claims/month-6-freeze/reader",
        &[("case", d("reader"))],
        ok,
        t,
    ));
    log("bd059_03_freeze.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}
