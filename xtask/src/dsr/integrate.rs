//! `cargo xtask integrate` — atomic compare-and-swap integration authority
//! (BD-603.07; plan §47.6 rules 1, 3, 4, 5, 6; §49.3 rule 2; G-SUB-103; AR04).
//!
//! Invokes ONLY the installed verifier and git plumbing (zero candidate code built or run at
//! integration privilege), recomputes `execution_input_digest`, checks base & ancestry, refuses
//! non-bare targets and any worktree checking out `refs/heads/<branch>`, and advances BOTH
//! `refs/heads/<branch>` and `refs/fchem/qualified/<branch>` in one `git update-ref --stdin`
//! CAS transaction.
//!
//! ADR-124 governs this repository: `--repo` names a clean, non-bare checkout of `main`, and the transaction also
//! advances its `master` mirror. Everything that could stop the checkout from following is refused before the
//! transaction (BD-603.11). `--bare-repo` keeps the original §47.6 bare authority.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use crate::json::format_json_string as jstr;
use crate::{emit, next_arg, next_path};

use super::digest::{collect_commit_execution_inputs, compute_execution_input_digest};
use super::policy::{QualificationPolicy, StrongPrincipalAttestation};
use super::qualify::{ensure_clean_checkout, ensure_path_outside_repo};
use super::receipt::{
    DsrAggregateReceipt, QualificationReceipt, verify_command_logs, verify_dsr_join,
    verify_qualification_receipt,
};
use super::{DsrError, check_no_github_workflows, git_bytes, git_cmd, git_stdout, validate_sha1};

const INTEGRATE_USE: &str = "Usage: cargo xtask integrate <CANDIDATE_SHA1> (--bare-repo PATH | --repo PATH) --receipt PATH [--mode protected-bare|direct-main-mirror] [--dsr-receipt PATH] [--policy PATH] [--expected-base SHA1] [--branch main] [--authority-id ID] [--check] [--require-strong-principal] [--json] [-h|--help]\n  --repo PATH       a clean checkout of main; also advances master (direct-main-mirror, ADR-124)\n  --bare-repo PATH  a protected bare repository (protected-bare, plan 47.6)\n";

/// Target repository integration mode (§47.6 protected bare authority vs ADR-124 direct main+master mirror CAS).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntegrationTargetMode {
    /// Original §47.6 rule 3 protected bare repository target (refuses non-bare or checked-out branch).
    ProtectedBare,
    /// ADR-124 Option A (`BD-003.01` / `BD-603.13`): direct non-bare `main` checkout with zero
    /// linked worktrees, strict clean-tree & non-diverged `main == master` checks, and one atomic
    /// `git update-ref --stdin` CAS transaction advancing `main`, `master`, and `refs/fchem/qualified/main`.
    DirectMainMirrorCas,
}

impl IntegrationTargetMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ProtectedBare => "protected-bare",
            Self::DirectMainMirrorCas => "direct-main-mirror",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, DsrError> {
        match raw {
            "protected-bare" => Ok(Self::ProtectedBare),
            "direct-main-mirror" => Ok(Self::DirectMainMirrorCas),
            other => Err(DsrError::new(
                "dsr/invalid-target-mode",
                format!(
                    "unknown integration target mode `{other}` (expected protected-bare|direct-main-mirror)"
                ),
            )),
        }
    }
}

/// Parameters for `integrate_candidate`.
#[derive(Debug, Clone)]
pub struct IntegrateConfig {
    pub bare_repo: PathBuf,
    pub target_mode: IntegrationTargetMode,
    pub candidate_commit: String,
    pub expected_base: String,
    pub branch: String,
    pub receipt_path: PathBuf,
    pub dsr_receipt_path: Option<PathBuf>,
    pub policy: QualificationPolicy,
    pub check_only: bool,
    pub require_strong_principal: bool,
    pub strong_attestation: Option<StrongPrincipalAttestation>,
    pub fixtures: BTreeMap<String, String>,
}

/// Successful integration (or `--check`) outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntegrateOutcome {
    pub branch: String,
    pub target_mode: IntegrationTargetMode,
    pub old_base: String,
    pub new_head: String,
    pub mirror_ref: Option<String>,
    pub qualification_ref: String,
    pub execution_input_digest: String,
    /// Whether the qualification observed every file its build read. Without that it is not hermetic (§47.6 rule 2).
    pub reads_observed: bool,
    pub check_only: bool,
}

impl IntegrateOutcome {
    #[must_use]
    pub fn to_json_line(&self) -> String {
        let mirror = self
            .mirror_ref
            .as_deref()
            .map_or_else(|| "null".to_owned(), jstr);
        format!(
            "{{\"ok\":true,\"branch\":{},\"target_mode\":{},\"old_base\":{},\"new_head\":{},\"mirror_ref\":{},\"qualification_ref\":{},\"execution_input_digest\":{},\"reads_observed\":{},\"check_only\":{}}}",
            jstr(&self.branch),
            jstr(self.target_mode.as_str()),
            jstr(&self.old_base),
            jstr(&self.new_head),
            mirror,
            jstr(&self.qualification_ref),
            jstr(&self.execution_input_digest),
            self.reads_observed,
            self.check_only
        )
    }
}

/// Refuse any non-bare target or any worktree (including linked worktrees) checking out `branch`.
pub fn ensure_protected_bare_target(bare_repo: &Path, branch: &str) -> Result<(), DsrError> {
    let is_bare = git_stdout(bare_repo, &["rev-parse", "--is-bare-repository"])?;
    if is_bare != "true" {
        return Err(DsrError::new(
            "dsr/non-bare-target",
            format!(
                "integration target `{}` is not a bare repository (§47.6 rule 3 refuses non-bare checkouts)",
                bare_repo.display()
            ),
        ));
    }

    let wt_list = git_stdout(bare_repo, &["worktree", "list", "--porcelain"])?;
    check_bare_worktree_list(branch, &wt_list)
}

/// Check the protected branch against Git's porcelain listing. Dirty and clean checkouts
/// have the same listing, and both forbid a ref update.
pub fn check_bare_worktree_list(branch: &str, wt_list: &str) -> Result<(), DsrError> {
    let target_ref = format!("refs/heads/{branch}");
    let mut current_wt = String::new();
    for line in wt_list.lines() {
        if let Some(p) = line.strip_prefix("worktree ") {
            current_wt = p.trim().to_owned();
        } else if let Some(b) = line.strip_prefix("branch ")
            && b.trim() == target_ref
        {
            return Err(DsrError::new(
                "dsr/branch-checked-out",
                format!(
                    "target branch `{target_ref}` is checked out in worktree `{current_wt}` (refused before any ref change; §47.6 rule 3)"
                ),
            ));
        }
    }
    Ok(())
}

/// A direct mirror must have exactly one checkout, including any detached or locked entries.
pub fn check_direct_worktree_list(repo_root: &Path, wt_list: &str) -> Result<(), DsrError> {
    let wt_count = wt_list
        .lines()
        .filter(|line| line.starts_with("worktree "))
        .count();
    if wt_count != 1 {
        return Err(DsrError::new(
            "dsr/worktrees-forbidden",
            format!(
                "direct-main-mirror target `{}` has {wt_count} worktrees (ADR-124 forbids linked worktrees)",
                repo_root.display()
            ),
        ));
    }
    Ok(())
}

/// Enforce ADR-124 Option A preconditions on a direct `main`+`master` mirror checkout (BD-603.13):
/// - non-bare working checkout (never a bare repository),
/// - target branch is `main`,
/// - HEAD is attached directly to `refs/heads/main` (refuses detached HEAD),
/// - zero linked git worktrees (AGENTS.md Rule 5),
/// - clean working tree (refuses any modified/untracked file),
/// - `refs/heads/main` and `refs/heads/master` both exist and match (`main == master`, refusing
///   pre-existing mirror divergence so a half-applied mirror state is structurally impossible).
pub fn ensure_direct_main_mirror_target(repo_root: &Path, branch: &str) -> Result<String, DsrError> {
    if branch != "main" {
        return Err(DsrError::new(
            "dsr/direct-mirror-requires-main",
            format!(
                "ADR-124 direct-main-mirror mode operates only on `main` (mirrored to `master`), got `{branch}`"
            ),
        ));
    }
    let is_bare = git_stdout(repo_root, &["rev-parse", "--is-bare-repository"])?;
    if is_bare != "false" {
        return Err(DsrError::new(
            "dsr/bare-target-not-allowed-in-direct-mode",
            format!(
                "direct-main-mirror target `{}` is bare (use `--mode protected-bare` for bare authorities)",
                repo_root.display()
            ),
        ));
    }
    let sym = git_stdout(repo_root, &["symbolic-ref", "-q", "HEAD"]).map_err(|_| {
        DsrError::new(
            "dsr/detached-head",
            format!(
                "direct-main-mirror target `{}` is on a detached HEAD (must be attached to refs/heads/main)",
                repo_root.display()
            ),
        )
    })?;
    if sym != "refs/heads/main" {
        return Err(DsrError::new(
            "dsr/wrong-checked-out-branch",
            format!(
                "direct-main-mirror target `{}` has HEAD at `{sym}`, expected `refs/heads/main`",
                repo_root.display()
            ),
        ));
    }
    let wt_list = git_stdout(repo_root, &["worktree", "list", "--porcelain"])?;
    check_direct_worktree_list(repo_root, &wt_list)?;
    ensure_clean_checkout(repo_root)?;

    let main_oid = git_stdout(repo_root, &["rev-parse", "--verify", "refs/heads/main"])
        .map_err(|_| DsrError::new("dsr/missing-branch", "refs/heads/main does not exist"))?;
    let master_oid =
        git_stdout(repo_root, &["rev-parse", "--verify", "refs/heads/master"]).map_err(|_| {
            DsrError::new(
                "dsr/mirror-diverged",
                "refs/heads/master mirror branch does not exist (ADR-124 requires main == master)",
            )
        })?;
    if main_oid != master_oid {
        return Err(DsrError::new(
            "dsr/mirror-diverged",
            format!(
                "pre-existing main/master divergence refused before any ref change: main={main_oid}, master={master_oid}"
            ),
        ));
    }
    Ok(main_oid)
}

/// The NUL-separated paths a Git command prints. A path that is not UTF-8 is refused, never looked up under another name.
fn list_paths(repo_root: &Path, args: &[&str]) -> Result<BTreeSet<String>, DsrError> {
    let listed = String::from_utf8(git_bytes(repo_root, args)?)
        .map_err(|e| DsrError::new("dsr/checkout-io", format!("a path is not UTF-8: {e}")))?;
    Ok(listed.split('\0').filter(|p| !p.is_empty()).map(str::to_owned).collect())
}

/// Local files the fast-forward from `base` to `candidate` would overwrite or remove.
///
/// The checkout is clean, so anything untracked in it is ignored by Git, and `git read-tree -u` replaces ignored files
/// without a word. `evidence/`, `quarantine/` and `.deps/` are ignored here, and their contents exist nowhere else.
fn files_in_the_way(repo_root: &Path, base: &str, candidate: &str) -> Result<Vec<String>, DsrError> {
    let changed = |filter: &str| {
        list_paths(
            repo_root,
            &["diff-tree", "-r", "--no-renames", "--name-only", "-z", filter, base, candidate],
        )
    };
    let removed = changed("--diff-filter=D")?;
    let mut in_the_way = BTreeSet::new();
    for path in changed("--diff-filter=A")? {
        // Each parent in turn, then the path itself: a local file where the candidate needs a directory counts too.
        let ends = path.match_indices('/').map(|(i, _)| i).chain([path.len()]);
        for prefix in ends.map(|end| &path[..end]) {
            let meta = match std::fs::symlink_metadata(repo_root.join(prefix)) {
                Ok(meta) => meta,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
                Err(e) => {
                    return Err(DsrError::new(
                        "dsr/checkout-io",
                        format!("inspect `{prefix}` in `{}`: {e}", repo_root.display()),
                    ));
                }
            };
            if meta.is_dir() {
                if prefix == path {
                    // A tracked directory becomes a file: only the untracked files in it would be lost.
                    let spec = format!(":(literal){prefix}");
                    in_the_way.extend(list_paths(repo_root, &["ls-files", "--others", "-z", "--", &spec])?);
                }
            } else {
                if !removed.contains(prefix) {
                    in_the_way.insert(prefix.to_owned());
                }
                break;
            }
        }
    }
    Ok(in_the_way.into_iter().collect())
}

/// Move the index and working tree from `base` to `candidate` by a two-tree fast-forward, or only test that it would
/// work. The test takes the index lock, so it also fails while another Git process holds it.
fn fast_forward_checkout(
    repo_root: &Path,
    base: &str,
    candidate: &str,
    dry_run: bool,
) -> Result<(), DsrError> {
    let mut args = vec!["read-tree"];
    if dry_run {
        args.push("-n");
    }
    args.extend(["-u", "-m", base, candidate]);
    git_stdout(repo_root, &args).map(|_| ())
}

/// Bring the files along after the refs have moved. Any Git process may hold the index lock for a moment, `git status`
/// included, and giving up then would leave the files behind, so wait for the lock up to ten seconds (BD-603.12).
fn follow_moved_refs(repo_root: &Path, base: &str, candidate: &str) -> Result<(), DsrError> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match fast_forward_checkout(repo_root, base, candidate, false) {
            Err(e) if e.detail.contains("index.lock") && Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(20));
            }
            done => return done,
        }
    }
}

/// Refuse, before any ref moves, a fast-forward the checkout could not follow (BD-603.11). Otherwise `main` would
/// advance while the files stay behind, and the next commit made there would undo the promotion.
fn ensure_checkout_can_follow(repo_root: &Path, base: &str, candidate: &str) -> Result<(), DsrError> {
    let in_the_way = files_in_the_way(repo_root, base, candidate)?;
    if !in_the_way.is_empty() {
        return Err(DsrError::new(
            "dsr/ignored-file-in-the-way",
            format!(
                "candidate `{candidate}` tracks paths where `{}` holds local files that Git ignores; they would be lost: {}",
                repo_root.display(),
                in_the_way.join(", ")
            ),
        ));
    }
    fast_forward_checkout(repo_root, base, candidate, true).map_err(|e| {
        DsrError::new(
            "dsr/checkout-cannot-follow",
            format!("no ref was moved: `{}` cannot be updated now: {}", repo_root.display(), e.detail),
        )
    })
}

/// The commit a receipt names has the tree it names, and `candidate` is that commit or descends from it.
fn ensure_qualified_commit(
    repo: &Path,
    qual: &QualificationReceipt,
    candidate: &str,
) -> Result<(), DsrError> {
    let commit = &qual.candidate_commit;
    let tree = git_stdout(
        repo,
        &["rev-parse", "--verify", &format!("{commit}^{{tree}}")],
    )
    .ok();
    let descends = git_cmd(repo)
        .args(["merge-base", "--is-ancestor", commit, candidate])
        .output()
        .is_ok_and(|out| out.status.success());
    if tree.as_ref() == Some(&qual.candidate_tree) && descends {
        return Ok(());
    }
    Err(DsrError::new(
        "dsr/qualified-commit-mismatch",
        format!(
            "the receipt qualifies commit `{commit}` with tree `{}`; here that commit has tree {tree:?}, \
             and candidate `{candidate}` {} it",
            qual.candidate_tree,
            if descends {
                "descends from"
            } else {
                "does not descend from"
            }
        ),
    ))
}

/// Verify and (unless `cfg.check_only`) atomically advance `refs/heads/<branch>` and
/// `refs/fchem/qualified/<branch>` (plus `refs/heads/master` in `DirectMainMirrorCas` mode)
/// in a single `git update-ref --stdin` CAS transaction.
pub fn integrate_candidate(cfg: &IntegrateConfig) -> Result<IntegrateOutcome, DsrError> {
    validate_sha1("candidate_commit", &cfg.candidate_commit)?;
    validate_sha1("expected_base", &cfg.expected_base)?;
    if cfg.branch.is_empty()
        || cfg.branch.contains("..")
        || cfg.branch.contains("@{")
        || cfg.branch.starts_with('/')
        || cfg.branch.ends_with('/')
        || !cfg
            .branch
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/'))
        || cfg.branch.split('/').any(|seg| {
            seg.is_empty()
                || seg.starts_with('.')
                || seg.ends_with('.')
                || seg.ends_with(".lock")
        })
    {
        return Err(DsrError::new(
            "dsr/invalid-branch",
            format!("invalid branch name `{}`", cfg.branch),
        ));
    }

    // 1. Target repository mode preconditions.
    match cfg.target_mode {
        IntegrationTargetMode::ProtectedBare => {
            ensure_protected_bare_target(&cfg.bare_repo, &cfg.branch)?;
        }
        IntegrationTargetMode::DirectMainMirrorCas => {
            let _ = ensure_direct_main_mirror_target(&cfg.bare_repo, &cfg.branch)?;
        }
    }

    // 2. Candidate must exist as a commit in `bare_repo` and carry zero `.github/workflows/`.
    let cand_type = git_stdout(&cfg.bare_repo, &["cat-file", "-t", &cfg.candidate_commit])?;
    if cand_type != "commit" {
        return Err(DsrError::new(
            "dsr/unknown-candidate",
            format!("candidate `{}` is not a commit in bare repo", cfg.candidate_commit),
        ));
    }
    check_no_github_workflows(&cfg.bare_repo, &cfg.candidate_commit)?;

    // 3. Load and verify qualification.json strictly under the installed policy. One that lies in the repository it
    //    judges could have come with the candidate (§47.6 rule 6).
    let canon_repo = std::fs::canonicalize(&cfg.bare_repo)
        .map_err(|e| DsrError::new("dsr/repo-io", format!("canonicalize repository: {e}")))?;
    ensure_path_outside_repo(&cfg.receipt_path, &canon_repo)?;
    let raw_qual = std::fs::read_to_string(&cfg.receipt_path).map_err(|e| {
        DsrError::new(
            "dsr/missing-receipt",
            format!("read qualification receipt `{}`: {e}", cfg.receipt_path.display()),
        )
    })?;
    let qual = QualificationReceipt::from_json(&raw_qual)?;
    verify_qualification_receipt(
        &qual,
        &cfg.policy,
        cfg.require_strong_principal,
        cfg.strong_attestation.as_ref(),
    )?;
    verify_command_logs(&qual, &cfg.receipt_path)?;

    // 4. Optional DSR aggregate receipt.json join verification (§47.6 rule 2).
    if let Some(ref dsr_path) = cfg.dsr_receipt_path {
        let raw_dsr = std::fs::read_to_string(dsr_path).map_err(|e| {
            DsrError::new(
                "dsr/missing-aggregate-receipt",
                format!("read DSR receipt `{}`: {e}", dsr_path.display()),
            )
        })?;
        let dsr = DsrAggregateReceipt::from_json(&raw_dsr)?;
        let run_dir = cfg.receipt_path.parent().ok_or_else(|| {
            DsrError::new("dsr/run-dir-missing", "qualification receipt has no parent dir")
        })?;
        verify_dsr_join(&cfg.bare_repo, run_dir, &cfg.receipt_path, dsr_path, &qual, &dsr)?;
    }

    // 5. Recompute `execution_input_digest` directly from `<candidate>` in `bare_repo` (§49.3 rule 2).
    //    Notice this naturally allows receipt-only commits (whose candidate_commit differs from
    //    qual.candidate_commit while their recomputed execution_input_digest is IDENTICAL!) and
    //    rejects any stale receipt where ANY read input changed!
    let actual_inputs = collect_commit_execution_inputs(
        &cfg.bare_repo,
        &cfg.candidate_commit,
        &cfg.policy,
        qual.deps_closure.clone(),
        cfg.fixtures.clone(),
    )?;
    let recomputed_digest = compute_execution_input_digest(&actual_inputs);
    if recomputed_digest != qual.execution_input_digest {
        return Err(DsrError::new(
            "dsr/stale-receipt",
            format!(
                "recomputed execution_input_digest `{recomputed_digest}` for candidate `{}` does not match receipt `{}` (§49.3 rule 2)",
                cfg.candidate_commit, qual.execution_input_digest
            ),
        ));
    }
    //    The digest covers the candidate's contents. What the receipt itself says about them must agree with it.
    if qual.locks != actual_inputs.locks {
        return Err(DsrError::new(
            "dsr/locks-mismatch",
            format!(
                "the receipt's lockfile digests are not those of candidate `{}`",
                cfg.candidate_commit
            ),
        ));
    }
    ensure_qualified_commit(&cfg.bare_repo, &qual, &cfg.candidate_commit)?;

    // 6. Verify current base ref matches `expected_base` and candidate descends from it (FF only).
    let branch_ref = format!("refs/heads/{}", cfg.branch);
    let current_head = git_stdout(&cfg.bare_repo, &["rev-parse", "--verify", &branch_ref])
        .map_err(|_| {
            DsrError::new(
                "dsr/missing-branch",
                format!("branch `{branch_ref}` does not exist in bare repo"),
            )
        })?;
    if current_head != cfg.expected_base {
        return Err(DsrError::new(
            "dsr/cas-base-changed",
            format!(
                "concurrent base change on `{branch_ref}`: expected `{}`, current `{current_head}` (refused; rebase/retry required)",
                cfg.expected_base
            ),
        ));
    }

    // One receipt earns one promotion. The command takes the current tip as its default base, so without this a
    // repeated command would report a second one that moved nothing (BD-603.12).
    if cfg.candidate_commit == current_head {
        return Err(DsrError::new(
            "dsr/already-integrated",
            format!("`{branch_ref}` is already at candidate `{current_head}`; nothing to promote"),
        ));
    }

    let is_anc = git_cmd(&cfg.bare_repo)
        .args(["merge-base", "--is-ancestor", &cfg.expected_base, &cfg.candidate_commit])
        .status()
        .map_err(|e| DsrError::new("dsr/git-failed", format!("merge-base: {e}")))?;
    if !is_anc.success() {
        return Err(DsrError::new(
            "dsr/not-fast-forward",
            format!(
                "candidate `{}` does not descend from `{}` (non-fast-forward refused)",
                cfg.candidate_commit, cfg.expected_base
            ),
        ));
    }

    let follows = cfg.target_mode == IntegrationTargetMode::DirectMainMirrorCas;
    if follows {
        ensure_checkout_can_follow(&cfg.bare_repo, &cfg.expected_base, &cfg.candidate_commit)?;
    }

    let qual_ref = format!("refs/fchem/qualified/{}", cfg.branch);
    let reads_observed = qual.containment_evidence.is_os_verified();
    let mirror_ref = match cfg.target_mode {
        IntegrationTargetMode::ProtectedBare => None,
        IntegrationTargetMode::DirectMainMirrorCas => Some("refs/heads/master".to_owned()),
    };
    if cfg.check_only {
        return Ok(IntegrateOutcome {
            branch: cfg.branch.clone(),
            target_mode: cfg.target_mode,
            old_base: cfg.expected_base.clone(),
            new_head: cfg.candidate_commit.clone(),
            mirror_ref,
            qualification_ref: qual_ref,
            execution_input_digest: recomputed_digest,
            reads_observed,
            check_only: true,
        });
    }

    // 7. Atomic single-transaction compare-and-swap via `git update-ref --stdin`.
    //    In `DirectMainMirrorCas` mode, BOTH `refs/heads/main` and `refs/heads/master` carry
    //    `expected_base` as their old-value CAS precondition inside ONE transaction so a concurrent
    //    update on either branch aborts cleanly with zero half-applied mirror state.
    let txn = match cfg.target_mode {
        IntegrationTargetMode::ProtectedBare => format!(
            "start\nupdate {branch_ref} {} {}\nupdate {qual_ref} {}\nprepare\ncommit\n",
            cfg.candidate_commit, cfg.expected_base, cfg.candidate_commit
        ),
        IntegrationTargetMode::DirectMainMirrorCas => format!(
            "start\nupdate refs/heads/main {} {}\nupdate refs/heads/master {} {}\nupdate {qual_ref} {}\nprepare\ncommit\n",
            cfg.candidate_commit,
            cfg.expected_base,
            cfg.candidate_commit,
            cfg.expected_base,
            cfg.candidate_commit
        ),
    };
    let mut child = git_cmd(&cfg.bare_repo)
        .args(["update-ref", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| DsrError::new("dsr/git-failed", format!("spawn git update-ref: {e}")))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(txn.as_bytes())
            .map_err(|e| DsrError::new("dsr/git-failed", format!("write update-ref stdin: {e}")))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| DsrError::new("dsr/git-failed", format!("wait update-ref: {e}")))?;
    if !output.status.success() {
        // Distinguish a concurrent base swap in the race window between pre-check and commit
        // so `integrate_with_retry` retries cleanly on `dsr/cas-base-changed`.
        if let Ok(observed_head) = git_stdout(&cfg.bare_repo, &["rev-parse", "--verify", &branch_ref])
            && observed_head != cfg.expected_base
        {
            return Err(DsrError::new(
                "dsr/cas-base-changed",
                format!(
                    "concurrent base change during CAS commit on `{branch_ref}`: expected `{}`, observed `{observed_head}`",
                    cfg.expected_base
                ),
            ));
        }
        return Err(DsrError::new(
            "dsr/cas-transaction-aborted",
            format!(
                "atomic update-ref transaction aborted: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        ));
    }

    // In `DirectMainMirrorCas`, bring the clean index and working tree along (never reset --hard). The refs have
    // moved, so a failure here, which needs a change since the check above, must not read as a refusal.
    if follows {
        follow_moved_refs(&cfg.bare_repo, &cfg.expected_base, &cfg.candidate_commit).map_err(|e| {
            DsrError::new(
                "dsr/checkout-left-behind",
                format!(
                    "main and master did move to `{new}`, but the files in `{}` did not follow: {}. Before anything is committed there, run `git read-tree -u -m {} {new}`",
                    cfg.bare_repo.display(),
                    e.detail,
                    cfg.expected_base,
                    new = cfg.candidate_commit,
                ),
            )
        })?;
    }

    Ok(IntegrateOutcome {
        branch: cfg.branch.clone(),
        target_mode: cfg.target_mode,
        old_base: cfg.expected_base.clone(),
        new_head: cfg.candidate_commit.clone(),
        mirror_ref,
        qualification_ref: qual_ref,
        execution_input_digest: recomputed_digest,
        reads_observed,
        check_only: false,
    })
}

/// Retry wrapper for §47.6 rule 3 concurrent-base swaps: if CAS fails with `dsr/cas-base-changed`,
/// inspects the new base and invokes `on_base_moved(new_base)` to obtain a rebased/requalified
/// `(new_candidate, new_receipt_path)` (or keeps the existing receipt if candidate already
/// fast-forwards the new base with an unchanged input digest).
pub fn integrate_with_retry<F>(
    initial_cfg: &IntegrateConfig,
    max_retries: usize,
    mut on_base_moved: F,
) -> Result<(IntegrateOutcome, usize), DsrError>
where
    F: FnMut(&str) -> Result<(String, PathBuf, Option<PathBuf>), DsrError>,
{
    let mut cfg = initial_cfg.clone();
    let mut retries = 0usize;
    loop {
        match integrate_candidate(&cfg) {
            Ok(outcome) => return Ok((outcome, retries)),
            Err(err) if err.rule == "dsr/cas-base-changed" && retries < max_retries => {
                retries += 1;
                let branch_ref = format!("refs/heads/{}", cfg.branch);
                let new_base = git_stdout(&cfg.bare_repo, &["rev-parse", "--verify", &branch_ref])?;
                let (new_cand, new_receipt, new_dsr) = on_base_moved(&new_base)?;
                cfg.expected_base = new_base;
                cfg.candidate_commit = new_cand;
                cfg.receipt_path = new_receipt;
                cfg.dsr_receipt_path = new_dsr;
            }
            Err(err) => return Err(err),
        }
    }
}

/// CLI entrypoint for `cargo xtask integrate`.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let mut candidate: Option<String> = None;
    let mut bare_repo: Option<PathBuf> = None;
    let mut target_mode: Option<IntegrationTargetMode> = None;
    let mut flag_mode = IntegrationTargetMode::DirectMainMirrorCas;
    let mut receipt_path: Option<PathBuf> = None;
    let mut dsr_receipt_path: Option<PathBuf> = None;
    let mut policy_path: Option<PathBuf> = None;
    let mut expected_base: Option<String> = None;
    let mut branch = "main".to_owned();
    let mut authority_id: Option<String> = None;
    let mut check_only = false;
    let mut require_strong_principal = false;
    let mut json_mode = false;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{INTEGRATE_USE}");
                return Ok(0);
            }
            "--json" => {
                json_mode = true;
                i += 1;
            }
            "--check" => {
                check_only = true;
                i += 1;
            }
            "--require-strong-principal" => {
                require_strong_principal = true;
                i += 1;
            }
            "--bare-repo" => {
                bare_repo = next_path(args, &mut i, "--bare-repo")?;
                flag_mode = IntegrationTargetMode::ProtectedBare;
            }
            "--repo" => {
                bare_repo = next_path(args, &mut i, "--repo")?;
                flag_mode = IntegrationTargetMode::DirectMainMirrorCas;
            }
            "--mode" => {
                let raw = next_arg(args, &mut i, "--mode")?;
                target_mode = Some(IntegrationTargetMode::parse(raw).map_err(|e| e.to_string())?);
            }
            "--receipt" => receipt_path = next_path(args, &mut i, "--receipt")?,
            "--dsr-receipt" => dsr_receipt_path = next_path(args, &mut i, "--dsr-receipt")?,
            "--policy" => policy_path = next_path(args, &mut i, "--policy")?,
            "--expected-base" => {
                expected_base = Some(next_arg(args, &mut i, "--expected-base")?.to_owned());
            }
            "--branch" => branch = next_arg(args, &mut i, "--branch")?.to_owned(),
            "--authority-id" => {
                authority_id = Some(next_arg(args, &mut i, "--authority-id")?.to_owned());
            }
            tok if !tok.starts_with('-') && candidate.is_none() => {
                candidate = Some(tok.to_owned());
                i += 1;
            }
            other => {
                return Err(format!(
                    "unknown option `{other}` for `integrate`\n\n{INTEGRATE_USE}"
                ));
            }
        }
    }

    let candidate_commit = candidate.ok_or_else(|| {
        format!("missing required <CANDIDATE_SHA1> argument\n\n{INTEGRATE_USE}")
    })?;
    let bare_repo = bare_repo.ok_or_else(|| {
        format!("missing required `--bare-repo PATH` or `--repo PATH`\n\n{INTEGRATE_USE}")
    })?;
    let receipt_path = receipt_path.ok_or_else(|| {
        format!("missing required `--receipt PATH`\n\n{INTEGRATE_USE}")
    })?;

    let policy = match policy_path {
        Some(ref p) => QualificationPolicy::load_outside_tree(p, Some(&bare_repo))
            .map_err(|e| e.to_string())?,
        None => QualificationPolicy::default_cooperative(
            authority_id.unwrap_or_else(|| "fchem-installed-authority-v1".to_owned()),
        ),
    };

    let expected_base = match expected_base {
        Some(b) => b,
        None => {
            let branch_ref = format!("refs/heads/{branch}");
            git_stdout(&bare_repo, &["rev-parse", "--verify", &branch_ref])
                .map_err(|e| e.to_string())?
        }
    };

    let cfg = IntegrateConfig {
        bare_repo,
        target_mode: target_mode.unwrap_or(flag_mode),
        candidate_commit,
        expected_base,
        branch,
        receipt_path,
        dsr_receipt_path,
        policy,
        check_only,
        require_strong_principal,
        strong_attestation: None,
        fixtures: BTreeMap::new(),
    };

    match integrate_candidate(&cfg) {
        Ok(outcome) => {
            let mode = if outcome.check_only { "check" } else { "swapped" };
            let text = format!(
                "PASS xtask integrate ({mode}, G-SUB-103): branch={}, {} -> {}, qualified_ref={}, digest={}, reads_observed={}\n",
                outcome.branch,
                outcome.old_base,
                outcome.new_head,
                outcome.qualification_ref,
                outcome.execution_input_digest,
                outcome.reads_observed
            );
            Ok(emit(
                true,
                &text,
                &outcome.to_json_line(),
                json_mode,
                out,
                err,
            ))
        }
        Err(e) => {
            let text = format!("FAIL xtask integrate (G-SUB-103): {e}\n");
            let json = format!(
                "{{\"ok\":false,\"rule\":\"{}\",\"detail\":{}}}",
                e.rule,
                jstr(&e.detail)
            );
            Ok(emit(false, &text, &json, json_mode, out, err))
        }
    }
}
