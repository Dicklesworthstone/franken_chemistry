//! BD-075.13 and BD-075.14: which claim rows M0 may promote, and what a promotion has to show.
//!
//! Six exact SR0 rows are implemented; the other twelve wait for their models. Each of the six names tests, contract
//! sections and kernels that exist, and its battery is wired to registered liveness pairs. `green` still comes only from
//! receipts: planted promotions of a model row, of a row without a provider scope and of a row missing one gate's
//! evidence all fail.
//!
//! What green does NOT prove: that the six rows are `green` now (`xtask check-chem-claims` prints each row's derived
//! state), that a contract section describes its kernel correctly (review owns that; BD-136.19 will resolve the
//! provider refs), or that an L2 entry's gates are current (`check-gates`).

mod chem_claims_support;

use std::collections::BTreeSet;
use std::time::Instant;

use chem_claims_support::{
    claims_text, d, line, live_context, log, registry, root, seed_registry, seed_row,
};
use xtask::check_chem_claims::check;
use xtask::check_chem_claims::model::{ErRung, EvidenceKind, GateState, ImplStatus, Row};
use xtask::json::{JsonValue, parse_json_strict};

const EXACT: [&str; 6] = [
    "elements/sr0-ciaaw-pack/standard-atomic-weight-interval",
    "formulation/sr0-exact-simplex/composition-closure",
    "formulation/sr0-exact-simplex/pcm-capsule-feed-mass-fraction",
    "formulation/sr0-pu-conv-1/active-hydrogen-equivalents",
    "formulation/sr0-pu-conv-1/commanded-isocyanate-index",
    "molgraph/sr0-canonical-label/structure-identity",
];

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// `path::name` with `fn name(` in the file.
fn assert_fn(locator: &str) {
    let (file, name) = locator.split_once("::").expect("path::name");
    let name = name.rsplit("::").next().expect("name");
    assert!(
        read(file).contains(&format!("fn {name}(")),
        "{locator} does not exist"
    );
}

/// A contract heading as its Markdown anchor.
fn anchor(heading: &str) -> String {
    let kept = heading
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-'));
    kept.collect::<String>().to_lowercase().replace(' ', "-")
}

#[test]
fn bd_075_13_exactly_the_six_exact_rows_are_implemented_and_every_reference_resolves() {
    let t = Instant::now();
    let reg = seed_registry();
    let pairs = read("crates/fchem-vv/src/planted/entries.rs");
    let implemented: BTreeSet<String> = reg
        .rows
        .iter()
        .filter(|r| r.implementation_status == ImplStatus::Implemented)
        .map(|r| r.key.to_string())
        .collect();
    assert_eq!(implemented, EXACT.map(str::to_owned).into());
    for r in &reg.rows {
        let key = r.key.to_string();
        let Some(scope) = r
            .provider_scope
            .as_ref()
            .filter(|_| implemented.contains(&key))
        else {
            assert!(!implemented.contains(&key), "{key}: no provider scope");
            assert!(
                r.provider_scope.is_none()
                    && r.gate == GateState::Ungated
                    && r.gate_evidence.is_empty()
                    && r.evidence.is_empty(),
                "{key}: an unimplemented row claims something"
            );
            continue;
        };
        assert_eq!(
            r.gate_evidence.keys().cloned().collect::<BTreeSet<_>>(),
            r.gate_battery,
            "{key}"
        );
        for (gate, evidence) in &r.gate_evidence {
            for test in [&evidence.planted, &evidence.honest] {
                assert_fn(&format!("crates/{test}"));
                let name = test.split_once("::").expect("path::name").1;
                assert!(
                    pairs.contains(&format!("\"{name}\"")),
                    "{key}, {gate}: {test} is in no liveness pair"
                );
            }
        }
        assert!(!r.evidence.is_empty(), "{key}: no evidence");
        for e in &r.evidence {
            assert_eq!(e.kind, EvidenceKind::Test, "{key}");
            assert_fn(&e.reference);
        }
        assert_fn(&scope.algorithms);
        let mut cited = vec![scope.algorithms.as_str()];
        for section in [
            &scope.equations,
            &scope.solver_family,
            &scope.ensemble,
            &scope.boundary,
        ] {
            let (target, _) = section
                .split_once(": ")
                .expect("<contract>#<section>: <statement>");
            let (contract, id) = target.split_once('#').expect("<contract>#<section>");
            assert!(
                read(contract)
                    .lines()
                    .filter_map(|l| l.strip_prefix("## "))
                    .any(|h| anchor(h) == id),
                "{key}: {target} is not a section"
            );
            cited.push(target);
        }
        for path in cited {
            let owner = path
                .strip_prefix("crates/")
                .and_then(|p| p.split('/').next())
                .expect("crate");
            assert!(
                r.owner_crates.iter().any(|o| o == owner),
                "{key} cites {owner}, not an owner"
            );
        }
    }
    let done = line(
        "BD-075.13",
        "m0-exit/exact-rows",
        &[("registry", d(&claims_text()))],
        true,
        t,
    );
    log("bd075_13_exact_rows.jsonl", &[done]);
}

#[test]
fn bd_075_14_only_the_exact_rows_may_be_green_and_a_false_promotion_fails() {
    let ctx = live_context();
    let reg = seed_registry();
    let mut lines = Vec::new();
    let t = Instant::now();
    let honest = check::check(&reg, "b3:honest", &ctx);
    assert!(honest.is_ok(), "{honest}");
    let green: BTreeSet<String> = honest
        .tallies
        .iter()
        .filter(|t| t.derived == GateState::Green)
        .map(|t| t.key.clone())
        .collect();
    // The six are promoted together, once all their receipts exist. No other row may be.
    assert!(
        green.is_empty() || green == EXACT.map(str::to_owned).into(),
        "{green:?}"
    );
    lines.push(line(
        "BD-075.14",
        "m0-exit/honest",
        &[("registry", d(&claims_text()))],
        true,
        t,
    ));

    type Plant = (
        &'static str,
        &'static str,
        fn(&mut Row),
        &'static str,
        &'static str,
    );
    let plants: [Plant; 4] = [
        (
            "model-row-budget",
            "pcm-composite/sr0-full-transition/latent-budget-j-per-kg-composite",
            |_| {},
            "rule-2",
            "`green` needs `implemented`",
        ),
        (
            "model-row-sol-fraction",
            "pu-network/sr1b-macosko-miller-ideal/sol-fraction",
            |r| r.implementation_status = ImplStatus::Implemented,
            "rule-6",
            "null-provider-green",
        ),
        (
            "no-provider-scope",
            EXACT[4],
            |r| r.provider_scope = None,
            "rule-6",
            "null-provider-green",
        ),
        (
            "one-gate-without-evidence",
            EXACT[4],
            |r| {
                r.gate_evidence
                    .remove("G-ID-92")
                    .expect("the index row carries G-ID-92");
            },
            "rule-2",
            "`green` needs a gate_evidence entry for battery id G-ID-92",
        ),
    ];
    for (name, key, plant, rule, says) in plants {
        let t = Instant::now();
        let mut row = seed_row(key);
        row.gate = GateState::Green;
        plant(&mut row);
        let rows = reg
            .rows
            .iter()
            .map(|r| {
                if r.key == row.key {
                    row.clone()
                } else {
                    r.clone()
                }
            })
            .collect();
        let v = check::check(&registry(rows), "b3:planted", &ctx);
        let found = |rule: &str, says: &str| {
            v.findings
                .iter()
                .any(|f| f.rule == rule && f.row == key && f.detail.contains(says))
        };
        assert!(found(rule, says), "{name}: {v}");
        assert!(
            found("rule-2", "the state derived from candidate-bound receipts"),
            "{name}: {v}"
        );
        lines.push(line(
            "BD-075.14",
            &format!("m0-exit/planted/{name}"),
            &[("row", d(key))],
            true,
            t,
        ));
    }
    log("bd075_14_promotions.jsonl", &lines);
}

/// §6.6: a level labels a capability and is never evidence for a claim. M0 claims L2 for the six exact kernels only.
#[test]
fn bd_075_14_maturity_holds_the_six_exact_kernels_at_l2_and_nothing_above() {
    let t = Instant::now();
    let text = read("registries/capability-maturity.json");
    let doc = parse_json_strict(&text).expect("JSON");
    let get = |v: &JsonValue, k: &str| {
        v.as_object()
            .and_then(|o| o.get(k))
            .cloned()
            .expect("field")
    };
    let field = |e: &JsonValue, k: &str| get(e, k).as_str().expect("string").to_owned();
    let entries = get(&doc, "capabilities");
    let entries = entries.as_array().expect("array");
    let ids: BTreeSet<String> = entries.iter().map(|e| field(e, "id")).collect();
    assert_eq!(ids, EXACT.map(str::to_owned).into());
    let reg = seed_registry();
    assert!(
        reg.rows.iter().all(|r| r.er_rung != ErRung::V),
        "an ER-V row needs an admission that M0 denies"
    );
    for e in entries {
        let id = field(e, "id");
        assert_eq!(field(e, "level"), "L2", "{id}");
        let row = seed_row(&id);
        assert_eq!(row.owner_crates, [field(e, "owner_crate")], "{id}");
        let cited = get(e, "evidence");
        let cited = cited.as_array().expect("array").iter();
        let cited: BTreeSet<String> = cited
            .filter_map(JsonValue::as_str)
            .map(str::to_owned)
            .collect();
        assert_eq!(
            cited, row.gate_battery,
            "{id}: the level rests on the row's gates"
        );
    }
    log(
        "bd075_14_maturity.jsonl",
        &[line(
            "BD-075.14",
            "m0-exit/maturity",
            &[("file", d(&text))],
            true,
            t,
        )],
    );
}
