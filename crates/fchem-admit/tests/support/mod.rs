//! Shared test support for `fchem-admit` (integration tests, and the crate's own `#[cfg(test)]` modules through a
//! `#[path]` include): a seeded generator, claim builders, and §56.0 JSON-lines log lines checked against
//! docs/delivery/LOG_SCHEMA.md before they print, so a non-conformant line fails its test.
#![allow(dead_code)]

use fchem_admit::enclosure::Definition;
use fchem_admit::{PolicyFingerprint, Refusal};
use fchem_claim::claim::{ClaimSubject, MaturityLevel, QuantityKind, SubjectRef};
use fchem_claim::origin::ModelSource;
use fchem_claim::refs::{
    CandidateDesignRef, ObservationRef, RunReceiptRef, RungId, StateCheckpointRef,
};
use fchem_claim::{
    ChemClaim, ClaimForm, ClaimKey, ClaimParts, EstimatedDeclaration, IngestCapability,
};
use fs_evidence::{Color, Evidence, NumericalCertificate, ProvenanceHash};
use std::fmt::Write as _;
use std::io::Write as _;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// Default seeded case count for every property (§56.0 rule 3: at least 256).
pub const CASES: u64 = 256;

/// SplitMix64. A failing case prints its seed so it replays exactly (`FCHEM_TEST_SEED`).
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, bound: u64) -> u64 {
        self.next_u64() % bound
    }

    pub fn index(&mut self, len: usize) -> usize {
        self.below(len as u64) as usize
    }

    pub fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }

    pub fn bytes32(&mut self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for chunk in out.chunks_mut(8) {
            chunk.copy_from_slice(&self.next_u64().to_le_bytes());
        }
        out
    }
}

pub fn master_seed(default: u64) -> u64 {
    std::env::var("FCHEM_TEST_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

pub fn case_seed(master: u64, index: u64) -> u64 {
    Rng::new(master ^ index.wrapping_mul(0xd134_2543_de82_ef95)).next_u64()
}

pub fn json_str(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `b3:<hex64>` of `bytes`.
pub fn b3(bytes: &[u8]) -> String {
    format!("b3:{}", fs_blake3::hash_bytes(bytes).to_hex())
}

fn is_lower_hex(text: &str, len: usize) -> bool {
    text.len() == len
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The tested revision: `FCHEM_GIT_REV` when it is 40 lowercase hex digits, else the sentinel `"unrecorded"` (which
/// `cargo xtask check-log` rejects on purpose). Never calls `git` (rch workers have no `.git`) and never panics.
/// Runners export it: `FCHEM_GIT_REV=$(git rev-parse HEAD) RCH_ENV_ALLOWLIST=FCHEM_GIT_REV cargo test ...`.
pub fn git_rev() -> String {
    match std::env::var("FCHEM_GIT_REV") {
        Ok(rev) if is_lower_hex(&rev, 40) => rev,
        _ => "unrecorded".to_owned(),
    }
}

/// UTC time as RFC 3339 with milliseconds, std only.
pub fn rfc3339_now() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after 1970");
    let secs = now.as_secs();
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        rem / 3_600,
        rem / 60 % 60,
        rem % 60,
        now.subsec_millis()
    )
}

const JOURNEY_OUTCOMES: [&str; 5] = ["Evaluated", "Refused", "Indeterminate", "Absent", "Failed"];
const CHECK_OUTCOMES: [&str; 4] = ["PASS", "PENDING", "FAIL", "Unavailable"];
const COLOURS: [&str; 3] = ["Verified", "Estimated", "Validated"];

/// `(wall_s, rss_mib, cores)`: RULE 1.1 caps for checks; journey lines use the journey's per-run budget.
pub type Budget = (u32, u32, u32);
pub const RULE_1_1: Budget = (3600, 16384, 8);
/// `data/journeys/j-b-01-network/journey.toml` `[budget]` per_run: 30 s, 1024 MiB, 1 core.
pub const J_B_01: Budget = (30, 1024, 1);

/// One §56.0 line. `inputs` are `(name, "b3:<hex64>")` pairs or `("seed", "seed:<u64>")`.
pub struct Line {
    pub bead: &'static str,
    pub journey: Option<&'static str>,
    pub stage: String,
    pub inputs: Vec<(String, String)>,
    pub outcome: &'static str,
    pub refusal: Option<String>,
    pub colour: Option<&'static str>,
    /// The JSON array of grants the line records (`GrantSet::summary_json`).
    pub grants: String,
    pub policy: Option<String>,
    pub budget: Budget,
    pub extra: Vec<(String, String)>,
    pub started: Instant,
}

impl Line {
    /// A non-journey check line, `PASS` unless set otherwise.
    pub fn check(bead: &'static str, stage: impl Into<String>, started: Instant) -> Self {
        Self {
            bead,
            journey: None,
            stage: stage.into(),
            inputs: Vec::new(),
            outcome: "PASS",
            refusal: None,
            colour: None,
            grants: "[]".to_owned(),
            policy: None,
            budget: RULE_1_1,
            extra: Vec::new(),
            started,
        }
    }

    pub fn input(mut self, name: &str, value: String) -> Self {
        self.inputs.push((name.to_owned(), value));
        self
    }

    pub fn seed(self, seed: u64) -> Self {
        self.input("seed", format!("seed:{seed}"))
    }

    pub fn refused(mut self, refusal: &Refusal) -> Self {
        self.refusal = Some(refusal.code.as_str().to_owned());
        self
    }

    pub fn colour(mut self, colour: &'static str) -> Self {
        self.colour = Some(colour);
        self
    }

    pub fn grants(mut self, summary: String) -> Self {
        self.grants = summary;
        self
    }

    pub fn policy(mut self, policy: PolicyFingerprint) -> Self {
        self.policy = Some(policy.b3());
        self
    }

    pub fn extra(mut self, name: &str, json: String) -> Self {
        self.extra.push((name.to_owned(), json));
        self
    }

    /// Render, asserting the LOG_SCHEMA rules this line can break.
    pub fn render(&self) -> String {
        let vocabulary: &[&str] = if self.journey.is_some() {
            &JOURNEY_OUTCOMES
        } else {
            &CHECK_OUTCOMES
        };
        assert!(
            vocabulary.contains(&self.outcome),
            "outcome {:?} outside {vocabulary:?}",
            self.outcome
        );
        match (&self.refusal, self.outcome) {
            (None, "Refused") => panic!("a Refused line needs its refusal code"),
            (Some(code), "Evaluated" | "Absent") => {
                panic!("an {} line carries refusal {code}", self.outcome)
            }
            (Some(code), _) => assert!(
                ["FCHEM-CLM-", "FCHEM-ID-", "FCHEM-NUM-"]
                    .iter()
                    .any(|p| code.starts_with(p)),
                "refusal {code} is not a canonical code"
            ),
            _ => {}
        }
        if let Some(colour) = self.colour {
            assert!(
                COLOURS.contains(&colour),
                "colour {colour} outside {COLOURS:?}"
            );
        }
        if let Some(policy) = &self.policy {
            assert!(
                policy
                    .strip_prefix("b3:")
                    .is_some_and(|h| is_lower_hex(h, 64)),
                "policy {policy}"
            );
        }
        assert!(
            !self.inputs.is_empty(),
            "inputs must name what the case read"
        );
        for (name, value) in &self.inputs {
            let ok = value
                .strip_prefix("b3:")
                .is_some_and(|h| is_lower_hex(h, 64))
                || (name == "seed"
                    && value
                        .strip_prefix("seed:")
                        .is_some_and(|s| s.parse::<u64>().is_ok()));
            assert!(
                ok,
                "input {name} = {value:?} is neither b3:<hex64> nor a seed"
            );
        }
        let inputs: Vec<String> = self
            .inputs
            .iter()
            .map(|(n, v)| format!("{}:{}", json_str(n), json_str(v)))
            .collect();
        let run = std::env::var("FCHEM_RUN_ID").unwrap_or_else(|_| {
            format!(
                "fchem-admit-{}-{}",
                std::process::id(),
                self.started.elapsed().as_nanos()
            )
        });
        let mut line = format!(
            "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":{},\"stage\":{},\"crate\":\"fchem-admit\",\"git_rev\":{},\
             \"inputs\":{{{}}},\"outcome\":{},\"refusal\":{},\"colour\":{},\"grants\":{},\"policy\":{},\
             \"budget\":{{\"wall_s\":{},\"rss_mib\":{},\"cores\":{}}},\"elapsed_ms\":{}",
            json_str(&rfc3339_now()),
            json_str(&run),
            json_str(self.bead),
            self.journey.map_or("null".to_owned(), json_str),
            json_str(&self.stage),
            json_str(&git_rev()),
            inputs.join(","),
            json_str(self.outcome),
            self.refusal.as_deref().map_or("null".to_owned(), json_str),
            self.colour.map_or("null".to_owned(), json_str),
            self.grants,
            self.policy.as_deref().map_or("null".to_owned(), json_str),
            self.budget.0,
            self.budget.1,
            self.budget.2,
            self.started.elapsed().as_millis(),
        );
        for (name, json) in &self.extra {
            let _ = write!(line, ",{}:{json}", json_str(name));
        }
        line.push('}');
        line
    }
}

/// Print each line (extract with `grep '^{"ts":'`) and write them to `<CARGO_TARGET_TMPDIR>/<file>` when that
/// directory exists; returns the log's BLAKE3 hex digest, also printed.
pub fn emit(file: &str, lines: &[String]) -> String {
    let mut text = String::new();
    for line in lines {
        println!("{line}");
        text.push_str(line);
        text.push('\n');
    }
    if let Some(dir) = option_env!("CARGO_TARGET_TMPDIR") {
        let path = std::path::Path::new(dir).join(file);
        if let Ok(mut handle) = std::fs::File::create(&path) {
            handle.write_all(text.as_bytes()).expect("write log file");
        }
    }
    let digest = fs_blake3::hash_bytes(text.as_bytes()).to_hex();
    println!("log {file} lines {} blake3 {digest}", lines.len());
    digest
}

// ---------------------------------------------------------------------------------------------------------------
// Claim builders.

pub fn subject(b: u8) -> ClaimSubject {
    ClaimSubject {
        subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([b; 32])),
        checkpoint: None,
    }
}

pub fn subject_at(b: u8, checkpoint: u8) -> ClaimSubject {
    ClaimSubject {
        subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([b; 32])),
        checkpoint: Some(StateCheckpointRef::from_full_bytes([checkpoint; 32])),
    }
}

pub fn estimated(estimator: &str, dispersion: f64) -> Color {
    Color::Estimated {
        estimator: estimator.into(),
        dispersion,
    }
}

pub fn declared(dispersion: f64) -> EstimatedDeclaration {
    EstimatedDeclaration::new(estimated("fchem:kver-test", dispersion)).expect("Estimated declares")
}

pub fn key(text: &str) -> ClaimKey {
    ClaimKey::new(text).expect("valid key")
}

/// The rung that "computes" a definitional value: a model-free recomputation.
pub fn rung(b: u8) -> ModelSource {
    ModelSource::Rung(RungId::from_full_bytes([b; 32]))
}

pub fn run(b: u8) -> RunReceiptRef {
    RunReceiptRef::from_full_bytes([b; 32])
}

/// A Computed, definitional, Absolute, model-free claim stating `[lo, hi]` with value and QoI `value`.
pub fn definitional(key_text: &str, value: f64, lo: f64, hi: f64) -> ChemClaim<f64> {
    let mut evidence = Evidence::exact(value, ProvenanceHash(7));
    evidence.numerical = if lo.to_bits() == hi.to_bits() {
        NumericalCertificate::exact(lo)
    } else {
        NumericalCertificate::enclosure(lo, hi)
    };
    ChemClaim::computed(
        ClaimParts {
            key: key(key_text),
            subject: subject(1),
            evidence,
            form: ClaimForm::Absolute,
            quantity: QuantityKind::Definitional,
            provider_level: MaturityLevel::L2,
        },
        rung(2),
        run(3),
        declared(0.0),
    )
}

/// The honest claim for `definition`: K-VER's own recomputed interval, value at its lower bound.
pub fn honest(key_text: &str, definition: &Definition) -> ChemClaim<f64> {
    let r = definition.recompute().expect("the definition recomputes");
    definitional(key_text, r.lo, r.lo, r.hi)
}

/// A Measured, empirical claim through the fixture door (`admission-fixtures`; BD-151 owns the production issuer).
pub fn measured(key_text: &str, value: f64, observation: u8) -> ChemClaim<f64> {
    let ingest = IngestCapability::issue_for_admission_fixtures();
    let mut evidence = Evidence::exact(value, ProvenanceHash(11));
    evidence.numerical = NumericalCertificate::estimate(value * 0.98, value * 1.02);
    ingest.measured_claim(
        ClaimParts {
            key: key(key_text),
            subject: subject(4),
            evidence,
            form: ClaimForm::Absolute,
            quantity: QuantityKind::Empirical,
            provider_level: MaturityLevel::L2,
        },
        ObservationRef::from_full_bytes([observation; 32]),
        Some(declared(0.02)),
    )
}

/// A Computed empirical model output with an estimate certificate.
pub fn model_output(key_text: &str, value: f64) -> ChemClaim<f64> {
    let mut evidence = Evidence::exact(value, ProvenanceHash(13));
    evidence.numerical = NumericalCertificate::estimate(value * 0.9, value * 1.1);
    evidence.model.cards = vec!["fchem:gc-model".to_owned()];
    ChemClaim::computed(
        ClaimParts {
            key: key(key_text),
            subject: subject(5),
            evidence,
            form: ClaimForm::Absolute,
            quantity: QuantityKind::Empirical,
            provider_level: MaturityLevel::L2,
        },
        rung(6),
        run(7),
        declared(0.1),
    )
}

/// One covered-field mutation of an honest K-VER claim, and the digest field it must move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mutation {
    Subject,
    Checkpoint,
    Key,
    ModelVersion,
    Run,
    Value,
    Interval,
    Declared,
    Model,
    Provenance,
    Form,
    Quantity,
    ProviderLevel,
}

impl Mutation {
    pub const ALL: [Self; 13] = [
        Self::Subject,
        Self::Checkpoint,
        Self::Key,
        Self::ModelVersion,
        Self::Run,
        Self::Value,
        Self::Interval,
        Self::Declared,
        Self::Model,
        Self::Provenance,
        Self::Form,
        Self::Quantity,
        Self::ProviderLevel,
    ];

    /// The covered digest field this mutation changes.
    pub fn field(self) -> fchem_admit::DigestField {
        use fchem_admit::DigestField as F;
        match self {
            Self::Subject | Self::Checkpoint => F::Subject,
            Self::Key => F::Key,
            Self::ModelVersion | Self::Run => F::Origin,
            Self::Value => F::Value,
            Self::Interval | Self::Declared => F::Uncertainty,
            Self::Model => F::Model,
            Self::Provenance => F::Provenance,
            Self::Form => F::Form,
            Self::Quantity | Self::ProviderLevel => F::Quantity,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Subject => "subject",
            Self::Checkpoint => "checkpoint",
            Self::Key => "method",
            Self::ModelVersion => "model-version",
            Self::Run => "run",
            Self::Value => "value",
            Self::Interval => "interval",
            Self::Declared => "declared",
            Self::Model => "model",
            Self::Provenance => "provenance",
            Self::Form => "form",
            Self::Quantity => "quantity",
            Self::ProviderLevel => "provider-level",
        }
    }
}

/// The honest claim for `definition` (`mutation` `None`) or that claim with one covered field changed.
pub fn claim_for(definition: &Definition, mutation: Option<Mutation>) -> ChemClaim<f64> {
    let r = definition.recompute().expect("the definition recomputes");
    let m = |x: Mutation| mutation == Some(x);
    let value = if m(Mutation::Value) {
        r.lo.next_up()
    } else {
        r.lo
    };
    let hi = if m(Mutation::Interval) {
        r.hi.next_up()
    } else {
        r.hi
    };
    let mut evidence = Evidence::exact(
        value,
        ProvenanceHash(if m(Mutation::Provenance) { 8 } else { 7 }),
    );
    evidence.numerical = if r.lo.to_bits() == hi.to_bits() {
        NumericalCertificate::exact(r.lo)
    } else {
        NumericalCertificate::enclosure(r.lo, hi)
    };
    if m(Mutation::Model) {
        evidence.model.assumptions = vec!["ideal-mixing".to_owned()];
    }
    let parts = ClaimParts {
        key: key(if m(Mutation::Key) {
            "kver.value.other-method"
        } else {
            "kver.value"
        }),
        subject: if m(Mutation::Subject) {
            subject(9)
        } else if m(Mutation::Checkpoint) {
            subject_at(1, 5)
        } else {
            subject(1)
        },
        evidence,
        form: if m(Mutation::Form) {
            ClaimForm::Prior
        } else {
            ClaimForm::Absolute
        },
        quantity: if m(Mutation::Quantity) {
            QuantityKind::Empirical
        } else {
            QuantityKind::Definitional
        },
        provider_level: if m(Mutation::ProviderLevel) {
            MaturityLevel::L3
        } else {
            MaturityLevel::L2
        },
    };
    ChemClaim::computed(
        parts,
        rung(if m(Mutation::ModelVersion) { 9 } else { 2 }),
        run(if m(Mutation::Run) { 9 } else { 3 }),
        declared(if m(Mutation::Declared) { 0.5 } else { 0.0 }),
    )
}

/// Element symbols the property generators draw from (all carry standard atomic weights in the pinned table).
pub const ELEMENTS: [&str; 12] = [
    "H", "C", "N", "O", "F", "Na", "Mg", "Si", "P", "S", "Cl", "K",
];

/// A random neutral formula of 1-4 distinct elements, counts 1-24.
pub fn random_formula(rng: &mut Rng) -> String {
    let mut used = Vec::new();
    let mut out = String::new();
    for _ in 0..=rng.below(4) {
        let element = ELEMENTS[rng.index(ELEMENTS.len())];
        if used.contains(&element) {
            continue;
        }
        used.push(element);
        out.push_str(element);
        let count = 1 + rng.below(24);
        if count > 1 {
            let _ = write!(out, "{count}");
        }
    }
    out
}
