//! `xtask check-substrate` (BD-019; plan §47.5, §42, §42.2, §42.7, §41.5, §44.5, §47.1; G-SUB-04 and, from BD-006,
//! G-SUB-02): the substrate rules kept mechanical on every merge, over every workspace present.
//!
//! - **Singleton** (BD-006.01, folded by BD-019.01; INV-SUB-03): the asupersync count under the workspace's mode, the
//!   closure query for the members a row names `asupersync_free` (the harness's `tier-a-smoke`, FD-20), no fs-\* name
//!   twice (`[production_gate] at_most_one_per_name`), and the committed `Cargo.lock` unchanged by the `--locked`
//!   metadata run. BD-006's week-1 "script" is this rule (it was written as the subcommand, not as a separate script),
//!   so BD-019.01's parity requirement holds by construction: there is one implementation to agree with.
//! - **Cx** (BD-019.02; INV-SUB-04, INV-WK-01): see [`cx`].
//! - **Packages** (BD-019.03; INV-SUB-07, INV-SUB-14): see [`packages`].
//! - **Source** (BD-019.04; INV-SUB-08, INV-SUB-09): see [`source`].
//!
//! The id-equals-approved comparison is `check-runtime-identity`'s ([`crate::check_runtime_identity`]), which reads the
//! same registry rows. Workspaces are the plan's four at their fixed paths; an absent one is not checked and never
//! fails. What green does NOT prove: what a binary links at run time (G-SUB-106's dynamic arms are BD-081's and
//! BD-168's), code a macro or `include!` generates (never seen), or a `Cx` reached through a re-export under another
//! name in a crate whose rustdoc JSON was not produced (that crate is refused, not passed).

pub mod cx;
pub mod meta;
pub mod packages;
pub mod singleton;
pub mod source;

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use crate::check_runtime_identity::{IdentityVerdict, KNOWN_WORKSPACES, Registry, load_registry};
use crate::det_lints::{CrateInput, load_crate};
use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;
use meta::SubMeta;

/// `franken-stack.lock`'s path under the repository root (BD-004).
pub const STACK_LOCK: &str = "franken-stack.lock";

/// A rule of `check-substrate` or `check-runtime-identity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rule {
    SingletonCount,
    SingletonClosure,
    FsDuplicate,
    LockChanged,
    NoIdentityRow,
    CxConstruction,
    CxNaming,
    CxForTesting,
    CxForeign,
    CxFsExec,
    CxRustdoc,
    CxRustdocUnavailable,
    StackLock,
    Forbidden,
    TreeParity,
    DirectDep,
    ForbidMissing,
    DenyWithoutException,
    AllowUnsafe,
    Unsafe,
    SharedTree,
    Unreadable,
    IdentityRegistry,
    IdentityMissingRow,
    IdentityCount,
    IdentityId,
    IdentityMode,
    IdentityCxInterface,
    IdentityRustdocUnavailable,
}

impl Rule {
    /// The stable rule name printed in findings.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Rule::SingletonCount => "singleton/asupersync-count",
            Rule::SingletonClosure => "singleton/closure",
            Rule::FsDuplicate => "singleton/fs-duplicate",
            Rule::LockChanged => "singleton/lock-changed",
            Rule::NoIdentityRow => "singleton/no-identity-row",
            Rule::CxConstruction => "cx/construction",
            Rule::CxNaming => "cx/naming",
            Rule::CxForTesting => "cx/for-testing",
            Rule::CxForeign => "cx/foreign",
            Rule::CxFsExec => "cx/fs-exec",
            Rule::CxRustdoc => "cx/rustdoc",
            Rule::CxRustdocUnavailable => "cx/rustdoc-unavailable",
            Rule::StackLock => "packages/stack-lock",
            Rule::Forbidden => "packages/forbidden",
            Rule::TreeParity => "packages/tree-parity",
            Rule::DirectDep => "packages/direct-dep",
            Rule::ForbidMissing => "source/forbid-missing",
            Rule::DenyWithoutException => "source/deny-without-exception",
            Rule::AllowUnsafe => "source/allow-unsafe",
            Rule::Unsafe => "source/unsafe",
            Rule::SharedTree => "source/shared-tree",
            Rule::Unreadable => "input/unreadable",
            Rule::IdentityRegistry => "runtime-identity/registry",
            Rule::IdentityMissingRow => "runtime-identity/missing-row",
            Rule::IdentityCount => "runtime-identity/count",
            Rule::IdentityId => "runtime-identity/id",
            Rule::IdentityMode => "runtime-identity/mode",
            Rule::IdentityCxInterface => "runtime-identity/cx-interface",
            Rule::IdentityRustdocUnavailable => "runtime-identity/rustdoc-unavailable",
        }
    }

    /// The family (the name's first segment).
    #[must_use]
    pub fn family(self) -> &'static str {
        self.name().split('/').next().unwrap_or("")
    }
}

/// One finding: the rule, where, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: Rule,
    pub workspace: String,
    pub krate: Option<String>,
    pub at: Option<String>,
    pub detail: String,
}

impl Finding {
    /// A finding.
    #[must_use]
    pub fn new(
        rule: Rule,
        workspace: &str,
        krate: Option<&str>,
        at: Option<String>,
        detail: String,
    ) -> Finding {
        Finding {
            rule,
            workspace: workspace.to_owned(),
            krate: krate.map(str::to_owned),
            at,
            detail,
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.rule.name(), self.workspace)?;
        if let Some(k) = &self.krate {
            write!(f, "/{k}")?;
        }
        if let Some(a) = &self.at {
            write!(f, " {a}")?;
        }
        write!(f, ": {}", self.detail)
    }
}

/// A crate's rustdoc JSON, or why there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rustdoc {
    Json(String),
    Unavailable(String),
}

/// A first-party crate's sources: its directory (absolute in a live run) and its files.
#[derive(Debug, Clone)]
pub struct CrateSrc {
    pub dir: String,
    pub input: CrateInput,
}

/// One present workspace.
#[derive(Debug, Clone)]
pub struct WorkspaceInput {
    /// `main`, `harness`, `worker` or `mcp`.
    pub name: String,
    pub meta: SubMeta,
    /// The first-party members' sources.
    pub crates: Vec<CrateSrc>,
    /// Rustdoc JSON by crate name.
    pub rustdoc: BTreeMap<String, Rustdoc>,
    /// Findings only a live run can make (a changed lock, `cargo tree` parity, an unreadable input).
    pub live_findings: Vec<Finding>,
    /// `(name, b3 digest)` of what the run read (the lock and the metadata).
    pub inputs: Vec<(String, String)>,
}

/// Everything the substrate checks read.
#[derive(Debug, Clone)]
pub struct SubstrateInput {
    /// The repository root (absolute in a live run, `/`-separated).
    pub repo_root: String,
    /// `franken-stack.lock`'s text, or why it is unavailable.
    pub stack_lock: Result<String, String>,
    /// The parsed runtime-identity registry, or why it is unavailable.
    pub identity: Result<Registry, String>,
    pub workspaces: Vec<WorkspaceInput>,
    /// Known workspaces not present.
    pub absent: Vec<String>,
}

impl SubstrateInput {
    /// Whether `dir` is a first-party directory: under the repository root and not under `.deps/`.
    #[must_use]
    pub fn first_party(&self, dir: &str) -> bool {
        let root = format!("{}/", self.repo_root.trim_end_matches('/'));
        dir.starts_with(&root) && !dir[root.len()..].starts_with(".deps/")
    }
}

/// One workspace's singleton summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceReport {
    pub workspace: String,
    pub asupersync: Vec<String>,
    pub mode: String,
    pub crates: usize,
    pub packages: usize,
}

/// The `check-substrate` verdict.
#[derive(Debug, Clone, Default)]
pub struct Verdict {
    pub findings: Vec<Finding>,
    pub notes: Vec<String>,
    pub reports: Vec<WorkspaceReport>,
}

impl Verdict {
    /// No finding.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    /// The findings of one rule.
    #[must_use]
    pub fn of(&self, rule: Rule) -> Vec<&Finding> {
        self.findings.iter().filter(|f| f.rule == rule).collect()
    }
}

/// Evaluate every rule over every present workspace.
#[must_use]
pub fn evaluate(input: &SubstrateInput) -> Verdict {
    let mut v = Verdict::default();
    let stack = packages::StackLock::read(&input.stack_lock);
    if let Err(e) = &stack {
        v.findings.push(Finding::new(
            Rule::StackLock,
            "*",
            None,
            Some(STACK_LOCK.to_owned()),
            e.clone(),
        ));
    }
    for ws in &input.workspaces {
        v.findings.extend(ws.live_findings.iter().cloned());
        let (mut f, report) = singleton::check(input, ws);
        v.findings.append(&mut f);
        v.reports.push(report);
        v.findings.extend(cx::check(input, ws));
        let (f, notes) = packages::check(input, ws, stack.as_ref().ok());
        v.findings.extend(f);
        v.notes.extend(notes);
        v.findings.extend(source::check(input, ws));
    }
    for name in &input.absent {
        v.notes
            .push(format!("`{name}` is absent: not checked, never a failure"));
    }
    v
}

// ---------------------------------------------------------------------------------------------------------------
// Live loading.
// ---------------------------------------------------------------------------------------------------------------

/// What a live load is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// `check-substrate`: sources, rustdoc for every crate outside the `Cx`-naming set and the interface crates.
    Substrate,
    /// `check-runtime-identity`: metadata, rustdoc for the interface crates only.
    Identity,
}

/// How rustdoc JSON is obtained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RustdocMode {
    /// `cargo rustdoc … -- -Z unstable-options --output-format json` per crate (through the rch shim).
    Generate,
    /// Read `<dir>/<lib name>.json`.
    Dir(PathBuf),
    /// None: every crate that needs it is refused.
    Off,
}

/// Parsed CLI options shared by both subcommands.
#[derive(Debug, Clone)]
pub struct LoadOpts {
    pub repo_root: PathBuf,
    pub metadata: BTreeMap<String, PathBuf>,
    pub rustdoc: RustdocMode,
    pub cargo_tree: bool,
    pub log: Option<PathBuf>,
    pub json: bool,
}

/// Parse `[--repo-root PATH] [--metadata WS=PATH]... [--rustdoc-dir DIR | --no-rustdoc] [--no-cargo-tree] [--log PATH]
/// [--json]`; `None` after printing help.
///
/// # Errors
/// A usage error.
pub fn parse_load_opts(
    args: &[String],
    usage: &str,
    cmd: &str,
    out: &mut dyn Write,
) -> Result<Option<LoadOpts>, String> {
    let mut o = LoadOpts {
        repo_root: Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf),
        metadata: BTreeMap::new(),
        rustdoc: RustdocMode::Generate,
        cargo_tree: true,
        log: None,
        json: false,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{usage}");
                return Ok(None);
            }
            "--json" => {
                o.json = true;
                i += 1;
            }
            "--no-rustdoc" => {
                o.rustdoc = RustdocMode::Off;
                i += 1;
            }
            "--no-cargo-tree" => {
                o.cargo_tree = false;
                i += 1;
            }
            "--repo-root" => {
                o.repo_root = PathBuf::from(crate::next_arg(args, &mut i, "--repo-root")?)
            }
            "--rustdoc-dir" => {
                o.rustdoc = RustdocMode::Dir(PathBuf::from(crate::next_arg(
                    args,
                    &mut i,
                    "--rustdoc-dir",
                )?));
            }
            "--log" => o.log = Some(PathBuf::from(crate::next_arg(args, &mut i, "--log")?)),
            "--metadata" => {
                let raw = crate::next_arg(args, &mut i, "--metadata")?;
                let (ws, p) = raw
                    .split_once('=')
                    .ok_or_else(|| format!("`--metadata` takes WS=PATH, not `{raw}`"))?;
                if crate::check_runtime_identity::known_path(ws).is_none() {
                    return Err(format!("`--metadata`: unknown workspace `{ws}`"));
                }
                o.metadata.insert(ws.to_owned(), PathBuf::from(p));
            }
            f => return Err(format!("unknown option `{f}` for `{cmd}`\n\n{usage}")),
        }
    }
    Ok(Some(o))
}

fn rel_slash(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// The crates whose rustdoc JSON `purpose` needs in `ws`.
fn rustdoc_wanted(ws: &WorkspaceInput, purpose: Purpose) -> Vec<meta::Package> {
    let mut out: Vec<meta::Package> = crate::check_runtime_identity::interface_crates(ws)
        .into_iter()
        .cloned()
        .collect();
    if purpose == Purpose::Substrate {
        for c in &ws.crates {
            if !cx::NAMING_ALLOWED.contains(&c.input.name.as_str())
                && let Some(p) = ws.meta.member(&c.input.name)
                && !out.iter().any(|q| q.name == p.name)
            {
                out.push(p.clone());
            }
        }
    }
    out
}

/// `cargo rustdoc` for one package; `(json text or why not)`.
fn generate_rustdoc(ws_dir: &Path, target_dir: &str, pkg: &meta::Package) -> Rustdoc {
    let (flag, target) = match pkg
        .targets
        .iter()
        .find(|t| t.kinds.iter().any(|k| k == "lib" || k == "proc-macro"))
    {
        Some(t) => ("--lib".to_owned(), t.clone()),
        None => match pkg
            .targets
            .iter()
            .find(|t| t.kinds.iter().any(|k| k == "bin"))
        {
            Some(t) => (format!("--bin={}", t.name), t.clone()),
            None => return Rustdoc::Unavailable("no lib or bin target".to_owned()),
        },
    };
    let res = Command::new("cargo")
        .args([
            "rustdoc",
            "-j",
            "1",
            "--locked",
            "-p",
            &format!("{}@{}", pkg.name, pkg.version),
            &flag,
            "--",
        ])
        .args(["-Z", "unstable-options", "--output-format", "json"])
        .current_dir(ws_dir)
        .output();
    match res {
        Err(e) => Rustdoc::Unavailable(format!("failed to invoke `cargo rustdoc`: {e}")),
        Ok(o) if !o.status.success() => Rustdoc::Unavailable(format!(
            "`cargo rustdoc` exited {}: {}",
            o.status,
            String::from_utf8_lossy(&o.stderr)
                .lines()
                .last()
                .unwrap_or("")
                .trim()
        )),
        Ok(_) => {
            let p = Path::new(target_dir)
                .join("doc")
                .join(format!("{}.json", target.name.replace('-', "_")));
            match std::fs::read_to_string(&p) {
                Ok(t) => Rustdoc::Json(t),
                Err(e) => Rustdoc::Unavailable(format!(
                    "`{}` unreadable after a successful run: {e}",
                    rel_slash(&p)
                )),
            }
        }
    }
}

fn read_rustdoc_dir(dir: &Path, pkg: &meta::Package) -> Rustdoc {
    let name = pkg
        .targets
        .iter()
        .find(|t| t.kinds.iter().any(|k| k == "lib" || k == "proc-macro"))
        .or_else(|| {
            pkg.targets
                .iter()
                .find(|t| t.kinds.iter().any(|k| k == "bin"))
        })
        .map_or_else(|| pkg.name.clone(), |t| t.name.clone())
        .replace('-', "_");
    let p = dir.join(format!("{name}.json"));
    std::fs::read_to_string(&p).map_or_else(
        |e| Rustdoc::Unavailable(format!("`{}` unreadable: {e}", rel_slash(&p))),
        Rustdoc::Json,
    )
}

/// The read-only rule (§41.5): the committed `Cargo.lock` exists and its bytes are the same before and after the
/// `--locked` metadata run.
#[must_use]
pub fn lock_check(ws: &str, before: Option<&[u8]>, after: Option<&[u8]>) -> Vec<Finding> {
    let f = |detail: String| {
        vec![Finding::new(
            Rule::LockChanged,
            ws,
            None,
            Some("Cargo.lock".to_owned()),
            detail,
        )]
    };
    match (before, after) {
        (Some(b), Some(a)) if b == a => Vec::new(),
        (Some(b), Some(a)) => f(format!(
            "the `--locked` metadata run changed the committed lock ({} -> {})",
            digest(b),
            digest(a)
        )),
        (Some(b), None) => f(format!(
            "the metadata run removed the committed lock ({})",
            digest(b)
        )),
        (None, _) => f(
            "no committed `Cargo.lock`: a present workspace commits its lock (§47.2)".to_owned(),
        ),
    }
}

/// Load every present workspace for `purpose`.
///
/// # Errors
/// An I/O error outside the checked inputs (an unreadable source tree).
pub fn load_live(o: &LoadOpts, purpose: Purpose) -> Result<SubstrateInput, String> {
    let root = o.repo_root.clone();
    let repo_root = rel_slash(&std::fs::canonicalize(&root).unwrap_or_else(|_| root.clone()));
    let stack_lock = std::fs::read_to_string(root.join(STACK_LOCK))
        .map_err(|e| format!("`{STACK_LOCK}` is unreadable ({e}); BD-004 creates it; the forbidden-package rule fails closed"));
    let identity = load_registry(&root);
    let mut workspaces = Vec::new();
    let mut absent = Vec::new();
    for (name, rel) in KNOWN_WORKSPACES {
        let dir = if rel == "." {
            root.clone()
        } else {
            root.join(rel)
        };
        if !dir.join("Cargo.toml").is_file() {
            absent.push(name.to_owned());
            continue;
        }
        let mut live = Vec::new();
        let mut inputs = Vec::new();
        let lock_before = std::fs::read(dir.join("Cargo.lock")).ok();
        let raw = match o.metadata.get(name) {
            Some(p) => std::fs::read_to_string(p).map_err(|e| format!("`{}`: {e}", rel_slash(p))),
            None => meta::run_cargo_metadata(&dir),
        };
        let lock_after = std::fs::read(dir.join("Cargo.lock")).ok();
        live.extend(lock_check(
            name,
            lock_before.as_deref(),
            lock_after.as_deref(),
        ));
        if let Some(b) = &lock_before {
            inputs.push(("Cargo.lock".to_owned(), digest(b)));
        }
        let meta = match raw.and_then(|r| {
            inputs.push(("cargo-metadata".to_owned(), digest(r.as_bytes())));
            SubMeta::parse(&r)
        }) {
            Ok(m) => m,
            Err(e) => {
                // A workspace whose graph cannot be read is refused: an empty metadata stands in so the refusal is
                // reported under the workspace's name and nothing else passes for it.
                let stub = SubMeta::parse(&stub_metadata(&repo_root))
                    .map_err(|e2| format!("stub metadata: {e2}"))?;
                let mut ws = WorkspaceInput {
                    name: name.to_owned(),
                    meta: stub,
                    crates: Vec::new(),
                    rustdoc: BTreeMap::new(),
                    live_findings: live,
                    inputs,
                };
                ws.live_findings
                    .push(Finding::new(Rule::Unreadable, name, None, None, e));
                workspaces.push(ws);
                continue;
            }
        };
        let mut crates = Vec::new();
        let probe = SubstrateInput {
            repo_root: repo_root.clone(),
            stack_lock: Err(String::new()),
            identity: Err(String::new()),
            workspaces: Vec::new(),
            absent: Vec::new(),
        };
        if purpose == Purpose::Substrate {
            for m in meta.members() {
                if probe.first_party(m.dir()) {
                    let ci = load_crate(&m.name, Path::new(m.dir()))?;
                    crates.push(CrateSrc {
                        dir: m.dir().to_owned(),
                        input: ci,
                    });
                }
            }
        }
        let mut ws = WorkspaceInput {
            name: name.to_owned(),
            meta,
            crates,
            rustdoc: BTreeMap::new(),
            live_findings: live,
            inputs,
        };
        for pkg in rustdoc_wanted(&ws, purpose) {
            let rd = match &o.rustdoc {
                RustdocMode::Off => Rustdoc::Unavailable("`--no-rustdoc`".to_owned()),
                RustdocMode::Dir(d) => read_rustdoc_dir(d, &pkg),
                RustdocMode::Generate => generate_rustdoc(&dir, &ws.meta.target_directory, &pkg),
            };
            ws.rustdoc.insert(pkg.name.clone(), rd);
        }
        if purpose == Purpose::Substrate && o.cargo_tree && !o.metadata.contains_key(name) {
            ws.live_findings
                .extend(packages::cargo_tree_parity(&dir, &ws, &stack_lock));
        }
        workspaces.push(ws);
    }
    Ok(SubstrateInput {
        repo_root,
        stack_lock,
        identity,
        workspaces,
        absent,
    })
}

fn stub_metadata(root: &str) -> String {
    format!(
        "{{\"packages\":[],\"workspace_members\":[],\"resolve\":{{\"nodes\":[]}},\"workspace_root\":{},\
         \"target_directory\":{}}}",
        jstr(root),
        jstr(&format!("{root}/target"))
    )
}

// ---------------------------------------------------------------------------------------------------------------
// §56.0 log lines and the CLI.
// ---------------------------------------------------------------------------------------------------------------

fn bead_of(family: &str) -> &'static str {
    match family {
        "singleton" => "BD-019.01",
        "cx" => "BD-019.02",
        "packages" => "BD-019.03",
        "source" => "BD-019.04",
        _ => "BD-019.06",
    }
}

fn findings_json(fs: &[&Finding]) -> String {
    format!(
        "[{}]",
        fs.iter()
            .map(|f| jstr(&f.to_string()))
            .collect::<Vec<_>>()
            .join(",")
    )
}

/// One §56.0 line per present workspace and rule family, plus one `PENDING` line per absent workspace.
///
/// # Errors
/// A line the `check-log` reader refuses.
pub fn substrate_log_lines(
    input: &SubstrateInput,
    v: &Verdict,
    started: Instant,
) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    for ws in &input.workspaces {
        for family in ["singleton", "cx", "packages", "source"] {
            let fs: Vec<&Finding> = v
                .findings
                .iter()
                .filter(|f| {
                    (f.workspace == ws.name || f.workspace == "*") && f.rule.family() == family
                })
                .collect();
            let mut l = RunLine::check(
                bead_of(family),
                format!("check-substrate/{family}/{}", ws.name),
                started,
            );
            for (n, d) in &ws.inputs {
                l = l.input(n, d.clone());
            }
            if ws.inputs.is_empty() {
                l = l.input("workspace", digest(ws.name.as_bytes()));
            }
            if family == "singleton" {
                let ids: Vec<String> = ws
                    .meta
                    .named("asupersync")
                    .iter()
                    .map(|p| jstr(&p.label()))
                    .collect();
                l = l
                    .extra("asupersync_count", ids.len().to_string())
                    .extra("asupersync_ids", format!("[{}]", ids.join(",")));
            }
            lines.push(
                l.outcome(if fs.is_empty() { "PASS" } else { "FAIL" })
                    .extra("findings", findings_json(&fs))
                    .render()?,
            );
        }
    }
    for name in &input.absent {
        lines.push(
            RunLine::check(
                "BD-019.01",
                format!("check-substrate/singleton/{name}"),
                started,
            )
            .input("workspace", digest(name.as_bytes()))
            .outcome("PENDING")
            .extra("disposition", jstr("absent"))
            .render()?,
        );
    }
    Ok(lines)
}

/// One §56.0 line per workspace for `check-runtime-identity`.
///
/// # Errors
/// A line the `check-log` reader refuses.
pub fn identity_log_lines(
    input: &SubstrateInput,
    v: &IdentityVerdict,
    started: Instant,
) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    for ws in &input.workspaces {
        let fs: Vec<&Finding> = v
            .findings
            .iter()
            .filter(|f| f.workspace == ws.name || f.workspace == "*")
            .collect();
        let rep = v.reports.iter().find(|r| r.workspace == ws.name);
        let mut l = RunLine::check(
            crate::check_runtime_identity::BEAD,
            format!("check-runtime-identity/{}", ws.name),
            started,
        );
        for (n, d) in &ws.inputs {
            l = l.input(n, d.clone());
        }
        if ws.inputs.is_empty() {
            l = l.input("workspace", digest(ws.name.as_bytes()));
        }
        lines.push(
            l.outcome(if fs.is_empty() { "PASS" } else { "FAIL" })
                .extra(
                    "approved",
                    rep.and_then(|r| r.approved.as_deref())
                        .map_or_else(|| "null".to_owned(), jstr),
                )
                .extra(
                    "found",
                    format!(
                        "[{}]",
                        rep.map(|r| r
                            .found
                            .iter()
                            .map(|s| jstr(s))
                            .collect::<Vec<_>>()
                            .join(","))
                            .unwrap_or_default()
                    ),
                )
                .extra("findings", findings_json(&fs))
                .render()?,
        );
    }
    for name in &input.absent {
        lines.push(
            RunLine::check(
                crate::check_runtime_identity::BEAD,
                format!("check-runtime-identity/{name}"),
                started,
            )
            .input("workspace", digest(name.as_bytes()))
            .outcome("PENDING")
            .extra("disposition", jstr("absent"))
            .render()?,
        );
    }
    Ok(lines)
}

/// Write `lines` to `p` (parents created).
///
/// # Errors
/// An I/O error.
pub fn write_lines(p: &Path, lines: &[String]) -> Result<(), String> {
    if let Some(par) = p.parent()
        && !par.as_os_str().is_empty()
    {
        std::fs::create_dir_all(par).map_err(|e| format!("mkdir `{}`: {e}", par.display()))?;
    }
    let body: String = lines.iter().map(|l| format!("{l}\n")).collect();
    std::fs::write(p, body).map_err(|e| format!("write `{}`: {e}", p.display()))
}

const CLI_USE: &str = "Usage: cargo xtask check-substrate [--repo-root PATH] [--metadata WS=PATH]... \
[--rustdoc-dir DIR | --no-rustdoc] [--no-cargo-tree] [--log PATH] [--json] [-h|--help]\n";

/// Render the text report.
#[must_use]
pub fn render(v: &Verdict) -> String {
    let mut text = String::new();
    for r in &v.reports {
        let n = v
            .findings
            .iter()
            .filter(|f| f.workspace == r.workspace || f.workspace == "*")
            .count();
        let _ = writeln!(
            text,
            "{} {}: {} first-party crate(s), {} package(s), asupersync [{}] under `{}`, {n} finding(s)",
            if n == 0 { "PASS" } else { "FAIL" },
            r.workspace,
            r.crates,
            r.packages,
            r.asupersync.join("; "),
            r.mode,
        );
    }
    for f in &v.findings {
        let _ = writeln!(text, "  {f}");
    }
    for n in &v.notes {
        let _ = writeln!(text, "note: {n}");
    }
    let _ = writeln!(
        text,
        "NOT checked: what a binary links at run time (G-SUB-106's dynamic arms, BD-081 and BD-168); macro-generated or \
         `include!`d code; confinement and lock rows (check-stack-lock, BD-020); licences (check-licenses, BD-026)."
    );
    text
}

/// `cargo xtask check-substrate`.
///
/// # Errors
/// A usage or I/O error.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let Some(opts) = parse_load_opts(args, CLI_USE, "check-substrate", out)? else {
        return Ok(0);
    };
    let started = Instant::now();
    let input = load_live(&opts, Purpose::Substrate)?;
    let v = evaluate(&input);
    let lines = substrate_log_lines(&input, &v, started)?;
    if let Some(p) = &opts.log {
        write_lines(p, &lines)?;
    }
    let ok = v.is_ok();
    let json = format!(
        "{{\"check\":\"check-substrate\",\"ok\":{ok},\"findings\":[{}]}}",
        v.findings
            .iter()
            .map(|f| jstr(&f.to_string()))
            .collect::<Vec<_>>()
            .join(",")
    );
    Ok(crate::emit(ok, &render(&v), &json, opts.json, out, err))
}
