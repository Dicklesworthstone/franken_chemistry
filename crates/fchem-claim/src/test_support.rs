//! In-crate test support: a seeded generator and §56.0 JSON-lines logging (field names provisional until BD-018 fixes
//! the schema), as `fchem-formula`'s `tests/support` writes them, with `colour` and the measured budget added.

use std::fmt::Write as _;
use std::io::Write as _;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// SplitMix64. A failing case prints its seed so it replays exactly.
#[derive(Clone, Debug)]
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub(crate) fn below(&mut self, bound: u64) -> u64 {
        self.next_u64() % bound
    }

    pub(crate) fn index(&mut self, len: usize) -> usize {
        self.below(len as u64) as usize
    }

    pub(crate) fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }

    pub(crate) fn pick<T: Clone>(&mut self, items: &[T]) -> T {
        items[self.index(items.len())].clone()
    }

    pub(crate) fn bytes32(&mut self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for chunk in out.chunks_mut(8) {
            chunk.copy_from_slice(&self.next_u64().to_le_bytes());
        }
        out
    }
}

/// `FCHEM_TEST_SEED`, else `default`.
pub(crate) fn master_seed(default: u64) -> u64 {
    std::env::var("FCHEM_TEST_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

/// The seed of case `index` under `master`: independent of thread count and order, so one case replays alone.
pub(crate) fn case_seed(master: u64, index: u64) -> u64 {
    Rng::new(master ^ index.wrapping_mul(0xd134_2543_de82_ef95)).next_u64()
}

/// Run `cases` cases over at most 8 threads (RULE 1.1); returns every failure message.
pub(crate) fn run_cases<F>(master: u64, cases: u64, threads: u64, run: F) -> Vec<String>
where
    F: Fn(u64, u64) -> Option<String> + Sync,
{
    let threads = threads.clamp(1, 8);
    let chunk = cases.div_ceil(threads);
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                let run = &run;
                scope.spawn(move || {
                    let start = t * chunk;
                    let end = (start + chunk).min(cases);
                    (start..end)
                        .filter_map(|i| run(i, case_seed(master, i)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("a property thread panicked"))
            .collect()
    })
}

pub(crate) fn json_str(value: &str) -> String {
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
pub(crate) fn inputs_of(text: &str) -> String {
    format!(
        "{{\"blake3\":{},\"text\":{}}}",
        json_str(&fs_blake3::hash_bytes(text.as_bytes()).to_hex()),
        json_str(text)
    )
}

/// Peak resident set in MiB from `/proc/self/status` (`VmHWM`), where the platform has it; `None` elsewhere.
pub(crate) fn peak_rss_mib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib / 1024)
}

pub(crate) struct LogLine<'a> {
    pub(crate) bead: &'a str,
    pub(crate) journey: Option<&'a str>,
    pub(crate) stage: &'a str,
    pub(crate) inputs: String,
    pub(crate) outcome: String,
    pub(crate) refusal: Option<&'a str>,
    pub(crate) colour: Option<&'a str>,
    pub(crate) started: Instant,
}

impl LogLine<'_> {
    pub(crate) fn render(&self) -> String {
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

/// Print each line and write them to `<temp>/fchem-claim/<file>`; returns the log's BLAKE3 hex digest. (Unit tests
/// get no `CARGO_TARGET_TMPDIR`, so the system temporary directory holds the file.)
pub(crate) fn emit(file: &str, lines: &[String]) -> String {
    let mut text = String::new();
    for line in lines {
        println!("{line}");
        text.push_str(line);
        text.push('\n');
    }
    let dir = std::env::temp_dir().join("fchem-claim");
    std::fs::create_dir_all(&dir).expect("create log directory");
    let path = dir.join(file);
    let mut handle = std::fs::File::create(&path).expect("create log file");
    handle.write_all(text.as_bytes()).expect("write log file");
    let digest = fs_blake3::hash_bytes(text.as_bytes()).to_hex();
    println!("log {} blake3 {digest}", path.display());
    digest
}
