//! `xtask check-scope`: map each crate's top-level module families to its `loc_budget.toml`
//! and `CONTRACT.md` charter (BD-021.05; plan §44.4; G-SUB-07; KILL-SUB-04; ADR-118).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::path::Path;

use crate::check_schedule::WorkspaceMetadata;
use crate::json::format_json_string as jstr;
use crate::loc::LocBudget;
use crate::loc::count::count_non_test_rust_loc;
use crate::{opt_jstr, read_text};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ScopeRuleKind {
    MissingCharter,
    CharterDisagreement,
    SmuggledModuleFamily,
}

impl ScopeRuleKind {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::MissingCharter => "G-SUB-07/missing-charter",
            Self::CharterDisagreement => "G-SUB-07/charter-disagreement",
            Self::SmuggledModuleFamily => "G-SUB-07/smuggled-module-family",
        }
    }
}

impl fmt::Display for ScopeRuleKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeFinding {
    pub rule: ScopeRuleKind,
    pub crate_name: String,
    pub module_path: Option<String>,
    pub charter: String,
    pub detail: String,
}

impl fmt::Display for ScopeFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] crate `{}`", self.rule, self.crate_name)?;
        if let Some(mp) = &self.module_path {
            write!(f, " module `{mp}`")?;
        }
        write!(f, ": {}", self.detail)?;
        if !self.charter.is_empty() {
            write!(f, " (charter: {})", self.charter)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeCrateInput {
    pub name: String,
    pub discovered_families: BTreeMap<String, String>,
    pub contract_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeVerdict {
    pub checked_crates: usize,
    pub findings: Vec<ScopeFinding>,
}

impl ScopeVerdict {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    #[must_use]
    pub fn has_rule(&self, rule: ScopeRuleKind) -> bool {
        self.findings.iter().any(|f| f.rule == rule)
    }

    #[must_use]
    pub fn to_json_line(&self) -> String {
        let mut out = format!(
            "{{\"ok\":{},\"checked_crates\":{},\"findings\":[",
            self.is_ok(),
            self.checked_crates
        );
        for (i, f) in self.findings.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let (r, c, mp) = (
                jstr(f.rule.code()),
                jstr(&f.crate_name),
                opt_jstr(f.module_path.as_deref()),
            );
            let (ch, d) = (jstr(&f.charter), jstr(&f.detail));
            let _ = write!(
                out,
                "{{\"rule\":{r},\"crate\":{c},\"module_path\":{mp},\"charter\":{ch},\"detail\":{d}}}"
            );
        }
        out.push_str("]}");
        out
    }
}

impl fmt::Display for ScopeVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tag = if self.is_ok() { "PASS" } else { "FAIL" };
        writeln!(
            f,
            "{tag} check-scope (G-SUB-07): checked_crates={}, findings={}",
            self.checked_crates,
            self.findings.len()
        )?;
        for fnd in &self.findings {
            writeln!(f, "  - {fnd}")?;
        }
        Ok(())
    }
}

#[must_use]
pub fn evaluate_scope(budget: &LocBudget, inputs: &[ScopeCrateInput]) -> ScopeVerdict {
    let mut findings = Vec::new();
    let mut sorted: Vec<&ScopeCrateInput> = inputs.iter().collect();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    let mut push = |r, k: &str, mp: Option<&str>, ch: &str, d| {
        findings.push(ScopeFinding {
            rule: r,
            crate_name: k.into(),
            module_path: mp.map(Into::into),
            charter: ch.into(),
            detail: d,
        });
    };

    for ci in &sorted {
        let Some(row) = budget.find_crate(&ci.name) else {
            push(
                ScopeRuleKind::MissingCharter,
                &ci.name,
                None,
                "",
                "no row/charter in loc_budget.toml".into(),
            );
            continue;
        };
        if row.charter.trim().is_empty() {
            push(
                ScopeRuleKind::MissingCharter,
                &ci.name,
                None,
                "",
                "empty `charter` in loc_budget.toml".into(),
            );
            continue;
        }
        let rfams: BTreeSet<String> = row.families.iter().cloned().collect();
        if let Some(c) = &ci.contract_text
            && let Some(cf) = parse_contract_module_families(c)
            && cf != rfams
        {
            let (oc, ob): (Vec<_>, Vec<_>) = (
                cf.difference(&rfams).collect(),
                rfams.difference(&cf).collect(),
            );
            let msg = format!(
                "CONTRACT.md disagrees with loc_budget.toml (contract={oc:?}; budget={ob:?})"
            );
            push(
                ScopeRuleKind::CharterDisagreement,
                &ci.name,
                Some("CONTRACT.md"),
                &row.charter,
                msg,
            );
        }
        for (fam, mp) in &ci.discovered_families {
            if !rfams.contains(fam) {
                let msg = format!(
                    "module family `{fam}` at `{mp}` outside charter {:?}",
                    row.families
                );
                push(
                    ScopeRuleKind::SmuggledModuleFamily,
                    &ci.name,
                    Some(mp),
                    &row.charter,
                    msg,
                );
            }
        }
    }
    ScopeVerdict {
        checked_crates: sorted.len(),
        findings,
    }
}

pub fn load_workspace_scope_inputs(
    metadata: &WorkspaceMetadata,
) -> Result<Vec<ScopeCrateInput>, String> {
    let mids: BTreeSet<&str> = metadata
        .workspace_members
        .iter()
        .map(String::as_str)
        .collect();
    let mut out = Vec::new();
    for pkg in metadata
        .packages
        .iter()
        .filter(|p| mids.contains(p.id.as_str()))
    {
        let dir = Path::new(&pkg.manifest_path)
            .parent()
            .ok_or_else(|| format!("manifest `{}` has no parent dir", pkg.manifest_path))?;
        let cp = dir.join("CONTRACT.md");
        out.push(ScopeCrateInput {
            name: pkg.name.clone(),
            discovered_families: discover_crate_module_families(dir)?,
            contract_text: cp.is_file().then(|| read_text(&cp)).transpose()?,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

pub fn discover_crate_module_families(
    crate_dir: &Path,
) -> Result<BTreeMap<String, String>, String> {
    let (mut families, src_dir) = (BTreeMap::new(), crate_dir.join("src"));
    if !src_dir.is_dir() {
        return Ok(families);
    }
    let mut cfg_test_mods = BTreeSet::new();
    for rf in ["lib.rs", "main.rs"] {
        let p = src_dir.join(rf);
        if !p.is_file() {
            continue;
        }
        let counted = count_non_test_rust_loc(&read_text(&p)?);
        cfg_test_mods.extend(counted.cfg_test_external_mods);
        for m in counted.top_level_non_test_mods {
            let rel = if src_dir.join(format!("{m}.rs")).is_file() {
                format!("src/{m}.rs")
            } else if src_dir.join(&m).join("mod.rs").is_file() {
                format!("src/{m}/mod.rs")
            } else {
                format!("src/{rf}::mod {m}")
            };
            families.entry(m).or_insert(rel);
        }
    }
    for ent in
        std::fs::read_dir(&src_dir).map_err(|e| format!("read `{}`: {e}", src_dir.display()))?
    {
        let p = ent
            .map_err(|e| format!("iter `{}`: {e}", src_dir.display()))?
            .path();
        let Some(f) = p.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if p.is_file() && !matches!(f, "lib.rs" | "main.rs") {
            if let Some(st) = f.strip_suffix(".rs")
                && !cfg_test_mods.contains(st)
            {
                families
                    .entry(st.into())
                    .or_insert_with(|| format!("src/{f}"));
            }
        } else if p.is_dir()
            && f != "bin"
            && !cfg_test_mods.contains(f)
            && p.join("mod.rs").is_file()
        {
            families
                .entry(f.into())
                .or_insert_with(|| format!("src/{f}/mod.rs"));
        }
    }
    Ok(families)
}

#[must_use]
pub fn extract_top_level_non_test_mods(src: &str) -> Vec<String> {
    count_non_test_rust_loc(src).top_level_non_test_mods
}

#[must_use]
pub fn parse_contract_module_families(contract_text: &str) -> Option<BTreeSet<String>> {
    let (mut in_p, mut fence, lines, mut idx) =
        (false, false, contract_text.lines().collect::<Vec<_>>(), 0);
    while idx < lines.len() {
        let (raw, t) = (lines[idx], lines[idx].trim());
        idx += 1;
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let h = raw.strip_suffix('\r').unwrap_or(raw);
        if h == "## Purpose and layer" {
            in_p = true;
            continue;
        }
        if h.starts_with("## ") {
            if in_p {
                break;
            }
            continue;
        }
        if !in_p {
            continue;
        }
        let lower = t.to_ascii_lowercase();
        let Some(rest) = lower.strip_prefix("module families:") else {
            continue;
        };
        let mut comb = t[t.len() - rest.len()..].trim().to_string();
        if comb.starts_with('[') && !comb.contains(']') {
            while idx < lines.len() {
                let nxt = lines[idx].trim();
                idx += 1;
                if nxt.starts_with("## ") || nxt.is_empty() {
                    break;
                }
                comb.push(' ');
                comb.push_str(nxt);
                if nxt.contains(']') {
                    break;
                }
            }
        }
        let rv = comb.trim().trim_end_matches('.');
        let inner = rv
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or(rv)
            .trim();
        let set = if inner.is_empty() || inner.eq_ignore_ascii_case("none") {
            BTreeSet::new()
        } else {
            inner
                .split(',')
                .map(|x| x.trim().trim_matches(['`', '"', '\'']).trim())
                .filter(|x| !x.is_empty() && !x.eq_ignore_ascii_case("none"))
                .map(ToString::to_string)
                .collect()
        };
        return Some(set);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_budget() -> LocBudget {
        let raw = r#"
[meta]
schema_version = "fchem.loc_budget.v1"
source_section = "§44.2, §44.4"
warn_percent = 80
amend_percent = 100
ceiling_factor_num = 115
ceiling_factor_den = 100
open_sub_40_admitted = false
open_own_09_policy = "separate_crates_default"
open_own_09_authority = "ADR-016"
calibration_status = "TARGET"

[fixtures]
status = "TARGET"
measured_m0_bytes = 1000
target_high_bytes = 10000
ceiling_bytes = 11500
paths = []

[[crate]]
name = "fchem-elements"
row = "M0"
workspace = "main"
target_low = 1000
target_high = 3000
ceiling = 3450
exempt_14d_freeze = false
reserved = false
slice_by_row = { M0 = { low = 1000, high = 3000 } }
charter = "Periodic table, atomic-weight intervals, exact arithmetic and canonical codec"
families = ["codec", "exact", "molar_mass", "refusal", "table"]

[[crate]]
name = "fchem-core"
row = "M0"
workspace = "main"
target_low = 500
target_high = 1000
ceiling = 1150
exempt_14d_freeze = false
reserved = false
slice_by_row = { M0 = { low = 500, high = 1000 } }
charter = "ADR-118 extracted foundation canonical-encoding and Id<K> primitives"
families = ["codec", "id"]
extracted_from = "fchem-elements"
extraction_adr = "ADR-118"

[[crate]]
name = "fchem-nocharter"
row = "M0"
workspace = "main"
target_low = 500
target_high = 1000
ceiling = 1150
exempt_14d_freeze = false
reserved = false
slice_by_row = { M0 = { low = 500, high = 1000 } }
charter = ""
families = ["alpha"]
"#;
        LocBudget::parse(raw).unwrap()
    }

    #[test]
    fn in_charter_passes_and_smuggled_family_fails() {
        let budget = sample_budget();
        let mut ok_mods = BTreeMap::new();
        ok_mods.insert("codec".to_string(), "src/codec/mod.rs".to_string());
        ok_mods.insert("table".to_string(), "src/table.rs".to_string());

        let honest = ScopeCrateInput {
            name: "fchem-elements".to_string(),
            discovered_families: ok_mods.clone(),
            contract_text: Some(
                "## Purpose and layer\nL0.\nModule families: [codec, exact, molar_mass, refusal, table].\n"
                    .to_string(),
            ),
        };
        assert!(evaluate_scope(&budget, &[honest]).is_ok());

        let mut bad_mods = ok_mods;
        bad_mods.insert("quantum_dft".to_string(), "src/quantum_dft.rs".to_string());
        let smuggled = ScopeCrateInput {
            name: "fchem-elements".to_string(),
            discovered_families: bad_mods,
            contract_text: None,
        };
        let v = evaluate_scope(&budget, &[smuggled]);
        assert!(!v.is_ok() && v.has_rule(ScopeRuleKind::SmuggledModuleFamily));
        let rendered = v.to_string();
        assert!(rendered.contains("src/quantum_dft.rs") && rendered.contains("Periodic table"));
    }

    #[test]
    fn disagreeing_contract_and_missing_charter_both_fail_and_adr_118_extraction_passes() {
        let budget = sample_budget();
        let disagree = ScopeCrateInput {
            name: "fchem-elements".to_string(),
            discovered_families: BTreeMap::from([(
                "table".to_string(),
                "src/table.rs".to_string(),
            )]),
            contract_text: Some(
                "## Purpose and layer\nL0.\nModule families: [table, mystery_domain].\n"
                    .to_string(),
            ),
        };
        assert!(evaluate_scope(&budget, &[disagree]).has_rule(ScopeRuleKind::CharterDisagreement));

        let empty_charter = ScopeCrateInput {
            name: "fchem-nocharter".to_string(),
            discovered_families: BTreeMap::new(),
            contract_text: None,
        };
        assert!(evaluate_scope(&budget, &[empty_charter]).has_rule(ScopeRuleKind::MissingCharter));

        let unknown_crate = ScopeCrateInput {
            name: "fchem-unlisted".to_string(),
            discovered_families: BTreeMap::new(),
            contract_text: None,
        };
        assert!(evaluate_scope(&budget, &[unknown_crate]).has_rule(ScopeRuleKind::MissingCharter));

        let core_extracted = ScopeCrateInput {
            name: "fchem-core".to_string(),
            discovered_families: BTreeMap::from([
                ("codec".to_string(), "src/codec.rs".to_string()),
                ("id".to_string(), "src/id.rs".to_string()),
            ]),
            contract_text: Some(
                "## Purpose and layer\nL0.\nModule families: [codec, id].\n".to_string(),
            ),
        };
        assert!(evaluate_scope(&budget, &[core_extracted]).is_ok());
    }

    #[test]
    fn extracts_non_test_top_level_mods_only() {
        let src = r#"
pub mod codec;
mod exact;
pub(crate) mod table;

#[cfg(test)]
mod tests {
    mod nested_ignored {}
}

#[cfg(test)]
mod test_helpers;
"#;
        assert_eq!(
            extract_top_level_non_test_mods(src),
            vec!["codec", "exact", "table"]
        );
    }
}
