#![forbid(unsafe_code)]
//! BD-059.06, rules 7, 8, 11 and 12: liveness of a `green` row's battery (a declared `GateKind`; a
//! `StochasticOperatingCharacteristic` gate needs a CGR-80 envelope no reader exists for yet), permitted uses (the
//! `AbsoluteThreshold` refusals, the raw `tg-md-descriptor` ban, OPEN-VV-10's ceiling, and an exhaustive property: every
//! subset of the four uses in every order, 65 sequences, gives one verdict, while an ordered encoding is refused), `ER-V`
//! never green, and `verified-enclosure` only on the committed model-free allow-list. One §56.0 line per case.
//!
//! What green does NOT prove: rule 8's `EndpointValidation` receipt or composed-row `NL-07` checks (no input exists:
//! BD-459, BD-450.07; the first is refused fail-closed, the second is listed not checked), rule 11's admission receipt
//! (BD-049; every `ER-V` is refused), or CGR-06's harness running the pairs (BD-058).

mod chem_claims_support;

use std::collections::BTreeSet;
use std::time::Instant;

use chem_claims_support::{
    GATE, REV_A, commit_receipt, context_with, d, details, green_row, line, live_context, log,
    receipt, registry, seed_row, workspace,
};
use xtask::check_chem_claims::check;
use xtask::check_chem_claims::model::{
    DeclaredColor, ErRung, GateState, NumericalKind, PermittedUse, Registry, UseKind,
};

const USES: [&str; 4] = ["SeedPrior", "Rank", "AnchoredDelta", "AbsoluteThreshold"];

/// Every sequence of distinct uses: 1 + 4 + 12 + 24 + 24 = 65.
fn sequences() -> Vec<Vec<&'static str>> {
    let mut out = vec![Vec::new()];
    let mut frontier = vec![Vec::new()];
    for _ in 0..USES.len() {
        let mut next = Vec::new();
        for s in &frontier {
            for u in USES {
                if !s.contains(&u) {
                    let mut t: Vec<&str> = s.clone();
                    t.push(u);
                    next.push(t);
                }
            }
        }
        out.extend(next.iter().cloned());
        frontier = next;
    }
    out
}

fn rule8(v: &check::ClaimsVerdict) -> Vec<String> {
    let mut d: Vec<String> = v
        .findings
        .iter()
        .filter(|f| f.rule == "rule-8")
        .map(|f| f.detail.clone())
        .collect();
    d.sort();
    d
}

#[test]
fn rule_8_exhaustive_every_order_of_every_subset_gives_one_verdict_and_ordered_lists_are_refused() {
    let ctx = live_context();
    let seqs = sequences();
    assert_eq!(
        seqs.len(),
        65,
        "every subset of the four uses in every order"
    );
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    for key in [
        "foam/sr2-gibson-ashby/relative-modulus",
        "pu-network/sr1b-flory-stockmayer/gel-point",
        "md-alkane/sr3-trappe-ua-nvt/liquid-density",
    ] {
        let mut empty = seed_row(key);
        empty.permitted_uses.clear();
        let text = registry(vec![empty]).render();
        assert_eq!(text.matches("\"permitted_uses\": []").count(), 1);
        for seq in &seqs {
            let t = Instant::now();
            let quoted: Vec<String> = seq.iter().map(|u| format!("\"{u}\"")).collect();
            let as_set = text.replace(
                "\"permitted_uses\": []",
                &format!("\"permitted_uses\": [{}]", quoted.join(", ")),
            );
            let read = Registry::parse(&as_set).expect("a set of uses reads in any order");
            let mut canonical = seed_row(key);
            canonical.permitted_uses = seq
                .iter()
                .map(|u| PermittedUse {
                    kind: UseKind::parse(u).expect("use"),
                    scope: None,
                })
                .collect();
            let same_set = read.rows[0].permitted_uses == canonical.permitted_uses;
            let same_verdict = rule8(&check::check(&read, "b3:x", &ctx))
                == rule8(&check::check(&registry(vec![canonical]), "b3:x", &ctx));
            // An encoding that carries an order (a nested list, or a rank field) is refused by the reader.
            let nested = text.replace(
                "\"permitted_uses\": []",
                &format!("\"permitted_uses\": [[{}]]", quoted.join(", ")),
            );
            let ranked = text.replace(
                "\"permitted_uses\": []",
                &format!(
                    "\"permitted_uses\": [{}]",
                    seq.iter()
                        .enumerate()
                        .map(|(i, u)| format!("{{\"kind\": \"{u}\", \"order\": {i}}}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            );
            let ordered_refused = seq.is_empty()
                || (Registry::parse(&nested).is_err() && Registry::parse(&ranked).is_err());
            let ok = same_set && same_verdict && ordered_refused;
            if !ok {
                fail.push(format!("{key} {seq:?}: set {same_set}, verdict {same_verdict}, ordered refused {ordered_refused}"));
            }
            lines.push(line(
                "BD-059.06",
                "chem-claims/rule-8/exhaustive-order",
                &[("row", d(key)), ("sequence", d(&seq.join(",")))],
                ok,
                t,
            ));
        }
    }
    log("bd059_06_rule_8_orders.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn rule_8_absolute_threshold_refusals_and_their_honest_control() {
    let ctx = live_context();
    let abs = |key: &str| {
        let mut r = seed_row(key);
        r.permitted_uses.insert(PermittedUse {
            kind: UseKind::AbsoluteThreshold,
            scope: None,
        });
        r
    };
    let mut tg = abs("md-alkane/sr3-trappe-ua-nvt/liquid-density");
    tg.key.qoi = "tg".into();
    let mut raw = abs("pu-network/sr1b-flory-stockmayer/gel-point");
    raw.key.numerical_image = "tg-md-descriptor".into();
    let cases = [
        (
            "x-est",
            abs("foam/sr2-gibson-ashby/relative-modulus"),
            "X-Est",
        ),
        ("sr3-tg", tg, "EndpointValidation"),
        ("raw-tg-md-descriptor", raw, "tg-md-descriptor"),
        (
            "class-none-ceiling",
            abs("viscoelastic/prony-wlf/storage-modulus-1hz"),
            "OPEN-VV-10",
        ),
    ];
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    for (name, r, want) in cases {
        let t = Instant::now();
        let got = details(&ctx, r, "rule-8");
        let ok = got.iter().any(|x| x.contains(want));
        if !ok {
            fail.push(format!("{name}: expected `{want}`, observed {got:?}"));
        }
        lines.push(line(
            "BD-059.06",
            &format!("chem-claims/rule-8/planted/{name}"),
            &[("case", d(name))],
            ok,
            t,
        ));
    }
    let t = Instant::now();
    let honest = details(
        &ctx,
        abs("pu-network/sr1b-flory-stockmayer/gel-point"),
        "rule-8",
    );
    let ok = honest.is_empty();
    if !ok {
        fail.push(format!(
            "honest exact root enclosure with AbsoluteThreshold: {honest:?}"
        ));
    }
    lines.push(line(
        "BD-059.06",
        "chem-claims/rule-8/honest",
        &[("case", d("honest"))],
        ok,
        t,
    ));
    log("bd059_06_rule_8.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn rule_7_and_11_a_green_rows_battery_is_live_and_er_v_is_never_green() {
    let probe = green_row(None);
    let env = workspace("r7", std::slice::from_ref(&probe), REV_A);
    let reference = commit_receipt(&env, "fresh", &receipt(&env, &probe, Some(REV_A)));
    let mut green = green_row(Some(&reference));
    green.gate = GateState::Green;
    let ctx = context_with(env.clone());
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    // Honest: a declared DeterministicInvariant gate with a fresh receipt.
    let t = Instant::now();
    let v = check::check(&registry(vec![green.clone()]), "b3:x", &ctx);
    let ok = !v.has_rule("rule-7") && !v.has_rule("rule-2") && !v.has_rule("rule-11");
    if !ok {
        fail.push(format!("honest green: {v}"));
    }
    lines.push(line(
        "BD-059.06",
        "chem-claims/rule-7/honest",
        &[("row", d("green"))],
        ok,
        t,
    ));
    // Planted: an undeclared kind (G-VV-CG0-02 has no GateKind in gates.txt); a StochasticOperatingCharacteristic gate; ER-V.
    let t = Instant::now();
    assert_eq!(
        ctx.receipts.kinds.get("G-VV-CG0-02"),
        Some(&None),
        "test fixture expects G-VV-CG0-02 to lack a declared GateKind in gates.txt"
    );
    let mut no_kind = green.clone();
    no_kind.gate_battery.insert("G-VV-CG0-02".into());
    let got = details(&ctx, no_kind, "rule-7");
    let ok = got
        .iter()
        .any(|x| x.contains("G-VV-CG0-02 declares no GateKind"));
    if !ok {
        fail.push(format!("undeclared kind: {got:?}"));
    }
    lines.push(line(
        "BD-059.06",
        "chem-claims/rule-7/planted/no-kind",
        &[("row", d("no-kind"))],
        ok,
        t,
    ));
    let t = Instant::now();
    let mut soc_env = env.clone();
    soc_env.kinds.insert(
        GATE.into(),
        Some("StochasticOperatingCharacteristic".into()),
    );
    let got = details(&context_with(soc_env), green.clone(), "rule-7");
    let ok = got.iter().any(|x| x.contains("CGR-80 envelope"));
    if !ok {
        fail.push(format!("SOC gate: {got:?}"));
    }
    lines.push(line(
        "BD-059.06",
        "chem-claims/rule-7/planted/soc-envelope",
        &[("row", d("soc"))],
        ok,
        t,
    ));
    let t = Instant::now();
    let mut er_v = green.clone();
    er_v.er_rung = ErRung::V;
    let v = check::check(&registry(vec![er_v.clone()]), "b3:x", &ctx);
    let ok = v.has_rule("rule-11")
        && v.has_rule("rule-2")
        && v.tallies.iter().all(|t| t.derived == GateState::Ungated);
    if !ok {
        fail.push(format!("ER-V: {v}"));
    }
    lines.push(line(
        "BD-059.06",
        "chem-claims/rule-11/planted/er-v-green",
        &[("row", d("er-v"))],
        ok,
        t,
    ));
    log("bd059_06_rule_7_11.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn rule_12_verified_enclosure_only_on_the_committed_allow_list() {
    let mut ctx = live_context();
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let t = Instant::now();
    let honest = details(
        &ctx,
        seed_row("elements/sr0-ciaaw-pack/standard-atomic-weight-interval"),
        "rule-12",
    );
    let mut off_list = seed_row("molgraph/sr0-canonical-label/structure-identity");
    off_list.declared_color = DeclaredColor::VerifiedEnclosure;
    off_list.numerical_kind = NumericalKind::Exact;
    let planted = details(&ctx, off_list, "rule-12");
    ctx.floor.as_mut().expect("map").model_free_images =
        BTreeSet::from(["sr0-ciaaw-pack".to_owned()]);
    let drifted = check::check(&registry(vec![]), "b3:x", &ctx);
    let ok = honest.is_empty()
        && planted.iter().any(|x| x.contains("committed allow-list"))
        && drifted.has_rule("rule-12");
    if !ok {
        fail.push(format!(
            "honest {honest:?}; planted {planted:?}; drifted {drifted}"
        ));
    }
    lines.push(line(
        "BD-059.06",
        "chem-claims/rule-12/allow-list",
        &[("case", d("allow-list"))],
        ok,
        t,
    ));
    log("bd059_06_rule_12.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}
