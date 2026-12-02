//! CG5-03 libm and `powi` doctrine lints (BD-062.04; plan §48.8 CG5-03, PD-41; §45.4, §45.5; ADR-107, ADR-113).
//!
//! **Scope** (the bead's [U] default). Under the single-ISA branch (§45.4) no crate claims `cross-isa`, so the lint
//! runs on every crate whose `CONTRACT.md` `## Determinism class` table claims `cross-isa` or declares
//! `DeterministicPerIsa` in place of a would-be `cross-isa` (a replay-scope cell that "fails closed to `same-isa`", or
//! the section's single-ISA branch paragraph): the defect is caught before the cross-ISA arm is acquired. Rows are per
//! operation (ADR-107), so within such a crate a `src/` file that only rows honestly declared below a would-be
//! `cross-isa` resolve to (by module path, or the file defining a named type or a uniquely named function) is outside
//! the libm rule, and outside the `powi` rule as well when those rows are `one-host` or `none`. Every other `src/`
//! file, and `build.rs`, is a deterministic path: an unresolved file is in scope (fail-closed).
//!
//! **Rules** (detection [U] default: a token scan of first-party `.rs` with comments and string literals blanked):
//! - `cg5-03/powi`: a single-argument `.powi(…)` call, or an `f64::powi` / `f32::powi` path, in a deterministic path
//!   (PD-41). The plan admits no `powi` at all there; FrankenSim's literal-exponent allowance is not carried over.
//! - `cg5-03/libm`: a platform-libm transcendental method ([`LIBM_METHODS`]) or its `f64::` / `f32::` path in a
//!   (would-be) cross-ISA path. `fs_math::det::ln(x)` is a path call and never matches.
//! - `cg5-03/det-ok-outside-oracle`: a `// det-ok: <reason>` escape outside an oracle comparison. An oracle
//!   comparison [U] is a file under `tests/oracles/` or a `#[cfg(test)] mod oracle…` block. An escape on the same or
//!   the preceding line clears that line's findings only inside an oracle comparison; doc comments never escape.
//!
//! Integration tests, benches and examples are not operation paths: they are scanned for escape placement only.
//!
//! What green does NOT prove: that the declared rows are right (CG5-01 and review), that a resolved file holds only
//! the operations its rows name, that macro-generated or `include!`d code is clean (it is never seen), or that
//! `fs_math::det` itself is cross-ISA (FrankenSim's evidence; plan §45.5 FACT).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;

/// The bead whose lint this is.
pub const BEAD: &str = "BD-062.04";

/// Method-call transcendentals platform libm implements without a correct-rounding guarantee (FrankenSim
/// `xtask/src/main.rs` `LIBM_METHODS`, plus `log`). `sqrt` and the exact operations (`abs`, `floor`, `mul_add`, …) are
/// absent: IEEE-754 rounds them correctly on every ISA.
pub const LIBM_METHODS: &[&str] = &[
    "cbrt", "ln", "ln_1p", "log", "log2", "log10", "exp", "exp2", "exp_m1", "expm1", "sin", "cos",
    "sin_cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "asinh", "acosh",
    "atanh", "hypot", "powf",
];

const CLI_USE: &str = "Usage: cargo xtask check-det-lints [--workspace-root PATH] [--log PATH] [--json] [-h|--help]\n";

// ---------------------------------------------------------------------------------------------------------------
// Determinism rows (the §45.5 per-operation table).
// ---------------------------------------------------------------------------------------------------------------

/// A §45.5 replay scope, weakest first (INV-SUB-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scope {
    /// `none`.
    None,
    /// `one-host`.
    OneHost,
    /// `same-isa` (`DeterministicPerIsa`).
    SameIsa,
    /// `cross-isa`.
    CrossIsa,
}

impl Scope {
    /// The registry token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Scope::None => "none",
            Scope::OneHost => "one-host",
            Scope::SameIsa => "same-isa",
            Scope::CrossIsa => "cross-isa",
        }
    }

    /// Read the leading token of a replay-scope cell (backticks ignored); `None` when it is not one of the four.
    #[must_use]
    pub fn leading(cell: &str) -> Option<Scope> {
        let t = cell.trim_start().trim_start_matches('`');
        let word: String = t
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || *c == '-')
            .collect();
        match word.as_str() {
            "none" => Some(Scope::None),
            "one-host" => Some(Scope::OneHost),
            "same-isa" => Some(Scope::SameIsa),
            "cross-isa" => Some(Scope::CrossIsa),
            _ => None,
        }
    }
}

/// How a row stands toward `cross-isa`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CrossClaim {
    /// The row claims nothing at `cross-isa`.
    None,
    /// The row claims `cross-isa` outright.
    Claimed,
    /// A would-be `cross-isa` row declared `same-isa` (`DeterministicPerIsa`) on the single-ISA branch.
    WouldBe,
}

/// One `## Determinism class` table row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetRow {
    /// 1-based line in `CONTRACT.md`.
    pub line: usize,
    /// The Operation cell.
    pub operation: String,
    /// The Replay scope cell.
    pub replay: String,
    /// The cell's leading scope token, if readable.
    pub declared: Option<Scope>,
    /// Its stance toward `cross-isa`.
    pub cross: CrossClaim,
}

/// True when a paragraph is the BD-062.02 single-ISA branch marker for its whole table: it starts `Single-ISA branch`,
/// names `cross-isa`, says it fails closed to `same-isa` / `DeterministicPerIsa`, and cites OPEN-SUB-102. Other prose
/// (a note scoped to some rows) never covers the table.
#[must_use]
pub fn is_branch_paragraph(text: &str) -> bool {
    text.trim_start().starts_with("Single-ISA branch")
        && [
            "cross-isa",
            "fails closed",
            "same-isa",
            "DeterministicPerIsa",
            "OPEN-SUB-102",
        ]
        .iter()
        .all(|k| text.contains(k))
}

/// Split a Markdown table line into trimmed cells (a `|` inside backticks is not a separator). Shared with
/// `check-contracts`' per-operation reader (BD-604.03).
pub fn split_cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let (mut cells, mut cur, mut tick) = (Vec::new(), String::new(), false);
    for c in inner.chars() {
        match c {
            '`' => {
                tick = !tick;
                cur.push(c);
            }
            '|' if !tick => cells.push(std::mem::take(&mut cur).trim().to_owned()),
            _ => cur.push(c),
        }
    }
    cells.push(cur.trim().to_owned());
    cells
}

/// The `## Determinism class` section of a contract: `(first body line, body lines)`. Shared with `check-contracts`'
/// per-operation reader (BD-604.03).
pub fn det_section(contract: &str) -> Option<(usize, Vec<&str>)> {
    let lines: Vec<&str> = contract.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.trim_end() == "## Determinism class")?;
    let body: Vec<&str> = lines[start + 1..]
        .iter()
        .take_while(|l| !l.starts_with("## "))
        .copied()
        .collect();
    Some((start + 2, body))
}

/// Parse a contract's determinism rows, classifying each row's stance toward `cross-isa`.
#[must_use]
pub fn parse_det_rows(contract: &str) -> Vec<DetRow> {
    let Some((first, body)) = det_section(contract) else {
        return Vec::new();
    };
    let mut paragraphs = Vec::new();
    let mut cur = String::new();
    for l in &body {
        if l.trim().is_empty() || l.starts_with('|') {
            if !cur.is_empty() {
                paragraphs.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push_str(l);
            cur.push('\n');
        }
    }
    paragraphs.push(cur);
    let branch = paragraphs.iter().any(|p| is_branch_paragraph(p));
    let mut out = Vec::new();
    let mut cols: Option<(usize, usize)> = None;
    for (i, l) in body.iter().enumerate() {
        if !l.starts_with('|') {
            cols = None;
            continue;
        }
        let cells = split_cells(l);
        if cells.first().is_some_and(|c| c == "Operation") {
            let replay = cells.iter().position(|c| c == "Replay scope");
            cols = replay.map(|r| (0, r));
            continue;
        }
        let Some((op, rp)) = cols else { continue };
        if cells
            .iter()
            .all(|c| c.chars().all(|ch| ch == '-' || ch == ':'))
        {
            continue;
        }
        let operation = cells.get(op).cloned().unwrap_or_default();
        let replay = cells.get(rp).cloned().unwrap_or_default();
        let declared = Scope::leading(&replay);
        let fails_closed = replay.contains("fails closed to") && replay.contains("same-isa");
        let mentions = replay.contains("cross-isa");
        let cross = match declared {
            Some(Scope::CrossIsa) if fails_closed || branch => CrossClaim::WouldBe,
            Some(Scope::CrossIsa) => CrossClaim::Claimed,
            Some(Scope::SameIsa) if fails_closed => CrossClaim::WouldBe,
            Some(Scope::SameIsa) => CrossClaim::None,
            _ if mentions && (fails_closed || branch) => CrossClaim::WouldBe,
            _ if mentions => CrossClaim::Claimed,
            _ => CrossClaim::None,
        };
        out.push(DetRow {
            line: first + i,
            operation,
            replay,
            declared,
            cross,
        });
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Lexing: comments and string literals blanked, line comments kept per line.
// ---------------------------------------------------------------------------------------------------------------

/// A source text with comments and literals blanked, one entry per line.
#[derive(Debug, Clone, Default)]
pub struct Lexed {
    /// Code with comment and string/char literal contents replaced by spaces.
    pub code: Vec<String>,
    /// The line comment on the line (from its `//`), if any.
    pub comment: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum St {
    Code,
    Line,
    Block(u32),
    Str,
    Raw(usize),
}

/// Lex `src` (strings, raw strings, char literals, line and nested block comments).
#[must_use]
pub fn lex(src: &str) -> Lexed {
    let ch: Vec<char> = src.chars().collect();
    let mut out = Lexed::default();
    let (mut code, mut com) = (String::new(), String::new());
    let mut st = St::Code;
    let mut i = 0;
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    while i < ch.len() {
        let c = ch[i];
        let next = ch.get(i + 1).copied();
        if c == '\n' {
            out.code.push(std::mem::take(&mut code));
            out.comment.push(std::mem::take(&mut com));
            if st == St::Line {
                st = St::Code;
            }
            i += 1;
            continue;
        }
        match st {
            St::Code => {
                if c == '/' && next == Some('/') {
                    st = St::Line;
                    com.push_str("//");
                    code.push_str("  ");
                    i += 2;
                    continue;
                }
                if c == '/' && next == Some('*') {
                    st = St::Block(1);
                    code.push_str("  ");
                    i += 2;
                    continue;
                }
                let prev_ident = i > 0 && ident(ch[i - 1]);
                if c == 'r' && (!prev_ident || matches!(ch[i - 1], 'b' | 'c')) {
                    let mut j = i + 1;
                    while ch.get(j) == Some(&'#') {
                        j += 1;
                    }
                    if ch.get(j) == Some(&'"') && (j > i + 1 || next == Some('"')) {
                        for _ in i..=j {
                            code.push(' ');
                        }
                        st = St::Raw(j - i - 1);
                        i = j + 1;
                        continue;
                    }
                }
                if c == '"' {
                    st = St::Str;
                    code.push('"');
                    i += 1;
                    continue;
                }
                if c == '\'' {
                    let lit_end = if next == Some('\\') {
                        (i + 2..ch.len().min(i + 12)).find(|&k| ch[k] == '\'' && k > i + 2)
                    } else if ch.get(i + 2) == Some(&'\'') {
                        Some(i + 2)
                    } else {
                        None
                    };
                    if let Some(end) = lit_end {
                        for _ in i..=end {
                            code.push(' ');
                        }
                        i = end + 1;
                        continue;
                    }
                }
                code.push(c);
                i += 1;
            }
            St::Line => {
                com.push(c);
                code.push(' ');
                i += 1;
            }
            St::Block(d) => {
                if c == '*' && next == Some('/') {
                    st = if d == 1 { St::Code } else { St::Block(d - 1) };
                    code.push_str("  ");
                    i += 2;
                } else if c == '/' && next == Some('*') {
                    st = St::Block(d + 1);
                    code.push_str("  ");
                    i += 2;
                } else {
                    code.push(' ');
                    i += 1;
                }
            }
            St::Str => {
                if c == '\\' {
                    code.push(' ');
                    if next.is_some_and(|n| n != '\n') {
                        code.push(' ');
                        i += 2;
                    } else {
                        i += 1;
                    }
                } else if c == '"' {
                    code.push('"');
                    st = St::Code;
                    i += 1;
                } else {
                    code.push(' ');
                    i += 1;
                }
            }
            St::Raw(n) => {
                if c == '"' && (1..=n).all(|k| ch.get(i + k) == Some(&'#')) {
                    for _ in 0..=n {
                        code.push(' ');
                    }
                    st = St::Code;
                    i += n + 1;
                } else {
                    code.push(' ');
                    i += 1;
                }
            }
        }
    }
    out.code.push(code);
    out.comment.push(com);
    out
}

/// True when a line comment is a `// det-ok: <reason>` escape (doc comments `///` and `//!` never are).
#[must_use]
pub fn is_escape(comment: &str) -> bool {
    let Some(rest) = comment.strip_prefix("//") else {
        return false;
    };
    if rest.starts_with('/') || rest.starts_with('!') {
        return false;
    }
    rest.trim_start()
        .strip_prefix("det-ok:")
        .is_some_and(|reason| !reason.trim().is_empty())
}

/// FrankenSim's single-argument test: `f64::powi` takes one argument, so a top-level comma means another method.
fn single_arg(after_open: &str) -> bool {
    let mut depth = 0usize;
    for c in after_open.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                if depth == 0 {
                    return c == ')';
                }
                depth -= 1;
            }
            ',' if depth == 0 => return false,
            _ => {}
        }
    }
    true
}

/// The `powi` uses on a blanked code line.
#[must_use]
pub fn powi_hits(code: &str) -> usize {
    let compact: String = code.split_whitespace().collect();
    let code = compact.as_str();
    let mut n = 0;
    let mut rest = code;
    while let Some(p) = rest.find(".powi") {
        let after = &rest[p + ".powi".len()..];
        if let Some(args) = after.trim_start().strip_prefix('(')
            && single_arg(args)
        {
            n += 1;
        }
        rest = after;
    }
    n + ["f64::powi", "f32::powi"]
        .iter()
        .map(|k| code.matches(k).count())
        .sum::<usize>()
}

/// The libm transcendentals used on a blanked code line.
#[must_use]
pub fn libm_hits(code: &str) -> Vec<&'static str> {
    let mut out = Vec::new();
    let compact: String = code.split_whitespace().collect();
    for m in LIBM_METHODS {
        let method = format!(".{m}(");
        let path = [format!("f64::{m}("), format!("f32::{m}(")];
        if compact.contains(&method) || path.iter().any(|p| compact.contains(p.as_str())) {
            out.push(*m);
        }
    }
    out
}

/// The 0-based lines inside `#[cfg(test)] mod oracle…` blocks.
#[must_use]
pub fn oracle_lines(lx: &Lexed) -> BTreeSet<usize> {
    let joined = lx.code.join("\n");
    let line_of = |off: usize| joined[..off].matches('\n').count();
    let mut out = BTreeSet::new();
    let mut from = 0;
    while let Some(p) = joined[from..].find("#[cfg(test)]") {
        let at = from + p;
        from = at + 1;
        let mut rest = &joined[at + "#[cfg(test)]".len()..];
        loop {
            rest = rest.trim_start();
            if rest.starts_with("#[") {
                let Some(close) = rest.find(']') else { break };
                rest = &rest[close + 1..];
            } else {
                break;
            }
        }
        for vis in ["pub(crate) ", "pub "] {
            rest = rest.strip_prefix(vis).unwrap_or(rest);
        }
        let Some(after_mod) = rest.strip_prefix("mod ") else {
            continue;
        };
        let name: String = after_mod
            .trim_start()
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if !name.starts_with("oracle") {
            continue;
        }
        let open_off = joined.len() - rest.len();
        let Some(brace) = joined[open_off..].find(['{', ';']) else {
            continue;
        };
        let start = open_off + brace;
        if joined.as_bytes()[start] != b'{' {
            continue;
        }
        let mut depth = 0i64;
        let mut end = joined.len();
        for (k, b) in joined[start..].bytes().enumerate() {
            match b {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = start + k;
                        break;
                    }
                }
                _ => {}
            }
        }
        out.extend(line_of(at)..=line_of(end));
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Row → file resolution and per-file scope.
// ---------------------------------------------------------------------------------------------------------------

/// One first-party source file of a crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Path relative to the crate directory, `/`-separated (`src/lint/card.rs`).
    pub rel: String,
    /// The text.
    pub text: String,
}

/// One crate as the lint reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateInput {
    /// The crate (its directory name).
    pub name: String,
    /// Its `CONTRACT.md`, if any.
    pub contract: Option<String>,
    /// Its first-party `.rs` files.
    pub files: Vec<SourceFile>,
}

/// Which rules apply to a scanned file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileScope {
    /// The libm rule (a would-be cross-ISA path).
    pub libm: bool,
    /// The `powi` rule (a deterministic path).
    pub powi: bool,
}

fn module_path(rel: &str) -> Option<String> {
    let p = rel.strip_prefix("src/")?.strip_suffix(".rs")?;
    let p = p.strip_suffix("/mod").unwrap_or(p);
    Some(if p == "lib" || p == "main" {
        String::new()
    } else {
        p.replace('/', "::")
    })
}

#[derive(Default)]
struct Index {
    modules: BTreeMap<String, String>,
    types: BTreeMap<String, BTreeSet<String>>,
    fns: BTreeMap<String, BTreeSet<String>>,
}

fn index(files: &[(&SourceFile, Lexed)]) -> Index {
    let mut ix = Index::default();
    for (f, lx) in files {
        if let Some(m) = module_path(&f.rel) {
            ix.modules.insert(m, f.rel.clone());
        }
        let joined = lx.code.join("\n");
        let words: Vec<&str> = joined
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .filter(|w| !w.is_empty())
            .collect();
        for w in words.windows(2) {
            let map = match w[0] {
                "struct" | "enum" | "trait" | "type" | "union" => &mut ix.types,
                "fn" => &mut ix.fns,
                _ => continue,
            };
            map.entry(w[1].to_owned())
                .or_default()
                .insert(f.rel.clone());
        }
    }
    ix
}

fn spans(cell: &str) -> Vec<&str> {
    cell.split('`').skip(1).step_by(2).collect()
}

fn resolve(operation: &str, ix: &Index) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for span in spans(operation) {
        let head: &str = span.split(['{', '(', '<', ' ', ',']).next().unwrap_or("");
        let segs: Vec<&str> = head.split("::").filter(|s| !s.is_empty()).collect();
        let Some(first) = segs.first() else { continue };
        let mut found = false;
        for k in (1..=segs.len()).rev() {
            let joined = segs[..k].join("::");
            let suffix = format!("::{joined}");
            for (m, rel) in &ix.modules {
                if *m == joined || m.ends_with(&suffix) {
                    out.insert(rel.clone());
                    found = true;
                }
            }
            if found {
                break;
            }
        }
        if found {
            continue;
        }
        if first.starts_with(|c: char| c.is_ascii_uppercase()) {
            if let Some(files) = ix.types.get(*first) {
                out.extend(files.iter().cloned());
            }
        } else if segs.len() == 1
            && let Some(files) = ix.fns.get(*first)
            && files.len() == 1
        {
            out.extend(files.iter().cloned());
        }
    }
    out
}

/// Per-file scope of a crate's `src/` files and `build.rs` (see the module docs).
#[must_use]
pub fn file_scopes(rows: &[DetRow], files: &[(&SourceFile, Lexed)]) -> BTreeMap<String, FileScope> {
    let ix = index(files);
    let mut by_file: BTreeMap<String, Vec<&DetRow>> = BTreeMap::new();
    for r in rows {
        for f in resolve(&r.operation, &ix) {
            by_file.entry(f).or_default().push(r);
        }
    }
    let mut out = BTreeMap::new();
    for (f, _) in files {
        if !(f.rel.starts_with("src/") || f.rel == "build.rs") {
            continue;
        }
        let scope = match by_file.get(&f.rel) {
            None => FileScope {
                libm: true,
                powi: true,
            },
            Some(rs) => {
                let libm = rs.iter().any(|r| r.cross != CrossClaim::None);
                let powi = libm
                    || rs
                        .iter()
                        .any(|r| r.declared.is_some_and(|s| s >= Scope::SameIsa));
                FileScope { libm, powi }
            }
        };
        out.insert(f.rel.clone(), scope);
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// The lint.
// ---------------------------------------------------------------------------------------------------------------

/// A CG5-03 rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rule {
    /// `powi` in a deterministic path (PD-41).
    Powi,
    /// A platform-libm transcendental in a would-be cross-ISA path.
    Libm,
    /// A `// det-ok:` escape outside an oracle comparison.
    EscapeOutsideOracle,
}

impl Rule {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Rule::Powi => "cg5-03/powi",
            Rule::Libm => "cg5-03/libm",
            Rule::EscapeOutsideOracle => "cg5-03/det-ok-outside-oracle",
        }
    }
}

/// One finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DetFinding {
    /// The crate.
    pub krate: String,
    /// The file, relative to the crate.
    pub file: String,
    /// 1-based line.
    pub line: usize,
    /// The rule.
    pub rule: Rule,
    /// What was seen.
    pub detail: String,
}

impl fmt::Display for DetFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] {}/{}:{}: {}",
            self.rule.code(),
            self.krate,
            self.file,
            self.line,
            self.detail
        )
    }
}

/// One crate's verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateVerdict {
    /// The crate.
    pub krate: String,
    /// True when the crate claims or would claim `cross-isa` on some row.
    pub in_scope: bool,
    /// The `src/` files and `build.rs` with the rules that applied.
    pub scopes: BTreeMap<String, FileScope>,
    /// Findings, sorted.
    pub findings: Vec<DetFinding>,
}

impl CrateVerdict {
    /// True when nothing was found.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }
}

/// True when the crate claims, or would claim, `cross-isa` on some row.
#[must_use]
pub fn crate_in_scope(rows: &[DetRow]) -> bool {
    rows.iter().any(|r| r.cross != CrossClaim::None)
}

/// Lint one crate.
#[must_use]
pub fn lint_crate(input: &CrateInput) -> CrateVerdict {
    let rows = input
        .contract
        .as_deref()
        .map(parse_det_rows)
        .unwrap_or_default();
    let in_scope = crate_in_scope(&rows);
    let mut v = CrateVerdict {
        krate: input.name.clone(),
        in_scope,
        scopes: BTreeMap::new(),
        findings: Vec::new(),
    };
    if !in_scope {
        return v;
    }
    let lexed: Vec<(&SourceFile, Lexed)> = input.files.iter().map(|f| (f, lex(&f.text))).collect();
    v.scopes = file_scopes(&rows, &lexed);
    for (f, lx) in &lexed {
        let oracle_file = f.rel.starts_with("tests/oracles/");
        let oracle = if oracle_file {
            BTreeSet::new()
        } else {
            oracle_lines(lx)
        };
        let in_oracle = |i: usize| oracle_file || oracle.contains(&i);
        let scope = v.scopes.get(&f.rel).copied();
        let mut push = |line: usize, rule: Rule, detail: String| {
            v.findings.push(DetFinding {
                krate: input.name.clone(),
                file: f.rel.clone(),
                line: line + 1,
                rule,
                detail,
            });
        };
        for (i, code) in lx.code.iter().enumerate() {
            let escape_here = is_escape(&lx.comment[i]);
            if escape_here && !in_oracle(i) {
                push(
                    i,
                    Rule::EscapeOutsideOracle,
                    "`// det-ok:` escapes are accepted only in oracle comparisons (tests/oracles/ or a \
                     #[cfg(test)] mod oracle…)"
                        .to_owned(),
                );
            }
            let Some(scope) = scope else { continue };
            let escaped = in_oracle(i) && (escape_here || (i > 0 && is_escape(&lx.comment[i - 1])));
            if escaped {
                continue;
            }
            if scope.powi && powi_hits(code) > 0 {
                push(
                    i,
                    Rule::Powi,
                    "`powi` in a deterministic path (PD-41): its rounding is build-mode dependent; use \
                     fs_math::det::powi"
                        .to_owned(),
                );
            }
            if scope.libm {
                for m in libm_hits(code) {
                    push(
                        i,
                        Rule::Libm,
                        format!(
                            "platform-libm `{m}` in a would-be cross-ISA path; use fs_math::det::{m}"
                        ),
                    );
                }
            }
        }
    }
    v.findings.sort();
    v
}

// ---------------------------------------------------------------------------------------------------------------
// Workspace loading, the CLI and its §56.0 log.
// ---------------------------------------------------------------------------------------------------------------

fn walk(dir: &Path, base: &Path, out: &mut Vec<SourceFile>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("read `{}`: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.starts_with('.') || name == "target" {
            continue;
        }
        if p.is_dir() {
            walk(&p, base, out)?;
        } else if p.extension().is_some_and(|e| e == "rs") {
            let rel = p
                .strip_prefix(base)
                .unwrap_or(&p)
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            let text =
                std::fs::read_to_string(&p).map_err(|e| format!("read `{}`: {e}", p.display()))?;
            out.push(SourceFile { rel, text });
        }
    }
    Ok(())
}

/// Read one crate directory.
///
/// # Errors
/// An unreadable directory or file.
pub fn load_crate(name: &str, dir: &Path) -> Result<CrateInput, String> {
    let contract = std::fs::read_to_string(dir.join("CONTRACT.md")).ok();
    let mut files = Vec::new();
    walk(dir, dir, &mut files)?;
    Ok(CrateInput {
        name: name.to_owned(),
        contract,
        files,
    })
}

/// Every workspace crate: `<root>/crates/*/` with a `Cargo.toml`, then `<root>/xtask/`.
///
/// # Errors
/// An unreadable directory or file.
pub fn load_workspace(root: &Path) -> Result<Vec<CrateInput>, String> {
    let mut out = Vec::new();
    let crates = root.join("crates");
    if crates.is_dir() {
        let mut dirs: Vec<PathBuf> = std::fs::read_dir(&crates)
            .map_err(|e| format!("read `{}`: {e}", crates.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.join("Cargo.toml").is_file())
            .collect();
        dirs.sort();
        for d in dirs {
            let name = d
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_owned();
            out.push(load_crate(&name, &d)?);
        }
    }
    let xt = root.join("xtask");
    if xt.join("Cargo.toml").is_file() {
        out.push(load_crate("xtask", &xt)?);
    }
    Ok(out)
}

/// One §56.0 line per crate: `PASS`/`FAIL` for an in-scope crate, `PENDING` with disposition `NotApplicable` for a
/// crate outside the lint's scope (never `PASS`: §54.0 rule 7). Inputs are the BLAKE3 digests of the contract and of
/// every scanned file.
///
/// # Errors
/// A line the `check-log` reader refuses.
pub fn log_line(input: &CrateInput, v: &CrateVerdict, started: Instant) -> Result<String, String> {
    let mut l = RunLine::check(BEAD, format!("cg5-03/{}", input.name), started).input(
        "CONTRACT.md",
        digest(input.contract.as_deref().unwrap_or("").as_bytes()),
    );
    if v.in_scope {
        for f in &input.files {
            l = l.input(&f.rel, digest(f.text.as_bytes()));
        }
    }
    let outcome = if !v.in_scope {
        "PENDING"
    } else if v.is_ok() {
        "PASS"
    } else {
        "FAIL"
    };
    let findings: Vec<String> = v.findings.iter().map(|f| jstr(&f.to_string())).collect();
    l.outcome(outcome)
        .extra("in_scope", v.in_scope.to_string())
        .extra(
            "disposition",
            jstr(if v.in_scope {
                "evaluated"
            } else {
                "NotApplicable"
            }),
        )
        .extra("findings", format!("[{}]", findings.join(",")))
        .render()
}

/// `cargo xtask check-det-lints`: lint every workspace crate; exit 1 on any finding.
///
/// # Errors
/// A usage or I/O error.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let (mut root, mut log, mut json, mut i) = (None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CLI_USE}");
                return Ok(0);
            }
            "--json" => {
                json = true;
                i += 1;
            }
            "--workspace-root" => root = crate::next_path(args, &mut i, "--workspace-root")?,
            "--log" => log = crate::next_path(args, &mut i, "--log")?,
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-det-lints`\n\n{CLI_USE}"
                ));
            }
        }
    }
    // The workspace this xtask was built in (its manifest's parent), as `cargo xtask` runs it from any directory.
    let root = root.unwrap_or_else(|| {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
    });
    let inputs = load_workspace(&root)?;
    if inputs.is_empty() {
        return Err(format!("no crates under `{}`", root.display()));
    }
    let mut lines = Vec::new();
    let mut text = String::new();
    let mut failed = 0usize;
    for input in &inputs {
        let started = Instant::now();
        let v = lint_crate(input);
        let _ = writeln!(
            text,
            "{} {}: {}",
            if !v.in_scope {
                "SKIP"
            } else if v.is_ok() {
                "PASS"
            } else {
                "FAIL"
            },
            v.krate,
            if v.in_scope {
                format!(
                    "{} file(s) in scope, {} finding(s)",
                    v.scopes.len(),
                    v.findings.len()
                )
            } else {
                "no cross-isa or would-be cross-isa row (outside CG5-03's scope)".to_owned()
            }
        );
        for f in &v.findings {
            let _ = writeln!(text, "  {f}");
        }
        failed += usize::from(!v.is_ok());
        lines.push(log_line(input, &v, started)?);
    }
    let _ = writeln!(
        text,
        "NOT checked: integration tests, benches and examples (escape placement only); macro-generated code; that \
         the determinism rows are right (CG5-01)."
    );
    if let Some(p) = log {
        if let Some(par) = p.parent()
            && !par.as_os_str().is_empty()
        {
            std::fs::create_dir_all(par).map_err(|e| format!("mkdir `{}`: {e}", par.display()))?;
        }
        let body: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(&p, body).map_err(|e| format!("write `{}`: {e}", p.display()))?;
    }
    let ok = failed == 0;
    let json_line = format!(
        "{{\"ok\":{ok},\"crates\":{},\"failed\":{failed},\"lines\":[{}]}}",
        inputs.len(),
        lines.join(",")
    );
    Ok(crate::emit(ok, &text, &json_line, json, out, err))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexer_blanks_strings_raw_strings_chars_and_comments() {
        let src = "let a = \".powi(3)\"; // det-ok: x\nlet b = r#\"x.ln()\"#; let c = '\"'; /* y.exp() */ z.ln();\n";
        let lx = lex(src);
        assert!(!lx.code[0].contains("powi"), "{:?}", lx.code[0]);
        assert!(is_escape(&lx.comment[0]));
        assert!(!lx.code[1].contains("x.ln"), "{:?}", lx.code[1]);
        assert!(!lx.code[1].contains("exp"), "{:?}", lx.code[1]);
        assert!(lx.code[1].contains("z.ln()"), "{:?}", lx.code[1]);
        assert!(!is_escape("/// det-ok: doc"));
        assert!(!is_escape("//! det-ok: doc"));
        assert!(!is_escape("// det-ok:"));
    }

    #[test]
    fn powi_and_libm_needles() {
        assert_eq!(powi_hits("let y = x.powi(n);"), 1);
        assert_eq!(powi_hits("let y = f64::powi(x, 2);"), 1);
        assert_eq!(
            powi_hits("expr.powi(a, b)"),
            0,
            "a two-argument builder is not the float intrinsic"
        );
        assert_eq!(
            libm_hits("a.ln() + b.acos(); det::sin(c)"),
            vec!["ln", "acos"]
        );
        assert!(libm_hits("fs_math::det::exp(x) + y.ln_1p_x()").is_empty());
        assert_eq!(libm_hits("f64::ln(x)"), vec!["ln"]);
    }
}
