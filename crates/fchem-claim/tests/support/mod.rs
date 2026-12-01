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
