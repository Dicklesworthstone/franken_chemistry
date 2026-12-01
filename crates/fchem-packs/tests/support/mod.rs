//! Shared test support for `fchem-packs`: a seeded generator, pack fixtures, scratch directories, and §56.0
//! JSON-lines log lines checked against docs/delivery/LOG_SCHEMA.md before they print, so a non-conformant line fails
//! its test. Pattern copied from `crates/fchem-admit/tests/support/mod.rs`.
#![allow(dead_code)]

use fchem_claim::IngestCapability;
use fchem_claim::origin::{ClaimOrigin, ModelSource};
use fchem_claim::refs::{CalibrationSplitRef, ObservationRef, RunReceiptRef, RungId};
use fchem_packs::Refusal;
use fchem_packs::emit::material_tsv::{self, MaterialPack, TsvFiles};
use fchem_packs::emit::{EmitRequest, EmittedPack};
use fchem_packs::licence::LicenseTier;
use fchem_packs::pack::{PackId, PackKind, PackRole, RightsExt};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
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

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.index(i + 1);
            items.swap(i, j);
        }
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

/// `b3:<hex64>` of a raw digest.
pub fn b3_of(digest: &[u8; 32]) -> String {
    format!("b3:{}", fs_blake3::ContentHash(*digest).to_hex())
}

fn is_lower_hex(text: &str, len: usize) -> bool {
    text.len() == len
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `FCHEM_GIT_REV` when it is 40 lowercase hex digits, else `"unrecorded"` (which `cargo xtask check-log` rejects on
/// purpose). Never calls git.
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

/// RULE 1.1 caps `(wall_s, rss_mib, cores)`.
pub const RULE_1_1: (u32, u32, u32) = (3600, 16384, 8);

/// One §56.0 line.
pub struct Line {
    pub bead: &'static str,
    pub journey: Option<&'static str>,
    pub stage: String,
    pub inputs: Vec<(String, String)>,
    pub outcome: &'static str,
    pub refusal: Option<String>,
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
            extra: Vec::new(),
            started,
        }
    }

    /// A journey stage line.
    pub fn journey(
        bead: &'static str,
        journey: &'static str,
        stage: &str,
        outcome: &'static str,
        started: Instant,
    ) -> Self {
        Self {
            journey: Some(journey),
            outcome,
            ..Self::check(bead, stage, started)
        }
    }

    pub fn input(mut self, name: &str, value: String) -> Self {
        self.inputs.push((name.to_owned(), value));
        self
    }

    pub fn seed(self, seed: u64) -> Self {
        self.input("seed", format!("seed:{seed}"))
    }

    /// Record the refusal a planted arm raised: its canonical code when the catalogue has one; the uncatalogued rule
    /// otherwise goes in an extra field (refusal stays null: the §29.6 catalogue has no code for it).
    pub fn refused(mut self, refusal: &Refusal) -> Self {
        match refusal.code() {
            Some(code) => self.refusal = Some(code.to_owned()),
            None => self.extra.push((
                "uncatalogued_rule".to_owned(),
                json_str(refusal.rule.name()),
            )),
        }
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
                ["FCHEM-DATA-", "FCHEM-NUM-"]
                    .iter()
                    .any(|p| code.starts_with(p)),
                "refusal {code} is not a canonical code"
            ),
            _ => {}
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
                "fchem-packs-{}-{}",
                std::process::id(),
                self.started.elapsed().as_nanos()
            )
        });
        let mut line = format!(
            "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":{},\"stage\":{},\"crate\":\"fchem-packs\",\"git_rev\":{},\
             \"inputs\":{{{}}},\"outcome\":{},\"refusal\":{},\"colour\":null,\"grants\":[],\"policy\":null,\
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
            RULE_1_1.0,
            RULE_1_1.1,
            RULE_1_1.2,
            self.started.elapsed().as_millis(),
        );
        for (name, json) in &self.extra {
            let _ = write!(line, ",{}:{json}", json_str(name));
        }
        line.push('}');
        line
    }
}

/// Print each line (extract with `grep '^{"ts":'`) and write them to `<CARGO_TARGET_TMPDIR>/<file>`; returns the
/// log's BLAKE3 hex digest, also printed.
pub fn emit(file: &str, lines: &[String]) -> String {
    let mut text = String::new();
    for line in lines {
        println!("{line}");
        text.push_str(line);
        text.push('\n');
    }
    if let Some(dir) = option_env!("CARGO_TARGET_TMPDIR") {
        std::fs::write(Path::new(dir).join(file), text.as_bytes()).expect("write log file");
    }
    let digest = fs_blake3::hash_bytes(text.as_bytes()).to_hex();
    println!("log {file} lines {} blake3 {digest}", lines.len());
    digest
}

// ---------------------------------------------------------------------------------------------------------------
// Scratch directories and the workspace.

static SCRATCH: AtomicU64 = AtomicU64::new(0);

/// A fresh, empty directory under `CARGO_TARGET_TMPDIR` (never removed: the suite deletes nothing).
pub fn scratch(name: &str) -> PathBuf {
    let base =
        PathBuf::from(option_env!("CARGO_TARGET_TMPDIR").unwrap_or(env!("CARGO_MANIFEST_DIR")));
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let n = SCRATCH.fetch_add(1, Ordering::Relaxed);
    let dir = base.join(format!(
        "fchem-packs-{name}-{}-{nanos}-{n}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create scratch directory");
    dir
}

/// The workspace root (two levels above this crate).
pub fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every file under `dir`, by path relative to it, with its bytes.
pub fn tree(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .expect("list")
            .map(|e| e.expect("entry").path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                let rel = path
                    .strip_prefix(base)
                    .expect("under base")
                    .to_string_lossy()
                    .into_owned();
                out.insert(rel, std::fs::read(&path).expect("read"));
            }
        }
    }
    let mut out = BTreeMap::new();
    if dir.exists() {
        walk(dir, dir, &mut out);
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Origins.

/// A `Measured` origin through the fixture door (`admission-fixtures`; BD-151 owns the production issuer).
pub fn measured(b: u8) -> ClaimOrigin {
    IngestCapability::issue_for_admission_fixtures()
        .measured(ObservationRef::from_full_bytes([b; 32]))
}

pub fn computed(b: u8) -> ClaimOrigin {
    ClaimOrigin::Computed {
        by: ModelSource::Rung(RungId::from_full_bytes([b; 32])),
        run: RunReceiptRef::from_full_bytes([b.wrapping_add(1); 32]),
    }
}

pub fn calibrated(b: u8) -> ClaimOrigin {
    ClaimOrigin::Calibrated {
        by: ModelSource::Rung(RungId::from_full_bytes([b; 32])),
        run: RunReceiptRef::from_full_bytes([b.wrapping_add(1); 32]),
        calibration_set: CalibrationSplitRef::from_full_bytes([b.wrapping_add(2); 32]),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Pack fixtures.

/// One scalar claim of a fixture source.
#[derive(Clone, Debug)]
pub struct Scalar {
    pub property: String,
    pub number: String,
    pub unit: String,
    /// The five uncertainty fields after the claim id, tab-separated.
    pub uncertainty: String,
    pub validity: Vec<(String, String, String, String)>,
    pub observation: usize,
}

impl Scalar {
    pub fn new(property: &str, number: &str, unit: &str) -> Self {
        Self {
            property: property.to_owned(),
            number: number.to_owned(),
            unit: unit.to_owned(),
            uncertainty: "unstated\t-\t-\t-\t-".to_owned(),
            validity: Vec::new(),
            observation: 0,
        }
    }

    pub fn stated(mut self, half_width: &str, unit: &str) -> Self {
        self.uncertainty = format!("absolute\t{half_width}\t{unit}\t0.95\t1");
        self
    }

    pub fn within(mut self, axis: &str, lo: &str, hi: &str, unit: &str) -> Self {
        self.validity.push((
            axis.to_owned(),
            lo.to_owned(),
            hi.to_owned(),
            unit.to_owned(),
        ));
        self
    }
}

/// A `material-tsv-v1` manifest and source for the given scalars (observations `o0..` as many as referenced).
pub fn tsv(pack_id: &str, citation: &str, licence: &str, scalars: &[Scalar]) -> TsvFiles {
    let manifest = format!(
        "frankensim.matdb-manifest.v1\npack_id\t{pack_id}\nredistribution\tpermitted\tretain the citation\n\
         citation\t{citation}\nlicense\t{licence}\nsource\tprimary\tproperties.tsv\tmaterial-tsv-v1\n"
    );
    let observations = scalars
        .iter()
        .map(|s| s.observation)
        .max()
        .map_or(0, |m| m + 1);
    let mut source = String::from("frankensim.matdb-source.v1\n");
    for o in 0..observations {
        let _ = writeln!(source, "observation\to{o}\tspecimen {o}\tmethod {o}\tnone");
    }
    for (i, s) in scalars.iter().enumerate() {
        let _ = writeln!(
            source,
            "scalar\tc{i}\to{}\t{}\t{}\t{}\tconstant",
            s.observation, s.property, s.number, s.unit
        );
        let _ = writeln!(source, "uncertainty\tc{i}\t{}", s.uncertainty);
        for (axis, lo, hi, unit) in &s.validity {
            let _ = writeln!(source, "validity\tc{i}\t{axis}\t{lo}\t{hi}\t{unit}");
        }
    }
    let mut files = BTreeMap::new();
    files.insert("manifest.tsv".to_owned(), manifest.into_bytes());
    files.insert("properties.tsv".to_owned(), source.into_bytes());
    TsvFiles { files }
}

pub fn material(pack_id: &str, citation: &str, licence: &str, scalars: &[Scalar]) -> MaterialPack {
    material_tsv::read(&tsv(pack_id, citation, licence, scalars)).expect("fixture pack reads")
}

const PROPERTIES: [(&str, &str); 7] = [
    ("density", "kg/m3"),
    ("glass_transition_temperature", "K"),
    ("young_modulus", "GPa"),
    ("linear_thermal_expansion_coefficient", "K^-1"),
    ("thermal_conductivity", "W/m/K"),
    ("specific_heat_capacity", "J/kg/K"),
    ("poisson_ratio", "1"),
];

/// A seeded decimal token: mantissa with up to 5 digits and a decimal exponent in [-4, 4].
pub fn decimal(rng: &mut Rng) -> String {
    let mantissa = 1 + rng.below(99_999);
    let exp = rng.below(9) as i64 - 4;
    if rng.chance(50) {
        format!("{mantissa}e{exp}")
    } else {
        format!("{}.{:03}", mantissa / 1000, mantissa % 1000)
    }
}

/// A seeded fixture pack: 1–6 claims with distinct properties, 1–3 observations, mixed uncertainty and validity.
pub fn random_scalars(rng: &mut Rng) -> Vec<Scalar> {
    let mut props: Vec<usize> = (0..PROPERTIES.len()).collect();
    rng.shuffle(&mut props);
    let n = 1 + rng.index(6);
    let observations = 1 + rng.index(3);
    props[..n]
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let (name, unit) = PROPERTIES[p];
            let mut s = Scalar::new(name, &decimal(rng), unit);
            s.observation = i % observations;
            if rng.chance(50) {
                s = s.stated(&decimal(rng), unit);
            }
            if rng.chance(60) {
                let lo = rng.below(300);
                s = s.within(
                    "temperature",
                    &lo.to_string(),
                    &(lo + 1 + rng.below(200)).to_string(),
                    "K",
                );
            }
            s
        })
        .collect()
}

/// An emit request with defaults: material-tsv-v1, observation role, T-OPEN rights, consumer named.
pub fn request(
    id: &str,
    material: MaterialPack,
    origin: ClaimOrigin,
    tier: LicenseTier,
) -> EmitRequest {
    EmitRequest {
        pack_id: PackId::parse(id).expect("fixture pack id"),
        kind: PackKind::MaterialTsvV1,
        role: PackRole::Observation,
        origin,
        consumer: "fs-matdb material card (J-A-01 stage 2)".to_owned(),
        supersedes: None,
        rights: RightsExt {
            tier,
            licence: material.header.licence.clone(),
            licence_map: None,
            resolution: "fixture".to_owned(),
        },
        material,
        extensions: Vec::new(),
        card_state: None,
    }
}

/// Emit a one-claim measured T-OPEN pack named `id`.
pub fn simple_pack(id: &str, value: &str, tier: LicenseTier) -> EmittedPack {
    let m = material(
        id,
        &format!("fixture citation for {id}"),
        "CC-BY-4.0",
        &[Scalar::new("density", value, "kg/m3")],
    );
    fchem_packs::emit::emit(&request(id, m, measured(1), tier)).expect("fixture pack emits")
}
