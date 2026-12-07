//! `cargo xtask dsr-qualify` — clean export, hermetic boundary enforcement, and protected
//! qualification receipt writer (BD-603.02, BD-603.03, BD-603.04; §47.6, R6X E08/E09).

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::journey::b3;
use crate::{emit, next_arg, next_path};

use super::digest::{collect_commit_execution_inputs, compute_execution_input_digest};
use super::policy::{QualificationPolicy, StrongPrincipalAttestation};
use super::receipt::{CommandRecord, QualificationReceipt};
use super::sha256::sha256_hex;
use super::{DsrError, check_no_github_workflows, git_bytes, git_cmd, git_stdout, validate_sha1};

static QUALIFY_SEQ: AtomicU64 = AtomicU64::new(0);

const DSR_QUALIFY_USE: &str = "Usage: cargo xtask dsr-qualify <CANDIDATE_SHA1> [--repo PATH] [--base SHA1] [--policy PATH] [--out-dir PATH] [--authority-id ID] [--check-only] [--json] [-h|--help]\n";

/// Result of running one qualification command inside the clean exported worktree.
#[derive(Debug, Clone)]
pub struct RunnerOutcome {
    pub exit_code: i32,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub undeclared_reads_detected: bool,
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

fn export_tree_snapshot_b3(export_dir: &Path) -> Result<String, DsrError> {
    let mut files = Vec::new();
    collect_files_recursive(export_dir, export_dir, &mut files)?;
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

fn ensure_path_outside_repo(path: &Path, canon_repo: &Path) -> Result<(), DsrError> {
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
                "qualification out_dir `{}` must sit outside repo `{}` (§47.6 rule 2/6)",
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
        if meta.is_dir() {
            collect_files_recursive(base, &p, out)?;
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
    // Lock exported files/dirs read-only before running to prevent mutate-then-restore,
    // and bind both bytes, readonly bit, and mtime in pre/post snapshots!
    set_tree_readonly(&export_dir, true)?;
    let pre_export_b3 = export_tree_snapshot_b3(&export_dir)?;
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
    let mut any_failed = false;
    let mut undeclared_reads = false;

    if out_dir_fresh {
        for cmd_str in &cfg.policy.commands {
            let outcome = runner(&export_dir, &work_out_dir, cmd_str)?;
            if outcome.exit_code != 0 {
                any_failed = true;
            }
            if outcome.undeclared_reads_detected {
                undeclared_reads = true;
            }
            let mut combined = outcome.stdout.clone();
            combined.extend_from_slice(&outcome.stderr);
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

    // Check post-run export tree invariance (bytes + readonly bit + mtime catches mutate-then-restore).
    let post_export_b3 = export_tree_snapshot_b3(&export_dir)?;
    let source_mutated = post_export_b3 != pre_export_b3;
    let dirty_after = ensure_clean_checkout(&cfg.repo_root).is_err();

    let _ = set_tree_readonly(&export_dir, false);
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
        controls_executed: cfg.policy.required_controls.clone(),
        commands: cmd_records,
        dirty_before: false,
        dirty_after,
        github_actions_run_id: None,
        out_dir_fresh,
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

/// Default production runner executing `cargo xtask ci --lane merge` inside the clean export.
fn run_default_cargo_ci(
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
    let out = Command::new("cargo")
        .args(&tokens[1..])
        .current_dir(export_dir)
        .env("OUT_DIR", fresh_out_dir)
        .env("CARGO_TARGET_DIR", fresh_out_dir.join("target"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .map_err(|e| DsrError::new("dsr/runner-spawn", format!("spawn cargo: {e}")))?;
    Ok(RunnerOutcome {
        exit_code: out.status.code().unwrap_or(1),
        stdout: out.stdout,
        stderr: out.stderr,
        undeclared_reads_detected: false,
    })
}

/// CLI entrypoint for `cargo xtask dsr-qualify`.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let mut candidate: Option<String> = None;
    let mut repo_arg: Option<PathBuf> = None;
    let mut base_arg: Option<String> = None;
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
            "--repo" => repo_arg = next_path(args, &mut i, "--repo")?,
            "--base" => base_arg = Some(next_arg(args, &mut i, "--base")?.to_owned()),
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
    let cfg = QualifyConfig {
        repo_root,
        candidate_commit,
        base_commit,
        out_dir,
        policy,
        deps_closure: BTreeMap::new(),
        fixtures: BTreeMap::new(),
        work_out_dir_override: None,
        strong_attestation: None,
    };
    match qualify_candidate_with(&cfg, run_default_cargo_ci) {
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
