//! `cargo xtask dsr-qualify` — clean export, hermetic boundary enforcement, and protected
//! qualification receipt writer (BD-603.02, BD-603.03, BD-603.04; §47.6, R6X E08/E09).

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::journey::b3;
use crate::registry_toml::{TomlValue, parse_toml};
use crate::{emit, next_arg, next_path};

use super::digest::{collect_commit_execution_inputs, compute_execution_input_digest};
use super::policy::{QualificationPolicy, StrongPrincipalAttestation};
use super::receipt::{CommandRecord, ContainmentEvidence, QualificationReceipt, command_log};
use super::sha256::sha256_hex;
use super::{
    DsrError, check_no_github_workflows, git_bytes, git_cmd, git_stdout, isolated_git_cmd,
    validate_sha1,
};

static QUALIFY_SEQ: AtomicU64 = AtomicU64::new(0);

const DSR_QUALIFY_USE: &str = "Usage: cargo xtask dsr-qualify <CANDIDATE_SHA1> [--repo PATH] [--base SHA1] [--site DIR] [--on-worker] [--policy PATH] [--out-dir PATH] [--authority-id ID] [--check-only] [--json] [-h|--help]\n";

/// The system calls that name a file to read, inspect or execute, or a host to talk to. `?` lets strace skip one its
/// kernel lacks.
const TRACED_CALLS: &str = "trace=openat,openat2,open,stat,lstat,newfstatat,readlinkat,readlink,chdir,fchdir,execve,?execveat,?statx,connect";

/// Standard read-only system roots permitted for Linux `strace` build/test containment.
const LINUX_SYSTEM_READ_ROOTS: [&str; 12] = [
    "/usr",
    "/lib",
    "/lib64",
    "/etc",
    "/proc",
    "/dev",
    "/sys",
    "/bin",
    "/sbin",
    "/run/systemd",
    "/var/cache",
    "/var/lib",
];

/// Declared filesystem allowlist for `OsTracedLinux` containment verification (BD-603.13).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceAllowlist {
    pub roots: Vec<PathBuf>,
}

impl TraceAllowlist {
    /// Build an allowlist covering ONLY the clean export directory, the fresh `OUT_DIR`, explicit
    /// declared extra roots (e.g., pinned `.deps/`, `CARGO_HOME`, `RUSTUP_HOME`, toolchain sysroot),
    /// and standard read-only Linux system directories. Never allows `/tmp` wholesale or the
    /// caller's live repository checkout.
    #[must_use]
    pub fn for_clean_export(
        export_dir: &Path,
        fresh_out_dir: &Path,
        extra_roots: &[PathBuf],
    ) -> Self {
        let mut set: BTreeSet<PathBuf> = BTreeSet::new();
        set.insert(resolve_path(export_dir));
        set.insert(resolve_path(fresh_out_dir));
        for root in extra_roots {
            if !root.as_os_str().is_empty() {
                set.insert(resolve_path(root));
            }
        }
        for sys in LINUX_SYSTEM_READ_ROOTS {
            let p = Path::new(sys);
            set.insert(p.to_path_buf());
            if let Ok(canon) = std::fs::canonicalize(p) {
                set.insert(canon);
            }
        }
        Self {
            roots: set.into_iter().collect(),
        }
    }

    /// Build a custom allowlist from explicit roots (canonicalized/normalized deterministically).
    #[must_use]
    pub fn from_roots(roots: &[PathBuf]) -> Self {
        let mut set: BTreeSet<PathBuf> = BTreeSet::new();
        for root in roots {
            if !root.as_os_str().is_empty() {
                set.insert(resolve_path(root));
            }
        }
        Self {
            roots: set.into_iter().collect(),
        }
    }

    /// True iff `resolved_path` lies within one of the declared allowlist roots.
    #[must_use]
    pub fn allows(&self, resolved_path: &Path) -> bool {
        self.roots
            .iter()
            .any(|root| resolved_path.starts_with(root))
    }

    /// True iff `resolved_path` is a directory on the way to a declared root.
    fn leads_to_a_root(&self, resolved_path: &Path) -> bool {
        self.roots
            .iter()
            .any(|root| root != resolved_path && root.starts_with(resolved_path))
    }

    /// Canonical `b3:<hex64>` digest over the sorted allowlist roots.
    #[must_use]
    pub fn digest(&self) -> String {
        let mut buf = String::new();
        for root in &self.roots {
            buf.push_str(&root.to_string_lossy());
            buf.push('\n');
        }
        b3::digest(buf.as_bytes())
    }
}

fn normalize_lexical(path: &Path) -> PathBuf {
    let mut cur = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::Prefix(p) => cur.push(p.as_os_str()),
            Component::RootDir => cur.push(Path::new("/")),
            Component::CurDir => {}
            Component::ParentDir => {
                cur.pop();
            }
            Component::Normal(seg) => cur.push(seg),
        }
    }
    cur
}

/// True iff `lex` is a tracee-relative `/proc/self/<leaf>` or `/proc/thread-self/<leaf>`
/// inspection path (not `root`/`cwd`/`fd` escape portals) that must NOT be canonicalized against
/// the host analyzer's own PID.
fn is_tracee_proc_self_meta(lex: &Path) -> bool {
    let mut comps = lex.components();
    if comps.next() != Some(Component::RootDir) {
        return false;
    }
    if comps.next().and_then(|c| c.as_os_str().to_str()) != Some("proc") {
        return false;
    }
    let Some(pid_seg) = comps.next().and_then(|c| c.as_os_str().to_str()) else {
        return false;
    };
    if !matches!(pid_seg, "self" | "thread-self") {
        return false;
    }
    let Some(leaf) = comps.next().and_then(|c| c.as_os_str().to_str()) else {
        return false;
    };
    !matches!(leaf, "root" | "cwd" | "fd" | "fdinfo")
}

/// Resolve symlinks and `..` / `.` components in POSIX `namei` order so symlink + `../`
/// traversals cannot bypass the allowlist even when the final target no longer exists.
#[must_use]
pub fn resolve_path(path: &Path) -> PathBuf {
    let lex = normalize_lexical(path);
    if is_tracee_proc_self_meta(&lex) {
        return lex;
    }
    if let Ok(canon) = std::fs::canonicalize(path) {
        return canon;
    }
    let mut cur = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::Prefix(p) => cur.push(p.as_os_str()),
            Component::RootDir => cur.push(Path::new("/")),
            Component::CurDir => {}
            Component::ParentDir => {
                if let Ok(canon) = std::fs::canonicalize(&cur) {
                    cur = canon;
                }
                cur.pop();
            }
            Component::Normal(seg) => {
                cur.push(seg);
                if let Ok(canon) = std::fs::canonicalize(&cur) {
                    cur = canon;
                }
            }
        }
    }
    cur
}

fn unescape_strace_quoted(input: &str) -> Option<(String, &str)> {
    let rest = input.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.char_indices();
    while let Some((idx, ch)) = chars.next() {
        if ch == '"' {
            return Some((out, &rest[idx + 1..]));
        }
        if ch == '\\' {
            let Some((_, esc)) = chars.next() else {
                break;
            };
            match esc {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                other => out.push(other),
            }
        } else {
            out.push(ch);
        }
    }
    None
}

fn parse_dirfd_arg<'a>(args: &'a str, pid_cwd: &Path) -> Option<(PathBuf, &'a str)> {
    let trimmed = args.trim_start();
    if let Some(after) = trimmed.strip_prefix("AT_FDCWD") {
        // Newer strace writes `AT_FDCWD</cwd>` under `-y`, which also covers a child that inherited its directory.
        let (dir, after) = match after.strip_prefix('<') {
            Some(annotated) => {
                let (dir, rest) = annotated.split_once('>')?;
                (PathBuf::from(dir), rest)
            }
            None => (pid_cwd.to_path_buf(), after),
        };
        let after = after.trim_start().strip_prefix(',')?.trim_start();
        return Some((dir, after));
    }
    // `strace -y` annotates numeric fds as `3</abs/dir/path>, ...`
    let comma_or_lt = trimmed.find(['<', ','])?;
    if trimmed.as_bytes()[comma_or_lt] == b'<' {
        let after_lt = &trimmed[comma_or_lt + 1..];
        let gt = after_lt.find('>')?;
        let dir_str = &after_lt[..gt];
        let after_gt = after_lt[gt + 1..].trim_start().strip_prefix(',')?.trim_start();
        return Some((PathBuf::from(dir_str), after_gt));
    }
    // Unannotated numeric fd: fall back to pid_cwd rather than dropping the call.
    let after = trimmed[comma_or_lt + 1..].trim_start();
    Some((pid_cwd.to_path_buf(), after))
}

fn parse_pid_and_body(line: &str) -> (u32, &str) {
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix("[pid ")
        && let Some((pid_str, tail)) = rest.split_once(']')
        && let Ok(pid) = pid_str.trim().parse::<u32>()
    {
        return (pid, tail.trim_start());
    }
    if let Some((first, tail)) = trimmed.split_once(char::is_whitespace)
        && let Ok(pid) = first.parse::<u32>()
    {
        return (pid, tail.trim_start());
    }
    (0, trimmed)
}

/// The trace's calls in completion order. Strace splits a call that another process interrupts into
/// `name(args <unfinished ...>` and `<... name resumed>rest`; the halves are joined, so a missing-file probe is
/// still recognised by its result. A call that never resumed is kept: it was attempted.
fn joined_calls(trace_text: &str) -> Vec<(u32, Cow<'_, str>)> {
    let mut calls = Vec::new();
    let mut pending: BTreeMap<u32, &str> = BTreeMap::new();
    for line in trace_text.lines() {
        let (pid, body) = parse_pid_and_body(line);
        if let Some(head) = body.strip_suffix("<unfinished ...>") {
            pending.insert(pid, head.trim_end());
        } else if body.starts_with("<... ") {
            if let (Some(head), Some((_, tail))) = (pending.remove(&pid), body.split_once(" resumed>")) {
                calls.push((pid, Cow::Owned(format!("{head}{tail}"))));
            }
        } else if !body.is_empty() {
            calls.push((pid, Cow::Borrowed(body)));
        }
    }
    calls.extend(pending.into_iter().map(|(pid, head)| (pid, Cow::Borrowed(head))));
    calls
}

/// Whether the trace holds at least one process and records the end of every process it mentions.
fn trace_is_complete(trace_text: &str) -> bool {
    let mut running: BTreeSet<u32> = BTreeSet::new();
    let mut ended = false;
    for line in trace_text.lines() {
        let (pid, body) = parse_pid_and_body(line);
        if body.starts_with("+++ ") && body.ends_with(" +++") {
            running.remove(&pid);
            // A thread that calls execve takes over its leader's pid and gets no exit record of its own.
            let taken_over = body
                .strip_prefix("+++ superseded by execve in pid ")
                .and_then(|rest| rest.strip_suffix(" +++")?.parse::<u32>().ok());
            if let Some(thread) = taken_over {
                running.remove(&thread);
            }
            ended = true;
        } else if !body.is_empty() {
            running.insert(pid);
        }
    }
    ended && running.is_empty()
}

/// Whether a call failed without reading anything: the path is missing (`ENOENT`, `ENOTDIR`), or the caller may not enter
/// it (`EACCES`). A program search tries every `PATH` directory, and a worker's `PATH` can name one that the build user
/// cannot enter, such as root's `~/.cargo/bin`: each probe there is refused, opens nothing and runs nothing.
fn is_benign_missing_probe(body: &str) -> bool {
    if let Some((_, rc)) = body.rsplit_once(" = ") {
        let rc = rc.trim();
        return rc.starts_with("-1 ENOENT")
            || rc.starts_with("-1 ENOTDIR")
            || rc.starts_with("-1 EACCES");
    }
    false
}

fn extract_returned_fd_path(body: &str) -> Option<PathBuf> {
    let (_, rc) = body.rsplit_once(" = ")?;
    let rc = rc.trim();
    if rc.starts_with("-1") {
        return None;
    }
    let lt = rc.find('<')?;
    let after_lt = &rc[lt + 1..];
    let gt = after_lt.find('>')?;
    let inner = &after_lt[..gt];
    if inner.starts_with('/') {
        Some(PathBuf::from(inner))
    } else {
        None
    }
}

/// Parse observed filesystem read paths from `strace -f -y` output (resolving `AT_FDCWD`,
/// `strace -y` `<dirfd>` annotations, `chdir`/`fchdir` per-PID working directories, symlinks,
/// and `..` traversals). Failed probes that read nothing (`-1 ENOENT`, `ENOTDIR`, `EACCES`) are ignored.
#[must_use]
pub fn parse_strace_read_paths(trace_text: &str, default_cwd: &Path) -> Vec<PathBuf> {
    traced_paths(trace_text, default_cwd)
        .into_iter()
        .map(|(path, _)| path)
        .collect()
}

/// The paths of [`parse_strace_read_paths`], each with whether the call only looked the path up: it learned that the
/// path exists, its metadata or its link target, and neither its contents nor a directory's entries.
fn traced_paths(trace_text: &str, default_cwd: &Path) -> Vec<(PathBuf, bool)> {
    let base_cwd = resolve_path(default_cwd);
    let mut cwds: BTreeMap<u32, PathBuf> = BTreeMap::new();
    let mut paths = Vec::new();

    for (pid, call) in joined_calls(trace_text) {
        let body = call.as_ref();
        if is_benign_missing_probe(body) {
            continue;
        }
        let Some((syscall, rest)) = body.split_once('(') else {
            continue;
        };
        let pid_cwd = cwds.get(&pid).cloned().unwrap_or_else(|| base_cwd.clone());
        let lookup = matches!(
            syscall,
            "stat" | "lstat" | "newfstatat" | "statx" | "readlink" | "readlinkat"
        );

        match syscall {
            "chdir" => {
                if let Some((target, _)) = unescape_strace_quoted(rest.trim_start()) {
                    let joined = if Path::new(&target).is_absolute() {
                        PathBuf::from(target)
                    } else {
                        pid_cwd.join(target)
                    };
                    let resolved = resolve_path(&joined);
                    cwds.insert(pid, resolved);
                }
            }
            "fchdir" => {
                let t = rest.trim_start();
                if let Some(lt) = t.find('<')
                    && let Some(gt) = t[lt + 1..].find('>')
                {
                    let dir = &t[lt + 1..lt + 1 + gt];
                    if dir.starts_with('/') {
                        cwds.insert(pid, resolve_path(Path::new(dir)));
                    }
                }
            }
            "openat" | "openat2" | "newfstatat" | "readlinkat" | "statx" | "execveat" => {
                if let Some((dir_base, after_dirfd)) = parse_dirfd_arg(rest, &pid_cwd)
                    && let Some((rel_or_abs, _)) = unescape_strace_quoted(after_dirfd)
                {
                    if !rel_or_abs.is_empty() {
                        let p = Path::new(&rel_or_abs);
                        let combined = if p.is_absolute() {
                            p.to_path_buf()
                        } else {
                            dir_base.join(p)
                        };
                        paths.push((resolve_path(&combined), lookup));
                    } else if dir_base.is_absolute() {
                        paths.push((resolve_path(&dir_base), lookup));
                    }
                }
                if matches!(syscall, "openat" | "openat2")
                    && let Some(fd_path) = extract_returned_fd_path(body)
                {
                    paths.push((resolve_path(&fd_path), false));
                }
            }
            "open" | "stat" | "lstat" | "readlink" | "execve" => {
                if let Some((rel_or_abs, _)) = unescape_strace_quoted(rest.trim_start())
                    && !rel_or_abs.is_empty()
                {
                    let p = Path::new(&rel_or_abs);
                    let combined = if p.is_absolute() {
                        p.to_path_buf()
                    } else {
                        pid_cwd.join(p)
                    };
                    paths.push((resolve_path(&combined), lookup));
                }
                if syscall == "open"
                    && let Some(fd_path) = extract_returned_fd_path(body)
                {
                    paths.push((resolve_path(&fd_path), false));
                }
            }
            _ => {}
        }
    }
    paths
}

/// The other machines the traced processes connected to, as `network:<address>:<port>`. A connection to this machine is
/// left out. One still in progress when the call returns counts, and one that failed reached nobody. An address that
/// cannot be read is reported as strace wrote it. A datagram sent without connecting first is not seen.
fn traced_connections(trace_text: &str) -> BTreeSet<String> {
    let mut reached = BTreeSet::new();
    for (_, call) in joined_calls(trace_text) {
        let Some(rest) = call.strip_prefix("connect(") else {
            continue;
        };
        let (args, result) = rest.rsplit_once(" = ").unwrap_or((rest, ""));
        let failed = result
            .trim()
            .strip_prefix("-1 ")
            .is_some_and(|error| !error.starts_with("EINPROGRESS") && !error.starts_with("EINTR"));
        if failed || !args.contains("sa_family=AF_INET") {
            continue;
        }
        let between = |open: &str, close: char| Some(args.split_once(open)?.1.split_once(close)?.0);
        let address = between("inet_addr(\"", '"')
            .or_else(|| between("inet_pton(AF_INET6, \"", '"'))
            .and_then(|text| text.parse::<std::net::IpAddr>().ok())
            .map(|address| address.to_canonical());
        let port = between("htons(", ')').unwrap_or("?");
        match address {
            Some(address) if address.is_loopback() => {}
            Some(address) => {
                reached.insert(format!("network:{address}:{port}"));
            }
            None => {
                reached.insert(format!("network:{args}"));
            }
        }
    }
    reached
}

/// Classify parsed `strace -f -y` reads against `allowlist` into `ContainmentEvidence::OsTracedLinux`. What another
/// machine sends is never among the declared inputs, so a connection to one is an undeclared read.
///
/// Resolving an allowed path looks up every directory above it, so such a lookup is not an undeclared read. Opening or
/// listing one of those directories is.
#[must_use]
pub fn analyze_strace_reads(
    trace_text: &str,
    default_cwd: &Path,
    allowlist: &TraceAllowlist,
    tool: &str,
) -> ContainmentEvidence {
    let mut observed: BTreeSet<String> = BTreeSet::new();
    let mut undeclared = traced_connections(trace_text);
    for (resolved, lookup) in traced_paths(trace_text, default_cwd) {
        let text = resolved.to_string_lossy().into_owned();
        if allowlist.allows(&resolved) || (lookup && allowlist.leads_to_a_root(&resolved)) {
            observed.insert(text);
        } else {
            undeclared.insert(text);
        }
    }
    ContainmentEvidence::OsTracedLinux {
        tool: tool.to_owned(),
        allowlist_b3: allowlist.digest(),
        observed_reads: observed.into_iter().collect(),
        undeclared_paths: undeclared.into_iter().collect(),
    }
}

/// Evidence from the trace file of one finished command. A trace that could not be read, or that stops before every
/// process in it has ended (a full disk, a killed tracer), can still convict on what it shows, but the absence of an
/// undeclared read in it shows nothing, so it earns no containment credit.
#[must_use]
pub fn evidence_from_trace(
    trace: std::io::Result<String>,
    default_cwd: &Path,
    allowlist: &TraceAllowlist,
    tool: &str,
) -> ContainmentEvidence {
    let unobserved = |reason: String| ContainmentEvidence::CleanExportUnobserved {
        host_os: std::env::consts::OS.to_owned(),
        reason,
    };
    let text = match trace {
        Ok(text) => text,
        Err(e) => return unobserved(format!("the strace output could not be read: {e}")),
    };
    let evidence = analyze_strace_reads(&text, default_cwd, allowlist, tool);
    if evidence.undeclared_reads_detected() || trace_is_complete(&text) {
        evidence
    } else {
        unobserved("the strace output is incomplete: not every traced process has an exit record".to_owned())
    }
}

/// The controls this run enforced, so a policy that requires one the runner does not implement is refused instead of
/// being reported as met. Reaching the receipt at all means the candidate has no GitHub workflow and the checkout was
/// clean at the start.
fn enforced_controls(commands: &[String], dirty_after: bool, out_dir_fresh: bool) -> Vec<String> {
    // `cargo xtask` is the repository alias for `cargo run --package xtask --locked --`.
    let locked = |command: &String| {
        let mut words = command.split_whitespace();
        words.next() == Some("cargo")
            && words.next().is_some_and(|word| word == "xtask" || command.split_whitespace().any(|w| w == "--locked"))
    };
    [
        ("no-github-actions", true),
        ("clean-worktree", !dirty_after),
        ("hermetic-out-dir", out_dir_fresh),
        ("locked-cargo", !commands.is_empty() && commands.iter().all(locked)),
    ]
    .into_iter()
    .filter(|(_, enforced)| *enforced)
    .map(|(control, _)| control.to_owned())
    .collect()
}

/// Merge containment evidence across multiple commands in one qualification run.
fn merge_containment_evidence(evidences: Vec<ContainmentEvidence>) -> ContainmentEvidence {
    let mut observed: BTreeSet<String> = BTreeSet::new();
    let mut undeclared: BTreeSet<String> = BTreeSet::new();
    let mut traced_tool: Option<String> = None;
    let mut allowlist_digests: Vec<String> = Vec::new();
    let mut unobserved: Option<(String, String)> = None;

    for ev in evidences {
        match ev {
            ContainmentEvidence::OsTracedLinux {
                tool,
                allowlist_b3,
                observed_reads,
                undeclared_paths,
            } => {
                if traced_tool.is_none() {
                    traced_tool = Some(tool);
                }
                allowlist_digests.push(allowlist_b3);
                observed.extend(observed_reads);
                undeclared.extend(undeclared_paths);
            }
            ContainmentEvidence::CleanExportUnobserved { host_os, reason } => {
                if unobserved.is_none() {
                    unobserved = Some((host_os, reason));
                }
            }
        }
    }

    if !undeclared.is_empty() {
        let allowlist_b3 = match allowlist_digests.as_slice() {
            [only] => only.clone(),
            many => b3::digest(many.join("\n").as_bytes()),
        };
        return ContainmentEvidence::OsTracedLinux {
            tool: traced_tool.unwrap_or_else(|| "strace".to_owned()),
            allowlist_b3,
            observed_reads: observed.into_iter().collect(),
            undeclared_paths: undeclared.into_iter().collect(),
        };
    }

    if let Some((host_os, reason)) = unobserved {
        return ContainmentEvidence::CleanExportUnobserved { host_os, reason };
    }

    if let Some(tool) = traced_tool {
        let allowlist_b3 = match allowlist_digests.as_slice() {
            [only] => only.clone(),
            many => b3::digest(many.join("\n").as_bytes()),
        };
        ContainmentEvidence::OsTracedLinux {
            tool,
            allowlist_b3,
            observed_reads: observed.into_iter().collect(),
            undeclared_paths: Vec::new(),
        }
    } else {
        ContainmentEvidence::CleanExportUnobserved {
            host_os: std::env::consts::OS.to_owned(),
            reason: "no commands executed".to_owned(),
        }
    }
}

/// Result of running one qualification command inside the clean exported worktree.
#[derive(Debug, Clone)]
pub struct RunnerOutcome {
    pub exit_code: i32,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub containment_evidence: ContainmentEvidence,
}

/// Configuration for `qualify_candidate`.
#[derive(Debug, Clone)]
pub struct QualifyConfig {
    pub repo_root: PathBuf,
    pub candidate_commit: String,
    pub base_commit: String,
    pub out_dir: PathBuf,
    pub policy: QualificationPolicy,
    pub deps_closure: BTreeMap<String, String>,
    pub fixtures: BTreeMap<String, String>,
    /// Optional pre-existing work OUT_DIR to test stale-cache refusal (normally `None` -> fresh).
    pub work_out_dir_override: Option<PathBuf>,
    pub strong_attestation: Option<StrongPrincipalAttestation>,
}

/// Check that a non-bare working checkout has zero modified or untracked files before dispatch.
pub fn ensure_clean_checkout(repo_root: &Path) -> Result<(), DsrError> {
    let is_bare = git_stdout(repo_root, &["rev-parse", "--is-bare-repository"])?;
    if is_bare == "true" {
        return Ok(());
    }
    let status = git_stdout(
        repo_root,
        &[
            "status",
            "--porcelain=v1",
            "--untracked-files=all",
            "--ignore-submodules=none",
        ],
    )?;
    if !status.is_empty() {
        return Err(DsrError::new(
            "dsr/dirty-checkout",
            format!(
                "source checkout `{}` is dirty before qualification dispatch (refused; §47.6 rule 2):\n{status}",
                repo_root.display()
            ),
        ));
    }
    Ok(())
}

/// The exported source files. `unbound` is what stands beside them and answers to a lockfile instead: the pinned clones,
/// which `check-stack-lock` compares with `upstream.lock`, and the website's packages.
fn export_tree_snapshot_b3(export_dir: &Path, unbound: &[PathBuf]) -> Result<String, DsrError> {
    let mut files = Vec::new();
    collect_files_recursive(export_dir, export_dir, unbound, &mut files)?;
    files.sort();
    let mut buf = Vec::new();
    for rel in files {
        let full = export_dir.join(&rel);
        let meta = std::fs::metadata(&full).map_err(|e| {
            DsrError::new(
                "dsr/export-io",
                format!("metadata exported file `{}`: {e}", full.display()),
            )
        })?;
        let bytes = std::fs::read(&full).map_err(|e| {
            DsrError::new(
                "dsr/export-io",
                format!("read exported file `{}`: {e}", full.display()),
            )
        })?;
        let readonly_byte = u8::from(meta.permissions().readonly());
        let mtime_nanos = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0u128, |d| d.as_nanos());
        buf.extend_from_slice(&(rel.len() as u64).to_be_bytes());
        buf.extend_from_slice(rel.as_bytes());
        buf.push(readonly_byte);
        buf.extend_from_slice(&mtime_nanos.to_be_bytes());
        buf.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
        buf.extend_from_slice(&bytes);
    }
    Ok(b3::digest(&buf))
}

fn apply_readonly_perm(path: &Path, is_dir: bool, readonly: bool) -> Result<(), DsrError> {
    let meta = std::fs::symlink_metadata(path)
        .map_err(|e| DsrError::new("dsr/export-io", format!("meta `{}`: {e}", path.display())))?;
    if meta.file_type().is_symlink() {
        return Ok(());
    }
    let mut perms = meta.permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let is_exec = (perms.mode() & 0o100) != 0;
        let mode = match (is_dir, readonly, is_exec) {
            (true, true, _) => 0o500,
            (true, false, _) => 0o700,
            (false, true, true) => 0o500,
            (false, false, true) => 0o700,
            (false, true, false) => 0o400,
            (false, false, false) => 0o600,
        };
        perms.set_mode(mode);
    }
    #[cfg(not(unix))]
    {
        let _ = is_dir;
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(readonly);
    }
    std::fs::set_permissions(path, perms)
        .map_err(|e| DsrError::new("dsr/export-io", format!("chmod `{}`: {e}", path.display())))
}

fn set_tree_readonly(dir: &Path, readonly: bool) -> Result<(), DsrError> {
    let mut stack = vec![dir.to_path_buf()];
    let mut dirs_post = Vec::new();
    while let Some(cur) = stack.pop() {
        if !readonly {
            let _ = apply_readonly_perm(&cur, true, false);
        }
        let rd = std::fs::read_dir(&cur)
            .map_err(|e| DsrError::new("dsr/export-io", format!("read_dir `{}`: {e}", cur.display())))?;
        for entry in rd {
            let entry = entry.map_err(|e| DsrError::new("dsr/export-io", format!("dir entry: {e}")))?;
            let p = entry.path();
            let meta = entry.metadata().map_err(|e| {
                DsrError::new("dsr/export-io", format!("meta `{}`: {e}", p.display()))
            })?;
            if meta.is_dir() {
                stack.push(p);
            } else {
                apply_readonly_perm(&p, false, readonly)?;
            }
        }
        if readonly {
            dirs_post.push(cur);
        }
    }
    // Lock directories bottom-up only when setting readonly so children can be locked first.
    for d in dirs_post.into_iter().rev() {
        apply_readonly_perm(&d, true, true)?;
    }
    Ok(())
}

pub(super) fn ensure_path_outside_repo(path: &Path, canon_repo: &Path) -> Result<(), DsrError> {
    // Walk up to nearest existing ancestor BEFORE creating any directory inside repo_root.
    let mut probe = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    };
    let mut tail = Vec::new();
    while !probe.exists() {
        let Some(name) = probe.file_name() else {
            break;
        };
        tail.push(name.to_os_string());
        let Some(parent) = probe.parent() else {
            break;
        };
        probe = parent.to_path_buf();
    }
    let mut resolved = std::fs::canonicalize(&probe).unwrap_or(probe);
    for seg in tail.into_iter().rev() {
        resolved.push(seg);
    }
    if resolved.starts_with(canon_repo) {
        return Err(DsrError::new(
            "dsr/out-dir-inside-repo",
            format!(
                "qualification directory `{}` must sit outside repo `{}` (§47.6 rule 2/6)",
                resolved.display(),
                canon_repo.display()
            ),
        ));
    }
    Ok(())
}

fn collect_files_recursive(
    base: &Path,
    dir: &Path,
    skip: &[PathBuf],
    out: &mut Vec<String>,
) -> Result<(), DsrError> {
    let rd = std::fs::read_dir(dir).map_err(|e| {
        DsrError::new("dsr/export-io", format!("read_dir `{}`: {e}", dir.display()))
    })?;
    for entry in rd {
        let entry = entry.map_err(|e| DsrError::new("dsr/export-io", format!("dir entry: {e}")))?;
        let p = entry.path();
        let meta = entry
            .metadata()
            .map_err(|e| DsrError::new("dsr/export-io", format!("metadata `{}`: {e}", p.display())))?;
        if skip.contains(&p) {
            continue;
        }
        if meta.is_dir() {
            collect_files_recursive(base, &p, skip, out)?;
        } else if meta.is_file() {
            let rel = p
                .strip_prefix(base)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            out.push(rel);
        }
    }
    Ok(())
}

/// Copy a directory, keeping symlinks as links. On macOS the files share their blocks until one of them changes.
fn copy_tree(from: &Path, to: &Path) -> Result<(), DsrError> {
    let io = |path: &Path, e: std::io::Error| {
        DsrError::new("dsr/export-io", format!("copy `{}`: {e}", path.display()))
    };
    std::fs::create_dir_all(to).map_err(|e| io(to, e))?;
    for entry in std::fs::read_dir(from).map_err(|e| io(from, e))? {
        let entry = entry.map_err(|e| io(from, e))?;
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        let kind = entry.file_type().map_err(|e| io(&src, e))?;
        if kind.is_dir() {
            copy_tree(&src, &dst)?;
        } else if kind.is_symlink() {
            #[cfg(unix)]
            std::fs::read_link(&src)
                .and_then(|target| std::os::unix::fs::symlink(target, &dst))
                .map_err(|e| io(&src, e))?;
        } else {
            std::fs::copy(&src, &dst).map_err(|e| io(&src, e))?;
        }
    }
    Ok(())
}

/// BLAKE3 over a directory's file names and contents.
fn tree_b3(dir: &Path) -> Result<String, DsrError> {
    let mut files = Vec::new();
    collect_files_recursive(dir, dir, &[], &mut files)?;
    files.sort();
    let mut listing = String::new();
    for rel in files {
        let path = dir.join(&rel);
        let bytes = std::fs::read(&path).map_err(|e| {
            DsrError::new("dsr/export-io", format!("read `{}`: {e}", path.display()))
        })?;
        listing.push_str(&format!("{}\t{rel}\n", b3::digest(&bytes)));
    }
    Ok(b3::digest(listing.as_bytes()))
}

/// The `.deps/` clones the candidate's `upstream.lock` pins, by name and revision. One that is absent or stands at
/// another revision refuses. The lane's `check-stack-lock` compares their contents with the locked digests.
fn pinned_clones(repo_root: &Path, candidate: &str) -> Result<BTreeMap<String, String>, DsrError> {
    let Ok(lock) = git_stdout(repo_root, &["show", &format!("{candidate}:upstream.lock")]) else {
        return Ok(BTreeMap::new());
    };
    let mut clones = BTreeMap::new();
    for line in lock.lines() {
        let (name, rev) = match line.split('\t').collect::<Vec<_>>()[..] {
            ["frankensim_rev", rev] => ("frankensim", rev),
            ["clone", name, _, rev, ..] => (name, rev),
            _ => continue,
        };
        validate_sha1("pinned clone", rev)?;
        let dir = repo_root.join(".deps").join(name);
        if !dir.join(".git").exists() {
            return Err(DsrError::new(
                "dsr/pinned-clone-missing",
                format!("`.deps/{name}` is absent, and the candidate's upstream.lock pins `{rev}`"),
            ));
        }
        let head = isolated_git_cmd(&dir)
            .args(["rev-parse", "HEAD"])
            .output()
            .map_err(|e| DsrError::new("dsr/git-failed", format!("spawn git: {e}")))?;
        let head = String::from_utf8_lossy(&head.stdout).trim().to_owned();
        if head != rev {
            return Err(DsrError::new(
                "dsr/pinned-clone-moved",
                format!(
                    "`.deps/{name}` is at `{head}`, and the candidate's upstream.lock pins `{rev}`"
                ),
            ));
        }
        clones.insert(name.to_owned(), rev.to_owned());
    }
    Ok(clones)
}

/// Give the exported website what `web-gates` runs with and Git does not track: the packages its lockfile pins, without
/// running their scripts, and the engine from the built site, whose digest the gate compares with the reviewed one.
/// Returns the packages' directory.
fn install_web_inputs(web: &Path, site: &Path) -> Result<PathBuf, DsrError> {
    let fail = |detail: String| DsrError::new("dsr/web-inputs", detail);
    let assets = site.join("assets");
    let mut engines = Vec::new();
    let entries = std::fs::read_dir(&assets)
        .map_err(|e| fail(format!("read `{}`: {e}", assets.display())))?;
    for entry in entries {
        let path = entry
            .map_err(|e| fail(format!("read `{}`: {e}", assets.display())))?
            .path();
        let is_engine = path
            .file_name()
            .and_then(OsStr::to_str)
            .is_some_and(|name| name.starts_with("engine-") && name.ends_with(".wasm"));
        if is_engine {
            engines.push(path);
        }
    }
    let [engine] = &engines[..] else {
        return Err(fail(format!(
            "`{}` holds {} engine modules, and a built site has one",
            assets.display(),
            engines.len()
        )));
    };
    let pkg = web.join("wasm/pkg");
    std::fs::create_dir_all(&pkg)
        .and_then(|()| std::fs::copy(engine, pkg.join("engine.wasm")))
        .map_err(|e| fail(format!("copy `{}`: {e}", engine.display())))?;
    let out = Command::new("bun")
        .args([
            "install",
            "--frozen-lockfile",
            "--production",
            "--ignore-scripts",
        ])
        .current_dir(web)
        .output()
        .map_err(|e| fail(format!("spawn bun: {e}")))?;
    if !out.status.success() {
        return Err(fail(format!(
            "bun install: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(web.join("node_modules"))
}

/// Make `dir` a Git directory that answers questions about the candidate and cannot change anything. HEAD is the
/// candidate, the objects are the checkout's own, and every file and directory is read-only.
fn read_only_git_dir(repo_root: &Path, candidate: &str, dir: &Path) -> Result<(), DsrError> {
    let io = |e: std::io::Error| {
        DsrError::new(
            "dsr/export-io",
            format!("git directory `{}`: {e}", dir.display()),
        )
    };
    let query = [
        "rev-parse",
        "--path-format=absolute",
        "--git-path",
        "objects",
    ];
    let objects = git_stdout(repo_root, &query)?;
    for sub in ["objects/info", "refs"] {
        std::fs::create_dir_all(dir.join(sub)).map_err(io)?;
    }
    for (name, text) in [
        ("HEAD", format!("{candidate}\n")),
        (
            "config",
            "[core]\n\trepositoryformatversion = 0\n\tbare = false\n".to_owned(),
        ),
        ("objects/info/alternates", format!("{objects}\n")),
    ] {
        std::fs::write(dir.join(name), text).map_err(io)?;
    }
    let read = isolated_git_cmd(repo_root)
        .env("GIT_DIR", dir)
        .args(["read-tree", candidate])
        .output()
        .map_err(io)?;
    if !read.status.success() {
        return Err(DsrError::new(
            "dsr/git-failed",
            format!(
                "git read-tree {candidate}: {}",
                String::from_utf8_lossy(&read.stderr).trim()
            ),
        ));
    }
    set_tree_readonly(dir, true)
}

/// Export `commit` from `repo_root` into a clean directory outside `repo_root` via `git ls-tree` +
/// `git cat-file blob` (std-only, works on bare and non-bare repos without tar dependency).
pub fn export_clean_worktree(
    repo_root: &Path,
    commit: &str,
    dest_dir: &Path,
) -> Result<(), DsrError> {
    validate_sha1("commit", commit)?;
    std::fs::create_dir_all(dest_dir).map_err(|e| {
        DsrError::new(
            "dsr/export-io",
            format!("create clean export dir `{}`: {e}", dest_dir.display()),
        )
    })?;
    let ls = git_bytes(repo_root, &["ls-tree", "-r", "-z", commit])?;
    for rec in ls.split(|&b| b == 0).filter(|s| !s.is_empty()) {
        let rec_str = std::str::from_utf8(rec)
            .map_err(|_| DsrError::new("dsr/export-utf8", "non-UTF-8 ls-tree entry"))?;
        let Some((meta, rel_path)) = rec_str.split_once('\t') else {
            return Err(DsrError::new(
                "dsr/export-parse",
                format!("malformed ls-tree entry `{rec_str}`"),
            ));
        };
        let cols: Vec<&str> = meta.split_whitespace().collect();
        if cols.len() != 3 || cols[1] != "blob" {
            continue;
        }
        if Path::new(rel_path).is_absolute()
            || Path::new(rel_path)
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::RootDir))
        {
            return Err(DsrError::new(
                "dsr/export-unsafe-path",
                format!("unsafe path `{rel_path}` in git tree"),
            ));
        }
        let blob_bytes = git_bytes(repo_root, &["cat-file", "blob", cols[2]])?;
        let target = dest_dir.join(rel_path);
        if let Some(par) = target.parent() {
            std::fs::create_dir_all(par).map_err(|e| {
                DsrError::new("dsr/export-io", format!("mkdir `{}`: {e}", par.display()))
            })?;
        }
        std::fs::write(&target, &blob_bytes).map_err(|e| {
            DsrError::new(
                "dsr/export-io",
                format!("write exported `{}`: {e}", target.display()),
            )
        })?;
        #[cfg(unix)]
        if cols[0] == "100755" {
            use std::os::unix::fs::PermissionsExt as _;
            let mut perms = std::fs::metadata(&target)
                .map_err(|e| DsrError::new("dsr/export-io", format!("meta `{}`: {e}", target.display())))?
                .permissions();
            perms.set_mode(0o700);
            std::fs::set_permissions(&target, perms)
                .map_err(|e| DsrError::new("dsr/export-io", format!("chmod `{}`: {e}", target.display())))?;
        }
    }
    Ok(())
}

/// Execute hermetic qualification over `cfg` using `runner(export_dir, fresh_out_dir, command)` and
/// write `qualification.json` to `cfg.out_dir/qualification.json` outside the candidate tree.
pub fn qualify_candidate_with<F>(
    cfg: &QualifyConfig,
    runner: F,
) -> Result<(QualificationReceipt, PathBuf), DsrError>
where
    F: FnMut(&Path, &Path, &str) -> Result<RunnerOutcome, DsrError>,
{
    qualify_with_site(cfg, None, runner)
}

/// [`qualify_candidate_with`], and the export can check the website built at `site`.
fn qualify_with_site<F>(
    cfg: &QualifyConfig,
    site: Option<&Path>,
    mut runner: F,
) -> Result<(QualificationReceipt, PathBuf), DsrError>
where
    F: FnMut(&Path, &Path, &str) -> Result<RunnerOutcome, DsrError>,
{
    cfg.policy.validate(cfg.strong_attestation.as_ref())?;
    validate_sha1("candidate_commit", &cfg.candidate_commit)?;
    validate_sha1("base_commit", &cfg.base_commit)?;

    // 1. Refuse pre-existing dirty checkout before dispatch (§47.6 rule 2).
    ensure_clean_checkout(&cfg.repo_root)?;

    // 2. Refuse any candidate tracking `.github/workflows/` (§47.6 rule 1, AR04).
    check_no_github_workflows(&cfg.repo_root, &cfg.candidate_commit)?;
    ensure_policy_toolchain(&cfg.repo_root, &cfg.candidate_commit, &cfg.policy.toolchain)?;

    // 3. Ensure `out_dir` sits outside `repo_root` BEFORE creating it so a refused path leaves
    //    zero footprint inside the repository (§47.6 rule 2/6).
    let canon_repo = std::fs::canonicalize(&cfg.repo_root).map_err(|e| {
        DsrError::new("dsr/repo-io", format!("canonicalize repo_root: {e}"))
    })?;
    ensure_path_outside_repo(&cfg.out_dir, &canon_repo)?;
    std::fs::create_dir_all(&cfg.out_dir).map_err(|e| {
        DsrError::new(
            "dsr/out-dir-io",
            format!("create out_dir `{}`: {e}", cfg.out_dir.display()),
        )
    })?;
    let canon_out = std::fs::canonicalize(&cfg.out_dir).map_err(|e| {
        DsrError::new("dsr/out-dir-io", format!("canonicalize out_dir: {e}"))
    })?;
    if canon_out.starts_with(&canon_repo) {
        return Err(DsrError::new(
            "dsr/out-dir-inside-repo",
            format!(
                "qualification out_dir `{}` must sit outside repo `{}` (§47.6 rule 2/6)",
                canon_out.display(),
                canon_repo.display()
            ),
        ));
    }

    // 4. Export candidate commit into clean scratch worktree outside repo + prepare fresh OUT_DIR.
    let seq = QUALIFY_SEQ.fetch_add(1, Ordering::Relaxed);
    let scratch_base = std::env::temp_dir().join(format!(
        "fchem_dsr_qualify_{}_{}",
        std::process::id(),
        seq
    ));
    // Cargo merges `.cargo/config.toml` from every parent directory, so an export inside the checkout would read it.
    ensure_path_outside_repo(&scratch_base, &canon_repo)?;
    let export_dir = scratch_base.join("export");
    let work_out_dir = cfg
        .work_out_dir_override
        .clone()
        .unwrap_or_else(|| scratch_base.join("out_dir"));
    std::fs::create_dir_all(&work_out_dir).map_err(|e| {
        DsrError::new(
            "dsr/out-dir-io",
            format!("create work OUT_DIR `{}`: {e}", work_out_dir.display()),
        )
    })?;

    // Hermetic stale-cache guard (R6X E08): OUT_DIR MUST be empty before execution!
    let out_dir_fresh = std::fs::read_dir(&work_out_dir)
        .map_err(|e| DsrError::new("dsr/out-dir-io", format!("read work OUT_DIR: {e}")))?
        .next()
        .is_none();

    export_clean_worktree(&cfg.repo_root, &cfg.candidate_commit, &export_dir)?;
    // Real copies: `check-stack-lock` refuses a linked clone, because a path that leaves the checkout cannot vouch for
    // the package it stands for.
    let mut unbound = Vec::new();
    for name in cfg
        .deps_closure
        .iter()
        .filter(|(_, pin)| !pin.starts_with("b3:"))
        .map(|(name, _)| name)
    {
        let clone = export_dir.join(".deps").join(name);
        copy_tree(&cfg.repo_root.join(".deps").join(name), &clone)?;
        unbound.push(clone);
    }
    let web = export_dir.join("web");
    if let Some(site) = site
        && web.join("bun.lock").is_file()
    {
        unbound.push(install_web_inputs(&web, site)?);
    }
    // Lock exported files/dirs read-only before running to prevent mutate-then-restore,
    // and bind both bytes, readonly bit, and mtime in pre/post snapshots!
    set_tree_readonly(&export_dir, true)?;
    let pre_export_b3 = export_tree_snapshot_b3(&export_dir, &unbound)?;
    let candidate_tree = git_stdout(
        &cfg.repo_root,
        &["rev-parse", &format!("{}^{{tree}}", cfg.candidate_commit)],
    )?;

    let inputs = collect_commit_execution_inputs(
        &cfg.repo_root,
        &cfg.candidate_commit,
        &cfg.policy,
        cfg.deps_closure.clone(),
        cfg.fixtures.clone(),
    )?;
    let input_digest = compute_execution_input_digest(&inputs);

    // 5. Execute commands inside clean exported worktree.
    let mut cmd_records = Vec::with_capacity(cfg.policy.commands.len());
    let mut containment_evidences = Vec::with_capacity(cfg.policy.commands.len());
    let mut any_failed = false;

    if out_dir_fresh {
        for cmd_str in &cfg.policy.commands {
            let outcome = runner(&export_dir, &work_out_dir, cmd_str)?;
            if outcome.exit_code != 0 {
                any_failed = true;
            }
            containment_evidences.push(outcome.containment_evidence);
            let mut combined = outcome.stdout.clone();
            combined.extend_from_slice(&outcome.stderr);
            // The receipt records this file's SHA-256. Without the file, a failure could not be diagnosed.
            let log = canon_out.join(command_log(cmd_records.len()));
            std::fs::write(&log, &combined).map_err(|e| {
                DsrError::new("dsr/out-dir-io", format!("write `{}`: {e}", log.display()))
            })?;
            cmd_records.push(CommandRecord {
                command: cmd_str.clone(),
                exit_code: outcome.exit_code,
                stdout_b3: b3::digest(&outcome.stdout),
                stderr_b3: b3::digest(&outcome.stderr),
                log_sha256: sha256_hex(&combined),
            });
        }
    } else {
        any_failed = true;
    }

    let containment_evidence = merge_containment_evidence(containment_evidences);
    let undeclared_reads = containment_evidence.undeclared_reads_detected();

    // Check post-run export tree invariance (bytes + readonly bit + mtime catches mutate-then-restore).
    let post_export_b3 = export_tree_snapshot_b3(&export_dir, &unbound)?;
    let source_mutated = post_export_b3 != pre_export_b3;
    let dirty_after = ensure_clean_checkout(&cfg.repo_root).is_err();

    // The lane's log and journey receipts go beside the qualification receipt before the scratch directory goes away.
    let ledger = work_out_dir.join("ledger");
    if ledger.is_dir() {
        copy_tree(&ledger, &canon_out.join("ledger"))?;
    }
    for dir in [export_dir, work_out_dir.join(LANE_GIT_DIR)] {
        let _ = set_tree_readonly(&dir, false);
    }
    let _ = std::fs::remove_dir_all(&scratch_base);

    let qualified =
        out_dir_fresh && !any_failed && !undeclared_reads && !source_mutated && !dirty_after;

    let receipt = QualificationReceipt {
        schema: "fchem.dsr.qualification.v1".to_owned(),
        writer_authority_id: cfg.policy.authority_id.clone(),
        separation_mode: cfg.policy.separation_mode,
        candidate_commit: cfg.candidate_commit.clone(),
        candidate_tree,
        base_commit: cfg.base_commit.clone(),
        execution_input_digest: input_digest,
        policy_digest: cfg.policy.canonical_digest(),
        toolchain: cfg.policy.toolchain.clone(),
        features: cfg.policy.features.clone(),
        locks: inputs.locks,
        deps_closure: inputs.deps_closure,
        controls_executed: enforced_controls(&cfg.policy.commands, dirty_after, out_dir_fresh),
        commands: cmd_records,
        dirty_before: false,
        dirty_after,
        github_actions_run_id: None,
        out_dir_fresh,
        containment_evidence,
        undeclared_reads_detected: undeclared_reads,
        source_mutated_during_build: source_mutated,
        qualified,
    };

    let receipt_path = canon_out.join("qualification.json");
    std::fs::write(&receipt_path, format!("{}\n", receipt.to_json())).map_err(|e| {
        DsrError::new(
            "dsr/write-receipt",
            format!("write `{}`: {e}", receipt_path.display()),
        )
    })?;

    Ok((receipt, receipt_path))
}

/// Check whether `strace` is available on Linux and return its version banner.
fn probe_linux_strace() -> Option<String> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let out = Command::new("strace").arg("--version").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let first_line = String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()
        .unwrap_or("strace")
        .trim()
        .to_owned();
    Some(if first_line.is_empty() {
        "strace".to_owned()
    } else {
        first_line
    })
}

/// The variables a qualified command takes over from the caller, besides rch's own `RCH_*`: where its tools, home and
/// scratch are, and how much it may use at once. Any other could change what the lane checks (`RUSTFLAGS`,
/// `RUSTUP_TOOLCHAIN`, `FCHEM_EVAL_DATE`) or send a read outside the export (`LD_LIBRARY_PATH`, `PWD`), and the receipt
/// would not show it.
const KEPT_VARIABLES: [&str; 19] = [
    "PATH",
    "HOME",
    "USER",
    "LOGNAME",
    "SHELL",
    "TERM",
    "TZ",
    "LANG",
    "LC_ALL",
    "LC_CTYPE",
    "TMPDIR",
    "BUILD_SSD",
    "SSH_AUTH_SOCK",
    "CARGO_HOME",
    "RUSTUP_HOME",
    "CARGO_BUILD_JOBS",
    "RUST_TEST_THREADS",
    "RAYON_NUM_THREADS",
    "FCHEM_LANE_JOBS",
];

fn kept_environment() -> Vec<(OsString, OsString)> {
    std::env::vars_os()
        .filter(|(name, _)| {
            name.to_str()
                .is_some_and(|name| name.starts_with("RCH_") || KEPT_VARIABLES.contains(&name))
        })
        .collect()
}

/// The receipt names the policy's toolchain, so the candidate's own `rust-toolchain.toml` must ask for that one.
fn ensure_policy_toolchain(
    repo_root: &Path,
    candidate: &str,
    toolchain: &str,
) -> Result<(), DsrError> {
    let Ok(text) = git_stdout(
        repo_root,
        &["show", &format!("{candidate}:rust-toolchain.toml")],
    ) else {
        return Ok(());
    };
    let doc = parse_toml(&text).unwrap_or_default();
    let channel = doc
        .get("toolchain")
        .and_then(TomlValue::as_table)
        .and_then(|table| table.get("channel"))
        .and_then(TomlValue::as_str);
    if channel == Some(toolchain) {
        return Ok(());
    }
    Err(DsrError::new(
        "dsr/toolchain-mismatch",
        format!(
            "the policy qualifies with `{toolchain}`, and the candidate's rust-toolchain.toml asks for {channel:?}"
        ),
    ))
}

/// Start `program` so that a read-only file refuses a write. File modes alone protect the export and the Git directory,
/// and root ignores them. Some workers run their jobs as root, so there the program, and all that it starts, loses that
/// one privilege. If `setpriv` cannot take it away, the program does not start.
fn command_bound_by_file_modes(program: &str) -> Command {
    #[cfg(unix)]
    if cfg!(target_os = "linux") {
        use std::os::unix::fs::MetadataExt;
        // `/proc/self` belongs to the user this process runs as.
        if !std::fs::metadata("/proc/self").is_ok_and(|me| me.uid() != 0) {
            let mut command = Command::new("setpriv");
            command.args(["--bounding-set=-dac_override", "--inh-caps=-dac_override", program]);
            return command;
        }
    }
    Command::new(program)
}

/// Execute `program args...` inside `export_dir` with honest read-containment observation:
/// - On Linux with `strace` available: executes under `strace -f -y` over [`TRACED_CALLS`], canonicalizes all read
///   paths, and returns `ContainmentEvidence::OsTracedLinux` when the trace is complete.
/// - On macOS or hosts lacking `strace`, or when the trace is unreadable or cut short: honestly records
///   `ContainmentEvidence::CleanExportUnobserved` (never claiming OS-traced containment).
///
/// Of the caller's environment only [`KEPT_VARIABLES`] and rch's own reach the program.
pub fn run_command_with_containment(
    export_dir: &Path,
    fresh_out_dir: &Path,
    program: &str,
    args: &[&str],
    extra_allowlist_roots: &[PathBuf],
) -> Result<RunnerOutcome, DsrError> {
    run_contained(
        export_dir,
        fresh_out_dir,
        program,
        args,
        extra_allowlist_roots,
        &[],
    )
}

fn run_contained(
    export_dir: &Path,
    fresh_out_dir: &Path,
    program: &str,
    args: &[&str],
    extra_allowlist_roots: &[PathBuf],
    env: &[(&str, &OsStr)],
) -> Result<RunnerOutcome, DsrError> {
    let allowlist = TraceAllowlist::for_clean_export(export_dir, fresh_out_dir, extra_allowlist_roots);
    if let Some(strace_banner) = probe_linux_strace() {
        let trace_seq = QUALIFY_SEQ.fetch_add(1, Ordering::Relaxed);
        let trace_base = std::env::var_os("BUILD_SSD")
            .map(PathBuf::from)
            .filter(|p| p.is_dir())
            .or_else(|| fresh_out_dir.parent().map(Path::to_path_buf))
            .unwrap_or_else(std::env::temp_dir);
        let trace_file = trace_base.join(format!(
            "fchem_dsr_strace_{}_{}.log",
            std::process::id(),
            trace_seq
        ));

        // Git reads its ignore file, and Cargo's Git library its settings, from the home directory whatever
        // `GIT_CONFIG_GLOBAL` says. Those are not the candidate's, so the command gets a home that holds only links to
        // Cargo's and rustup's directories: a worker's `cargo` can be a wrapper that runs `$HOME/.cargo/bin/cargo`.
        let home = fresh_out_dir.join("home");
        let home_io = |e: std::io::Error| {
            DsrError::new("dsr/out-dir-io", format!("prepare `{}`: {e}", home.display()))
        };
        std::fs::create_dir_all(&home).map_err(home_io)?;
        let mut tool_homes = Vec::new();
        if let Some(user) = std::env::var_os("HOME") {
            for (key, dir) in [("CARGO_HOME", ".cargo"), ("RUSTUP_HOME", ".rustup")] {
                let own = Path::new(&user).join(dir);
                let link = home.join(dir);
                #[cfg(unix)]
                if own.is_dir() && !link.exists() {
                    std::os::unix::fs::symlink(&own, &link).map_err(home_io)?;
                }
                tool_homes.push((key, std::env::var_os(key).unwrap_or(own.into_os_string())));
            }
        }

        let out = command_bound_by_file_modes("strace")
            .args([
                "-f",
                "-y",
                "-e",
                TRACED_CALLS,
                "-o",
            ])
            .arg(&trace_file)
            .arg("--")
            .arg(program)
            .args(args)
            .current_dir(export_dir)
            .env_clear()
            .envs(kept_environment())
            .env("OUT_DIR", fresh_out_dir)
            .env("CARGO_TARGET_DIR", fresh_out_dir.join("target"))
            // A build directory set outside would be shared, or lie in the read-only export.
            .env("CARGO_BUILD_BUILD_DIR", fresh_out_dir.join("target"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("HOME", &home)
            .envs(tool_homes)
            .envs(env.iter().copied())
            .output()
            .map_err(|e| DsrError::new("dsr/runner-spawn", format!("spawn strace {program}: {e}")))?;

        let trace = std::fs::read_to_string(&trace_file);
        let _ = std::fs::remove_file(&trace_file);
        let containment_evidence =
            evidence_from_trace(trace, export_dir, &allowlist, &strace_banner);

        return Ok(RunnerOutcome {
            exit_code: out.status.code().unwrap_or(1),
            stdout: out.stdout,
            stderr: out.stderr,
            containment_evidence,
        });
    }

    let out = command_bound_by_file_modes(program)
        .args(args)
        .current_dir(export_dir)
        .env_clear()
        .envs(kept_environment())
        .env("OUT_DIR", fresh_out_dir)
        .env("CARGO_TARGET_DIR", fresh_out_dir.join("target"))
        .env("CARGO_BUILD_BUILD_DIR", fresh_out_dir.join("target"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .envs(env.iter().copied())
        .output()
        .map_err(|e| DsrError::new("dsr/runner-spawn", format!("spawn {program}: {e}")))?;

    let reason = if cfg!(target_os = "linux") {
        "strace not available on PATH; clean-export isolation only (not eligible for G-SUB-103 hard-containment credit)"
    } else {
        "non-Linux host without Linux strace containment; clean-export isolation only (not eligible for G-SUB-103 hard-containment credit)"
    };
    Ok(RunnerOutcome {
        exit_code: out.status.code().unwrap_or(1),
        stdout: out.stdout,
        stderr: out.stderr,
        containment_evidence: ContainmentEvidence::CleanExportUnobserved {
            host_os: std::env::consts::OS.to_owned(),
            reason: reason.to_owned(),
        },
    })
}

/// The merge lane's Git directory, under the fresh `OUT_DIR`.
const LANE_GIT_DIR: &str = "git";

/// What the merge lane needs and the exported files do not hold.
struct LaneInputs {
    repo_root: PathBuf,
    candidate: String,
    base: String,
    /// The policy's toolchain.
    toolchain: String,
    /// The candidate's built website, which `web-gates` checks.
    site: Option<PathBuf>,
    /// Send the lane to an rch worker instead of starting it here.
    on_worker: bool,
}

/// The one policy command that `lane_job.py` runs on a worker.
const MERGE_LANE: &str = "cargo xtask ci --lane merge";

/// Run the merge lane as one rch job. A worker holds neither this repository's history nor `fresh_out_dir`, so the
/// candidate's own `lane_job.py` sends an export that carries the history and the site, and brings the lane's log back
/// to `fresh_out_dir/ledger`.
fn run_lane_on_worker(
    lane: &LaneInputs,
    export_dir: &Path,
    fresh_out_dir: &Path,
) -> Result<RunnerOutcome, DsrError> {
    let mut job = Command::new("python3");
    job.env_clear()
        .envs(kept_environment())
        .arg("-I")
        .arg(export_dir.join("docs/delivery/records/lane_job.py"))
        .args(["remote", &lane.candidate, "--base", &lane.base, "--repo"])
        .arg(&lane.repo_root)
        .arg("--dest")
        .arg(fresh_out_dir);
    if let Some(site) = &lane.site {
        job.arg("--site").arg(site);
    }
    let out = job
        .output()
        .map_err(|e| DsrError::new("dsr/runner-spawn", format!("spawn python3: {e}")))?;
    Ok(RunnerOutcome {
        exit_code: out.status.code().unwrap_or(1),
        stdout: out.stdout,
        stderr: out.stderr,
        containment_evidence: ContainmentEvidence::CleanExportUnobserved {
            host_os: std::env::consts::OS.to_owned(),
            reason: "the lane ran on an rch worker without a read trace; not eligible for G-SUB-103 hard-containment credit"
                .to_owned(),
        },
    })
}

/// Default production runner executing `cargo xtask ci --lane merge` inside the clean export.
fn run_default_cargo_ci(
    lane: &LaneInputs,
    export_dir: &Path,
    fresh_out_dir: &Path,
    cmd_str: &str,
) -> Result<RunnerOutcome, DsrError> {
    let tokens: Vec<&str> = cmd_str.split_whitespace().collect();
    if tokens.first().copied() != Some("cargo") {
        return Err(DsrError::new(
            "dsr/unsupported-command",
            format!("default runner only executes `cargo ...` commands, got `{cmd_str}`"),
        ));
    }
    let git_dir = fresh_out_dir.join(LANE_GIT_DIR);
    if !git_dir.exists() {
        read_only_git_dir(&lane.repo_root, &lane.candidate, &git_dir)?;
    }
    let objects = std::fs::read_to_string(git_dir.join("objects/info/alternates"))
        .map_err(|e| DsrError::new("dsr/export-io", format!("read alternates: {e}")))?;
    let site = fresh_out_dir.join("web/out");
    if let Some(built) = &lane.site
        && !site.exists()
    {
        copy_tree(built, &site)?;
    }
    let temporary = fresh_out_dir.join("tmp");
    std::fs::create_dir_all(&temporary).map_err(|e| {
        DsrError::new(
            "dsr/out-dir-io",
            format!("create `{}`: {e}", temporary.display()),
        )
    })?;
    let mut extra_roots = vec![PathBuf::from(objects.trim_end())];
    for env_key in ["CARGO_HOME", "RUSTUP_HOME"] {
        if let Some(val) = std::env::var_os(env_key) {
            extra_roots.push(PathBuf::from(val));
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let h = PathBuf::from(home);
        extra_roots.push(h.join(".cargo"));
        extra_roots.push(h.join(".rustup"));
    }
    if let Ok(sysroot) = Command::new("rustc").args(["--print", "sysroot"]).output()
        && sysroot.status.success()
    {
        let s = String::from_utf8_lossy(&sysroot.stdout).trim().to_owned();
        if !s.is_empty() {
            extra_roots.push(PathBuf::from(s));
        }
    }
    run_contained(
        export_dir,
        fresh_out_dir,
        "cargo",
        &tokens[1..],
        &extra_roots,
        &[
            ("RUSTUP_TOOLCHAIN", OsStr::new(&lane.toolchain)),
            ("GIT_DIR", git_dir.as_os_str()),
            // Absolute, so that a fixture directory inside the lane is not taken for the candidate's work tree.
            ("GIT_WORK_TREE", export_dir.as_os_str()),
            ("GIT_OPTIONAL_LOCKS", OsStr::new("0")),
            ("FCHEM_GIT_REV", OsStr::new(&lane.candidate)),
            ("FCHEM_MERGE_BASE", OsStr::new(&lane.base)),
            // The export is read-only, so the lane writes its log and journey receipts here.
            (crate::ci::cli::OUT_ROOT_ENV, fresh_out_dir.as_os_str()),
            // The read trace allows this directory and not the system's `/tmp`, which other processes write to.
            ("TMPDIR", temporary.as_os_str()),
        ],
    )
}

/// CLI entrypoint for `cargo xtask dsr-qualify`.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let mut candidate: Option<String> = None;
    let mut repo_arg: Option<PathBuf> = None;
    let mut base_arg: Option<String> = None;
    let mut site: Option<PathBuf> = None;
    let mut on_worker = false;
    let mut policy_arg: Option<PathBuf> = None;
    let mut out_dir_arg: Option<PathBuf> = None;
    let mut authority_arg: Option<String> = None;
    let mut check_only = false;
    let mut json_mode = false;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{DSR_QUALIFY_USE}");
                return Ok(0);
            }
            "--json" => {
                json_mode = true;
                i += 1;
            }
            "--check-only" => {
                check_only = true;
                i += 1;
            }
            "--on-worker" => {
                on_worker = true;
                i += 1;
            }
            "--repo" => repo_arg = next_path(args, &mut i, "--repo")?,
            "--base" => base_arg = Some(next_arg(args, &mut i, "--base")?.to_owned()),
            "--site" => site = next_path(args, &mut i, "--site")?,
            "--policy" => policy_arg = next_path(args, &mut i, "--policy")?,
            "--out-dir" => out_dir_arg = next_path(args, &mut i, "--out-dir")?,
            "--authority-id" => {
                authority_arg = Some(next_arg(args, &mut i, "--authority-id")?.to_owned());
            }
            tok if !tok.starts_with('-') && candidate.is_none() => {
                candidate = Some(tok.to_owned());
                i += 1;
            }
            other => {
                return Err(format!(
                    "unknown option `{other}` for `dsr-qualify`\n\n{DSR_QUALIFY_USE}"
                ));
            }
        }
    }

    let candidate_commit = candidate.ok_or_else(|| {
        format!("missing required <CANDIDATE_SHA1> argument\n\n{DSR_QUALIFY_USE}")
    })?;
    let repo_root =
        repo_arg.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let policy = match policy_arg {
        Some(ref p) => QualificationPolicy::load_outside_tree(p, Some(&repo_root))
            .map_err(|e| e.to_string())?,
        None => QualificationPolicy::default_cooperative(
            authority_arg.unwrap_or_else(|| "fchem-installed-authority-v1".to_owned()),
        ),
    };
    if on_worker && policy.commands != [MERGE_LANE] {
        return Err(format!(
            "`--on-worker` runs only `{MERGE_LANE}`, and the policy lists {:?}\n\n{DSR_QUALIFY_USE}",
            policy.commands
        ));
    }
    let base_commit = match base_arg {
        Some(b) => b,
        None => git_cmd(&repo_root)
            .args(["rev-parse", "refs/heads/main"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .unwrap_or_else(|| candidate_commit.clone()),
    };

    if base_commit == candidate_commit {
        return Err(format!(
            "the base is the candidate `{candidate_commit}` itself, so the merge lane has nothing to compare it with; \
             pass `--base` with the last commit before it that was merged\n\n{DSR_QUALIFY_USE}"
        ));
    }

    if check_only {
        let res = validate_sha1("candidate_commit", &candidate_commit)
            .and_then(|()| validate_sha1("base_commit", &base_commit))
            .and_then(|()| ensure_clean_checkout(&repo_root))
            .and_then(|()| check_no_github_workflows(&repo_root, &candidate_commit))
            .and_then(|()| policy.validate(None))
            .and_then(|()| {
                if let Some(ref od) = out_dir_arg {
                    let canon_repo = std::fs::canonicalize(&repo_root).map_err(|e| {
                        DsrError::new("dsr/repo-io", format!("canonicalize repo_root: {e}"))
                    })?;
                    ensure_path_outside_repo(od, &canon_repo)?;
                }
                Ok(())
            });
        let ok = res.is_ok();
        let text = match &res {
            Ok(()) => format!(
                "PASS xtask dsr-qualify --check-only: candidate={candidate_commit}, authority={}\n",
                policy.authority_id
            ),
            Err(e) => format!("FAIL xtask dsr-qualify --check-only: {e}\n"),
        };
        let json = match &res {
            Ok(()) => format!(
                "{{\"ok\":true,\"candidate\":{},\"authority\":{}}}",
                crate::json::format_json_string(&candidate_commit),
                crate::json::format_json_string(&policy.authority_id)
            ),
            Err(e) => format!(
                "{{\"ok\":false,\"rule\":\"{}\",\"detail\":{}}}",
                e.rule,
                crate::json::format_json_string(&e.detail)
            ),
        };
        return Ok(emit(ok, &text, &json, json_mode, out, err));
    }

    let out_dir = out_dir_arg.unwrap_or_else(|| {
        std::env::temp_dir().join(format!("fchem_dsr_run_{}", std::process::id()))
    });
    // Everything the lane reads besides the candidate's own files is named in the receipt and bound by its digest.
    let mut deps_closure =
        pinned_clones(&repo_root, &candidate_commit).map_err(|e| e.to_string())?;
    if let Some(dir) = &site {
        deps_closure.insert(
            "web/out".to_owned(),
            tree_b3(dir).map_err(|e| e.to_string())?,
        );
    }
    let lane = LaneInputs {
        repo_root: repo_root.clone(),
        candidate: candidate_commit.clone(),
        base: base_commit.clone(),
        toolchain: policy.toolchain.clone(),
        site: site.clone(),
        on_worker,
    };
    let cfg = QualifyConfig {
        repo_root,
        candidate_commit,
        base_commit,
        out_dir,
        policy,
        deps_closure,
        fixtures: BTreeMap::new(),
        work_out_dir_override: None,
        strong_attestation: None,
    };
    let run = |export: &Path, out: &Path, command: &str| {
        if lane.on_worker {
            run_lane_on_worker(&lane, export, out)
        } else {
            run_default_cargo_ci(&lane, export, out, command)
        }
    };
    match qualify_with_site(&cfg, site.as_deref(), run) {
        Ok((receipt, path)) => {
            let text = format!(
                "{} xtask dsr-qualify (G-SUB-103): candidate={}, digest={}, receipt={}\n",
                if receipt.qualified { "PASS" } else { "FAIL" },
                receipt.candidate_commit,
                receipt.execution_input_digest,
                path.display()
            );
            Ok(emit(
                receipt.qualified,
                &text,
                &receipt.to_json(),
                json_mode,
                out,
                err,
            ))
        }
        Err(e) => {
            let text = format!("FAIL xtask dsr-qualify (G-SUB-103): {e}\n");
            let json = format!(
                "{{\"ok\":false,\"rule\":\"{}\",\"detail\":{}}}",
                e.rule,
                crate::json::format_json_string(&e.detail)
            );
            Ok(emit(false, &text, &json, json_mode, out, err))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A site without exactly one engine cannot say which one its pages were built with. The case with one engine needs
    /// `bun` and the package registry, so it runs only in a real lane.
    #[test]
    fn a_site_without_exactly_one_engine_is_refused() {
        let root = std::env::temp_dir().join(format!("fchem_web_inputs_{}", std::process::id()));
        let assets = root.join("site/assets");
        std::fs::create_dir_all(&assets).unwrap();
        for (engine, found) in [
            ("engine.txt", 0),
            ("engine-a.wasm", 1),
            ("engine-b.wasm", 2),
        ] {
            std::fs::write(assets.join(engine), "x").unwrap();
            if found == 1 {
                continue;
            }
            let refused = install_web_inputs(&root.join("web"), &root.join("site")).unwrap_err();
            assert_eq!(refused.rule, "dsr/web-inputs");
            assert!(
                refused
                    .detail
                    .contains(&format!("holds {found} engine modules")),
                "{}",
                refused.detail
            );
        }
        assert!(
            !root.join("web").exists(),
            "a refused site left files behind"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}
