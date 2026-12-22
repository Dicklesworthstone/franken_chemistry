//! FW-76.08: every fchem crate that the staged command imports has a row in `routes.toml`.

mod common;

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fchem_cli::json;
use fchem_elements::codec::document_hash;
use fchem_formulation::recipe::toml::{self, Value};

/// The fchem crates through which plan §44.2 row 27 lets the command reach others.
const ROW_27_ROUTES: [&str; 2] = ["gym", "runtime"];

/// The fchem crates that row 27 lets the command use directly, for exact bookkeeping verbs whose results stay
/// `NoClaim` or `Estimated` (FW-51.12). A direct route names the crate itself.
const ROW_27_DIRECT: [&str; 5] = ["elements", "formula", "formulation", "molgraph", "polymer"];

/// The files of the modules that a source file declares with `mod name;`, without those that only its tests use.
fn modules(file: &Path, source: &str) -> Vec<PathBuf> {
    let folder = file.parent().unwrap();
    let (mut found, mut given, mut for_tests) = (Vec::new(), None, false);
    for line in source.lines().map(str::trim) {
        if let Some(path) = line.strip_prefix("#[path = \"") {
            given = Some(folder.join(path.trim_end_matches("\"]")));
        } else if line == "#[cfg(test)]" {
            for_tests = true;
        } else if !line.starts_with("#[") && !line.starts_with("//") {
            let name = line
                .strip_suffix(';')
                .and_then(|line| line.rsplit_once("mod "))
                .filter(|(before, _)| before.is_empty() || before.starts_with("pub"))
                .map(|(_, name)| name);
            let path = given.take();
            if let Some(name) = name.filter(|_| !for_tests) {
                let places = match path {
                    Some(path) => vec![path],
                    None => [folder.to_owned(), file.with_extension("")]
                        .iter()
                        .flat_map(|at| {
                            [at.join(format!("{name}.rs")), at.join(name).join("mod.rs")]
                        })
                        .filter(|path| path.is_file())
                        .collect(),
                };
                assert_eq!(places.len(), 1, "{}: mod {name}", file.display());
                found.extend(places);
            }
            for_tests = false;
        }
    }
    found
}

/// The `#[path]` lines that compile an annex example into the command. Its logic belongs in the crate's library.
fn annex_examples(source: &str) -> Vec<&str> {
    source
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("#[path") && line.contains("/examples/"))
        .filter(|line| !line.contains("/crates/"))
        .collect()
}

/// Every source file that is compiled into the command, starting from its two roots.
fn compiled() -> Vec<String> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut left = vec![src.join("lib.rs"), src.join("main.rs")];
    let mut found = BTreeMap::new();
    while let Some(file) = left.pop() {
        let file = file.canonicalize().unwrap();
        if let Entry::Vacant(slot) = found.entry(file) {
            let source = std::fs::read_to_string(slot.key()).unwrap();
            left.extend(modules(slot.key(), &source));
            slot.insert(source);
        }
    }
    found.into_values().collect()
}

/// The fchem crates that a source file names in a path, such as `fchem_vv::journey`.
fn imports(source: &str) -> BTreeSet<String> {
    let code = source
        .lines()
        .map(|line| line.split("//").next().unwrap_or(line));
    code.flat_map(|line| {
        let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
        line.match_indices("fchem_")
            .filter(move |(at, _)| !line[..*at].ends_with(word))
            .filter_map(move |(at, _)| {
                let (name, _) = line[at..].split_once("::")?;
                name.chars().all(word).then(|| name.to_owned())
            })
    })
    .filter(|name| name != "fchem_cli")
    .collect()
}

/// What is wrong with these rows for these imports.
fn problems(rows: &str, imported: &BTreeSet<String>) -> Vec<String> {
    let rows = match toml::parse(rows) {
        Ok(rows) => rows,
        Err(e) => return vec![format!("routes.toml: {e:?}")],
    };
    let mut found: Vec<String> = imported
        .iter()
        .filter(|name| !rows.contains_key(*name))
        .map(|name| format!("{name} is imported and has no row"))
        .collect();
    for (name, row) in &rows {
        if !imported.contains(name) {
            found.push(format!("{name} has a row and is not imported"));
        }
        let text = |key: &str| match row {
            Value::Table(fields) => match fields.get(key) {
                Some(Value::Str(text)) if !text.is_empty() => Some(text.as_str()),
                _ => None,
            },
            _ => None,
        };
        let direct = name
            .strip_prefix("fchem_")
            .filter(|short| ROW_27_DIRECT.contains(short));
        let decided = match text("route") {
            Some("none") => text("decision").is_some(),
            Some(route) if ROW_27_ROUTES.contains(&route) => text("from").is_some(),
            Some(route) => direct == Some(route) && text("from").is_some(),
            None => false,
        };
        if !decided || text("why").is_none() {
            found.push(format!("{name} has no usable route: {row:?}"));
        }
    }
    found
}

fn rows() -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("routes.toml")).unwrap()
}

fn all_imports() -> BTreeMap<String, usize> {
    let mut found = BTreeMap::new();
    for name in compiled().iter().flat_map(|source| imports(source)) {
        *found.entry(name).or_insert(0) += 1;
    }
    found
}

#[test]
fn every_import_has_a_route() {
    let (found, rows) = (all_imports(), rows());
    let problems = problems(&rows, &found.keys().cloned().collect());
    let digest = document_hash(rows.as_bytes()).to_hex();
    for (name, files) in &found {
        common::Line {
            bead: "FW-76.08",
            stage: "routes",
            detail: format!("\"crate\":{},\"files\":{files}", json::string(name)),
            inputs: format!("{{\"routes\":\"b3:{digest}\"}}"),
            outcome: if problems.iter().any(|p| p.starts_with(name.as_str())) {
                "FAIL"
            } else {
                "PASS"
            },
            refusal: None,
            git_rev: option_env!("FCHEM_GIT_REV"),
            elapsed_ms: 0,
        }
        .print();
    }
    assert!(problems.is_empty(), "{problems:#?}");
    // The scan must follow modules of modules: `recipe.rs` declares the file with this function.
    assert!(
        compiled()
            .iter()
            .any(|source| source.contains("fn process_route(")),
        "the files of the recipe example are not scanned"
    );
}

#[test]
fn no_annex_example_is_compiled_into_the_command() {
    for source in compiled() {
        assert_eq!(annex_examples(&source), [""; 0]);
    }
    // Planted defect: the include that the command had before its logic moved into a library.
    let old = "#[path = \"../../fchem-rung-meso/examples/recharge.rs\"]";
    let source = format!("use std::fmt;\n    {old}\nmod recharge;\n");
    assert_eq!(annex_examples(&source), [old]);
}

#[test]
fn planted_defects_are_found() {
    let rows = rows();
    let mut imported: BTreeSet<String> = all_imports().into_keys().collect();

    let new = imports("use std::fmt;\n    use fchem_arena::{Task, Verdict};\n");
    assert_eq!(new, BTreeSet::from(["fchem_arena".to_owned()]));
    imported.extend(new);
    assert_eq!(
        problems(&rows, &imported),
        ["fchem_arena is imported and has no row"]
    );
    imported.remove("fchem_arena");

    imported.remove("fchem_vv");
    assert_eq!(
        problems(&rows, &imported),
        ["fchem_vv has a row and is not imported"]
    );
    imported.insert("fchem_vv".to_owned());

    // A route row 27 does not give: a crate it does not name (claim, registry and packs are reached through gym), a
    // direct edge under another crate's name, a route without a milestone, and "none" without a deciding bead.
    for (from, to) in [
        ("route = \"runtime\"", "route = \"packs\""),
        (
            "[fchem_claim]\nroute = \"gym\"",
            "[fchem_claim]\nroute = \"claim\"",
        ),
        (
            "[fchem_registry]\nroute = \"gym\"",
            "[fchem_registry]\nroute = \"registry\"",
        ),
        (
            "[fchem_packs]\nroute = \"gym\"",
            "[fchem_packs]\nroute = \"packs\"",
        ),
        (
            "[fchem_formula]\nroute = \"formula\"",
            "[fchem_formula]\nroute = \"elements\"",
        ),
        (
            "[fchem_molgraph]\nroute = \"molgraph\"\nfrom = \"M1\"\n",
            "[fchem_molgraph]\nroute = \"molgraph\"\n",
        ),
        (
            "[fchem_claim]\nroute = \"gym\"\nfrom = \"M1\"\n",
            "[fchem_claim]\nroute = \"none\"\n",
        ),
    ] {
        assert_eq!(rows.matches(from).count(), 1, "{from}");
        let said = problems(&rows.replace(from, to), &imported);
        assert!(
            matches!(&said[..], [one] if one.contains("no usable route")),
            "{said:?}"
        );
    }

    // The order of imports, comments and longer names change nothing.
    let one = imports("use fchem_a::B;\nuse fchem_c::D;\n// use fchem_x::Y;\nlet my_fchem_z::w;");
    let other = imports("use fchem_c::D;\nuse fchem_a::B;");
    assert_eq!(one, other);
}
