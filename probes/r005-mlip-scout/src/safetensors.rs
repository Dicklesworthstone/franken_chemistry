//! Strict pure-Rust `.safetensors` parser with mandatory pre-parse BLAKE3 verification.
//!
//! Refuses any digest mismatch, truncated file, malformed JSON header, overlapping or
//! out-of-bounds tensor byte range, or unsupported dtype with `FCHEM-RUNG-SOURCE-UNRESOLVED`
//! before exposing any tensor values. Zero `unsafe`, zero external JSON crate.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::potential::PotentialError;

/// Maximum allowed `.safetensors` header size (16 MiB defensive bound against header bombs).
const MAX_HEADER_BYTES: usize = 16 * 1024 * 1024;

/// Supported scalar tensor storage types inside `.safetensors`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DType {
    /// IEEE-754 little-endian binary32 (`F32`).
    F32,
    /// IEEE-754 little-endian binary64 (`F64`).
    F64,
    /// Signed 64-bit little-endian integer (`I64`).
    I64,
}

impl DType {
    /// Element width in bytes.
    #[must_use]
    pub const fn byte_width(self) -> usize {
        match self {
            Self::F32 => 4,
            Self::F64 | Self::I64 => 8,
        }
    }

    fn parse(s: &str) -> Result<Self, PotentialError> {
        match s {
            "F32" => Ok(Self::F32),
            "F64" => Ok(Self::F64),
            "I64" => Ok(Self::I64),
            other => Err(PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!("unsupported safetensors dtype '{other}'"),
                "Provide F32/F64/I64 tensors matching the cleared model manifest.",
            )),
        }
    }
}

/// Verified metadata for a single tensor entry inside a `.safetensors` archive.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TensorMeta {
    pub dtype: DType,
    pub shape: Vec<usize>,
    pub data_start: usize,
    pub data_end: usize,
}

/// BLAKE3-verified in-memory `.safetensors` archive.
#[derive(Clone, Debug)]
pub struct SafeTensorsFile {
    blake3: String,
    data_base: usize,
    raw: Vec<u8>,
    tensors: BTreeMap<String, TensorMeta>,
}

/// Compute lowercase `"b3:<64-hex>"` BLAKE3 digest via `fs_blake3` (pure safe Rust).
#[must_use]
pub fn blake3_hex_prefixed(bytes: &[u8]) -> String {
    let digest = fs_blake3::hash_bytes(bytes);
    let mut out = String::with_capacity(67);
    out.push_str("b3:");
    for b in digest.as_bytes() {
        let _ = write!(out, "{b:02x}");
    }
    out
}

impl SafeTensorsFile {
    /// Read `path` and verify exact BLAKE3 digest **before** inspecting the header or tensors.
    ///
    /// `expected_blake3` must be formatted as `"b3:<64 lowercase hex>"` (or bare 64-hex, normalized).
    pub fn load_verified(path: &Path, expected_blake3: &str) -> Result<Self, PotentialError> {
        let raw = fs::read(path).map_err(|err| {
            PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!("failed to read weights file '{}': {err}", path.display()),
                "Ensure the out-of-git weights file exists at cache/upstream/mlip/.",
            )
        })?;
        Self::from_bytes_verified(raw, expected_blake3)
    }

    /// Verify exact BLAKE3 digest on `raw` **before** parsing the `.safetensors` header.
    pub fn from_bytes_verified(
        raw: Vec<u8>,
        expected_blake3: &str,
    ) -> Result<Self, PotentialError> {
        let normalized_expected = if expected_blake3.starts_with("b3:") {
            expected_blake3.to_ascii_lowercase()
        } else {
            format!("b3:{}", expected_blake3.to_ascii_lowercase())
        };
        if normalized_expected.len() != 67
            || !normalized_expected[3..]
                .bytes()
                .all(|b| b.is_ascii_hexdigit())
        {
            return Err(PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!("malformed expected BLAKE3 digest '{expected_blake3}'"),
                "Supply a canonical 64-hex BLAKE3 digest prefixed with 'b3:'.",
            ));
        }

        let actual = blake3_hex_prefixed(&raw);
        if actual != normalized_expected {
            return Err(PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!(
                    "weights BLAKE3 mismatch: expected {normalized_expected}, got {actual} (len={} bytes)",
                    raw.len()
                ),
                "Re-fetch the exact audited weights artifact; tampered or unverified weights are refused before loading.",
            ));
        }

        if raw.len() < 8 {
            return Err(PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!("safetensors file too short ({} bytes < 8)", raw.len()),
                "Supply a valid safetensors v1 file.",
            ));
        }
        let header_len_u64 = u64::from_le_bytes([
            raw[0], raw[1], raw[2], raw[3], raw[4], raw[5], raw[6], raw[7],
        ]);
        let header_len = usize::try_from(header_len_u64).map_err(|_| {
            PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!("safetensors header length overflow: {header_len_u64}"),
                "Supply a valid safetensors v1 file.",
            )
        })?;
        if header_len == 0 || header_len > MAX_HEADER_BYTES {
            return Err(PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!("safetensors header length {header_len} out of bounds (1..={MAX_HEADER_BYTES})"),
                "Supply a valid safetensors v1 file.",
            ));
        }
        let data_base = 8usize.checked_add(header_len).ok_or_else(|| {
            PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                "safetensors header offset overflow",
                "Supply a valid safetensors v1 file.",
            )
        })?;
        if data_base > raw.len() {
            return Err(PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!(
                    "truncated safetensors header: need {data_base} bytes, have {}",
                    raw.len()
                ),
                "Supply a complete safetensors v1 file.",
            ));
        }
        let header_str = std::str::from_utf8(&raw[8..data_base]).map_err(|err| {
            PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!("safetensors header is not valid UTF-8: {err}"),
                "Supply a valid safetensors v1 file.",
            )
        })?;
        let payload_len = raw.len() - data_base;
        let tensors = parse_header_json(header_str, payload_len)?;

        Ok(Self {
            blake3: actual,
            data_base,
            raw,
            tensors,
        })
    }

    /// Verified `"b3:..."` digest of the file.
    #[must_use]
    pub fn blake3(&self) -> &str {
        &self.blake3
    }

    /// Number of tensors in the archive.
    #[must_use]
    pub fn len(&self) -> usize {
        self.tensors.len()
    }

    /// True if the archive contains zero tensors.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tensors.is_empty()
    }

    /// Read a tensor as `Vec<f64>` (widening `F32` without precision loss), checking exact shape.
    ///
    /// If `require_all_finite` is `true`, refuses any `NaN` or `±inf` entry.
    pub fn read_f64_tensor(
        &self,
        name: &str,
        expected_shape: &[usize],
        expected_dtype: Option<DType>,
        require_all_finite: bool,
    ) -> Result<Vec<f64>, PotentialError> {
        let meta = self.tensors.get(name).ok_or_else(|| {
            PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!("missing required tensor '{name}' in safetensors weights"),
                "Verify weights belong to the cleared aimnet2-rxn architecture.",
            )
        })?;
        if let Some(dt) = expected_dtype
            && meta.dtype != dt
        {
            return Err(PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!(
                    "tensor '{name}' dtype mismatch: expected {dt:?}, got {:?}",
                    meta.dtype
                ),
                "Verify weights belong to the cleared aimnet2-rxn architecture.",
            ));
        }
        if meta.shape.as_slice() != expected_shape {
            return Err(PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!(
                    "tensor '{name}' shape mismatch: expected {expected_shape:?}, got {:?}",
                    meta.shape
                ),
                "Verify weights belong to the cleared aimnet2-rxn architecture.",
            ));
        }
        let slice = &self.raw[self.data_base + meta.data_start..self.data_base + meta.data_end];
        let out = match meta.dtype {
            DType::F32 => {
                let (chunks, rem) = slice.as_chunks::<4>();
                if !rem.is_empty() {
                    return Err(PotentialError::new(
                        "FCHEM-RUNG-SOURCE-UNRESOLVED",
                        format!("tensor '{name}' F32 byte length not divisible by 4"),
                        "Supply a valid safetensors file.",
                    ));
                }
                let mut v = Vec::with_capacity(chunks.len());
                for &b in chunks {
                    let val = f64::from(f32::from_le_bytes(b));
                    if require_all_finite && !val.is_finite() {
                        return Err(PotentialError::new(
                            "FCHEM-RUNG-SOURCE-UNRESOLVED",
                            format!("non-finite entry ({val}) in tensor '{name}'"),
                            "Inspect weights artifact for corruption or unsupported NaN padding.",
                        ));
                    }
                    v.push(val);
                }
                v
            }
            DType::F64 => {
                let (chunks, rem) = slice.as_chunks::<8>();
                if !rem.is_empty() {
                    return Err(PotentialError::new(
                        "FCHEM-RUNG-SOURCE-UNRESOLVED",
                        format!("tensor '{name}' F64 byte length not divisible by 8"),
                        "Supply a valid safetensors file.",
                    ));
                }
                let mut v = Vec::with_capacity(chunks.len());
                for &b in chunks {
                    let val = f64::from_le_bytes(b);
                    if require_all_finite && !val.is_finite() {
                        return Err(PotentialError::new(
                            "FCHEM-RUNG-SOURCE-UNRESOLVED",
                            format!("non-finite entry ({val}) in tensor '{name}'"),
                            "Inspect weights artifact for corruption or unsupported NaN padding.",
                        ));
                    }
                    v.push(val);
                }
                v
            }
            DType::I64 => {
                return Err(PotentialError::new(
                    "FCHEM-RUNG-SOURCE-UNRESOLVED",
                    format!("tensor '{name}' has integer dtype I64, expected float"),
                    "Verify weights belong to the cleared aimnet2-rxn architecture.",
                ));
            }
        };
        Ok(out)
    }

    /// Read a scalar (`shape == []`) floating-point tensor as `f64`, requiring finiteness.
    pub fn read_f64_scalar(
        &self,
        name: &str,
        expected_dtype: Option<DType>,
    ) -> Result<f64, PotentialError> {
        let vals = self.read_f64_tensor(name, &[], expected_dtype, true)?;
        Ok(vals[0])
    }
}

// ---------------------------------------------------------------------------
// Minimal strict recursive-descent JSON parser for safetensors header
// ---------------------------------------------------------------------------

struct JsonCursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonCursor<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            bytes: s.as_bytes(),
            pos: 0,
        }
    }

    fn err(&self, msg: impl Into<String>) -> PotentialError {
        PotentialError::new(
            "FCHEM-RUNG-SOURCE-UNRESOLVED",
            format!("invalid safetensors header JSON at byte {}: {}", self.pos, msg.into()),
            "Supply a valid safetensors v1 file.",
        )
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\t' | b'\r' | b'\n' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn expect_byte(&mut self, expected: u8) -> Result<(), PotentialError> {
        self.skip_ws();
        match self.bytes.get(self.pos).copied() {
            Some(b) if b == expected => {
                self.pos += 1;
                Ok(())
            }
            Some(b) => Err(self.err(format!(
                "expected '{}', found '{}'",
                expected as char, b as char
            ))),
            None => Err(self.err(format!("unexpected EOF expecting '{}'", expected as char))),
        }
    }

    fn parse_string(&mut self) -> Result<String, PotentialError> {
        self.expect_byte(b'"')?;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = *self
                        .bytes
                        .get(self.pos)
                        .ok_or_else(|| self.err("truncated escape"))?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            if self.pos + 4 > self.bytes.len() {
                                return Err(self.err("truncated \\uXXXX escape"));
                            }
                            let hex_bytes = &self.bytes[self.pos..self.pos + 4];
                            if !hex_bytes.iter().all(u8::is_ascii_hexdigit) {
                                return Err(self.err("invalid hex in \\u escape"));
                            }
                            let hex = std::str::from_utf8(hex_bytes)
                                .map_err(|_| self.err("invalid UTF-8 in \\u escape"))?;
                            let code = u32::from_str_radix(hex, 16)
                                .map_err(|_| self.err("invalid hex in \\u escape"))?;
                            let ch = char::from_u32(code)
                                .ok_or_else(|| self.err("invalid unicode scalar in \\u escape"))?;
                            self.pos += 4;
                            out.push(ch);
                        }
                        other => {
                            return Err(self.err(format!("unsupported escape '\\{}'", other as char)));
                        }
                    }
                }
                c if c < 0x20 => return Err(self.err("unescaped control character in string")),
                _ => {
                    // Preserve multi-byte UTF-8 sequence starting at self.pos - 1.
                    let start = self.pos - 1;
                    while self.pos < self.bytes.len()
                        && self.bytes[self.pos] != b'"'
                        && self.bytes[self.pos] != b'\\'
                        && self.bytes[self.pos] >= 0x20
                    {
                        self.pos += 1;
                    }
                    let seg = std::str::from_utf8(&self.bytes[start..self.pos])
                        .map_err(|_| self.err("invalid UTF-8 in string"))?;
                    out.push_str(seg);
                }
            }
        }
        Err(self.err("unterminated string literal"))
    }

    fn parse_usize(&mut self) -> Result<usize, PotentialError> {
        self.skip_ws();
        let start = self.pos;
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        if self.pos == start {
            return Err(self.err("expected unsigned integer"));
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| self.err("invalid digits"))?;
        if s.len() > 1 && s.starts_with('0') {
            return Err(self.err("leading zero in JSON integer"));
        }
        s.parse::<usize>()
            .map_err(|_| self.err(format!("integer overflow: '{s}'")))
    }

    fn parse_usize_array(&mut self) -> Result<Vec<usize>, PotentialError> {
        self.expect_byte(b'[')?;
        let mut out = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(out);
        }
        loop {
            out.push(self.parse_usize()?);
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(out);
                }
                _ => return Err(self.err("expected ',' or ']' in integer array")),
            }
        }
    }

    fn skip_value(&mut self, depth: usize) -> Result<(), PotentialError> {
        if depth > 32 {
            return Err(self.err("JSON nesting depth exceeded"));
        }
        match self.peek() {
            Some(b'"') => {
                let _ = self.parse_string()?;
                Ok(())
            }
            Some(b'{') => {
                self.pos += 1;
                if self.peek() == Some(b'}') {
                    self.pos += 1;
                    return Ok(());
                }
                loop {
                    let _ = self.parse_string()?;
                    self.expect_byte(b':')?;
                    self.skip_value(depth + 1)?;
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b'}') => {
                            self.pos += 1;
                            return Ok(());
                        }
                        _ => return Err(self.err("expected ',' or '}' in metadata object")),
                    }
                }
            }
            Some(b'[') => {
                self.pos += 1;
                if self.peek() == Some(b']') {
                    self.pos += 1;
                    return Ok(());
                }
                loop {
                    self.skip_value(depth + 1)?;
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b']') => {
                            self.pos += 1;
                            return Ok(());
                        }
                        _ => return Err(self.err("expected ',' or ']' in metadata array")),
                    }
                }
            }
            Some(b't') if self.bytes[self.pos..].starts_with(b"true") => {
                self.pos += 4;
                Ok(())
            }
            Some(b'f') if self.bytes[self.pos..].starts_with(b"false") => {
                self.pos += 5;
                Ok(())
            }
            Some(b'n') if self.bytes[self.pos..].starts_with(b"null") => {
                self.pos += 4;
                Ok(())
            }
            Some(b'-' | b'0'..=b'9') => {
                while self.pos < self.bytes.len()
                    && matches!(
                        self.bytes[self.pos],
                        b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'
                    )
                {
                    self.pos += 1;
                }
                Ok(())
            }
            _ => Err(self.err("unexpected token in metadata value")),
        }
    }
}

fn parse_header_json(
    header: &str,
    payload_len: usize,
) -> Result<BTreeMap<String, TensorMeta>, PotentialError> {
    let mut cur = JsonCursor::new(header);
    cur.expect_byte(b'{')?;
    let mut out = BTreeMap::new();
    let mut spans: Vec<(usize, usize, String)> = Vec::new();
    let mut seen_metadata = false;
    if cur.peek() != Some(b'}') {
        loop {
            let key = cur.parse_string()?;
            cur.expect_byte(b':')?;
            if key == "__metadata__" {
                if seen_metadata {
                    return Err(cur.err("duplicate '__metadata__' key in safetensors header"));
                }
                seen_metadata = true;
                cur.skip_value(0)?;
            } else {
                cur.expect_byte(b'{')?;
                let mut dtype: Option<DType> = None;
                let mut shape: Option<Vec<usize>> = None;
                let mut offsets: Option<(usize, usize)> = None;
                if cur.peek() != Some(b'}') {
                    loop {
                        let field = cur.parse_string()?;
                        cur.expect_byte(b':')?;
                        match field.as_str() {
                            "dtype" => {
                                if dtype.is_some() {
                                    return Err(cur.err("duplicate 'dtype' field in tensor entry"));
                                }
                                dtype = Some(DType::parse(&cur.parse_string()?)?);
                            }
                            "shape" => {
                                if shape.is_some() {
                                    return Err(cur.err("duplicate 'shape' field in tensor entry"));
                                }
                                shape = Some(cur.parse_usize_array()?);
                            }
                            "data_offsets" => {
                                if offsets.is_some() {
                                    return Err(cur.err("duplicate 'data_offsets' field in tensor entry"));
                                }
                                let arr = cur.parse_usize_array()?;
                                if arr.len() != 2 {
                                    return Err(cur.err("data_offsets must have exactly 2 entries"));
                                }
                                offsets = Some((arr[0], arr[1]));
                            }
                            other => {
                                return Err(cur.err(format!("unexpected tensor field '{other}'")));
                            }
                        }
                        match cur.peek() {
                            Some(b',') => cur.pos += 1,
                            Some(b'}') => break,
                            _ => return Err(cur.err("expected ',' or '}' in tensor entry")),
                        }
                    }
                }
                cur.expect_byte(b'}')?;
                let dt = dtype.ok_or_else(|| cur.err(format!("tensor '{key}' missing dtype")))?;
                let sh = shape.ok_or_else(|| cur.err(format!("tensor '{key}' missing shape")))?;
                let (s, e) = offsets
                    .ok_or_else(|| cur.err(format!("tensor '{key}' missing data_offsets")))?;
                if s > e || e > payload_len {
                    return Err(PotentialError::new(
                        "FCHEM-RUNG-SOURCE-UNRESOLVED",
                        format!(
                            "tensor '{key}' byte range [{s}, {e}) out of bounds (payload={payload_len})"
                        ),
                        "Supply an uncorrupted safetensors v1 file.",
                    ));
                }
                let mut nelem = 1usize;
                for &dim in &sh {
                    nelem = nelem.checked_mul(dim).ok_or_else(|| {
                        PotentialError::new(
                            "FCHEM-RUNG-SOURCE-UNRESOLVED",
                            format!("tensor '{key}' shape overflow: {sh:?}"),
                            "Supply a valid safetensors v1 file.",
                        )
                    })?;
                }
                let expected_bytes = nelem.checked_mul(dt.byte_width()).ok_or_else(|| {
                    PotentialError::new(
                        "FCHEM-RUNG-SOURCE-UNRESOLVED",
                        format!("tensor '{key}' byte count overflow"),
                        "Supply a valid safetensors v1 file.",
                    )
                })?;
                if e - s != expected_bytes {
                    return Err(PotentialError::new(
                        "FCHEM-RUNG-SOURCE-UNRESOLVED",
                        format!(
                            "tensor '{key}' byte length {} != expected {expected_bytes}",
                            e - s
                        ),
                        "Supply a valid safetensors v1 file.",
                    ));
                }
                if out
                    .insert(
                        key.clone(),
                        TensorMeta {
                            dtype: dt,
                            shape: sh,
                            data_start: s,
                            data_end: e,
                        },
                    )
                    .is_some()
                {
                    return Err(PotentialError::new(
                        "FCHEM-RUNG-SOURCE-UNRESOLVED",
                        format!("duplicate tensor key '{key}' in safetensors header"),
                        "Supply a valid safetensors v1 file.",
                    ));
                }
                spans.push((s, e, key));
            }
            match cur.peek() {
                Some(b',') => cur.pos += 1,
                Some(b'}') => break,
                _ => return Err(cur.err("expected ',' or '}' in top-level header object")),
            }
        }
    }
    cur.expect_byte(b'}')?;
    cur.skip_ws();
    if cur.pos != cur.bytes.len() {
        return Err(cur.err("trailing bytes in safetensors header JSON"));
    }
    // Check non-overlapping contiguous data ranges.
    spans.sort_by_key(|&(s, e, _)| (s, e));
    for w in spans.windows(2) {
        if w[0].1 > w[1].0 {
            return Err(PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!(
                    "overlapping tensor offsets: '{}' [{}..{}) and '{}' [{}..{})",
                    w[0].2, w[0].0, w[0].1, w[1].2, w[1].0, w[1].1
                ),
                "Supply a valid safetensors v1 file.",
            ));
        }
    }
    Ok(out)
}
