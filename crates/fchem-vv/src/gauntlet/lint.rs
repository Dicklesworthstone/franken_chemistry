//! The literal-bound lint over gate tests (BD-058.03 step 3; INV-VV-02: every tolerance is read from
//! `fchem-gate-tolerances.toml`, never a literal in a test).
//!
//! Comments, string and char literals are blanked first. Then two rules fire on the remaining code:
//! - `float-comparison`: a float literal (one with a `.`, an exponent or an `f32`/`f64` suffix) that is an operand of
//!   `<`, `<=`, `>` or `>=`, the usual shape of `assert!(residual <= 1e-9)`;
//! - `registered-bound`: any numeric literal equal to a non-zero bound of a gate registered for the file.
//!
//! Green proves only that these shapes are absent; a bound smuggled through a `const` or a computed value is not
//! detected (the ratchet, CGR-05, is BD-060's).

/// Which rule fired.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LintRule {
    /// A float literal compared with `<`, `<=`, `>` or `>=`.
    FloatComparison,
    /// A literal equal to a registered gate bound.
    RegisteredBound,
}

impl LintRule {
    /// Stable slug.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            LintRule::FloatComparison => "INV-VV-02/float-comparison",
            LintRule::RegisteredBound => "INV-VV-02/registered-bound",
        }
    }
}

/// One finding: 1-based line and column, the literal, the rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintFinding {
    /// 1-based line.
    pub line: usize,
    /// 1-based column (bytes).
    pub column: usize,
    /// The literal as written.
    pub literal: String,
    /// The rule.
    pub rule: LintRule,
}

/// Replace comments, string literals and char literals with spaces, keeping newlines and byte offsets.
#[must_use]
pub fn blank_non_code(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = b.to_vec();
    let mut i = 0;
    let blank = |out: &mut Vec<u8>, from: usize, to: usize| {
        for c in &mut out[from..to] {
            if *c != b'\n' {
                *c = b' ';
            }
        }
    };
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'/') => {
                let end = b[i..]
                    .iter()
                    .position(|&c| c == b'\n')
                    .map_or(b.len(), |p| i + p);
                blank(&mut out, i, end);
                i = end;
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                let mut depth = 0usize;
                let mut j = i;
                while j < b.len() {
                    if b[j] == b'/' && b.get(j + 1) == Some(&b'*') {
                        depth += 1;
                        j += 2;
                    } else if b[j] == b'*' && b.get(j + 1) == Some(&b'/') {
                        depth -= 1;
                        j += 2;
                        if depth == 0 {
                            break;
                        }
                    } else {
                        j += 1;
                    }
                }
                blank(&mut out, i, j.min(b.len()));
                i = j;
            }
            b'r' if matches!(b.get(i + 1), Some(b'"' | b'#'))
                && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_')) =>
            {
                let hashes = b[i + 1..].iter().take_while(|&&c| c == b'#').count();
                if b.get(i + 1 + hashes) != Some(&b'"') {
                    i += 1;
                    continue;
                }
                let close: Vec<u8> = std::iter::once(b'"')
                    .chain(std::iter::repeat_n(b'#', hashes))
                    .collect();
                let body = i + 2 + hashes;
                let end = b[body..]
                    .windows(close.len())
                    .position(|w| w == close.as_slice())
                    .map_or(b.len(), |p| body + p + close.len());
                blank(&mut out, i, end);
                i = end;
            }
            b'"' => {
                let mut j = i + 1;
                while j < b.len() && b[j] != b'"' {
                    j += if b[j] == b'\\' { 2 } else { 1 };
                }
                let end = (j + 1).min(b.len());
                blank(&mut out, i, end);
                i = end;
            }
            b'\'' => {
                // A char literal ('x', '\n', '\u{..}') — not a lifetime ('a followed by no closing quote).
                let close = if b.get(i + 1) == Some(&b'\\') {
                    b[i + 2..]
                        .iter()
                        .position(|&c| c == b'\'')
                        .map(|p| i + 2 + p)
                } else if b.get(i + 2) == Some(&b'\'') {
                    Some(i + 2)
                } else {
                    None
                };
                match close {
                    Some(c) => {
                        blank(&mut out, i, c + 1);
                        i = c + 1;
                    }
                    None => i += 1,
                }
            }
            _ => i += 1,
        }
    }
    String::from_utf8(out).unwrap_or_default()
}

struct Literal {
    start: usize,
    end: usize,
    text: String,
    is_float: bool,
    value: Option<f64>,
}

fn literals(code: &str) -> Vec<Literal> {
    let b = code.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let prev_ident =
            i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_' || b[i - 1] == b'.');
        if !b[i].is_ascii_digit() || prev_ident {
            i += 1;
            continue;
        }
        let start = i;
        while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
            i += 1;
        }
        let mut is_float = false;
        if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
            is_float = true;
            i += 1;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
                i += 1;
            }
        } else if i < b.len()
            && b[i] == b'.'
            && !matches!(b.get(i + 1), Some(b'.'))
            && !b
                .get(i + 1)
                .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
        {
            // `1.` is a float literal (but not `1..2` or `1.max(..)`).
            is_float = true;
            i += 1;
        }
        if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
            let mut j = i + 1;
            if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
                j += 1;
            }
            if j < b.len() && b[j].is_ascii_digit() {
                is_float = true;
                i = j;
                while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
                    i += 1;
                }
            }
        }
        let num_end = i;
        while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
            i += 1;
        }
        let suffix = &code[num_end..i];
        if suffix == "f64" || suffix == "f32" {
            is_float = true;
        }
        let digits = code[start..num_end].replace('_', "");
        out.push(Literal {
            start,
            end: i,
            text: code[start..i].to_owned(),
            is_float,
            value: digits.parse::<f64>().ok(),
        });
    }
    out
}

fn is_comparison_before(code: &[u8], at: usize) -> bool {
    let mut j = at;
    while j > 0 && code[j - 1] == b' ' {
        j -= 1;
    }
    if j > 0 && code[j - 1] == b'-' {
        // a negative literal: look before the sign
        j -= 1;
        while j > 0 && code[j - 1] == b' ' {
            j -= 1;
        }
    }
    if j == 0 {
        return false;
    }
    match code[j - 1] {
        b'<' => j < 2 || code[j - 2] != b'<',
        b'>' => j < 2 || !matches!(code[j - 2], b'-' | b'=' | b'>'),
        b'=' => {
            j >= 2 && matches!(code[j - 2], b'<' | b'>') && (j < 3 || code[j - 3] != code[j - 2])
        }
        _ => false,
    }
}

fn is_comparison_after(code: &[u8], end: usize) -> bool {
    let mut j = end;
    while j < code.len() && code[j] == b' ' {
        j += 1;
    }
    match code.get(j) {
        Some(b'<') => code.get(j + 1) != Some(&b'<'),
        Some(b'>') => code.get(j + 1) != Some(&b'>'),
        _ => false,
    }
}

fn position(code: &str, at: usize) -> (usize, usize) {
    let before = &code[..at];
    let line = before.bytes().filter(|&c| c == b'\n').count() + 1;
    let column = at - before.rfind('\n').map_or(0, |p| p + 1) + 1;
    (line, column)
}

/// Lint one gate-test source. `bounds` are the registered bounds of the gates the file hosts (zeros are ignored).
#[must_use]
pub fn literal_bounds(source: &str, bounds: &[f64]) -> Vec<LintFinding> {
    let code = blank_non_code(source);
    let bytes = code.as_bytes();
    let mut findings = Vec::new();
    for lit in literals(&code) {
        let (line, column) = position(&code, lit.start);
        if lit.is_float
            && (is_comparison_before(bytes, lit.start) || is_comparison_after(bytes, lit.end))
        {
            findings.push(LintFinding {
                line,
                column,
                literal: lit.text.clone(),
                rule: LintRule::FloatComparison,
            });
        }
        if let Some(v) = lit.value
            && bounds.iter().any(|&b| b != 0.0 && b == v)
        {
            findings.push(LintFinding {
                line,
                column,
                literal: lit.text,
                rule: LintRule::RegisteredBound,
            });
        }
    }
    findings
}
