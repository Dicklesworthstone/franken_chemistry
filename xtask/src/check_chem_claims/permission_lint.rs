//! INV-CLM-70's `xtask` lint arm (BD-450.07; plan §6.9): no first-party code compares, minimizes or maximizes over
//! permissions. `check-chem-claims` runs it over the same first-party sources as INV-CLM-08's grep and reports each
//! hit as an `inv-clm-70` finding.
//!
//! A hit is a code line (comments and string or char literal contents blanked, so prose and test fixtures never hit)
//! that names `UsePermission` and applies an ordering to it: `min`, `max`, `cmp`, `partial_cmp`, `clamp`, `min_by*`,
//! `max_by*`, a sort, an ordered collection keyed by it, a comparison operator, or an integer cast (an ordering through
//! the discriminant); or an `Ord`/`PartialOrd` derive or impl on the `UsePermission` type itself [U: patterns, the
//! bead's default: `min`, `max`, `cmp`, `partial_cmp` and comparison operators applied to a `UsePermission` value].
//!
//! What a clean run does NOT prove: the lint is textual and line-local, so an ordering over a variable whose line
//! never names the type is invisible to it. `fchem-claim`'s compile-time guard (`assert_unordered!` on
//! `UsePermission`, with its `compile_fail` doctests) covers every typed comparison; an integer cast of such a
//! variable is the residue neither sees.

/// The permission kind label's type name (`fchem_claim::permission::UsePermission`).
pub const TYPE: &str = "UsePermission";

/// Orderings applied on a line that names [`TYPE`].
const ORDERINGS: [&str; 32] = [
    ".min(",
    ".max(",
    ".cmp(",
    ".partial_cmp(",
    ".clamp(",
    "cmp::min",
    "cmp::max",
    "min_by",
    "max_by",
    ".sort(",
    ".sort_unstable(",
    ".sort_by",
    "BTreeSet<UsePermission",
    "BTreeMap<UsePermission",
    "BinaryHeap<UsePermission",
    " < ",
    " > ",
    " <= ",
    " >= ",
    " as u8",
    " as u16",
    " as u32",
    " as u64",
    " as u128",
    " as usize",
    " as i8",
    " as i16",
    " as i32",
    " as i64",
    " as i128",
    " as isize",
    " as f64",
];

/// `text` with comments and the contents of string, raw-string and char literals blanked (newlines kept, so line
/// numbers are the source's).
#[must_use]
pub fn code_only(text: &str) -> String {
    let b: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    while i < b.len() {
        let c = b[i];
        let next = b.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && next == Some('*') {
            let mut depth = 1;
            i += 2;
            while i < b.len() && depth > 0 {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                } else {
                    if b[i] == '\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
            continue;
        }
        let raw_start = c == 'r'
            && matches!(next, Some('"' | '#'))
            && (i == 0 || !ident(b[i - 1]) || b[i - 1] == 'b');
        if raw_start {
            let mut j = i + 1;
            let mut hashes = 0;
            while b.get(j) == Some(&'#') {
                hashes += 1;
                j += 1;
            }
            if b.get(j) == Some(&'"') {
                j += 1;
                loop {
                    match b.get(j) {
                        None => break,
                        Some('"') if (1..=hashes).all(|k| b.get(j + k) == Some(&'#')) => {
                            j += 1 + hashes;
                            break;
                        }
                        Some('\n') => {
                            out.push('\n');
                            j += 1;
                        }
                        Some(_) => j += 1,
                    }
                }
                out.push_str("\"\"");
                i = j;
                continue;
            }
        }
        if c == '"' {
            i += 1;
            while i < b.len() {
                match b[i] {
                    '\\' => i += 2,
                    '"' => {
                        i += 1;
                        break;
                    }
                    '\n' => {
                        out.push('\n');
                        i += 1;
                    }
                    _ => i += 1,
                }
            }
            out.push_str("\"\"");
            continue;
        }
        if c == '\'' {
            // A char literal ('x', '\n', '\'', '"'), else a lifetime or label.
            if next == Some('\\') {
                let mut j = i + 2;
                while j < b.len() && b[j] != '\'' && b[j] != '\n' {
                    j += 1;
                }
                out.push_str("' '");
                i = j + 1;
                continue;
            }
            if b.get(i + 2) == Some(&'\'') {
                out.push_str("' '");
                i += 3;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

fn tokens(line: &str) -> impl Iterator<Item = &str> {
    line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|t| !t.is_empty())
}

fn names_type(line: &str) -> bool {
    tokens(line).any(|t| t == TYPE)
}

/// The hits in one file: `(line, pattern, code text)`.
#[must_use]
pub fn lint_text(text: &str) -> Vec<(usize, String, String)> {
    let code = code_only(text);
    let lines: Vec<&str> = code.lines().collect();
    let mut out = Vec::new();
    for (n, line) in lines.iter().enumerate() {
        if !names_type(line) {
            continue;
        }
        let has_ordering_trait = tokens(line).any(|t| t == "Ord" || t == "PartialOrd");
        let declares = tokens(line)
            .collect::<Vec<_>>()
            .windows(2)
            .any(|w| matches!(w[0], "enum" | "struct") && w[1] == TYPE);
        if declares {
            // The attributes directly above the declaration.
            for attr in lines[..n]
                .iter()
                .rev()
                .map(|l| l.trim())
                .take_while(|l| l.starts_with("#[") || l.is_empty())
            {
                if attr.contains("derive(") && tokens(attr).any(|t| t == "Ord" || t == "PartialOrd")
                {
                    out.push((n + 1, "derive-ordering".to_owned(), attr.to_owned()));
                }
            }
        }
        if tokens(line).any(|t| t == "impl") && has_ordering_trait {
            out.push((n + 1, "impl-ordering".to_owned(), line.trim().to_owned()));
            continue;
        }
        if let Some(pattern) = ORDERINGS.iter().find(|p| line.contains(*p)) {
            out.push((n + 1, (*pattern).trim().to_owned(), line.trim().to_owned()));
        }
    }
    out
}

/// The hits over first-party sources (`(path, text)` pairs, as `floor::first_party_sources` reads them):
/// `(path, line, "pattern: code")`.
#[must_use]
pub fn lint_sources(files: &[(String, String)]) -> Vec<(String, usize, String)> {
    let mut out = Vec::new();
    for (path, text) in files {
        for (line, pattern, code) in lint_text(text) {
            out.push((path.clone(), line, format!("{pattern}: {code}")));
        }
    }
    out
}

/// Whether any source declares the type (the scan is not vacuous).
#[must_use]
pub fn declares_type(files: &[(String, String)]) -> bool {
    files.iter().any(|(_, text)| {
        code_only(text).lines().any(|l| {
            tokens(l)
                .collect::<Vec<_>>()
                .windows(2)
                .any(|w| w[0] == "enum" && w[1] == TYPE)
        })
    })
}
