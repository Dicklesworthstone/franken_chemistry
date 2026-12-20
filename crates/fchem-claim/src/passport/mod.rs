//! Galaxy-Brain Transparency Cards (Levels 0-3) and Unified Artifact Graph (`FW-72.11`).
//! Display-only and tamper-evident linkage layer; never mints epistemic colour or admission authority.

pub mod artifact_graph;
pub mod galaxy_brain;

pub use artifact_graph::{ARTIFACT_GRAPH_SCHEMA, ArtifactGraph, ArtifactNode};
pub use galaxy_brain::{
    CardInputs, DisclosureLevel, GALAXY_BRAIN_SCHEMA, GalaxyBrainCard, SubstitutedTerm, TrafficLight,
};

use std::fmt::Write as _;

pub(crate) fn jstr(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => { let _ = write!(out, "\\u{:04x}", c as u32); }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub(crate) fn b3_hex_domain(domain: &str, bytes: &[u8]) -> String {
    let h = fs_blake3::hash_domain(domain, bytes);
    let mut out = String::with_capacity(67);
    out.push_str("b3:");
    for b in h.as_bytes() { let _ = write!(out, "{b:02x}"); }
    out
}

pub(crate) struct JCur<'a> { pub(crate) s: &'a [u8], pub(crate) i: usize }

impl<'a> JCur<'a> {
    pub(crate) fn new(s: &'a str) -> Self { Self { s: s.as_bytes(), i: 0 } }
    pub(crate) fn ws(&mut self) { while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() { self.i += 1; } }
    pub(crate) fn peek(&mut self) -> Option<u8> { self.ws(); self.s.get(self.i).copied() }
    pub(crate) fn expect(&mut self, b: u8) -> Result<(), String> {
        self.ws();
        if self.s.get(self.i) == Some(&b) { self.i += 1; Ok(()) } else { Err(format!("expected `{}` at {}", b as char, self.i)) }
    }
    pub(crate) fn bool_val(&mut self) -> Result<bool, String> {
        self.ws();
        if self.s[self.i..].starts_with(b"true") { self.i += 4; Ok(true) }
        else if self.s[self.i..].starts_with(b"false") { self.i += 5; Ok(false) }
        else { Err(format!("expected bool at {}", self.i)) }
    }
    pub(crate) fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = String::new();
        while self.i < self.s.len() {
            let b = self.s[self.i];
            self.i += 1;
            if b == b'"' { return Ok(out); }
            if b == b'\\' {
                let esc = *self.s.get(self.i).ok_or("eof escape")?;
                self.i += 1;
                match esc {
                    b'"' => out.push('"'), b'\\' => out.push('\\'), b'/' => out.push('/'),
                    b'n' => out.push('\n'), b'r' => out.push('\r'), b't' => out.push('\t'),
                    // `jstr` writes this form only for control characters, so surrogate pairs never arise.
                    b'u' => {
                        let hex = self.s.get(self.i..self.i + 4).ok_or("eof escape")?;
                        let hex = std::str::from_utf8(hex).map_err(|_| "bad \\u escape")?;
                        let code = u32::from_str_radix(hex, 16).map_err(|_| "bad \\u escape")?;
                        out.push(char::from_u32(code).ok_or("bad \\u escape")?);
                        self.i += 4;
                    }
                    _ => return Err("unsupported escape".into()),
                }
            } else {
                let start = self.i - 1;
                while self.i < self.s.len() && !matches!(self.s[self.i], b'"' | b'\\') { self.i += 1; }
                out.push_str(std::str::from_utf8(&self.s[start..self.i]).map_err(|_| "bad utf8")?);
            }
        }
        Err("unterminated string".into())
    }
    pub(crate) fn obj<F: FnMut(&str, &mut Self) -> Result<(), String>>(&mut self, mut f: F) -> Result<(), String> {
        self.expect(b'{')?;
        if self.peek() == Some(b'}') { self.i += 1; return Ok(()); }
        loop {
            let k = self.string()?;
            self.expect(b':')?;
            f(&k, self)?;
            match self.peek() { Some(b',') => self.i += 1, Some(b'}') => { self.i += 1; return Ok(()); } _ => return Err("bad object".into()) }
        }
    }
    pub(crate) fn arr<F: FnMut(&mut Self) -> Result<(), String>>(&mut self, mut f: F) -> Result<(), String> {
        self.expect(b'[')?;
        if self.peek() == Some(b']') { self.i += 1; return Ok(()); }
        loop {
            f(self)?;
            match self.peek() { Some(b',') => self.i += 1, Some(b']') => { self.i += 1; return Ok(()); } _ => return Err("bad array".into()) }
        }
    }
    pub(crate) fn str_array(&mut self) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        self.arr(|c| { out.push(c.string()?); Ok(()) })?;
        Ok(out)
    }
    pub(crate) fn end(&mut self) -> Result<(), String> {
        self.ws();
        if self.i == self.s.len() { Ok(()) } else { Err("trailing bytes".into()) }
    }
}
