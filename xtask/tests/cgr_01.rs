#![forbid(unsafe_code)]
//! G-VV-CGR-01, `check-chem-claims` both ways (plan §48.10; BD-059.09). Every arm has a planted test that must see the
//! gate fail for the stated reason and an honest test that must see it pass; each logs one §56.0 line
//! (`cgr-01/<arm>/<planted|honest>`). Arms: PD-52 (a changed implementation under unchanged test names, a changed
//! fixture the gate reads, a `green` row with `provider_scope: null`; the same row `ungated` passes its
//! provider-independent floor), publish-and-recheck (an undeclared read is refused digest reuse; an out-of-tree
//! exact-revision receipt and an in-tree execution-input-digest receipt each stay fresh across the receipt-only
//! commit), the rule-6 map (unsupported, unmapped and mismatched rows fail; the seed rows pass their floor), PD-450's
//! five mismatched-certificate arms, and PD-253 (a JSON `true` in a flag field).
//!
//! What green does NOT prove: that any committed row is green, that a receipt's outcomes were produced by
//! the run it names (BD-136), or the clauses `check-chem-claims` lists as fail-closed or not checked.

mod chem_claims_support;

use std::collections::BTreeSet;
use std::process::Command;
use std::time::Instant;

use chem_claims_support::{
    GATE, REV_A, REV_B, commit_receipt, context_with, d, green_row, line, live_context, log,
    publish_receipt, receipt, registry, root, scratch, seed_registry, seed_row_before_any_run,
    workspace, write,
};
use xtask::check_chem_claims::check::{self, ClaimsVerdict, Context};
use xtask::check_chem_claims::floor::FloorMap;
use xtask::check_chem_claims::model::{
    ClaimClass, ClaimForm, Exactness, GateState, NumericalKind, PermittedUse, PropositionKind,
    Registry, Row, UseKind,
};
use xtask::check_chem_claims::receipts;

/// Log the arm's line and assert its direction.
fn arm(arm: &str, planted: bool, ok: bool, input: &str, why: String) {
    let t = Instant::now();
    let dir = if planted { "planted" } else { "honest" };
    log(
        &format!("cgr_01_{}_{dir}.jsonl", arm.replace('-', "_")),
        &[line(
            "BD-059.09",
            &format!("cgr-01/{arm}/{dir}"),
            &[("input", d(input))],
            ok,
            t,
        )],
    );
    assert!(ok, "cgr-01 {arm} {dir}: {why}");
}

fn row_findings(v: &ClaimsVerdict, key: &str, rule: &str) -> Vec<String> {
    v.findings
        .iter()
        .filter(|f| f.rule == rule && f.row == key)
        .map(|f| f.detail.clone())
        .collect()
}

/// The PD-52 row: X-Exact, so its provider-independent floor is G-VV-CG5-01 alone.
fn pd52_row(last_run: Option<&str>) -> Row {
    let mut r = green_row(last_run);
    r.exactness = BTreeSet::from([Exactness::Exact]);
    r
}

/// A stored-green PD-52 row whose receipt (at another revision) is reused by digest, then `mutate` changes an input.
fn pd52_planted(name: &str, mutate: &str, text: &str) -> (ClaimsVerdict, String) {
    let probe = pd52_row(None);
    let env = workspace(name, std::slice::from_ref(&probe), REV_A);
    let reference = commit_receipt(&env, "reused", &receipt(&env, &probe, Some(REV_B)));
    let mut r = pd52_row(Some(&reference));
    r.gate = GateState::Green;
    let fresh_before = receipts::derive(&r, &env).state == GateState::Green;
    write(&env.root, mutate, text);
    let v = check::check(&registry(vec![r.clone()]), "b3:planted", &context_with(env));
    assert!(fresh_before, "the receipt was fresh before the change");
    (v, r.key.to_string())
}

/// The same row `ungated` with `provider_scope: null`: rules 2 and 6 pass on its provider-independent floor.
fn pd52_honest() -> (bool, String) {
    let mut r = pd52_row(None);
    r.provider_scope = None;
    r.gate = GateState::Ungated;
    let env = workspace("pd52-honest", std::slice::from_ref(&r), REV_A);
    let ctx = context_with(env);
    let v = check::check(&registry(vec![r.clone()]), "b3:honest", &ctx);
    let key = r.key.to_string();
    let ok =
        row_findings(&v, &key, "rule-2").is_empty() && row_findings(&v, &key, "rule-6").is_empty();
    (ok, format!("{v}"))
}

#[test]
fn cgr_01_planted_pd52_changed_implementation_fails() {
    let (v, key) = pd52_planted(
        "pd52-impl",
        "src/lib.rs",
        "pub fn evaluate(x: f64) -> f64 { x * 2.5 }\n",
    );
    let got = row_findings(&v, &key, "rule-2");
    arm(
        "pd52-changed-implementation",
        true,
        !v.is_ok() && got.iter().any(|m| m.contains("dependency digest changed")),
        "src/lib.rs",
        format!("{got:?}"),
    );
}

#[test]
fn cgr_01_honest_pd52_changed_implementation_row_ungated_passes() {
    let (ok, why) = pd52_honest();
    arm("pd52-changed-implementation", false, ok, "ungated", why);
}

#[test]
fn cgr_01_planted_pd52_changed_fixture_fails() {
    let (v, key) = pd52_planted(
        "pd52-fixture",
        "fixtures/case.tsv",
        "case\tvalue\nc1\t1.6\n",
    );
    let got = row_findings(&v, &key, "rule-2");
    arm(
        "pd52-changed-fixture",
        true,
        !v.is_ok() && got.iter().any(|m| m.contains("fixture digest changed")),
        "fixtures/case.tsv",
        format!("{got:?}"),
    );
}

#[test]
fn cgr_01_honest_pd52_changed_fixture_row_ungated_passes() {
    let (ok, why) = pd52_honest();
    arm("pd52-changed-fixture", false, ok, "ungated", why);
}

#[test]
fn cgr_01_planted_pd52_null_provider_green_fails() {
    let probe = pd52_row(None);
    let env = workspace("pd52-null", std::slice::from_ref(&probe), REV_A);
    let reference = commit_receipt(&env, "fresh", &receipt(&env, &probe, Some(REV_A)));
    let mut r = pd52_row(Some(&reference));
    r.provider_scope = None;
    r.gate = GateState::Green;
    let v = check::check(&registry(vec![r.clone()]), "b3:planted", &context_with(env));
    let key = r.key.to_string();
    let six = row_findings(&v, &key, "rule-6");
    let two = row_findings(&v, &key, "rule-2");
    arm(
        "pd52-null-provider-green",
        true,
        six.iter().any(|m| m.starts_with("null-provider-green")) && !two.is_empty(),
        "provider_scope:null",
        format!("rule-6 {six:?}; rule-2 {two:?}"),
    );
}

#[test]
fn cgr_01_honest_pd52_null_provider_row_ungated_passes() {
    let (ok, why) = pd52_honest();
    arm("pd52-null-provider-green", false, ok, "ungated", why);
}

#[test]
fn cgr_01_planted_publish_and_recheck_undeclared_read_is_refused_reuse() {
    let probe = pd52_row(None);
    let env = workspace("publish-undeclared", std::slice::from_ref(&probe), REV_A);
    let mut rc = receipt(&env, &probe, Some(REV_B));
    rc.observed_reads.insert("undeclared/extra.toml".into());
    let mut r = pd52_row(Some(&commit_receipt(&env, "undeclared", &rc)));
    r.gate = GateState::Green;
    let v = check::check(&registry(vec![r.clone()]), "b3:planted", &context_with(env));
    let got = row_findings(&v, &r.key.to_string(), "rule-2");
    arm(
        "publish-and-recheck",
        true,
        got.iter()
            .any(|m| m.contains("outside its declared input set")),
        "undeclared/extra.toml",
        format!("{got:?}"),
    );
}

#[test]
fn cgr_01_honest_publish_and_recheck_both_receipts_stay_fresh_across_the_receipt_only_commit() {
    // Candidate C1 (REV_A): two rows; the gate runs at C1 and publishes an exact-revision receipt out of tree for row X
    // and commits an execution-input-digest receipt (revision null) in tree for row Y. The rows cannot cite a receipt
    // of their own revision, so at C1 row X's receipt is found in the store by revision and both derive green.
    let x = pd52_row(None);
    let mut y = pd52_row(None);
    y.key.qoi = "contact-temperature-digest".into();
    let mut env = workspace("publish-honest", &[x.clone(), y.clone()], REV_A);
    let store = scratch("publish-honest-ledger");
    env.store = Some(store.clone());
    let address = publish_receipt(&store, &receipt(&env, &x, Some(REV_A)));
    let in_tree = commit_receipt(&env, "y-digest", &receipt(&env, &y, None));
    let at_c1 = receipts::derive(&x, &env).state == GateState::Green;
    let digests_c1 =
        receipts::compute_digests(&env.root, &chem_claims_support::declared()).expect("digests");
    // The receipt-only commit C2 (REV_B): the rows cite their receipts and store `green`; nothing else changes.
    let mut x2 = pd52_row(Some(&address));
    x2.gate = GateState::Green;
    let mut y2 = y.clone();
    y2.gate_evidence.get_mut(GATE).expect("entry").last_run = Some(in_tree);
    y2.gate = GateState::Green;
    write(
        &env.root,
        "fchem-claims.json",
        &registry(vec![x2.clone(), y2.clone()]).render(),
    );
    env.candidate_rev = Some(REV_B.into());
    let digests_c2 =
        receipts::compute_digests(&env.root, &chem_claims_support::declared()).expect("digests");
    let v = check::check(
        &registry(vec![x2.clone(), y2.clone()]),
        "b3:honest",
        &context_with(env),
    );
    let fresh = v.tallies.iter().all(|t| t.derived == GateState::Green) && !v.has_rule("rule-2");
    arm(
        "publish-and-recheck",
        false,
        at_c1 && digests_c1 == digests_c2 && fresh && v.tallies.len() == 2,
        &address,
        format!(
            "C1 green {at_c1}; digest kept {}; {v}",
            digests_c1 == digests_c2
        ),
    );
}

fn floor() -> FloorMap {
    FloorMap::load(root()).expect("map")
}

#[test]
fn cgr_01_planted_rule6_map_refusals_fail() {
    let ctx = live_context();
    let mut unsupported =
        seed_row_before_any_run("touch/wk-pcm-composite-contact-transient/contact-temperature");
    unsupported.claim_class = ClaimClass::BroadbandSpectrum;
    let mut unmapped = seed_row_before_any_run("species-thermo/nasa9-bridge/cp-h-s-consistency");
    unmapped.key.numerical_image = "nasa7-bridge".into();
    let mut mismatched =
        seed_row_before_any_run("elements/sr0-ciaaw-pack/standard-atomic-weight-interval");
    mismatched.claim_class = ClaimClass::RootOrEventTime;
    let mut regime = seed_row_before_any_run("foam/sr2-gibson-ashby/relative-modulus");
    regime.claim_class = ClaimClass::DutyCycleReliability;
    let mut seen = Vec::new();
    for (r, class) in [
        (unsupported, "unsupported"),
        (unmapped, "no-map-row"),
        (mismatched, "class-mismatch"),
        (regime, "class-mismatch"),
    ] {
        let key = r.key.to_string();
        let v = check::check(&registry(vec![r]), "b3:planted", &ctx);
        seen.push(
            row_findings(&v, &key, "rule-6")
                .iter()
                .any(|m| m.starts_with(class)),
        );
    }
    arm(
        "rule6-map",
        true,
        seen.iter().all(|x| *x),
        "map",
        format!("{seen:?}"),
    );
}

#[test]
fn cgr_01_honest_rule6_seed_rows_pass_their_floor() {
    let m = floor();
    let reg = seed_registry();
    let bad: Vec<String> = reg
        .rows
        .iter()
        .filter(|r| !m.check_row(r).is_empty())
        .map(|r| r.key.to_string())
        .collect();
    arm(
        "rule6-map",
        false,
        bad.is_empty() && reg.rows.len() == 18,
        "seed",
        format!("{bad:?}"),
    );
}

/// PD-450 arm `n` planted (`true`) or honest, checked against rule 6 and the floor-derived rule-8 ceiling.
fn pd450(planted: bool, n: usize) -> (bool, String) {
    let ctx = live_context();
    let (r, rule, want): (Row, &str, &str) = match (n, planted) {
        (1, true) => {
            let mut r = seed_row_before_any_run("molgraph/sr0-canonical-label/structure-identity");
            r.claim_class = ClaimClass::ConservedQuantity;
            (r, "rule-6", "class-mismatch")
        }
        (2, true) => {
            let mut r = seed_row_before_any_run("viscoelastic/prony-wlf/storage-modulus-1hz");
            r.permitted_uses.insert(PermittedUse {
                kind: UseKind::AbsoluteThreshold,
                scope: None,
            });
            (r, "rule-8", "uses-ceiling")
        }
        (3, true) => {
            let mut r = seed_row_before_any_run("foam/sr2-gibson-ashby/relative-modulus");
            r.claim_class = ClaimClass::LongHorizonMeanLoad;
            (r, "rule-6", "class-mismatch")
        }
        (4, true) => {
            let mut r = seed_row_before_any_run("md-alkane/sr3-trappe-ua-nvt/liquid-density");
            r.gate_battery.remove("G-VV-CG2-61");
            r.gate_battery.remove("G-VV-CG3-60");
            (r, "rule-6", "missing-floor-gate")
        }
        (5, true) => (
            refusal(ClaimClass::ExactLongChaoticTrajectory),
            "rule-6",
            "class-mismatch",
        ),
        (5, false) => (refusal(ClaimClass::None), "rule-6", ""),
        (2, false) => (
            seed_row_before_any_run("viscoelastic/prony-wlf/storage-modulus-1hz"),
            "rule-8",
            "",
        ),
        (4, false) => (
            seed_row_before_any_run("md-alkane/sr3-trappe-ua-nvt/liquid-density"),
            "rule-6",
            "",
        ),
        (_, false) => {
            let r = seed_row_before_any_run("foam/sr2-gibson-ashby/relative-modulus");
            assert!(
                !r.gate_battery.contains("G-VV-CG2-03") && !r.gate_battery.contains("G-VV-CG1-05")
            );
            (r, "rule-6", "")
        }
        _ => unreachable!("five arms"),
    };
    let key = r.key.to_string();
    let v = check::check(&registry(vec![r]), "b3:pd450", &ctx);
    let got = row_findings(&v, &key, rule);
    let ok = if planted {
        got.iter().any(|m| m.starts_with(want))
    } else {
        got.is_empty()
    };
    (ok, format!("{rule}: {got:?}"))
}

/// A service-life refusal row (`FCHEM-DUR-SERVICE-LIFE`) with the refusal floor's battery.
fn refusal(class: ClaimClass) -> Row {
    let mut r =
        seed_row_before_any_run("touch/wk-pcm-composite-contact-transient/contact-temperature");
    r.key.subject_family = "adhesive".into();
    r.key.numerical_image = "refusal-dur-service-life".into();
    r.key.qoi = "claim".into();
    r.proposition_kind = PropositionKind::Refusal;
    r.claim_class = class;
    r.claim_form = ClaimForm::NoUsefulBound;
    r.numerical_kind = NumericalKind::NoClaim;
    r.exactness = BTreeSet::from([Exactness::Exact]);
    r.permitted_uses.clear();
    r.gate_battery = ["G-CLM-06", "G-VV-CG5-01", "G-GYM-03"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    r.evidence_action_plan = Some("NoKnownIdentifyingAction".into());
    r
}

#[test]
fn cgr_01_planted_pd450_graph_row_with_balance_certificate_fails() {
    let (ok, why) = pd450(true, 1);
    arm("pd450-graph-balance", true, ok, "molgraph", why);
}

#[test]
fn cgr_01_honest_pd450_graph_balance_gibson_ashby_passes() {
    let (ok, why) = pd450(false, 1);
    arm("pd450-graph-balance", false, ok, "foam", why);
}

#[test]
fn cgr_01_planted_pd450_prony_exact_evaluation_as_physical_grant_fails() {
    let (ok, why) = pd450(true, 2);
    arm("pd450-prony-grant", true, ok, "prony-wlf", why);
}

#[test]
fn cgr_01_honest_pd450_prony_rank_only_passes() {
    let (ok, why) = pd450(false, 2);
    arm("pd450-prony-grant", false, ok, "prony-wlf", why);
}

#[test]
fn cgr_01_planted_pd450_gibson_ashby_typed_long_horizon_mean_load_fails() {
    let (ok, why) = pd450(true, 3);
    arm("pd450-gibson-ashby-lhml", true, ok, "foam", why);
}

#[test]
fn cgr_01_honest_pd450_gibson_ashby_without_ewald_or_ensemble_gate_passes() {
    let (ok, why) = pd450(false, 3);
    arm("pd450-gibson-ashby-lhml", false, ok, "foam", why);
}

#[test]
fn cgr_01_planted_pd450_md_density_without_cg2_61_cg3_60_fails() {
    let (ok, why) = pd450(true, 4);
    arm("pd450-md-sampler", true, ok, "md-alkane", why);
}

#[test]
fn cgr_01_honest_pd450_md_density_with_its_sampler_gates_passes() {
    let (ok, why) = pd450(false, 4);
    arm("pd450-md-sampler", false, ok, "md-alkane", why);
}

#[test]
fn cgr_01_planted_pd450_service_life_refusal_typed_chaotic_fails() {
    let (ok, why) = pd450(true, 5);
    let v = check::check(
        &registry(vec![refusal(ClaimClass::ExactLongChaoticTrajectory)]),
        "b3:x",
        &live_context(),
    );
    arm(
        "pd450-service-life-chaotic",
        true,
        ok && v.has_rule("rule-9"),
        "refusal-dur-service-life",
        why,
    );
}

#[test]
fn cgr_01_honest_pd450_service_life_refusal_twin_typed_none_passes() {
    let (ok, why) = pd450(false, 5);
    let v = check::check(
        &registry(vec![refusal(ClaimClass::None)]),
        "b3:x",
        &live_context(),
    );
    arm(
        "pd450-service-life-chaotic",
        false,
        ok && !v.has_rule("rule-9"),
        "refusal-dur-service-life",
        why,
    );
}

fn cli(claims: &std::path::Path) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(root())
        .args(["check-chem-claims", "--no-base", "--claims"])
        .arg(claims)
        .output()
        .expect("run xtask");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout),
    )
}

#[test]
fn cgr_01_planted_pd253_boolean_flag_is_refused() {
    let dir = scratch("pd253-planted");
    let honest = chem_claims_support::claims_before_any_run();
    let text = honest.replacen("\"live_default\": \"no\"", "\"live_default\": true", 1);
    assert_ne!(text, honest);
    write(&dir, "fchem-claims.json", &text);
    let (code, out) = cli(&dir.join("fchem-claims.json"));
    arm(
        "pd253",
        true,
        code == Some(2) && out.contains("PD-253"),
        &text,
        out,
    );
}

#[test]
fn cgr_01_honest_pd253_string_enums_pass() {
    let dir = scratch("pd253-honest");
    let text = chem_claims_support::claims_before_any_run();
    write(&dir, "fchem-claims.json", &text);
    let (code, out) = cli(&dir.join("fchem-claims.json"));
    arm("pd253", false, code == Some(0), &text, out);
}

#[test]
fn cgr_01_the_committed_registry_passes_with_its_undecided_rows_listed() {
    let reg = seed_registry();
    let ctx: Context = live_context();
    let v = check::check(&reg, "b3:seed", &ctx);
    let ok = v.is_ok()
        && v.tallies.len() == reg.rows.len()
        && !v.undecided.is_empty()
        && ctx.floor.is_some();
    arm(
        "committed-registry",
        false,
        ok,
        "fchem-claims.json",
        format!("{v}"),
    );
}

mod null_support;

#[test]
fn fw60_null_claims() {
    let original = chem_claims_support::claims_text();
    let expected = seed_registry();
    let ctx = live_context();
    let baseline = check::check(&expected, &d(&original), &ctx);
    assert!(ctx.floor.is_some() && !baseline.undecided.is_empty());
    let mut fields: Vec<_> = original.lines().collect();
    fields.swap(1, 2); // schema and owner
    let reordered = fields.join("\n");
    null_support::check(
        "G-VV-CGR-01",
        include_bytes!("cgr_01.rs"),
        &original,
        |i| null_support::json(if i % 2 == 0 { &original } else { &reordered }, i),
        |text| {
            let Ok(reg) = Registry::parse(text) else {
                return false;
            };
            let v = check::check(&reg, &d(text), &ctx);
            reg == expected
                && v.is_ok()
                && v.rows == baseline.rows
                && v.undecided == baseline.undecided
        },
    );
}
