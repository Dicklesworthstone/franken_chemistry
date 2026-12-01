//! The journey directory's canonical encoding and `spec_hash` (BD-064.02; §30.1 encoding rules: a domain tag, length
//! framing and `BTreeMap` order).
//!
//! The encoding is `frame(DOMAIN_TAG) ‖ u64le(n) ‖ (frame(path) ‖ frame(bytes))*` over the directory's regular files in
//! byte order of their `/`-separated relative paths, where `frame(x) = u64le(len x) ‖ x`. `spec_hash` is BLAKE3 over
//! those bytes, so a one-byte edit to any file changes it and the order a filesystem lists entries in never does.
//!
//! The same bytes are the bundle `xtask journey` hands the `journeys` target (hex in `FCHEM_JOURNEY_BUNDLE`): the
//! target hashes and reads exactly what the runner sent, locally or on a remote worker. Names starting with `.`
//! (editor and Finder droppings) are left out of the encoding by both sides; a stage can only read files in the
//! bundle, so a left-out file cannot influence a run. Symbolic links, special files and non-UTF-8 names are refused.
//! Green does NOT prove the files are the maintained ones: an exit cites a receipt whose `spec_hash` matches the
//! candidate's (INV-WEDGE-04, checked by the exit-record beads), not this module.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use fs_blake3::ContentHash;

/// The journey-spec domain tag: names the `journey.toml` schema version the encoding covers (recorded in
/// `CONTRACT.md`).
pub const DOMAIN_TAG: &str = "fchem-vv/journey-spec/fchem.journey.v1";

/// At most this many files.
pub const MAX_FILES: usize = 4_096;
/// At most this many bytes per file.
pub const MAX_FILE_BYTES: usize = 4 << 20;
/// At most this many encoded bytes in all.
pub const MAX_BUNDLE_BYTES: usize = 16 << 20;

/// A refusal to build, decode or read a bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleError(pub String);

impl fmt::Display for BundleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "journey bundle: {}", self.0)
    }
}

impl std::error::Error for BundleError {}

fn err(msg: impl Into<String>) -> BundleError {
    BundleError(msg.into())
}

/// A journey directory as relative path → bytes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Bundle {
    files: BTreeMap<String, Vec<u8>>,
}

/// True for a relative, `/`-separated path with no empty, `.`, `..` or dot-led component.
#[must_use]
pub fn valid_path(path: &str) -> bool {
    !path.is_empty()
        && path
            .split('/')
            .all(|c| !c.is_empty() && !c.starts_with('.') && !c.contains('\\'))
}

impl Bundle {
    /// A bundle from explicit files, refusing invalid paths and oversized content.
    pub fn from_files(files: BTreeMap<String, Vec<u8>>) -> Result<Bundle, BundleError> {
        if files.len() > MAX_FILES {
            return Err(err(format!("{} files exceed {MAX_FILES}", files.len())));
        }
        for (path, bytes) in &files {
            if !valid_path(path) {
                return Err(err(format!("invalid path `{path}`")));
            }
            if bytes.len() > MAX_FILE_BYTES {
                return Err(err(format!("`{path}` exceeds {MAX_FILE_BYTES} bytes")));
            }
        }
        let bundle = Bundle { files };
        if bundle.encode().len() > MAX_BUNDLE_BYTES {
            return Err(err(format!("encoding exceeds {MAX_BUNDLE_BYTES} bytes")));
        }
        Ok(bundle)
    }

    /// Read a journey directory, refusing symbolic links, special files and non-UTF-8 names.
    pub fn from_dir(dir: &Path) -> Result<Bundle, BundleError> {
        let mut files = BTreeMap::new();
        walk(dir, "", &mut files)?;
        Bundle::from_files(files)
    }

    /// The files.
    #[must_use]
    pub fn files(&self) -> &BTreeMap<String, Vec<u8>> {
        &self.files
    }

    /// One file's bytes.
    #[must_use]
    pub fn file(&self, path: &str) -> Option<&[u8]> {
        self.files.get(path).map(Vec::as_slice)
    }

    /// The canonical encoding.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        frame(&mut out, DOMAIN_TAG.as_bytes());
        out.extend_from_slice(&(self.files.len() as u64).to_le_bytes());
        for (path, bytes) in &self.files {
            frame(&mut out, path.as_bytes());
            frame(&mut out, bytes);
        }
        out
    }

    /// Decode the canonical encoding strictly: the tag, sorted unique valid paths, exact framing, no trailing bytes.
    pub fn decode(bytes: &[u8]) -> Result<Bundle, BundleError> {
        if bytes.len() > MAX_BUNDLE_BYTES {
            return Err(err("encoding too large"));
        }
        let mut at = 0usize;
        let tag = take_frame(bytes, &mut at)?;
        if tag != DOMAIN_TAG.as_bytes() {
            return Err(err("wrong domain tag"));
        }
        let n = take_u64(bytes, &mut at)?;
        if n > MAX_FILES as u64 {
            return Err(err("too many files"));
        }
        let mut files = BTreeMap::new();
        let mut last: Option<String> = None;
        for _ in 0..n {
            let path = std::str::from_utf8(take_frame(bytes, &mut at)?)
                .map_err(|_| err("non-UTF-8 path"))?
                .to_owned();
            if last.as_ref().is_some_and(|l| *l >= path) {
                return Err(err(format!("path `{path}` out of order or repeated")));
            }
            let content = take_frame(bytes, &mut at)?.to_vec();
            last = Some(path.clone());
            files.insert(path, content);
        }
        if at != bytes.len() {
            return Err(err("trailing bytes"));
        }
        Bundle::from_files(files)
    }

    /// BLAKE3 over the canonical encoding.
    #[must_use]
    pub fn spec_hash(&self) -> ContentHash {
        fs_blake3::hash_bytes(&self.encode())
    }

    /// Lower-case hex of the encoding (the `FCHEM_JOURNEY_BUNDLE` transport).
    #[must_use]
    pub fn to_hex(&self) -> String {
        hex(&self.encode())
    }

    /// Decode the hex transport.
    pub fn from_hex(text: &str) -> Result<Bundle, BundleError> {
        let text = text.trim();
        if !text.len().is_multiple_of(2) {
            return Err(err("odd hex length"));
        }
        let mut bytes = Vec::with_capacity(text.len() / 2);
        for pair in text.as_bytes().chunks(2) {
            let digit = |b: u8| match b {
                b'0'..=b'9' => Some(b - b'0'),
                b'a'..=b'f' => Some(b - b'a' + 10),
                _ => None,
            };
            match (digit(pair[0]), digit(pair[1])) {
                (Some(h), Some(l)) => bytes.push(h << 4 | l),
                _ => return Err(err("non lower-case hex")),
            }
        }
        Bundle::decode(&bytes)
    }
}

/// Lower-case hex.
#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(char::from(DIGITS[usize::from(b >> 4)]));
        s.push(char::from(DIGITS[usize::from(b & 15)]));
    }
    s
}

fn frame(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    out.extend_from_slice(bytes);
}

fn take_u64(bytes: &[u8], at: &mut usize) -> Result<u64, BundleError> {
    let end = at.checked_add(8).filter(|e| *e <= bytes.len());
    let end = end.ok_or_else(|| err("truncated length"))?;
    let mut word = [0u8; 8];
    word.copy_from_slice(&bytes[*at..end]);
    *at = end;
    Ok(u64::from_le_bytes(word))
}

fn take_frame<'a>(bytes: &'a [u8], at: &mut usize) -> Result<&'a [u8], BundleError> {
    let len = usize::try_from(take_u64(bytes, at)?).map_err(|_| err("length overflow"))?;
    let end = at.checked_add(len).filter(|e| *e <= bytes.len());
    let end = end.ok_or_else(|| err("truncated frame"))?;
    let slice = &bytes[*at..end];
    *at = end;
    Ok(slice)
}

fn walk(
    dir: &Path,
    prefix: &str,
    files: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), BundleError> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| err(format!("read `{}`: {e}", dir.display())))?;
    for entry in entries {
        let entry = entry.map_err(|e| err(format!("list `{}`: {e}", dir.display())))?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|n| err(format!("non-UTF-8 name {n:?} in `{}`", dir.display())))?;
        if name.starts_with('.') {
            continue;
        }
        let rel = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        let kind = entry
            .file_type()
            .map_err(|e| err(format!("stat `{rel}`: {e}")))?;
        if kind.is_symlink() {
            return Err(err(format!("`{rel}` is a symbolic link")));
        } else if kind.is_dir() {
            walk(&entry.path(), &rel, files)?;
        } else if kind.is_file() {
            let bytes =
                std::fs::read(entry.path()).map_err(|e| err(format!("read `{rel}`: {e}")))?;
            files.insert(rel, bytes);
        } else {
            return Err(err(format!("`{rel}` is not a regular file")));
        }
    }
    Ok(())
}
