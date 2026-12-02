//! G-VV-CGO-02, offline external fixtures (BD-061.03; plan §48.11, §47.4, §33.4, §47.6 rule 1; RISK-20).
//!
//! §47.4: external chemistry codes (MD engines, Cantera, RDKit/InChI and similar) are oracles only: run offline, never
//! linked, never called through FFI, never translated; no source of a copyleft or unlicensed tool is read in order to
//! port it, implementations come from papers, standards and specifications; parameter sets with unresolved rights
//! (TraPPE, D-012) stay dev-only fixtures; and a disagreement opens a bead without moving a tolerance (CGO-04). Their
//! outputs become committed fixtures whose header (one TOML file, schema [`SCHEMA`]) records
//!
//! - `tool`, `version`, `input_hash` (`b3:<hex64>` of the input deck; §33.4's `(tool, version, input_hash)`) and
//!   `licence_class` (§33.4: `permissive`, `lgpl`, `gpl` or `gfdl`; `proprietary` — proprietary, academic or NC — is a
//!   hard reject), optionally `input_deck` (a file beside the header, whose digest must equal `input_hash`);
//! - a `[convention]` table with every field of the convention vector: [`CONVENTION_FIELDS`]. A field that does not
//!   apply is declared so (`"not-applicable: <why>"`), never left out: an absent field is PD-61.
//!
//! [`check_header`] refuses a header missing any of these, naming the missing fields (BD-061.03, R7: the §56.0
//! `refusal` stays null; the names go in the diagnostics). [`admit_agreement`] is RISK-20: an agreement between
//! oracles is admissible as a gate arm's honest evidence only when every fixture passes and all convention vectors are
//! equal, so two oracles agreeing under one undeclared cutoff convention (PD-05: 0.32 ε per particle between r_c = 2.5σ
//! and 4σ) give no passing arm and no row can turn green. [`scan_ci`] is "never generated in CI": the CI command
//! recorded in `docs/delivery/CI.md` (BD-003.02) and every script it invokes are scanned for external-tool invocations;
//! a tracked workflow file is itself a defect (§47.6 rule 1: there is no workflow to scan).
//!
//! What green does NOT prove: that a fixture's numbers are right, that the tool was really run with that deck, or that
//! the clean-room lint holds (BD-026's `tests/oracles/` confinement and FFI scan).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

use super::{Finding, b3, block_str, is_b3, non_blank, root_str, table, unknown_key};
use crate::gauntlet::toml;
use crate::gauntlet::{AuditVerdict, GateId};

/// The header schema line.
pub const SCHEMA: &str = "franken-chemistry-oracle-fixture-v1";

/// The convention vector (§48.11 CGO-02), every field required.
pub const CONVENTION_FIELDS: [&str; 8] = [
    "cutoff",
    "tail",
    "switching",
    "thermostat",
    "barostat",
    "constraint_tolerance",
    "ewald_precision",
    "units",
];

/// The identity fields, every one required.
pub const IDENTITY_FIELDS: [&str; 4] = ["tool", "version", "input_hash", "licence_class"];

/// The gate.
pub const GATE: GateId = GateId::G_VV_CGO_02;

/// Finding rules.
pub mod rule {
    /// The header does not parse or has the wrong schema or an unknown key.
    pub const MALFORMED: &str = "cgo-02/malformed";
    /// An identity field is missing or blank.
    pub const MISSING_FIELD: &str = "cgo-02/missing-field";
    /// A convention-vector field is missing or blank (PD-61).
    pub const MISSING_CONVENTION: &str = "cgo-02/missing-convention";
    /// `input_hash` is not `b3:<hex64>`.
    pub const INPUT_HASH: &str = "cgo-02/input-hash";
    /// The committed input deck does not hash to `input_hash`, or is missing.
    pub const DECK_MISMATCH: &str = "cgo-02/input-deck-mismatch";
    /// The licence class is unknown or a hard reject (§33.4).
    pub const LICENCE_CLASS: &str = "cgo-02/licence-class";
    /// An agreement cites a fixture that fails its header check (RISK-20).
    pub const AGREEMENT_UNDECLARED: &str = "cgo-02/agreement-without-convention";
    /// An agreement between fixtures whose convention vectors differ (RISK-20).
    pub const AGREEMENT_MISMATCH: &str = "cgo-02/convention-mismatch";
    /// An agreement of fewer than two fixtures.
    pub const AGREEMENT_SIZE: &str = "cgo-02/agreement-size";
    /// The CI command or a script it runs invokes an external tool.
    pub const TOOL_IN_CI: &str = "cgo-02/external-tool-in-ci";
    /// A workflow file exists (§47.6 rule 1).
    pub const WORKFLOW: &str = "cgo-02/workflow-file";
}

/// §33.4's firewall classes a fixture may carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LicenceClass {
    /// Permissive code (RDKit, BSD-3): offline CI oracle.
    Permissive,
    /// LGPL tools: out-of-process offline CLI oracle only.
    Lgpl,
    /// GPL code and data (LAMMPS): strict wall, black-box CLI reference only.
    Gpl,
    /// GFDL specs: never copy spec text.
    Gfdl,
}

impl LicenceClass {
    fn parse(s: &str) -> Result<LicenceClass, String> {
        match s {
            "permissive" => Ok(LicenceClass::Permissive),
            "lgpl" => Ok(LicenceClass::Lgpl),
            "gpl" => Ok(LicenceClass::Gpl),
            "gfdl" => Ok(LicenceClass::Gfdl),
            "proprietary" => Err(
                "`proprietary` (proprietary, academic or NC) is a hard reject under §33.4".into(),
            ),
            other => Err(format!(
                "`{other}` is not a §33.4 class (permissive, lgpl, gpl, gfdl)"
            )),
        }
    }
}

/// A header that passed every field rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureHeader {
    /// The fixture id.
    pub id: String,
    /// The tool.
    pub tool: String,
    /// The tool's version.
    pub version: String,
    /// `b3:<hex64>` of the input deck.
    pub input_hash: String,
    /// The licence class.
    pub licence_class: LicenceClass,
    /// The convention vector, every [`CONVENTION_FIELDS`] key present and non-blank.
    pub convention: BTreeMap<String, String>,
}

/// One header's check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderCheck {
    /// The fixture id (or the subject the caller gave when the header has none).
    pub subject: String,
    /// The header, when it passed.
    pub header: Option<FixtureHeader>,
    /// Every finding.
    pub findings: Vec<Finding>,
    /// The missing identity and convention fields, by name (the diagnostics a failing run prints).
    pub missing: Vec<String>,
    /// `b3:` of the header text (the §56.0 `inputs` entry).
    pub digest: String,
}

impl HeaderCheck {
    /// True when the header passed.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }
}

const HEADER_KEYS: [&str; 9] = [
    "schema",
    "id",
    "tool",
    "version",
    "input_hash",
    "input_deck",
    "licence_class",
    "output",
    "note",
];

/// Check one header. `subject` names it in findings until its `id` is read; `deck` is the committed input deck's bytes
/// when the header names one (`None` with a named deck is a finding: an unverifiable hash).
#[must_use]
pub fn check_header(subject: &str, text: &str, deck: Option<&[u8]>) -> HeaderCheck {
    let digest = b3(text.as_bytes());
    let fail = |f: Finding| HeaderCheck {
        subject: subject.to_owned(),
        header: None,
        findings: vec![f],
        missing: Vec::new(),
        digest: digest.clone(),
    };
    let doc = match toml::parse(text) {
        Ok(d) => d,
        Err(e) => return fail(Finding::new(rule::MALFORMED, subject, e.to_string())),
    };
    if root_str(&doc, "schema") != Some(SCHEMA) {
        return fail(Finding::new(
            rule::MALFORMED,
            subject,
            format!("the header must declare schema = \"{SCHEMA}\""),
        ));
    }
    let subject = non_blank(root_str(&doc, "id"))
        .unwrap_or(subject)
        .to_owned();
    let mut findings = Vec::new();
    let mut missing = Vec::new();
    if let Some(k) = unknown_key(&doc.root, &HEADER_KEYS) {
        findings.push(Finding::new(
            rule::MALFORMED,
            &subject,
            format!("unknown key `{k}`"),
        ));
    }
    if let Some(t) = doc
        .tables
        .iter()
        .find(|t| t.array || t.path.len() != 1 || t.path[0] != "convention")
    {
        findings.push(Finding::new(
            rule::MALFORMED,
            &subject,
            format!("unknown table `{}` (line {})", t.path.join("."), t.line),
        ));
    }
    for f in IDENTITY_FIELDS {
        if non_blank(root_str(&doc, f)).is_none() {
            missing.push(f.to_owned());
        }
    }
    let conv_block = table(&doc, "convention");
    let mut convention = BTreeMap::new();
    for f in CONVENTION_FIELDS {
        match non_blank(conv_block.and_then(|b| block_str(b, f))) {
            Some(v) => {
                convention.insert(f.to_owned(), v.to_owned());
            }
            None => missing.push(format!("convention.{f}")),
        }
    }
    if let Some(k) = conv_block.and_then(|b| unknown_key(&b.entries, &CONVENTION_FIELDS)) {
        findings.push(Finding::new(
            rule::MALFORMED,
            &subject,
            format!("unknown convention field `{k}`"),
        ));
    }
    let missing_identity: Vec<&String> = missing
        .iter()
        .filter(|m| !m.starts_with("convention."))
        .collect();
    if !missing_identity.is_empty() {
        findings.push(Finding::new(
            rule::MISSING_FIELD,
            &subject,
            format!("missing or blank: {missing_identity:?}"),
        ));
    }
    let missing_conv: Vec<&String> = missing
        .iter()
        .filter(|m| m.starts_with("convention."))
        .collect();
    if !missing_conv.is_empty() {
        findings.push(Finding::new(
            rule::MISSING_CONVENTION,
            &subject,
            format!("the convention vector lacks {missing_conv:?} (PD-61)"),
        ));
    }
    let input_hash = non_blank(root_str(&doc, "input_hash")).map(str::to_owned);
    if let Some(h) = &input_hash
        && !is_b3(h)
    {
        findings.push(Finding::new(
            rule::INPUT_HASH,
            &subject,
            format!("input_hash `{h}` is not b3:<64 lowercase hex>"),
        ));
    }
    if let Some(deck_name) = non_blank(root_str(&doc, "input_deck")) {
        match deck {
            None => findings.push(Finding::new(
                rule::DECK_MISMATCH,
                &subject,
                format!("input deck `{deck_name}` is named but not committed beside the header"),
            )),
            Some(bytes) if input_hash.as_deref() != Some(b3(bytes).as_str()) => {
                findings.push(Finding::new(
                    rule::DECK_MISMATCH,
                    &subject,
                    format!(
                        "input deck `{deck_name}` hashes to {}, not input_hash",
                        b3(bytes)
                    ),
                ))
            }
            Some(_) => {}
        }
    }
    let licence = non_blank(root_str(&doc, "licence_class")).map(LicenceClass::parse);
    if let Some(Err(e)) = &licence {
        findings.push(Finding::new(rule::LICENCE_CLASS, &subject, e.clone()));
    }
    let header = match (findings.is_empty(), licence) {
        (true, Some(Ok(licence_class))) => Some(FixtureHeader {
            id: subject.clone(),
            tool: non_blank(root_str(&doc, "tool"))
                .unwrap_or_default()
                .to_owned(),
            version: non_blank(root_str(&doc, "version"))
                .unwrap_or_default()
                .to_owned(),
            input_hash: input_hash.unwrap_or_default(),
            licence_class,
            convention,
        }),
        _ => None,
    };
    HeaderCheck {
        subject,
        header,
        findings,
        missing,
        digest,
    }
}

/// RISK-20: whether an agreement between `fixtures` may serve as a gate arm's honest evidence. It may only when there
/// are at least two, every header passed, and every convention vector is the same; otherwise the findings say why.
#[must_use]
pub fn admit_agreement(fixtures: &[HeaderCheck]) -> Vec<Finding> {
    let mut out = Vec::new();
    let subject = fixtures
        .iter()
        .map(|c| c.subject.as_str())
        .collect::<Vec<_>>()
        .join(" + ");
    if fixtures.len() < 2 {
        out.push(Finding::new(
            rule::AGREEMENT_SIZE,
            &subject,
            "an agreement needs at least two fixtures",
        ));
    }
    for c in fixtures.iter().filter(|c| !c.is_ok()) {
        out.push(Finding::new(
            rule::AGREEMENT_UNDECLARED,
            &c.subject,
            format!(
                "an agreement citing a fixture that fails CGO-02 is never evidence (RISK-20); missing {:?}",
                c.missing
            ),
        ));
    }
    let vectors: BTreeSet<&BTreeMap<String, String>> = fixtures
        .iter()
        .filter_map(|c| c.header.as_ref().map(|h| &h.convention))
        .collect();
    if vectors.len() > 1 {
        let differing: BTreeSet<&str> = CONVENTION_FIELDS
            .iter()
            .copied()
            .filter(|f| {
                vectors
                    .iter()
                    .map(|v| v.get(*f))
                    .collect::<BTreeSet<_>>()
                    .len()
                    > 1
            })
            .collect();
        out.push(Finding::new(
            rule::AGREEMENT_MISMATCH,
            &subject,
            format!("the fixtures' convention vectors differ in {differing:?}; agreement certifies no shared convention"),
        ));
    }
    out
}

/// The honest-arm evidence an agreement yields: `Pass` only when [`admit_agreement`] finds nothing; otherwise
/// `NotApplicable`, which the liveness harness never counts as a pass (the arm is red and its row `ungated`).
#[must_use]
pub fn agreement_evidence(fixtures: &[HeaderCheck]) -> AuditVerdict {
    if admit_agreement(fixtures).is_empty() {
        AuditVerdict::Pass
    } else {
        AuditVerdict::NotApplicable {
            reason: "an agreement without a matched convention vector is never evidence (CGO-02; RISK-20)",
        }
    }
}

/// External chemistry and ML tool commands the CI scan refuses (§47.4; a tool invoked under another name is the
/// clean-room lint's to catch, BD-026.05).
pub const EXTERNAL_TOOLS: &[&str] = &[
    "lmp",
    "lmp_serial",
    "lmp_mpi",
    "lammps",
    "gmx",
    "gmx_mpi",
    "gmx_d",
    "gromacs",
    "openmm",
    "cantera",
    "ck2yaml",
    "rdkit",
    "obabel",
    "babel",
    "openbabel",
    "pyscf",
    "orca",
    "cp2k",
    "namd2",
    "namd3",
    "sander",
    "pmemd",
    "xtb",
    "packmol",
    "psi4",
    "nwchem",
    "g16",
    "g09",
    "pw.x",
    "dftb+",
    "mace",
];

/// The scan's view of the repository: the CI document, any workflow files, and a reader for scripts.
pub struct CiTree<'a> {
    /// `docs/delivery/CI.md`, or `None` while it does not exist.
    pub ci_md: Option<&'a str>,
    /// Workflow files present under `.github/workflows/` (each one is a defect).
    pub workflows: Vec<String>,
    /// Reads a repository-relative file; `None` for a path that is not a file.
    pub read: &'a dyn Fn(&str) -> Option<String>,
}

/// The CI scan's result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CiScan {
    /// `docs/delivery/CI.md` does not exist yet (BD-003.02): no command scanned, never a pass. Workflow files are
    /// still reported.
    Unavailable {
        /// Every workflow-file finding.
        findings: Vec<Finding>,
    },
    /// The scan ran.
    Scanned {
        /// Every file read: `CI.md` and each script, in visit order.
        files: Vec<String>,
        /// Every finding.
        findings: Vec<Finding>,
    },
}

fn words(line: &str) -> Vec<String> {
    line.split(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                ';' | '&' | '|' | '(' | ')' | '`' | '<' | '>' | '$' | '{' | '}'
            )
    })
    .map(|w| {
        w.trim_matches(|c: char| matches!(c, '"' | '\'' | ','))
            .to_owned()
    })
    .filter(|w| !w.is_empty())
    .collect()
}

fn tool_of(word: &str) -> Option<&'static str> {
    let base = word.rsplit('/').next().unwrap_or(word).to_ascii_lowercase();
    let stem = base.split_once('.').map_or(base.as_str(), |(s, _)| s);
    EXTERNAL_TOOLS
        .iter()
        .copied()
        .find(|t| base == *t || stem == *t)
}

/// A repository-relative path a command word may name, or `None` (absolute paths and `..` never resolve).
fn script_path(word: &str) -> Option<String> {
    let p = Path::new(word.strip_prefix("./").unwrap_or(word));
    if word.is_empty()
        || p.is_absolute()
        || p.components().any(|c| !matches!(c, Component::Normal(_)))
    {
        return None;
    }
    Some(p.to_string_lossy().into_owned())
}

/// The command lines of `CI.md`: every line inside a fenced code block. Scanning every fence is the fail-closed
/// default while BD-003.02 has not fixed where the one CI command is written (over-scanning can only add findings).
#[must_use]
pub fn ci_commands(ci_md: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut fenced = false;
    for (i, line) in ci_md.lines().enumerate() {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced && !t.is_empty() && !t.starts_with('#') {
            out.push((i + 1, t.to_owned()));
        }
    }
    out
}

/// Scan the CI command and every script it (transitively) invokes for an external-tool invocation, and refuse any
/// workflow file.
#[must_use]
pub fn scan_ci(tree: &CiTree<'_>) -> CiScan {
    let mut findings: Vec<Finding> = tree
        .workflows
        .iter()
        .map(|w| {
            Finding::new(
                rule::WORKFLOW,
                w,
                "a workflow file is itself a defect: no workflow is created, enabled, dispatched or relied on (§47.6 rule 1)",
            )
        })
        .collect();
    let Some(ci_md) = tree.ci_md else {
        return CiScan::Unavailable { findings };
    };
    let mut files = vec!["docs/delivery/CI.md".to_owned()];
    let mut queue: Vec<(String, Vec<(usize, String)>)> =
        vec![("docs/delivery/CI.md".to_owned(), ci_commands(ci_md))];
    let mut seen: BTreeSet<String> = files.iter().cloned().collect();
    while let Some((file, lines)) = queue.pop() {
        for (n, line) in lines {
            for w in words(&line) {
                if let Some(tool) = tool_of(&w) {
                    findings.push(Finding::new(
                        rule::TOOL_IN_CI,
                        format!("{file}:{n}"),
                        format!("`{tool}` is invoked by the CI command path; external fixtures are generated offline only (§47.4)"),
                    ));
                }
                if let Some(p) = script_path(&w)
                    && !seen.contains(&p)
                    && let Some(text) = (tree.read)(&p)
                {
                    seen.insert(p.clone());
                    files.push(p.clone());
                    let lines = text
                        .lines()
                        .enumerate()
                        .map(|(i, l)| (i + 1, l.trim().to_owned()))
                        .filter(|(_, l)| !l.is_empty() && !l.starts_with('#'))
                        .collect();
                    queue.push((p, lines));
                }
            }
        }
    }
    findings.sort();
    findings.dedup();
    CiScan::Scanned { files, findings }
}

/// The repository's real CI tree under `root`: `docs/delivery/CI.md` if it exists, the files under
/// `.github/workflows/`, and a reader confined to `root`.
pub fn scan_repo_ci(root: &Path) -> CiScan {
    let ci_md = std::fs::read_to_string(root.join("docs/delivery/CI.md")).ok();
    let workflows = std::fs::read_dir(root.join(".github/workflows"))
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().is_file())
                .map(|e| format!(".github/workflows/{}", e.file_name().to_string_lossy()))
                .collect()
        })
        .unwrap_or_default();
    let read = |rel: &str| -> Option<String> {
        let p = root.join(rel);
        p.is_file()
            .then(|| std::fs::read_to_string(p).ok())
            .flatten()
    };
    scan_ci(&CiTree {
        ci_md: ci_md.as_deref(),
        workflows,
        read: &read,
    })
}

/// Every committed fixture header under `dir` (recursively, `*.toml`), checked with its `input_deck` read from beside
/// it. An absent directory yields no headers (the caller reports that as nothing to judge, never a pass).
#[must_use]
pub fn scan_fixture_dir(dir: &Path) -> Vec<(String, HeaderCheck)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|e| e == "toml") {
                let rel = p
                    .strip_prefix(dir)
                    .unwrap_or(&p)
                    .to_string_lossy()
                    .into_owned();
                let text = std::fs::read_to_string(&p).unwrap_or_default();
                let deck_name = toml::parse(&text)
                    .ok()
                    .and_then(|doc| root_str(&doc, "input_deck").map(str::to_owned));
                let deck = deck_name.and_then(|n| {
                    script_path(&n)
                        .and_then(|n| std::fs::read(p.parent().unwrap_or(dir).join(n)).ok())
                });
                out.push((rel.clone(), check_header(&rel, &text, deck.as_deref())));
            }
        }
    }
    out
}
