//! The CGR-03 literal rule (BD-023.01; plan §48.10 CGR-03, §7.3; ADR-004): no positive `Color::Verified` or
//! `Color::Validated` construction in an `fchem-*` package's `src/` outside `fchem-admit` and test code.
//!
//! **Positive literal** (the bead's [U] default): an expression that constructs the variant, as opposed to a pattern
//! that matches it. Patterns are the `let` / `if let` / `while let` / `let … else` binding before its `=`, a `match`
//! arm before its `=>` (guards and bodies are expressions), the pattern argument of `matches!` (and
//! `assert_matches!` / `debug_assert_matches!`) before any guard, and a `for` binding before `in`. Everything else is
//! an expression: initialisers, arm bodies, closure bodies, function arguments, `const`/`static` values and
//! `macro_rules!` transcribers. `use` items and attributes are neither.
//!
//! **Names.** The variant is reached as `<colour>::Verified` / `<colour>::Validated` where `<colour>` is `Color` or an
//! alias any scanned file introduces (`use …::Color as C`, `type C = …::Color`), as `<qualified>>::Validated`, or as
//! a bare name a `use …::Color::{Verified, Validated as V}` or `use …::Color::*` imports, followed by `{`. Aliases are
//! collected across every scanned package, so a re-export in one crate is seen in another. Raw identifiers
//! (`r#Validated`) are unwrapped by the tokeniser.
//!
//! The verdict keys on the package name, never the directory. What green does NOT prove: colour minted by a macro
//! expansion, `include!`, a build script or generated code (never seen), through a deserialiser, or through an alias
//! the upstream crate itself exports.

use std::collections::{BTreeMap, BTreeSet};

use super::lex::{Group, Kind, Tree};
use super::source::{
    PackageSource, parse_package, split_commas, starts_with_inner_test_cfg, test_only_files,
    test_ranges,
};

/// The one package allowed to construct a positive colour (ADR-004: the only `AdmissionVerifier`).
pub const ADMIT_PACKAGE: &str = "fchem-admit";

/// The positive variants.
pub const POSITIVE: [&str; 2] = ["Verified", "Validated"];

const MATCHES_MACROS: [&str; 3] = ["matches", "assert_matches", "debug_assert_matches"];

/// One positive construction found.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct LiteralHit {
    /// The file, relative to the package directory.
    pub file: String,
    /// 1-based line.
    pub line: usize,
    /// `Verified` or `Validated`.
    pub variant: String,
    /// How it was written (`Color::Validated`, `C::Verified`, a bare `Validated`).
    pub written: String,
}

/// A file the tokeniser refused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Untokenisable {
    /// The file, relative to the package directory.
    pub file: String,
    /// 1-based line (0 when the file is not UTF-8).
    pub line: usize,
    /// Why.
    pub detail: String,
}

/// One package's literal-rule verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiteralVerdict {
    /// The package.
    pub package: String,
    /// True for `fchem-admit` (exempt; still tokenised).
    pub exempt: bool,
    /// Files scanned as production.
    pub production_files: Vec<String>,
    /// Files skipped as test code.
    pub test_files: Vec<String>,
    /// Positive constructions in production code.
    pub hits: Vec<LiteralHit>,
    /// Files the tokeniser refused (the rule fails closed on each).
    pub refused: Vec<Untokenisable>,
}

impl LiteralVerdict {
    /// True when nothing was found and nothing was refused.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.hits.is_empty() && self.refused.is_empty()
    }
}

/// The names that reach `Color` and its positive variants.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Aliases {
    /// Names bound to `Color` (always holds `Color`).
    pub colour: BTreeSet<String>,
    /// Bare names bound to a positive variant, with the variant.
    pub variants: BTreeMap<String, String>,
}

// ---------------------------------------------------------------------------------------------------------------
// Alias collection.
// ---------------------------------------------------------------------------------------------------------------

/// `(path, rename, glob)` leaves of a use tree.
fn use_leaves(
    trees: &[Tree],
    prefix: &[String],
    out: &mut Vec<(Vec<String>, Option<String>, bool)>,
) {
    for part in split_commas(trees) {
        let mut path = prefix.to_vec();
        let mut i = 0;
        let mut done = false;
        while i < part.len() {
            let t = &part[i];
            if let Some(name) = t.ident() {
                if name == "as" {
                    let rename = part.get(i + 1).and_then(Tree::ident).map(str::to_owned);
                    out.push((path.clone(), rename, false));
                    done = true;
                    break;
                }
                if name != "self" {
                    path.push(name.to_owned());
                }
            } else if t.is_punct("*") {
                out.push((path.clone(), None, true));
                done = true;
                break;
            } else if let Some(g) = t.group('{') {
                use_leaves(&g.trees, &path, out);
                done = true;
                break;
            }
            i += 1;
        }
        if !done && !path.is_empty() {
            out.push((path, None, false));
        }
    }
}

fn collect_in(seq: &[Tree], a: &mut Aliases) -> bool {
    let mut changed = false;
    let mut i = 0;
    while i < seq.len() {
        if seq[i].is_ident("use") {
            let end = (i..seq.len())
                .find(|&k| seq[k].is_punct(";"))
                .unwrap_or(seq.len());
            let mut leaves = Vec::new();
            use_leaves(&seq[i + 1..end], &[], &mut leaves);
            for (path, rename, glob) in leaves {
                let last = path.last().cloned().unwrap_or_default();
                if glob {
                    if a.colour.contains(&last) {
                        for v in POSITIVE {
                            changed |= a.variants.insert(v.to_owned(), v.to_owned()).is_none();
                        }
                    }
                    continue;
                }
                if a.colour.contains(&last) {
                    changed |= a.colour.insert(rename.unwrap_or(last));
                } else if path.len() >= 2
                    && POSITIVE.contains(&last.as_str())
                    && a.colour.contains(&path[path.len() - 2])
                {
                    let name = rename.unwrap_or_else(|| last.clone());
                    changed |= a.variants.insert(name, last).is_none();
                }
            }
            i = end;
            continue;
        }
        if seq[i].is_ident("type")
            && let Some(name) = seq.get(i + 1).and_then(Tree::ident)
        {
            let end = (i..seq.len())
                .find(|&k| seq[k].is_punct(";"))
                .unwrap_or(seq.len());
            if let Some(eq) = (i..end).find(|&k| seq[k].is_punct("=")) {
                // The aliased path's last segment before any generic arguments.
                let target = seq[eq + 1..end]
                    .iter()
                    .take_while(|t| !t.is_punct("<"))
                    .filter_map(Tree::ident)
                    .last();
                if target.is_some_and(|t| a.colour.contains(t)) {
                    changed |= a.colour.insert(name.to_owned());
                }
            }
            i = end;
            continue;
        }
        if let Tree::Group(g) = &seq[i] {
            changed |= collect_in(&g.trees, a);
        }
        i += 1;
    }
    changed
}

/// Collect aliases over every parsed file of every package, to a fixed point.
#[must_use]
pub fn collect_aliases<'a>(files: impl IntoIterator<Item = &'a [Tree]> + Clone) -> Aliases {
    let mut a = Aliases::default();
    a.colour.insert("Color".to_owned());
    for _ in 0..16 {
        let mut changed = false;
        for f in files.clone() {
            changed |= collect_in(f, &mut a);
        }
        if !changed {
            break;
        }
    }
    a
}

// ---------------------------------------------------------------------------------------------------------------
// Expression versus pattern.
// ---------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ctx {
    Expr,
    Pattern,
    Skip,
    Test,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Special {
    Arms,
    Matches,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Block {
    Expr,
    Arms,
    Matches,
}

struct Scan<'a> {
    aliases: &'a Aliases,
    hits: Vec<(usize, String, String)>,
}

fn mark(ctx: &mut [Ctx], from: usize, to: usize, c: Ctx) {
    for x in ctx.iter_mut().take(to).skip(from) {
        if *x != Ctx::Test {
            *x = c;
        }
    }
}

fn find(seq: &[Tree], from: usize, to: usize, pred: impl Fn(&Tree) -> bool) -> Option<usize> {
    (from..to).find(|&k| pred(&seq[k]))
}

/// Mark the pattern, skipped and special parts of an expression slice `[lo, hi)`.
fn classify(
    seq: &[Tree],
    lo: usize,
    hi: usize,
    ctx: &mut [Ctx],
    special: &mut BTreeMap<usize, Special>,
) {
    let mut i = lo;
    while i < hi {
        if ctx[i] == Ctx::Test {
            i += 1;
            continue;
        }
        let t = &seq[i];
        if t.is_punct("#") {
            let attr = if seq.get(i + 1).is_some_and(|n| n.is_punct("!")) {
                i + 2
            } else {
                i + 1
            };
            if attr < hi && seq[attr].group('[').is_some() {
                mark(ctx, i, attr + 1, Ctx::Skip);
                i = attr + 1;
                continue;
            }
        }
        if t.is_ident("use") {
            let end = find(seq, i, hi, |t| t.is_punct(";")).map_or(hi, |k| k + 1);
            mark(ctx, i, end, Ctx::Skip);
            i = end;
            continue;
        }
        if t.is_ident("let") {
            let end = find(seq, i + 1, hi, |t| t.is_punct("=") || t.is_punct(";")).unwrap_or(hi);
            mark(ctx, i + 1, end, Ctx::Pattern);
            i = end;
            continue;
        }
        if t.is_ident("for") && !seq.get(i + 1).is_some_and(|n| n.is_punct("<")) {
            let stop = find(seq, i + 1, hi, |t| {
                t.group('{').is_some() || t.is_punct(";")
            })
            .unwrap_or(hi);
            if let Some(k) = find(seq, i + 1, stop, |t| t.is_ident("in")) {
                mark(ctx, i + 1, k, Ctx::Pattern);
                i = k + 1;
                continue;
            }
        }
        if t.is_ident("match")
            && let Some(k) = find(seq, i + 1, hi, |t| t.group('{').is_some())
        {
            special.insert(k, Special::Arms);
        }
        if let Some(name) = t.ident()
            && MATCHES_MACROS.contains(&name)
            && seq.get(i + 1).is_some_and(|n| n.is_punct("!"))
            && i + 2 < hi
            && matches!(seq[i + 2], Tree::Group(_))
        {
            special.insert(i + 2, Special::Matches);
            i += 3;
            continue;
        }
        i += 1;
    }
}

/// The end (exclusive) of a block-like expression starting at `i` (`if`, `match`, `loop`, `while`, `for`,
/// `unsafe`, `async`, a labelled loop, or a bare block).
fn block_like_end(seq: &[Tree], mut i: usize) -> usize {
    let n = seq.len();
    if matches!(&seq[i], Tree::Leaf(t) if t.kind == Kind::Lifetime) {
        i += 2;
    }
    if seq.get(i).and_then(|t| t.group('{')).is_some() {
        return i + 1;
    }
    if seq.get(i).is_some_and(|t| t.is_ident("if")) {
        loop {
            let Some(k) = find(seq, i + 1, n, |t| t.group('{').is_some()) else {
                return n;
            };
            let j = k + 1;
            if seq.get(j).is_some_and(|t| t.is_ident("else")) {
                if seq.get(j + 1).is_some_and(|t| t.is_ident("if")) {
                    i = j + 1;
                    continue;
                }
                if seq.get(j + 1).and_then(|t| t.group('{')).is_some() {
                    return j + 2;
                }
                return j + 1;
            }
            return j;
        }
    }
    find(seq, i + 1, n, |t| t.group('{').is_some()).map_or(n, |k| k + 1)
}

fn is_block_like_start(seq: &[Tree], i: usize) -> bool {
    let t = &seq[i];
    if t.group('{').is_some() {
        return true;
    }
    if matches!(t, Tree::Leaf(tok) if tok.kind == Kind::Lifetime)
        && seq.get(i + 1).is_some_and(|n| n.is_punct(":"))
    {
        return true;
    }
    ["if", "match", "loop", "while", "for", "unsafe", "async"]
        .iter()
        .any(|k| t.is_ident(k))
}

/// The end (exclusive, before any separating comma) of the arm body starting at `i`.
fn arm_body_end(seq: &[Tree], i: usize) -> usize {
    let n = seq.len();
    let to_comma = |from: usize| find(seq, from, n, |t| t.is_punct(",")).unwrap_or(n);
    if i >= n {
        return n;
    }
    if is_block_like_start(seq, i) {
        let j = block_like_end(seq, i);
        if seq
            .get(j)
            .is_some_and(|t| t.is_punct(".") || t.is_punct("?"))
        {
            return to_comma(j);
        }
        return j;
    }
    to_comma(i)
}

fn classify_arms(seq: &[Tree], ctx: &mut [Ctx], special: &mut BTreeMap<usize, Special>) {
    let n = seq.len();
    let mut i = 0;
    while i < n {
        while i + 1 < n && seq[i].is_punct("#") && seq[i + 1].group('[').is_some() {
            mark(ctx, i, i + 2, Ctx::Skip);
            i += 2;
        }
        let start = i;
        while i < n && !seq[i].is_punct("=>") && !seq[i].is_ident("if") {
            i += 1;
        }
        mark(ctx, start, i, Ctx::Pattern);
        if i < n && seq[i].is_ident("if") {
            let g = i;
            while i < n && !seq[i].is_punct("=>") {
                i += 1;
            }
            classify(seq, g, i, ctx, special);
        }
        if i >= n {
            break;
        }
        i += 1;
        let end = arm_body_end(seq, i);
        classify(seq, i, end, ctx, special);
        i = end;
        if i < n && seq[i].is_punct(",") {
            i += 1;
        }
    }
}

fn classify_matches(seq: &[Tree], ctx: &mut [Ctx], special: &mut BTreeMap<usize, Special>) {
    let n = seq.len();
    let Some(comma) = find(seq, 0, n, |t| t.is_punct(",")) else {
        classify(seq, 0, n, ctx, special);
        return;
    };
    classify(seq, 0, comma, ctx, special);
    let guard = find(seq, comma + 1, n, |t| t.is_ident("if")).unwrap_or(n);
    mark(ctx, comma + 1, guard, Ctx::Pattern);
    classify(seq, guard, n, ctx, special);
}

impl Scan<'_> {
    fn check_leaf(&mut self, seq: &[Tree], i: usize) {
        let Tree::Leaf(tok) = &seq[i] else { return };
        if tok.kind != Kind::Ident {
            return;
        }
        if POSITIVE.contains(&tok.text.as_str()) && i >= 2 && seq[i - 1].is_punct("::") {
            let prev = &seq[i - 2];
            let via = match prev.ident() {
                Some(p) if self.aliases.colour.contains(p) => Some(p.to_owned()),
                _ if prev.is_punct(">") => Some("<…>".to_owned()),
                _ => None,
            };
            if let Some(p) = via {
                self.hits
                    .push((tok.line, tok.text.clone(), format!("{p}::{}", tok.text)));
                return;
            }
        }
        if let Some(variant) = self.aliases.variants.get(&tok.text)
            && seq.get(i + 1).and_then(|n| n.group('{')).is_some()
        {
            self.hits.push((
                tok.line,
                variant.clone(),
                format!("bare `{}` (imported variant)", tok.text),
            ));
        }
    }

    fn block(&mut self, seq: &[Tree], kind: Block) {
        if starts_with_inner_test_cfg(seq) {
            return;
        }
        let n = seq.len();
        let mut ctx = vec![Ctx::Expr; n];
        for (s, e) in test_ranges(seq) {
            for c in ctx.iter_mut().take(e.min(n)).skip(s) {
                *c = Ctx::Test;
            }
        }
        let mut special = BTreeMap::new();
        match kind {
            Block::Expr => classify(seq, 0, n, &mut ctx, &mut special),
            Block::Arms => classify_arms(seq, &mut ctx, &mut special),
            Block::Matches => classify_matches(seq, &mut ctx, &mut special),
        }
        for i in 0..n {
            if ctx[i] != Ctx::Expr {
                continue;
            }
            match &seq[i] {
                Tree::Leaf(_) => self.check_leaf(seq, i),
                Tree::Group(Group { trees, .. }) => {
                    let k = match special.get(&i) {
                        Some(Special::Arms) => Block::Arms,
                        Some(Special::Matches) => Block::Matches,
                        None => Block::Expr,
                    };
                    self.block(trees, k);
                }
            }
        }
    }
}

/// The positive constructions in one file's production code: `(line, variant, written)`.
#[must_use]
pub fn scan_trees(trees: &[Tree], aliases: &Aliases) -> Vec<(usize, String, String)> {
    let mut s = Scan {
        aliases,
        hits: Vec::new(),
    };
    s.block(trees, Block::Expr);
    s.hits.sort();
    s.hits
}

/// Run the literal rule over packages (aliases are collected across all of them).
#[must_use]
pub fn check_literals(packages: &[PackageSource]) -> Vec<LiteralVerdict> {
    let parsed: Vec<_> = packages.iter().map(parse_package).collect();
    let all_trees: Vec<&[Tree]> = parsed
        .iter()
        .flat_map(|(_, trees, _)| trees.values().map(Vec::as_slice))
        .collect();
    let aliases = collect_aliases(all_trees.iter().copied());
    let mut out = Vec::new();
    for (pkg, (texts, trees, refusals)) in packages.iter().zip(&parsed) {
        let exempt = pkg.package == ADMIT_PACKAGE;
        let test_files = test_only_files(texts, trees);
        let mut v = LiteralVerdict {
            package: pkg.package.clone(),
            exempt,
            production_files: Vec::new(),
            test_files: test_files.iter().cloned().collect(),
            hits: Vec::new(),
            refused: refusals
                .iter()
                .map(|(file, line, detail)| Untokenisable {
                    file: file.clone(),
                    line: *line,
                    detail: detail.clone(),
                })
                .collect(),
        };
        for (rel, t) in trees {
            if test_files.contains(rel) {
                continue;
            }
            v.production_files.push(rel.clone());
            if exempt {
                continue;
            }
            for (line, variant, written) in scan_trees(t, &aliases) {
                v.hits.push(LiteralHit {
                    file: rel.clone(),
                    line,
                    variant,
                    written,
                });
            }
        }
        v.hits.sort();
        v.refused.sort();
        out.push(v);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_color::lex::parse;

    fn hits(src: &str) -> Vec<(usize, String)> {
        let trees = parse(src).expect("tokenises");
        let a = collect_aliases([trees.as_slice()]);
        scan_trees(&trees, &a)
            .into_iter()
            .map(|(l, v, _)| (l, v))
            .collect()
    }

    #[test]
    fn patterns_read_and_expressions_construct() {
        let src = "fn f(c: &Color) -> &str {
    match c {
        Color::Verified { .. } => \"v\",
        Some(x @ (Color::Validated { .. } | Color::Verified { .. })) if ok(Color::Verified { lo: 1.0, hi: 2.0 }) => \"g\",
        _ => { let y = Color::Validated { regime: r(), dataset: d() }; \"b\" }
    }
}
fn g(c: Color) -> Color {
    if let Color::Verified { lo, hi } = c { return c; }
    let Color::Validated { .. } = c else { return Color::Verified { lo: 0.0, hi: 1.0 } };
    assert!(matches!(c, Color::Validated { .. } if c.ok()));
    while let Some(Color::Verified { .. }) = it.next() {}
    c
}
";
        assert_eq!(
            hits(src),
            vec![
                (4, "Verified".to_owned()),
                (5, "Validated".to_owned()),
                (10, "Verified".to_owned())
            ]
        );
    }

    #[test]
    fn arm_bodies_without_commas_end_at_their_block() {
        let src = "fn f(c: Color, k: u8) -> Color {
    match k {
        0 => if a { b } else { c }
        Color::Verified { .. } => c,
        1 => match c { Color::Validated { .. } => Color::Verified { lo: 1.0, hi: 1.0 }, o => o },
        _ => c,
    }
}
";
        assert_eq!(hits(src), vec![(5, "Verified".to_owned())]);
    }

    #[test]
    fn aliases_imports_and_qualified_paths_are_seen() {
        let src = "use fs_evidence::Color as C;
use fs_evidence::{Color::{Validated as V}, other};
type Col = fs_evidence::Color;
fn a() -> C { C::Validated { regime: r(), dataset: d() } }
fn b() -> Col { Col::Verified { lo: 1.0, hi: 2.0 } }
fn c() -> C { V { regime: r(), dataset: d() } }
fn d() -> C { <C>::r#Validated { regime: r(), dataset: d() } }
fn e(x: C) -> bool { matches!(x, V { .. }) }
";
        assert_eq!(
            hits(src),
            vec![
                (4, "Validated".to_owned()),
                (5, "Verified".to_owned()),
                (6, "Validated".to_owned()),
                (7, "Validated".to_owned()),
            ]
        );
    }

    #[test]
    fn test_items_attributes_strings_and_uses_are_not_constructions() {
        let src = "use fs_evidence::Color::Verified as _V;
#[doc = \"Color::Validated { }\"]
const S: &str = \"Color::Verified { lo: 1.0, hi: 2.0 }\"; // Color::Validated { }
#[cfg(test)]
fn t() -> Color { Color::Verified { lo: 1.0, hi: 2.0 } }
#[cfg(any(test, feature = \"x\"))]
fn leak() -> Color { Color::Validated { regime: r(), dataset: d() } }
";
        assert_eq!(hits(src), vec![(7, "Validated".to_owned())]);
    }
}
