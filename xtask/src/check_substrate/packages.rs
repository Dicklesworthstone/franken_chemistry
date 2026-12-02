//! The package rules (BD-019.03; plan §41.5 `[production_gate]`, §42.7 "No tokio", §47.1, §47.5; INV-SUB-07,
//! INV-SUB-14).
//!
//! - `packages/stack-lock`: `[production_gate].forbidden_packages` is read from `franken-stack.lock` (BD-004), the one
//!   source of truth; a missing or malformed lock fails closed (no built-in copy of the list stands in for it).
//! - `packages/forbidden`: a forbidden package reached from any workspace member through the production closure
//!   (normal and build edges active on a production platform, [`super::meta::PRODUCTION_PLATFORMS`]); transitive reach
//!   is the point (§41.5). `name@ws` entries (`fs-exec@main`) apply to that workspace only. A forbidden package present
//!   in the graph only through dev edges or non-production platforms is reported as a note with its path.
//! - `packages/tree-parity` (live runs only): `cargo tree -i <pkg> --locked -e normal,build --target <triple>` must agree
//!   with the walk for every forbidden package in the graph and every production platform, so the walk is checked
//!   against the tool the plan names.
//! - `packages/direct-dep`: a first-party crate's direct normal or build dependency (any platform) must resolve to a
//!   first-party or `.deps/` path, or to a git source in a Franken suite repository the plan admits for consumption
//!   ([`FRANKEN_REPOS`], §41.3's Consume rows [U]: the FD rows of `franken-stack.lock` replace it once BD-004 lands).
//!   Dev-dependencies are oracles and stay out of scope (§47.1); xtask has none.

use std::path::Path;
use std::process::Command;

use super::meta::{
    PRODUCTION_PLATFORMS, Platform, any_edge, any_platform_production_edge, production_edge,
    target_active,
};
use super::{Finding, Rule, SubstrateInput, WorkspaceInput};
use crate::check_runtime_identity::known_path;
use crate::registry_toml::{TomlValue, parse_toml};

/// The Franken suite repositories §41.3 admits for consumption (posture Consume), under [`FRANKEN_ORG`].
pub const FRANKEN_REPOS: &[&str] = &[
    "asupersync",
    "frankensim",
    "frankensqlite",
    "frankenscipy",
    "franken_networkx",
    "frankentorch",
    "fastmcp_rust",
];

/// The suite's git host prefix.
pub const FRANKEN_ORG: &str = "git+https://github.com/Dicklesworthstone/";

/// One `forbidden_packages` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Forbidden {
    pub name: String,
    /// `Some(ws)` for a `name@ws` entry.
    pub scope: Option<String>,
}

impl Forbidden {
    /// Whether the entry applies in workspace `ws`.
    #[must_use]
    pub fn applies(&self, ws: &str) -> bool {
        self.scope.as_deref().is_none_or(|s| s == ws)
    }
}

/// The parts of `franken-stack.lock` the package rules read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackLock {
    pub forbidden: Vec<Forbidden>,
}

impl StackLock {
    /// Read the lock's text, or carry the reason it is unavailable.
    ///
    /// # Errors
    /// The lock missing or malformed.
    pub fn read(text: &Result<String, String>) -> Result<StackLock, String> {
        match text {
            Ok(t) => StackLock::parse(t),
            Err(e) => Err(e.clone()),
        }
    }

    /// Parse `franken-stack.lock` (§41.5 format).
    ///
    /// # Errors
    /// A TOML error, `schema_version` other than 1, no `[production_gate]`, or a `forbidden_packages` that is not a
    /// non-empty array of `name` / `name@<workspace>` strings.
    pub fn parse(text: &str) -> Result<StackLock, String> {
        let root = parse_toml(text).map_err(|e| format!("franken-stack.lock is malformed: {e}"))?;
        if root.get("schema_version").and_then(TomlValue::as_i64) != Some(1) {
            return Err("franken-stack.lock is malformed: `schema_version` must be 1".to_owned());
        }
        let gate = root
            .get("production_gate")
            .and_then(TomlValue::as_table)
            .ok_or("franken-stack.lock is malformed: no `[production_gate]` table")?;
        let list = gate
            .get("forbidden_packages")
            .and_then(TomlValue::as_array)
            .ok_or("franken-stack.lock is malformed: `[production_gate].forbidden_packages` is not an array")?;
        if list.is_empty() {
            return Err(
                "franken-stack.lock is malformed: `forbidden_packages` is empty".to_owned(),
            );
        }
        let mut forbidden = Vec::new();
        for v in list {
            let s = v
                .as_str()
                .ok_or("franken-stack.lock is malformed: `forbidden_packages` must hold strings")?;
            let (name, scope) = match s.split_once('@') {
                Some((n, ws)) => {
                    if known_path(ws).is_none() {
                        return Err(format!(
                            "franken-stack.lock is malformed: `{s}` scopes to unknown workspace `{ws}`"
                        ));
                    }
                    (n, Some(ws.to_owned()))
                }
                None => (s, None),
            };
            if name.is_empty()
                || !name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            {
                return Err(format!(
                    "franken-stack.lock is malformed: `{s}` is not a package name"
                ));
            }
            forbidden.push(Forbidden {
                name: name.to_owned(),
                scope,
            });
        }
        Ok(StackLock { forbidden })
    }
}

/// Whether a resolved source is a Franken suite git repository of [`FRANKEN_REPOS`].
#[must_use]
pub fn franken_source(source: &str) -> bool {
    let Some(rest) = source.strip_prefix(FRANKEN_ORG) else {
        return false;
    };
    let repo = rest
        .split(['?', '#', '/'])
        .next()
        .unwrap_or("")
        .trim_end_matches(".git");
    FRANKEN_REPOS.contains(&repo)
}

/// The forbidden-package and direct-dependency findings, and the notes, for one workspace.
#[must_use]
pub fn check(
    input: &SubstrateInput,
    ws: &WorkspaceInput,
    stack: Option<&StackLock>,
) -> (Vec<Finding>, Vec<String>) {
    let mut out = Vec::new();
    let mut notes = Vec::new();
    if let Some(stack) = stack {
        for fb in stack.forbidden.iter().filter(|f| f.applies(&ws.name)) {
            let mut reached: Vec<(String, Vec<String>)> = Vec::new();
            for m in ws.meta.members() {
                if let Some(path) = ws.meta.path_to(&m.id, &fb.name, &production_edge) {
                    reached.push((m.name.clone(), path));
                }
            }
            if let Some((_, path)) = reached.iter().min_by_key(|(_, p)| p.len()) {
                let members: Vec<&str> = reached.iter().map(|(m, _)| m.as_str()).collect();
                out.push(Finding::new(
                    Rule::Forbidden,
                    &ws.name,
                    Some(&fb.name),
                    None,
                    format!(
                        "`{}`{} is in the production closure of {} member(s) ({}): {} (INV-SUB-07; §41.5)",
                        fb.name,
                        fb.scope.as_deref().map_or_else(String::new, |s| format!(" (forbidden in `{s}`)")),
                        members.len(),
                        members.join(", "),
                        path.join(" -> ")
                    ),
                ));
            } else if !ws.meta.named(&fb.name).is_empty() {
                let via = ws
                    .meta
                    .members()
                    .iter()
                    .find_map(|m| ws.meta.path_to(&m.id, &fb.name, &any_edge))
                    .map_or_else(|| "no member reaches it".to_owned(), |p| p.join(" -> "));
                notes.push(format!(
                    "{}: `{}` is in the resolved graph but outside every production closure ({}); reached only through \
                     dev edges or non-production platforms: {via}",
                    ws.name,
                    fb.name,
                    PRODUCTION_PLATFORMS.iter().map(|p| p.triple).collect::<Vec<_>>().join(", ")
                ));
            }
        }
    }
    let root = format!("{}/", input.repo_root.trim_end_matches('/'));
    for m in ws.meta.members() {
        if !input.first_party(m.dir()) {
            continue;
        }
        for e in ws.meta.edges.get(&m.id).map_or(&[][..], Vec::as_slice) {
            if !any_platform_production_edge(e) {
                continue;
            }
            let Some(dep) = ws.meta.packages.get(&e.pkg) else {
                continue;
            };
            let ok = match dep.source.as_deref() {
                None => format!("{}/", dep.dir()).starts_with(&root),
                Some(s) => franken_source(s),
            };
            if !ok {
                out.push(Finding::new(
                    Rule::DirectDep,
                    &ws.name,
                    Some(&m.name),
                    Some("Cargo.toml".to_owned()),
                    format!(
                        "direct {} dependency `{}` is not Franken: {} (INV-SUB-14; §47.1: build it in-house or seek an \
                         allow-list ruling)",
                        e.kinds
                            .iter()
                            .map(|k| k.kind.as_deref().unwrap_or("normal"))
                            .filter(|k| *k != "dev")
                            .collect::<Vec<_>>()
                            .join("+"),
                        dep.name,
                        dep.label()
                    ),
                ));
            }
        }
    }
    (out, notes)
}

/// Whether `cargo tree -i` output (stdout) shows `name` reached.
#[must_use]
pub fn tree_reached(stdout: &str, name: &str) -> bool {
    stdout
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .is_some_and(|l| l.split_whitespace().next() == Some(name))
}

/// Whether the walk reaches `name` from any member on platform `p` over normal and build edges.
#[must_use]
pub fn walk_reached(ws: &WorkspaceInput, name: &str, p: &Platform) -> bool {
    let keep = |e: &super::meta::Edge| {
        e.kinds.iter().any(|k| {
            matches!(k.kind.as_deref(), None | Some("build"))
                && target_active(k.target.as_deref(), p)
        })
    };
    ws.meta
        .members()
        .iter()
        .any(|m| ws.meta.path_to(&m.id, name, &keep).is_some())
}

/// Live parity of the walk with `cargo tree -i` for every forbidden package present in the graph, run in `dir`.
#[must_use]
pub fn cargo_tree_parity(
    dir: &Path,
    ws: &WorkspaceInput,
    stack_text: &Result<String, String>,
) -> Vec<Finding> {
    let run = |spec: &str, triple: &str| -> Result<String, String> {
        let o = Command::new("cargo")
            .args([
                "tree",
                "-i",
                spec,
                "--locked",
                "-e",
                "normal,build",
                "--target",
                triple,
            ])
            .args(["--prefix", "none", "--charset", "ascii"])
            .current_dir(dir)
            .output()
            .map_err(|e| format!("failed to invoke `cargo tree`: {e}"))?;
        if o.status.success() {
            Ok(String::from_utf8_lossy(&o.stdout).into_owned())
        } else {
            Err(format!(
                "`cargo tree -i {spec} --target {triple}` exited {}: {}",
                o.status,
                String::from_utf8_lossy(&o.stderr).trim()
            ))
        }
    };
    tree_parity_with(ws, stack_text, &run)
}

/// [`cargo_tree_parity`] over a supplied `cargo tree -i <spec> --target <triple>` runner (stdout, or why it failed).
/// A runner failure is a finding: the cross-check could not run, so it cannot pass.
#[must_use]
pub fn tree_parity_with(
    ws: &WorkspaceInput,
    stack_text: &Result<String, String>,
    run: &dyn Fn(&str, &str) -> Result<String, String>,
) -> Vec<Finding> {
    let Ok(stack) = StackLock::read(stack_text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for fb in stack.forbidden.iter().filter(|f| f.applies(&ws.name)) {
        for pkg in ws.meta.named(&fb.name) {
            for p in &PRODUCTION_PLATFORMS {
                let spec = format!("{}@{}", pkg.name, pkg.version);
                let tree = match run(&spec, p.triple) {
                    Ok(stdout) => tree_reached(&stdout, &pkg.name),
                    Err(e) => {
                        out.push(Finding::new(
                            Rule::TreeParity,
                            &ws.name,
                            Some(&pkg.name),
                            None,
                            e,
                        ));
                        continue;
                    }
                };
                let walk = walk_reached(ws, &pkg.name, p);
                if tree != walk {
                    out.push(Finding::new(
                        Rule::TreeParity,
                        &ws.name,
                        Some(&pkg.name),
                        None,
                        format!(
                            "on {}: `cargo tree -i` says {} but the metadata walk says {}",
                            p.triple,
                            if tree { "reached" } else { "not reached" },
                            if walk { "reached" } else { "not reached" }
                        ),
                    ));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOCK: &str = "schema_version = 1\n[production_gate]\nrequired_singletons = [\"asupersync\"]\n\
        at_most_one_per_name = [\"fs-*\"]\nforbidden_packages = [\"tokio\", \"asupersync-tokio-compat\", \"async-std\", \
        \"smol\", \"rusqlite\", \"sqlx\",\n  \"fs-matdb-store\", \"fs-ledger\", \"fs-ir\", \"fs-session\", \"fs-exec@main\"]\n";

    #[test]
    fn stack_lock_parses_scoped_entries_and_fails_closed_when_missing_or_malformed() {
        let s = StackLock::parse(LOCK).expect("the §41.5 list parses");
        assert_eq!(s.forbidden.len(), 11);
        let fs_exec = s
            .forbidden
            .iter()
            .find(|f| f.name == "fs-exec")
            .expect("fs-exec");
        assert_eq!(fs_exec.scope.as_deref(), Some("main"));
        assert!(fs_exec.applies("main") && !fs_exec.applies("worker"));
        assert!(
            s.forbidden
                .iter()
                .find(|f| f.name == "tokio")
                .is_some_and(|f| f.applies("worker"))
        );
        assert!(StackLock::read(&Err("missing".to_owned())).is_err());
        for bad in [
            "not toml [[[",
            "schema_version = 2\n[production_gate]\nforbidden_packages = [\"tokio\"]\n",
            "schema_version = 1\n",
            "schema_version = 1\n[production_gate]\nforbidden_packages = \"tokio\"\n",
            "schema_version = 1\n[production_gate]\nforbidden_packages = []\n",
            "schema_version = 1\n[production_gate]\nforbidden_packages = [\"fs-exec@nowhere\"]\n",
            "schema_version = 1\n[production_gate]\nforbidden_packages = [\"to kio\"]\n",
        ] {
            assert!(StackLock::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn franken_sources_and_tree_output_are_classified() {
        assert!(franken_source(
            "git+https://github.com/Dicklesworthstone/frankensim?rev=dca8bbb841e4f1303660983800cd6b8f6343fa16#dca8"
        ));
        assert!(franken_source(
            "git+https://github.com/Dicklesworthstone/asupersync.git?rev=x#x"
        ));
        assert!(!franken_source(
            "git+https://github.com/Dicklesworthstone/frankenjax?rev=x#x"
        ));
        assert!(!franken_source(
            "git+https://github.com/someone/frankensim?rev=x#x"
        ));
        assert!(!franken_source(
            "registry+https://github.com/rust-lang/crates.io-index"
        ));
        assert!(tree_reached(
            "tokio v1.54.1\nwasm-bindgen-futures v0.4.80\n",
            "tokio"
        ));
        assert!(!tree_reached("", "tokio"));
        assert!(!tree_reached("tokio-util v0.7.0\n", "tokio"));
    }
}
