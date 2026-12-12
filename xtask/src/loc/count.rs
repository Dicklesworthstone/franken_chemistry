//! Std-only non-test Rust LOC counter (BD-021.02; plan §44.4).
//!
//! Counts non-blank, non-comment Rust lines outside `#[cfg(test)]` modules/items, `tests/`,
//! `benches/`, and `examples/`. Also extracts top-level non-test `mod <ident>` declarations
//! in the same pass for `xtask check-scope`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Result of scanning a single `.rs` source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileLocCount {
    pub non_test_lines: u64,
    pub cfg_test_external_mods: Vec<String>,
    pub top_level_non_test_mods: Vec<String>,
}

/// Aggregated non-test Rust LOC for one crate directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateLocSummary {
    pub total_non_test_lines: u64,
    pub files: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StrState {
    Normal,
    Raw(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CfgState {
    None,
    Pending,
    Skip(usize),
}

/// Count non-blank, non-comment Rust lines outside `#[cfg(test)]` in `src`.
#[must_use]
pub fn count_non_test_rust_loc(src: &str) -> FileLocCount {
    let b = src.as_bytes();
    let len = b.len();
    let (mut pos, mut bc, mut depth, mut lines) = (0usize, 0usize, 0usize, 0u64);
    let (mut str_st, mut cfg) = (None, CfgState::None);
    let (mut file_test, mut has_code, mut pend_mod, mut exp_mod) = (false, false, false, false);
    let (mut ext_mods, mut top_mods) = (Vec::new(), Vec::new());

    while pos < len {
        let c = b[pos];
        if c == b'\n' {
            if has_code && !file_test {
                lines += 1;
            }
            has_code = false;
            pos += 1;
            continue;
        }
        if let Some(st) = str_st {
            if cfg == CfgState::None && !c.is_ascii_whitespace() {
                has_code = true;
            }
            match st {
                StrState::Normal if c == b'\\' && pos + 1 < len => pos += 2,
                StrState::Normal if c == b'"' => {
                    str_st = None;
                    pos += 1;
                }
                StrState::Raw(h) if c == b'"' && has_n_hashes(b, pos + 1, h) => {
                    str_st = None;
                    pos += 1 + h;
                }
                _ => pos += 1,
            }
            continue;
        }
        if bc > 0 {
            if c == b'/' && b.get(pos + 1) == Some(&b'*') {
                bc += 1;
                pos += 2;
            } else if c == b'*' && b.get(pos + 1) == Some(&b'/') {
                bc -= 1;
                pos += 2;
            } else {
                pos += 1;
            }
            continue;
        }
        if matches!(c, b' ' | b'\t' | b'\r') {
            pos += 1;
            continue;
        }
        if c == b'/' && b.get(pos + 1) == Some(&b'/') {
            while pos < len && b[pos] != b'\n' {
                pos += 1;
            }
            continue;
        }
        if c == b'/' && b.get(pos + 1) == Some(&b'*') {
            bc = 1;
            pos += 2;
            continue;
        }
        if c == b'#'
            && let Some((inner, end, is_test)) = parse_attribute(b, pos)
        {
            if is_test {
                if inner && depth == 0 {
                    file_test = true;
                } else if cfg == CfgState::None {
                    cfg = CfgState::Pending;
                    pend_mod = false;
                }
                pos = end;
                continue;
            }
            if cfg != CfgState::None {
                pos = end;
                continue;
            }
            has_code = true;
            pos += 1;
            continue;
        }
        if let Some((after, h)) = match_raw_str(b, pos) {
            has_code |= cfg == CfgState::None;
            str_st = Some(StrState::Raw(h));
            pos = after;
            continue;
        }
        if matches!(c, b'b' | b'c') && b.get(pos + 1) == Some(&b'"') {
            has_code |= cfg == CfgState::None;
            str_st = Some(StrState::Normal);
            pos += 2;
            continue;
        }
        if c == b'"' {
            has_code |= cfg == CfgState::None;
            str_st = Some(StrState::Normal);
            pos += 1;
            continue;
        }
        if c == b'b'
            && b.get(pos + 1) == Some(&b'\'')
            && let Some(end) = match_char_lit(b, pos + 1)
        {
            has_code |= cfg == CfgState::None;
            pos = end;
            continue;
        }
        if c == b'\''
            && let Some(end) = match_char_lit(b, pos)
        {
            has_code |= cfg == CfgState::None;
            pos = end;
            continue;
        }
        match c {
            b'{' => {
                match cfg {
                    CfgState::None => has_code = true,
                    CfgState::Pending => {
                        cfg = CfgState::Skip(depth);
                        pend_mod = false;
                    }
                    CfgState::Skip(_) => {}
                }
                depth += 1;
                exp_mod = false;
                pos += 1;
                continue;
            }
            b'}' => {
                depth = depth.saturating_sub(1);
                match cfg {
                    CfgState::None => has_code = true,
                    CfgState::Pending => {
                        cfg = CfgState::None;
                        pend_mod = false;
                    }
                    CfgState::Skip(d) if depth <= d => cfg = CfgState::None,
                    CfgState::Skip(_) => {}
                }
                exp_mod = false;
                pos += 1;
                continue;
            }
            b';' => {
                if cfg == CfgState::None {
                    has_code = true;
                } else if cfg == CfgState::Pending {
                    cfg = CfgState::None;
                    pend_mod = false;
                }
                exp_mod = false;
                pos += 1;
                continue;
            }
            _ => {}
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            let start = pos;
            pos += 1;
            while pos < len && (b[pos].is_ascii_alphanumeric() || b[pos] == b'_') {
                pos += 1;
            }
            let ident = &src[start..pos];
            match cfg {
                CfgState::None => {
                    has_code = true;
                    if depth == 0 {
                        if exp_mod {
                            top_mods.push(ident.to_string());
                            exp_mod = false;
                        } else if ident == "mod" {
                            exp_mod = true;
                        } else if !matches!(ident, "pub" | "crate" | "super" | "in" | "unsafe") {
                            exp_mod = false;
                        }
                    }
                }
                CfgState::Pending if ident == "mod" => pend_mod = true,
                CfgState::Pending if pend_mod => {
                    if next_non_ws_is_semi(b, pos) {
                        ext_mods.push(ident.to_string());
                    }
                    pend_mod = false;
                }
                _ => {}
            }
            continue;
        }
        has_code |= cfg == CfgState::None;
        pos += 1;
    }

    if has_code && !file_test {
        lines += 1;
    }
    FileLocCount {
        non_test_lines: if file_test { 0 } else { lines },
        cfg_test_external_mods: ext_mods,
        top_level_non_test_mods: if file_test { Vec::new() } else { top_mods },
    }
}

/// Count non-test Rust LOC across a crate directory (`src/` and optional `build.rs`).
pub fn count_crate_non_test_loc(crate_dir: &Path) -> Result<CrateLocSummary, String> {
    let paths = source_paths(crate_dir)?;
    count_sources(crate_dir, &paths, |path| crate::read_text(path))
}

pub(super) fn source_paths(crate_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    let build = crate_dir.join("build.rs");
    if build.is_file() {
        paths.push(build);
    }
    let src = crate_dir.join("src");
    if src.is_dir() {
        collect_rs_files(&src, &mut paths)?;
    }
    Ok(paths)
}

/// Apply the same external test-module exclusions to a Git tree and a checkout.
pub(super) fn count_sources(
    crate_dir: &Path,
    paths: &[PathBuf],
    mut read: impl FnMut(&Path) -> Result<String, String>,
) -> Result<CrateLocSummary, String> {
    let mut files = BTreeMap::new();
    let mut total = 0u64;

    let build_rs = crate_dir.join("build.rs");
    if paths.contains(&build_rs) {
        let n = count_non_test_rust_loc(&read(&build_rs)?).non_test_lines;
        total += n;
        files.insert("build.rs".into(), n);
    }

    let src_dir = crate_dir.join("src");
    if !paths.is_empty() {
        let mut parsed: BTreeMap<PathBuf, FileLocCount> = BTreeMap::new();
        let (mut excl_f, mut excl_d) = (BTreeSet::new(), BTreeSet::new());
        for path in paths.iter().filter(|p| p.starts_with(&src_dir)) {
            let count = count_non_test_rust_loc(&read(path)?);
            if !count.cfg_test_external_mods.is_empty() {
                let pdir = module_child_dir(path, &src_dir);
                for m in &count.cfg_test_external_mods {
                    excl_f.insert(pdir.join(format!("{m}.rs")));
                    excl_d.insert(pdir.join(m));
                }
            }
            parsed.insert(path.clone(), count);
        }
        for (path, count) in parsed {
            if excl_f.contains(&path) || excl_d.iter().any(|d| path.starts_with(d)) {
                continue;
            }
            let rel = path.strip_prefix(crate_dir).unwrap_or(&path);
            let rel = rel.to_string_lossy().replace('\\', "/");
            total += count.non_test_lines;
            files.insert(rel, count.non_test_lines);
        }
    }
    Ok(CrateLocSummary {
        total_non_test_lines: total,
        files,
    })
}

fn module_child_dir(file: &Path, src_dir: &Path) -> PathBuf {
    let fname = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let parent = file.parent().unwrap_or(src_dir);
    if matches!(fname, "lib.rs" | "main.rs" | "mod.rs") {
        parent.to_path_buf()
    } else {
        file.file_stem()
            .map_or_else(|| parent.to_path_buf(), |s| parent.join(s))
    }
}

pub(crate) fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("read `{}`: {e}", dir.display()))?;
    let mut paths: Vec<PathBuf> = rd
        .map(|e| {
            e.map(|x| x.path())
                .map_err(|e| format!("iter `{}`: {e}", dir.display()))
        })
        .collect::<Result<_, _>>()?;
    paths.sort();
    for p in paths {
        if p.is_dir() {
            collect_rs_files(&p, out)?;
        } else if p.extension().and_then(|s| s.to_str()) == Some("rs") {
            out.push(p);
        }
    }
    Ok(())
}

fn has_n_hashes(b: &[u8], start: usize, n: usize) -> bool {
    start + n <= b.len() && b[start..start + n].iter().all(|&x| x == b'#')
}

fn match_raw_str(b: &[u8], pos: usize) -> Option<(usize, usize)> {
    let rp = match b[pos] {
        b'r' => pos,
        b'b' | b'c' if b.get(pos + 1) == Some(&b'r') => pos + 1,
        _ => return None,
    };
    let mut i = rp + 1;
    while i < b.len() && b[i] == b'#' {
        i += 1;
    }
    (b.get(i) == Some(&b'"')).then_some((i + 1, i - (rp + 1)))
}

fn match_char_lit(b: &[u8], q: usize) -> Option<usize> {
    if q + 2 >= b.len() || b[q] != b'\'' {
        return None;
    }
    if b[q + 1] == b'\\' {
        let mut i = q + 3;
        while i < b.len() && b[i] != b'\'' && b[i] != b'\n' {
            i += 1;
        }
        (b.get(i) == Some(&b'\'')).then_some(i + 1)
    } else if !matches!(b[q + 1], b'\'' | b'\n' | b'\r') {
        let ch = std::str::from_utf8(&b[q + 1..]).ok()?.chars().next()?;
        let close = q + 1 + ch.len_utf8();
        (b.get(close) == Some(&b'\'')).then_some(close + 1)
    } else {
        None
    }
}

pub(crate) fn parse_attribute(b: &[u8], pos: usize) -> Option<(bool, usize, bool)> {
    let (inner, bstart) = match (b.get(pos), b.get(pos + 1), b.get(pos + 2)) {
        (Some(b'#'), Some(b'!'), Some(b'[')) => (true, pos + 2),
        (Some(b'#'), Some(b'['), _) => (false, pos + 1),
        _ => return None,
    };
    let (mut depth, mut i, mut in_str) = (0usize, bstart, false);
    while i < b.len() {
        let c = b[i];
        if in_str {
            i += if c == b'\\' && i + 1 < b.len() { 2 } else { 1 };
            if c == b'"' {
                in_str = false;
            }
            continue;
        }
        match c {
            b'"' => in_str = true,
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    let body = std::str::from_utf8(&b[bstart + 1..i]).unwrap_or("");
                    return Some((inner, i + 1, is_cfg_test_attr(body)));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

pub(crate) fn is_cfg_test_attr(inner: &str) -> bool {
    let c: String = inner.chars().filter(|x| !x.is_ascii_whitespace()).collect();
    c == "cfg(test)"
        || c.strip_prefix("cfg(all(")
            .and_then(|s| s.strip_suffix("))"))
            .is_some_and(|r| r.split(',').any(|p| p == "test"))
}

fn next_non_ws_is_semi(b: &[u8], mut pos: usize) -> bool {
    while pos < b.len() {
        let c = b[pos];
        if c.is_ascii_whitespace() {
            pos += 1;
        } else if c == b'/' && b.get(pos + 1) == Some(&b'/') {
            while pos < b.len() && b[pos] != b'\n' {
                pos += 1;
            }
        } else if c == b'/' && b.get(pos + 1) == Some(&b'*') {
            let mut d = 1usize;
            pos += 2;
            while pos < b.len() && d > 0 {
                if b[pos] == b'/' && b.get(pos + 1) == Some(&b'*') {
                    d += 1;
                    pos += 2;
                } else if b[pos] == b'*' && b.get(pos + 1) == Some(&b'/') {
                    d -= 1;
                    pos += 2;
                } else {
                    pos += 1;
                }
            }
        } else {
            return c == b';';
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_code_skips_comments_blanks_and_cfg_test_modules() {
        let sample = r##"
//! Crate doc comment (not counted)

/// Doc comment on function (not counted)
// Plain line comment (not counted)
/* Block comment
   /* nested block comment */
   still in block comment */
pub fn add(a: i64, b: i64) -> i64 {
    let url = "https://example.com /* not a comment */"; // trailing comment -> line still counts
    let raw = r#"// raw string
    still inside raw string"#;
    let ch = '/';
    let _lifetime_ref: &'static str = url;
    let _ = (raw, ch, _lifetime_ref);
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        let s = "brace } inside test string";
        assert_eq!(add(2, 3), 5);
        assert!(!s.is_empty());
    }
}

#[cfg(test)]
mod external_test_mod;

pub fn tail() -> usize {
    42
}
"##;
        let counted = count_non_test_rust_loc(sample);
        assert_eq!(counted.non_test_lines, 12);
        assert_eq!(counted.cfg_test_external_mods, vec!["external_test_mod"]);
    }

    #[test]
    fn whole_file_inner_cfg_test_counts_zero() {
        let sample = "#![cfg(test)]\npub fn helper() -> usize { 1 }\n";
        assert_eq!(count_non_test_rust_loc(sample).non_test_lines, 0);
    }

    #[test]
    fn metamorphic_adding_cfg_test_or_comments_never_changes_loc() {
        let base = "pub struct Item {\n    pub x: u64,\n}\n\nimpl Item {\n    pub fn double(&self) -> u64 {\n        self.x * 2\n    }\n}\n";
        let base_loc = count_non_test_rust_loc(base).non_test_lines;
        assert_eq!(base_loc, 8);
        let augmented = format!(
            "// header\n\n/* multi\n /* nested */\n */\n{base}\n/// doc\n#[cfg(test)]\nmod tests {{\n    #[test]\n    fn t() {{ let x = \"}}\"; assert!(!x.is_empty()); }}\n}}\n"
        );
        assert_eq!(count_non_test_rust_loc(&augmented).non_test_lines, base_loc);
    }
}
