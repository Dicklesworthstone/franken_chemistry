//! Protected qualification receipt (`qualification.json`) and DSR aggregate receipt (`receipt.json`)
//! serialization and §47.6 join verification (BD-603.04, BD-603.06; AR04, R6 review).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use crate::json::{JsonValue, format_json_string as jstr, parse_json_strict};

use super::policy::{QualificationPolicy, SeparationMode, StrongPrincipalAttestation};
use super::sha256::{compute_dsr_clean_snapshot, sha256_hex};
use super::{DsrError, git_stdout, validate_sha1};

fn json_bool(v: &JsonValue) -> Option<bool> {
    match v {
        JsonValue::Bool(b) => Some(*b),
        _ => None,
    }
}

fn json_i32(v: &JsonValue) -> Option<i32> {
    match v {
        JsonValue::Number(raw) => raw.parse::<i32>().ok(),
        _ => None,
    }
}

/// One executed command record bound into `qualification.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandRecord {
    pub command: String,
    pub exit_code: i32,
    pub stdout_b3: String,
    pub stderr_b3: String,
    pub log_sha256: String,
}

/// Honest read-containment observation bound into `qualification.json` (§46.6, R6X E08, BD-603.13).
///
/// Replaces the legacy constant-`false` stub: only Linux `strace -f -y` observation yields
/// `OsTracedLinux` (and hard-containment credit when `undeclared_paths` is empty); macOS or hosts
/// without `strace` honestly record `CleanExportUnobserved`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContainmentEvidence {
    OsTracedLinux {
        tool: String,
        allowlist_b3: String,
        /// Canonicalized allowlisted read paths observed during execution (sorted, deduplicated),
        /// persisted for §49.3 rule 2 `observed_reads subset registries/gate_inputs.toml` reuse checks.
        observed_reads: Vec<String>,
        /// Canonicalized observed read paths outside the declared allowlist (non-empty => fail).
        undeclared_paths: Vec<String>,
    },
    CleanExportUnobserved {
        host_os: String,
        reason: String,
    },
}

fn is_valid_b3_digest(s: &str) -> bool {
    s.strip_prefix("b3:").is_some_and(|h| {
        h.len() == 64 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

fn push_json_str_array(out: &mut String, items: &[String]) {
    out.push('[');
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&jstr(item));
    }
    out.push(']');
}

impl ContainmentEvidence {
    /// True iff OS-level syscall tracing observed one or more reads outside the declared allowlist.
    #[must_use]
    pub fn undeclared_reads_detected(&self) -> bool {
        match self {
            Self::OsTracedLinux {
                undeclared_paths, ..
            } => !undeclared_paths.is_empty(),
            Self::CleanExportUnobserved { .. } => false,
        }
    }

    /// True iff OS-level syscall tracing ran and observed zero undeclared reads (§46.6 hard credit).
    #[must_use]
    pub fn is_os_verified(&self) -> bool {
        match self {
            Self::OsTracedLinux {
                tool,
                allowlist_b3,
                undeclared_paths,
                ..
            } => !tool.trim().is_empty() && is_valid_b3_digest(allowlist_b3) && undeclared_paths.is_empty(),
            Self::CleanExportUnobserved { .. } => false,
        }
    }

    /// Canonicalized observed allowlisted reads (empty when unobserved).
    #[must_use]
    pub fn observed_reads(&self) -> &[String] {
        match self {
            Self::OsTracedLinux { observed_reads, .. } => observed_reads,
            Self::CleanExportUnobserved { .. } => &[],
        }
    }

    /// Canonicalized undeclared read paths caught outside the allowlist.
    #[must_use]
    pub fn undeclared_paths(&self) -> &[String] {
        match self {
            Self::OsTracedLinux {
                undeclared_paths, ..
            } => undeclared_paths,
            Self::CleanExportUnobserved { .. } => &[],
        }
    }

    /// Deterministic JSON serialization.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        match self {
            Self::OsTracedLinux {
                tool,
                allowlist_b3,
                observed_reads,
                undeclared_paths,
            } => {
                let _ = write!(
                    out,
                    "{{\"kind\":\"os-traced-linux\",\"tool\":{},\"allowlist_b3\":{},\"observed_reads\":",
                    jstr(tool),
                    jstr(allowlist_b3),
                );
                push_json_str_array(&mut out, observed_reads);
                out.push_str(",\"undeclared_paths\":");
                push_json_str_array(&mut out, undeclared_paths);
                out.push('}');
            }
            Self::CleanExportUnobserved { host_os, reason } => {
                let _ = write!(
                    out,
                    "{{\"kind\":\"clean-export-unobserved\",\"host_os\":{},\"reason\":{}}}",
                    jstr(host_os),
                    jstr(reason),
                );
            }
        }
        out
    }

    /// Strict parse from a `qualification.json` object value.
    pub fn from_json_value(v: &JsonValue) -> Result<Self, DsrError> {
        let obj = v.as_object().ok_or_else(|| {
            DsrError::new(
                "dsr/receipt-parse",
                "containment_evidence must be a JSON object",
            )
        })?;
        let req_str = |k: &str| -> Result<String, DsrError> {
            obj.get(k)
                .and_then(JsonValue::as_str)
                .map(str::to_owned)
                .ok_or_else(|| {
                    DsrError::new(
                        "dsr/receipt-parse",
                        format!("missing string `containment_evidence.{k}`"),
                    )
                })
        };
        let req_str_arr = |k: &str| -> Result<Vec<String>, DsrError> {
            let arr = obj.get(k).and_then(JsonValue::as_array).ok_or_else(|| {
                DsrError::new(
                    "dsr/receipt-parse",
                    format!("missing array `containment_evidence.{k}`"),
                )
            })?;
            let mut out = Vec::with_capacity(arr.len());
            for item in arr {
                out.push(
                    item.as_str()
                        .ok_or_else(|| {
                            DsrError::new(
                                "dsr/receipt-parse",
                                format!("non-string element in `containment_evidence.{k}`"),
                            )
                        })?
                        .to_owned(),
                );
            }
            Ok(out)
        };
        match req_str("kind")?.as_str() {
            "os-traced-linux" => Ok(Self::OsTracedLinux {
                tool: req_str("tool")?,
                allowlist_b3: req_str("allowlist_b3")?,
                observed_reads: req_str_arr("observed_reads")?,
                undeclared_paths: req_str_arr("undeclared_paths")?,
            }),
            "clean-export-unobserved" => Ok(Self::CleanExportUnobserved {
                host_os: req_str("host_os")?,
                reason: req_str("reason")?,
            }),
            other => Err(DsrError::new(
                "dsr/receipt-parse",
                format!("unknown containment_evidence.kind `{other}`"),
            )),
        }
    }
}

/// Qualification receipt written ONLY by the protected writer outside the candidate tree (§47.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualificationReceipt {
    pub schema: String,
    pub writer_authority_id: String,
    pub separation_mode: SeparationMode,
    pub candidate_commit: String,
    pub candidate_tree: String,
    pub base_commit: String,
    pub execution_input_digest: String,
    pub policy_digest: String,
    pub toolchain: String,
    pub features: Vec<String>,
    pub locks: BTreeMap<String, String>,
    pub deps_closure: BTreeMap<String, String>,
    pub controls_executed: Vec<String>,
    pub commands: Vec<CommandRecord>,
    pub dirty_before: bool,
    pub dirty_after: bool,
    pub github_actions_run_id: Option<String>,
    pub out_dir_fresh: bool,
    pub containment_evidence: ContainmentEvidence,
    pub undeclared_reads_detected: bool,
    pub source_mutated_during_build: bool,
    pub qualified: bool,
}

impl QualificationReceipt {
    /// Deterministic JSON encoding of `qualification.json`.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        let _ = write!(
            out,
            "{{\"schema\":{},\"writer_authority_id\":{},\"separation_mode\":{},\
             \"candidate_commit\":{},\"candidate_tree\":{},\"base_commit\":{},\
             \"execution_input_digest\":{},\"policy_digest\":{},\"toolchain\":{},\"features\":[",
            jstr(&self.schema),
            jstr(&self.writer_authority_id),
            jstr(self.separation_mode.as_str()),
            jstr(&self.candidate_commit),
            jstr(&self.candidate_tree),
            jstr(&self.base_commit),
            jstr(&self.execution_input_digest),
            jstr(&self.policy_digest),
            jstr(&self.toolchain),
        );
        for (i, f) in self.features.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&jstr(f));
        }
        out.push_str("],\"locks\":{");
        for (i, (k, v)) in self.locks.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(out, "{}:{}", jstr(k), jstr(v));
        }
        out.push_str("},\"deps_closure\":{");
        for (i, (k, v)) in self.deps_closure.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(out, "{}:{}", jstr(k), jstr(v));
        }
        out.push_str("},\"controls_executed\":[");
        for (i, c) in self.controls_executed.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&jstr(c));
        }
        out.push_str("],\"commands\":[");
        for (i, cmd) in self.commands.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(
                out,
                "{{\"command\":{},\"exit_code\":{},\"stdout_b3\":{},\"stderr_b3\":{},\"log_sha256\":{}}}",
                jstr(&cmd.command),
                cmd.exit_code,
                jstr(&cmd.stdout_b3),
                jstr(&cmd.stderr_b3),
                jstr(&cmd.log_sha256)
            );
        }
        let ga_val = self
            .github_actions_run_id
            .as_deref()
            .map_or_else(|| "null".to_owned(), jstr);
        let _ = write!(
            out,
            "],\"dirty_before\":{},\"dirty_after\":{},\"github_actions_run_id\":{},\
             \"out_dir_fresh\":{},\"containment_evidence\":{},\"undeclared_reads_detected\":{},\"source_mutated_during_build\":{},\
             \"qualified\":{}}}",
            self.dirty_before,
            self.dirty_after,
            ga_val,
            self.out_dir_fresh,
            self.containment_evidence.to_json(),
            self.undeclared_reads_detected,
            self.source_mutated_during_build,
            self.qualified
        );
        out
    }

    /// Strict RFC 8259 JSON parse of `qualification.json` (rejects duplicate keys).
    pub fn from_json(raw: &str) -> Result<Self, DsrError> {
        let root = parse_json_strict(raw).map_err(|e| {
            DsrError::new("dsr/receipt-parse", format!("parse qualification.json: {e}"))
        })?;
        let obj = root.as_object().ok_or_else(|| {
            DsrError::new("dsr/receipt-parse", "qualification.json must be a JSON object")
        })?;
        let req_str = |k: &str| -> Result<String, DsrError> {
            obj.get(k)
                .and_then(JsonValue::as_str)
                .map(str::to_owned)
                .ok_or_else(|| {
                    DsrError::new("dsr/receipt-parse", format!("missing string `{k}`"))
                })
        };
        let req_bool = |k: &str| -> Result<bool, DsrError> {
            obj.get(k).and_then(json_bool).ok_or_else(|| {
                DsrError::new("dsr/receipt-parse", format!("missing bool `{k}`"))
            })
        };
        let req_str_arr = |k: &str| -> Result<Vec<String>, DsrError> {
            let arr = obj.get(k).and_then(JsonValue::as_array).ok_or_else(|| {
                DsrError::new("dsr/receipt-parse", format!("missing array `{k}`"))
            })?;
            let mut out = Vec::with_capacity(arr.len());
            for v in arr {
                out.push(
                    v.as_str()
                        .ok_or_else(|| {
                            DsrError::new("dsr/receipt-parse", format!("non-string in `{k}`"))
                        })?
                        .to_owned(),
                );
            }
            Ok(out)
        };
        let req_str_map = |k: &str| -> Result<BTreeMap<String, String>, DsrError> {
            let map = obj.get(k).and_then(JsonValue::as_object).ok_or_else(|| {
                DsrError::new("dsr/receipt-parse", format!("missing object `{k}`"))
            })?;
            let mut out = BTreeMap::new();
            for (mk, mv) in map {
                let s = mv.as_str().ok_or_else(|| {
                    DsrError::new(
                        "dsr/receipt-parse",
                        format!("non-string value in `{k}.{mk}`"),
                    )
                })?;
                out.insert(mk.clone(), s.to_owned());
            }
            Ok(out)
        };

        let cmds_arr = obj
            .get("commands")
            .and_then(JsonValue::as_array)
            .ok_or_else(|| DsrError::new("dsr/receipt-parse", "missing array `commands`"))?;
        let mut commands = Vec::with_capacity(cmds_arr.len());
        for cval in cmds_arr {
            let cobj = cval.as_object().ok_or_else(|| {
                DsrError::new("dsr/receipt-parse", "command item must be object")
            })?;
            let c_str = |k: &str| -> Result<String, DsrError> {
                cobj.get(k)
                    .and_then(JsonValue::as_str)
                    .map(str::to_owned)
                    .ok_or_else(|| {
                        DsrError::new("dsr/receipt-parse", format!("missing command.{k}"))
                    })
            };
            let exit_code = cobj
                .get("exit_code")
                .and_then(json_i32)
                .ok_or_else(|| DsrError::new("dsr/receipt-parse", "missing or invalid command.exit_code"))?;
            commands.push(CommandRecord {
                command: c_str("command")?,
                exit_code,
                stdout_b3: c_str("stdout_b3")?,
                stderr_b3: c_str("stderr_b3")?,
                log_sha256: c_str("log_sha256")?,
            });
        }

        let github_actions_run_id = match obj.get("github_actions_run_id") {
            Some(JsonValue::Null) | None => None,
            Some(JsonValue::String(s)) if !s.trim().is_empty() => Some(s.clone()),
            Some(JsonValue::String(_)) => None,
            Some(_) => {
                return Err(DsrError::new(
                    "dsr/receipt-parse",
                    "github_actions_run_id must be string or null",
                ));
            }
        };

        let containment_val = obj.get("containment_evidence").ok_or_else(|| {
            DsrError::new("dsr/receipt-parse", "missing object `containment_evidence`")
        })?;
        let containment_evidence = ContainmentEvidence::from_json_value(containment_val)?;

        Ok(Self {
            schema: req_str("schema")?,
            writer_authority_id: req_str("writer_authority_id")?,
            separation_mode: SeparationMode::parse(&req_str("separation_mode")?)?,
            candidate_commit: req_str("candidate_commit")?,
            candidate_tree: req_str("candidate_tree")?,
            base_commit: req_str("base_commit")?,
            execution_input_digest: req_str("execution_input_digest")?,
            policy_digest: req_str("policy_digest")?,
            toolchain: req_str("toolchain")?,
            features: req_str_arr("features")?,
            locks: req_str_map("locks")?,
            deps_closure: req_str_map("deps_closure")?,
            controls_executed: req_str_arr("controls_executed")?,
            commands,
            dirty_before: req_bool("dirty_before")?,
            dirty_after: req_bool("dirty_after")?,
            github_actions_run_id,
            out_dir_fresh: req_bool("out_dir_fresh")?,
            containment_evidence,
            undeclared_reads_detected: req_bool("undeclared_reads_detected")?,
            source_mutated_during_build: req_bool("source_mutated_during_build")?,
            qualified: req_bool("qualified")?,
        })
    }
}

/// One check in DSR's receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsrCheck {
    pub command: String,
    pub executed: bool,
    pub passed: bool,
    /// `None` when the check was only planned or never started.
    pub exit_code: Option<i32>,
    /// The log's path inside the run directory, and its SHA-256.
    pub log: Option<(String, String)>,
}

/// DSR's aggregate quality receipt (`receipt.json`, §47.6 rule 2, BD-603.06), read by the names `dsr` itself writes
/// (`src/quality_gates.sh`; the same at the pinned `e58169f330` and in 0.2.3). DSR writes absolute paths. They are kept
/// relative to its run directory, so a receipt can still be checked after that directory has moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsrAggregateReceipt {
    pub dsr_version: String,
    pub tool: String,
    /// `passed`, `failed`, `planned` (a dry run), `interrupted`, `incomplete` or `invalidated-…`.
    pub status: String,
    pub dry_run: bool,
    pub skipped: bool,
    pub before_snapshot: String,
    pub after_snapshot: String,
    pub before_config_sha256: String,
    pub after_config_sha256: String,
    pub config_file: String,
    pub checks: Vec<DsrCheck>,
}

impl DsrAggregateReceipt {
    pub fn from_json(raw: &str) -> Result<Self, DsrError> {
        let bad = |what: String| DsrError::new("dsr/aggregate-parse", what);
        let root = parse_json_strict(raw).map_err(|e| bad(format!("parse receipt.json: {e}")))?;
        let obj = root
            .as_object()
            .ok_or_else(|| bad("receipt.json must be a JSON object".to_owned()))?;
        let text = |k: &str| -> Result<String, DsrError> {
            obj.get(k)
                .and_then(JsonValue::as_str)
                .map(str::to_owned)
                .ok_or_else(|| bad(format!("missing string `{k}`")))
        };
        let flag = |k: &str| -> Result<bool, DsrError> {
            obj.get(k)
                .and_then(json_bool)
                .ok_or_else(|| bad(format!("missing bool `{k}`")))
        };
        let run_dir = text("run_dir")?;
        let inside = |path: &str| -> Result<String, DsrError> {
            path.strip_prefix(run_dir.as_str())
                .and_then(|rest| rest.strip_prefix('/'))
                .map(str::to_owned)
                .ok_or_else(|| {
                    DsrError::new(
                        "dsr/run-dir-mismatch",
                        format!("`{path}` is not in DSR's run directory `{run_dir}`"),
                    )
                })
        };
        let listed = obj
            .get("checks")
            .and_then(JsonValue::as_array)
            .ok_or_else(|| bad("missing array `checks`".to_owned()))?;
        let mut checks = Vec::with_capacity(listed.len());
        for (i, item) in listed.iter().enumerate() {
            let missing = |k: &str| bad(format!("missing `checks[{i}].{k}`"));
            let check = item.as_object().ok_or_else(|| missing("command"))?;
            let text = |k: &str| check.get(k).and_then(JsonValue::as_str);
            let flag = |k: &str| check.get(k).and_then(json_bool).ok_or_else(|| missing(k));
            checks.push(DsrCheck {
                command: text("command")
                    .ok_or_else(|| missing("command"))?
                    .to_owned(),
                executed: flag("executed")?,
                passed: flag("passed")?,
                exit_code: check.get("exit_code").and_then(json_i32),
                log: match (text("log_path"), text("log_sha256")) {
                    (Some(path), Some(sha)) => Some((inside(path)?, sha.to_owned())),
                    _ => None,
                },
            });
        }
        Ok(Self {
            dsr_version: text("dsr_version")?,
            tool: text("tool")?,
            status: text("status")?,
            dry_run: flag("dry_run")?,
            skipped: flag("skipped")?,
            before_snapshot: text("source_before")?,
            after_snapshot: text("source_after")?,
            before_config_sha256: text("config_sha256")?,
            after_config_sha256: text("config_sha256_after")?,
            config_file: inside(&text("config_snapshot_path")?)?,
            checks,
        })
    }
}

/// Verify a `QualificationReceipt` against the installed `QualificationPolicy` (BD-603.01/.04/.07).
pub fn verify_qualification_receipt(
    receipt: &QualificationReceipt,
    policy: &QualificationPolicy,
    require_strong_principal: bool,
    strong_att: Option<&StrongPrincipalAttestation>,
) -> Result<(), DsrError> {
    policy.validate(strong_att)?;
    if receipt.schema != "fchem.dsr.qualification.v1" {
        return Err(DsrError::new(
            "dsr/invalid-receipt-schema",
            format!("unexpected qualification schema `{}`", receipt.schema),
        ));
    }
    if receipt.writer_authority_id != policy.authority_id {
        return Err(DsrError::new(
            "dsr/untrusted-writer",
            format!(
                "receipt writer `{}` does not match installed authority `{}` (§47.6 rule 6)",
                receipt.writer_authority_id, policy.authority_id
            ),
        ));
    }
    if require_strong_principal || receipt.separation_mode == SeparationMode::StrongPrincipal {
        if !policy.strong_promotion_enabled {
            return Err(DsrError::new(
                "dsr/strong-principal-unverified",
                "strong promotion is disabled in installed policy until BD-608 passes (§47.6 rule 6)",
            ));
        }
        let Some(att) = strong_att else {
            return Err(DsrError::new(
                "dsr/strong-principal-unverified",
                "strong promotion requires verified BD-608 OS principal attestation",
            ));
        };
        att.verify()?;
    }
    if let Some(ref run_id) = receipt.github_actions_run_id {
        return Err(DsrError::new(
            "dsr/github-actions-forbidden",
            format!(
                "qualification receipt cites forbidden GitHub Actions run ID `{run_id}` (§47.6 rule 1, AR04)"
            ),
        ));
    }
    validate_sha1("candidate_commit", &receipt.candidate_commit)?;
    validate_sha1("candidate_tree", &receipt.candidate_tree)?;
    validate_sha1("base_commit", &receipt.base_commit)?;
    let valid_digest = receipt
        .execution_input_digest
        .strip_prefix("b3:")
        .is_some_and(|h| {
            h.len() == 64 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        });
    if !valid_digest {
        return Err(DsrError::new(
            "dsr/invalid-input-digest",
            format!(
                "receipt execution_input_digest `{}` is not valid b3:<hex64>",
                receipt.execution_input_digest
            ),
        ));
    }

    let expected_policy_digest = policy.canonical_digest();
    if receipt.policy_digest != expected_policy_digest {
        return Err(DsrError::new(
            "dsr/policy-digest-mismatch",
            format!(
                "receipt policy_digest `{}` does not match installed policy `{expected_policy_digest}`",
                receipt.policy_digest
            ),
        ));
    }
    if receipt.toolchain != policy.toolchain {
        return Err(DsrError::new(
            "dsr/toolchain-mismatch",
            format!(
                "receipt toolchain `{}` does not match installed policy `{}`",
                receipt.toolchain, policy.toolchain
            ),
        ));
    }
    let mut rec_feats = receipt.features.clone();
    let mut pol_feats = policy.features.clone();
    rec_feats.sort();
    pol_feats.sort();
    if rec_feats != pol_feats {
        return Err(DsrError::new(
            "dsr/features-mismatch",
            "receipt feature set does not match installed policy",
        ));
    }
    if receipt.dirty_before || receipt.dirty_after {
        return Err(DsrError::new(
            "dsr/dirty-snapshot-refused",
            "qualification receipt reports dirty worktree before or after run (R6 review)",
        ));
    }
    if !receipt.out_dir_fresh {
        return Err(DsrError::new(
            "dsr/stale-cache-out-dir",
            "qualification ran against a non-fresh / unattested OUT_DIR (R6X E08)",
        ));
    }
    if let ContainmentEvidence::OsTracedLinux {
        tool,
        allowlist_b3,
        ..
    } = &receipt.containment_evidence
        && (tool.trim().is_empty() || !is_valid_b3_digest(allowlist_b3))
    {
        return Err(DsrError::new(
            "dsr/invalid-containment-evidence",
            "OsTracedLinux containment_evidence requires non-empty tool and valid b3:<hex64> allowlist_b3",
        ));
    }
    if receipt.containment_evidence.undeclared_reads_detected() != receipt.undeclared_reads_detected
    {
        return Err(DsrError::new(
            "dsr/containment-evidence-mismatch",
            "receipt undeclared_reads_detected disagrees with containment_evidence",
        ));
    }
    if receipt.undeclared_reads_detected {
        let paths = receipt.containment_evidence.undeclared_paths();
        let detail = if paths.is_empty() {
            "qualification detected an undeclared sibling/host read outside declared inputs (R6X E08)"
                .to_owned()
        } else {
            format!(
                "qualification detected {} undeclared read(s) outside declared allowlist (R6X E08): {}",
                paths.len(),
                paths.join(", ")
            )
        };
        return Err(DsrError::new("dsr/undeclared-read-detected", detail));
    }
    if (require_strong_principal || receipt.separation_mode == SeparationMode::StrongPrincipal)
        && !receipt.containment_evidence.is_os_verified()
    {
        return Err(DsrError::new(
            "dsr/containment-unobserved",
            "strong-principal / hard-containment credit requires OsTracedLinux evidence with zero undeclared reads (§46.6)",
        ));
    }
    if receipt.source_mutated_during_build {
        return Err(DsrError::new(
            "dsr/mutable-source-detected",
            "qualification detected source mutation during build (mutate-then-restore control)",
        ));
    }
    let exec_set: BTreeSet<&str> = receipt
        .controls_executed
        .iter()
        .map(String::as_str)
        .collect();
    for ctrl in &policy.required_controls {
        if !exec_set.contains(ctrl.as_str()) {
            return Err(DsrError::new(
                "dsr/mandatory-control-missing",
                format!("receipt omitted mandatory control `{ctrl}` (§47.6 rule 6)"),
            ));
        }
    }
    if receipt.commands.is_empty() {
        return Err(DsrError::new(
            "dsr/no-commands-executed",
            "qualification receipt recorded zero executed commands",
        ));
    }
    let executed_cmds: Vec<&str> = receipt.commands.iter().map(|c| c.command.as_str()).collect();
    let required_cmds: Vec<&str> = policy.commands.iter().map(String::as_str).collect();
    if executed_cmds != required_cmds {
        return Err(DsrError::new(
            "dsr/commands-mismatch",
            "qualification receipt executed commands do not match installed policy commands",
        ));
    }
    for cmd in &receipt.commands {
        if cmd.exit_code != 0 {
            return Err(DsrError::new(
                "dsr/qualification-failed",
                format!(
                    "qualification command `{}` exited non-zero ({})",
                    cmd.command, cmd.exit_code
                ),
            ));
        }
    }
    if !receipt.qualified {
        return Err(DsrError::new(
            "dsr/qualification-failed",
            "qualification receipt has qualified=false",
        ));
    }
    Ok(())
}

/// The file beside `qualification.json` that holds the output of the receipt's command `index`.
pub(super) fn command_log(index: usize) -> String {
    format!("qualification-{}.log", index + 1)
}

/// The output kept beside the receipt is the output each command's record names (BD-603.04).
pub fn verify_command_logs(
    receipt: &QualificationReceipt,
    receipt_path: &Path,
) -> Result<(), DsrError> {
    for (index, command) in receipt.commands.iter().enumerate() {
        let log = receipt_path.with_file_name(command_log(index));
        let found = std::fs::read(&log).map(|bytes| sha256_hex(&bytes));
        if found.as_ref().ok() != Some(&command.log_sha256) {
            return Err(DsrError::new(
                "dsr/command-log-mismatch",
                format!(
                    "the receipt records SHA-256 `{}` for the output of `{}`; `{}` gives {found:?}",
                    command.log_sha256,
                    command.command,
                    log.display()
                ),
            ));
        }
    }
    Ok(())
}

/// Full §47.6 rule 2 DSR aggregate receipt join verification (`BD-603.06`, R3X AR04, R6 review).
pub fn verify_dsr_join(
    git_dir: &Path,
    run_dir: &Path,
    qual_receipt_path: &Path,
    dsr_receipt_path: &Path,
    qual: &QualificationReceipt,
    dsr: &DsrAggregateReceipt,
) -> Result<(), DsrError> {
    // Both receipts must live inside the same bound out-of-tree run directory.
    let canon_run = std::fs::canonicalize(run_dir).map_err(|e| {
        DsrError::new(
            "dsr/run-dir-missing",
            format!("canonicalize run dir `{}`: {e}", run_dir.display()),
        )
    })?;
    let canon_q = std::fs::canonicalize(qual_receipt_path).map_err(|e| {
        DsrError::new(
            "dsr/run-dir-mismatch",
            format!("canonicalize qualification receipt: {e}"),
        )
    })?;
    let canon_d = std::fs::canonicalize(dsr_receipt_path).map_err(|e| {
        DsrError::new(
            "dsr/run-dir-mismatch",
            format!("canonicalize DSR receipt: {e}"),
        )
    })?;
    if !canon_q.starts_with(&canon_run) || !canon_d.starts_with(&canon_run) {
        return Err(DsrError::new(
            "dsr/run-dir-mismatch",
            "qualification.json and DSR receipt.json must both reside in the bound run directory (§47.6 rule 2)",
        ));
    }

    if dsr.tool != "franken_chemistry" {
        return Err(DsrError::new(
            "dsr/wrong-tool",
            format!(
                "DSR ran the checks of `{}`, not `franken_chemistry`",
                dsr.tool
            ),
        ));
    }
    if dsr.dry_run || dsr.status == "planned" {
        return Err(DsrError::new(
            "dsr/dry-run-not-pass",
            format!(
                "DSR dry run (status={}, dry_run={}) is never a pass (§47.6 rule 2)",
                dsr.status, dsr.dry_run
            ),
        ));
    }
    if dsr.skipped {
        return Err(DsrError::new(
            "dsr/aggregate-skipped",
            "DSR aggregate receipt marked skipped=true",
        ));
    }
    // DSR also reports these two as a status; the snapshots and hashes say which one it was.
    if dsr.before_snapshot != dsr.after_snapshot {
        return Err(DsrError::new(
            "dsr/tree-moved-during-run",
            format!(
                "tree moved during DSR run: before `{}` != after `{}` (exit 1)",
                dsr.before_snapshot, dsr.after_snapshot
            ),
        ));
    }
    if dsr.before_config_sha256 != dsr.after_config_sha256 {
        return Err(DsrError::new(
            "dsr/config-mutated-during-run",
            "DSR config_sha256 != config_sha256_after",
        ));
    }
    // §47.6 rule 2: one static `required_checks:` entry, the one that qualifies the candidate.
    let [check] = dsr.checks.as_slice() else {
        return Err(DsrError::new(
            "dsr/static-check-missing",
            format!("DSR ran {} checks, not the one static entry", dsr.checks.len()),
        ));
    };
    if !check.command.contains("dsr-qualify") {
        return Err(DsrError::new(
            "dsr/static-check-missing",
            format!(
                "DSR's check does not run `dsr-qualify`: `{}`",
                check.command
            ),
        ));
    }
    if dsr.status != "passed" || !check.executed || !check.passed || check.exit_code != Some(0) {
        return Err(DsrError::new(
            "dsr/aggregate-failed",
            format!(
                "DSR aggregate failed (status={}, executed={}, passed={}, exit_code={:?})",
                dsr.status, check.executed, check.passed, check.exit_code
            ),
        ));
    }
    let Some((check_log_file, check_log_sha256)) = &check.log else {
        return Err(DsrError::new(
            "dsr/missing-check-log",
            "DSR's receipt names no log for the check",
        ));
    };

    // Recompute the clean snapshot directly from the qualification commit's tree in `git_dir`.
    // A receipt fixture with matching candidate HEADs and identical dirty snapshots fails here!
    let expected_tree = git_stdout(git_dir, &["rev-parse", &format!("{}^{{tree}}", qual.candidate_commit)])?;
    if expected_tree != qual.candidate_tree {
        return Err(DsrError::new(
            "dsr/join-tree-mismatch",
            format!(
                "qualification candidate_tree `{}` does not match commit `{}` tree `{expected_tree}`",
                qual.candidate_tree, qual.candidate_commit
            ),
        ));
    }
    let clean = compute_dsr_clean_snapshot(git_dir, &qual.candidate_commit)?;
    let expected_triple = clean.to_triple();
    if dsr.before_snapshot != expected_triple || dsr.after_snapshot != expected_triple {
        return Err(DsrError::new(
            "dsr/dirty-snapshot-refused",
            format!(
                "DSR snapshots (`{}` / `{}`) do not match recomputed clean snapshot `{expected_triple}` (R6 review)",
                dsr.before_snapshot, dsr.after_snapshot
            ),
        ));
    }

    // Recompute retained config SHA-256 and check-log SHA-256 inside the bound run dir.
    let reject_unsafe_rel = |rel: &str, label: &str| -> Result<(), DsrError> {
        let p = Path::new(rel);
        if rel.trim().is_empty()
            || p.is_absolute()
            || p.components()
                .any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_)))
        {
            return Err(DsrError::new(
                "dsr/run-dir-mismatch",
                format!("{label} `{rel}` must be a relative path inside the bound run directory"),
            ));
        }
        Ok(())
    };
    reject_unsafe_rel(&dsr.config_file, "retained DSR config file")?;
    reject_unsafe_rel(check_log_file, "DSR check log file")?;

    let cfg_path = canon_run.join(&dsr.config_file);
    let canon_cfg = std::fs::canonicalize(&cfg_path).map_err(|e| {
        DsrError::new(
            "dsr/missing-retained-config",
            format!("retained config `{}` unreadable: {e}", cfg_path.display()),
        )
    })?;
    if !canon_cfg.starts_with(&canon_run) {
        return Err(DsrError::new(
            "dsr/run-dir-mismatch",
            "retained DSR config file escapes bound run directory",
        ));
    }
    let actual_cfg_sha = sha256_hex(&std::fs::read(&canon_cfg).map_err(|e| {
        DsrError::new("dsr/missing-retained-config", format!("read config: {e}"))
    })?);
    if actual_cfg_sha != dsr.before_config_sha256 {
        return Err(DsrError::new(
            "dsr/config-sha-mismatch",
            format!(
                "retained config SHA-256 mismatch: expected {}, actual {actual_cfg_sha}",
                dsr.before_config_sha256
            ),
        ));
    }

    let log_path = canon_run.join(check_log_file);
    let canon_log = std::fs::canonicalize(&log_path).map_err(|e| {
        DsrError::new(
            "dsr/missing-check-log",
            format!("DSR check log `{}` unreadable: {e}", log_path.display()),
        )
    })?;
    if !canon_log.starts_with(&canon_run) {
        return Err(DsrError::new(
            "dsr/run-dir-mismatch",
            "DSR check log file escapes bound run directory",
        ));
    }
    let actual_log_sha = sha256_hex(&std::fs::read(&canon_log).map_err(|e| {
        DsrError::new("dsr/missing-check-log", format!("read check log: {e}"))
    })?);
    if actual_log_sha != *check_log_sha256 {
        return Err(DsrError::new(
            "dsr/check-log-sha-mismatch",
            format!(
                "DSR check log SHA-256 mismatch: expected {check_log_sha256}, actual {actual_log_sha}"
            ),
        ));
    }

    Ok(())
}
