//! `check-contracts`' reader of the per-operation `## Determinism class` table (BD-604.03; plan §44.5, §45.5;
//! ADR-107; PD-483; G-VV-103).
//!
//! `xtask` is std-only (BD-017) and takes no `fchem-*` dependency, so the §45.5 value sets are mirrored here as strings;
//! `crates/fchem-elements/tests/property_mirror_parity.rs` fails when a mirror differs from fchem-elements' typed
//! properties (`codec::properties`). The table is read with `det_lints`' helpers ([`det_section`], [`split_cells`]),
//! the same parsing CG5-03 uses; no third copy.
//!
//! Layout ([U] default of BD-604.03): a table whose header's first cell is `Operation`, with one column per property
//! (`Numerical semantics`, `Bound provenance`, `Replay scope`, `Stochastic estimand`, `Portability`) and an optional
//! `Evidence` column. A header with no data rows is a crate with no public operation yet (the template's state).
//!
//! Cells are read as fchem-elements reads them: numerical semantics and the estimand's `none` by their leading word;
//! provenance and replay scope by their leading token (letters, digits, `-`, `/`, `_`; backticks ignored); a
//! provenance cell that does not start with `none` or `n/a` names its steps and composes to its weakest; a declared
//! estimand is `<estimand>; convergence: <evidence>; uncertainty: <evidence>`; portability is non-empty text.
//!
//! Findings (each names the row's line and operation):
//! - `ADR-107/crate-level-single-class`: no per-operation table; a row whose Operation names the whole crate; or a
//!   prose line declaring one class for the crate (a bare §45.1 class name, or `Class:` / `Determinism class:` /
//!   `Crate class:` followed by one).
//! - `ADR-107/missing-property-column`: a per-operation header missing one of the five property columns.
//! - `ADR-107/unknown-property-value`: a cell whose leading token is no value of its property.
//! - `PD-483/interval-declared-exact-value`: an `ExactValue` row whose provenance cell names `VerifiedInterval`.
//! - `ADR-107/bound-without-provenance`: `CertifiedEnclosure` or `BoundedApproximation` with `none` / `n/a`.
//! - `G-VV-103/enclosure-without-sound-bound`: a `CertifiedEnclosure` row whose weakest named step is not `Proof`,
//!   `ExhaustiveDomain` or `VerifiedInterval` (the declaration-level form of `FCHEM-CLM-BOUND-UNPROVEN`).
//!
//! What green does NOT prove: that a row is true of its code (CG5-02 replays goldens, CG5-03 lints libm, BD-604.04 tests
//! fs-ivl soundness), that every public operation has a row (rows are matched to code by review and by CG5-03's
//! resolver, not here), or that a named portability ISA was shown.

use std::time::Instant;

use super::{ContractFinding, ContractRuleKind, cf};
use crate::det_lints::{det_section, split_cells};
use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;

/// The bead whose reader this is.
pub const BEAD: &str = "BD-604.03";
/// The section this reader checks.
pub const SECTION: &str = "## Determinism class";
/// The first header cell of a per-operation table.
pub const OPERATION_COLUMN: &str = "Operation";
/// The optional evidence-reference column.
pub const EVIDENCE_COLUMN: &str = "Evidence";
/// The five §45.5 property columns, each required.
pub const PROPERTY_COLUMNS: [&str; 5] = [
    "Numerical semantics",
    "Bound provenance",
    "Replay scope",
    "Stochastic estimand",
    "Portability",
];
/// Mirror of `NumericalSemantics::ALL` tokens.
pub const NUMERICAL_SEMANTICS: [&str; 4] = [
    "ExactValue",
    "CertifiedEnclosure",
    "BoundedApproximation",
    "EmpiricalEstimate",
];
/// Mirror of `BoundProvenance::ALL` tokens, weakest last.
pub const BOUND_PROVENANCE: [&str; 5] = [
    "Proof",
    "ExhaustiveDomain",
    "VerifiedInterval",
    "DifferentialHighPrecision",
    "EmpiricalBenchmark",
];
/// Mirror of the provenances `BoundProvenance::is_sound` accepts (§45.5 rule 5).
pub const SOUND_PROVENANCE: [&str; 3] = ["Proof", "ExhaustiveDomain", "VerifiedInterval"];
/// Mirror of `BoundProvenance::NO_BOUND`.
pub const NO_BOUND: [&str; 2] = ["none", "n/a"];
/// Mirror of `ReplayScope::ALL` tokens, weakest first.
pub const REPLAY_SCOPES: [&str; 4] = ["none", "one-host", "same-isa", "cross-isa"];
/// Mirror of `StochasticEstimand::NONE`.
pub const ESTIMAND_NONE: [&str; 2] = ["none", "None"];
/// Mirror of `StochasticEstimand::DECLARATION_KEYS`.
pub const ESTIMAND_KEYS: [&str; 2] = ["convergence:", "uncertainty:"];
/// Mirror of `DeterminismClass` names, plus FrankenSim's `Fast`: a bare one in prose is a crate-level class.
pub const CLASS_NAMES: [&str; 7] = [
    "Exact",
    "Deterministic",
    "DeterministicPerIsa",
    "OneHost",
    "Statistical",
    "Uncontrolled",
    "Fast",
];
/// Operation cells that name the whole crate rather than an operation.
pub const CRATE_WIDE_OPERATIONS: [&str; 10] = [
    "",
    "*",
    "all",
    "all operations",
    "every operation",
    "every public operation",
    "crate",
    "the crate",
    "(crate)",
    "crate-wide",
];

/// One parsed row of a per-operation table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyRow {
    /// 1-based line in `CONTRACT.md`.
    pub line: usize,
    /// The Operation cell.
    pub operation: String,
    /// The five property cells, in [`PROPERTY_COLUMNS`] order (empty when the column is missing).
    pub cells: [String; 5],
}

/// The section as read: per-operation tables (header line, missing columns, rows) and prose lines.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PropertyTable {
    /// `(header line, missing property columns)` per per-operation table.
    pub headers: Vec<(usize, Vec<&'static str>)>,
    /// Every data row of every per-operation table.
    pub rows: Vec<PropertyRow>,
    /// `(line, text)` of each non-table, non-empty line.
    pub prose: Vec<(usize, String)>,
}

/// Read a contract's `## Determinism class` section; `None` when the heading is absent (the heading check reports
/// that).
#[must_use]
pub fn read_table(contract: &str) -> Option<PropertyTable> {
    let (first, body) = det_section(contract)?;
    let mut out = PropertyTable::default();
    let mut cols: Option<(Vec<Option<usize>>, usize)> = None;
    for (i, raw) in body.iter().enumerate() {
        let line = first + i;
        if !raw.starts_with('|') {
            cols = None;
            if !raw.trim().is_empty() {
                out.prose.push((line, raw.trim().to_owned()));
            }
            continue;
        }
        let cells = split_cells(raw);
        if cells.first().is_some_and(|c| c == OPERATION_COLUMN) {
            let idx: Vec<Option<usize>> = PROPERTY_COLUMNS
                .iter()
                .map(|p| cells.iter().position(|c| c == p))
                .collect();
            let missing = PROPERTY_COLUMNS
                .iter()
                .zip(&idx)
                .filter(|(_, i)| i.is_none())
                .map(|(p, _)| *p)
                .collect();
            out.headers.push((line, missing));
            cols = Some((idx, line));
            continue;
        }
        let Some((idx, _)) = &cols else { continue };
        if cells
            .iter()
            .all(|c| c.chars().all(|ch| ch == '-' || ch == ':'))
        {
            continue;
        }
        let cell = |k: usize| {
            idx[k]
                .and_then(|j| cells.get(j).cloned())
                .unwrap_or_default()
        };
        out.rows.push(PropertyRow {
            line,
            operation: cells.first().cloned().unwrap_or_default(),
            cells: [cell(0), cell(1), cell(2), cell(3), cell(4)],
        });
    }
    Some(out)
}

/// The cell's leading run of ASCII letters (backticks and leading space ignored).
#[must_use]
pub fn leading_word(cell: &str) -> String {
    cell.trim_start()
        .trim_start_matches('`')
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .collect()
}

/// The cell's leading token: ASCII letters, digits, `-`, `/` and `_`.
#[must_use]
pub fn leading_token(cell: &str) -> String {
    cell.trim_start()
        .trim_start_matches('`')
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '/' || *c == '_')
        .collect()
}

/// True when `word` occurs in `text` with no identifier byte on either side.
#[must_use]
pub fn mentions(text: &str, word: &str) -> bool {
    let is_ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let bytes = text.as_bytes();
    text.match_indices(word).any(|(at, _)| {
        let before = at.checked_sub(1).map(|i| bytes[i]);
        let after = bytes.get(at + word.len()).copied();
        !before.is_some_and(is_ident) && !after.is_some_and(is_ident)
    })
}

/// A provenance cell whose leading token is no §45.5 provenance (nor a no-bound marker).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownProvenance;

/// The provenance a cell declares: `Ok(None)` for no bound, `Ok(Some(weakest named step))`, or `Err` when its leading
/// token is no provenance.
///
/// # Errors
/// [`UnknownProvenance`] when the leading token names no provenance.
pub fn provenance_of(cell: &str) -> Result<Option<&'static str>, UnknownProvenance> {
    let lead = leading_token(cell);
    if NO_BOUND.contains(&lead.as_str()) {
        return Ok(None);
    }
    if !BOUND_PROVENANCE.contains(&lead.as_str()) {
        return Err(UnknownProvenance);
    }
    Ok(BOUND_PROVENANCE
        .iter()
        .rev()
        .find(|p| mentions(cell, p))
        .copied())
}

fn estimand_ok(cell: &str) -> bool {
    let text = cell.replace('`', "");
    if ESTIMAND_NONE.contains(&leading_word(&text).as_str()) {
        return true;
    }
    let mut parts = text.split(';').map(str::trim);
    let estimand = parts.next().unwrap_or("");
    let (mut conv, mut unc) = ("", "");
    for p in parts {
        if let Some(r) = p.strip_prefix(ESTIMAND_KEYS[0]) {
            conv = r.trim();
        } else if let Some(r) = p.strip_prefix(ESTIMAND_KEYS[1]) {
            unc = r.trim();
        }
    }
    !estimand.trim().is_empty() && !conv.is_empty() && !unc.is_empty()
}

/// A prose line that declares one class for the whole crate.
#[must_use]
pub fn is_crate_level_class_line(line: &str) -> bool {
    let t = line
        .trim()
        .trim_start_matches(['-', '*', ' '])
        .replace(['`', '*'], "");
    let t = t.trim().trim_end_matches('.').trim();
    if CLASS_NAMES.contains(&t) {
        return true;
    }
    let lower = t.to_ascii_lowercase();
    ["class:", "determinism class:", "crate class:"]
        .iter()
        .find_map(|p| lower.strip_prefix(p).map(|_| &t[p.len()..]))
        .is_some_and(|rest| {
            let w = leading_word(rest.trim());
            CLASS_NAMES.contains(&w.as_str())
                || REPLAY_SCOPES.contains(&leading_token(rest.trim()).as_str())
        })
}

fn is_crate_wide(operation: &str, krate: &str) -> bool {
    let t = operation.replace('`', "");
    let t = t.trim().to_ascii_lowercase();
    CRATE_WIDE_OPERATIONS.contains(&t.as_str()) || t == krate || t == krate.replace('-', "_")
}

/// Every finding for one contract's `## Determinism class` section (empty when the heading is absent).
#[must_use]
pub fn check_determinism_section(krate: &str, file: &str, text: &str) -> Vec<ContractFinding> {
    let Some(table) = read_table(text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut push = |rule: ContractRuleKind, detail: String| {
        out.push(cf(rule, krate, file, Some(SECTION), detail));
    };
    if table.headers.is_empty() {
        push(
            ContractRuleKind::DetCrateLevelClass,
            "no per-operation table (`| Operation | Numerical semantics | ... |`): a crate-level single class or no \
             declaration (§45.5, ADR-107)"
                .to_owned(),
        );
    }
    for (line, text) in &table.prose {
        if is_crate_level_class_line(text) {
            push(
                ContractRuleKind::DetCrateLevelClass,
                format!(
                    "line {line}: {text:?} declares one class for the crate; declare each operation's row"
                ),
            );
        }
    }
    for (line, missing) in &table.headers {
        if !missing.is_empty() {
            push(
                ContractRuleKind::DetMissingPropertyColumn,
                format!("line {line}: the per-operation header lacks {missing:?}"),
            );
        }
    }
    for row in &table.rows {
        let at = format!("line {} `{}`", row.line, row.operation);
        if is_crate_wide(&row.operation, krate) {
            push(
                ContractRuleKind::DetCrateLevelClass,
                format!("{at}: the Operation cell names the whole crate, not an operation"),
            );
        }
        let [sem, prov, replay, est, port] = &row.cells;
        let semantics = leading_word(sem);
        let unknown = |col: &str, cell: &str| format!("{at}: {col} {cell:?} is no §45.5 value");
        if !NUMERICAL_SEMANTICS.contains(&semantics.as_str()) {
            push(
                ContractRuleKind::DetUnknownPropertyValue,
                unknown(PROPERTY_COLUMNS[0], sem),
            );
        }
        let provenance = provenance_of(prov);
        if provenance.is_err() {
            push(
                ContractRuleKind::DetUnknownPropertyValue,
                unknown(PROPERTY_COLUMNS[1], prov),
            );
        }
        if !REPLAY_SCOPES.contains(&leading_token(replay).as_str()) {
            push(
                ContractRuleKind::DetUnknownPropertyValue,
                unknown(PROPERTY_COLUMNS[2], replay),
            );
        }
        if !estimand_ok(est) {
            push(
                ContractRuleKind::DetUnknownPropertyValue,
                format!(
                    "{at}: {} {est:?} is neither none nor `<estimand>; convergence: …; uncertainty: …`",
                    PROPERTY_COLUMNS[3]
                ),
            );
        }
        if port.replace('`', "").trim().is_empty() {
            push(
                ContractRuleKind::DetUnknownPropertyValue,
                unknown(PROPERTY_COLUMNS[4], port),
            );
        }
        if semantics == "ExactValue" && mentions(prov, "VerifiedInterval") {
            push(
                ContractRuleKind::DetIntervalExactValue,
                format!(
                    "{at}: an outward-rounded fs-ivl (VerifiedInterval) operation declared ExactValue; declare \
                     CertifiedEnclosure (§45.5 rule 3, PD-483)"
                ),
            );
        }
        let bounded = semantics == "CertifiedEnclosure" || semantics == "BoundedApproximation";
        if bounded && provenance == Ok(None) {
            push(
                ContractRuleKind::DetBoundWithoutProvenance,
                format!("{at}: {semantics} carries a bound and must state its provenance"),
            );
        }
        if semantics == "CertifiedEnclosure"
            && let Ok(Some(weakest)) = provenance
            && !SOUND_PROVENANCE.contains(&weakest)
        {
            push(
                ContractRuleKind::DetEnclosureUnproven,
                format!(
                    "{at}: an enclosure whose weakest step is {weakest}; a measured or differential error never \
                     mints an enclosure certificate (§45.5 rule 5, FCHEM-CLM-BOUND-UNPROVEN)"
                ),
            );
        }
    }
    out
}

/// One §56.0 line for a crate's determinism verdict (`stage` `check-contracts/determinism/<crate>`).
///
/// # Errors
/// A line the `check-log` reader would refuse.
pub fn log_line(
    krate: &str,
    file: &str,
    text: &str,
    findings: &[ContractFinding],
    started: Instant,
) -> Result<String, String> {
    let rows = read_table(text).map_or(0, |t| t.rows.len());
    let first = findings
        .iter()
        .find(|f| f.section.as_deref() == Some(SECTION))
        .map(|f| f.rule.code());
    RunLine::check(
        BEAD,
        format!("check-contracts/determinism/{krate}"),
        started,
    )
    .input(file, digest(text.as_bytes()))
    .outcome(if first.is_none() { "PASS" } else { "FAIL" })
    .extra("rows", rows.to_string())
    .extra(
        "first_finding",
        first.map_or_else(|| "null".to_owned(), jstr),
    )
    .render()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |\n|---|---|---|---|---|---|\n";

    fn contract(body: &str) -> String {
        format!("# c\n\n## Determinism class\n\n{body}\n## Cancellation behavior\n\nnone\n")
    }

    fn rules(body: &str) -> Vec<ContractRuleKind> {
        check_determinism_section("fchem-x", "crates/fchem-x/CONTRACT.md", &contract(body))
            .into_iter()
            .map(|f| f.rule)
            .collect()
    }

    #[test]
    fn a_per_operation_table_parses_and_passes() {
        let body = format!(
            "Per operation (§45.5).\n\n{HEADER}| `add` | `ExactValue` | n/a (exact) | `cross-isa` (fails closed to same-isa until OPEN-SUB-102) | none | x86_64 Linux (rch) |\n\
             | `molar_mass` | CertifiedEnclosure | VerifiedInterval (fs-ivl outward rounding) | same-isa | none | x86_64 Linux (rch) |\n\
             | `mc` | EmpiricalEstimate | none | one-host | mean gel time; convergence: 8 batch means; uncertainty: 95 % interval | x86_64 |\n"
        );
        let t = read_table(&contract(&body)).unwrap();
        assert_eq!(t.headers.len(), 1);
        assert!(t.headers[0].1.is_empty());
        assert_eq!(t.rows.len(), 3);
        assert_eq!(t.rows[1].operation, "`molar_mass`");
        assert_eq!(rules(&body), Vec::new());
        // The template's state: a header and no rows yet.
        assert_eq!(rules(HEADER), Vec::new());
    }

    #[test]
    fn a_crate_level_single_class_is_rejected_in_each_form() {
        // No per-operation table, and a prose line naming one class: two findings.
        assert_eq!(
            rules("Deterministic.\n"),
            [
                ContractRuleKind::DetCrateLevelClass,
                ContractRuleKind::DetCrateLevelClass
            ]
        );
        let with_table = format!(
            "Class: `Exact`\n\n{HEADER}| `a` | ExactValue | n/a | cross-isa | none | x86_64 |\n"
        );
        assert_eq!(rules(&with_table), [ContractRuleKind::DetCrateLevelClass]);
        let crate_row =
            format!("{HEADER}| all operations | ExactValue | n/a | same-isa | none | x86_64 |\n");
        assert_eq!(rules(&crate_row), [ContractRuleKind::DetCrateLevelClass]);
        let named =
            format!("{HEADER}| `fchem_x` | ExactValue | n/a | same-isa | none | x86_64 |\n");
        assert_eq!(rules(&named), [ContractRuleKind::DetCrateLevelClass]);
        // A one-column class table (FrankenSim's crate-level form) has no per-operation header.
        assert_eq!(
            rules("| Class |\n|---|\n| Deterministic |\n"),
            [ContractRuleKind::DetCrateLevelClass]
        );
        // Prose that mentions a class inside a sentence is not a crate-level declaration.
        let prose = format!(
            "Rows follow §45.5; nothing here is Statistical.\n\n{HEADER}| `a` | ExactValue | n/a | same-isa | none | x86_64 |\n"
        );
        assert_eq!(rules(&prose), Vec::new());
    }

    #[test]
    fn a_missing_property_column_is_rejected() {
        let body = "| Operation | Numerical semantics | Bound provenance | Replay scope | Portability |\n|---|---|---|---|---|\n\
                    | `a` | ExactValue | n/a | same-isa | x86_64 |\n";
        let got = rules(body);
        assert!(
            got.contains(&ContractRuleKind::DetMissingPropertyColumn),
            "{got:?}"
        );
        let f = check_determinism_section("fchem-x", "f", &contract(body));
        assert!(f.iter().any(|f| f.detail.contains("Stochastic estimand")));
    }

    #[test]
    fn pd_483_interval_declared_exact_value_is_rejected_and_certified_enclosure_passes() {
        let planted =
            format!("{HEADER}| `m` | ExactValue | VerifiedInterval | same-isa | none | x86_64 |\n");
        assert_eq!(rules(&planted), [ContractRuleKind::DetIntervalExactValue]);
        let via = format!(
            "{HEADER}| `m` | ExactValue | Proof (via `VerifiedInterval` arithmetic) | same-isa | none | x86_64 |\n"
        );
        assert_eq!(rules(&via), [ContractRuleKind::DetIntervalExactValue]);
        let honest = format!(
            "{HEADER}| `m` | CertifiedEnclosure | VerifiedInterval | same-isa | none | x86_64 |\n"
        );
        assert_eq!(rules(&honest), Vec::new());
    }

    #[test]
    fn unknown_values_and_unsound_enclosures_are_rejected() {
        for (cells, rule) in [
            (
                "Exactly | n/a | same-isa | none | x86_64",
                ContractRuleKind::DetUnknownPropertyValue,
            ),
            (
                "ExactValue | Proven | same-isa | none | x86_64",
                ContractRuleKind::DetUnknownPropertyValue,
            ),
            (
                "ExactValue | n/a | as fs-evidence declares | none | x86_64",
                ContractRuleKind::DetUnknownPropertyValue,
            ),
            (
                "ExactValue | n/a | same-isa | mean only | x86_64",
                ContractRuleKind::DetUnknownPropertyValue,
            ),
            (
                "ExactValue | n/a | same-isa | none |  ",
                ContractRuleKind::DetUnknownPropertyValue,
            ),
            (
                "BoundedApproximation | n/a | same-isa | none | x86_64",
                ContractRuleKind::DetBoundWithoutProvenance,
            ),
            (
                "CertifiedEnclosure | EmpiricalBenchmark | same-isa | none | x86_64",
                ContractRuleKind::DetEnclosureUnproven,
            ),
            (
                "CertifiedEnclosure | VerifiedInterval; DifferentialHighPrecision for ln | same-isa | none | x86_64",
                ContractRuleKind::DetEnclosureUnproven,
            ),
        ] {
            let body = format!("{HEADER}| `a` | {cells} |\n");
            assert_eq!(rules(&body), [rule], "{cells}");
        }
        // A deterministic biased operation is a bounded approximation, not an enclosure: rule 5 binds the mint.
        let biased = format!(
            "{HEADER}| `a` | BoundedApproximation | EmpiricalBenchmark | cross-isa (fails closed to same-isa until OPEN-SUB-102) | None | n/a |\n"
        );
        assert_eq!(rules(&biased), Vec::new());
    }

    #[test]
    fn the_wired_check_reports_through_check_contract_text_with_the_rule_codes() {
        let body =
            format!("{HEADER}| `m` | ExactValue | VerifiedInterval | same-isa | none | x86_64 |\n");
        let f = crate::check_contracts::check_contract_text("fchem-x", "f", &contract(&body));
        assert!(
            f.iter()
                .any(|f| f.rule.code() == "PD-483/interval-declared-exact-value"),
            "{f:?}"
        );
        for (rule, code) in [
            (
                ContractRuleKind::DetCrateLevelClass,
                "ADR-107/crate-level-single-class",
            ),
            (
                ContractRuleKind::DetMissingPropertyColumn,
                "ADR-107/missing-property-column",
            ),
            (
                ContractRuleKind::DetUnknownPropertyValue,
                "ADR-107/unknown-property-value",
            ),
            (
                ContractRuleKind::DetBoundWithoutProvenance,
                "ADR-107/bound-without-provenance",
            ),
            (
                ContractRuleKind::DetEnclosureUnproven,
                "G-VV-103/enclosure-without-sound-bound",
            ),
        ] {
            assert_eq!(rule.code(), code);
        }
    }
}
