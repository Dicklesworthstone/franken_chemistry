//! Installed qualification authority, out-of-tree policy, upgrade validation, and strong-promotion
//! gating (BD-603.01; plan §47.6 rule 6, R6X review E09).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::journey::b3;
use crate::registry_toml::{TomlValue, format_toml_string, parse_toml};

use super::DsrError;

/// Default mandatory independent controls enforced by the qualification authority (§47.6 rule 6).
pub const MANDATORY_CONTROLS: [&str; 4] = [
    "no-github-actions",
    "clean-worktree",
    "hermetic-out-dir",
    "locked-cargo",
];

/// Default receipt-only path prefixes excluded from `execution_input_digest` (BD-603.05).
pub const DEFAULT_RECEIPT_ONLY_PREFIXES: [&str; 2] = ["docs/delivery/dsr/", "ledger/dsr/"];

/// Custody / separation mode recorded in the qualification authority (§47.6 rule 6, §47.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeparationMode {
    /// Operator retains authority on a shared host (default until BD-608 OS arm passes).
    Cooperative,
    /// Distinct OS principal runs verifier/writer with non-candidate privileges (BD-608).
    StrongPrincipal,
}

impl SeparationMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cooperative => "cooperative",
            Self::StrongPrincipal => "strong-principal",
        }
    }

    pub fn parse(s: &str) -> Result<Self, DsrError> {
        match s {
            "cooperative" => Ok(Self::Cooperative),
            "strong-principal" => Ok(Self::StrongPrincipal),
            other => Err(DsrError::new(
                "dsr/invalid-separation-mode",
                format!("unknown separation_mode `{other}` (expected cooperative|strong-principal)"),
            )),
        }
    }
}

/// Optional OS-level principal attestation required before enabling strong promotion (BD-608).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrongPrincipalAttestation {
    pub verifier_principal: String,
    pub candidate_principal: String,
    pub principal_test_digest: String,
}

impl StrongPrincipalAttestation {
    pub fn verify(&self) -> Result<(), DsrError> {
        if self.verifier_principal.trim().is_empty()
            || self.candidate_principal.trim().is_empty()
            || self.verifier_principal == self.candidate_principal
        {
            return Err(DsrError::new(
                "dsr/strong-principal-unverified",
                "strong promotion requires distinct non-empty verifier and candidate OS principals (§47.6 rule 6, BD-608)",
            ));
        }
        let valid_b3 = self
            .principal_test_digest
            .strip_prefix("b3:")
            .is_some_and(|h| {
                h.len() == 64 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            });
        if !valid_b3 {
            return Err(DsrError::new(
                "dsr/strong-principal-unverified",
                "strong promotion requires a valid b3:<hex64> BD-608 OS principal test digest",
            ));
        }
        Ok(())
    }
}

/// Installed out-of-tree qualification policy governing `dsr-qualify` and `integrate`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualificationPolicy {
    pub schema: String,
    pub authority_id: String,
    pub policy_version: u64,
    pub previous_policy_digest: Option<String>,
    pub approved_by_previous_root: bool,
    pub separation_mode: SeparationMode,
    pub strong_promotion_enabled: bool,
    pub required_controls: Vec<String>,
    pub receipt_only_prefixes: Vec<String>,
    pub toolchain: String,
    pub features: Vec<String>,
    pub commands: Vec<String>,
    /// BLAKE3 of the installed `xtask` binary that judges under this policy (`b3:<hex64>`). [`Self::load_installed`]
    /// refuses a policy without it.
    pub verifier_digest: Option<String>,
}

impl QualificationPolicy {
    /// Fail-closed default cooperative authority policy (strong promotion disabled by default).
    #[must_use]
    pub fn default_cooperative(authority_id: impl Into<String>) -> Self {
        Self {
            schema: "fchem.dsr.policy.v1".to_owned(),
            authority_id: authority_id.into(),
            policy_version: 1,
            previous_policy_digest: None,
            approved_by_previous_root: false,
            separation_mode: SeparationMode::Cooperative,
            strong_promotion_enabled: false,
            required_controls: MANDATORY_CONTROLS.iter().map(|s| (*s).to_owned()).collect(),
            receipt_only_prefixes: DEFAULT_RECEIPT_ONLY_PREFIXES
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
            toolchain: "nightly-2026-08-31".to_owned(),
            features: vec!["fchem-vv/gauntlet".to_owned()],
            commands: vec!["cargo xtask ci --lane merge".to_owned()],
            verifier_digest: None,
        }
    }

    /// Validate structural and fail-closed security invariants of the policy.
    pub fn validate(&self, strong_att: Option<&StrongPrincipalAttestation>) -> Result<(), DsrError> {
        if self.schema != "fchem.dsr.policy.v1" {
            return Err(DsrError::new(
                "dsr/invalid-policy-schema",
                format!("unexpected policy schema `{}`", self.schema),
            ));
        }
        if self.authority_id.trim().is_empty() {
            return Err(DsrError::new(
                "dsr/invalid-authority",
                "policy authority_id must be non-empty",
            ));
        }
        if self.policy_version == 0 {
            return Err(DsrError::new(
                "dsr/invalid-policy-version",
                "policy_version must be >= 1",
            ));
        }
        if self.strong_promotion_enabled || self.separation_mode == SeparationMode::StrongPrincipal {
            let Some(att) = strong_att else {
                return Err(DsrError::new(
                    "dsr/strong-principal-unverified",
                    "strong promotion is disabled until BD-608 OS principal verification passes (§47.6 rule 6)",
                ));
            };
            att.verify()?;
        }
        let present: BTreeSet<&str> = self.required_controls.iter().map(String::as_str).collect();
        for mandatory in MANDATORY_CONTROLS {
            if !present.contains(mandatory) {
                return Err(DsrError::new(
                    "dsr/mandatory-control-missing",
                    format!(
                        "policy dropped mandatory control `{mandatory}` (§47.6 rule 6, G-SUB-103)"
                    ),
                ));
            }
        }
        // Fail-closed receipt-only prefix guard: never allow excluding tracked source/build/lock/doc roots.
        for prefix in &self.receipt_only_prefixes {
            let p = prefix.trim();
            let segments: Vec<&str> = p.trim_end_matches('/').split('/').collect();
            let forbidden_root = matches!(
                segments.first().copied(),
                Some(
                    "crates"
                        | "xtask"
                        | "src"
                        | "registries"
                        | "data"
                        | "formal"
                        | "web"
                        | ".github"
                        | ".git"
                        | ".deps"
                        | "planning"
                        | "probes"
                        | "tests"
                        | "annex"
                        | "adapters"
                        | "workers"
                )
            );
            let too_broad_root = segments.len() < 2
                && matches!(segments.first().copied(), Some("docs" | "ledger"));
            if prefix != p
                || p.is_empty()
                || !p.ends_with('/')
                || p.starts_with('/')
                || p.contains('\\')
                || p.contains("..")
                || segments
                    .iter()
                    .any(|s| s.is_empty() || *s == "." || *s == "..")
                || forbidden_root
                || too_broad_root
            {
                return Err(DsrError::new(
                    "dsr/unsafe-receipt-prefix",
                    format!("unsafe receipt_only_prefixes entry `{prefix}`"),
                ));
            }
        }
        if let Some(digest) = &self.verifier_digest
            && !digest.strip_prefix("b3:").is_some_and(|hex| {
                hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            })
        {
            return Err(DsrError::new(
                "dsr/invalid-verifier-digest",
                format!("policy verifier_digest `{digest}` is not b3:<hex64>"),
            ));
        }
        if self.toolchain.trim().is_empty() || self.commands.is_empty() {
            return Err(DsrError::new(
                "dsr/incomplete-policy",
                "policy must declare non-empty toolchain and at least one command",
            ));
        }
        Ok(())
    }

    /// Canonical TOML serialization (used for persistence and canonical digest).
    #[must_use]
    pub fn to_canonical_toml(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "schema = {}", format_toml_string(&self.schema));
        let _ = writeln!(out, "authority_id = {}", format_toml_string(&self.authority_id));
        let _ = writeln!(out, "policy_version = {}", self.policy_version);
        let _ = writeln!(
            out,
            "previous_policy_digest = {}",
            format_toml_string(self.previous_policy_digest.as_deref().unwrap_or(""))
        );
        let _ = writeln!(
            out,
            "approved_by_previous_root = {}",
            self.approved_by_previous_root
        );
        let _ = writeln!(
            out,
            "separation_mode = {}",
            format_toml_string(self.separation_mode.as_str())
        );
        let _ = writeln!(
            out,
            "strong_promotion_enabled = {}",
            self.strong_promotion_enabled
        );
        let fmt_arr = |xs: &[String]| -> String {
            let parts: Vec<String> = xs.iter().map(|s| format_toml_string(s)).collect();
            format!("[{}]", parts.join(", "))
        };
        let _ = writeln!(out, "required_controls = {}", fmt_arr(&self.required_controls));
        let _ = writeln!(
            out,
            "receipt_only_prefixes = {}",
            fmt_arr(&self.receipt_only_prefixes)
        );
        let _ = writeln!(out, "toolchain = {}", format_toml_string(&self.toolchain));
        let _ = writeln!(out, "features = {}", fmt_arr(&self.features));
        let _ = writeln!(out, "commands = {}", fmt_arr(&self.commands));
        if let Some(digest) = &self.verifier_digest {
            let _ = writeln!(out, "verifier_digest = {}", format_toml_string(digest));
        }
        out
    }

    /// Canonical BLAKE3 digest (`b3:<hex64>`) of the policy.
    #[must_use]
    pub fn canonical_digest(&self) -> String {
        b3::digest(self.to_canonical_toml().as_bytes())
    }

    /// The policy that `--policy PATH` installs, or the last of several, oldest first (§47.6 rule 6).
    ///
    /// The first is the initial trust root. Each later one needs the approval of the one before it, and the last must
    /// name the running binary as its verifier.
    pub fn load_installed(paths: &[PathBuf], candidate_root: &Path) -> Result<Self, DsrError> {
        let mut installed: Option<Self> = None;
        for path in paths {
            let next = Self::load_outside_tree(path, Some(candidate_root))?;
            match &installed {
                Some(old) => verify_policy_upgrade(old, &next, None)?,
                None if next.policy_version != 1 || next.previous_policy_digest.is_some() => {
                    return Err(DsrError::new(
                        "dsr/upgrade-missing-previous-root",
                        format!(
                            "policy `{}` is version {} and succeeds {:?}; name its predecessors first, from version 1 on",
                            path.display(),
                            next.policy_version,
                            next.previous_policy_digest
                        ),
                    ));
                }
                None => next.validate(None)?,
            }
            installed = Some(next);
        }
        let policy = installed
            .ok_or_else(|| DsrError::new("dsr/policy-io", "no installed policy was named"))?;
        let running = std::env::current_exe()
            .and_then(std::fs::read)
            .map_err(|e| {
                DsrError::new("dsr/verifier-io", format!("read the running verifier: {e}"))
            })?;
        let running = b3::digest(&running);
        if policy.verifier_digest.as_deref() != Some(running.as_str()) {
            return Err(DsrError::new(
                "dsr/verifier-not-installed",
                format!(
                    "the installed policy names the verifier {:?}, and this binary is {running}",
                    policy.verifier_digest
                ),
            ));
        }
        Ok(policy)
    }

    /// Parse a policy TOML document from disk (refusing if located inside `candidate_root`).
    pub fn load_outside_tree(
        policy_path: &Path,
        candidate_root: Option<&Path>,
    ) -> Result<Self, DsrError> {
        if let Some(cand) = candidate_root {
            let canon_p = std::fs::canonicalize(policy_path).map_err(|e| {
                DsrError::new(
                    "dsr/policy-io",
                    format!("canonicalize policy `{}`: {e}", policy_path.display()),
                )
            })?;
            let canon_c = std::fs::canonicalize(cand).map_err(|e| {
                DsrError::new(
                    "dsr/policy-io",
                    format!("canonicalize candidate root `{}`: {e}", cand.display()),
                )
            })?;
            if canon_p.starts_with(&canon_c) {
                return Err(DsrError::new(
                    "dsr/policy-inside-candidate-tree",
                    format!(
                        "policy `{}` sits inside candidate tree `{}` (§47.6 rule 6 forbids in-tree policy)",
                        canon_p.display(),
                        canon_c.display()
                    ),
                ));
            }
        }
        let raw = std::fs::read_to_string(policy_path).map_err(|e| {
            DsrError::new(
                "dsr/policy-io",
                format!("read policy `{}`: {e}", policy_path.display()),
            )
        })?;
        Self::parse_toml(&raw)
    }

    /// Parse a policy from TOML text.
    pub fn parse_toml(raw: &str) -> Result<Self, DsrError> {
        let doc = parse_toml(raw)
            .map_err(|e| DsrError::new("dsr/policy-parse", format!("parse policy TOML: {e}")))?;
        let req_str = |k: &str| -> Result<String, DsrError> {
            doc.get(k)
                .and_then(TomlValue::as_str)
                .map(str::to_owned)
                .ok_or_else(|| {
                    DsrError::new("dsr/policy-parse", format!("missing string field `{k}`"))
                })
        };
        let req_bool = |k: &str| -> Result<bool, DsrError> {
            doc.get(k).and_then(TomlValue::as_bool).ok_or_else(|| {
                DsrError::new("dsr/policy-parse", format!("missing bool field `{k}`"))
            })
        };
        let req_arr = |k: &str| -> Result<Vec<String>, DsrError> {
            let arr = doc.get(k).and_then(TomlValue::as_array).ok_or_else(|| {
                DsrError::new("dsr/policy-parse", format!("missing array field `{k}`"))
            })?;
            let mut out = Vec::with_capacity(arr.len());
            for item in arr {
                let s = item.as_str().ok_or_else(|| {
                    DsrError::new("dsr/policy-parse", format!("non-string element in `{k}`"))
                })?;
                out.push(s.to_owned());
            }
            Ok(out)
        };
        let ver_raw = doc
            .get("policy_version")
            .and_then(TomlValue::as_i64)
            .ok_or_else(|| DsrError::new("dsr/policy-parse", "missing integer `policy_version`"))?;
        let policy_version = u64::try_from(ver_raw).map_err(|_| {
            DsrError::new("dsr/policy-parse", format!("negative policy_version {ver_raw}"))
        })?;
        let prev = req_str("previous_policy_digest")?;
        let previous_policy_digest = (!prev.trim().is_empty()).then_some(prev);
        let verifier_digest = match doc.get("verifier_digest") {
            Some(_) => Some(req_str("verifier_digest")?),
            None => None,
        };

        Ok(Self {
            schema: req_str("schema")?,
            authority_id: req_str("authority_id")?,
            policy_version,
            previous_policy_digest,
            approved_by_previous_root: req_bool("approved_by_previous_root")?,
            separation_mode: SeparationMode::parse(&req_str("separation_mode")?)?,
            strong_promotion_enabled: req_bool("strong_promotion_enabled")?,
            required_controls: req_arr("required_controls")?,
            receipt_only_prefixes: req_arr("receipt_only_prefixes")?,
            toolchain: req_str("toolchain")?,
            features: req_arr("features")?,
            commands: req_arr("commands")?,
            verifier_digest,
        })
    }

    /// True iff `rel_path` is a normalized relative path falling under one of this policy's
    /// declared receipt-only prefixes. Traversal, leading separators, backslashes, or non-normal
    /// components always return `false` (fail-closed).
    #[must_use]
    pub fn is_receipt_only_path(&self, rel_path: &str) -> bool {
        if rel_path.is_empty()
            || rel_path.starts_with('/')
            || rel_path.contains('\\')
            || rel_path
                .split('/')
                .any(|seg| seg.is_empty() || seg == "." || seg == "..")
        {
            return false;
        }
        let mut saw_normal = false;
        for comp in Path::new(rel_path).components() {
            match comp {
                std::path::Component::Normal(_) => saw_normal = true,
                _ => return false,
            }
        }
        saw_normal
            && self
                .receipt_only_prefixes
                .iter()
                .any(|pref| rel_path.starts_with(pref.as_str()))
    }
}

/// Validate a verifier/policy root upgrade: must advance version by 1, cite the old root's
/// canonical digest, carry old-root approval, and keep all mandatory controls (§47.6 rule 6).
pub fn verify_policy_upgrade(
    old_root: &QualificationPolicy,
    new_root: &QualificationPolicy,
    strong_att: Option<&StrongPrincipalAttestation>,
) -> Result<(), DsrError> {
    old_root.validate(strong_att)?;
    new_root.validate(strong_att)?;
    let Some(expected_version) = old_root.policy_version.checked_add(1) else {
        return Err(DsrError::new(
            "dsr/upgrade-version-invalid",
            format!(
                "upgrade cannot increment policy_version from {} without overflow",
                old_root.policy_version
            ),
        ));
    };
    if new_root.policy_version != expected_version {
        return Err(DsrError::new(
            "dsr/upgrade-version-invalid",
            format!(
                "upgrade must increment policy_version from {} to {}, got {}",
                old_root.policy_version, expected_version, new_root.policy_version
            ),
        ));
    }
    let expected_prev = old_root.canonical_digest();
    if new_root.previous_policy_digest.as_deref() != Some(expected_prev.as_str()) {
        return Err(DsrError::new(
            "dsr/upgrade-missing-previous-root",
            format!(
                "upgrade previous_policy_digest {:?} does not match old root {expected_prev}",
                new_root.previous_policy_digest
            ),
        ));
    }
    if !new_root.approved_by_previous_root {
        return Err(DsrError::new(
            "dsr/upgrade-unapproved",
            "verifier/policy upgrade lacks approval under the previous trust root (§47.6 rule 6)",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bd_603_01_policy_authority_upgrade_and_strong_promotion_gate() {
        let root_v1 = QualificationPolicy::default_cooperative("installed-authority-v1");
        assert!(!root_v1.strong_promotion_enabled);
        root_v1.validate(None).expect("default cooperative valid");

        // Round-trip canonical TOML preserves digest.
        let parsed = QualificationPolicy::parse_toml(&root_v1.to_canonical_toml()).unwrap();
        assert_eq!(parsed, root_v1);
        assert_eq!(parsed.canonical_digest(), root_v1.canonical_digest());

        // Strong promotion without actual BD-608 principal attestation MUST refuse.
        let mut strong = root_v1.clone();
        strong.strong_promotion_enabled = true;
        strong.separation_mode = SeparationMode::StrongPrincipal;
        assert_eq!(
            strong.validate(None).unwrap_err().rule,
            "dsr/strong-principal-unverified"
        );

        // Removing a mandatory control MUST refuse.
        let mut dropped = root_v1.clone();
        dropped.required_controls.retain(|c| c != "no-github-actions");
        assert_eq!(
            dropped.validate(None).unwrap_err().rule,
            "dsr/mandatory-control-missing"
        );

        // Upgrade without old-root approval MUST refuse.
        let mut v2_unapproved = root_v1.clone();
        v2_unapproved.policy_version = 2;
        v2_unapproved.previous_policy_digest = Some(root_v1.canonical_digest());
        v2_unapproved.approved_by_previous_root = false;
        assert_eq!(
            verify_policy_upgrade(&root_v1, &v2_unapproved, None)
                .unwrap_err()
                .rule,
            "dsr/upgrade-unapproved"
        );

        // Approved upgrade linking old root's digest PASSES.
        let mut v2_ok = v2_unapproved;
        v2_ok.approved_by_previous_root = true;
        verify_policy_upgrade(&root_v1, &v2_ok, None).expect("approved upgrade passes");
    }
}
