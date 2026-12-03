#![forbid(unsafe_code)]
//! BD-450.07: `check-chem-claims` rule 8's grant semantics and fixtures, and the INV-CLM-70 lint arm.
//!
//! Rule 8 reads `permitted_uses` as an unordered set of the four operation kinds: a duplicate-free JSON array of labels
//! whose element order carries no meaning (§49.2) is accepted, and every representation that encodes a ladder or an
//! ordering between kinds is refused (a `ceiling`/`rank`/`level`/`order` field on a use or on the row, `<` ordering
//! syntax, an indexed object, a nested list, a comma-joined string, or a repeated label). An `AbsoluteThreshold` X-Est
//! row without an endpoint receipt is refused. The exhaustive permutation property (every subset of the four labels in
//! every order, 65 sequences, one verdict) is BD-059.06's `chem_claims_uses.rs`, which these fixtures extend.
//!
//! What green does NOT prove: rule 8's composed-row NL-07 clause (no field of `fchem-claims.json` names a row's
//! load-bearing inputs, so it stays listed not checked; the rule itself is `fchem_claim::permission::compose_grants`),
//! an `EndpointValidation` receipt reader (BD-459; the X-Est refusal is fail-closed), or that the lint sees an ordering
//! over a variable whose line never names `UsePermission` (the compile-time guard in `fchem-claim` covers typed
//! comparisons).

mod chem_claims_support;

use std::time::Instant;

use chem_claims_support::{d, details, line, live_context, log, registry, root, seed_row};
use xtask::check_chem_claims::check;
use xtask::check_chem_claims::floor;
use xtask::check_chem_claims::model::{Exactness, PermittedUse, Registry, UseKind};
use xtask::check_chem_claims::permission_lint::{
    code_only, declares_type, lint_sources, lint_text,
};

const KEY: &str = "pu-network/sr1b-flory-stockmayer/gel-point";

/// The committed text of a one-row registry whose `permitted_uses` is the placeholder `[]`.
fn template() -> String {
    let mut row = seed_row(KEY);
    row.permitted_uses.clear();
    let text = registry(vec![row]).render();
    assert_eq!(text.matches("\"permitted_uses\": []").count(), 1);
    text
}

#[test]
fn rule_8_refuses_every_ordering_encoding_and_passes_the_honest_unordered_set() {
    let ctx = live_context();
    let text = template();
    let with = |uses: &str| {
        text.replace(
            "\"permitted_uses\": []",
            &format!("\"permitted_uses\": {uses}"),
        )
    };
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let planted: Vec<(&str, String)> = vec![
        ("ordering-syntax", with("[\"SeedPrior < Rank\"]")),
        ("comma-joined-string", with("\"SeedPrior,Rank\"")),
        ("repeated-label", with("[\"Rank\", \"Rank\"]")),
        (
            "indexed-object",
            with("{\"0\": \"SeedPrior\", \"1\": \"Rank\"}"),
        ),
        ("nested-list", with("[[\"SeedPrior\", \"Rank\"]]")),
        (
            "use-rank-field",
            with("[{\"kind\": \"Rank\", \"rank\": 2}]"),
        ),
        (
            "use-level-field",
            with("[{\"kind\": \"Rank\", \"level\": 2}]"),
        ),
        (
            "use-order-field",
            with("[{\"kind\": \"SeedPrior\", \"order\": 0}, {\"kind\": \"Rank\", \"order\": 1}]"),
        ),
        (
            "use-ceiling-field",
            with("[{\"kind\": \"Rank\", \"ceiling\": \"AbsoluteThreshold\"}]"),
        ),
        (
            "row-ceiling-field",
            text.replace(
                "\"permitted_uses\": []",
                "\"permitted_uses\": [\"Rank\"], \"use_ceiling\": \"Rank\"",
            ),
        ),
        (
            "row-level-field",
            text.replace(
                "\"permitted_uses\": []",
                "\"permitted_uses\": [\"Rank\"], \"permission_level\": 2",
            ),
        ),
    ];
    for (name, encoded) in &planted {
        let t = Instant::now();
        assert_ne!(encoded, &text, "{name}: the fixture applied");
        let refused = Registry::parse(encoded).is_err();
        if !refused {
            fail.push(format!(
                "{name}: an ordering encoding of permitted_uses was accepted"
            ));
        }
        lines.push(line(
            "BD-450.07",
            &format!("chem-claims/rule-8/planted/{name}"),
            &[("case", d(encoded))],
            refused,
            t,
        ));
    }
    // Honest: a duplicate-free array, in either order, reads as one set and draws no rule-8 finding.
    let t = Instant::now();
    let a = Registry::parse(&with("[\"Rank\", \"SeedPrior\"]")).expect("an unordered set reads");
    let b = Registry::parse(&with("[\"SeedPrior\", \"Rank\"]")).expect("in any order");
    let same = a.rows[0].permitted_uses == b.rows[0].permitted_uses;
    let clean = !check::check(&a, "b3:x", &ctx)
        .findings
        .iter()
        .any(|f| f.rule == "rule-8");
    let ok = same && clean;
    if !ok {
        fail.push(format!(
            "honest set: same {same}, no rule-8 finding {clean}"
        ));
    }
    lines.push(line(
        "BD-450.07",
        "chem-claims/rule-8/honest",
        &[("case", d("unordered"))],
        ok,
        t,
    ));
    log("bd450_07_rule_8_encodings.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn rule_8_absolute_threshold_x_est_row_without_an_endpoint_receipt_is_refused() {
    let ctx = live_context();
    let t = Instant::now();
    let key = "foam/sr2-gibson-ashby/relative-modulus";
    let mut planted = seed_row(key);
    assert!(
        planted.exactness.contains(&Exactness::Est),
        "{key} is an X-Est row"
    );
    planted.permitted_uses.insert(PermittedUse {
        kind: UseKind::AbsoluteThreshold,
        scope: None,
    });
    let refused = details(&ctx, planted, "rule-8");
    let honest = details(&ctx, seed_row(key), "rule-8");
    let ok = refused.iter().any(|f| f.contains("X-Est")) && honest.is_empty();
    log(
        "bd450_07_rule_8_x_est.jsonl",
        &[line(
            "BD-450.07",
            "chem-claims/rule-8/x-est-absolute-threshold",
            &[("row", d(key))],
            ok,
            t,
        )],
    );
    assert!(ok, "planted {refused:?}; honest {honest:?}");
}

#[test]
fn inv_clm_70_lint_catches_each_planted_ordering_and_passes_the_live_tree() {
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let planted = [
        (
            "std-min",
            "fn f() { let w = std::cmp::min(UsePermission::Rank, UsePermission::SeedPrior); }",
        ),
        (
            "iter-max",
            "fn f(v: &[UsePermission]) -> Option<UsePermission> { v.iter().copied().max() }",
        ),
        (
            "method-cmp",
            "fn f() { let _ = UsePermission::Rank.cmp(&UsePermission::SeedPrior); }",
        ),
        (
            "comparison",
            "fn f(a: UsePermission) -> bool { a > UsePermission::SeedPrior }",
        ),
        (
            "discriminant-cast",
            "fn f() -> bool { UsePermission::Rank as u8 >= UsePermission::SeedPrior as u8 }",
        ),
        (
            "ordered-collection",
            "type Ladder = std::collections::BTreeSet<UsePermission>;",
        ),
        (
            "derive-ord",
            "#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]\npub enum UsePermission {\n    SeedPrior,\n}",
        ),
        (
            "impl-partial-ord",
            "impl PartialOrd for UsePermission {\n    fn partial_cmp(&self, _: &Self) -> Option<Ordering> { None }\n}",
        ),
    ];
    for (name, source) in planted {
        let t = Instant::now();
        let hits = lint_text(source);
        let ok = !hits.is_empty();
        if !ok {
            fail.push(format!("{name}: not caught"));
        }
        lines.push(line(
            "BD-450.07",
            &format!("inv-clm-70/lint/planted/{name}"),
            &[("source", d(source))],
            ok,
            t,
        ));
    }
    // Prose, strings and honest uses never hit.
    let honest = [
        "// a.min(UsePermission::Rank) is what INV-CLM-70 forbids",
        "let note = \"UsePermission < Rank is not a ladder\";",
        "let raw = r#\"BTreeSet<UsePermission>\"#;",
        "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum UsePermission {\n    SeedPrior,\n}",
        "fn kinds() -> Vec<UsePermission> { UsePermission::KINDS.to_vec() }",
        "match kind { UsePermission::Rank => 1, _ => 0 }",
        "fn f(x: f64) -> bool { x < 1.0 }",
    ];
    for source in honest {
        let hits = lint_text(source);
        if !hits.is_empty() {
            fail.push(format!("honest source hit: {source:?}: {hits:?}"));
        }
    }
    assert_eq!(code_only("a // b\n\"c\" 'd' x"), "a \n\"\" ' ' x");
    // The live tree: no hit, and the scan read the file that declares UsePermission (not vacuous).
    let t = Instant::now();
    let files = floor::first_party_sources(root()).expect("first-party sources");
    let live = lint_sources(&files);
    let ok = live.is_empty() && declares_type(&files);
    if !ok {
        fail.push(format!(
            "live tree: hits {live:?}, declares {}",
            declares_type(&files)
        ));
    }
    lines.push(line(
        "BD-450.07",
        "inv-clm-70/lint/live-tree",
        &[("files", d(&files.len().to_string()))],
        ok,
        t,
    ));
    // check-chem-claims reports a lint hit as an `inv-clm-70` finding.
    let mut ctx = live_context();
    assert!(
        ctx.permission_order_hits.is_empty(),
        "{:?}",
        ctx.permission_order_hits
    );
    ctx.permission_order_hits.push((
        "crates/x/src/lib.rs".into(),
        3,
        "min: std::cmp::min(UsePermission::Rank, p)".into(),
    ));
    let v = check::check(&registry(vec![seed_row(KEY)]), "b3:x", &ctx);
    if !v
        .findings
        .iter()
        .any(|f| f.rule == "inv-clm-70" && f.row == "crates/x/src/lib.rs:3")
    {
        fail.push("check() did not report the lint hit as inv-clm-70".into());
    }
    log("bd450_07_inv_clm_70_lint.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}
