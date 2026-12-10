//! Register parsing and enum generation for `GateId` and `PlantedDefectId` (BD-058.01 step 3).
//!
//! This file is compiled twice: by `build.rs` (through `#[path]`), which turns `registers/gates.txt` and
//! `registers/planted_defects.txt` into the closed enums, and by the library, so the same parser is unit-tested. It is
//! std-only for that reason. A malformed id, a duplicate id or an unknown kind fails generation, so the build fails.

use std::collections::BTreeSet;
use std::fmt::Write as _;

/// All four gate kinds a register line may declare (§48.2; INV-VV-80; BD-505.01).
/// `StochasticOperatingCharacteristic` must carry its committed `registries/oc/<slug>.toml` record path.
pub const DECLARABLE_KINDS: [&str; 4] = [
    "DeterministicInvariant",
    "NumericalConvergence",
    "EmpiricalValidation",
    "StochasticOperatingCharacteristic",
];

/// One gate register line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateLine {
    /// The gate id, e.g. `G-VV-CG1-02`.
    pub id: String,
    /// The declared kind, one of [`DECLARABLE_KINDS`].
    pub kind: Option<String>,
    /// The `registries/oc/*.toml` path for `StochasticOperatingCharacteristic` gates.
    pub oc_record: Option<String>,
}

/// A register refusal: the 1-based line and what is wrong with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisterError {
    /// 1-based line number in the register file (0 for a whole-file problem).
    pub line: usize,
    /// What is wrong.
    pub detail: String,
}

impl std::fmt::Display for RegisterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "register line {}: {}", self.line, self.detail)
    }
}

fn err(line: usize, detail: impl Into<String>) -> RegisterError {
    RegisterError {
        line,
        detail: detail.into(),
    }
}

/// `G-<AREA>(-<SEG>)*-<digits>`: upper-case alphanumeric segments, the last all digits.
#[must_use]
pub fn is_gate_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('-').collect();
    parts.len() >= 3
        && parts[0] == "G"
        && parts[1..parts.len() - 1].iter().all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        })
        && parts[parts.len() - 1].bytes().all(|b| b.is_ascii_digit())
        && !parts[parts.len() - 1].is_empty()
}

/// `PD-<digits>`.
#[must_use]
pub fn is_pd_id(id: &str) -> bool {
    id.strip_prefix("PD-")
        .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

fn content_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().enumerate().filter_map(|(i, raw)| {
        let t = raw.trim();
        (!t.is_empty() && !t.starts_with('#')).then_some((i + 1, t))
    })
}

/// Parse the gate register. Refuses a malformed id, a duplicate id, a gate without a `GateKind` (INV-VV-80),
/// an unknown kind, a `StochasticOperatingCharacteristic` gate without a `registries/oc/*.toml` record path,
/// unexpected extra tokens, and an empty register.
pub fn parse_gate_register(text: &str) -> Result<Vec<GateLine>, RegisterError> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for (n, line) in content_lines(text) {
        let mut tokens = line.split_whitespace();
        let id = tokens.next().unwrap_or_default();
        if !is_gate_id(id) {
            return Err(err(
                n,
                format!("`{id}` is not a gate id (G-<AREA>-…-<digits>)"),
            ));
        }
        if !seen.insert(id.to_owned()) {
            return Err(err(n, format!("duplicate gate id `{id}`")));
        }
        let Some(k) = tokens.next() else {
            return Err(err(
                n,
                format!("`{id}` declares no GateKind (INV-VV-80; every register gate must declare one)"),
            ));
        };
        if !DECLARABLE_KINDS.contains(&k) {
            return Err(err(n, format!("`{id}`: unknown gate kind `{k}`")));
        }
        let oc_record = if k == "StochasticOperatingCharacteristic" {
            let Some(path) = tokens.next() else {
                return Err(err(
                    n,
                    format!("`{id}`: a stochastic kind needs its OC record path under `registries/oc/*.toml` (BD-505, CGR-80)"),
                ));
            };
            if !path.starts_with("registries/oc/")
                || !path.ends_with(".toml")
                || path.contains("..")
            {
                return Err(err(
                    n,
                    format!("`{id}`: OC record `{path}` must sit under `registries/oc/*.toml`"),
                ));
            }
            Some(path.to_owned())
        } else {
            None
        };
        if let Some(extra) = tokens.next() {
            return Err(err(n, format!("unexpected token `{extra}` after `{id}`")));
        }
        out.push(GateLine {
            id: id.to_owned(),
            kind: Some(k.to_owned()),
            oc_record,
        });
    }
    if out.is_empty() {
        return Err(err(0, "the gate register is empty"));
    }
    Ok(out)
}

/// Parse the planted-defect register: one `PD-<digits>` per line, no duplicates, not empty.
pub fn parse_pd_register(text: &str) -> Result<Vec<String>, RegisterError> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for (n, line) in content_lines(text) {
        if !is_pd_id(line) {
            return Err(err(
                n,
                format!("`{line}` is not a planted-defect id (PD-<digits>)"),
            ));
        }
        if !seen.insert(line.to_owned()) {
            return Err(err(n, format!("duplicate planted-defect id `{line}`")));
        }
        out.push(line.to_owned());
    }
    if out.is_empty() {
        return Err(err(0, "the planted-defect register is empty"));
    }
    Ok(out)
}

/// `G-VV-CG1-02` → `G_VV_CG1_02`.
#[must_use]
pub fn variant_name(id: &str) -> String {
    id.replace('-', "_")
}

/// Rust source for the closed `GateId` enum.
#[must_use]
pub fn render_gate_enum(lines: &[GateLine]) -> String {
    let mut s = String::from(
        "/// A gate of the §48/§50 register (generated by build.rs from `registers/gates.txt`; closed).\n\
         #[allow(non_camel_case_types, clippy::upper_case_acronyms, missing_docs)]\n\
         #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]\n\
         pub enum GateId {\n",
    );
    for l in lines {
        let _ = writeln!(s, "    {},", variant_name(&l.id));
    }
    s.push_str("}\n\nimpl GateId {\n    /// Every register gate, in register order.\n    pub const ALL: &'static [GateId] = &[\n");
    for l in lines {
        let _ = writeln!(s, "        GateId::{},", variant_name(&l.id));
    }
    s.push_str("    ];\n\n    /// The register spelling.\n    #[must_use]\n    pub const fn as_str(self) -> &'static str {\n        match self {\n");
    for l in lines {
        let _ = writeln!(
            s,
            "            GateId::{} => {:?},",
            variant_name(&l.id),
            l.id
        );
    }
    s.push_str("        }\n    }\n\n    /// The kind declared in the register (INV-VV-80).\n    #[must_use]\n    pub const fn declared_kind_tag(self) -> Option<&'static str> {\n        match self {\n");
    for l in lines.iter().filter(|l| l.kind.is_some()) {
        let _ = writeln!(
            s,
            "            GateId::{} => Some({:?}),",
            variant_name(&l.id),
            l.kind.as_deref().unwrap_or_default()
        );
    }
    if lines.iter().any(|l| l.kind.is_none()) {
        s.push_str("            _ => None,\n");
    }
    s.push_str("        }\n    }\n\n    /// The committed OC record path declared for a stochastic register gate (CGR-80; BD-505).\n    #[must_use]\n    pub const fn declared_oc_record(self) -> Option<&'static str> {\n        match self {\n");
    for l in lines.iter().filter(|l| l.oc_record.is_some()) {
        let _ = writeln!(
            s,
            "            GateId::{} => Some({:?}),",
            variant_name(&l.id),
            l.oc_record.as_deref().unwrap_or_default()
        );
    }
    s.push_str("            _ => None,\n        }\n    }\n}\n");
    s
}

/// Rust source for the closed `PlantedDefectId` enum.
#[must_use]
pub fn render_pd_enum(ids: &[String]) -> String {
    let mut s = String::from(
        "/// A planted defect indexed in Appendix K (generated by build.rs from `registers/planted_defects.txt`; closed).\n\
         #[allow(non_camel_case_types, clippy::upper_case_acronyms, missing_docs)]\n\
         #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]\n\
         pub enum PlantedDefectId {\n",
    );
    for id in ids {
        let _ = writeln!(s, "    {},", variant_name(id));
    }
    s.push_str("}\n\nimpl PlantedDefectId {\n    /// Every Appendix K planted defect, in register order.\n    pub const ALL: &'static [PlantedDefectId] = &[\n");
    for id in ids {
        let _ = writeln!(s, "        PlantedDefectId::{},", variant_name(id));
    }
    s.push_str("    ];\n\n    /// The Appendix K spelling.\n    #[must_use]\n    pub const fn as_str(self) -> &'static str {\n        match self {\n");
    for id in ids {
        let _ = writeln!(
            s,
            "            PlantedDefectId::{} => {:?},",
            variant_name(id),
            id
        );
    }
    s.push_str("        }\n    }\n}\n");
    s
}
