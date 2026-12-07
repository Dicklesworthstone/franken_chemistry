//! Canonical execution-input digest for DSR qualification and `xtask integrate` freshness
//! (BD-603.05; plan §47.6 rule 3, §49.3 rule 2, §56.0 rule 3).
//!
//! Binds every input read by the qualified run (candidate tree excluding policy-declared
//! receipt-only prefixes, every lockfile digest, `.deps/` closure, toolchain, features,
//! fixtures, policy digest, and commands) with BLAKE3 over a length-prefixed canonical encoding.

use std::collections::BTreeMap;
use std::path::Path;

use crate::journey::b3;

use super::policy::QualificationPolicy;
use super::{DsrError, git_bytes, validate_sha1};

/// Complete set of read inputs bound into the execution-input digest (§49.3 rule 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionInputs {
    /// Tracked candidate files excluding receipt-only paths: `path -> (git_mode, blob_sha1)`.
    pub tree_entries: BTreeMap<String, (String, String)>,
    /// Lockfile BLAKE3 digests (`Cargo.lock`, `franken-stack.lock`, `upstream.lock`, nested locks).
    pub locks: BTreeMap<String, String>,
    /// Materialized `.deps/` closure pin digests (`dep_name -> rev_or_b3`).
    pub deps_closure: BTreeMap<String, String>,
    /// Declared fixtures outside the main tree (`name -> b3:<hex64>`).
    pub fixtures: BTreeMap<String, String>,
    pub toolchain: String,
    pub features: Vec<String>,
    pub policy_digest: String,
    pub commands: Vec<String>,
}

fn push_len_bytes(buf: &mut Vec<u8>, bytes: &[u8]) {
    buf.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
    buf.extend_from_slice(bytes);
}

fn push_len_str(buf: &mut Vec<u8>, s: &str) {
    push_len_bytes(buf, s.as_bytes());
}

/// Compute canonical `b3:<hex64>` execution-input digest over `inputs`.
#[must_use]
pub fn compute_execution_input_digest(inputs: &ExecutionInputs) -> String {
    let mut buf = Vec::new();
    push_len_str(&mut buf, "fchem.execution-input-digest.v1");

    push_len_str(&mut buf, "tree_entries");
    buf.extend_from_slice(&(inputs.tree_entries.len() as u64).to_be_bytes());
    for (path, (mode, blob_sha)) in &inputs.tree_entries {
        push_len_str(&mut buf, path);
        push_len_str(&mut buf, mode);
        push_len_str(&mut buf, blob_sha);
    }

    push_len_str(&mut buf, "locks");
    buf.extend_from_slice(&(inputs.locks.len() as u64).to_be_bytes());
    for (k, v) in &inputs.locks {
        push_len_str(&mut buf, k);
        push_len_str(&mut buf, v);
    }

    push_len_str(&mut buf, "deps_closure");
    buf.extend_from_slice(&(inputs.deps_closure.len() as u64).to_be_bytes());
    for (k, v) in &inputs.deps_closure {
        push_len_str(&mut buf, k);
        push_len_str(&mut buf, v);
    }

    push_len_str(&mut buf, "fixtures");
    buf.extend_from_slice(&(inputs.fixtures.len() as u64).to_be_bytes());
    for (k, v) in &inputs.fixtures {
        push_len_str(&mut buf, k);
        push_len_str(&mut buf, v);
    }

    push_len_str(&mut buf, "toolchain");
    push_len_str(&mut buf, &inputs.toolchain);

    push_len_str(&mut buf, "features");
    let mut sorted_features = inputs.features.clone();
    sorted_features.sort();
    buf.extend_from_slice(&(sorted_features.len() as u64).to_be_bytes());
    for feat in &sorted_features {
        push_len_str(&mut buf, feat);
    }

    push_len_str(&mut buf, "policy_digest");
    push_len_str(&mut buf, &inputs.policy_digest);

    push_len_str(&mut buf, "commands");
    buf.extend_from_slice(&(inputs.commands.len() as u64).to_be_bytes());
    for cmd in &inputs.commands {
        push_len_str(&mut buf, cmd);
    }

    b3::digest(&buf)
}

fn is_lockfile_path(path: &str) -> bool {
    path == "Cargo.lock"
        || path == "franken-stack.lock"
        || path == "upstream.lock"
        || path.ends_with("/Cargo.lock")
        || path.ends_with(".lock")
}

/// Collect [`ExecutionInputs`] strictly from `commit`'s committed tree in `git_dir` (never reading
/// the working tree), excluding only `policy.receipt_only_prefixes`.
pub fn collect_commit_execution_inputs(
    git_dir: &Path,
    commit: &str,
    policy: &QualificationPolicy,
    deps_closure: BTreeMap<String, String>,
    fixtures: BTreeMap<String, String>,
) -> Result<ExecutionInputs, DsrError> {
    validate_sha1("commit", commit)?;
    let ls = git_bytes(git_dir, &["ls-tree", "-r", "-z", commit])?;

    let mut tree_entries = BTreeMap::new();
    let mut locks = BTreeMap::new();

    for rec in ls.split(|&b| b == 0).filter(|s| !s.is_empty()) {
        let rec_str = std::str::from_utf8(rec)
            .map_err(|_| DsrError::new("dsr/digest-utf8", "non-UTF-8 ls-tree entry"))?;
        let Some((meta, path)) = rec_str.split_once('\t') else {
            return Err(DsrError::new(
                "dsr/digest-parse",
                format!("malformed ls-tree entry `{rec_str}`"),
            ));
        };
        if policy.is_receipt_only_path(path) {
            continue;
        }
        let cols: Vec<&str> = meta.split_whitespace().collect();
        if cols.len() != 3 {
            return Err(DsrError::new(
                "dsr/digest-parse",
                format!("unexpected ls-tree columns `{meta}`"),
            ));
        }
        let (mode, obj_id) = (cols[0].to_owned(), cols[2].to_owned());
        if is_lockfile_path(path) {
            let blob = git_bytes(git_dir, &["cat-file", "blob", &obj_id])?;
            locks.insert(path.to_owned(), b3::digest(&blob));
        }
        tree_entries.insert(path.to_owned(), (mode, obj_id));
    }

    Ok(ExecutionInputs {
        tree_entries,
        locks,
        deps_closure,
        fixtures,
        toolchain: policy.toolchain.clone(),
        features: policy.features.clone(),
        policy_digest: policy.canonical_digest(),
        commands: policy.commands.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_ordering_is_stable_across_feature_permutations() {
        let mut a = ExecutionInputs {
            tree_entries: BTreeMap::from([(
                "src/lib.rs".to_owned(),
                ("100644".to_owned(), "a".repeat(40)),
            )]),
            locks: BTreeMap::from([("Cargo.lock".to_owned(), b3::digest(b"lock-v1"))]),
            deps_closure: BTreeMap::from([("asupersync".to_owned(), "b".repeat(40))]),
            fixtures: BTreeMap::new(),
            toolchain: "nightly-2026-08-31".to_owned(),
            features: vec!["feat-a".to_owned(), "feat-b".to_owned()],
            policy_digest: b3::digest(b"pol-v1"),
            commands: vec!["cargo xtask ci --lane merge".to_owned()],
        };
        let d1 = compute_execution_input_digest(&a);
        a.features.reverse();
        let d2 = compute_execution_input_digest(&a);
        assert_eq!(d1, d2);
    }
}
