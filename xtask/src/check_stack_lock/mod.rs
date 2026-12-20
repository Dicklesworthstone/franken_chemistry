//! `xtask check-stack-lock` (BD-020; §41.4–§41.6; G-SUB-03, G-SUB-10, G-SUB-105).
//!
//! Keeps `franken-stack.lock`, active workspace `Cargo.lock`s, `upstream.lock`, optional `.deps/`
//! clones, and direct `fchem-*` dependency confinement (`resolve.nodes[].deps` with `dep_kinds`)
//! aligned, and ensures `--locked` commands never mutate `Cargo.lock`.

pub mod eval;
pub mod integrity;
pub mod probe_sync;
pub mod shared_rev;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use crate::check_runtime_identity::{KNOWN_WORKSPACES, known_path};
use crate::check_substrate::meta::{self, SubMeta};
use crate::check_substrate::packages::StackLock;
use crate::dsr::isolated_git_cmd as clone_git;
use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;
use crate::registry_toml::{TomlValue, parse_toml};

pub const STACK_LOCK: &str = "franken-stack.lock";
pub const UPSTREAM_LOCK: &str = "upstream.lock";
pub const BEAD: &str = "BD-020";

/// One `[[foundation]]` row in `franken-stack.lock`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FdRow {
    pub id: String,
    pub name: String,
    pub crates: Vec<String>,
    pub posture: String,
    pub tier: Option<String>,
    pub workspaces: Vec<String>,
    pub source: Option<String>,
    pub worker_source: Option<String>,
    pub rev: Option<String>,
    pub deps_clone_blake3: Option<String>,
    pub normal_build_inputs_blake3: Option<String>,
    pub confined_to: Vec<String>,
    pub worker_confined_to: Vec<String>,
    pub crate_confinement: BTreeMap<String, Vec<String>>,
    pub dev_confined_to: BTreeMap<String, Vec<String>>,
    pub dev_only: bool,
}

impl FdRow {
    /// Whether `pkg_name` is governed by this row.
    #[must_use]
    pub fn owns_crate(&self, pkg_name: &str) -> bool {
        if self.crates.is_empty() {
            self.name == pkg_name
        } else {
            self.crates.iter().any(|c| c == pkg_name)
        }
    }
}

/// Parsed `franken-stack.lock`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackManifest {
    pub toolchain: String,
    pub rows: Vec<FdRow>,
    pub gate: StackLock,
}

/// One `[[package]]` entry in a `Cargo.lock`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CargoLockPkg {
    pub name: String,
    pub version: String,
    pub source: Option<String>,
    pub checksum: Option<String>,
}

/// Per-workspace inputs to `evaluate`.
#[derive(Debug, Clone)]
pub struct WorkspaceLockInput {
    pub name: String,
    pub meta: Result<SubMeta, String>,
    pub lock_before: Option<Vec<u8>>,
    pub lock_after: Option<Vec<u8>>,
    pub base_lock: Option<Vec<u8>>,
    pub deps_heads: BTreeMap<String, String>,
}

/// Full input to `evaluate`.
#[derive(Debug, Clone)]
pub struct StackLockInput {
    pub stack_text: Result<String, String>,
    pub base_stack_text: Option<String>,
    pub bump_pr: bool,
    pub upstream_lock: Option<String>,
    pub workspaces: Vec<WorkspaceLockInput>,
}

fn str_field(t: &BTreeMap<String, TomlValue>, key: &str) -> Result<String, String> {
    t.get(key)
        .and_then(TomlValue::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| format!("franken-stack.lock: missing/empty string `{key}`"))
}

fn opt_str_field(t: &BTreeMap<String, TomlValue>, key: &str) -> Result<Option<String>, String> {
    match t.get(key) {
        None => Ok(None),
        Some(TomlValue::String(s)) if !s.is_empty() => Ok(Some(s.clone())),
        Some(TomlValue::String(_)) => Err(format!("franken-stack.lock: `{key}` cannot be empty")),
        Some(_) => Err(format!("franken-stack.lock: `{key}` must be a string")),
    }
}

fn str_list(t: &BTreeMap<String, TomlValue>, key: &str) -> Result<Vec<String>, String> {
    let Some(v) = t.get(key) else {
        return Ok(Vec::new());
    };
    let arr = v
        .as_array()
        .ok_or_else(|| format!("franken-stack.lock: `{key}` must be an array"))?;
    arr.iter()
        .map(|item| {
            item.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("franken-stack.lock: `{key}` elements must be strings"))
        })
        .collect()
}

fn str_map_list(
    t: &BTreeMap<String, TomlValue>,
    key: &str,
) -> Result<BTreeMap<String, Vec<String>>, String> {
    let Some(v) = t.get(key) else {
        return Ok(BTreeMap::new());
    };
    let tbl = v
        .as_table()
        .ok_or_else(|| format!("franken-stack.lock: `{key}` must be a table"))?;
    let mut out = BTreeMap::new();
    for (k, val) in tbl {
        let arr = val
            .as_array()
            .ok_or_else(|| format!("franken-stack.lock: `{key}.{k}` must be an array"))?;
        let mut items = Vec::new();
        for x in arr {
            items.push(
                x.as_str()
                    .ok_or_else(|| format!("franken-stack.lock: `{key}.{k}` must hold strings"))?
                    .to_owned(),
            );
        }
        out.insert(k.clone(), items);
    }
    Ok(out)
}

/// Parse `franken-stack.lock` including every `[[foundation]]` row and `[production_gate]`.
///
/// # Errors
/// Malformed TOML, duplicate FD IDs, empty foundation rows, or invalid `[production_gate]`.
pub fn parse_stack_manifest(text: &str) -> Result<StackManifest, String> {
    let gate = StackLock::parse(text)?;
    let root = parse_toml(text).map_err(|e| format!("franken-stack.lock is malformed: {e}"))?;
    let toolchain = str_field(&root, "toolchain")?;
    let fd_arr = root
        .get("foundation")
        .and_then(TomlValue::as_array)
        .ok_or("franken-stack.lock: missing `[[foundation]]` rows")?;
    if fd_arr.is_empty() {
        return Err("franken-stack.lock: `[[foundation]]` cannot be empty".to_owned());
    }
    let mut rows = Vec::with_capacity(fd_arr.len());
    let mut seen_ids = BTreeMap::new();
    for (idx, val) in fd_arr.iter().enumerate() {
        let t = val
            .as_table()
            .ok_or_else(|| format!("franken-stack.lock: foundation[{idx}] must be a table"))?;
        let id = str_field(t, "id")?;
        if seen_ids.insert(id.clone(), ()).is_some() {
            return Err(format!(
                "franken-stack.lock: duplicate foundation id `{id}`"
            ));
        }
        rows.push(FdRow {
            id,
            name: str_field(t, "name")?,
            crates: str_list(t, "crates")?,
            posture: str_field(t, "posture")?,
            tier: opt_str_field(t, "tier")?,
            workspaces: str_list(t, "workspaces")?,
            source: opt_str_field(t, "source")?,
            worker_source: opt_str_field(t, "worker_source")?,
            rev: opt_str_field(t, "rev")?,
            deps_clone_blake3: opt_str_field(t, "deps_clone_blake3")?,
            normal_build_inputs_blake3: opt_str_field(t, "normal_build_inputs_blake3")?,
            confined_to: str_list(t, "confined_to")?,
            worker_confined_to: str_list(t, "worker_confined_to")?,
            crate_confinement: str_map_list(t, "crate_confinement")?,
            dev_confined_to: str_map_list(t, "dev_confined_to")?,
            dev_only: matches!(t.get("dev_only"), Some(TomlValue::Bool(true))),
        });
    }
    Ok(StackManifest {
        toolchain,
        rows,
        gate,
    })
}

/// Parse `Cargo.lock` `[[package]]` entries.
///
/// # Errors
/// Malformed TOML or invalid package entry.
pub fn parse_cargo_lock(text: &str) -> Result<Vec<CargoLockPkg>, String> {
    let root = parse_toml(text).map_err(|e| format!("Cargo.lock is malformed: {e}"))?;
    let Some(pkgs) = root.get("package").and_then(TomlValue::as_array) else {
        return Err("Cargo.lock: missing `[[package]]` array".to_owned());
    };
    let mut out = Vec::with_capacity(pkgs.len());
    for (idx, v) in pkgs.iter().enumerate() {
        let t = v
            .as_table()
            .ok_or_else(|| format!("Cargo.lock: package[{idx}] must be a table"))?;
        out.push(CargoLockPkg {
            name: str_field(t, "name")?,
            version: str_field(t, "version")?,
            source: opt_str_field(t, "source")?,
            checksum: opt_str_field(t, "checksum")?,
        });
    }
    Ok(out)
}

/// Parse `frankensim_rev\t<rev>` from `upstream.lock`.
#[must_use]
pub fn parse_upstream_frankensim_rev(text: &str) -> Option<String> {
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("frankensim_rev\t") {
            return Some(rest.trim().to_owned());
        }
    }
    None
}

fn read_git_rev(repo: &Path) -> Option<String> {
    if !repo.join(".git").exists() {
        return None;
    }
    let out = clone_git(repo)
        .args(["rev-parse", "--show-toplevel", "HEAD"])
        .output()
        .ok()?;
    let stdout = std::str::from_utf8(&out.stdout).ok()?;
    let (top, head) = stdout.trim_end().split_once('\n')?;
    crate::dsr::validate_sha1("clone HEAD", head).ok()?;
    (out.status.success() && Path::new(top).canonicalize().ok()? == repo.canonicalize().ok()?)
        .then(|| head.to_owned())
}

pub(crate) fn read_git_blob(root: &Path, rev: &str, rel_path: &str) -> Option<Vec<u8>> {
    if rev.is_empty() || rev.starts_with('-') {
        return None;
    }
    let spec = format!("{rev}:{rel_path}");
    let out = Command::new("git")
        .args(["--no-replace-objects", "cat-file", "blob", &spec])
        .current_dir(root)
        .output()
        .ok()?;
    out.status.success().then_some(out.stdout)
}

/// CLI options for `cargo xtask check-stack-lock`.
#[derive(Debug, Clone)]
pub struct Opts {
    pub repo_root: PathBuf,
    pub stack_lock: Option<PathBuf>,
    pub upstream_lock: Option<PathBuf>,
    pub metadata: BTreeMap<String, PathBuf>,
    pub locks: BTreeMap<String, PathBuf>,
    pub base: Option<String>,
    pub git_rev: Option<String>,
    pub bump_pr: bool,
    pub integrity: bool,
    pub hash_normal_inputs: Option<PathBuf>,
    pub hash_crates: Vec<String>,
    pub log: Option<PathBuf>,
    pub json: bool,
}

const CLI_USE: &str = "Usage: cargo xtask check-stack-lock [--repo-root PATH] [--stack-lock PATH] \
[--upstream-lock PATH] [--metadata WS=PATH]... [--lock WS=PATH]... [--base REV [--git-rev SHA]] [--bump-pr] [--integrity] \
[--hash-normal-inputs CLONE_DIR --crates c1,c2] [--log PATH] [--json] [-h|--help]\n\
With --git-rev, use live cargo metadata and the candidate's own manifests, configuration and locks.\n";

fn split_eq(s: &str, flag: &str) -> Result<(String, PathBuf), String> {
    let (ws, p) = s
        .split_once('=')
        .ok_or_else(|| format!("`{flag}` wants `WS=PATH`, got `{s}`"))?;
    let ws = if ws == "smoke:admission" {
        "harness"
    } else {
        ws
    };
    if known_path(ws).is_none()
        && ws != "annex"
        && !ws.starts_with("probe:")
        && !ws.starts_with("smoke:")
    {
        return Err(format!("`{flag}`: unknown workspace `{ws}`"));
    }
    Ok((ws.to_owned(), PathBuf::from(p)))
}

fn parse_opts(args: &[String], out: &mut dyn std::io::Write) -> Result<Option<Opts>, String> {
    let mut opts = Opts {
        repo_root: PathBuf::from("."),
        stack_lock: None,
        upstream_lock: None,
        metadata: BTreeMap::new(),
        locks: BTreeMap::new(),
        base: None,
        git_rev: None,
        bump_pr: false,
        integrity: false,
        hash_normal_inputs: None,
        hash_crates: Vec::new(),
        log: None,
        json: false,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CLI_USE}");
                return Ok(None);
            }
            "--json" => {
                opts.json = true;
                i += 1;
            }
            "--bump-pr" => {
                opts.bump_pr = true;
                i += 1;
            }
            "--integrity" => {
                opts.integrity = true;
                i += 1;
            }
            "--hash-normal-inputs" => {
                opts.hash_normal_inputs = crate::next_path(args, &mut i, "--hash-normal-inputs")?;
            }
            "--crates" => {
                let raw = crate::next_arg(args, &mut i, "--crates")?;
                for name in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    opts.hash_crates.push(name.to_owned());
                }
            }
            "--repo-root" => {
                opts.repo_root = PathBuf::from(crate::next_arg(args, &mut i, "--repo-root")?);
            }
            "--stack-lock" => {
                opts.stack_lock = crate::next_path(args, &mut i, "--stack-lock")?;
            }
            "--upstream-lock" => {
                opts.upstream_lock = crate::next_path(args, &mut i, "--upstream-lock")?;
            }
            "--metadata" => {
                let (k, v) = split_eq(crate::next_arg(args, &mut i, "--metadata")?, "--metadata")?;
                if opts
                    .metadata
                    .insert(k.clone(), v.clone())
                    .is_some_and(|prev| prev != v)
                {
                    return Err(format!("conflicting --metadata inputs for {k}"));
                }
            }
            "--lock" => {
                let (k, v) = split_eq(crate::next_arg(args, &mut i, "--lock")?, "--lock")?;
                if opts
                    .locks
                    .insert(k.clone(), v.clone())
                    .is_some_and(|prev| prev != v)
                {
                    return Err(format!("conflicting --lock inputs for {k}"));
                }
            }
            "--base" => {
                opts.base = Some(crate::next_arg(args, &mut i, "--base")?.to_owned());
            }
            "--git-rev" => {
                opts.git_rev = Some(crate::next_arg(args, &mut i, "--git-rev")?.to_owned());
            }
            "--log" => {
                opts.log = crate::next_path(args, &mut i, "--log")?;
            }
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-stack-lock`\n\n{CLI_USE}"
                ));
            }
        }
    }
    Ok(Some(opts))
}

// Compare bytes against the object database, not the index. A source export
// can have a valid Git inventory without an index or an attached branch.
fn merge_inputs(
    opts: &Opts,
    rev: &str,
) -> Result<(crate::loc::merge::Tree, crate::loc::merge::Tree), String> {
    let root = &opts.repo_root;
    let base = opts.base.as_deref().ok_or("--git-rev requires --base")?;
    let (old, new) = crate::loc::merge::compared_trees(root, base, rev)?;
    if !opts.locks.is_empty() || opts.stack_lock.is_some() || opts.upstream_lock.is_some() {
        return Err("merge comparison requires the candidate's own lock files".into());
    }
    if !opts.metadata.is_empty() {
        return Err("merge comparison requires live cargo metadata, remove --metadata".into());
    }
    let mut files = BTreeSet::from([STACK_LOCK.to_owned(), UPSTREAM_LOCK.to_owned()]);
    let mut optional = BTreeSet::new();
    for name in new.keys() {
        let path = Path::new(name);
        if !path.ends_with("Cargo.toml") && !path.ends_with("Cargo.lock") {
            continue;
        }
        if path
            .components()
            .any(|part| !matches!(part, std::path::Component::Normal(_)))
        {
            return Err(format!("invalid workspace input path {name}"));
        }
        files.insert(name.clone());
        // Cargo searches the workspace and its ancestors, including the legacy spelling.
        // A local retirement record can also change which probes run before metadata.
        for dir in path.ancestors().skip(1) {
            optional.insert(dir.join(".cargo/config.toml"));
            optional.insert(dir.join(".cargo/config"));
            if dir.parent() == Some(Path::new("probes"))
                && let Some(probe) = dir.file_name().and_then(|s| s.to_str())
            {
                optional.extend(shared_rev::retirement_paths(Path::new(""), probe));
            }
        }
    }
    for path in optional {
        let name = path.to_str().ok_or("invalid workspace input path")?;
        if new.contains_key(name) || root.join(&path).try_exists().map_err(|e| e.to_string())? {
            files.insert(name.to_owned());
        }
    }
    crate::loc::merge::verify_files(root, &new, files.iter().map(String::as_str))?;
    Ok((old, new))
}

/// Load workspace inputs from disk/live `cargo metadata`.
///
/// # Errors
/// I/O error reading explicit paths.
pub fn load_live(opts: &Opts) -> Result<StackLockInput, String> {
    let root = &opts.repo_root;
    let baseline = opts
        .git_rev
        .as_deref()
        .map(|rev| merge_inputs(opts, rev))
        .transpose()?;
    let stack_path = opts
        .stack_lock
        .clone()
        .unwrap_or_else(|| root.join(STACK_LOCK));
    let stack_text = std::fs::read_to_string(&stack_path)
        .map_err(|e| format!("`{}` unreadable ({e})", stack_path.display()));
    let base_stack_text = if let Some(base) = &opts.base {
        let raw = read_git_blob(root, base, STACK_LOCK)
            .and_then(|b| String::from_utf8(b).ok())
            .ok_or_else(|| format!("cannot compare to {base}:{STACK_LOCK}"))?;
        parse_stack_manifest(&raw).map_err(|e| format!("{base}:{STACK_LOCK}: {e}"))?;
        Some(raw)
    } else {
        None
    };
    let up_path = opts
        .upstream_lock
        .clone()
        .unwrap_or_else(|| root.join(UPSTREAM_LOCK));
    let upstream_lock = std::fs::read_to_string(&up_path).ok();

    let mut deps_heads = BTreeMap::new();
    let deps_dir = root.join(".deps");
    if let Ok(rd) = std::fs::read_dir(&deps_dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir()
                && let Some(rev) = read_git_rev(&p)
            {
                deps_heads.insert(entry.file_name().to_string_lossy().into_owned(), rev);
            }
        }
    }

    let mut targets: Vec<(String, PathBuf)> = Vec::new();
    // Admission smoke is discovered below (including a surviving lock with
    // a missing manifest). Audit that directory exactly once under its alias.
    for (name, rel) in KNOWN_WORKSPACES.into_iter().chain([("annex", "annex")]) {
        if name == "harness" {
            continue;
        }
        let dir = if rel == "." {
            root.clone()
        } else {
            root.join(rel)
        };
        if dir.join("Cargo.toml").is_file() || dir.join("Cargo.lock").is_file() {
            targets.push((name.to_owned(), dir));
        }
    }
    for (name, dir) in shared_rev::discover_admission_and_active_probes(root) {
        let name = if name == "smoke:admission" {
            "harness".to_owned()
        } else {
            name
        };
        targets.push((name, dir));
    }

    let mut workspaces = Vec::new();
    for (name, dir) in targets {
        let lock_path = opts
            .locks
            .get(&name)
            .cloned()
            .unwrap_or_else(|| dir.join("Cargo.lock"));
        let lock_before = std::fs::read(&lock_path).ok();
        let meta = match opts.metadata.get(&name) {
            Some(mp) => std::fs::read_to_string(mp)
                .map_err(|e| format!("`{}`: {e}", mp.display()))
                .and_then(|raw| SubMeta::parse(&raw)),
            None => meta::run_cargo_metadata(&dir).and_then(|raw| SubMeta::parse(&raw)),
        };
        let lock_after = std::fs::read(&lock_path).ok();
        let rel_lock = if dir == *root {
            "Cargo.lock".to_owned()
        } else {
            format!(
                "{}/Cargo.lock",
                dir.strip_prefix(root).unwrap_or(&dir).display()
            )
        };
        let base_lock = opts
            .base
            .as_deref()
            .and_then(|rev| read_git_blob(root, rev, &rel_lock));
        if let Some((old, new)) = &baseline {
            // Only a genuinely new workspace can have no prior lock.
            let manifest = format!("{}Cargo.toml", rel_lock.trim_end_matches("Cargo.lock"));
            if base_lock.is_none() && (old.contains_key(&rel_lock) || old.contains_key(&manifest)) {
                return Err(format!(
                    "cannot compare existing workspace {name}: missing baseline {rel_lock}"
                ));
            }
            if !new.contains_key(&rel_lock) || !new.contains_key(&manifest) {
                return Err(format!(
                    "untracked workspace manifest or lock for {rel_lock}"
                ));
            }
        }
        workspaces.push(WorkspaceLockInput {
            name,
            meta,
            lock_before,
            lock_after,
            base_lock,
            deps_heads: deps_heads.clone(),
        });
    }

    Ok(StackLockInput {
        stack_text,
        base_stack_text,
        bump_pr: opts.bump_pr,
        upstream_lock,
        workspaces,
    })
}

/// Render human-readable verdict text.
#[must_use]
pub fn render(v: &eval::Verdict) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "{} check-stack-lock: {} workspace(s), {} row(s), {} finding(s)",
        if v.is_ok() { "PASS" } else { "FAIL" },
        v.workspaces_checked,
        v.rows_checked,
        v.findings.len()
    );
    for f in &v.findings {
        let _ = writeln!(s, "  {f}");
    }
    s
}

/// `cargo xtask check-stack-lock`.
///
/// # Errors
/// Usage or I/O error.
pub fn run_cli(
    args: &[String],
    out: &mut dyn std::io::Write,
    err: &mut dyn std::io::Write,
) -> Result<i32, String> {
    let Some(opts) = parse_opts(args, out)? else {
        return Ok(0);
    };
    if opts.hash_normal_inputs.is_none() && !opts.hash_crates.is_empty() {
        return Err("`--crates` may only be used with `--hash-normal-inputs CLONE_DIR`".into());
    }
    if let Some(clone_dir) = &opts.hash_normal_inputs {
        if opts.git_rev.is_some() {
            return Err("--hash-normal-inputs cannot run a --git-rev merge comparison".into());
        }
        if opts.hash_crates.is_empty() {
            return Err("`--hash-normal-inputs` requires `--crates c1[,c2,...]`".into());
        }
        let mut seen = BTreeSet::new();
        for pkg in &opts.hash_crates {
            if !seen.insert(pkg.as_str()) {
                return Err(format!("duplicate crate `{pkg}` in `--crates`"));
            }
        }
        let cmap = integrity::find_clone_crates(clone_dir);
        let mut inputs = Vec::with_capacity(opts.hash_crates.len());
        for pkg in &opts.hash_crates {
            let dir = cmap.get(pkg).ok_or_else(|| {
                format!("crate `{pkg}` not found under `{}`", clone_dir.display())
            })?;
            inputs.push(integrity::load_crate_build_inputs(pkg, dir)?);
        }
        let hex = integrity::hash_normal_build_inputs(&inputs);
        let _ = writeln!(out, "b3:{hex}");
        return Ok(0);
    }
    let started = Instant::now();
    let input = load_live(&opts)?;
    let v = eval::evaluate_with_integrity(&input, Some(&opts.repo_root));
    if let Some(p) = &opts.log {
        let mut lines = Vec::new();
        let in_hash = input
            .stack_text
            .as_ref()
            .map_or_else(|_| digest(b"missing"), |t| digest(t.as_bytes()));
        let ws_lock_inputs: Vec<(String, String)> = input
            .workspaces
            .iter()
            .map(|ws| {
                let h = ws
                    .lock_after
                    .as_deref()
                    .or(ws.lock_before.as_deref())
                    .map_or_else(|| digest(b"missing"), digest);
                (format!("lock:{}", ws.name), h)
            })
            .collect();
        let rule_stages: [(&str, &str, &[eval::Rule]); 6] = [
            (
                "BD-020.02",
                "check-stack-lock/workspaces",
                &[eval::Rule::Format],
            ),
            (
                "BD-020.03",
                "check-stack-lock/sources-and-heads",
                &[
                    eval::Rule::RevLessSource,
                    eval::Rule::LockRevMismatch,
                    eval::Rule::DepsHead,
                    eval::Rule::SharedRevDrift,
                ],
            ),
            (
                "BD-020.04",
                "check-stack-lock/siblings-and-integrity",
                &[eval::Rule::UpstreamLock, eval::Rule::Integrity],
            ),
            (
                "BD-020.05",
                "check-stack-lock/confinement",
                &[eval::Rule::Confinement],
            ),
            (
                "BD-020.06",
                "check-stack-lock/lock-immutability",
                &[eval::Rule::LockChanged],
            ),
            (
                "BD-020.07",
                "check-stack-lock/lock-changes",
                &[eval::Rule::LockDrift],
            ),
        ];
        for (child_bead, stage, rules) in rule_stages {
            let matching: Vec<String> = v
                .findings
                .iter()
                .filter(|f| rules.contains(&f.rule))
                .map(|f| jstr(&f.to_string()))
                .collect();
            let mut rl = RunLine::check(child_bead, stage, started)
                .input("franken-stack.lock", in_hash.clone())
                .outcome(if matching.is_empty() { "PASS" } else { "FAIL" })
                .extra("findings", format!("[{}]", matching.join(",")));
            for (k, h) in &ws_lock_inputs {
                rl = rl.input(k, h.clone());
            }
            lines.push(rl.render()?);
        }
        let mut summary = RunLine::check("BD-020.08", "check-stack-lock", started)
            .input("franken-stack.lock", in_hash)
            .outcome(if v.is_ok() { "PASS" } else { "FAIL" })
            .extra(
                "findings",
                format!(
                    "[{}]",
                    v.findings
                        .iter()
                        .map(|f| jstr(&f.to_string()))
                        .collect::<Vec<_>>()
                        .join(",")
                ),
            );
        for (k, h) in &ws_lock_inputs {
            summary = summary.input(k, h.clone());
        }
        lines.push(summary.render()?);
        crate::check_substrate::write_lines(p, &lines)?;
    }
    let ok = v.is_ok();
    let json = format!(
        "{{\"check\":\"check-stack-lock\",\"ok\":{ok},\"workspaces\":{},\"rows\":{},\"findings\":[{}]}}",
        v.workspaces_checked,
        v.rows_checked,
        v.findings
            .iter()
            .map(|f| jstr(&f.to_string()))
            .collect::<Vec<_>>()
            .join(",")
    );
    Ok(crate::emit(ok, &render(&v), &json, opts.json, out, err))
}

#[cfg(test)]
mod cli_hash_tests {
    use super::*;

    #[test]
    fn hash_normal_inputs_cli_hashes_and_rejects_misuse() {
        let dir = std::env::temp_dir().join(format!(
            "fchem_xtask_hash_cli_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        std::fs::create_dir(&dir).expect("exclusive hash fixture directory");
        let cdir = dir.join("crates/demo-crate/src");
        std::fs::create_dir_all(&cdir).expect("mkdir");
        std::fs::write(
            dir.join("crates/demo-crate/Cargo.toml"),
            "[package]\nname = \"demo-crate\"\nversion = \"0.1.0\"\n[dependencies]\n[features]\n",
        )
        .expect("write manifest");
        std::fs::write(cdir.join("lib.rs"), "pub fn f() {}\n").expect("write lib.rs");

        // Honest hash matches direct integrity helper.
        let mut out = Vec::new();
        let mut err = Vec::new();
        let rc = run_cli(
            &[
                "--hash-normal-inputs".into(),
                dir.to_string_lossy().into_owned(),
                "--crates".into(),
                "demo-crate".into(),
            ],
            &mut out,
            &mut err,
        )
        .expect("honest hash succeeds");
        assert_eq!(rc, 0);
        let got = String::from_utf8(out).expect("utf8").trim().to_owned();
        let expected = format!(
            "b3:{}",
            integrity::hash_normal_build_inputs(&[integrity::load_crate_build_inputs(
                "demo-crate",
                &dir.join("crates/demo-crate")
            )
            .expect("load"),])
        );
        assert_eq!(got, expected);

        // --crates without --hash-normal-inputs refused.
        let mut out2 = Vec::new();
        let mut err2 = Vec::new();
        let e = run_cli(
            &["--crates".into(), "demo-crate".into()],
            &mut out2,
            &mut err2,
        )
        .expect_err("stray --crates must error");
        assert!(e.contains("--hash-normal-inputs"));

        // Duplicate crate name refused.
        let mut out3 = Vec::new();
        let mut err3 = Vec::new();
        let e = run_cli(
            &[
                "--hash-normal-inputs".into(),
                dir.to_string_lossy().into_owned(),
                "--crates".into(),
                "demo-crate,demo-crate".into(),
            ],
            &mut out3,
            &mut err3,
        )
        .expect_err("duplicate crate must error");
        assert!(e.contains("duplicate crate"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
