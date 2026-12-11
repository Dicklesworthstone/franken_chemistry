//! Shared integration-test support: a seeded generator, byte-level frame surgery for forged inputs, and §56.0
//! JSON-lines logging (field names provisional until BD-018 fixes the schema), as `fchem-formula`'s support writes
//! them, with `colour` added.
#![allow(dead_code)]

use fchem_elements::codec::{Decoder, Encoder, Field};
use std::fmt::Write as _;
use std::io::Write as _;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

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

/// A field whose payload is the given bytes verbatim.
pub struct RawBytes(pub Vec<u8>);

impl Field for RawBytes {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&self.0);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(decoder.rest().to_vec()))
    }
}

/// An `f64` as its exact little-endian bits, as the claim codec writes it.
pub struct Bits(pub f64);

impl Field for Bits {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&self.0.to_bits().to_le_bytes());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(f64::from_bits(u64::from_le_bytes(decoder.raw()?))))
    }
}

/// Split canonical bytes into their top-level frames (`u64` LE length, then the payload), keeping each frame whole.
pub fn frames(bytes: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let len = u64::from_le_bytes(bytes[at..at + 8].try_into().expect("8-byte length")) as usize;
        out.push(&bytes[at..at + 8 + len]);
        at += 8 + len;
    }
    assert_eq!(at, bytes.len(), "trailing bytes after the last frame");
    out
}

/// Replace the one top-level frame whose bytes contain `marker` with `replacement` (a whole frame).
pub fn replace_frame(bytes: &[u8], marker: &[u8], replacement: &[u8]) -> Vec<u8> {
    let parts = frames(bytes);
    let hits: Vec<usize> = parts
        .iter()
        .enumerate()
        .filter(|(_, f)| f.windows(marker.len()).any(|w| w == marker))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(hits.len(), 1, "the marker must name exactly one frame");
    let mut out = Vec::with_capacity(bytes.len() + replacement.len());
    for (i, frame) in parts.iter().enumerate() {
        out.extend_from_slice(if i == hits[0] { replacement } else { frame });
    }
    out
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

/// `{"blake3":<hash of text>,"text":<text>}`: what the case read, and its hash.
pub fn input_of(text: &str) -> String {
    format!(
        "{{\"blake3\":{},\"text\":{}}}",
        json_str(&fs_blake3::hash_bytes(text.as_bytes()).to_hex()),
        json_str(text)
    )
}

pub struct LogLine<'a> {
    pub bead: &'a str,
    pub journey: Option<&'a str>,
    pub stage: &'a str,
    pub inputs: String,
    pub outcome: String,
    pub refusal: Option<&'a str>,
    pub colour: Option<&'a str>,
    pub started: Instant,
}

impl LogLine<'_> {
    pub fn render(&self) -> String {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let run = std::env::var("FCHEM_RUN_ID").unwrap_or_else(|_| "local".to_owned());
        // The test binary cannot run git under rch; the caller exports the revision it tested.
        let git_rev = std::env::var("FCHEM_GIT_REV").unwrap_or_else(|_| "unrecorded".to_owned());
        format!(
            "{{\"ts\":{ts},\"run\":{},\"bead\":{},\"journey\":{},\"stage\":{},\"crate\":\"fchem-claim\",\"git_rev\":{},\"inputs\":{},\"outcome\":{},\"refusal\":{},\"colour\":{},\"grants\":[],\"policy\":null,\"budget\":{{\"wall_s\":3600,\"rss_mib\":16384,\"cores\":8}},\"elapsed_ms\":{}}}",
            json_str(&run),
            json_str(self.bead),
            self.journey.map_or("null".to_owned(), json_str),
            json_str(self.stage),
            json_str(&git_rev),
            self.inputs,
            self.outcome,
            self.refusal.map_or("null".to_owned(), json_str),
            self.colour.map_or("null".to_owned(), json_str),
            self.started.elapsed().as_millis(),
        )
    }
}

/// Print each line and write them to `<CARGO_TARGET_TMPDIR>/<file>`; returns the log's BLAKE3 hex digest.
pub fn emit(file: &str, lines: &[String]) -> String {
    let mut text = String::new();
    for line in lines {
        println!("{line}");
        text.push_str(line);
        text.push('\n');
    }
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(file);
    let mut handle = std::fs::File::create(&path).expect("create log file");
    handle.write_all(text.as_bytes()).expect("write log file");
    let digest = fs_blake3::hash_bytes(text.as_bytes()).to_hex();
    println!("log {} blake3 {digest}", path.display());
    digest
}

// ---------------------------------------------------------------------------------------------------------------
// §56.0 lines in the binding `docs/delivery/LOG_SCHEMA.md` format (BD-048 onward): RFC 3339 `ts`, a 40-hex `git_rev`
// (or the sentinel "unrecorded", which `cargo xtask check-log` rejects on purpose), `inputs` as named `b3:` digests or
// a `seed:` entry, and the non-journey outcome vocabulary.

fn is_lower_hex(text: &str, len: usize) -> bool {
    text.len() == len
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `FCHEM_GIT_REV` when it is 40 lowercase hex digits, else "unrecorded". Never calls git.
pub fn git_rev() -> String {
    match std::env::var("FCHEM_GIT_REV") {
        Ok(rev) if is_lower_hex(&rev, 40) => rev,
        _ => "unrecorded".to_owned(),
    }
}

/// UTC now as RFC 3339 with milliseconds, std only.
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

/// Emit `line` prefixed with `BD452_LOG_LINE:` when `FCHEM_BD452_EMIT_LOGS=1` is set.
pub fn maybe_emit_bd452_log_line(line: &str) {
    if std::env::var("FCHEM_BD452_EMIT_LOGS").as_deref() == Ok("1") {
        println!("BD452_LOG_LINE:{line}");
    }
}

/// Emit `line` prefixed with `BD350_LOG_LINE:` when `FCHEM_BD350_EMIT_LOGS=1` is set.
pub fn maybe_emit_bd350_log_line(line: &str) {
    if std::env::var("FCHEM_BD350_EMIT_LOGS").as_deref() == Ok("1") {
        println!("BD350_LOG_LINE:{line}");
    }
}

/// Build a deterministic `(CandidateDesign, Option<StateCheckpointRef>)` slot subject for BD-350 tests.
pub fn make_slot_subject(
    formulation_bytes: [u8; 32],
    route_bytes: [u8; 32],
    lot: &str,
    with_checkpoint: bool,
) -> fchem_claim::slot::SlotSubject {
    use fchem_elements::codec::Id;
    use fchem_formulation::{CandidateDesign, FormulationId, ProcessRouteId};
    use fchem_specimen::{Reservoirs, SpecimenRef, StateCheckpointRef};
    let design = CandidateDesign::new(
        FormulationId::from_full_bytes(formulation_bytes),
        ProcessRouteId::from_full_bytes(route_bytes),
    );
    let checkpoint = with_checkpoint.then(|| {
        let specimen = SpecimenRef::measured(
            fchem_specimen::CandidateDesign {
                formulation: Id::from_full_bytes(formulation_bytes),
                route: Id::from_full_bytes(route_bytes),
            },
            1,
            lot,
            fs_blake3::ContentHash(formulation_bytes),
            "plate-2mm",
        )
        .expect("specimen");
        StateCheckpointRef::root(&specimen, "end-of-cure", "bd-350.v1", Reservoirs::new())
            .expect("root checkpoint")
    });
    (design, checkpoint)
}

/// Build a `ChemClaim<SlotValue>` for `subj` with explicit `in_domain`, `estimator`, and `dispersion`.
pub fn make_slot_claim(
    subj: &fchem_claim::slot::SlotSubject,
    key: &str,
    value: fchem_claim::slot::SlotValue,
    in_domain: bool,
    estimator: &str,
    dispersion: f64,
) -> fchem_claim::claim::ChemClaim<fchem_claim::slot::SlotValue> {
    use fchem_claim::claim::{
        ChemClaim, ClaimKey, ClaimParts, EstimatedDeclaration, MaturityLevel,
        QuantityKind as ClaimQty,
    };
    use fchem_claim::form::ClaimForm;
    use fchem_claim::origin::ModelSource;
    use fchem_claim::refs::{RunReceiptRef, RungId};
    use fchem_claim::slot::claim_subject;
    use fs_evidence::{Color, Evidence, ProvenanceHash};

    let seed_bytes = *fs_blake3::hash_domain(estimator, subj.0.id().as_bytes()).as_bytes();
    let f = Evidence::exact(value.value(), ProvenanceHash::of_bytes(&seed_bytes));
    let mut model = f.model;
    model.in_domain = in_domain;
    let evidence = Evidence {
        value,
        qoi: f.qoi,
        numerical: f.numerical,
        statistical: f.statistical,
        model,
        sensitivity: f.sensitivity,
        provenance: f.provenance,
        adjoint_ref: f.adjoint_ref,
    };
    let decl = EstimatedDeclaration::new(Color::Estimated {
        estimator: estimator.to_owned(),
        dispersion,
    })
    .expect("EstimatedDeclaration");
    let parts = ClaimParts {
        key: ClaimKey::new(key).expect("ClaimKey"),
        subject: claim_subject(subj),
        evidence,
        form: ClaimForm::Prior,
        quantity: ClaimQty::Empirical,
        provider_level: MaturityLevel::L2,
    };
    ChemClaim::computed(
        parts,
        ModelSource::Rung(RungId::from_full_bytes(seed_bytes)),
        RunReceiptRef::from_full_bytes(seed_bytes),
        decl,
    )
}

/// `b3:<hex64>` of `bytes`.
pub fn b3(bytes: &[u8]) -> String {
    format!("b3:{}", fs_blake3::hash_bytes(bytes).to_hex())
}

/// One non-journey check line (`journey` null, crate `fchem-claim`, RULE 1.1 budget). `inputs` are `(name,
/// "b3:<hex64>")` pairs or `("seed", "seed:<u64>")`; `extra` holds already-rendered JSON values.
pub struct CheckLine {
    pub bead: &'static str,
    pub stage: String,
    pub inputs: Vec<(String, String)>,
    pub outcome: &'static str,
    pub refusal: Option<&'static str>,
    pub extra: Vec<(String, String)>,
    pub started: Instant,
}

impl CheckLine {
    /// Render, asserting the LOG_SCHEMA rules this line could break.
    pub fn render(&self) -> String {
        assert!(
            ["PASS", "PENDING", "FAIL", "Unavailable"].contains(&self.outcome),
            "outcome {:?} is outside the non-journey vocabulary",
            self.outcome
        );
        if let Some(code) = self.refusal {
            assert!(
                code.starts_with("FCHEM-"),
                "refusal {code} is not canonical"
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
                "fchem-claim-{}-{}",
                std::process::id(),
                self.started.elapsed().as_nanos()
            )
        });
        let mut line = format!(
            "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":null,\"stage\":{},\"crate\":\"fchem-claim\",\"git_rev\":{},\
             \"inputs\":{{{}}},\"outcome\":{},\"refusal\":{},\"colour\":null,\"grants\":[],\"policy\":null,\
             \"budget\":{{\"wall_s\":3600,\"rss_mib\":16384,\"cores\":8}},\"elapsed_ms\":{}",
            json_str(&rfc3339_now()),
            json_str(&run),
            json_str(self.bead),
            json_str(&self.stage),
            json_str(&git_rev()),
            inputs.join(","),
            json_str(self.outcome),
            self.refusal.map_or("null".to_owned(), json_str),
            self.started.elapsed().as_millis(),
        );
        for (name, json) in &self.extra {
            let _ = write!(line, ",{}:{json}", json_str(name));
        }
        line.push('}');
        line
    }
}

/// One journey stage line (BD-066: `journey` J-B-02, crate `fchem-claim`, RULE 1.1 budget) in the LOG_SCHEMA format:
/// `outcome` is a §37.2 `StageOutcome` label, a `Refused` line names its canonical code, and `inputs` are `b3:`
/// digests or a `seed:` entry. `extra` holds already-rendered JSON values.
pub struct JourneyLine {
    pub bead: &'static str,
    pub journey: &'static str,
    pub stage: &'static str,
    pub inputs: Vec<(String, String)>,
    pub outcome: &'static str,
    pub refusal: Option<String>,
    pub extra: Vec<(String, String)>,
    pub started: Instant,
}

impl JourneyLine {
    /// Render, asserting the LOG_SCHEMA rules this line could break.
    pub fn render(&self) -> String {
        assert!(
            ["Evaluated", "Refused", "Indeterminate", "Absent", "Failed"].contains(&self.outcome),
            "outcome {:?} is not a StageOutcome",
            self.outcome
        );
        assert_eq!(
            self.outcome == "Refused",
            self.refusal.is_some(),
            "a Refused line names its code, and only a Refused line does"
        );
        if let Some(code) = &self.refusal {
            assert!(
                code.starts_with("FCHEM-DUR-"),
                "refusal {code} is not a DUR code"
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
                "fchem-claim-{}-{}",
                std::process::id(),
                self.started.elapsed().as_nanos()
            )
        });
        let mut line = format!(
            "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":{},\"stage\":{},\"crate\":\"fchem-claim\",\"git_rev\":{},\
             \"inputs\":{{{}}},\"outcome\":{},\"refusal\":{},\"colour\":null,\"grants\":[],\"policy\":null,\
             \"budget\":{{\"wall_s\":3600,\"rss_mib\":16384,\"cores\":8}},\"elapsed_ms\":{}",
            json_str(&rfc3339_now()),
            json_str(&run),
            json_str(self.bead),
            json_str(self.journey),
            json_str(self.stage),
            json_str(&git_rev()),
            inputs.join(","),
            json_str(self.outcome),
            self.refusal.as_deref().map_or("null".to_owned(), json_str),
            self.started.elapsed().as_millis(),
        );
        for (name, json) in &self.extra {
            let _ = write!(line, ",{}:{json}", json_str(name));
        }
        line.push('}');
        line
    }
}

// ---------------------------------------------------------------------------------------------------------------
// BD-066: the refusal journey's checked-in data, read by this crate's own readers, and a Rust mirror of the §39.8
// measurement plan. The plan file (`protocols.toml`) is TOML, which this crate does not read (fchem-vv's adapter
// does); the mirror below transcribes the same steps, controls and illustrative costs, and fchem-vv's journey tests
// assemble the plan from the file itself.

pub const REFUSAL_JOURNEY: &str = "J-B-02";

/// The product question's requirement file.
pub const PRODUCT_QUESTION: &str =
    include_str!("../../../../data/journeys/j-b-02-coating-refusal/tasks/TASK-J-B-02-01.req");

/// The §23.3 register list.
pub const REGISTER: &str =
    include_str!("../../../../data/journeys/j-b-02-coating-refusal/expected/protocol_register.tsv");

pub const DARK_CONTROL: &str = "dark-control arm at matched specimen T and RH";
pub const DRY_CONTROL: &str = "dry-control arm";

/// §39.8's plan, in its order (cheapest first, C091), with illustrative relative costs.
pub fn section_39_8_plan() -> fchem_claim::refusal::plan_assembly::PlanDeclaration {
    use fchem_claim::refusal::plan::{
        Contingency, CostBasis, CostEstimate, MeasureAction, ProtocolCitation, ProtocolId,
    };
    let cite = |id: &str| ProtocolCitation {
        id: ProtocolId::parse(id).expect("a protocol id"),
        control: match id {
            "PROT-AGE-05" => Some(DRY_CONTROL.to_owned()),
            "PROT-AGE-06" => Some(DARK_CONTROL.to_owned()),
            _ => None,
        },
    };
    let q = |t: &str| t.parse::<fchem_elements::Rational>().expect("a rational");
    let step = |label: &str, ids: &[&str], e: &str, lo: &str, hi: &str| MeasureAction {
        label: label.to_owned(),
        protocols: ids.iter().map(|i| cite(i)).collect(),
        cost: CostEstimate {
            unit: "relative cost units".to_owned(),
            expected: q(e),
            range: Some((q(lo), q(hi))),
            basis: CostBasis::Illustrative,
        },
    };
    let dry = "dry-and-retest reversibility, with a dry-control arm";
    fchem_claim::refusal::plan_assembly::PlanDeclaration {
        steps: vec![
            step(dry, &["PROT-AGE-05", "PROT-DMA-01"], "1", "1/2", "2"),
            step(
                "humidity-only / migrant-only / light-only factorial",
                &["PROT-AGE-01", "PROT-AGE-03", "PROT-AGE-06"],
                "2",
                "1",
                "4",
            ),
            step(
                "surface state before and after a cleaner-wipe program",
                &["PROT-SURF-01", "PROT-AGE-07"],
                "3",
                "2",
                "5",
            ),
            step(
                "extraction, with GPC/IR of the extract",
                &["PROT-SOL-01"],
                "4",
                "3",
                "6",
            ),
            step("DMA near 1 Hz at 32-37 °C", &["PROT-DMA-01"], "5", "4", "7"),
            step(
                "probe tack with every mandatory axis, before and after each arm",
                &["PROT-TACK-01"],
                "6",
                "5",
                "8",
            ),
        ],
        contingencies: vec![Contingency {
            after: dry.to_owned(),
            if_observed: "drying reverses the tack".to_owned(),
            then: "run the humidity-only arm first".to_owned(),
        }],
    }
}

/// A requirement file with the product question's clauses but `source` and `horizon` (and optional extra clauses).
pub fn requirement_text(source: &str, horizon: &str, extra: &str) -> String {
    let escaped = source.replace('\\', "\\\\").replace('"', "\\\"");
    format!(
        "(task TASK-J-B-02-01\n  (mode bounds-only)\n  (source \"{escaped}\")\n  (horizon {horizon})\n  {extra}\n  \
         (owner-input thresholds unset OPEN-OWN-11)\n  (owner-input duty unset OPEN-OWN-11)\n  \
         (owner-input polyol-class unset OPEN-OWN-10)\n  \
         (requirement (atom no-tack (<= (obs probe_tack_work :after E) W_max)))\n  \
         (counter-requirement soft-feel-window))\n"
    )
}

// ---------------------------------------------------------------------------------------------------------------
// BD-452: shared seeded random-graph generator (used by BD-452.05 and BD-452.08 per §56.0 rule 3) and
// §56.0 journey log line helper for BD-452.10 (J-A-01).

pub const BD452_PROP_CASES: usize = 1_000;

/// Build a guaranteed-PSD correlation matrix from `m` normalized random rows `U` (`R = U U^T`).
pub fn random_psd_corr(rng: &mut Rng, m: usize) -> Vec<Vec<f64>> {
    let mut rows = vec![vec![0.0_f64; m]; m];
    for r in &mut rows {
        let mut norm2 = 0.0;
        for v in r.iter_mut() {
            let x = -1.0 + (rng.below(2001) as f64) * 0.001;
            *v = x;
            norm2 += x * x;
        }
        if norm2 < 1e-12 {
            r[0] = 1.0;
            norm2 = 1.0;
        }
        let inv = 1.0 / norm2.sqrt();
        for v in r.iter_mut() {
            *v *= inv;
        }
    }
    let mut corr = vec![vec![0.0_f64; m]; m];
    for i in 0..m {
        corr[i][i] = 1.0;
        for j in (i + 1)..m {
            let mut dot = 0.0;
            for k in 0..m {
                dot += rows[i][k] * rows[j][k];
            }
            let c = dot.clamp(-1.0, 1.0);
            corr[i][j] = c;
            corr[j][i] = c;
        }
    }
    corr
}

/// Shared seeded random-graph + contributions generator for `BD-452.05` and `BD-452.08` (`INV-CLM-73`).
pub fn random_graph_and_contribs(
    rng: &mut Rng,
    unit: &fchem_claim::budget::BudgetUnit,
) -> (
    fchem_claim::budget::SourceGraph,
    Vec<fchem_claim::budget::SourceContribution>,
) {
    use fchem_claim::budget::{
        SensitivityRef, SourceContribution, SourceGraph, SourceNode, SourceScope, UncertaintyKind,
        UncertaintySourceId,
    };
    let m = 2 + (rng.below(5) as usize); // 2..=6 sources
    let mut g = SourceGraph::new();
    let mut ids = Vec::with_capacity(m);
    let mut contribs = Vec::with_capacity(m);
    for idx in 0..m {
        let id = UncertaintySourceId::new(&format!("s{idx}")).expect("valid source id");
        let u = 0.1 + (rng.below(300) as f64) * 0.02;
        let sens = -3.0 + (rng.below(601) as f64) * 0.01;
        g.add_source(
            SourceNode::stated(
                id.clone(),
                SourceScope::SharedFit,
                UncertaintyKind::StandardUncertainty,
                unit.clone(),
                u,
            )
            .expect("valid stated source node"),
        )
        .expect("unique source node");
        contribs.push(SourceContribution::new(
            id.clone(),
            SensitivityRef::unit_scale(sens, unit.clone()).expect("valid sensitivity"),
            UncertaintyKind::StandardUncertainty,
        ));
        ids.push(id);
    }
    let blk_size = 2 + (rng.below((m - 1) as u64) as usize);
    let blk_ids = ids[..blk_size].to_vec();
    let corr = random_psd_corr(rng, blk_size);
    g.add_correlation_block(blk_ids, corr)
        .expect("PSD correlation block");
    if blk_size <= m - 2 && rng.chance(50) {
        g.add_independent_pair(ids[m - 2].clone(), ids[m - 1].clone())
            .expect("disjoint independent pair");
    }
    (g, contribs)
}

/// One §56.0 journey log line with optional `colour` and arbitrary extra JSON fields (`BD-452.10`).
pub struct BudgetJourneyLine {
    pub bead: &'static str,
    pub journey: &'static str,
    pub stage: &'static str,
    pub inputs: Vec<(String, String)>,
    pub outcome: &'static str,
    pub refusal: Option<&'static str>,
    pub colour: Option<&'static str>,
    pub extra: Vec<(String, String)>,
    pub started: Instant,
}

impl BudgetJourneyLine {
    pub fn render(&self) -> String {
        assert!(
            ["Evaluated", "Refused", "Indeterminate", "Absent", "Failed"].contains(&self.outcome),
            "outcome {:?} is not a StageOutcome",
            self.outcome
        );
        assert_eq!(
            self.outcome == "Refused",
            self.refusal.is_some(),
            "a Refused line names its code, and only a Refused line does"
        );
        if let Some(code) = self.refusal {
            assert!(
                code.starts_with("FCHEM-"),
                "refusal {code} is not canonical"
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
                "fchem-claim-{}-{}",
                std::process::id(),
                self.started.elapsed().as_nanos()
            )
        });
        let mut line = format!(
            "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":{},\"stage\":{},\"crate\":\"fchem-claim\",\"git_rev\":{},\
             \"inputs\":{{{}}},\"outcome\":{},\"refusal\":{},\"colour\":{},\"grants\":[],\"policy\":null,\
             \"budget\":{{\"wall_s\":3600,\"rss_mib\":16384,\"cores\":8}},\"elapsed_ms\":{}",
            json_str(&rfc3339_now()),
            json_str(&run),
            json_str(self.bead),
            json_str(self.journey),
            json_str(self.stage),
            json_str(&git_rev()),
            inputs.join(","),
            json_str(self.outcome),
            self.refusal.map_or("null".to_owned(), json_str),
            self.colour.map_or("null".to_owned(), json_str),
            self.started.elapsed().as_millis(),
        );
        for (name, json) in &self.extra {
            let _ = write!(line, ",{}:{json}", json_str(name));
        }
        line.push('}');
        line
    }
}
