//! CGR-07 over the seven FW-56, FW-58.01 and FW-60.04 files (BD-027.22, BD-027.23). The real files and the real
//! inventory: each identity is deleted, and then swapped for a synthetic one at the same count, one at a time. The lint
//! allowlists are the exception: an entry leaves only with the finding it excused. The CLI arms build scratch Git
//! repositories under `CARGO_TARGET_TMPDIR`; no case edits the checkout.

mod ratchet_support;

use std::collections::BTreeSet;
use std::path::Path;

use ratchet_support::{Tree, scratch, swap, write_tree, ws_text};
use xtask::ratchet::non_deletion::{
    Extractor, NdVerdict, check_non_deletion, check_non_deletion_with, exception_id, extract,
    parse_inventory,
};
use xtask::{check_status_fields, check_test_liveness};

const INV: &str = "registries/non_deletion.toml";
const STATEMENTS: &str = "registries/claim_statements.toml";
const TRUST: &str = "registries/trust_model.toml";
const STATUS: &str = "registries/status_fields.toml";
const LIVENESS: &str = "registries/test_liveness.toml";
const CIAAW: &str = "crates/fchem-xcheck/data/ciaaw-2024-second.tsv";
const CODATA: &str = "crates/fchem-xcheck/data/codata-2022-mu.tsv";
const SOURCES: &str = "crates/fchem-xcheck/data/SOURCES.md";
const FILES: [&str; 7] = [STATEMENTS, TRUST, STATUS, LIVENESS, CIAAW, CODATA, SOURCES];
const PRODUCERS: [&str; 2] = [
    "xtask/src/check_status_fields.rs",
    "xtask/src/check_test_liveness.rs",
];

/// The real inventory, the seven files and the two producers it names for them.
fn tree() -> Tree {
    [INV]
        .iter()
        .chain(&FILES)
        .chain(&PRODUCERS)
        .map(|p| ((*p).to_owned(), ws_text(p)))
        .collect()
}

fn with(t: &Tree, path: &str, text: String) -> Tree {
    let mut n = t.clone();
    n.insert(path.to_owned(), text);
    n
}

fn extractor(path: &str) -> Extractor {
    parse_inventory(&ws_text(INV)).expect("inventory")[path]
        .extractor
        .clone()
}

fn ids(path: &str, text: &str) -> BTreeSet<String> {
    let x = extract(&extractor(path), text).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert!(
        x.uncovered_tables.is_empty(),
        "{path}: {:?}",
        x.uncovered_tables
    );
    x.ids
}

/// True when the verdict has a finding of `rule` on `path` whose text holds `needle`.
fn finds(v: &NdVerdict, rule: &str, path: &str, needle: &str) -> bool {
    v.findings()
        .any(|f| f.rule == rule && f.subject == path && f.to_string().contains(needle))
}

fn lines_of(path: &str) -> Vec<String> {
    ws_text(path).lines().map(str::to_owned).collect()
}

fn joined(lines: &[String]) -> String {
    lines.join("\n") + "\n"
}

/// Every identity of `path`, read here without the extractor: `(id, text without it, text with it renamed)`.
fn cases(path: &str) -> Vec<(String, String, String)> {
    let lines = lines_of(path);
    let mut out = Vec::new();
    if path.ends_with(".tsv") {
        let data: Vec<usize> = (0..lines.len())
            .filter(|&i| !lines[i].starts_with('#') && !lines[i].trim().is_empty())
            .collect();
        for &i in &data[1..] {
            let cells: Vec<&str> = lines[i].split('\t').collect();
            let (id, renamed) = if path == CIAAW {
                let mut c = cells.clone();
                c[0] = "Zz";
                (format!("row:{}::{}", cells[0], cells[1]), c.join("\t"))
            } else {
                let mut c = cells.clone();
                c[1] = "Z_z";
                (format!("row:{}", cells[1]), c.join("\t"))
            };
            let (mut gone, mut swapped) = (lines.clone(), lines.clone());
            gone.remove(i);
            swapped[i] = renamed;
            out.push((id, joined(&gone), joined(&swapped)));
        }
        let names: Vec<&str> = lines[data[0]].split('\t').collect();
        for (c, name) in names.iter().enumerate() {
            let (mut gone, mut swapped) = (lines.clone(), lines.clone());
            for &i in &data {
                let mut cells: Vec<&str> = lines[i].split('\t').collect();
                cells.remove(c);
                gone[i] = cells.join("\t");
            }
            let mut header = names.clone();
            header[c] = "synthetic";
            swapped[data[0]] = header.join("\t");
            out.push((format!("column:{name}"), joined(&gone), joined(&swapped)));
        }
    } else if path.ends_with(".md") {
        let mut section = String::new();
        for (i, l) in lines.iter().enumerate() {
            let (id, renamed) = if let Some(h) = l.strip_prefix("## ").or(l.strip_prefix("# ")) {
                h.clone_into(&mut section);
                (format!("heading:{h}"), format!("{l} synthetic"))
            } else if l.starts_with("| S") {
                let tag = l.split('|').nth(1).expect("cell").trim();
                (format!("row:{section}:{tag}"), l.replacen(tag, "S99", 1))
            } else {
                continue;
            };
            let (mut gone, mut swapped) = (lines.clone(), lines.clone());
            gone.remove(i);
            swapped[i] = renamed;
            out.push((id, joined(&gone), joined(&swapped)));
        }
    } else {
        let mut uses = false;
        for (i, l) in lines.iter().enumerate() {
            if l.starts_with('[') {
                uses = l == "[uses]";
            }
            let end = (i + 1..lines.len())
                .find(|&j| lines[j].starts_with('['))
                .unwrap_or(lines.len());
            let table = ["statement", "pack", "component"]
                .into_iter()
                .find_map(|t| {
                    let key = l.strip_prefix(&format!("[{t}."))?.strip_suffix(']')?;
                    Some((format!("{t}:{key}"), format!("[{t}.{key}-synthetic]")))
                });
            let (id, range, at, renamed) = if let Some((id, renamed)) = table {
                (id, i..end, i, renamed)
            } else if l == "[[allow]]" {
                let field = |k: &str| {
                    let at = (i..end)
                        .find(|&j| lines[j].starts_with(&format!("{k} = ")))
                        .expect("field");
                    (at, lines[at].split('"').nth(1).expect("string").to_owned())
                };
                let (at, name) = field("name");
                let id = exception_id(&field("package").1, &field("file").1, &name);
                (id, i..end, at, format!("name = \"{name}_synthetic\""))
            } else if uses && let Some((key, rest)) = l.split_once(" = ") {
                let renamed = format!("{key}-synthetic = {rest}");
                (format!("uses:{key}"), i..i + 1, i, renamed)
            } else {
                continue;
            };
            let (mut gone, mut swapped) = (lines.clone(), lines.clone());
            gone.drain(range);
            swapped[at] = renamed;
            out.push((id, joined(&gone), joined(&swapped)));
        }
    }
    out
}

#[test]
fn each_file_yields_exactly_the_identities_a_second_reading_finds() {
    let mut counts = Vec::new();
    for p in FILES {
        let got = ids(p, &ws_text(p));
        let want: BTreeSet<String> = cases(p).into_iter().map(|c| c.0).collect();
        assert_eq!(got, want, "{p}");
        counts.push((p, got.len()));
    }
    let of = |p: &str, prefix: &str| {
        ids(p, &ws_text(p))
            .iter()
            .filter(|i| i.starts_with(prefix))
            .count()
    };
    assert_eq!(of(CIAAW, "row:"), 84, "elements");
    assert!(ids(CIAAW, &ws_text(CIAAW)).contains("row:U::92"));
    assert!(ids(CODATA, &ws_text(CODATA)).contains("row:M_u"));
    assert_eq!(of(SOURCES, "row:Sources:S"), 4);
    for p in FILES {
        assert!(counts.iter().any(|(q, n)| *q == p && *n > 0), "{p}");
    }
    let t = tree();
    let v = check_non_deletion(&t, &t, "base");
    assert!(
        v.is_ok(),
        "{:?}",
        v.findings().map(ToString::to_string).collect::<Vec<_>>()
    );
}

#[test]
fn deleting_or_swapping_any_one_identity_fails_and_names_it() {
    let base = tree();
    let mut planted = 0;
    for p in FILES {
        let key_columns: &[&str] = match p {
            CIAAW => &["column:symbol", "column:Z"],
            CODATA => &["column:symbol"],
            _ => &[],
        };
        for (id, gone, swapped) in cases(p) {
            // Without its key column a TSV has no identities left to compare: it is unreadable, which also fails.
            let (rule, needle) = if key_columns.contains(&id.as_str()) {
                ("cgr-07/unresolvable", "no key column".to_owned())
            } else {
                ("cgr-07/id-deleted", format!("`{id}`"))
            };
            for (arm, text) in [("deleted", gone), ("swapped", swapped)] {
                let v = check_non_deletion(&base, &with(&base, p, text), "base");
                assert!(finds(&v, rule, p, &needle), "{p}: {id} {arm}");
                if arm == "swapped" && rule == "cgr-07/id-deleted" {
                    let r = v.registries.iter().find(|r| r.path == p).expect("report");
                    assert_eq!(r.base_ids, r.now_ids, "{p}: {id} keeps the count");
                }
                planted += 1;
            }
        }
    }
    assert!(planted >= 2 * 150, "{planted} planted changes");
}

#[test]
fn reordering_entries_keeps_every_identity() {
    for p in FILES {
        let mut lines = lines_of(p);
        if p.ends_with(".toml") {
            let first = lines
                .iter()
                .position(|l| l.starts_with('['))
                .expect("a table");
            let body = lines.split_off(first);
            let mut blocks: Vec<Vec<String>> = Vec::new();
            for l in body {
                if l.starts_with('[') {
                    blocks.push(Vec::new());
                }
                blocks.last_mut().expect("block").push(l);
            }
            lines.extend(blocks.into_iter().rev().flatten());
        } else {
            // The data rows: after the TSV header, or the Markdown source table's body.
            let is_row = |l: &String| match p {
                SOURCES => l.starts_with("| S"),
                _ => !l.starts_with('#') && !l.trim().is_empty(),
            };
            let mut at: Vec<usize> = (0..lines.len()).filter(|&i| is_row(&lines[i])).collect();
            if p != SOURCES {
                at.remove(0);
            }
            let rows: Vec<String> = at.iter().rev().map(|&i| lines[i].clone()).collect();
            for (i, r) in at.into_iter().zip(rows) {
                lines[i] = r;
            }
        }
        assert_eq!(ids(p, &joined(&lines)), ids(p, &ws_text(p)), "{p}");
    }
}

#[test]
fn a_new_file_without_an_inventory_row_fails_closed() {
    let base = tree();
    for p in [
        "registries/brand_new.toml",
        "crates/fchem-xcheck/data/brand_new.tsv",
    ] {
        let v = check_non_deletion(&base, &with(&base, p, "id = \"x\"\n".into()), "base");
        assert!(finds(&v, "cgr-07/uncovered-registry", p, p), "{p}");
    }
}

#[test]
fn an_allowlist_entry_leaves_only_with_the_finding_it_excused() {
    let base = tree();
    for p in [STATUS, LIVENESS] {
        for (id, gone, _) in cases(p) {
            let now = with(&base, p, gone);
            let judged = |now: &Tree, found: Option<Result<BTreeSet<String>, String>>| {
                check_non_deletion_with(&base, now, "base", &|q| {
                    assert_eq!(q, p, "only the edited allowlist is judged");
                    found.clone()
                })
            };
            let needle = format!("`{id}`");
            let still = Some(Ok(BTreeSet::from([id.clone()])));
            for (why, found) in [("no lint", None), ("still found", still)] {
                let v = judged(&now, found);
                assert!(finds(&v, "cgr-07/id-deleted", p, &needle), "{id}: {why}");
            }
            let v = judged(&now, Some(Err("parse error".into())));
            assert!(finds(&v, "cgr-07/unresolvable", p, "parse error"), "{id}");
            assert!(finds(&v, "cgr-07/id-deleted", p, &needle), "{id}");

            let fixed = judged(&now, Some(Ok(BTreeSet::new())));
            assert!(fixed.is_ok(), "{id}: its code was fixed");
            let r = fixed
                .registries
                .iter()
                .find(|r| r.path == p)
                .expect("report");
            assert_eq!((&r.retired, r.removed.len()), (&vec![id.clone()], 0));

            // A candidate that also weakens the row's key gets no retirement.
            let row = format!("path = \"{p}\"\nextractor = \"toml-rows\"\nrows = [\"allow:");
            let weak = swap(
                &now[INV],
                &format!("{row}package+file+name\"]"),
                &format!("{row}name\"]"),
            );
            let v = judged(&with(&now, INV, weak), Some(Ok(BTreeSet::new())));
            assert!(finds(&v, "cgr-07/id-deleted", p, &needle), "{id}: weak key");
        }
    }
    // Retirement is for the two allowlists only: a lint that finds nothing excuses no other registry.
    let (id, gone, _) = cases(TRUST).remove(0);
    let v = check_non_deletion_with(&base, &with(&base, TRUST, gone), "base", &|_| {
        Some(Ok(BTreeSet::new()))
    });
    assert!(finds(&v, "cgr-07/id-deleted", TRUST, &format!("`{id}`")));
}

#[test]
fn malformed_tables_and_outlines_are_unreadable_not_empty() {
    let header = |keys: &[&str]| Extractor::TsvHeader(keys.iter().map(|k| (*k).into()).collect());
    let rows = |spec: &str| Extractor::TomlRows(vec![spec.into()]);
    for (what, ex, text) in [
        ("no header", header(&["a"]), "# only a comment\n"),
        ("repeated column", header(&["a"]), "a\ta\n1\t2\n"),
        ("missing key column", header(&["b"]), "a\n1\n"),
        ("short row", header(&["a"]), "a\tb\n1\n"),
        ("empty key cell", header(&["a"]), "a\tb\n\t2\n"),
        ("unclosed fence", Extractor::MdOutline, "# T\n```\ntext\n"),
        ("no outline", Extractor::MdOutline, "prose only\n"),
        ("absent table", rows("missing.*"), "[other]\nk = 1\n"),
        ("not a table", rows("k.*"), "k = 1\n"),
        ("missing key part", rows("t:a+b"), "[[t]]\na = \"1\"\n"),
    ] {
        assert!(extract(&ex, text).is_err(), "{what}");
    }
    let md = "# T\n| h | x |\n|---|---|\n| r | 1 |\n| r | 2 |\n```\n# not a heading\n| no | row |\n```\n#tag\n";
    assert_eq!(
        extract(&Extractor::MdOutline, md).expect("outline").ids,
        BTreeSet::from(["heading:T", "row:T:r", "row:T:r #2"].map(str::to_owned))
    );
}

fn git_in(dir: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env("GIT_AUTHOR_NAME", "xtask-test")
        .env("GIT_AUTHOR_EMAIL", "xtask-test@local")
        .env("GIT_COMMITTER_NAME", "xtask-test")
        .env("GIT_COMMITTER_EMAIL", "xtask-test@local")
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// `check-non-deletion` on `repo` against its `HEAD`: the exit code and both streams. It runs the built binary, because
/// the merge lane sets `GIT_DIR` to its own snapshot and a call inside this process would read that.
fn run(repo: &Path) -> (i32, String) {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_xtask"))
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .args(["check-non-deletion", "--workspace-root"])
        .arg(repo)
        .output()
        .expect("run xtask");
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    (out.status.code().unwrap_or(-1), text)
}

fn committed(name: &str, t: &Tree) -> std::path::PathBuf {
    let repo = scratch(name);
    git_in(&repo, &["init", "-q"]);
    write_tree(&repo, t);
    git_in(&repo, &["add", "-A"]);
    git_in(&repo, &["commit", "-q", "-m", "base"]);
    repo
}

#[test]
fn cli_fails_a_deletion_a_swap_and_a_new_file_in_a_git_repository() {
    let base = tree();
    let repo = committed("cgr07-new-registries", &base);
    let (code, text) = run(&repo);
    assert_eq!(code, 0, "an unmodified tree passes\n{text}");
    assert!(text.contains("findings=0"), "{text}");
    for p in FILES {
        let (id, gone, swapped) = cases(p).remove(0);
        for (arm, changed) in [("deleted", gone), ("swapped", swapped)] {
            std::fs::write(repo.join(p), changed).expect("write");
            let (code, text) = run(&repo);
            assert_eq!(code, 1, "{p}: {id} {arm}\n{text}");
            assert!(
                text.contains(&format!("[cgr-07/id-deleted] {p}: `{id}`")),
                "{p}: {id} {arm}\n{text}"
            );
        }
        std::fs::write(repo.join(p), &base[p]).expect("restore");
    }
    assert_eq!(run(&repo).0, 0, "every file is restored");
    std::fs::write(repo.join("registries/brand_new.toml"), "x = 1\n").expect("write");
    let (code, text) = run(&repo);
    assert_eq!(code, 1, "{text}");
    assert!(
        text.contains("[cgr-07/uncovered-registry] registries/brand_new.toml"),
        "{text}"
    );
}

/// The real lints decide, on a workspace of one package whose test asserts nothing and whose field is a settable status.
#[test]
fn cli_retires_an_allowlist_entry_only_when_the_real_lint_stops_finding_it() {
    const LIB: &str = "crates/fchem-demo/src/lib.rs";
    const TEST: &str = "crates/fchem-demo/tests/weak.rs";
    let entry = |file: &str, name: &str| {
        format!(
            "[[allow]]\npackage = \"fchem-demo\"\nfile = \"{file}\"\nname = \"{name}\"\nreason = \"fixture\"\n"
        )
    };
    let mut t: Tree = [INV, PRODUCERS[0], PRODUCERS[1]]
        .iter()
        .map(|p| ((*p).to_owned(), ws_text(p)))
        .collect();
    let mut put = |p: &str, text: String| t.insert(p.to_owned(), text);
    put(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/fchem-demo\"]\n".into(),
    );
    put(
        "crates/fchem-demo/Cargo.toml",
        "[package]\nname = \"fchem-demo\"\nversion = \"0.0.0\"\nedition = \"2021\"\n".into(),
    );
    put(LIB, "pub struct Row {\n    pub verified: bool,\n}\n".into());
    put(TEST, "#[test]\nfn weak() {\n    let _ = 1 + 1;\n}\n".into());
    put(STATUS, entry("src/lib.rs", "verified"));
    put(LIVENESS, entry("tests/weak.rs", "weak"));
    let repo = committed("cgr07-retire", &t);
    // Both entries excuse something, so the fixture tests the retirement rule and not an idle lint.
    let status = check_status_fields::load_workspace(&repo).expect("workspace");
    let status = check_status_fields::check(&status, &[]);
    assert!(status.findings.iter().any(|f| f.name == "verified"));
    let live = check_test_liveness::load_workspace(&repo).expect("workspace");
    let live = check_test_liveness::check(&live, &[]);
    assert!(live.findings.iter().any(|f| f.name == "weak"));
    assert_eq!(run(&repo).0, 0);

    let fixed_lib = "pub struct Row {\n    pub mass: u32,\n}\n";
    let fixed_test = "#[test]\nfn weak() {\n    assert_eq!(1 + 1, 2);\n}\n";
    for (p, file, name, code_path, fixed) in [
        (STATUS, "src/lib.rs", "verified", LIB, fixed_lib),
        (LIVENESS, "tests/weak.rs", "weak", TEST, fixed_test),
    ] {
        let id = exception_id("fchem-demo", file, name);
        std::fs::write(repo.join(p), "# no entries\n").expect("write");
        let (code, text) = run(&repo);
        assert_eq!(code, 1, "{p}: the code is unchanged\n{text}");
        assert!(
            text.contains(&format!("[cgr-07/id-deleted] {p}: `{id}`")),
            "{text}"
        );
        std::fs::write(repo.join(code_path), fixed).expect("write");
        let (code, text) = run(&repo);
        assert_eq!(code, 0, "{p}: the code was fixed\n{text}");
        assert!(
            text.contains(&format!("retired with the code it excused: {id}")),
            "{text}"
        );
    }
}
