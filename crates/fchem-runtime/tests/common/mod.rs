//! Shared test support: §56.0 JSON log lines, a seeded generator, and the local stand-ins for checks whose
//! `xtask` owners (BD-019, BD-022) do not exist yet. The stand-ins are honest controls for this crate only; they
//! are not `xtask check-substrate`, `check-runtime-identity` or `check-contracts` and are never cited as them.
#![allow(dead_code)]

pub mod intervals;
pub mod journey;
pub mod null;

use std::fmt::{Display, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use fchem_runtime::profile::{RuntimeProfile, Topology};

/// The crate directory.
pub fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The workspace root.
pub fn workspace_root() -> PathBuf {
    crate_dir().join("../..")
}

/// Reads a file the case depends on.
pub fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// A declared multi-thread profile for tests that need tasks to run beside a blocked kernel.
pub fn two_worker_profile(version: u32) -> RuntimeProfile {
    let mut profile = RuntimeProfile::m0("fchem-runtime-tests", version);
    profile.topology = Topology::MultiThread { workers: 2 };
    profile
}

// ---------------------------------------------------------------------------------------------------------------
// §56.0 log lines.

fn json_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn json_opt(out: &mut String, s: Option<&str>) {
    match s {
        Some(s) => json_str(out, s),
        None => out.push_str("null"),
    }
}

/// RFC 3339 UTC timestamp with milliseconds.
fn rfc3339_now() -> String {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO);
    let secs = since.as_secs();
    let (days, rem) = (secs / 86_400, secs % 86_400);
    // Civil-from-days (H. Hinnant), valid for the proleptic Gregorian calendar.
    let z = i64::try_from(days).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        rem / 3600,
        (rem / 60) % 60,
        rem % 60,
        since.subsec_millis()
    )
}

fn run_id() -> &'static str {
    static RUN: OnceLock<String> = OnceLock::new();
    RUN.get_or_init(|| {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        format!("fchem-runtime-test-{}-{nanos}", std::process::id())
    })
}

/// The git revision under test, by the workspace convention: `FCHEM_GIT_REV` when it is 40 lowercase hex, else
/// `unrecorded`. A test never calls git (the runner exports `FCHEM_GIT_REV=$(git rev-parse HEAD)` and lists it in
/// `RCH_ENV_ALLOWLIST`).
pub fn git_rev() -> &'static str {
    static REV: OnceLock<String> = OnceLock::new();
    REV.get_or_init(|| match std::env::var("FCHEM_GIT_REV") {
        Ok(rev)
            if rev.len() == 40
                && rev
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) =>
        {
            rev
        }
        _ => "unrecorded".to_string(),
    })
}

/// Peak resident memory in MiB from `/proc/self/status` (Linux); `None` elsewhere.
fn rss_mib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib / 1024)
}

static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Every line this test binary has emitted so far.
pub fn emitted() -> Vec<String> {
    LINES.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// One test case's §56.0 line, following `docs/delivery/LOG_SCHEMA.md` (BD-018.06): `inputs` are `b3:` digests
/// plus `seed`, non-journey lines say `PASS`/`FAIL`, journey lines a §37.2 `StageOutcome`. `rss_mib` is the
/// peak RSS from `/proc` and is `null` (schema-invalid) on hosts without it; tests run on Linux rch workers.
#[derive(Debug, Clone)]
pub struct Case {
    bead: &'static str,
    journey: Option<String>,
    stage: String,
    inputs: Vec<(String, String)>,
    policy: Option<String>,
    wall_s: f64,
    cores: u16,
    extra: Vec<(String, String)>,
    started: Instant,
}

impl Case {
    /// A case for `bead` at `stage`, budget RULE 1.1 until set. The first input is `source`, the BLAKE3 of the
    /// calling test file: the design digest that covers the literal constants a case uses as inputs.
    #[track_caller]
    pub fn new(bead: &'static str, stage: impl Into<String>) -> Self {
        let file = Path::new(std::panic::Location::caller().file());
        let path = if file.is_absolute() {
            file.to_path_buf()
        } else {
            workspace_root().join(file)
        };
        let bytes = std::fs::read(&path)
            .unwrap_or_else(|e| panic!("cannot read test source {}: {e}", path.display()));
        Self {
            bead,
            journey: None,
            stage: stage.into(),
            inputs: vec![(
                "source".to_string(),
                format!("b3:{}", fs_blake3::hash_bytes(&bytes).to_hex()),
            )],
            policy: None,
            wall_s: 3600.0,
            cores: 8,
            extra: Vec::new(),
            started: Instant::now(),
        }
    }

    /// Sets the journey.
    pub fn journey(mut self, journey: impl Into<String>) -> Self {
        self.journey = Some(journey.into());
        self
    }

    /// Records the BLAKE3 of bytes the case reads.
    pub fn input_bytes(mut self, name: &str, bytes: &[u8]) -> Self {
        self.inputs.push((
            name.to_string(),
            format!("b3:{}", fs_blake3::hash_bytes(bytes).to_hex()),
        ));
        self
    }

    /// Records the BLAKE3 of a file the case reads.
    pub fn input_file(self, name: &str, path: &Path) -> Self {
        let bytes =
            std::fs::read(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        self.input_bytes(name, &bytes)
    }

    /// Records the case's seed (the property's master seed, or a lab seed) as `seed:<u64>`.
    pub fn seed(mut self, seed: u64) -> Self {
        self.inputs
            .push(("seed".to_string(), format!("seed:{seed}")));
        self
    }

    /// Sets the granted wall and cores logged under `budget`.
    pub fn grant(mut self, wall: Duration, cores: u16) -> Self {
        self.wall_s = wall.as_secs_f64();
        self.cores = cores;
        self
    }

    /// Adds a domain payload field (LOG_SCHEMA allows extra fields beside the 15): `json` must be a JSON value.
    /// Setting a field again replaces it.
    pub fn field(&mut self, name: &str, json: impl Into<String>) -> &mut Self {
        self.extra.retain(|(k, _)| k != name);
        self.extra.push((name.to_string(), json.into()));
        self
    }

    /// The stage.
    pub fn stage(&self) -> &str {
        &self.stage
    }

    /// Renders and records the line.
    pub fn emit(&self, outcome: &str, refusal: Option<&str>) -> String {
        let mut s = String::from("{");
        s.push_str("\"ts\":");
        json_str(&mut s, &rfc3339_now());
        s.push_str(",\"run\":");
        json_str(&mut s, run_id());
        s.push_str(",\"bead\":");
        json_str(&mut s, self.bead);
        s.push_str(",\"journey\":");
        json_opt(&mut s, self.journey.as_deref());
        s.push_str(",\"stage\":");
        json_str(&mut s, &self.stage);
        s.push_str(",\"crate\":\"fchem-runtime\",\"git_rev\":");
        json_str(&mut s, git_rev());
        s.push_str(",\"inputs\":{");
        for (i, (k, v)) in self.inputs.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            json_str(&mut s, k);
            s.push(':');
            json_str(&mut s, v);
        }
        s.push_str("},\"outcome\":");
        json_str(&mut s, outcome);
        s.push_str(",\"refusal\":");
        json_opt(&mut s, refusal);
        s.push_str(",\"colour\":null,\"grants\":[],\"policy\":");
        json_opt(&mut s, self.policy.as_deref());
        let _ = write!(s, ",\"budget\":{{\"wall_s\":{},\"rss_mib\":", self.wall_s);
        match rss_mib() {
            Some(m) => {
                let _ = write!(s, "{m}");
            }
            None => s.push_str("null"),
        }
        let _ = write!(
            s,
            ",\"cores\":{}}},\"elapsed_ms\":{}",
            self.cores,
            self.started.elapsed().as_millis()
        );
        for (k, v) in &self.extra {
            s.push(',');
            json_str(&mut s, k);
            s.push(':');
            s.push_str(v);
        }
        s.push('}');
        println!("{s}");
        LINES
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(s.clone());
        s
    }

    /// The failing outcome word: `Failed` on a journey line, `FAIL` otherwise.
    pub fn failed_outcome(&self) -> &'static str {
        if self.journey.is_some() {
            "Failed"
        } else {
            "FAIL"
        }
    }

    /// On `ok == false`: emits a failing line, prints stage, expected, observed, refusal and inputs, and panics.
    #[track_caller]
    pub fn check(
        &self,
        ok: bool,
        expected: impl Display,
        observed: impl Display,
        refusal: Option<&str>,
    ) {
        if !ok {
            self.emit(self.failed_outcome(), refusal);
            panic!(
                "stage {}: expected {expected}; observed {observed}; refusal {refusal:?}; inputs {:?}",
                self.stage, self.inputs
            );
        }
    }

    /// Emits the passing line: `Evaluated` on a journey line, `PASS` otherwise.
    pub fn pass(&self, refusal: Option<&str>) -> String {
        let outcome = if self.journey.is_some() {
            "Evaluated"
        } else {
            "PASS"
        };
        self.emit(outcome, refusal)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Seeded generator (§56.0 rule 3).

/// SplitMix64: the property generator. Its state is the recorded seed.
#[derive(Debug, Clone)]
pub struct SplitMix64(u64);

impl SplitMix64 {
    /// Seeded generator.
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// Next value.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `0..n` (n > 0), by rejection-free modulo; bias is irrelevant at these sizes.
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}

/// The master seed: `FCHEM_PROP_SEED` when set (decimal or 0x-hex), else the default.
pub fn master_seed(default: u64) -> u64 {
    std::env::var("FCHEM_PROP_SEED")
        .ok()
        .and_then(|s| match s.strip_prefix("0x") {
            Some(hex) => u64::from_str_radix(hex, 16).ok(),
            None => s.parse().ok(),
        })
        .unwrap_or(default)
}

// ---------------------------------------------------------------------------------------------------------------
// Local stand-in: runtime identity (one asupersync id in the lockfile).

/// The asupersync revision the root `[patch.crates-io]` pins.
pub const FD16_REV: &str = "9c64d5d890577de8d5ae414adf8250c14bc196bd";

/// The `source` of every `asupersync` package in a `Cargo.lock` text.
pub fn asupersync_sources(lock: &str) -> Vec<String> {
    lock.split("[[package]]")
        .filter(|block| block.lines().any(|l| l.trim() == "name = \"asupersync\""))
        .map(|block| {
            block
                .lines()
                .find_map(|l| {
                    l.trim()
                        .strip_prefix("source = ")
                        .map(|s| s.trim_matches('"').to_string())
                })
                .unwrap_or_else(|| "path (no source)".to_string())
        })
        .collect()
}

/// Exactly one asupersync package, from git at the FD-16 rev.
///
/// # Errors
/// A description of the violation.
pub fn check_runtime_identity(lock: &str) -> Result<String, String> {
    let sources = asupersync_sources(lock);
    match sources.as_slice() {
        [one] if one.starts_with("git+") && one.contains(FD16_REV) => Ok(one.clone()),
        [one] => Err(format!("one asupersync id, but not the FD-16 rev: {one}")),
        [] => Err("no asupersync package in the lockfile".to_string()),
        many => Err(format!("{} asupersync ids: {many:?}", many.len())),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Local stand-in: substrate (who constructs or names a Cx).

/// Constructor tokens only `profile.rs`, `enter.rs` and `lab.rs` may use (INV-SUB-04).
pub const CONSTRUCTOR_TOKENS: [&str; 5] = [
    "RuntimeBuilder::",
    ".block_on(",
    "LabRuntime::new(",
    "Cx::for_testing",
    "Cx::new(",
];

/// Crates that may name `asupersync::Cx` (INV-SUB-04).
pub const CX_NAMING_CRATES: [&str; 5] = [
    "fchem-runtime",
    "fchem-fsim-client",
    "fchem-ledger",
    "fchem-gym",
    "fchem-cli",
];

fn code_lines(text: &str) -> impl Iterator<Item = (usize, String)> + '_ {
    text.lines()
        .enumerate()
        .filter(|(_, l)| {
            let t = l.trim_start();
            !(t.starts_with("//") || t.starts_with("///") || t.starts_with("//!"))
        })
        .map(|(n, l)| (n, blank_string_literals(l)))
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `line` with the contents of every string literal blanked: `"…"` and `b"…"` (with `\` escapes) and `r"…"`,
/// `r#"…"#`, `br#"…"#` raw strings. A char literal such as `'"'` never opens a string, and a lifetime is code. A string
/// still open at the end of the line is blanked to the end; the later lines of a multi-line literal are read as code,
/// which can only add findings. The scans judge code: a word inside a string literal neither imports, names nor
/// constructs anything, and `xtask check-substrate`'s lexer (G-SUB-04) reads strings the same way (BD-029.02).
pub fn blank_string_literals(line: &str) -> String {
    let b: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let prev_is_ident = i > 0
            && is_ident_char(b[i - 1])
            && !(b[i - 1] == 'b' && (i < 2 || !is_ident_char(b[i - 2])));
        if c == 'r' && !prev_is_ident {
            let mut j = i + 1;
            let mut hashes = 0;
            while j < b.len() && b[j] == '#' {
                hashes += 1;
                j += 1;
            }
            if j < b.len() && b[j] == '"' {
                out.push('r');
                out.extend(std::iter::repeat_n('#', hashes));
                out.push('"');
                let mut k = j + 1;
                while k < b.len() {
                    if b[k] == '"' && (1..=hashes).all(|h| b.get(k + h) == Some(&'#')) {
                        out.push('"');
                        out.extend(std::iter::repeat_n('#', hashes));
                        k += 1 + hashes;
                        break;
                    }
                    out.push(' ');
                    k += 1;
                }
                i = k;
                continue;
            }
        }
        if c == '\'' {
            let close = if b.get(i + 1) == Some(&'\\') {
                (i + 3..b.len()).find(|&k| b[k] == '\'')
            } else if b.get(i + 2) == Some(&'\'') {
                Some(i + 2)
            } else {
                None
            };
            if let Some(k) = close {
                out.extend(std::iter::repeat_n(' ', k - i + 1));
                i = k + 1;
                continue;
            }
            out.push(c);
            i += 1;
            continue;
        }
        if c == '"' {
            out.push('"');
            let mut k = i + 1;
            while k < b.len() {
                if b[k] == '\\' {
                    out.push(' ');
                    if k + 1 < b.len() {
                        out.push(' ');
                    }
                    k += 2;
                    continue;
                }
                if b[k] == '"' {
                    out.push('"');
                    k += 1;
                    break;
                }
                out.push(' ');
                k += 1;
            }
            i = k;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Violations in one `fchem-runtime` source file: constructor tokens outside the three entry files, an owned
/// `Cx` returned from a public function, a public re-export of `Cx`, `unsafe`, `set_var`, `franken_kernel`.
pub fn runtime_source_violations(file: &str, text: &str) -> Vec<String> {
    let entry_file = matches!(file, "profile.rs" | "enter.rs" | "lab.rs");
    let mut out = Vec::new();
    for (n, line) in code_lines(text) {
        let at = format!("{file}:{}", n + 1);
        if !entry_file && let Some(token) = CONSTRUCTOR_TOKENS.iter().find(|t| line.contains(*t)) {
            out.push(format!(
                "{at}: constructor token {token} outside the entry files"
            ));
        }
        if line.contains("pub fn")
            && (line.contains("-> Cx ")
                || line.contains("-> Cx{")
                || line.trim_end().ends_with("-> Cx"))
        {
            out.push(format!("{at}: public function returns an owned Cx"));
        }
        if line.contains("pub use")
            && line.contains("Cx")
            && !line.contains("Cx::")
            && line.contains("asupersync")
        {
            out.push(format!("{at}: public re-export of asupersync::Cx"));
        }
        if line.contains("unsafe ") && !line.contains("unsafe_code") {
            out.push(format!("{at}: unsafe"));
        }
        if line.contains("set_var(") || line.contains("remove_var(") {
            out.push(format!("{at}: process environment mutation"));
        }
        if line.contains("franken_kernel") {
            out.push(format!("{at}: franken_kernel named"));
        }
    }
    out
}

/// Violations in another workspace crate's source: any constructor token or `franken_kernel`; and naming
/// `asupersync` at all when the crate is not on the Cx-naming list.
pub fn other_crate_violations(krate: &str, file: &str, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (n, line) in code_lines(text) {
        let at = format!("{krate}/{file}:{}", n + 1);
        if let Some(token) = CONSTRUCTOR_TOKENS.iter().find(|t| line.contains(*t)) {
            out.push(format!(
                "{at}: constructor token {token} outside fchem-runtime"
            ));
        }
        if line.contains("franken_kernel") {
            out.push(format!("{at}: franken_kernel named"));
        }
        if line.contains("asupersync") && !CX_NAMING_CRATES.contains(&krate) {
            out.push(format!("{at}: asupersync named outside the allowed crates"));
        }
    }
    out
}

/// Every `.rs` file under `dir`, recursively, as (relative path, text).
pub fn rust_files(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let rel = path
                    .strip_prefix(dir)
                    .unwrap_or(&path)
                    .display()
                    .to_string();
                out.push((rel, read(&path)));
            }
        }
    }
    out.sort();
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Local stand-in: CONTRACT.md read-back (§48.2) and headings.

/// The ten headings, verbatim (FrankenSim `CONTRACT_SECTIONS`; §44.5).
pub const CONTRACT_HEADINGS: [&str; 10] = [
    "Purpose and layer",
    "Public types and semantics",
    "Invariants",
    "Error model",
    "Determinism class",
    "Cancellation behavior",
    "Unsafe boundary",
    "Feature flags",
    "Conformance tests",
    "No-claim boundaries",
];

/// The text of `## <heading>` up to the next `## `.
pub fn section<'a>(contract: &'a str, heading: &str) -> Option<&'a str> {
    let marker = format!("## {heading}\n");
    let start = contract.find(&marker)? + marker.len();
    let rest = &contract[start..];
    Some(rest.find("\n## ").map_or(rest, |end| &rest[..end]))
}

/// Reads back a gate's conformance entry: it must exist, name `defect`, and name at least one test as
/// `tests/<file>.rs::<fn>`, each of which must exist as `fn <name>(` in that file under `crate_root`.
///
/// # Errors
/// What is missing.
pub fn read_back_entry(
    contract: &str,
    gate: &str,
    defect: &str,
    crate_root: &Path,
) -> Result<Vec<String>, String> {
    let conformance =
        section(contract, "Conformance tests").ok_or("no `## Conformance tests` section")?;
    let entry_start = conformance
        .find(&format!("Conformance entry {gate}"))
        .ok_or_else(|| format!("no conformance entry for {gate}"))?;
    let entry = &conformance[entry_start..];
    let entry = entry.find("\n\n").map_or(entry, |end| &entry[..end]);
    if !entry.contains(defect) {
        return Err(format!("the {gate} entry does not name {defect}"));
    }
    let mut named = Vec::new();
    for token in entry.split('`') {
        if let Some((file, test)) = token.split_once(".rs::")
            && file.starts_with("tests/")
        {
            let path = crate_root.join(format!("{file}.rs"));
            let text = std::fs::read_to_string(&path)
                .map_err(|_| format!("named file {file}.rs does not exist"))?;
            if !text.contains(&format!("fn {test}(")) {
                return Err(format!("named test {file}.rs::{test} does not exist"));
            }
            named.push(format!("{file}.rs::{test}"));
        }
    }
    if named.is_empty() {
        return Err(format!("the {gate} entry names no test"));
    }
    Ok(named)
}

// ---------------------------------------------------------------------------------------------------------------
// Watchdog: a hang becomes a named failure instead of a stuck test binary.

/// Per-test wall bound.
pub const TEST_LIMIT: Duration = Duration::from_secs(300);

/// Runs `f` on its own thread and panics if it does not finish within `limit`. A panic inside `f` is
/// re-raised. A hung thread is left behind; the test binary exits when the harness finishes.
pub fn bounded<T: Send + 'static>(
    stage: &str,
    limit: Duration,
    f: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name(stage.to_string())
        .spawn(move || {
            let _ = tx.send(std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)));
        })
        .unwrap_or_else(|e| panic!("stage {stage}: cannot spawn the watchdog thread: {e}"));
    match rx.recv_timeout(limit) {
        Ok(Ok(value)) => value,
        Ok(Err(payload)) => std::panic::resume_unwind(payload),
        Err(_) => panic!("stage {stage}: did not finish within {limit:?} (hang)"),
    }
}
