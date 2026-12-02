#![forbid(unsafe_code)]
//! BD-059.05, rule 6: the §48.12 obligation map as committed data (`registries/obligation_floor.toml`). The 14 seed
//! rows (the 13 §49.4 rows and the J0-network plateau row) each pass their floor; unsupported, unmapped and mismatched
//! kinds and classes fail; a missing floor gate fails; a `green` row with `provider_scope: null` fails (PD-52); once
//! the provider scope is resolved, every provider-conditioned gate joins; OPEN-VV-10's `{SeedPrior, Rank}` ceiling
//! binds `claim_class: none`; a seeded monotonicity property (adding gates never fails a row, dropping a floor gate
//! always does); and INV-CLM-08's grep arm. One §56.0 line per case (`bead` BD-059.05).
//!
//! What green does NOT prove: that the map transcribes §48.12 correctly (review and KILL-VV-06 own that), that a
//! provider gate applies to a given provider (no method-card reader exists; every provider gate joins, fail-closed),
//! or that any battery gate is live (rules 2 and 7).

mod chem_claims_support;

use std::collections::BTreeSet;
use std::time::Instant;

use chem_claims_support::{
    CASES, Rng, base_seed, d, details, line, live_context, log, root, seed_registry, seed_row,
};
use xtask::check_chem_claims::check;
use xtask::check_chem_claims::floor::{self, FloorMap};
use xtask::check_chem_claims::model::{
    ClaimClass, Exactness, GateState, PermittedUse, ProviderScope, Row, UseKind,
};

const SEED: u64 = 0x5eed_0059_0005;

fn map() -> FloorMap {
    FloorMap::load(root()).expect("the committed map reads")
}

fn provider() -> ProviderScope {
    ProviderScope {
        equations: "card:p#equations".into(),
        solver_family: "card:p#solver".into(),
        ensemble: "card:p#ensemble".into(),
        boundary: "card:p#boundary".into(),
        algorithms: "card:p#algorithms".into(),
    }
}

#[test]
fn rule_6_the_seed_rows_each_pass_their_kinds_floor() {
    let m = map();
    let reg = seed_registry();
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    for r in &reg.rows {
        let t = Instant::now();
        let got = m.check_row(r);
        let (f, _) = m.floor(r);
        let ok = got.is_empty() && !f.required.is_empty();
        if !ok {
            fail.push(format!("{}: {got:?}", r.key));
        }
        lines.push(line(
            "BD-059.05",
            "chem-claims/rule-6/seed-floor",
            &[
                ("row", d(&r.key.to_string())),
                ("floor", d(&format!("{:?}", f.required))),
            ],
            ok,
            t,
        ));
    }
    let v = check::check(&reg, "b3:x", &live_context());
    if v.has_rule("rule-6") || v.has_rule("inv-clm-08") {
        fail.push(format!("live check: {v}"));
    }
    log("bd059_05_seed_floor.jsonl", &lines);
    assert_eq!(reg.rows.len(), 14);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

/// Rule-6 planted rows: `(name, row, the finding class expected)`.
fn planted() -> Vec<(&'static str, Row, &'static str)> {
    let mut out = Vec::new();
    let mut r = seed_row("touch/wk-pcm-composite-contact-transient/contact-temperature");
    r.claim_class = ClaimClass::ShortHorizonReachability;
    out.push(("unsupported-class", r, "unsupported"));
    let mut r = seed_row("formulation/sr0-exact-simplex/composition-closure");
    r.key.numerical_image = "sr0-unknown-identity".into();
    out.push(("no-map-row-identity", r, "no-map-row"));
    let mut r = seed_row("molgraph/sr0-canonical-label/structure-identity");
    r.claim_class = ClaimClass::ConservedQuantity;
    out.push(("class-mismatch", r, "class-mismatch"));
    let mut r = seed_row("viscoelastic/prony-wlf/storage-modulus-1hz");
    r.claim_class = ClaimClass::LocalStability;
    out.push(("mismatched-regime", r, "class-mismatch"));
    let mut r = seed_row("elements/sr0-ciaaw-pack/standard-atomic-weight-interval");
    r.gate_battery.remove("G-VV-CGO-03");
    out.push(("missing-floor-gate", r, "missing-floor-gate"));
    let mut r = seed_row("touch/wk-pcm-composite-contact-transient/contact-temperature");
    r.exactness = BTreeSet::from([Exactness::Struct]);
    out.push(("x-struct-unsupported", r, "unsupported"));
    let mut r = seed_row("foam/sr2-gibson-ashby/relative-modulus");
    r.gate_battery.remove("G-VV-CG3-08");
    out.push(("x-est-without-cg3", r, "missing-floor-gate"));
    let mut r = seed_row("touch/wk-pcm-composite-contact-transient/contact-temperature");
    r.gate = GateState::Green;
    out.push(("null-provider-green", r, "null-provider-green"));
    let mut r = seed_row("film-migration/sr2-fick-partition/mass-loss-curve");
    r.provider_scope = Some(provider());
    out.push(("provider-gates-join", r, "missing-floor-gate"));
    out
}

#[test]
fn rule_6_map_refusals_fail_and_their_controls_pass() {
    let m = map();
    let ctx = live_context();
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    for (name, r, class) in planted() {
        let t = Instant::now();
        let got = m.check_row(&r);
        let via = details(&ctx, r, "rule-6");
        let ok = got.iter().any(|f| f.class == class) && via.iter().any(|x| x.starts_with(class));
        if !ok {
            fail.push(format!("{name}: expected {class}, observed {got:?}"));
        }
        lines.push(line(
            "BD-059.05",
            &format!("chem-claims/rule-6/planted/{name}"),
            &[("case", d(name))],
            ok,
            t,
        ));
    }
    // Controls: the same rows ungated pass their provider-independent floor; with every provider gate added, a
    // resolved provider scope passes too.
    let t = Instant::now();
    let mut joined = seed_row("film-migration/sr2-fick-partition/mass-loss-curve");
    joined.provider_scope = Some(provider());
    let (f, _) = m.floor(&joined);
    joined.gate_battery.extend(f.required.iter().cloned());
    let ungated = seed_row("touch/wk-pcm-composite-contact-transient/contact-temperature");
    let ok = m.check_row(&joined).is_empty()
        && m.check_row(&ungated).is_empty()
        && f.required.contains("G-VV-CG1-01")
        && f.required.contains("G-VV-CG2-02");
    if !ok {
        fail.push(format!(
            "controls: joined {:?}, ungated {:?}",
            m.check_row(&joined),
            m.check_row(&ungated)
        ));
    }
    lines.push(line(
        "BD-059.05",
        "chem-claims/rule-6/honest/controls",
        &[("case", d("controls"))],
        ok,
        t,
    ));
    log("bd059_05_rule_6.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn open_vv_10_caps_claim_class_none_uses_at_seed_prior_and_rank() {
    let ctx = live_context();
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let key = "viscoelastic/prony-wlf/storage-modulus-1hz";
    for (kind, refused) in [
        (UseKind::SeedPrior, false),
        (UseKind::Rank, false),
        (UseKind::AnchoredDelta, true),
        (UseKind::AbsoluteThreshold, true),
    ] {
        let t = Instant::now();
        let mut r = seed_row(key);
        r.permitted_uses = BTreeSet::from([PermittedUse { kind, scope: None }]);
        let got: Vec<String> = details(&ctx, r, "rule-8")
            .into_iter()
            .filter(|x| x.starts_with("uses-ceiling"))
            .collect();
        let ok = got.is_empty() != refused;
        if !ok {
            fail.push(format!("{kind}: refused {refused}, observed {got:?}"));
        }
        lines.push(line(
            "BD-059.05",
            &format!("chem-claims/open-vv-10/{kind}"),
            &[("row", d(key))],
            ok,
            t,
        ));
    }
    log("bd059_05_open_vv_10.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn rule_6_property_adding_gates_never_fails_and_dropping_a_floor_gate_always_does() {
    let seed = base_seed(SEED);
    let m = map();
    let rows = seed_registry().rows;
    let gates: Vec<String> =
        std::fs::read_to_string(root().join("crates/fchem-vv/registers/gates.txt"))
            .expect("gates")
            .lines()
            .filter(|l| l.starts_with("G-"))
            .filter_map(|l| l.split_whitespace().next().map(str::to_owned))
            .collect();
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    for case in 0..CASES {
        let t = Instant::now();
        let mut rng = Rng(seed ^ case.wrapping_mul(0x6a09_e667));
        let base = rows[rng.below(rows.len())].clone();
        let mut grown = base.clone();
        for _ in 0..=rng.below(6) {
            grown
                .gate_battery
                .insert(gates[rng.below(gates.len())].clone());
        }
        let (f, _) = m.floor(&base);
        let floor: Vec<&String> = f.required.iter().collect();
        let mut shrunk = base.clone();
        let dropped = floor[rng.below(floor.len())].clone();
        shrunk.gate_battery.remove(&dropped);
        let ok = m.check_row(&grown).is_empty()
            && m.check_row(&shrunk)
                .iter()
                .any(|x| x.class == "missing-floor-gate");
        if !ok {
            fail.push(format!(
                "seed {seed} case {case}: {} grown {:?}, without {dropped} {:?}",
                base.key,
                m.check_row(&grown),
                m.check_row(&shrunk)
            ));
        }
        lines.push(line(
            "BD-059.05",
            "chem-claims/rule-6/property-monotone",
            &[
                ("seed", format!("seed:{seed}")),
                ("row", d(&base.key.to_string())),
            ],
            ok,
            t,
        ));
    }
    log("bd059_05_monotone.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn inv_clm_08_grep_flags_a_declared_or_extended_claim_class_and_the_tree_holds_none() {
    let t = Instant::now();
    // Built at run time so this file itself never matches the live scan.
    let cc = ["Claim", "Class"].concat();
    let planted = [
        format!("pub enum {cc} {{ Extra }}"),
        format!("enum Local{cc} {{ A }}"),
        format!("pub trait {cc}Ext {{}}"),
        format!("impl From<u8> for fs_evidence::{cc} {{}}"),
        format!("pub(crate) type {cc} = u8;"),
    ];
    let honest = [
        format!("    pub claim_class: {cc},"),
        format!("let c = {cc}::parse(s);"),
        format!("// pub enum {cc} in a comment"),
        format!("/// impl {cc} in docs"),
    ];
    let files = |lines: &[String]| vec![("demo.rs".to_owned(), lines.join("\n"))];
    let hits = floor::grep_claim_class(&files(&planted));
    let clean = floor::grep_claim_class(&files(&honest));
    let ctx = live_context();
    let ok = hits.len() == planted.len()
        && clean.is_empty()
        && ctx.claim_class_hits.is_empty()
        && floor::mirror_mismatch().is_none();
    log(
        "bd059_05_inv_clm_08.jsonl",
        &[line(
            "BD-059.05",
            "chem-claims/inv-clm-08/grep",
            &[("planted", d(&planted.join("\n")))],
            ok,
            t,
        )],
    );
    assert!(
        ok,
        "planted hits {hits:?}; honest hits {clean:?}; live {:?}",
        ctx.claim_class_hits
    );
}

#[test]
fn rule_6_map_reader_refuses_an_incomplete_or_misnamed_map() {
    let t = Instant::now();
    let text = std::fs::read_to_string(root().join(floor::MAP_PATH)).expect("map");
    let without_refusal = text.replace("kind = \"refusal\"", "kind = \"domain-enclosure\"");
    let misnamed = text.replacen(
        "id = \"interval-source-fact/none\"",
        "id = \"interval-source-fact\"",
        1,
    );
    let no_xest = text.replacen("id = \"X-Est\"", "id = \"X-Exact\"", 1);
    let ok = FloorMap::parse(&text).is_ok()
        && FloorMap::parse(&without_refusal).is_err()
        && FloorMap::parse(&misnamed).is_err()
        && FloorMap::parse(&no_xest).is_err();
    log(
        "bd059_05_map_reader.jsonl",
        &[line(
            "BD-059.05",
            "chem-claims/rule-6/map-reader",
            &[("map", d(&text))],
            ok,
            t,
        )],
    );
    assert!(ok);
}
