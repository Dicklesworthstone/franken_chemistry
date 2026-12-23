//! Shared helpers for the BD-059.03–.10 `check-chem-claims` tests: the committed seed rows, a live context, a seeded
//! std-only PRNG (BD-017), §56.0 lines, and a scratch workspace with declared gate inputs and receipts (rule 2).
//!
//! What green does NOT prove: anything; these are helpers. Each test file states its own limits.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

use xtask::check_chem_claims::check::{self, ClaimsVerdict, Context};
use xtask::check_chem_claims::model::{
    Evidence, EvidenceKind, GateEvidence, GateState, ImplStatus, ProviderScope, Registry, Row,
};
use xtask::check_chem_claims::receipts::{self, GateInputs, Receipt, ReceiptEnv};
use xtask::journey::b3;
use xtask::journey::run_log::{RunLine, emit};

/// Seeded cases per property (§56.0 default, at least 256).
pub const CASES: u64 = 256;

pub fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
}

/// `FCHEM_SEED` when set, else `default`.
pub fn base_seed(default: u64) -> u64 {
    std::env::var("FCHEM_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

/// splitmix64.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).expect("small")
    }
    pub fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
    pub fn coin(&mut self) -> bool {
        self.next() & 1 == 1
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

pub fn claims_text() -> String {
    std::fs::read_to_string(root().join("fchem-claims.json")).expect("fchem-claims.json")
}

pub fn seed_registry() -> Registry {
    Registry::parse(&claims_text()).expect("the committed registry reads")
}

/// The committed registry before its gates ran: no gate names a run and no row is `green`. A gate test that needs a
/// passing registry reads this one. With the receipts left in, one stale receipt failed it, so after a change no
/// refresh could renew that gate.
pub fn claims_before_any_run() -> String {
    let mut reg = seed_registry();
    for row in &mut reg.rows {
        if row.gate == GateState::Green {
            row.gate = GateState::Ungated;
        }
        for evidence in row.gate_evidence.values_mut() {
            evidence.last_run = None;
        }
    }
    reg.render()
}

/// The committed row `key` as it was before its gates ran (see [`claims_before_any_run`]). A gate arm that checks one row
/// against the live workspace takes its row from here. With a `green` row's `last_run` left in, the check opens that
/// row's receipts and hashes the inputs of every gate they name. Those are files the arm's own gate does not declare, so
/// the gate could get no receipt (G-VV-CGR-01 at 2d5bfc8a: ten such reads).
pub fn seed_row_before_any_run(key: &str) -> Row {
    Registry::parse(&claims_before_any_run())
        .expect("the committed registry reads")
        .rows
        .into_iter()
        .find(|r| r.key.to_string() == key)
        .unwrap_or_else(|| panic!("seed row {key}"))
}

pub fn seed_row(key: &str) -> Row {
    seed_registry()
        .rows
        .into_iter()
        .find(|r| r.key.to_string() == key)
        .unwrap_or_else(|| panic!("seed row {key}"))
}

pub fn live_context() -> Context {
    check::context(root(), None, None).expect("workspace context")
}

/// A registry holding `rows`, with the committed restrictions.
pub fn registry(rows: Vec<Row>) -> Registry {
    Registry {
        restrictions: seed_registry().restrictions,
        rows,
        gate_evidence: None,
    }
}

/// `rule`'s finding details when `r` is the only row.
pub fn details(ctx: &Context, r: Row, rule: &str) -> Vec<String> {
    check::check(&registry(vec![r]), "b3:x", ctx)
        .findings
        .into_iter()
        .filter(|f| f.rule == rule)
        .map(|f| f.detail)
        .collect()
}

/// The rules a verdict fired.
pub fn rules(v: &ClaimsVerdict) -> BTreeSet<&'static str> {
    v.findings.iter().map(|f| f.rule).collect()
}

/// One §56.0 line (`crate` xtask, `journey` null), validated as it renders.
pub fn line(bead: &str, stage: &str, inputs: &[(&str, String)], ok: bool, t: Instant) -> String {
    let mut l = RunLine::check(bead, stage, t).outcome(if ok { "PASS" } else { "FAIL" });
    for (n, v) in inputs {
        l = l.input(n, v.clone());
    }
    l.render()
        .unwrap_or_else(|e| panic!("log line does not validate: {e}"))
}

/// Print `lines` and write them to `CARGO_TARGET_TMPDIR/<file>`.
pub fn log(file: &str, lines: &[String]) {
    emit(Path::new(env!("CARGO_TARGET_TMPDIR")), file, lines).expect("write log");
}

pub fn d(s: &str) -> String {
    b3::digest(s.as_bytes())
}

/// A fresh scratch directory under `CARGO_TARGET_TMPDIR`.
pub fn scratch(name: &str) -> PathBuf {
    let p = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("chem-claims-{name}-{}", std::process::id()));
    if p.exists() {
        // A rerun in the same process id: start from a fresh sibling, never delete.
        let mut n = 1;
        loop {
            let q = p.with_extension(n.to_string());
            if !q.exists() {
                std::fs::create_dir_all(&q).expect("scratch");
                return q;
            }
            n += 1;
        }
    }
    std::fs::create_dir_all(&p).expect("scratch");
    p
}

pub fn write(dir: &Path, rel: &str, text: &str) {
    let p = dir.join(rel);
    std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
    std::fs::write(p, text).expect("write");
}

/// The gate every receipt fixture runs (a declared `DeterministicInvariant` gate in the live register).
pub const GATE: &str = "G-VV-CG5-01";
/// A candidate revision for the fixtures (never a real commit; no git is called).
pub const REV_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
pub const REV_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// The declared inputs of [`GATE`] in a fixture workspace: one per digest group, the claims registry among them.
pub fn declared() -> GateInputs {
    GateInputs {
        inputs: vec![
            ("source".into(), "src/".into()),
            ("manifest".into(), "Cargo.toml".into()),
            ("policy".into(), "policy/permissions.toml".into()),
            ("obligation".into(), "fchem-claims.json".into()),
            ("fixture".into(), "fixtures/case.tsv".into()),
            ("scope".into(), "scope/provider.toml".into()),
        ],
        env: BTreeMap::from([("isa".to_owned(), "aarch64".to_owned())]),
    }
}

/// Every file a fixture workspace declares, for reads and mutations.
pub const DECLARED_FILES: [&str; 7] = [
    "src/lib.rs",
    "src/arm.rs",
    "Cargo.toml",
    "policy/permissions.toml",
    "fchem-claims.json",
    "fixtures/case.tsv",
    "scope/provider.toml",
];

/// A row that derives `green` once its receipt is fresh: implemented, provider scope resolved, one battery gate with
/// planted and honest refs, and one fixture evidence entry.
pub fn green_row(last_run: Option<&str>) -> Row {
    let mut r = seed_row("touch/wk-pcm-composite-contact-transient/contact-temperature");
    r.implementation_status = ImplStatus::Implemented;
    r.provider_scope = Some(ProviderScope {
        equations: "card:touch-contact#equations".into(),
        solver_family: "card:touch-contact#solver".into(),
        ensemble: "card:touch-contact#ensemble".into(),
        boundary: "card:touch-contact#boundary".into(),
        algorithms: "card:touch-contact#algorithms".into(),
    });
    r.gate_battery = BTreeSet::from([GATE.to_owned()]);
    r.gate_evidence = BTreeMap::from([(
        GATE.to_owned(),
        GateEvidence {
            planted: "xtask/tests/cg5_01.rs::planted".into(),
            honest: "xtask/tests/cg5_01.rs::honest".into(),
            last_run: last_run.map(str::to_owned),
        },
    )]);
    r.evidence = vec![Evidence {
        kind: EvidenceKind::Fixture,
        reference: "fixtures/case.tsv".into(),
    }];
    r
}

/// A scratch workspace holding the declared inputs (the claims registry carries `rows`), and its receipt environment
/// at candidate `rev`.
pub fn workspace(name: &str, rows: &[Row], rev: &str) -> ReceiptEnv {
    let dir = scratch(name);
    write(
        &dir,
        "src/lib.rs",
        "pub fn evaluate(x: f64) -> f64 { x * 2.0 }\n",
    );
    write(&dir, "src/arm.rs", "pub const ARM: &str = \"cg5-01\";\n");
    write(&dir, "Cargo.toml", "[package]\nname = \"fixture\"\n");
    write(&dir, "policy/permissions.toml", "version = 1\n");
    write(&dir, "fixtures/case.tsv", "case\tvalue\nc1\t1.5\n");
    write(&dir, "scope/provider.toml", "equations = \"touch\"\n");
    write(&dir, "fchem-claims.json", &registry(rows.to_vec()).render());
    write(&dir, "receipts/.keep", "");
    write(&dir, "undeclared/extra.toml", "x = 1\n");
    let kinds = receipts::read_kinds(
        &std::fs::read_to_string(root().join("crates/fchem-vv/registers/gates.txt"))
            .expect("gates"),
    );
    ReceiptEnv {
        root: dir,
        store: None,
        candidate_rev: Some(rev.to_owned()),
        declarations: BTreeMap::from([(GATE.to_owned(), declared())]),
        kinds,
        corpus: None,
        digest_memo: None,
    }
}

/// A receipt of [`GATE`] for `row` at `revision`, with digests computed over `env`'s declared inputs now.
pub fn receipt(env: &ReceiptEnv, row: &Row, revision: Option<&str>) -> Receipt {
    Receipt {
        gate: GATE.into(),
        row: row.key.to_string(),
        revision: revision.map(str::to_owned),
        digests: receipts::compute_digests(&env.root, &declared()).expect("digests"),
        observed_reads: DECLARED_FILES.iter().map(|s| (*s).to_owned()).collect(),
        env: BTreeMap::from([
            ("isa".to_owned(), "aarch64".to_owned()),
            ("host_class".to_owned(), "an rch worker".to_owned()),
        ]),
        planted: "failed".into(),
        honest: "passed".into(),
        tested_subject: Some(row.key.subject_family.clone()),
        target_subject: Some(row.key.subject_family.clone()),
        oc_envelope: None,
    }
}

/// Commit `rc` in tree at `receipts/<name>.json`; returns the `last_run` ref.
pub fn commit_receipt(env: &ReceiptEnv, name: &str, rc: &Receipt) -> String {
    let rel = format!("receipts/{name}.json");
    write(&env.root, &rel, &receipts::render_receipt(rc));
    format!("receipt:{rel}")
}

/// Publish `rc` out of tree in a content-addressed store at `store`; returns the `last_run` ref.
pub fn publish_receipt(store: &Path, rc: &Receipt) -> String {
    let text = receipts::render_receipt(rc);
    let hex = b3::hex(&b3::hash(text.as_bytes()));
    write(store, &hex, &text);
    format!("ledger:b3:{hex}")
}

/// A live context whose receipt environment is `env` (gate kinds and the rest from the workspace).
pub fn context_with(env: ReceiptEnv) -> Context {
    let mut ctx = live_context();
    ctx.receipts = env;
    ctx
}

/// The stored-vs-derived `rule-2` findings of `r` alone.
pub fn rule2(ctx: &Context, r: Row) -> Vec<String> {
    details(ctx, r, "rule-2")
}

/// The tally of `key` in `v`.
pub fn tally(v: &ClaimsVerdict, key: &str) -> Option<(GateState, GateState)> {
    v.tallies
        .iter()
        .find(|t| t.key == key)
        .map(|t| (t.derived, t.stored))
}
