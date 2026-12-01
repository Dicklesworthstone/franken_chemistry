//! Shared test support for fchem-polymer: a seeded RNG, fixture builders and §56.0 JSON-lines logging that asserts
//! docs/delivery/LOG_SCHEMA.md for every line it writes (except `git_rev`, which needs the runner's
//! `FCHEM_GIT_REV`). This emitter restates the schema; it is not `cargo xtask check-log`, which the runner applies to
//! the captured lines.
#![allow(dead_code)]

use fchem_elements::Rational;
use fchem_molgraph::read_smiles;
use fchem_polymer::{
    Architecture, EndGroup, EndGroups, MolarMass, Moments, Mwd, MwdBasis, MwdForm,
    ParametricFamily, PolymerSpec, RepeatUnit, SiteType,
};
use std::fmt::Write as _;
use std::io::Write as _;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// SplitMix64. A failing case prints its seed so it replays (`FCHEM_TEST_SEED`).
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

    pub fn below(&mut self, bound: usize) -> usize {
        (self.next_u64() % bound as u64) as usize
    }

    /// A uniformly random permutation of `0..n` (`perm[old] = new`).
    pub fn permutation(&mut self, n: usize) -> Vec<usize> {
        let mut perm: Vec<usize> = (0..n).collect();
        for index in (1..n).rev() {
            let other = self.below(index + 1);
            perm.swap(index, other);
        }
        perm
    }
}

/// `FCHEM_TEST_SEED` if set (to replay), else the fixed default.
pub fn master_seed(default: u64) -> u64 {
    std::env::var("FCHEM_TEST_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

// ---------------------------------------------------------------------------------------------------------------
// Fixture builders.

pub fn q(text: &str) -> Rational {
    text.parse().expect("test rational")
}

/// A typed graph from PSMILES with `*` sites, typed in `*` text order (the reader numbers vertices in text order).
pub fn typed(
    psmiles: &str,
    types: &[SiteType],
) -> (fchem_molgraph::Molecule, Vec<(usize, SiteType)>) {
    let molecule = read_smiles(psmiles).expect("fixture PSMILES reads");
    let sites = molecule.graph().attachment_sites();
    assert_eq!(sites.len(), types.len(), "fixture {psmiles} site count");
    let typed = sites.into_iter().zip(types.iter().copied()).collect();
    (molecule, typed)
}

pub fn unit(psmiles: &str, types: &[SiteType]) -> RepeatUnit {
    let (molecule, sites) = typed(psmiles, types);
    RepeatUnit::new(molecule, sites).expect("fixture repeat unit")
}

pub fn end(psmiles: &str, site_type: SiteType) -> EndGroup {
    let (molecule, sites) = typed(psmiles, &[site_type]);
    EndGroup::new(molecule, sites).expect("fixture end group")
}

/// A number-basis Schulz–Zimm MWD with exact Mn and Mw.
pub fn mwd(mn: &str, mw: &str) -> Mwd {
    Mwd::new(
        MwdBasis::Number,
        MwdForm::Parametric {
            family: ParametricFamily::SchulzZimm,
            moments: Moments::MnMw {
                mn: MolarMass::exact(q(mn)),
                mw: MolarMass::exact(q(mw)),
            },
        },
    )
    .expect("fixture MWD")
}

/// Poly(ethylene oxide), linear, H-capped, Mn 2000, Mw 2200.
pub fn peo() -> PolymerSpec {
    PolymerSpec::new(
        vec![unit("*CCO*", &[SiteType::Lt, SiteType::Gt])],
        Architecture::Linear,
        EndGroups::Stated(vec![end("*[H]", SiteType::Lt), end("*O", SiteType::Gt)]),
        mwd("2000", "2200"),
    )
    .expect("fixture PEO spec")
}

// ---------------------------------------------------------------------------------------------------------------
// §56.0 logging.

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

pub fn digest(bytes: &[u8]) -> String {
    fs_blake3::hash_bytes(bytes).to_hex()
}

/// A value in a log line's `inputs` object (LOG_SCHEMA field 8).
#[derive(Clone, Debug)]
pub enum Input {
    /// A BLAKE3 digest, 64 lowercase hex digits; rendered `"b3:<hex>"`.
    Digest(String),
    /// A property-test seed; allowed only under the key `seed`.
    Seed(u64),
}

pub fn input_of(text: &str) -> Input {
    Input::Digest(digest(text.as_bytes()))
}

fn is_lower_hex(text: &str, len: usize) -> bool {
    text.len() == len && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The tested revision (the binding convention): `FCHEM_GIT_REV` when it is 40 lowercase hex, else the sentinel
/// `unrecorded`, which `cargo xtask check-log` rejects on purpose. Tests never call git and never panic on it.
pub fn git_rev() -> String {
    std::env::var("FCHEM_GIT_REV")
        .ok()
        .filter(|rev| is_lower_hex(rev, 40))
        .unwrap_or_else(|| "unrecorded".to_owned())
}

/// UTC seconds since the epoch as RFC 3339 (`YYYY-MM-DDTHH:MM:SSZ`), std only.
pub fn rfc3339_utc(secs: u64) -> String {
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
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3_600,
        rem / 60 % 60,
        rem % 60
    )
}

const JOURNEY_OUTCOMES: [&str; 5] = ["Evaluated", "Refused", "Indeterminate", "Absent", "Failed"];
const CHECK_OUTCOMES: [&str; 4] = ["PASS", "PENDING", "FAIL", "Unavailable"];
const REFUSAL_AREAS: [&str; 11] = [
    "CLM", "ID", "DUR", "RUNG", "GYM", "PROT", "IO", "WK", "NUM", "SUB", "DATA",
];
const REQUIRED: [&str; 15] = [
    "ts",
    "run",
    "bead",
    "journey",
    "stage",
    "crate",
    "git_rev",
    "inputs",
    "outcome",
    "refusal",
    "colour",
    "grants",
    "policy",
    "budget",
    "elapsed_ms",
];

/// Every LOG_SCHEMA rule the line breaks, `git_rev` excluded (checked by the runner's `check-log`).
fn violations(
    bead: &str,
    journey: Option<&str>,
    stage: &str,
    inputs: &[(String, Input)],
    extra: &[(String, String)],
    outcome: &str,
    refusal: Option<&str>,
) -> Vec<String> {
    let mut out = Vec::new();
    let bead_ok = bead.strip_prefix("BD-").is_some_and(|rest| {
        let (first, second) = rest.split_once('.').unwrap_or((rest, "0"));
        !first.is_empty()
            && first.bytes().all(|b| b.is_ascii_digit())
            && !second.is_empty()
            && second.bytes().all(|b| b.is_ascii_digit())
    });
    if !bead_ok {
        out.push(format!("bead {bead:?}"));
    }
    if stage.is_empty() || journey.is_some_and(str::is_empty) {
        out.push("empty stage or journey".to_owned());
    }
    if inputs.is_empty() {
        out.push("inputs is empty".to_owned());
    }
    for (name, value) in inputs {
        match value {
            Input::Digest(hex) if !is_lower_hex(hex, 64) => {
                out.push(format!("input {name} is not 64 hex"))
            }
            Input::Seed(_) if name != "seed" => out.push(format!("input {name} holds a seed")),
            _ => {}
        }
    }
    let vocabulary: &[&str] = if journey.is_some() {
        &JOURNEY_OUTCOMES
    } else {
        &CHECK_OUTCOMES
    };
    if !vocabulary.contains(&outcome) {
        out.push(format!("outcome {outcome:?} outside {vocabulary:?}"));
    }
    if let Some(code) = refusal {
        let ok = code
            .strip_prefix("FCHEM-")
            .and_then(|rest| rest.split_once('-'))
            .is_some_and(|(area, tail)| REFUSAL_AREAS.contains(&area) && !tail.is_empty());
        if !ok {
            out.push(format!("refusal {code:?}"));
        }
    }
    if outcome == "Refused" && refusal.is_none() {
        out.push("Refused without a code".to_owned());
    }
    if matches!(outcome, "Evaluated" | "Absent") && refusal.is_some() {
        out.push(format!("{outcome} with a refusal code"));
    }
    for (name, _) in extra {
        if REQUIRED.contains(&name.as_str()) {
            out.push(format!("extra field {name} shadows a required field"));
        }
    }
    out
}

/// Collects §56.0 lines for one test and writes them at the end.
pub struct Log {
    file: String,
    bead: &'static str,
    journey: Option<&'static str>,
    lines: Vec<String>,
}

impl Log {
    pub fn new(file: &str, bead: &'static str) -> Self {
        Self {
            file: file.to_owned(),
            bead,
            journey: None,
            lines: Vec::new(),
        }
    }

    pub fn journey(mut self, journey: &'static str) -> Self {
        self.journey = Some(journey);
        self
    }

    /// Record one line; a line that breaks LOG_SCHEMA fails the test.
    pub fn record(
        &mut self,
        stage: &str,
        inputs: Vec<(String, Input)>,
        extra: Vec<(String, String)>,
        outcome: &str,
        refusal: Option<&str>,
        started: Instant,
    ) {
        let problems = violations(
            self.bead,
            self.journey,
            stage,
            &inputs,
            &extra,
            outcome,
            refusal,
        );
        assert!(
            problems.is_empty(),
            "§56.0 line for {stage} breaks LOG_SCHEMA: {problems:?}"
        );
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let run = std::env::var("FCHEM_RUN_ID").unwrap_or_else(|_| "local".to_owned());
        let inputs: Vec<String> = inputs
            .iter()
            .map(|(name, value)| match value {
                Input::Digest(hex) => {
                    format!("{}:{}", json_str(name), json_str(&format!("b3:{hex}")))
                }
                Input::Seed(seed) => format!("{}:{seed}", json_str(name)),
            })
            .collect();
        let extra: String = extra
            .iter()
            .map(|(name, value)| format!(",{}:{value}", json_str(name)))
            .collect();
        self.lines.push(format!(
            "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":{},\"stage\":{},\"crate\":\"fchem-polymer\",\"git_rev\":{},\"inputs\":{{{}}},\"outcome\":{},\"refusal\":{},\"colour\":null,\"grants\":[],\"policy\":null,\"budget\":{{\"wall_s\":3600,\"rss_mib\":16384,\"cores\":8}},\"elapsed_ms\":{}{extra}}}",
            json_str(&rfc3339_utc(ts)),
            json_str(&run),
            json_str(self.bead),
            self.journey.map_or("null".to_owned(), json_str),
            json_str(stage),
            json_str(&git_rev()),
            inputs.join(","),
            json_str(outcome),
            refusal.map_or("null".to_owned(), json_str),
            started.elapsed().as_millis(),
        ));
    }

    /// A non-journey case over one text input: PASS when the expectation held, else FAIL. `detail` is an extra
    /// field (expected and observed).
    pub fn case(
        &mut self,
        stage: &str,
        text: &str,
        pass: bool,
        refusal: Option<&str>,
        detail: &str,
        started: Instant,
    ) {
        self.record(
            stage,
            vec![("case".to_owned(), input_of(text))],
            vec![("detail".to_owned(), json_str(detail))],
            if pass { "PASS" } else { "FAIL" },
            refusal,
            started,
        );
    }

    /// A seeded property run (PASS or FAIL) with its case count.
    pub fn property(&mut self, stage: &str, seed: u64, cases: usize, pass: bool, started: Instant) {
        self.record(
            stage,
            vec![
                ("seed".to_owned(), Input::Seed(seed)),
                (
                    "record".to_owned(),
                    input_of(&format!("seed={seed};cases={cases}")),
                ),
            ],
            vec![("cases".to_owned(), cases.to_string())],
            if pass { "PASS" } else { "FAIL" },
            None,
            started,
        );
    }

    /// Print every line and write them to `<CARGO_TARGET_TMPDIR>/<file>`; returns the log's BLAKE3 hex digest.
    pub fn emit(self) -> String {
        let mut text = String::new();
        for line in &self.lines {
            println!("{line}");
            text.push_str(line);
            text.push('\n');
        }
        let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(&self.file);
        let mut handle = std::fs::File::create(&path).expect("create log file");
        handle.write_all(text.as_bytes()).expect("write log file");
        let digest = digest(text.as_bytes());
        println!("log {} blake3 {digest}", path.display());
        digest
    }
}
