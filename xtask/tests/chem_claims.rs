#![forbid(unsafe_code)]
//! BD-059.01 (reader and §49.1 row model, rule 5), BD-059.02 (the committed seed rows) and the M0-decidable
//! `check-chem-claims` rules, each planted and honest. One §56.0 line per case (`crate` xtask, `journey` null).
//!
//! What green does NOT prove: rules 4, 6 and 7, rule 2's receipt derivation or CGR-02 parity (BD-059.03–.07 own them;
//! `check-chem-claims` lists them as not checked), the rule-5 conformance test through each pinned consumer's parser
//! (BD-059.08), or that the seed rows' defaulted fields (owners, rung, form, uses) are right: each defaulted row says so
//! in its notes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use xtask::check_chem_claims::check::{self, CORPUS_PATH, Context, MODEL_FREE_IMAGES};
use xtask::check_chem_claims::model::{
    BudgetRow, ClaimClass, ClaimForm, DeclaredColor, Determinism, DurRung, ErRung, Evidence,
    EvidenceKind, Exactness, Flag, GateEvidence, GateState, ImplStatus, NullArm, NumericalKind,
    PermittedUse, PropositionKind, ProviderScope, ReadError, Registry, Row, RowKey, Rung, UseKind,
};
use xtask::journey::b3;
use xtask::journey::run_log::{RunLine, emit};
use xtask::json::{JsonValue, format_json_string as jstr, parse_json};

const CASES: u64 = 256;
const DEFAULT_SEED: u64 = 0x5eed_0059_0001;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
}

fn base_seed() -> u64 {
    std::env::var("FCHEM_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_SEED)
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).expect("small")
    }
    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
    fn coin(&mut self) -> bool {
        self.next() & 1 == 1
    }
    fn subset<T: Copy + Ord>(&mut self, items: &[T]) -> BTreeSet<T> {
        items.iter().copied().filter(|_| self.coin()).collect()
    }
    fn kebab(&mut self) -> String {
        (0..=self.below(2))
            .map(|_| {
                (0..=self.below(5))
                    .map(|_| char::from(b'a' + u8::try_from(self.below(26)).expect("26")))
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("-")
    }
    fn text(&mut self) -> String {
        let pieces = [
            "plain",
            "q\"uote",
            "back\\slash",
            "tab\there",
            "nl\nx",
            "ν=RT",
            "≥",
            "\u{1}",
            "",
            "{}",
            "[]",
        ];
        (0..self.below(4))
            .map(|_| self.pick(&pieces))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn line(bead: &str, stage: String, inputs: &[(&str, String)], ok: bool, t: Instant) -> String {
    let mut l = RunLine::check(bead, stage, t).outcome(if ok { "PASS" } else { "FAIL" });
    for (n, v) in inputs {
        l = l.input(n, v.clone());
    }
    l.render().expect("schema-valid line")
}

fn gen_row(rng: &mut Rng) -> Row {
    let key = RowKey {
        subject_family: rng.kebab(),
        numerical_image: rng.kebab(),
        qoi: rng.kebab(),
    };
    let gates = [
        "G-VV-CG5-01",
        "G-VV-CG2-01",
        "G-WK-03",
        "G-RUNG-06",
        "G-VV-CGO-03",
    ];
    Row {
        owner_crates: (0..rng.below(3))
            .map(|_| format!("fchem-{}", rng.kebab()))
            .collect(),
        rung: match rng.below(8) {
            0 => Rung::Sr0,
            1 => Rung::Sr1a,
            2 => Rung::Sr1b,
            3 => Rung::Sr2,
            4 => Rung::Sr3,
            5 => Rung::Srm(rng.kebab()),
            6 => Rung::Wk,
            _ => Rung::Gym,
        },
        proposition_kind: rng.pick(PropositionKind::ALL),
        provider_scope: rng.coin().then(|| ProviderScope {
            equations: rng.text(),
            solver_family: rng.text(),
            ensemble: rng.text(),
            boundary: rng.text(),
            algorithms: rng.text(),
        }),
        claim_class: rng.pick(ClaimClass::ALL),
        claim_form: rng.pick(ClaimForm::ALL),
        exactness: {
            let mut s = rng.subset(Exactness::ALL);
            s.insert(rng.pick(Exactness::ALL));
            s
        },
        numerical_kind: rng.pick(NumericalKind::ALL),
        declared_color: rng.pick(DeclaredColor::ALL),
        er_rung: rng.pick(ErRung::ALL),
        dur_rung: rng.coin().then(|| rng.pick(DurRung::ALL)),
        permitted_uses: rng
            .subset(UseKind::ALL)
            .into_iter()
            .map(|kind| PermittedUse {
                kind,
                scope: rng.coin().then(|| rng.text()),
            })
            .collect(),
        null_arms: rng.subset(NullArm::ALL),
        implementation_status: rng.pick(ImplStatus::ALL),
        gate: rng.pick(GateState::ALL),
        live_default: rng.pick(Flag::ALL),
        determinism: rng.pick(Determinism::ALL),
        stochastic_estimand: rng.coin().then(|| rng.text()),
        gate_battery: rng.subset(&gates).into_iter().map(str::to_owned).collect(),
        gate_evidence: rng
            .subset(&gates)
            .into_iter()
            .map(|g| {
                (
                    g.to_owned(),
                    GateEvidence {
                        planted: rng.text(),
                        honest: rng.text(),
                        last_run: rng.coin().then(|| rng.text()),
                    },
                )
            })
            .collect(),
        evidence: (0..rng.below(3))
            .map(|_| Evidence {
                kind: rng.pick(EvidenceKind::ALL),
                reference: rng.text(),
            })
            .collect(),
        budget_row: rng.coin().then(|| BudgetRow {
            ram_gib: rng.pick(&["0", "16", "2.5", "0.125"]).to_owned(),
            cores: rng.pick(&["1", "8"]).to_owned(),
            wall_s: rng.pick(&["3600", "12.75"]).to_owned(),
            receipt: rng.text(),
        }),
        corpus_refs: (0..rng.below(3))
            .map(|_| format!("vvreg:chem-{}", rng.kebab()))
            .collect(),
        journeys: (0..rng.below(3))
            .map(|_| format!("J-{}", rng.kebab()))
            .collect(),
        superseded_by: rng.coin().then(|| RowKey {
            subject_family: rng.kebab(),
            numerical_image: rng.kebab(),
            qoi: rng.kebab(),
        }),
        notes: rng.text(),
        evidence_action_plan: rng.coin().then(|| rng.text()),
        key,
    }
}

/// Re-serialise a JSON value with each object's keys in a random order.
fn shuffled(v: &JsonValue, rng: &mut Rng) -> String {
    match v {
        JsonValue::Null => "null".into(),
        JsonValue::Bool(b) => b.to_string(),
        JsonValue::Number(n) => n.clone(),
        JsonValue::String(s) => jstr(s),
        JsonValue::Array(a) => format!(
            "[{}]",
            a.iter()
                .map(|x| shuffled(x, rng))
                .collect::<Vec<_>>()
                .join(",")
        ),
        JsonValue::Object(m) => {
            let mut entries: Vec<(&String, &JsonValue)> = m.iter().collect();
            for i in (1..entries.len()).rev() {
                let j = rng.below(i + 1);
                entries.swap(i, j);
            }
            let body: Vec<String> = entries
                .iter()
                .map(|(k, x)| format!("{}:{}", jstr(k), shuffled(x, rng)))
                .collect();
            format!("{{{}}}", body.join(","))
        }
    }
}

fn registry(rows: Vec<Row>) -> Registry {
    Registry {
        restrictions: BTreeMap::from([("string-enum-flags".to_owned(), "history".to_owned())]),
        rows,
        gate_evidence: None,
    }
}

/// A reader case: name, registry text, and the refusal it must raise (`None`: accepted).
type ReaderCase = (&'static str, String, Option<fn(&ReadError) -> bool>);

#[test]
fn bd059_01_reader_refuses_booleans_duplicates_unknown_values_and_prose_keys() {
    let committed =
        std::fs::read_to_string(root().join("fchem-claims.json")).expect("fchem-claims.json");
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let row0 = || -> String {
        let start = committed.find("    {\n").expect("a row");
        let end = committed[start..].find("\n    }").expect("row end") + start + 6;
        committed[start..end].to_owned()
    };
    let one = |row: &str| committed.replacen(&row0(), row, 1);
    let r0 = row0();
    let cases: Vec<ReaderCase> = vec![
        ("yes-accepted", one(&r0.replace("\"live_default\": \"no\"", "\"live_default\": \"yes\"")), None),
        ("pd-253-true-refused", one(&r0.replace("\"live_default\": \"no\"", "\"live_default\": true")), Some(|e| matches!(e, ReadError::BooleanFlag { .. }))),
        ("pd-253-false-refused", one(&r0.replace("\"live_default\": \"no\"", "\"live_default\": false")), Some(|e| matches!(e, ReadError::BooleanFlag { .. }))),
        ("duplicate-key", one(&r0.replacen("\"rung\":", "\"gate\": \"ungated\",\n      \"rung\":", 1)), Some(|e| matches!(e, ReadError::Json(m) if m.contains("duplicate")))),
        ("unknown-value", one(&r0.replace("\"rung\": \"SR0\"", "\"rung\": \"SR9\"")), Some(|e| matches!(e, ReadError::Value { .. }))),
        ("unknown-field", one(&r0.replace("\"notes\":", "\"colour\": \"green\",\n      \"notes\":")), Some(|e| matches!(e, ReadError::Shape(_)))),
        ("missing-field", one(&r0.replace("      \"dur_rung\": null,\n", "")), Some(|e| matches!(e, ReadError::Shape(_)))),
        ("prose-key", one(&r0.replace("\"qoi\": \"standard-atomic-weight-interval\"", "\"qoi\": \"Standard atomic weight\"")), Some(|e| matches!(e, ReadError::ProseKey { .. }))),
        ("duplicate-row", committed.replacen("  \"rows\": [\n", &format!("  \"rows\": [\n{r0},\n"), 1), Some(|e| matches!(e, ReadError::DuplicateRow(_)))),
        ("no-restriction", committed.replacen("\"string-enum-flags\"", "\"other\"", 1), Some(|e| matches!(e, ReadError::Shape(_)))),
        ("numeric-budget-string", one(&r0.replace("\"budget_row\": null", "\"budget_row\": {\"ram_gib\": \"16\", \"cores\": 8, \"wall_s\": 1, \"receipt\": \"r\"}")), Some(|e| matches!(e, ReadError::Shape(_)))),
    ];
    for (name, text, want) in &cases {
        // A planted edit whose target text is gone plants nothing (the duplicate-key case did that once row 0 turned green).
        if want.is_some() && *text == committed {
            fail.push(format!("chem-claims/reader/{name}: the planted edit changed nothing"));
        }
        let t = Instant::now();
        let got = Registry::parse(text);
        let ok = match (want, &got) {
            (None, Ok(_)) => true,
            (Some(pred), Err(e)) => pred(e),
            _ => false,
        };
        if !ok {
            fail.push(format!(
                "chem-claims/reader/{name}: expected {}, observed {got:?}",
                if want.is_some() { "refusal" } else { "accept" }
            ));
        }
        lines.push(line(
            "BD-059.01",
            format!("chem-claims/reader/{name}"),
            &[("case", b3::digest(text.as_bytes()))],
            ok,
            t,
        ));
    }
    emit(
        Path::new(env!("CARGO_TARGET_TMPDIR")),
        "bd059_01_reader.jsonl",
        &lines,
    )
    .expect("log");
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn bd059_01_read_write_read_is_the_identity_over_seeded_rows() {
    let base = base_seed();
    let mut lines = Vec::new();
    for i in 0..CASES {
        let seed = base.wrapping_add(i.wrapping_mul(0x9e37_79b9));
        let t = Instant::now();
        let mut rng = Rng(seed);
        let rows: Vec<Row> = (0..=rng.below(2)).map(|_| gen_row(&mut rng)).collect();
        let mut keys = BTreeSet::new();
        let rows: Vec<Row> = rows
            .into_iter()
            .filter(|r| keys.insert(r.key.clone()))
            .collect();
        let reg = registry(rows);
        let text = reg.render();
        let back = Registry::parse(&text)
            .unwrap_or_else(|e| panic!("seed {seed}: canonical text refused: {e}\n{text}"));
        assert_eq!(back, reg, "seed {seed}: read(write(row)) differs");
        assert_eq!(back.render(), text, "seed {seed}: write is not stable");
        let json = parse_json(&text).expect("json");
        let scrambled = shuffled(&json, &mut rng);
        let again = Registry::parse(&scrambled)
            .unwrap_or_else(|e| panic!("seed {seed}: reordered keys refused: {e}"));
        assert_eq!(again, reg, "seed {seed}: key order changed the model");
        lines.push(line(
            "BD-059.01",
            format!("chem-claims/reader/round-trip/{i}"),
            &[
                ("seed", format!("seed:{seed}")),
                ("registry", b3::digest(text.as_bytes())),
            ],
            true,
            t,
        ));
    }
    emit(
        Path::new(env!("CARGO_TARGET_TMPDIR")),
        "bd059_01_round_trip.jsonl",
        &lines,
    )
    .expect("log");
}

#[test]
fn bd059_02_the_committed_seed_rows_read_cleanly_in_their_entry_state() {
    let text =
        std::fs::read_to_string(root().join("fchem-claims.json")).expect("fchem-claims.json");
    let reg = Registry::parse(&text).expect("the committed registry reads");
    assert_eq!(
        reg.render(),
        text,
        "fchem-claims.json is not in canonical form"
    );
    let mut lines = Vec::new();
    let file = b3::digest(text.as_bytes());
    let mut implemented = 0;
    for r in &reg.rows {
        let t = Instant::now();
        // The implemented rows have left their entry state; `m0_exit_claims.rs` checks them.
        if r.implementation_status == ImplStatus::Implemented {
            implemented += 1;
            continue;
        }
        let ok = r.gate == GateState::Ungated
            && r.evidence.is_empty()
            && r.gate_evidence.is_empty()
            && r.live_default == Flag::No;
        assert!(
            ok,
            "{} does not enter ungated/unimplemented with empty evidence",
            r.key
        );
        lines.push(
            RunLine::check("BD-059.02", "chem-claims/seed", t)
                .input("key", b3::digest(r.key.to_string().as_bytes()))
                .input("registry", file.clone())
                .extra("row", jstr(&r.key.to_string()))
                .extra("proposition_kind", jstr(r.proposition_kind.as_str()))
                .render()
                .expect("line"),
        );
    }
    assert_eq!(implemented, 6);
    let keys: BTreeSet<String> = reg.keys().into_iter().collect();
    let seeds = [
        "elements/sr0-ciaaw-pack/standard-atomic-weight-interval",
        "formulation/sr0-exact-simplex/composition-closure",
        "formulation/sr0-exact-simplex/pcm-capsule-feed-mass-fraction",
        "pcm-composite/sr0-full-transition/latent-budget-j-per-kg-composite",
        "species-thermo/nasa9-bridge/cp-h-s-consistency",
        "reaction-network/gibbs-derived-reverse/cycle-affinity",
        "formulation/sr0-pu-conv-1/commanded-isocyanate-index",
        "formulation/sr0-pu-conv-1/active-hydrogen-equivalents",
        "molgraph/sr0-canonical-label/structure-identity",
        "pu-network/sr1b-macosko-miller-ideal/sol-fraction",
        "viscoelastic/prony-wlf/storage-modulus-1hz",
        "foam/sr2-gibson-ashby/relative-modulus",
        "pcm-composite/wk-phase-composite-dsc/dsc-integrated-enthalpy",
        "film-migration/sr2-fick-partition/mass-loss-curve",
        "touch/wk-pcm-composite-contact-transient/contact-temperature",
        "pu-network/sr1b-flory-stockmayer/gel-point",
        "md-alkane/sr3-trappe-ua-nvt/liquid-density",
        "pu-network/sr1b-affine-network/plateau-modulus",
    ];
    assert_eq!(
        keys,
        seeds.iter().map(|s| (*s).to_owned()).collect(),
        "the §49.4 seeds, coating quantities, capsule fraction and full-transition budget"
    );
    emit(
        Path::new(env!("CARGO_TARGET_TMPDIR")),
        "bd059_02_seed.jsonl",
        &lines,
    )
    .expect("log");
}

fn live_context() -> Context {
    check::context(root(), None, None).expect("workspace context")
}

fn seed_row(key: &str) -> Row {
    let text = std::fs::read_to_string(root().join("fchem-claims.json")).expect("file");
    Registry::parse(&text)
        .expect("reads")
        .rows
        .into_iter()
        .find(|r| r.key.to_string() == key)
        .expect("seed row")
}

#[test]
fn pcm_bindings_preserve_the_fraction_and_the_unscored_prior() {
    let text = std::fs::read_to_string(root().join("fchem-claims.json")).unwrap();
    let mut reg = Registry::parse(&text).unwrap();
    let ctx = live_context();
    let index = reg
        .rows
        .iter()
        .position(|r| r.key.qoi == "latent-budget-j-per-kg-composite")
        .unwrap();
    assert!(reg.rows[index].permitted_uses.is_empty());
    assert_eq!(reg.rows[index].claim_form, ClaimForm::Prior);
    for gate in ["G-VV-CG3-04", "G-VV-CG3-07"] {
        let mut damaged = reg.clone();
        assert!(damaged.rows[index].gate_battery.remove(gate));
        assert!(check::check(&damaged, "b3:planted", &ctx).has_rule("rule-6"));
    }
    reg.rows[index].claim_form = ClaimForm::Absolute;
    assert!(check::check(&reg, "b3:planted", &ctx).has_rule("journey-binding"));
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let bad = dir.join("wrong-pcm-form.json");
    std::fs::write(&bad, reg.render()).unwrap();
    assert!(
        xtask::journey::run::claims_row_keys(&bad)
            .unwrap_err()
            .contains("incompatible journey")
    );
    let fraction = reg
        .rows
        .iter_mut()
        .find(|r| r.key.qoi == "pcm-capsule-feed-mass-fraction")
        .unwrap();
    assert!(fraction.permitted_uses.is_empty());
    fraction.key.qoi = "retained-core-mass-fraction".into();
    assert!(check::check(&reg, "b3:planted", &ctx).has_rule("rule-12"));
}

#[test]
fn historical_quantities_stay_in_the_registry_but_cannot_bind_a_journey() {
    let mut reg =
        Registry::parse(&std::fs::read_to_string(root().join("fchem-claims.json")).unwrap())
            .unwrap();
    let old = reg
        .rows
        .iter()
        .position(|r| r.key.qoi == "pcm-capsule-feed-mass-fraction")
        .unwrap();
    let mut successor = reg.rows[old].clone();
    successor.key.numerical_image = "future-simplex".into();
    reg.rows[old].superseded_by = Some(successor.key.clone());
    reg.rows.push(successor.clone());
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let path = dir.join("historical-fraction.json");
    std::fs::write(&path, reg.render()).unwrap();
    let keys = xtask::journey::run::claims_row_keys(&path).unwrap();
    assert!(!keys.contains(&reg.rows[old].key.to_string()));
    assert!(keys.contains(&successor.key.to_string()));

    let pu = reg
        .rows
        .iter_mut()
        .find(|r| r.key.qoi == "commanded-isocyanate-index")
        .unwrap();
    pu.claim_form = ClaimForm::Prior;
    let path = dir.join("wrong-index-form.json");
    std::fs::write(&path, reg.render()).unwrap();
    assert!(
        xtask::journey::run::claims_row_keys(&path)
            .unwrap_err()
            .contains("commanded-isocyanate-index")
    );
}

#[test]
fn pu_arithmetic_does_not_authorize_an_unrelated_quantity() {
    let mut reg =
        Registry::parse(&std::fs::read_to_string(root().join("fchem-claims.json")).unwrap())
            .unwrap();
    let row = reg
        .rows
        .iter_mut()
        .find(|r| r.key.qoi == "commanded-isocyanate-index")
        .unwrap();
    row.key.qoi = "measured-batch-index".into();
    assert!(check::check(&reg, "b3:planted", &live_context()).has_rule("rule-12"));
}

#[test]
fn check_chem_claims_rules_fail_planted_rows_and_pass_the_seed_rows() {
    let ctx = live_context();
    let text = std::fs::read_to_string(root().join("fchem-claims.json")).expect("file");
    let reg = Registry::parse(&text).expect("reads");
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let t = Instant::now();
    let honest = check::check(&reg, &b3::digest(text.as_bytes()), &ctx);
    if !honest.is_ok() {
        fail.push(format!("honest seed registry: {honest}"));
    }
    lines.push(line(
        "BD-059.03",
        "chem-claims/rules/honest-seed-registry".into(),
        &[("registry", b3::digest(text.as_bytes()))],
        honest.is_ok(),
        t,
    ));
    let touch = "touch/wk-pcm-composite-contact-transient/contact-temperature";
    let elements = "elements/sr0-ciaaw-pack/standard-atomic-weight-interval";
    type Plant = (&'static str, &'static str, &'static str, fn(&mut Row));
    let plants: [Plant; 14] = [
        ("BD-059.04", "rule-2", touch, |r| r.gate = GateState::Green),
        ("BD-059.03", "rule-3", touch, |r| r.live_default = Flag::Yes),
        (
            "BD-059.06",
            "rule-8",
            "md-alkane/sr3-trappe-ua-nvt/liquid-density",
            |r| {
                r.permitted_uses.insert(PermittedUse {
                    kind: UseKind::AbsoluteThreshold,
                    scope: None,
                });
            },
        ),
        ("BD-059.03", "rule-9", touch, |r| {
            r.claim_class = ClaimClass::ExactLongChaoticTrajectory
        }),
        ("BD-059.03", "rule-9", touch, |r| {
            r.proposition_kind = PropositionKind::Refusal;
            r.claim_class = ClaimClass::ConservedQuantity;
        }),
        ("BD-059.07", "rule-10", touch, |r| {
            r.corpus_refs.insert("vvreg:chem-absent".into());
        }),
        ("BD-059.06", "rule-11", touch, |r| r.er_rung = ErRung::V),
        ("BD-059.06", "rule-12", touch, |r| {
            r.declared_color = DeclaredColor::VerifiedEnclosure
        }),
        ("BD-059.03", "rule-13", touch, |r| r.null_arms.clear()),
        ("BD-059.03", "rule-14", touch, |r| {
            r.dur_rung = Some(DurRung::Dur4)
        }),
        ("BD-059.03", "rule-14", touch, |r| {
            r.key.qoi = "service-life".into()
        }),
        ("BD-059.03", "rule-15", touch, |r| {
            r.journeys.insert("J-Z-404".into());
        }),
        ("BD-059.03", "rule-15", touch, |r| {
            r.claim_form = ClaimForm::NoUsefulBound
        }),
        ("BD-059.03", "rule-16", elements, |r| {
            r.gate_battery.insert("G-VV-CG9-99".into());
        }),
    ];
    for (i, (bead, rule, key, plant)) in plants.iter().enumerate() {
        let t = Instant::now();
        let mut r = seed_row(key);
        plant(&mut r);
        let mut rows: Vec<Row> = reg
            .rows
            .iter()
            .filter(|x| x.key.to_string() != *key)
            .cloned()
            .collect();
        rows.push(r);
        let planted = registry(rows);
        let v = check::check(&planted, "b3:planted", &ctx);
        let ok = v.has_rule(rule);
        if !ok {
            fail.push(format!(
                "planted {rule} #{i} on {key}: expected {rule}, observed {v}"
            ));
        }
        lines.push(line(
            bead,
            format!("chem-claims/{rule}/planted/{i}"),
            &[("registry", b3::digest(planted.render().as_bytes()))],
            ok,
            t,
        ));
    }
    // Rule 1: a deleted row or battery id against the base fails; the seed registry against itself passes.
    let t = Instant::now();
    let mut ctx1 = live_context();
    ctx1.base = Some(reg.clone());
    let same = check::check(&reg, "b3:x", &ctx1).is_ok();
    let mut shrunk = reg.clone();
    shrunk.rows.pop();
    let deleted = check::check(&shrunk, "b3:x", &ctx1).has_rule("rule-1");
    let mut trimmed = reg.clone();
    trimmed.rows[0].gate_battery.pop_first();
    let dropped = check::check(&trimmed, "b3:x", &ctx1).has_rule("rule-1");
    let ok = same && deleted && dropped;
    if !ok {
        fail.push(format!(
            "rule-1: self {same}, deleted row {deleted}, dropped gate {dropped}"
        ));
    }
    lines.push(line(
        "BD-059.03",
        "chem-claims/rule-1/both-ways".into(),
        &[("registry", b3::digest(text.as_bytes()))],
        ok,
        t,
    ));
    // Rule 12 and 13 honest: the model-free enclosure rows carry no null arms and pass.
    let t = Instant::now();
    let mf: Vec<&Row> = reg
        .rows
        .iter()
        .filter(|r| MODEL_FREE_IMAGES.contains(&r.key.numerical_image.as_str()))
        .collect();
    let ok = mf.len() == 5
        && mf.iter().all(|r| {
            r.null_arms.is_empty() && r.declared_color == DeclaredColor::VerifiedEnclosure
        });
    if !ok {
        fail.push("model-free enclosure rows are not the allow-listed images".into());
    }
    lines.push(line(
        "BD-059.06",
        "chem-claims/rule-12/honest-model-free".into(),
        &[("registry", b3::digest(text.as_bytes()))],
        ok,
        t,
    ));
    emit(
        Path::new(env!("CARGO_TARGET_TMPDIR")),
        "bd059_rules.jsonl",
        &lines,
    )
    .expect("log");
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn check_chem_claims_cli_passes_the_committed_registry_and_lists_what_it_does_not_check() {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(root())
        .args(["check-chem-claims", "--no-base"])
        .output()
        .expect("run xtask");
    let stdout = String::from_utf8_lossy(&out.stdout);
    eprintln!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(
        out.status.success(),
        "check-chem-claims failed on the committed registry"
    );
    // BD-059.03–.07 decide the clauses this report once listed as not checked (rule-2-receipts, rule-4, rule-6,
    // rule-7, cgr-02, rule-8-composed-uses' ceiling, rule-9-trajectory-rows, rule-14-durability-dur-rung,
    // notes-and-proxy-rows); the report now lists the clauses no input decides yet, the fail-closed ones, and one keyed
    // tally per row. None of the decided clauses may still be listed as not checked.
    let not_line = stdout
        .lines()
        .find(|l| l.trim_start().starts_with("NOT checked:"))
        .unwrap_or("");
    assert!(
        stdout.contains("rows=18")
            && not_line.contains("rule-8-composed-nl07 (BD-450.07)")
            && not_line.contains("rule-13-null-r-dr-x2-08 (BD-154.04)")
            && not_line.contains("a PASS is not G-VV-CGR-01 green")
            && !stdout.contains("rule-7-cgr80-envelope")
            && stdout
                .lines()
                .filter(|l| l.trim_start().starts_with("tally "))
                .count()
                == 18,
        "{stdout}"
    );
    for decided in [
        "rule-2-receipts",
        "rule-4 (",
        "rule-6 (",
        "rule-7 (",
        "cgr-02 (",
        "rule-8-composed-uses",
        "rule-9-trajectory-rows",
        "rule-14-durability-dur-rung",
        "notes-and-proxy-rows",
    ] {
        assert!(
            !not_line.contains(decided),
            "{decided} is decided now and is not listed as not checked: {not_line}"
        );
    }
    let planted = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("claims-pd253-{}.json", std::process::id()));
    let text = std::fs::read_to_string(root().join("fchem-claims.json")).expect("file");
    std::fs::write(
        &planted,
        text.replacen("\"live_default\": \"no\"", "\"live_default\": true", 1),
    )
    .expect("write");
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(root())
        .args(["check-chem-claims", "--no-base", "--claims"])
        .arg(&planted)
        .output()
        .expect("run xtask");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(2),
        "PD-253: a JSON boolean flag was not refused: {stderr}"
    );
    assert!(
        stderr.contains("rule 5") && stderr.contains("PD-253"),
        "{stderr}"
    );
}

/// The details of `rule`'s findings when `r` is the only row.
fn details(ctx: &Context, r: Row, rule: &str) -> Vec<String> {
    check::check(&registry(vec![r]), "b3:x", ctx)
        .findings
        .into_iter()
        .filter(|f| f.rule == rule)
        .map(|f| f.detail)
        .collect()
}

#[test]
fn check_chem_claims_rule_3_caps_and_rule_10_resolution_are_decided_by_value() {
    let touch = "touch/wk-pcm-composite-contact-transient/contact-temperature";
    let mut ctx = live_context();
    let budget = |ram: &str, cores: &str, wall: &str, receipt: &str| BudgetRow {
        ram_gib: ram.into(),
        cores: cores.into(),
        wall_s: wall.into(),
        receipt: receipt.into(),
    };
    // Rule 3: `live_default: "yes"` on a green row (rule 2 refuses green separately) with a budget at the RULE 1.1
    // caps raises no rule-3 finding; one step over any cap, an empty receipt, an SR3 rung or a non-green row does.
    let live = |b: BudgetRow| {
        let mut r = seed_row(touch);
        r.live_default = Flag::Yes;
        r.gate = GateState::Green;
        r.budget_row = Some(b);
        r
    };
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let t = Instant::now();
    let at_caps = details(&ctx, live(budget("16", "8", "3600", "b3:r")), "rule-3");
    if !at_caps.is_empty() {
        fail.push(format!("rule-3 at the caps: {at_caps:?}"));
    }
    let mut sr3 = live(budget("1", "1", "1", "b3:r"));
    sr3.rung = Rung::Sr3;
    let mut not_green = live(budget("1", "1", "1", "b3:r"));
    not_green.gate = GateState::Ungated;
    for (name, r, want) in [
        (
            "ram",
            live(budget("16.5", "8", "3600", "b3:r")),
            "exceeds RULE 1.1",
        ),
        (
            "cores",
            live(budget("16", "9", "3600", "b3:r")),
            "exceeds RULE 1.1",
        ),
        (
            "wall",
            live(budget("16", "8", "3600.001", "b3:r")),
            "exceeds RULE 1.1",
        ),
        (
            "receipt",
            live(budget("1", "1", "1", " ")),
            "no measured receipt",
        ),
        ("sr3", sr3, "campaign jobs"),
        ("ungated", not_green, "needs `green`"),
    ] {
        let got = details(&ctx, r, "rule-3");
        if !(got.len() == 1 && got[0].contains(want)) {
            fail.push(format!(
                "rule-3 {name}: expected one `{want}`, observed {got:?}"
            ));
        }
    }
    lines.push(line(
        "BD-059.03",
        "chem-claims/rule-3/caps".into(),
        &[("row", b3::digest(touch.as_bytes()))],
        fail.is_empty(),
        t,
    ));
    // Rule 10: a `vvreg:chem-*` ref in the corpus resolves; an unknown one, or a listed id without the prefix, does not.
    let t = Instant::now();
    let before = fail.len();
    ctx.corpus = Some(BTreeSet::from([
        "vvreg:chem-known".to_owned(),
        "vvreg:other-known".to_owned(),
    ]));
    for (cref, resolves) in [
        ("vvreg:chem-known", true),
        ("vvreg:chem-unknown", false),
        ("vvreg:other-known", false),
    ] {
        let mut r = seed_row(touch);
        r.corpus_refs.insert(cref.into());
        let got = details(&ctx, r, "rule-10");
        if got.is_empty() != resolves {
            fail.push(format!(
                "rule-10 {cref}: resolves {resolves}, observed {got:?}"
            ));
        }
    }
    lines.push(line(
        "BD-059.07",
        "chem-claims/rule-10/resolution".into(),
        &[("row", b3::digest(touch.as_bytes()))],
        fail.len() == before,
        t,
    ));
    emit(
        Path::new(env!("CARGO_TARGET_TMPDIR")),
        "bd059_rule_3_10.jsonl",
        &lines,
    )
    .expect("log");
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn check_chem_claims_refuses_a_base_revision_that_does_not_resolve() {
    // Rule 1 against a revision that does not exist used to read as "no base" and pass vacuously.
    let rev = "refs/heads/fchem-no-such-base-revision-d2";
    let t = Instant::now();
    let direct = check::base_from_git(root(), rev);
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(root())
        .args(["check-chem-claims", "--base", rev])
        .output()
        .expect("run xtask");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let ok = direct.is_err() && out.status.code() == Some(2);
    emit(
        Path::new(env!("CARGO_TARGET_TMPDIR")),
        "bd059_rule_1_base.jsonl",
        &[line(
            "BD-059.03",
            "chem-claims/rule-1/unresolved-base".into(),
            &[("rev", b3::digest(rev.as_bytes()))],
            ok,
            t,
        )],
    )
    .expect("log");
    assert!(direct.is_err(), "{direct:?}");
    assert_eq!(
        out.status.code(),
        Some(2),
        "an unresolvable --base must not pass: {stderr}"
    );
}

#[test]
fn check_chem_claims_reads_the_corpus_at_the_plan_path_by_default() {
    // §48.5 pins the manifest at data/vv-corpus/chem/chem-v1.tsv; the default once read data/corpus/chem-v1.tsv.
    assert_eq!(CORPUS_PATH, "data/vv-corpus/chem/chem-v1.tsv");
    let t = Instant::now();
    let stage = |name: &str, corpus_at: &str| -> std::path::PathBuf {
        let ws = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("chem-claims-corpus-{name}-{}", std::process::id()));
        for (rel, text) in [
            (
                "crates/fchem-vv/registers/gates.txt",
                std::fs::read_to_string(root().join("crates/fchem-vv/registers/gates.txt"))
                    .expect("gates.txt"),
            ),
            (
                "data/journeys/INDEX.toml",
                std::fs::read_to_string(root().join("data/journeys/INDEX.toml")).expect("INDEX"),
            ),
            (corpus_at, "vvreg:chem-d2-probe\tfixture\n".to_owned()),
        ] {
            let path = ws.join(rel);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            std::fs::write(&path, text).expect("write");
        }
        ws
    };
    let plan = check::context(&stage("plan", CORPUS_PATH), None, None).expect("context");
    let old =
        check::context(&stage("old", "data/corpus/chem-v1.tsv"), None, None).expect("context");
    let want = BTreeSet::from(["vvreg:chem-d2-probe".to_owned()]);
    let ok = plan.corpus.as_ref() == Some(&want) && old.corpus.is_none();
    emit(
        Path::new(env!("CARGO_TARGET_TMPDIR")),
        "bd059_rule_10_corpus_path.jsonl",
        &[line(
            "BD-059.07",
            "chem-claims/rule-10/default-corpus-path".into(),
            &[("corpus_path", b3::digest(CORPUS_PATH.as_bytes()))],
            ok,
            t,
        )],
    )
    .expect("log");
    assert_eq!(plan.corpus, Some(want), "the plan path is the default");
    assert_eq!(
        old.corpus, None,
        "a manifest at the old data/corpus/ path is not read by default"
    );
}
