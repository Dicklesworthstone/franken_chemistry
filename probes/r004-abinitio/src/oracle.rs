//! Fail-closed offline oracle fixture metadata validator (`FW-54.01`; `G-VV-CGO-01`; §18.1).
//!
//! Only open-source licence-clean offline reference tools are allowed:
//! - `pyscf` (Apache-2.0)
//! - `psi4` (BSD-3-Clause)
//!
//! Hard-banned tools (rejected with `FCHEM-RUNG-LICENCE` even as offline dev-only oracles):
//! - `orca` (proprietary academic EULA, banned per §18.1 / ADR-125)
//! - `xtb` / `dftb+` / `dftd3` (LGPL / GPL copyleft or restricted source)
//! - `gaussian` / `qchem` / `molpro` / `turbomole` (proprietary)

use crate::AngularConvention;

pub const ALLOWED_ORACLE_TOOLS: &[&str] = &["pyscf", "psi4"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OracleRefusal {
    pub code: &'static str,
    pub message: String,
    pub remediation: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OracleConventionVector {
    pub cart_or_sph: AngularConvention,
    pub grid_level: Option<String>,
    pub scf_conv_tol_eh: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OracleFixtureHeader {
    pub tool: String,
    pub tool_version: String,
    pub basis: String,
    pub method: String,
    pub geometry_bohr: Vec<(String, [f64; 3])>,
    pub convention_vector: Option<OracleConventionVector>,
    pub input_blake3: String,
    pub epistemic_role: String,
}

fn is_valid_b3_digest(s: &str) -> bool {
    let Some(hex) = s.strip_prefix("b3:") else {
        return false;
    };
    hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Validate an offline dev-only oracle fixture header under §18.1, `G-VV-CGO-01`, and
/// `check-corpus-licenses` check 7.
pub fn validate_oracle_header(header: &OracleFixtureHeader) -> Result<(), OracleRefusal> {
    let tool_lower = header.tool.trim().to_ascii_lowercase();
    if !ALLOWED_ORACLE_TOOLS.contains(&tool_lower.as_str()) {
        return Err(OracleRefusal {
            code: "FCHEM-RUNG-LICENCE",
            message: format!(
                "oracle tool '{}' is forbidden; only {:?} are permitted offline dev-only oracles (§18.1, ADR-125)",
                header.tool, ALLOWED_ORACLE_TOOLS
            ),
            remediation: "Regenerate offline reference fixture with PySCF (Apache-2.0) or Psi4 (BSD-3-Clause); never use ORCA, xtb, DFTB+, or proprietary packages.",
        });
    }
    if header.tool_version.trim().is_empty() {
        return Err(OracleRefusal {
            code: "FCHEM-RUNG-ORACLE-META",
            message: "oracle fixture missing non-empty 'tool_version'".to_owned(),
            remediation: "Record exact pinned PySCF or Psi4 version string (check-corpus-licenses check 7).",
        });
    }
    if header.basis.trim().is_empty() || header.method.trim().is_empty() {
        return Err(OracleRefusal {
            code: "FCHEM-RUNG-ORACLE-META",
            message: "oracle fixture missing non-empty 'basis' or 'method'".to_owned(),
            remediation: "Record explicit Gaussian basis name and electronic-structure method.",
        });
    }
    if header.geometry_bohr.is_empty()
        || header
            .geometry_bohr
            .iter()
            .any(|(sym, xyz)| sym.trim().is_empty() || xyz.iter().any(|v| !v.is_finite()))
    {
        return Err(OracleRefusal {
            code: "FCHEM-RUNG-ORACLE-META",
            message: "oracle fixture requires non-empty finite 'geometry_bohr' coordinates".to_owned(),
            remediation: "Supply atomic symbols with finite Cartesian coordinates in Bohr (a_0).",
        });
    }
    let Some(conv) = &header.convention_vector else {
        return Err(OracleRefusal {
            code: "FCHEM-RUNG-ORACLE-META",
            message: "oracle fixture missing mandatory 'convention_vector' (cart_or_sph, scf_conv_tol_eh)".to_owned(),
            remediation: "Provide explicit convention_vector locking spherical ('sph') vs Cartesian ('cart') d/f shells (check-corpus-licenses check 7).",
        });
    };
    if !conv.scf_conv_tol_eh.is_finite() || conv.scf_conv_tol_eh <= 0.0 || conv.scf_conv_tol_eh > 1e-4
    {
        return Err(OracleRefusal {
            code: "FCHEM-RUNG-ORACLE-META",
            message: format!(
                "invalid scf_conv_tol_eh {} (must be in (0, 1e-4] E_h)",
                conv.scf_conv_tol_eh
            ),
            remediation: "Tighten reference SCF convergence tolerance to <= 1e-4 E_h (recommended <= 1e-10 E_h).",
        });
    }
    if !is_valid_b3_digest(&header.input_blake3) {
        return Err(OracleRefusal {
            code: "FCHEM-RUNG-ORACLE-META",
            message: format!(
                "invalid input_blake3 '{}'; expected 'b3:' followed by 64 lowercase hex digits",
                header.input_blake3
            ),
            remediation: "Compute lowercase BLAKE3 hash of the exact canonical oracle generator input.",
        });
    }
    if header.epistemic_role != "offline_dev_oracle_only" {
        return Err(OracleRefusal {
            code: "FCHEM-RUNG-ORACLE-META",
            message: format!(
                "epistemic_role must be 'offline_dev_oracle_only', got '{}'",
                header.epistemic_role
            ),
            remediation: "Mark fixture offline_dev_oracle_only; never admit oracle numbers into data/chemdb/.",
        });
    }
    Ok(())
}
