//! Package sources for `check-color`: loading `src/` keyed on the package name, the module tree, and test-only code
//! (BD-023.01; plan §48.10 CGR-03: "outside `fchem-admit` … and tests").
//!
//! Test code is (a) a file reached from the crate roots only through a test-only module declaration
//! (`#[cfg(test)] mod x;`, inherited by its descendants), (b) a file or inline module whose first item is an inner
//! `#![cfg(test)]`, and (c) an item carrying an outer test-only `cfg` attribute. A `cfg` predicate is test-only when it
//! implies `test`: `test`, `all(…, test, …)`, or `any(p, q, …)` with every arm test-only. `any(test, feature = "x")`
//! is production. A file no root reaches is production (fail-closed), and so is an attributed construct whose extent
//! the scan cannot delimit (an attribute on an expression, a field or a match arm).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::lex::{Group, Tree, parse};

/// One first-party source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Path relative to the package directory, `/`-separated (`src/claim/mod.rs`).
    pub rel: String,
    /// The text, or why it could not be read as UTF-8.
    pub text: Result<String, String>,
}

/// One package's `src/` tree, keyed on its package name (never its directory).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageSource {
    /// The package name from `cargo metadata`.
    pub package: String,
    /// Its `src/**/*.rs` files, sorted.
    pub files: Vec<SourceFile>,
}

impl PackageSource {
    /// An in-memory package (tests and fixtures).
    #[must_use]
    pub fn new(package: &str, files: &[(&str, &str)]) -> PackageSource {
        PackageSource {
            package: package.to_owned(),
            files: files
                .iter()
                .map(|(rel, text)| SourceFile {
                    rel: (*rel).to_owned(),
                    text: Ok((*text).to_owned()),
                })
                .collect(),
        }
    }
}

fn walk(dir: &Path, base: &Path, out: &mut Vec<SourceFile>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("read `{}`: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.starts_with('.') {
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
            let bytes = std::fs::read(&p).map_err(|e| format!("read `{}`: {e}", p.display()))?;
            let text = String::from_utf8(bytes).map_err(|e| format!("not UTF-8: {e}"));
            out.push(SourceFile { rel, text });
        }
    }
    Ok(())
}

/// Read `<dir>/src/**/*.rs` for package `package`.
///
/// # Errors
/// An unreadable directory or file (a non-UTF-8 file is kept, as an untokenisable file).
pub fn load_package(package: &str, dir: &Path) -> Result<PackageSource, String> {
    let mut files = Vec::new();
    let src = dir.join("src");
    if src.is_dir() {
        walk(&src, dir, &mut files)?;
    }
    Ok(PackageSource {
        package: package.to_owned(),
        files,
    })
}

// ---------------------------------------------------------------------------------------------------------------
// `cfg` predicates and attributes.
// ---------------------------------------------------------------------------------------------------------------

/// Split a sequence at its top-level commas.
pub(crate) fn split_commas(trees: &[Tree]) -> Vec<&[Tree]> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, t) in trees.iter().enumerate() {
        if t.is_punct(",") {
            out.push(&trees[start..i]);
            start = i + 1;
        }
    }
    if start < trees.len() {
        out.push(&trees[start..]);
    }
    out
}

/// True when a `cfg` predicate implies `test`.
#[must_use]
pub fn implies_test(pred: &[Tree]) -> bool {
    match pred {
        [t] => t.is_ident("test"),
        [op, Tree::Group(g)] if g.delim == '(' => {
            let args = split_commas(&g.trees);
            if op.is_ident("all") {
                args.iter().any(|a| implies_test(a))
            } else if op.is_ident("any") {
                !args.is_empty() && args.iter().all(|a| implies_test(a))
            } else {
                false
            }
        }
        _ => false,
    }
}

/// True when an attribute body (`[...]`'s contents) is a test-only `cfg`.
#[must_use]
pub fn is_test_cfg(attr: &Group) -> bool {
    match attr.trees.as_slice() {
        [name, Tree::Group(g)] if name.is_ident("cfg") && g.delim == '(' => implies_test(&g.trees),
        _ => false,
    }
}

/// The string value of `#[path = "…"]`, if this attribute is one. The tokeniser drops literal contents, so the value
/// is read back from the source line.
fn path_attr(attr: &Group, lines: &[&str]) -> Option<String> {
    match attr.trees.as_slice() {
        [name, eq, _lit] if name.is_ident("path") && eq.is_punct("=") => {
            let line = lines.get(attr.line.checked_sub(1)?)?;
            let at = line.find("path")?;
            let rest = &line[at..];
            let open = rest.find('"')?;
            let close = rest[open + 1..].find('"')?;
            Some(rest[open + 1..open + 1 + close].to_owned())
        }
        _ => None,
    }
}

/// True when the sequence starts with an inner `#![cfg(test)]` (after any other inner attributes).
#[must_use]
pub fn starts_with_inner_test_cfg(trees: &[Tree]) -> bool {
    let mut i = 0;
    while i + 2 < trees.len() && trees[i].is_punct("#") && trees[i + 1].is_punct("!") {
        if let Some(g) = trees[i + 2].group('[') {
            if is_test_cfg(g) {
                return true;
            }
            i += 3;
        } else {
            break;
        }
    }
    false
}

// ---------------------------------------------------------------------------------------------------------------
// In-sequence test regions.
// ---------------------------------------------------------------------------------------------------------------

/// Skip item qualifiers and the optional ABI after `extern`, leaving `const` items intact.
pub(crate) fn skip_qualifiers(seq: &[Tree], mut i: usize) -> usize {
    loop {
        match seq.get(i) {
            Some(t) if t.is_ident("unsafe") || t.is_ident("async") || t.is_ident("default") => {
                i += 1
            }
            Some(t) if t.is_ident("extern") => {
                i += 1;
                if seq.get(i).is_some_and(
                    |t| matches!(t, Tree::Leaf(tok) if tok.kind == super::lex::Kind::Literal),
                ) {
                    i += 1;
                }
            }
            Some(t)
                if t.is_ident("const")
                    && seq.get(i + 1).is_some_and(|n| {
                        n.is_ident("fn")
                            || n.is_ident("unsafe")
                            || n.is_ident("async")
                            || n.is_ident("extern")
                    }) =>
            {
                i += 1;
            }
            _ => break,
        }
    }
    i
}

/// The index after the attributed item starting at `i` (after its attributes), or `None` when the scan cannot
/// delimit it (then nothing is exempt).
fn item_end(seq: &[Tree], mut i: usize) -> Option<usize> {
    // Further outer attributes.
    while i + 1 < seq.len() && seq[i].is_punct("#") && seq[i + 1].group('[').is_some() {
        i += 2;
    }
    if seq.get(i).is_some_and(|t| t.is_ident("pub")) {
        i += 1;
        if seq.get(i).and_then(|t| t.group('(')).is_some() {
            i += 1;
        }
    }
    i = skip_qualifiers(seq, i);
    let kw = seq.get(i)?.ident()?;
    let to_semicolon = |from: usize| {
        (from..seq.len())
            .find(|&k| seq[k].is_punct(";"))
            .map(|k| k + 1)
    };
    let to_block = |from: usize| {
        (from..seq.len())
            .find(|&k| seq[k].is_punct(";") || seq[k].group('{').is_some())
            .map(|k| k + 1)
    };
    match kw {
        "mod" | "fn" | "impl" | "trait" | "struct" | "enum" | "union" => to_block(i + 1),
        "const" | "static" | "use" | "type" | "let" | "crate" => to_semicolon(i + 1),
        "macro_rules" => {
            let k = (i + 1..seq.len()).find(|&k| matches!(seq[k], Tree::Group(_)))?;
            if seq[k].group('{').is_some() {
                Some(k + 1)
            } else {
                to_semicolon(k + 1)
            }
        }
        _ => None,
    }
}

/// `[start, end)` index ranges of `seq` that are test-only items.
#[must_use]
pub fn test_ranges(seq: &[Tree]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < seq.len() {
        if seq[i].is_punct("#")
            && let Some(attr) = seq[i + 1].group('[')
            && is_test_cfg(attr)
            && let Some(end) = item_end(seq, i + 2)
        {
            out.push((i, end));
            i = end;
            continue;
        }
        i += 1;
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// The module tree.
// ---------------------------------------------------------------------------------------------------------------

#[derive(Debug)]
struct ModDecl {
    name: String,
    test: bool,
    path: Option<String>,
    inline: Vec<String>,
}

fn mod_decls(
    seq: &[Tree],
    lines: &[&str],
    inline: &[String],
    inherited: bool,
    out: &mut Vec<ModDecl>,
) {
    let mut attrs: Vec<&Group> = Vec::new();
    let mut i = 0;
    while i < seq.len() {
        let t = &seq[i];
        if t.is_punct("#") && seq.get(i + 1).and_then(|n| n.group('[')).is_some() {
            if let Some(Tree::Group(g)) = seq.get(i + 1) {
                attrs.push(g);
            }
            i += 2;
            continue;
        }
        if t.is_punct("#") && seq.get(i + 1).is_some_and(|n| n.is_punct("!")) {
            i += 3;
            continue;
        }
        if t.is_ident("pub") {
            i += 1;
            if seq.get(i).and_then(|n| n.group('(')).is_some() {
                i += 1;
            }
            continue;
        }
        if t.is_ident("mod")
            && let Some(name) = seq.get(i + 1).and_then(Tree::ident)
        {
            let test = inherited || attrs.iter().any(|a| is_test_cfg(a));
            match seq.get(i + 2) {
                Some(n) if n.is_punct(";") => out.push(ModDecl {
                    name: name.to_owned(),
                    test,
                    path: attrs.iter().find_map(|a| path_attr(a, lines)),
                    inline: inline.to_vec(),
                }),
                Some(Tree::Group(g)) if g.delim == '{' => {
                    let mut nested = inline.to_vec();
                    nested.push(name.to_owned());
                    let test = test || starts_with_inner_test_cfg(&g.trees);
                    mod_decls(&g.trees, lines, &nested, test, out);
                }
                _ => {}
            }
            attrs.clear();
            i += 3;
            continue;
        }
        attrs.clear();
        i += 1;
    }
}

fn normalize(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for p in path.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(p),
        }
    }
    parts.join("/")
}

fn is_bin_root(rel: &str) -> bool {
    let Some(rest) = rel.strip_prefix("src/bin/") else {
        return false;
    };
    let parts: Vec<&str> = rest.split('/').collect();
    matches!(parts.as_slice(), [f] if f.ends_with(".rs"))
        || matches!(parts.as_slice(), [_, "main.rs"])
}

fn is_root(rel: &str) -> bool {
    rel == "src/lib.rs" || rel == "src/main.rs" || is_bin_root(rel)
}

fn child_paths(file: &str, decl: &ModDecl) -> Vec<String> {
    let (dir, base) = file.rsplit_once('/').unwrap_or(("", file));
    let mod_rs = is_root(file) || base == "mod.rs";
    let own = if mod_rs {
        dir.to_owned()
    } else {
        format!("{dir}/{}", base.trim_end_matches(".rs"))
    };
    let mut d = own.clone();
    for seg in &decl.inline {
        d = format!("{d}/{seg}");
    }
    match &decl.path {
        Some(p) if decl.inline.is_empty() => vec![normalize(&format!("{dir}/{p}"))],
        Some(p) => vec![normalize(&format!("{d}/{p}"))],
        None => vec![
            normalize(&format!("{d}/{}.rs", decl.name)),
            normalize(&format!("{d}/{}/mod.rs", decl.name)),
        ],
    }
}

/// The files of a package reached from its roots only through test-only module declarations, or opening with
/// `#![cfg(test)]`. `parsed` maps each tokenisable file to its trees.
#[must_use]
pub fn test_only_files(
    texts: &BTreeMap<String, String>,
    parsed: &BTreeMap<String, Vec<Tree>>,
) -> BTreeSet<String> {
    let mut prod: BTreeSet<String> = BTreeSet::new();
    let mut test: BTreeSet<String> = BTreeSet::new();
    let mut work: Vec<(String, bool)> = parsed
        .keys()
        .filter(|r| is_root(r))
        .map(|r| (r.clone(), false))
        .collect();
    while let Some((rel, t)) = work.pop() {
        let Some(trees) = parsed.get(&rel) else {
            continue;
        };
        let t = t || starts_with_inner_test_cfg(trees);
        let seen = if t { &mut test } else { &mut prod };
        if !seen.insert(rel.clone()) {
            continue;
        }
        let lines: Vec<&str> = texts
            .get(&rel)
            .map(|s| s.lines().collect())
            .unwrap_or_default();
        let mut decls = Vec::new();
        mod_decls(trees, &lines, &[], t, &mut decls);
        for d in &decls {
            if let Some(child) = child_paths(&rel, d)
                .into_iter()
                .find(|c| parsed.contains_key(c))
            {
                work.push((child, d.test));
            }
        }
    }
    let mut out: BTreeSet<String> = test.difference(&prod).cloned().collect();
    // A file that opens with `#![cfg(test)]` is test code wherever it is reached from (or if it is reached from
    // nowhere).
    for (rel, trees) in parsed {
        if starts_with_inner_test_cfg(trees) {
            out.insert(rel.clone());
        }
    }
    out
}

/// A tokenised package: `(texts, trees, refusals)` where a refusal is `(rel, line, detail)`.
pub type ParsedPackage = (
    BTreeMap<String, String>,
    BTreeMap<String, Vec<Tree>>,
    Vec<(String, usize, String)>,
);

/// Tokenise every readable file of a package.
#[must_use]
pub fn parse_package(pkg: &PackageSource) -> ParsedPackage {
    parse_package_with(pkg, parse)
}

/// Preserve the same refusal and file handling for lints that need string tokens.
pub(crate) fn parse_package_with(
    pkg: &PackageSource,
    parse: fn(&str) -> Result<Vec<Tree>, super::lex::LexError>,
) -> ParsedPackage {
    let mut texts = BTreeMap::new();
    let mut trees = BTreeMap::new();
    let mut refusals = Vec::new();
    for f in &pkg.files {
        match &f.text {
            Err(e) => refusals.push((f.rel.clone(), 0, e.clone())),
            Ok(text) => match parse(text) {
                Ok(t) => {
                    texts.insert(f.rel.clone(), text.clone());
                    trees.insert(f.rel.clone(), t);
                }
                Err(e) => refusals.push((f.rel.clone(), e.line, e.detail)),
            },
        }
    }
    (texts, trees, refusals)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pred(src: &str) -> bool {
        let trees = parse(src).expect("tokenises");
        implies_test(&trees)
    }

    #[test]
    fn cfg_predicates_imply_test_only_when_every_branch_does() {
        assert!(pred("test"));
        assert!(pred("all(test, feature = \"x\")"));
        assert!(pred("any(test, all(test, unix))"));
        assert!(!pred("any(test, feature = \"x\")"));
        assert!(!pred("not(test)"));
        assert!(!pred("feature = \"test\""));
        assert!(!pred("debug_assertions"));
    }

    #[test]
    fn module_tree_marks_files_behind_test_declarations() {
        let files = [
            (
                "src/lib.rs",
                "pub mod a;\n#[cfg(test)]\nmod b;\n#[cfg(any(test, feature = \"f\"))] mod c;\nmod d { #[cfg(test)] mod e; }\n",
            ),
            ("src/a.rs", "#[cfg(all(test, unix))] mod inner;\n"),
            ("src/a/inner.rs", ""),
            ("src/b.rs", "mod deep;\n"),
            ("src/b/deep.rs", ""),
            ("src/c.rs", ""),
            ("src/d/e.rs", ""),
            ("src/orphan.rs", ""),
            ("src/t.rs", "#![cfg(test)]\n"),
        ];
        let pkg = PackageSource::new("p", &files);
        let (texts, trees, refusals) = parse_package(&pkg);
        assert!(refusals.is_empty());
        let t = test_only_files(&texts, &trees);
        let want: BTreeSet<String> = [
            "src/a/inner.rs",
            "src/b.rs",
            "src/b/deep.rs",
            "src/d/e.rs",
            "src/t.rs",
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
        assert_eq!(t, want);
    }

    #[test]
    fn test_ranges_cover_items_and_stop_at_their_end() {
        let src = "#[cfg(test)] use a::{b, c}; fn prod() {} #[cfg(test)] mod t { fn x() {} } #[cfg(test)] const K: u8 = { 1 }; fn after() {}";
        let trees = parse(src).expect("tokenises");
        let ranges = test_ranges(&trees);
        assert_eq!(ranges.len(), 3, "{ranges:?}");
        let covered: Vec<bool> = (0..trees.len())
            .map(|i| ranges.iter().any(|&(s, e)| s <= i && i < e))
            .collect();
        // `fn prod() {}` and `fn after() {}` stay production.
        let prod = trees.iter().position(|t| t.is_ident("prod")).expect("prod");
        let after = trees
            .iter()
            .position(|t| t.is_ident("after"))
            .expect("after");
        assert!(!covered[prod] && !covered[after]);
    }
}
