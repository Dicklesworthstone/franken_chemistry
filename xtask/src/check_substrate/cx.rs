//! The `Cx` rules (BD-019.02; plan §42 table, §42.1, §42.2, §41.3 FD-16 row; INV-SUB-04, INV-WK-01, DR-X5-12).
//!
//! Two detectors, so neither a private `use` (invisible to rustdoc) nor a re-export under another name (invisible to a
//! token scan) can fool G-SUB-04:
//! - a std-only token scan of every first-party `.rs` file (comments and string literals blanked by
//!   [`crate::det_lints::lex`], so the rule names quoted in this file and in tests never match);
//! - rustdoc JSON (`cargo rustdoc … -- -Z unstable-options --output-format json`) of every first-party crate outside
//!   [`NAMING_ALLOWED`]: any public item whose signature resolves to a `Cx` of asupersync, `franken_kernel` or `fs_exec`.
//!   A crate whose JSON cannot be produced is refused ([`super::Rule::CxRustdocUnavailable`]), never passed.
//!
//! Rules:
//! - `cx/construction`: a construction API (`RuntimeBuilder`, `block_on`, `#[asupersync::main]`, `LabRuntime` or
//!   `LabConfig`, `Cx::for_testing*`) anywhere outside [`CONSTRUCTOR`], test code included (a test helper that mints
//!   `Cx` outside the runtime blocks merge, §42.7; route it through `fchem_runtime::lab`).
//! - `cx/naming`: the identifier `Cx` in a crate outside [`NAMING_ALLOWED`] (every L1 crate and rung kernel is
//!   Cx-free; they take `&mut dyn Checkpoint` and `KernelBudget`). A crate under [`WORKER_DIR`] is exempt [U]: INV-WK-01
//!   makes `fs_exec::Cx` its context; its rustdoc arm still refuses an asupersync or `franken_kernel` `Cx`.
//! - `cx/for-testing`: `Cx::for_testing*` in [`CONSTRUCTOR`] outside `#[cfg(test)]` and outside a test target
//!   (`tests/`, `benches/`).
//! - `cx/foreign`: any `franken_kernel` path, and a direct dependency on `franken-kernel` or `asupersync-tokio-compat`.
//! - `cx/fs-exec`: `fs_exec::Cx` (directly, in a `use` group, or by glob) in a crate outside `workers/fsim-worker/`.
//! - `cx/rustdoc`: a public item naming a foreign or asupersync `Cx` in a crate outside [`NAMING_ALLOWED`].
//!
//! What green does NOT prove: that a macro-generated `Cx` is absent (never tokenised), or that a crate inside
//! [`NAMING_ALLOWED`] uses `Cx` well (only that it does not construct it, unless it is the runtime).

use std::collections::{BTreeMap, BTreeSet};

use super::{Finding, Rule, Rustdoc, SubstrateInput, WorkspaceInput};
use crate::det_lints::{Lexed, lex};
use crate::json::{JsonValue, parse_json};

/// The sole `Cx` constructor (BD-028; INV-SUB-04).
pub const CONSTRUCTOR: &str = "fchem-runtime";

/// The crates that may name `asupersync::Cx` (§42 table): runtime, fsim-client, ledger, gym, cli.
pub const NAMING_ALLOWED: &[&str] = &[
    "fchem-runtime",
    "fchem-fsim-client",
    "fchem-ledger",
    "fchem-gym",
    "fchem-cli",
];

/// Where `fs_exec::Cx` may appear (INV-WK-01).
pub const WORKER_DIR: &str = "workers/fsim-worker/";

/// The crates whose `Cx` the rules police.
pub const CX_CRATES: &[&str] = &["asupersync", "franken_kernel", "fs_exec"];

/// One token of blanked code with its 1-based line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tok {
    pub text: String,
    pub line: usize,
}

/// Tokenise blanked code lines: identifiers, numbers, `::`, and single punctuation characters.
#[must_use]
pub fn tokens(code: &[String]) -> Vec<Tok> {
    let mut out = Vec::new();
    for (n, line) in code.iter().enumerate() {
        let ch: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < ch.len() {
            let c = ch[i];
            if c.is_whitespace() {
                i += 1;
            } else if c.is_alphanumeric() || c == '_' {
                let start = i;
                while i < ch.len() && (ch[i].is_alphanumeric() || ch[i] == '_') {
                    i += 1;
                }
                out.push(Tok {
                    text: ch[start..i].iter().collect(),
                    line: n + 1,
                });
            } else if c == ':' && ch.get(i + 1) == Some(&':') {
                out.push(Tok {
                    text: "::".to_owned(),
                    line: n + 1,
                });
                i += 2;
            } else {
                out.push(Tok {
                    text: c.to_string(),
                    line: n + 1,
                });
                i += 1;
            }
        }
    }
    out
}

/// The 1-based lines inside `#[cfg(test)]` items (the attribute's line through the item's closing brace or `;`).
#[must_use]
pub fn cfg_test_lines(lx: &Lexed) -> BTreeSet<usize> {
    let toks = tokens(&lx.code);
    let mut out = BTreeSet::new();
    let t = |i: usize| toks.get(i).map_or("", |t| t.text.as_str());
    let mut i = 0;
    while i < toks.len() {
        let is_attr = t(i) == "#"
            && t(i + 1) == "["
            && t(i + 2) == "cfg"
            && t(i + 3) == "("
            && t(i + 4) == "test"
            && t(i + 5) == ")"
            && t(i + 6) == "]";
        if !is_attr {
            i += 1;
            continue;
        }
        let start_line = toks[i].line;
        let mut j = i + 7;
        while j < toks.len() && t(j) != "{" && t(j) != ";" {
            j += 1;
        }
        let mut end_line = toks.get(j).map_or(start_line, |t| t.line);
        if t(j) == "{" {
            let mut depth = 0i64;
            while j < toks.len() {
                match t(j) {
                    "{" => depth += 1,
                    "}" => {
                        depth -= 1;
                        if depth == 0 {
                            end_line = toks[j].line;
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            if depth != 0 {
                end_line = toks.last().map_or(start_line, |t| t.line);
            }
        }
        out.extend(start_line..=end_line);
        i += 7;
    }
    out
}

fn construction_at(toks: &[Tok], i: usize) -> Option<String> {
    let t = |k: usize| toks.get(k).map_or("", |t| t.text.as_str());
    match t(i) {
        "RuntimeBuilder" | "block_on" | "LabRuntime" | "LabConfig" => Some(format!("`{}`", t(i))),
        "asupersync" if t(i + 1) == "::" && t(i + 2) == "main" => {
            Some("`asupersync::main`".to_owned())
        }
        "Cx" if t(i + 1) == "::" && t(i + 2).starts_with("for_testing") => {
            Some(format!("`Cx::{}`", t(i + 2)))
        }
        _ => None,
    }
}

/// Whether `toks[i]` (`fs_exec`) reaches `Cx`: `fs_exec::Cx`, `fs_exec::{…Cx…}`, `fs_exec::*` or `fs_exec::{…*…}`.
fn fs_exec_cx(toks: &[Tok], i: usize) -> bool {
    let t = |k: usize| toks.get(k).map_or("", |t| t.text.as_str());
    if t(i) != "fs_exec" || t(i + 1) != "::" {
        return false;
    }
    match t(i + 2) {
        "Cx" | "*" => true,
        "{" => {
            let mut depth = 0i64;
            let mut k = i + 2;
            while k < toks.len() {
                match t(k) {
                    "{" => depth += 1,
                    "}" => {
                        depth -= 1;
                        if depth == 0 {
                            return false;
                        }
                    }
                    "Cx" | "*" => return true,
                    _ => {}
                }
                k += 1;
            }
            true
        }
        _ => {
            // A module path such as `fs_exec::cx::Cx`: scan the rest of the path.
            let mut k = i + 2;
            while t(k).chars().all(|c| c.is_alphanumeric() || c == '_') && !t(k).is_empty() {
                if t(k) == "Cx" {
                    return true;
                }
                if t(k + 1) != "::" {
                    return false;
                }
                if t(k + 2) == "*" || t(k + 2) == "{" {
                    return fs_exec_cx_group(toks, k + 2);
                }
                k += 2;
            }
            false
        }
    }
}

fn fs_exec_cx_group(toks: &[Tok], at: usize) -> bool {
    let t = |k: usize| toks.get(k).map_or("", |t| t.text.as_str());
    if t(at) == "*" {
        return true;
    }
    let mut depth = 0i64;
    for k in at..toks.len() {
        match t(k) {
            "{" => depth += 1,
            "}" => {
                depth -= 1;
                if depth == 0 {
                    return false;
                }
            }
            "Cx" | "*" => return true,
            _ => {}
        }
    }
    true
}

/// Whether a crate directory lies under [`WORKER_DIR`].
#[must_use]
pub fn in_worker_dir(repo_root: &str, dir: &str) -> bool {
    format!("{dir}/").starts_with(&format!("{}/{WORKER_DIR}", repo_root.trim_end_matches('/')))
}

/// The `Cx` token findings of one crate's files.
#[must_use]
pub fn scan_crate(
    ws: &str,
    krate: &str,
    dir: &str,
    repo_root: &str,
    files: &[crate::det_lints::SourceFile],
) -> Vec<Finding> {
    let mut seen: BTreeSet<(Rule, String, usize)> = BTreeSet::new();
    let mut out = Vec::new();
    let in_worker = in_worker_dir(repo_root, dir);
    // [U] INV-WK-01 makes `fs_exec::Cx` the worker's context, so the §42 naming set (the main workspace's asupersync
    // `Cx`) does not bind a crate under `workers/fsim-worker/`; construction, `franken_kernel` and the rustdoc arm's
    // asupersync `Cx` still do (fail-closed until BD-016 fixes the worker's own rules).
    let naming_allowed = NAMING_ALLOWED.contains(&krate) || in_worker;
    for f in files {
        let lx = lex(&f.text);
        let toks = tokens(&lx.code);
        let test_lines = cfg_test_lines(&lx);
        let test_target = f.rel.starts_with("tests/") || f.rel.starts_with("benches/");
        let mut push = |rule: Rule, line: usize, detail: String| {
            if seen.insert((rule, f.rel.clone(), line)) {
                out.push(Finding::new(
                    rule,
                    ws,
                    Some(krate),
                    Some(format!("{}:{line}", f.rel)),
                    detail,
                ));
            }
        };
        for (i, tok) in toks.iter().enumerate() {
            if let Some(what) = construction_at(&toks, i) {
                if krate != CONSTRUCTOR {
                    push(
                        Rule::CxConstruction,
                        tok.line,
                        format!(
                            "{what} outside `{CONSTRUCTOR}`, the sole `Cx` constructor (INV-SUB-04; §42.2)"
                        ),
                    );
                } else if what.starts_with("`Cx::for_testing")
                    && !test_target
                    && !test_lines.contains(&tok.line)
                {
                    push(
                        Rule::CxForTesting,
                        tok.line,
                        format!(
                            "{what} outside `#[cfg(test)]` and outside a test target (§42.1: test-gated)"
                        ),
                    );
                }
            }
            if tok.text == "Cx" && !naming_allowed {
                push(
                    Rule::CxNaming,
                    tok.line,
                    format!(
                        "`Cx` named in `{krate}`, outside the crates that may name it ({}); L1 crates and rung kernels \
                         take `&mut dyn Checkpoint` and `KernelBudget`",
                        NAMING_ALLOWED.join(", ")
                    ),
                );
            }
            if tok.text == "franken_kernel" {
                push(
                    Rule::CxForeign,
                    tok.line,
                    "a `franken_kernel` path: `franken_kernel::Cx` appears nowhere (§42.2; FD-16 row)".to_owned(),
                );
            }
            if !in_worker && fs_exec_cx(&toks, i) {
                push(
                    Rule::CxFsExec,
                    tok.line,
                    format!("`fs_exec::Cx` outside `{WORKER_DIR}` (INV-WK-01)"),
                );
            }
        }
    }
    out
}

/// The items of a rustdoc JSON document (format v57+) whose signatures resolve to a `Cx` of [`CX_CRATES`]:
/// `(description, "file:line")`.
///
/// # Errors
/// JSON that is not a rustdoc crate document.
pub fn rustdoc_cx_items(text: &str) -> Result<Vec<(String, String)>, String> {
    rustdoc_cx_items_except(text, &[])
}

/// [`rustdoc_cx_items`] ignoring the `Cx` of the crates in `except` (`fs_exec` for a worker crate).
///
/// # Errors
/// JSON that is not a rustdoc crate document.
pub fn rustdoc_cx_items_except(
    text: &str,
    except: &[&str],
) -> Result<Vec<(String, String)>, String> {
    let root_v = parse_json(text).map_err(|e| format!("unreadable JSON ({e})"))?;
    let root = root_v.as_object().ok_or("root is not an object")?;
    let index = root
        .get("index")
        .and_then(JsonValue::as_object)
        .ok_or("no `index` object")?;
    let paths = root
        .get("paths")
        .and_then(JsonValue::as_object)
        .ok_or("no `paths` object")?;
    let path_of = |v: &JsonValue| -> Option<Vec<String>> {
        v.as_object()?
            .get("path")?
            .as_array()?
            .iter()
            .map(|s| s.as_str().map(str::to_owned))
            .collect()
    };
    let cx_path = |p: &[String]| {
        p.len() >= 2
            && CX_CRATES.contains(&p[0].as_str())
            && !except.contains(&p[0].as_str())
            && p.last().is_some_and(|l| l == "Cx")
    };
    let cx_ids: BTreeMap<String, String> = paths
        .iter()
        .filter_map(|(id, v)| {
            path_of(v)
                .filter(|p| cx_path(p))
                .map(|p| (id.clone(), p.join("::")))
        })
        .collect();
    let mut out = Vec::new();
    for item in index.values() {
        let Some(o) = item.as_object() else { continue };
        if o.get("crate_id").and_then(JsonValue::as_u64) != Some(0) {
            continue;
        }
        let Some(inner) = o.get("inner") else {
            continue;
        };
        let mut hits = BTreeSet::new();
        walk(inner, &cx_ids, except, &mut hits);
        if hits.is_empty() {
            continue;
        }
        let name = o
            .get("name")
            .and_then(JsonValue::as_str)
            .unwrap_or("<unnamed>");
        let kind = inner
            .as_object()
            .and_then(|m| m.keys().next().cloned())
            .unwrap_or_default();
        let at = o.get("span").and_then(JsonValue::as_object).map_or_else(
            || "<no span>".to_owned(),
            |s| {
                let file = s.get("filename").and_then(JsonValue::as_str).unwrap_or("?");
                let line = s
                    .get("begin")
                    .and_then(JsonValue::as_array)
                    .and_then(|b| b.first())
                    .and_then(JsonValue::as_u64)
                    .unwrap_or(0);
                format!("{file}:{line}")
            },
        );
        out.push((
            format!(
                "{kind} `{name}` names {}",
                hits.into_iter().collect::<Vec<_>>().join(", ")
            ),
            at,
        ));
    }
    Ok(out)
}

fn walk(
    v: &JsonValue,
    cx_ids: &BTreeMap<String, String>,
    except: &[&str],
    hits: &mut BTreeSet<String>,
) {
    match v {
        JsonValue::Array(a) => a.iter().for_each(|x| walk(x, cx_ids, except, hits)),
        JsonValue::Object(o) => {
            if let Some(JsonValue::Number(id)) = o.get("id")
                && let Some(p) = cx_ids.get(id)
            {
                hits.insert(format!("`{p}`"));
            }
            if let Some(src) = o.get("source").and_then(JsonValue::as_str) {
                let first = src.split("::").next().unwrap_or("");
                if CX_CRATES.contains(&first) && !except.contains(&first) {
                    let glob = matches!(o.get("is_glob"), Some(JsonValue::Bool(true)));
                    if src.ends_with("::Cx") || glob {
                        hits.insert(format!("`use {src}{}`", if glob { "::*" } else { "" }));
                    }
                }
            }
            o.values().for_each(|x| walk(x, cx_ids, except, hits));
        }
        _ => {}
    }
}

/// Every `Cx` finding for one workspace.
#[must_use]
pub fn check(input: &SubstrateInput, ws: &WorkspaceInput) -> Vec<Finding> {
    let mut out = Vec::new();
    for c in &ws.crates {
        out.extend(scan_crate(
            &ws.name,
            &c.input.name,
            &c.dir,
            &input.repo_root,
            &c.input.files,
        ));
        if let Some(m) = ws.meta.member(&c.input.name) {
            for e in ws.meta.edges.get(&m.id).map_or(&[][..], Vec::as_slice) {
                let dep = ws.meta.packages.get(&e.pkg).map_or("", |p| p.name.as_str());
                if dep == "franken-kernel" || dep == "asupersync-tokio-compat" {
                    out.push(Finding::new(
                        Rule::CxForeign,
                        &ws.name,
                        Some(&c.input.name),
                        Some("Cargo.toml".to_owned()),
                        format!("a direct dependency on `{dep}` (never `franken_kernel::Cx` or the tokio compat; FD-16)"),
                    ));
                }
            }
        }
        if NAMING_ALLOWED.contains(&c.input.name.as_str()) {
            continue;
        }
        match ws.rustdoc.get(&c.input.name) {
            None | Some(Rustdoc::Unavailable(_)) => {
                let why = match ws.rustdoc.get(&c.input.name) {
                    Some(Rustdoc::Unavailable(w)) => w.clone(),
                    _ => "not produced".to_owned(),
                };
                out.push(Finding::new(
                    Rule::CxRustdocUnavailable,
                    &ws.name,
                    Some(&c.input.name),
                    None,
                    format!("rustdoc JSON unavailable ({why}): the type-level `Cx` arm cannot run, so the crate is refused"),
                ));
            }
            Some(Rustdoc::Json(text)) => match rustdoc_cx_items_except(
                text,
                if in_worker_dir(&input.repo_root, &c.dir) {
                    &["fs_exec"]
                } else {
                    &[]
                },
            ) {
                Ok(items) => {
                    for (item, at) in items {
                        out.push(Finding::new(
                            Rule::CxRustdoc,
                            &ws.name,
                            Some(&c.input.name),
                            Some(at),
                            item,
                        ));
                    }
                }
                Err(e) => out.push(Finding::new(
                    Rule::CxRustdocUnavailable,
                    &ws.name,
                    Some(&c.input.name),
                    None,
                    format!("unreadable rustdoc JSON ({e}): refused"),
                )),
            },
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::det_lints::SourceFile;

    fn scan(krate: &str, dir: &str, rel: &str, src: &str) -> Vec<(Rule, String)> {
        let files = vec![SourceFile {
            rel: rel.to_owned(),
            text: src.to_owned(),
        }];
        scan_crate("main", krate, dir, "/repo", &files)
            .into_iter()
            .map(|f| (f.rule, f.at.unwrap_or_default()))
            .collect()
    }

    #[test]
    fn each_construction_api_fails_outside_the_runtime_and_passes_inside_it() {
        for (src, line) in [
            (
                "fn a() {\n    let rt = RuntimeBuilder::new().build();\n}\n",
                2,
            ),
            ("fn a(rt: &R) {\n    rt.block_on(async {});\n}\n", 2),
            ("#[asupersync::main]\nasync fn main() {}\n", 1),
            (
                "fn a() {\n    let lab = LabRuntime::new(LabConfig::new(7));\n}\n",
                2,
            ),
        ] {
            let hits = scan("fchem-vv", "/repo/crates/fchem-vv", "src/lib.rs", src);
            assert!(
                hits.contains(&(Rule::CxConstruction, format!("src/lib.rs:{line}"))),
                "{src}: {hits:?}"
            );
            let inside = scan(
                CONSTRUCTOR,
                "/repo/crates/fchem-runtime",
                "src/enter.rs",
                src,
            );
            assert!(
                inside.iter().all(|(r, _)| *r != Rule::CxConstruction),
                "{src}: {inside:?}"
            );
        }
        // A test helper outside the runtime is a construction too (§42.7 failure table).
        let helper = scan(
            "fchem-vv",
            "/repo/crates/fchem-vv",
            "tests/helper.rs",
            "fn m() { let _ = Cx::for_testing(); }\n",
        );
        assert!(
            helper.iter().any(|(r, _)| *r == Rule::CxConstruction),
            "{helper:?}"
        );
        // Quoted or commented API names are not code.
        let quoted = scan(
            "fchem-vv",
            "/repo/crates/fchem-vv",
            "src/lib.rs",
            "// RuntimeBuilder::new()\nconst S: &str = \"rt.block_on(x)\";\n/* LabRuntime */\n",
        );
        assert!(quoted.is_empty(), "{quoted:?}");
    }

    #[test]
    fn naming_for_testing_foreign_and_fs_exec_rules_both_ways() {
        let rung = scan(
            "fchem-rung-network",
            "/repo/crates/fchem-rung-network",
            "src/lib.rs",
            "use asupersync::Cx;\n",
        );
        assert_eq!(rung, vec![(Rule::CxNaming, "src/lib.rs:1".to_owned())]);
        let honest_rung = scan(
            "fchem-rung-network",
            "/repo/crates/fchem-rung-network",
            "src/lib.rs",
            "pub fn run(cp: &mut dyn fchem_runtime::Checkpoint, b: fchem_runtime::KernelBudget) {}\n",
        );
        assert!(honest_rung.is_empty(), "{honest_rung:?}");
        let allowed = scan(
            "fchem-ledger",
            "/repo/crates/fchem-ledger",
            "src/lib.rs",
            "use asupersync::Cx;\n",
        );
        assert!(allowed.is_empty(), "{allowed:?}");

        let leaked = scan(
            CONSTRUCTOR,
            "/repo/crates/fchem-runtime",
            "src/lab.rs",
            "pub fn mint() -> X { Cx::for_testing() }\n",
        );
        assert_eq!(
            leaked,
            vec![(Rule::CxForTesting, "src/lab.rs:1".to_owned())]
        );
        let gated = scan(
            CONSTRUCTOR,
            "/repo/crates/fchem-runtime",
            "src/lab.rs",
            "pub fn a() {}\n#[cfg(test)]\nmod tests {\n    fn m() { let _ = Cx::for_testing_with_io(); }\n}\n",
        );
        assert!(gated.is_empty(), "{gated:?}");
        let test_target = scan(
            CONSTRUCTOR,
            "/repo/crates/fchem-runtime",
            "tests/lab.rs",
            "fn m() { Cx::for_testing(); }\n",
        );
        assert!(test_target.is_empty(), "{test_target:?}");

        let fk = scan(
            "fchem-ledger",
            "/repo/crates/fchem-ledger",
            "src/lib.rs",
            "use franken_kernel::Cx;\n",
        );
        assert_eq!(fk, vec![(Rule::CxForeign, "src/lib.rs:1".to_owned())]);

        for src in [
            "use fs_exec::Cx;\n",
            "use fs_exec::{\n    Budget,\n    Cx,\n};\n",
            "use fs_exec::*;\n",
            "fn f(c: &fs_exec::cx::Cx) {}\n",
        ] {
            let main_crate = scan(
                "fchem-fsim-client",
                "/repo/crates/fchem-fsim-client",
                "src/lib.rs",
                src,
            );
            assert!(
                main_crate.iter().any(|(r, _)| *r == Rule::CxFsExec),
                "{src}: {main_crate:?}"
            );
            let worker = scan(
                "fchem-fsim-client",
                "/repo/workers/fsim-worker/crates/fchem-fsim-worker",
                "src/lib.rs",
                src,
            );
            assert!(
                worker.iter().all(|(r, _)| *r != Rule::CxFsExec),
                "{src}: {worker:?}"
            );
        }
        let other = scan(
            "fchem-fsim-client",
            "/repo/crates/fchem-fsim-client",
            "src/lib.rs",
            "use fs_exec::Budget;\n",
        );
        assert!(other.is_empty(), "{other:?}");
    }

    const DOC: &str = r#"{"root":0,"format_version":61,"index":{
        "1":{"id":1,"crate_id":0,"name":"run","span":{"filename":"src/lib.rs","begin":[4,1],"end":[4,9]},
             "inner":{"function":{"sig":{"inputs":[["cx",{"borrowed_ref":{"type":{"resolved_path":{"path":"Cx","id":7,"args":null}}}}]]}}}},
        "2":{"id":2,"crate_id":0,"name":"Budget","span":{"filename":"src/lib.rs","begin":[9,1]},
             "inner":{"struct":{"kind":"unit"}},"links":{"Cx":7}},
        "3":{"id":3,"crate_id":0,"name":"Context","span":{"filename":"src/lib.rs","begin":[12,1]},
             "inner":{"use":{"source":"franken_kernel::Cx","name":"Context","id":8,"is_glob":false}}},
        "4":{"id":4,"crate_id":5,"name":"Cx","inner":{"struct":{"kind":"unit"}}}},
      "paths":{"7":{"crate_id":5,"path":["asupersync","cx","Cx"],"kind":"struct"},
               "8":{"crate_id":6,"path":["franken_kernel","Cx"],"kind":"struct"},
               "9":{"crate_id":5,"path":["asupersync","Budget"],"kind":"struct"}}}"#;

    #[test]
    fn rustdoc_arm_finds_cx_in_signatures_and_reexports_but_not_in_doc_links() {
        let items = rustdoc_cx_items(DOC).expect("parse");
        assert_eq!(items.len(), 2, "{items:?}");
        assert!(
            items[0]
                .0
                .contains("function `run` names `asupersync::cx::Cx`")
                && items[0].1 == "src/lib.rs:4"
        );
        assert!(
            items[1].0.contains("use `Context`") && items[1].0.contains("franken_kernel"),
            "{items:?}"
        );
        let clean = DOC
            .replace("\"id\":7,\"args\"", "\"id\":9,\"args\"")
            .replace("franken_kernel::Cx", "crate::Other")
            .replace("\"id\":8,", "\"id\":null,");
        assert!(rustdoc_cx_items(&clean).expect("parse").is_empty());
        assert!(rustdoc_cx_items("{\"index\":{}}").is_err());
    }
}
