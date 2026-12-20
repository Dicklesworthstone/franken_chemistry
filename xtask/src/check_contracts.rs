//! `xtask check-contracts`: verbatim `CONTRACT_SECTIONS` heading validation, INV-SUB-13
//! dependency-target enforcement, journey-step / non-empty no-claim checks, and CGR-07
//! non-shrink (file-level and per-section, reproducing FrankenSim `contract_layout.rs`)
//! (BD-022.01–BD-022.03; plan §44.5, §45.5, §48.10). The per-operation `## Determinism class` table is read by
//! [`properties`] (BD-604.03).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::path::Path;
use std::process::Command;

use crate::check_schedule::WorkspaceMetadata;
use crate::json::format_json_string as jstr;
use crate::{opt_jstr, read_text};

pub mod formal_pins;
pub mod properties;

pub const FRANKENSIM_PIN_REV: &str = "dca8bbb841e4f1303660983800cd6b8f6343fa16";
pub const FRANKENSIM_CONTRACT_SPAN: &str = "xtask/src/main.rs:212-223";
pub const FRANKENSIM_MAIN_BLAKE3: &str =
    "968418f7058420d47cc60d67b47a969910448b440a11ea2de47e8bce59af089a";
pub const FRANKENSIM_SPAN_BLAKE3: &str =
    "44f9fe9fb2fba4fe706f12b5d238ab6a11b05fa01a8dc4de796d0343900cbe04";

/// Exact ten `## ` headings copied byte-for-byte from FrankenSim `xtask/src/main.rs:212-223`.
pub const CONTRACT_SECTIONS: &[&str] = &[
    "## Purpose and layer",
    "## Public types and semantics",
    "## Invariants",
    "## Error model",
    "## Determinism class",
    "## Cancellation behavior",
    "## Unsafe boundary",
    "## Feature flags",
    "## Conformance tests",
    "## No-claim boundaries",
];

pub const CONTRACT_TEMPLATE: &str = include_str!("../../docs/templates/CONTRACT.md");

const RULE_CODES: &[&str] = &[
    "INV-SUB-13/missing-contract-dependency-target",
    "INV-SUB-13/missing-heading",
    "INV-SUB-13/renamed-heading",
    "INV-SUB-13/missing-journey-step",
    "INV-SUB-13/empty-no-claim-boundaries",
    "CGR-07/contract-file-shrink",
    "CGR-07/contract-section-shrink",
    "CGR-07/contract-parts-mismatch",
    "ADR-107/crate-level-single-class",
    "ADR-107/missing-property-column",
    "ADR-107/unknown-property-value",
    "PD-483/interval-declared-exact-value",
    "ADR-107/bound-without-provenance",
    "G-VV-103/enclosure-without-sound-bound",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ContractRuleKind {
    MissingContractDependencyTarget,
    MissingHeading,
    RenamedHeading,
    MissingJourneyStep,
    EmptyNoClaimBoundaries,
    FileShrink,
    SectionShrink,
    PartsLinkMismatch,
    /// BD-604.03 (§45.5, ADR-107): no per-operation table, a crate-wide Operation, or a one-class prose line.
    DetCrateLevelClass,
    /// BD-604.03: a per-operation header lacking one of the five property columns.
    DetMissingPropertyColumn,
    /// BD-604.03: a property cell whose leading token is no §45.5 value.
    DetUnknownPropertyValue,
    /// BD-604.03 (§45.5 rule 3, PD-483): `ExactValue` with `VerifiedInterval` provenance.
    DetIntervalExactValue,
    /// BD-604.03: `CertifiedEnclosure` or `BoundedApproximation` with no stated provenance.
    DetBoundWithoutProvenance,
    /// BD-604.03 (§45.5 rule 5, G-VV-103): `CertifiedEnclosure` whose weakest step is not a sound provenance.
    DetEnclosureUnproven,
}

impl ContractRuleKind {
    #[must_use]
    pub const fn code(self) -> &'static str {
        RULE_CODES[self as usize]
    }
}

impl fmt::Display for ContractRuleKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractFinding {
    pub rule: ContractRuleKind,
    pub crate_name: String,
    pub file: String,
    pub section: Option<String>,
    pub detail: String,
}

impl fmt::Display for ContractFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] crate `{}` ({})",
            self.rule, self.crate_name, self.file
        )?;
        if let Some(sec) = &self.section {
            write!(f, " section `{sec}`")?;
        }
        write!(f, ": {}", self.detail)
    }
}

fn cf(
    rule: ContractRuleKind,
    k: &str,
    file: &str,
    sec: Option<&str>,
    d: String,
) -> ContractFinding {
    ContractFinding {
        rule,
        crate_name: k.into(),
        file: file.into(),
        section: sec.map(Into::into),
        detail: d,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedContract {
    pub preamble: String,
    pub headings: Vec<String>,
    pub sections: BTreeMap<String, String>,
}

#[must_use]
pub fn parse_contract(text: &str) -> ParsedContract {
    let (mut preamble, mut body) = (String::new(), String::new());
    let (mut headings, mut sections) = (Vec::new(), BTreeMap::<String, String>::new());
    let (mut cur, mut fence) = (None::<String>, false);

    for raw in text.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let ts = line.trim_start();
        if ts.starts_with("```") || ts.starts_with("~~~") {
            fence = !fence;
        }
        let h2 = !fence
            && line.starts_with("##")
            && matches!(line.as_bytes().get(2), Some(b' ' | b'\t'));
        if h2 {
            if let Some(prev) = cur.take() {
                sections.entry(prev).or_default().push_str(&body);
                body.clear();
            }
            headings.push(line.into());
            cur = Some(line.into());
        } else {
            let dst = if cur.is_some() {
                &mut body
            } else {
                &mut preamble
            };
            dst.push_str(line);
            dst.push('\n');
        }
    }
    if let Some(prev) = cur {
        sections.entry(prev).or_default().push_str(&body);
    }
    ParsedContract {
        preamble,
        headings,
        sections,
    }
}

/// Validate one `CONTRACT.md` text for all ten verbatim headings, journey step, and no-claim body.
#[must_use]
pub fn check_contract_text(k: &str, file: &str, text: &str) -> Vec<ContractFinding> {
    let parsed = parse_contract(text);
    let exact: BTreeSet<&str> = parsed.headings.iter().map(String::as_str).collect();
    let reqs: BTreeSet<&str> = CONTRACT_SECTIONS.iter().copied().collect();
    let extras: Vec<&str> = parsed
        .headings
        .iter()
        .map(String::as_str)
        .filter(|h| !reqs.contains(h))
        .collect();
    let mut out = Vec::new();

    for &req in CONTRACT_SECTIONS {
        if exact.contains(req) {
            continue;
        }
        let rn = norm_h(req);
        let (r, msg) = if let Some(&act) = extras.iter().find(|h| norm_h(h) == rn) {
            (
                ContractRuleKind::RenamedHeading,
                format!("`{act}` is case/ws variant of `{req}`"),
            )
        } else if !extras.is_empty() {
            (
                ContractRuleKind::RenamedHeading,
                format!("missing `{req}`; extra H2: {extras:?}"),
            )
        } else {
            (
                ContractRuleKind::MissingHeading,
                format!("missing required heading `{req}`"),
            )
        };
        out.push(cf(r, k, file, Some(req), msg));
    }
    if parsed
        .sections
        .get("## Purpose and layer")
        .is_some_and(|b| !has_journey_step_line(b))
    {
        let msg = "missing `Journey step served:` under `## Purpose and layer`".into();
        out.push(cf(
            ContractRuleKind::MissingJourneyStep,
            k,
            file,
            Some("## Purpose and layer"),
            msg,
        ));
    }
    if parsed
        .sections
        .get("## No-claim boundaries")
        .is_some_and(|b| !has_substantive_body(b))
    {
        let msg = "`## No-claim boundaries` must not be empty (write `none` if none)".into();
        out.push(cf(
            ContractRuleKind::EmptyNoClaimBoundaries,
            k,
            file,
            Some("## No-claim boundaries"),
            msg,
        ));
    }
    out.extend(properties::check_determinism_section(k, file, text));
    out
}

fn norm_h(h: &str) -> String {
    h.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

fn has_journey_step_line(body: &str) -> bool {
    let (mut fence, lines) = (false, body.lines().collect::<Vec<_>>());
    for (idx, raw) in lines.iter().enumerate() {
        let t = raw.trim();
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        if let Some(pos) = t.to_ascii_lowercase().find("journey step served:") {
            let after = t[pos + 20..].trim().trim_end_matches('.');
            let next_ok = lines.get(idx + 1).map(|l| l.trim()).is_some_and(|n| {
                !n.is_empty()
                    && !n.starts_with("## ")
                    && !n.starts_with("```")
                    && !n.starts_with("~~~")
            });
            if !after.is_empty() || next_ok {
                return true;
            }
        }
    }
    false
}

fn has_substantive_body(body: &str) -> bool {
    let mut in_c = false;
    for line in body.lines() {
        let mut s = line.trim();
        if in_c {
            let Some(end) = s.find("-->") else { continue };
            s = s[end + 3..].trim();
            in_c = false;
        }
        while let Some(st) = s.find("<!--") {
            if let Some(er) = s[st + 4..].find("-->") {
                if !s[..st].trim().is_empty() || !s[st + 7 + er..].trim().is_empty() {
                    return true;
                }
                s = "";
            } else {
                if !s[..st].trim().is_empty() {
                    return true;
                }
                in_c = true;
                s = "";
                break;
            }
        }
        if !s.is_empty() {
            return true;
        }
    }
    false
}

fn content_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim_end)
        .filter(|l| !l.trim_start().is_empty())
}

fn lost_lines<'a>(base: &'a str, kept: &BTreeSet<&str>) -> (usize, usize, Option<&'a str>) {
    let (mut n, mut bytes, mut first, mut seen) = (0, 0, None, BTreeSet::new());
    for l in content_lines(base) {
        if !kept.contains(l) && seen.insert(l) {
            n += 1;
            bytes += l.len();
            first.get_or_insert(l);
        }
    }
    (n, bytes, first)
}

fn kept_set<'a>(now: Option<&'a str>, others: &[&'a str]) -> BTreeSet<&'a str> {
    now.into_iter()
        .chain(others.iter().copied())
        .flat_map(content_lines)
        .collect()
}

/// CGR-07 whole-file shrink verdict (reproducing FrankenSim `contract_layout.rs:179`).
#[must_use]
pub fn check_file_shrink(
    k: &str,
    path: &str,
    base: &str,
    now: Option<&str>,
    others: &[&str],
    blabel: &str,
) -> Option<ContractFinding> {
    let (blen, nlen) = (base.len() as u64, now.map_or(0, |t| t.len() as u64));
    if blen == 0 || nlen.saturating_mul(5) >= blen.saturating_mul(4) {
        return None;
    }
    let kept = kept_set(now, others);
    let (n, b, first) = lost_lines(base, &kept);
    let shown: String = first?.chars().take(120).collect();
    let pct = (u128::from(nlen) * 100) / u128::from(blen);
    let msg = format!(
        "{path} is {nlen}B ({pct}%), <80% of {blen}B at {blabel}; {n} lost ({b}B); first: {shown:?}"
    );
    Some(cf(ContractRuleKind::FileShrink, k, path, None, msg))
}

/// CGR-07 per-section shrink check (BD-022.03 stricter default; complements `check_file_shrink`).
#[must_use]
pub fn check_section_shrinks(
    k: &str,
    path: &str,
    base: &str,
    now: Option<&str>,
    others: &[&str],
    blabel: &str,
) -> Vec<ContractFinding> {
    let (bp, np, kept) = (
        parse_contract(base),
        now.map(parse_contract),
        kept_set(now, others),
    );
    let mut out = Vec::new();
    for (h, bbody) in &bp.sections {
        let blen = bbody.len() as u64;
        let nlen = np
            .as_ref()
            .and_then(|p| p.sections.get(h))
            .map_or(0, |s| s.len() as u64);
        if blen == 0 || nlen.saturating_mul(5) >= blen.saturating_mul(4) {
            continue;
        }
        let (n, _, first) = lost_lines(bbody, &kept);
        if let Some(first) = first {
            let shown: String = first.chars().take(120).collect();
            let pct = (u128::from(nlen) * 100) / u128::from(blen);
            let msg = format!(
                "section `{h}` {nlen}B ({pct}%), <80% of {blen}B at {blabel}; {n} unmoved; first: {shown:?}"
            );
            out.push(cf(ContractRuleKind::SectionShrink, k, path, Some(h), msg));
        }
    }
    out
}

/// Verify `contracts/part-NN.md` link parity for a crate's `CONTRACT.md`.
#[must_use]
pub fn check_parts_links(
    k: &str,
    file: &str,
    index: &str,
    present: &BTreeSet<String>,
) -> Vec<ContractFinding> {
    let (mut linked, mut rest) = (BTreeSet::new(), index);
    while let Some(idx) = rest.find("contracts/part-") {
        let sl = &rest[idx + 10..];
        let end = sl
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '.')
            .unwrap_or(sl.len());
        if is_part_name(&sl[..end]) {
            linked.insert(sl[..end].to_string());
        }
        rest = &sl[end..];
    }
    let mut out = Vec::new();
    for n in linked.difference(present) {
        let msg = format!("CONTRACT.md links missing `contracts/{n}`");
        out.push(cf(ContractRuleKind::PartsLinkMismatch, k, file, None, msg));
    }
    for n in present.difference(&linked) {
        let msg = format!("`contracts/{n}` on disk is unlinked from CONTRACT.md");
        out.push(cf(ContractRuleKind::PartsLinkMismatch, k, file, None, msg));
    }
    out
}

fn is_part_name(name: &str) -> bool {
    name.strip_prefix("part-")
        .and_then(|r| r.strip_suffix(".md"))
        .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateContractSnapshot {
    pub crate_name: String,
    pub contract_rel_path: String,
    pub contract_text: Option<String>,
    pub parts: BTreeMap<String, String>,
    pub base_files: BTreeMap<String, String>,
    pub depended_on_by: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractsVerdict {
    pub checked_crates: usize,
    pub base_label: Option<String>,
    pub notes: Vec<String>,
    pub findings: Vec<ContractFinding>,
}

impl ContractsVerdict {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    #[must_use]
    pub fn has_rule(&self, rule: ContractRuleKind) -> bool {
        self.findings.iter().any(|f| f.rule == rule)
    }

    #[must_use]
    pub fn to_json_line(&self) -> String {
        let base = opt_jstr(self.base_label.as_deref());
        let mut out = format!(
            "{{\"ok\":{},\"checked_crates\":{},\"base\":{base},\"notes\":[",
            self.is_ok(),
            self.checked_crates
        );
        for (i, n) in self.notes.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&jstr(n));
        }
        out.push_str("],\"findings\":[");
        for (i, f) in self.findings.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let (r, c, fl) = (jstr(f.rule.code()), jstr(&f.crate_name), jstr(&f.file));
            let (sec, d) = (opt_jstr(f.section.as_deref()), jstr(&f.detail));
            let _ = write!(
                out,
                "{{\"rule\":{r},\"crate\":{c},\"file\":{fl},\"section\":{sec},\"detail\":{d}}}"
            );
        }
        out.push_str("]}");
        out
    }
}

impl fmt::Display for ContractsVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (base, tag) = (
            self.base_label.as_deref().unwrap_or("none"),
            if self.is_ok() { "PASS" } else { "FAIL" },
        );
        writeln!(
            f,
            "{tag} check-contracts (INV-SUB-13, CGR-07): checked_crates={}, base={base}, findings={}",
            self.checked_crates,
            self.findings.len()
        )?;
        for fnd in &self.findings {
            writeln!(f, "  - {fnd}")?;
        }
        for note in &self.notes {
            writeln!(f, "  note: {note}")?;
        }
        Ok(())
    }
}

#[must_use]
pub fn evaluate_contracts(
    snapshots: &[CrateContractSnapshot],
    base_label: Option<&str>,
    mut notes: Vec<String>,
) -> ContractsVerdict {
    let mut findings = Vec::new();
    let mut sorted: Vec<&CrateContractSnapshot> = snapshots.iter().collect();
    sorted.sort_by(|a, b| a.crate_name.cmp(&b.crate_name));
    let label = base_label.unwrap_or("HEAD");

    for s in &sorted {
        match &s.contract_text {
            None if !s.depended_on_by.is_empty() => {
                let msg = format!(
                    "no CONTRACT.md yet depended on by {:?} (INV-SUB-13)",
                    s.depended_on_by
                );
                findings.push(cf(
                    ContractRuleKind::MissingContractDependencyTarget,
                    &s.crate_name,
                    &s.contract_rel_path,
                    None,
                    msg,
                ));
            }
            None => notes.push(format!(
                "crate `{}` has no CONTRACT.md (not a dep target)",
                s.crate_name
            )),
            Some(text) => {
                findings.extend(check_contract_text(
                    &s.crate_name,
                    &s.contract_rel_path,
                    text,
                ));
                let pnames: BTreeSet<String> = s.parts.keys().cloned().collect();
                findings.extend(check_parts_links(
                    &s.crate_name,
                    &s.contract_rel_path,
                    text,
                    &pnames,
                ));
            }
        }
        for (brel, btext) in &s.base_files {
            let is_main = brel == &s.contract_rel_path;
            let now = if is_main {
                s.contract_text.as_deref()
            } else {
                let fnm = Path::new(brel)
                    .file_name()
                    .and_then(|x| x.to_str())
                    .unwrap_or("");
                s.parts.get(fnm).map(String::as_str)
            };
            let mut others: Vec<&str> = Vec::new();
            if !is_main && let Some(mt) = s.contract_text.as_deref() {
                others.push(mt);
            }
            for (pn, pt) in &s.parts {
                if !brel.ends_with(&format!("contracts/{pn}")) {
                    others.push(pt.as_str());
                }
            }
            findings.extend(check_file_shrink(
                &s.crate_name,
                brel,
                btext,
                now,
                &others,
                label,
            ));
            if is_main {
                findings.extend(check_section_shrinks(
                    &s.crate_name,
                    brel,
                    btext,
                    now,
                    &others,
                    label,
                ));
            }
        }
    }
    ContractsVerdict {
        checked_crates: sorted.len(),
        base_label: base_label.map(Into::into),
        notes,
        findings,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedWorkspaceContracts {
    pub snapshots: Vec<CrateContractSnapshot>,
    pub base_label: Option<String>,
    pub notes: Vec<String>,
}

type BaseContractsByDir = BTreeMap<String, BTreeMap<String, String>>;

pub fn load_workspace_contracts(
    root: &Path,
    metadata: &WorkspaceMetadata,
    base_rev: &str,
) -> Result<LoadedWorkspaceContracts, String> {
    let mids: BTreeSet<&str> = metadata
        .workspace_members
        .iter()
        .map(String::as_str)
        .collect();
    let pkgs: Vec<&_> = metadata
        .packages
        .iter()
        .filter(|p| mids.contains(p.id.as_str()))
        .collect();
    let mnames: BTreeSet<&str> = pkgs.iter().map(|p| p.name.as_str()).collect();
    let mut rdeps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for p in &pkgs {
        for d in &p.dependencies {
            if d.name != p.name && mnames.contains(d.name.as_str()) {
                rdeps
                    .entry(d.name.clone())
                    .or_default()
                    .insert(p.name.clone());
            }
        }
    }

    let mut notes = Vec::new();
    // A root below its git root would read every base contract as absent and compare nothing (fail-open).
    require_git_root(root)?;
    let (base_label, base_map) = match load_git_base_contracts(root, base_rev) {
        Ok((short, files)) => {
            let n: usize = files.values().map(BTreeMap::len).sum();
            notes.push(format!(
                "shrink check compared {n} base file(s) vs {base_rev} ({short})"
            ));
            (Some(format!("{base_rev} ({short})")), files)
        }
        Err(reason) => {
            notes.push(format!(
                "shrink check not-run against `{base_rev}`: {reason}"
            ));
            (None, BTreeMap::new())
        }
    };

    let mut snapshots = Vec::new();
    for p in pkgs {
        let dir = Path::new(&p.manifest_path)
            .parent()
            .ok_or_else(|| format!("manifest `{}` has no parent dir", p.manifest_path))?;
        let rel = dir
            .strip_prefix(root)
            .unwrap_or(dir)
            .to_string_lossy()
            .replace('\\', "/");
        let contract_rel_path = if rel.is_empty() || rel == "." {
            "CONTRACT.md".into()
        } else {
            format!("{rel}/CONTRACT.md")
        };
        let cp = dir.join("CONTRACT.md");
        let contract_text = cp.is_file().then(|| read_text(&cp)).transpose()?;
        let mut parts = BTreeMap::new();
        let pdir = dir.join("contracts");
        if pdir.is_dir() {
            for ent in
                std::fs::read_dir(&pdir).map_err(|e| format!("read `{}`: {e}", pdir.display()))?
            {
                let ent = ent.map_err(|e| format!("iter `{}`: {e}", pdir.display()))?;
                let fnm = ent.file_name().to_string_lossy().into_owned();
                if is_part_name(&fnm) && ent.path().is_file() {
                    parts.insert(fnm, read_text(&ent.path())?);
                }
            }
        }
        snapshots.push(CrateContractSnapshot {
            crate_name: p.name.clone(),
            contract_rel_path,
            contract_text,
            parts,
            base_files: base_map.get(&rel).cloned().unwrap_or_default(),
            depended_on_by: rdeps
                .get(&p.name)
                .map(|s| s.iter().cloned().collect())
                .unwrap_or_default(),
        });
    }
    Ok(LoadedWorkspaceContracts {
        snapshots,
        base_label,
        notes,
    })
}

fn load_git_base_contracts(
    root: &Path,
    base_rev: &str,
) -> Result<(String, BaseContractsByDir), String> {
    let spec = format!("{base_rev}^{{commit}}");
    let commit = String::from_utf8_lossy(&run_git(
        root,
        &["rev-parse", "--verify", "--quiet", &spec],
    )?)
    .trim()
    .to_string();
    if commit.is_empty() {
        return Err(format!("`{base_rev}` did not resolve to a commit"));
    }
    let short: String = commit.chars().take(10).collect();
    let tree = run_git(root, &["ls-tree", "-r", "-z", &commit])?;
    let mut by_dir: BaseContractsByDir = BTreeMap::new();
    for rec in tree.split(|b| *b == 0).filter(|r| !r.is_empty()) {
        let s = std::str::from_utf8(rec).map_err(|_| "git ls-tree non-UTF-8".to_string())?;
        let Some((_, rp)) = s.split_once('\t') else {
            continue;
        };
        let Some(cdir) = contract_crate_dir(rp) else {
            continue;
        };
        let bytes = run_git(root, &["cat-file", "blob", &format!("{commit}:{rp}")])?;
        by_dir
            .entry(cdir)
            .or_default()
            .insert(rp.into(), String::from_utf8_lossy(&bytes).into_owned());
    }
    Ok((short, by_dir))
}

fn contract_crate_dir(rp: &str) -> Option<String> {
    if let Some(p) = rp.strip_suffix("/CONTRACT.md") {
        return (p.starts_with("crates/") || p == "xtask").then(|| p.into());
    }
    if let Some((p, f)) = rp.rsplit_once("/contracts/")
        && is_part_name(f)
        && (p.starts_with("crates/") || p == "xtask")
    {
        return Some(p.into());
    }
    None
}

/// Refuses a workspace root that sits below its git root. A base revision is read with `git ls-tree` (which lists only
/// the working directory's part of the tree) and `<rev>:<path>` (relative to the git root), so from a nested directory
/// (an exported tree under `target/`, say) every base file looks absent and a shrink or non-deletion check compares
/// nothing and passes. When git cannot answer (no repository, as on an rch worker, or no git) this returns `Ok` and the
/// caller's own base read reports or notes that.
///
/// # Errors
///
/// A usage error naming the prefix, which the CLI reports with exit 2.
pub fn require_git_root(root: &Path) -> Result<(), String> {
    let Ok(out) = Command::new("git")
        .args(["rev-parse", "--show-prefix"])
        .current_dir(root)
        .output()
    else {
        return Ok(());
    };
    let prefix = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if !out.status.success() || prefix.is_empty() {
        return Ok(());
    }
    Err(format!(
        "workspace root `{}` is `{prefix}` below its git root: base files are read relative to the git root, so each \
         would look absent and the base comparison would pass vacuously; run at the git root, or set \
         GIT_DIR=<repo>/.git and GIT_WORK_TREE=<workspace root>",
        root.display()
    ))
}

fn run_git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if !out.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(out.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_contract() -> String {
        let mut out = String::from("# fchem-sample\n\n");
        for &h in CONTRACT_SECTIONS {
            out.push_str(h);
            out.push_str("\n\n");
            match h {
                "## Purpose and layer" => {
                    out.push_str("L0 sample crate.\nJourney step served: J0-network stoichiometry stage.\n\n");
                }
                "## No-claim boundaries" => out.push_str("none\n\n"),
                // BD-604.03: the per-operation table, empty until the crate's first public operation.
                "## Determinism class" => out.push_str(
                    "| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |\n|---|---|---|---|---|---|\n\n",
                ),
                _ => {
                    out.push_str("Documented detail line for ");
                    out.push_str(h);
                    out.push_str(".\n\n");
                }
            }
        }
        out
    }

    #[test]
    fn template_holds_all_ten_contract_sections_byte_for_byte_and_five_45_5_columns() {
        let parsed = parse_contract(CONTRACT_TEMPLATE);
        assert_eq!(parsed.headings.len(), CONTRACT_SECTIONS.len());
        for (idx, &expected) in CONTRACT_SECTIONS.iter().enumerate() {
            assert_eq!(parsed.headings[idx], expected);
        }
        assert!(
            check_contract_text("template", "docs/templates/CONTRACT.md", CONTRACT_TEMPLATE)
                .is_empty()
        );
        let det = parsed
            .sections
            .get("## Determinism class")
            .expect("Determinism class section");
        for col in [
            "Operation",
            "Numerical semantics",
            "Bound provenance",
            "Replay scope",
            "Stochastic estimand",
            "Portability",
            "ExactValue",
            "CertifiedEnclosure",
            "BoundedApproximation",
            "EmpiricalEstimate",
            "Proof",
            "ExhaustiveDomain",
            "VerifiedInterval",
            "DifferentialHighPrecision",
            "EmpiricalBenchmark",
            "cross-isa",
            "same-isa",
            "one-host",
        ] {
            assert!(
                det.contains(col),
                "template Determinism class missing `{col}`"
            );
        }
        assert!(CONTRACT_TEMPLATE.contains(FRANKENSIM_PIN_REV));
        assert!(CONTRACT_TEMPLATE.contains(FRANKENSIM_CONTRACT_SPAN));
    }

    #[test]
    fn heading_parser_exact_match_and_whitespace_case_and_rename_failures() {
        let base = valid_contract();
        assert!(check_contract_text("fchem-sample", "CONTRACT.md", &base).is_empty());
        for &h in CONTRACT_SECTIONS {
            let removed = base.replace(&format!("{h}\n"), "");
            assert!(!check_contract_text("fchem-sample", "CONTRACT.md", &removed).is_empty());
        }
        for bad in [
            base.replace("## Determinism class", "## Determinism Class"),
            base.replace("## Determinism class\n", "## Determinism class \n"),
            base.replace("## Determinism class", "##  Determinism class"),
            base.replace("## Determinism class", "## Numerical and replay properties"),
        ] {
            assert!(
                check_contract_text("fchem-sample", "CONTRACT.md", &bad)
                    .iter()
                    .any(|x| x.rule == ContractRuleKind::RenamedHeading)
            );
        }
    }

    #[test]
    fn journey_step_and_no_claim_boundaries_enforced() {
        let base = valid_contract();
        let no_journey = base.replace(
            "Journey step served: J0-network stoichiometry stage.",
            "No journey field here.",
        );
        assert!(
            check_contract_text("fchem-sample", "CONTRACT.md", &no_journey)
                .iter()
                .any(|x| x.rule == ContractRuleKind::MissingJourneyStep)
        );
        let wrapped_journey = base.replace(
            "Journey step served: J0-network stoichiometry stage.",
            "L1 crate prose. Journey step served:\n`J0-network` stoichiometry stage.",
        );
        assert!(check_contract_text("fchem-sample", "CONTRACT.md", &wrapped_journey).is_empty());
        let empty_nc = base.replace(
            "## No-claim boundaries\n\nnone\n",
            "## No-claim boundaries\n\n\n",
        );
        assert!(
            check_contract_text("fchem-sample", "CONTRACT.md", &empty_nc)
                .iter()
                .any(|x| x.rule == ContractRuleKind::EmptyNoClaimBoundaries)
        );
        assert!(check_contract_text("fchem-sample", "CONTRACT.md", &base).is_empty());
    }

    #[test]
    fn dependency_target_without_contract_fails_inv_sub_13_and_passes_with_contract() {
        let without = CrateContractSnapshot {
            crate_name: "fchem-target".to_string(),
            contract_rel_path: "crates/fchem-target/CONTRACT.md".to_string(),
            contract_text: None,
            parts: BTreeMap::new(),
            base_files: BTreeMap::new(),
            depended_on_by: vec!["fchem-consumer".to_string()],
        };
        let v_fail = evaluate_contracts(&[without], None, vec![]);
        assert!(
            !v_fail.is_ok() && v_fail.has_rule(ContractRuleKind::MissingContractDependencyTarget)
        );

        let with = CrateContractSnapshot {
            crate_name: "fchem-target".to_string(),
            contract_rel_path: "crates/fchem-target/CONTRACT.md".to_string(),
            contract_text: Some(valid_contract()),
            parts: BTreeMap::new(),
            base_files: BTreeMap::new(),
            depended_on_by: vec!["fchem-consumer".to_string()],
        };
        assert!(evaluate_contracts(&[with], None, vec![]).is_ok());
    }

    #[test]
    fn property_section_reordering_200_seeded_fisher_yates_shuffles() {
        const MASTER_SEED: u64 = 0xFC00_0222_2026_1130;
        let mut state = MASTER_SEED;
        let mut next_u64 = || -> u64 {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        let make_block = |heading: &str| -> String {
            match heading {
                "## Purpose and layer" => {
                    format!("{heading}\n\nL1 crate.\nJourney step served: none (test).\n\n")
                }
                "## No-claim boundaries" => format!("{heading}\n\nnone\n\n"),
                // BD-604.03: the per-operation table, empty until the crate's first public operation.
                "## Determinism class" => format!(
                    "{heading}\n\n| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |\n|---|---|---|---|---|---|\n\n"
                ),
                _ => format!("{heading}\n\nBody for {heading}.\n\n"),
            }
        };
        for case_idx in 0..200 {
            let mut perm: Vec<usize> = (0..CONTRACT_SECTIONS.len()).collect();
            for i in (1..perm.len()).rev() {
                let j = (next_u64() as usize) % (i + 1);
                perm.swap(i, j);
            }
            let mut valid_doc = String::from("# sample\n\n");
            for &idx in &perm {
                valid_doc.push_str(&make_block(CONTRACT_SECTIONS[idx]));
            }
            assert!(check_contract_text("sample", "CONTRACT.md", &valid_doc).is_empty());

            let drop_idx = case_idx % CONTRACT_SECTIONS.len();
            let mut missing_doc = String::from("# sample\n\n");
            for &idx in &perm {
                if idx != drop_idx {
                    missing_doc.push_str(&make_block(CONTRACT_SECTIONS[idx]));
                }
            }
            assert!(
                check_contract_text("sample", "CONTRACT.md", &missing_doc)
                    .iter()
                    .any(|x| x.rule == ContractRuleKind::MissingHeading
                        && x.section.as_deref() == Some(CONTRACT_SECTIONS[drop_idx]))
            );

            let mut renamed_doc = String::from("# sample\n\n");
            for &idx in &perm {
                if CONTRACT_SECTIONS[idx] == "## Determinism class" {
                    renamed_doc.push_str("## Numerical and replay properties\n\nTable.\n\n");
                } else {
                    renamed_doc.push_str(&make_block(CONTRACT_SECTIONS[idx]));
                }
            }
            assert!(
                check_contract_text("sample", "CONTRACT.md", &renamed_doc)
                    .iter()
                    .any(|x| x.rule == ContractRuleKind::RenamedHeading
                        && x.section.as_deref() == Some("## Determinism class"))
            );
        }
    }

    #[test]
    fn shrink_rule_section_and_whole_file_preamble_81_79_and_moved() {
        let base_body: String = (0..20).map(|i| format!("l{i:03}\n")).collect();
        assert_eq!(base_body.len(), 100);
        let make_doc = |preamble: &str, inv_body: &str, extra_body: &str| -> String {
            format!(
                "{preamble}## Purpose and layer\n\nL0.\nJourney step served: none (test).\n\n\
                 ## Public types and semantics\n\nTypes.\n\n\
                 ## Invariants\n{inv_body}\
                 ## Error model\n\nErrors.\n{extra_body}\
                 ## Determinism class\n\nTable.\n\n\
                 ## Cancellation behavior\n\nSync.\n\n\
                 ## Unsafe boundary\n\nForbid.\n\n\
                 ## Feature flags\n\nNone.\n\n\
                 ## Conformance tests\n\nTests.\n\n\
                 ## No-claim boundaries\n\nnone\n"
            )
        };
        let base_doc = make_doc("", &base_body, "");
        let kept_81 = format!("{}\n", &base_body[..80]);
        assert_eq!(kept_81.len(), 81);
        assert!(
            check_section_shrinks(
                "c",
                "CONTRACT.md",
                &base_doc,
                Some(&make_doc("", &kept_81, "")),
                &[],
                "HEAD"
            )
            .is_empty()
        );

        let kept_79 = format!("{}   \n", &base_body[..75]);
        assert_eq!(kept_79.len(), 79);
        let moved_tail = &base_body[75..];
        let doc_79 = make_doc("", &kept_79, "");
        assert!(
            check_section_shrinks("c", "CONTRACT.md", &base_doc, Some(&doc_79), &[], "HEAD")
                .iter()
                .any(|f| f.rule == ContractRuleKind::SectionShrink
                    && f.section.as_deref() == Some("## Invariants"))
        );
        assert!(
            check_section_shrinks(
                "c",
                "CONTRACT.md",
                &base_doc,
                Some(&make_doc("", &kept_79, moved_tail)),
                &[],
                "HEAD"
            )
            .is_empty()
        );
        assert!(
            check_section_shrinks(
                "c",
                "CONTRACT.md",
                &base_doc,
                Some(&doc_79),
                &[moved_tail],
                "HEAD"
            )
            .is_empty()
        );

        let big_preamble: String = (0..40)
            .map(|i| format!("preamble-documentation-line-{i:02}\n"))
            .collect();
        let base_pre = make_doc(&big_preamble, &base_body, "");
        let cut_pre = make_doc("", &base_body, "");
        assert!((cut_pre.len() as u64) * 5 < (base_pre.len() as u64) * 4);
        assert!(
            check_section_shrinks("c", "CONTRACT.md", &base_pre, Some(&cut_pre), &[], "HEAD")
                .is_empty()
        );
        assert!(
            check_file_shrink("c", "CONTRACT.md", &base_pre, Some(&cut_pre), &[], "HEAD")
                .is_some_and(|f| f.rule == ContractRuleKind::FileShrink)
        );
        assert!(
            check_file_shrink(
                "c",
                "CONTRACT.md",
                &base_pre,
                Some(&cut_pre),
                &[&big_preamble],
                "HEAD"
            )
            .is_none()
        );
    }
}
