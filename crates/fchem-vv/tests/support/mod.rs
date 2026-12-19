//! Shared test support: a seeded generator (SplitMix64, std only), the §56.0 log collector, and the PD-57 helpers that
//! plant `#[ignore]` on or delete a test function in a source text.
#![allow(dead_code)]

use std::path::Path;
use std::time::Instant;

use fchem_vv::harness::log::{LogLine, emit};

/// Property case count (§56.0 rule 3; the beads' `[U: default at least 256 cases]`).
pub const CASES: u64 = 256;

/// The default base seed; `FCHEM_SEED` overrides it.
pub const DEFAULT_SEED: u64 = 0x5eed_f00d_0058_0001;

/// The base seed: `FCHEM_SEED` (decimal) when set and valid, else [`DEFAULT_SEED`].
#[must_use]
pub fn base_seed() -> u64 {
    std::env::var("FCHEM_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_SEED)
}

/// The seed of case `i`: reproducing a failure needs only this number (`Rng::new(seed)`).
#[must_use]
pub fn case_seed(base: u64, i: u64) -> u64 {
    base ^ i.wrapping_mul(0x9e37_79b9_7f4a_7c15)
}

/// SplitMix64.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    /// A generator from `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    /// Next 64 bits.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform in `0..n` (`n > 0`).
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }

    /// Uniform in `lo..=hi` (inclusive integers).
    pub fn inclusive(&mut self, lo: u64, hi: u64) -> u64 {
        lo + self.below(hi - lo + 1)
    }

    /// Uniform in `[lo, hi)`.
    pub fn unit_range(&mut self, lo: f64, hi: f64) -> f64 {
        let u = (self.next_u64() >> 11) as f64 / (1_u64 << 53) as f64;
        lo + (hi - lo) * u
    }

    /// Fisher–Yates shuffle.
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i as u64 + 1) as usize;
            v.swap(i, j);
        }
    }
}

/// `seed:<n>` for a log `inputs` entry.
#[must_use]
pub fn seed_input(seed: u64) -> String {
    format!("seed:{seed}")
}

/// Collects rendered §56.0 lines and writes them under `CARGO_TARGET_TMPDIR` when finished.
pub struct Log {
    file: &'static str,
    lines: Vec<String>,
    pub started: Instant,
}

impl Log {
    /// A collector for `<CARGO_TARGET_TMPDIR>/<file>`.
    #[must_use]
    pub fn new(file: &'static str) -> Log {
        Log {
            file,
            lines: Vec::new(),
            started: Instant::now(),
        }
    }

    /// Render and keep `line`; a line the schema refuses is a test failure.
    pub fn push(&mut self, line: LogLine) {
        match line.render() {
            Ok(text) => self.lines.push(text),
            Err(e) => panic!("log line refused at stage {}: {e}", line.stage),
        }
    }

    /// Lines kept so far.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// True when nothing was kept.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// Print the lines and the digest, and write the file.
    pub fn finish(self) {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
        if let Err(e) = emit(Some(dir), self.file, &self.lines) {
            panic!("writing {}: {e}", self.file);
        }
    }
}

/// Insert `#[ignore]` directly above `fn <name>` (PD-57's first form). Panics when the function is absent.
#[must_use]
pub fn plant_ignore(src: &str, name: &str) -> String {
    let needle = format!("fn {name}(");
    let at = src
        .find(&needle)
        .unwrap_or_else(|| panic!("no fn {name} in the source to ignore"));
    let line_start = src[..at].rfind('\n').map_or(0, |p| p + 1);
    let mut out = String::with_capacity(src.len() + 10);
    out.push_str(&src[..line_start]);
    out.push_str("#[ignore]\n");
    out.push_str(&src[line_start..]);
    out
}

/// Rename `fn <name>` so that no function of that name remains (a deleted planted test). Panics when absent.
#[must_use]
pub fn plant_deletion(src: &str, name: &str) -> String {
    let needle = format!("fn {name}(");
    assert!(
        src.contains(&needle),
        "no fn {name} in the source to delete"
    );
    src.replace(&needle, &format!("fn deleted_{name}("))
}

/// A checked-in journey directory, `data/journeys/<dir>` (BD-065–BD-067 journey tests).
#[must_use]
pub fn journey_dir(dir: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/journeys")
        .join(dir)
}

/// Every file of a checked-in journey directory, by journey path.
#[must_use]
pub fn journey_files(dir: &str) -> std::collections::BTreeMap<String, Vec<u8>> {
    fchem_vv::journey::bundle::Bundle::from_dir(&journey_dir(dir))
        .unwrap_or_else(|e| panic!("journey dir {dir}: {e:?}"))
        .files()
        .clone()
}

/// Take the checked-in `transcript.jsonl` out of a journey's files, leaving it empty, and return its text.
///
/// The `spec_hash` covers the whole journey directory (§37.2), `transcript.jsonl` included, and the transcript records
/// that hash: no transcript can record the hash of the directory that holds it. A transcript is therefore generated
/// from the directory with `transcript.jsonl` empty and records that directory's hash; a fresh run over these files
/// (the transcript emptied again) reproduces it exactly, `spec_hash` included. Stages never read the transcript.
#[must_use]
pub fn take_transcript(files: &mut std::collections::BTreeMap<String, Vec<u8>>) -> String {
    let bytes = files
        .insert("transcript.jsonl".to_owned(), Vec::new())
        .expect("the journey has a transcript.jsonl");
    String::from_utf8(bytes).expect("transcript.jsonl is UTF-8")
}

/// The `fchem-claims.json` row keys (`subject_family/numerical_image/qoi`) of the workspace registry.
#[must_use]
pub fn claims_rows() -> std::collections::BTreeSet<String> {
    use fchem_vv::journey::receipt::Json;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fchem-claims.json");
    let text = std::fs::read_to_string(&path).expect("fchem-claims.json");
    let Ok(Json::Obj(root)) = Json::parse(&text) else {
        panic!("fchem-claims.json does not parse as an object");
    };
    let Some(Json::Arr(rows)) = root.get("rows") else {
        panic!("fchem-claims.json has no rows array");
    };
    rows.iter()
        .map(|row| {
            let Json::Obj(r) = row else {
                panic!("a row is not an object")
            };
            let field = |k: &str| match r.get(k) {
                Some(Json::Str(s)) => s.clone(),
                _ => panic!("row lacks {k}"),
            };
            format!(
                "{}/{}/{}",
                field("subject_family"),
                field("numerical_image"),
                field("qoi")
            )
        })
        .collect()
}

/// Run `files` as one profile of a journey at M0 on this host with the journeys target's adapter library, citing the
/// workspace's claims rows. `corpus` is the sealed partition the run resolves corpus cards under.
#[must_use]
pub fn run_profile(
    files: std::collections::BTreeMap<String, Vec<u8>>,
    profile: &str,
    corpus: Option<std::path::PathBuf>,
    bead: Option<&str>,
) -> fchem_vv::journey::entry::Executed {
    run_profile_with(
        files,
        Some(profile),
        corpus,
        bead,
        &fchem_vv::journey::stages::library(),
    )
}

/// [`run_profile`] with an explicit adapter library (a planted arm replaces one adapter).
#[must_use]
pub fn run_profile_with(
    files: std::collections::BTreeMap<String, Vec<u8>>,
    profile: Option<&str>,
    corpus: Option<std::path::PathBuf>,
    bead: Option<&str>,
    library: &fchem_vv::journey::runner::Library,
) -> fchem_vv::journey::entry::Executed {
    run_profile_under(
        files,
        profile,
        corpus,
        bead,
        library,
        Vec::new(),
        fchem_vv::journey::invalidation::EventRegister::new(),
    )
}

/// [`run_profile_with`] under registered invalidation events and the invalidations they derive (BD-068.07/.08/.09).
#[must_use]
pub fn run_profile_under(
    files: std::collections::BTreeMap<String, Vec<u8>>,
    profile: Option<&str>,
    corpus: Option<std::path::PathBuf>,
    bead: Option<&str>,
    library: &fchem_vv::journey::runner::Library,
    invalidations: Vec<fchem_vv::journey::Invalidation>,
    events: fchem_vv::journey::invalidation::EventRegister,
) -> fchem_vv::journey::entry::Executed {
    let mut request = request(files, profile, corpus, bead);
    request.config.invalidations = invalidations;
    request.config.events = events;
    fchem_vv::journey::entry::execute(&request, library)
        .unwrap_or_else(|e| panic!("profile {profile:?}: {e}"))
}

/// [`run_profile`] judging a corpus card outside the seal against `rights` (BD-027.31).
#[must_use]
pub fn run_profile_rights(
    files: std::collections::BTreeMap<String, Vec<u8>>,
    profile: &str,
    corpus: Option<std::path::PathBuf>,
    rights: Option<fchem_vv::journey::runner::RightsLedger>,
    bead: Option<&str>,
) -> fchem_vv::journey::entry::Executed {
    let mut request = request(files, Some(profile), corpus, bead);
    request.config.rights = rights;
    fchem_vv::journey::entry::execute(&request, &fchem_vv::journey::stages::library())
        .unwrap_or_else(|e| panic!("profile {profile}: {e}"))
}

/// A request as the runs above make it: M0 on this host, the workspace's claims rows, no event and no rights ledger.
fn request(
    files: std::collections::BTreeMap<String, Vec<u8>>,
    profile: Option<&str>,
    corpus: Option<std::path::PathBuf>,
    bead: Option<&str>,
) -> fchem_vv::journey::entry::Request {
    use fchem_vv::journey::entry::{self, Request};
    use fchem_vv::journey::runner::RunConfig;
    Request {
        bundle: fchem_vv::journey::bundle::Bundle::from_files(files).expect("bundle"),
        id: None,
        config: RunConfig {
            phase: fchem_vv::journey::Phase::M0,
            host: entry::local_host(),
            max_attempts: 1,
            claims_rows: claims_rows(),
            invalidations: Vec::new(),
            events: fchem_vv::journey::invalidation::EventRegister::new(),
            git_rev: fchem_vv::harness::log::git_rev(),
            toolchain: "unrecorded".into(),
            crates_linked: [
                "fchem-admit",
                "fchem-claim",
                "fchem-formulation",
                "fchem-packs",
                "fchem-runtime",
                "fchem-specimen",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            profile: profile.map(str::to_owned),
            corpus,
            rights: None,
        },
        bead: bead.map(str::to_owned),
    }
}

/// The FW-60 null runs' master seed: `FCHEM_TEST_SEED` (decimal) when set and valid, else `default` (the sibling
/// crates' test-support convention).
#[must_use]
pub fn master_seed(default: u64) -> u64 {
    std::env::var("FCHEM_TEST_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}
