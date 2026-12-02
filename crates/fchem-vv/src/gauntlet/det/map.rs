//! The CG5-01 map's declaration arms (BD-604.06; plan §45.1, §45.5; ADR-107; PD-483; G-VV-103).
//!
//! CG5-01 maps each operation row to its owners' ceilings ([`super::cg5_01`]). This is the map's typed front: a
//! contract that declares one class for the whole crate has no per-operation row to map and is rejected, and every
//! per-operation row is typed by the §45.5 reader the caller supplies. fchem-vv takes no `fchem-elements` dependency
//! (§44.2 row 26: exactly six normal `fchem-*` dependencies), so the typed reader (`fchem-elements`'
//! `OperationProperties::from_cells`, BD-604.01) is a parameter; the gate test passes it in (`tests/g_vv_103.rs`). A
//! typer error is the row's refusal, kept by its slug (PD-483 is `properties/pd-483-interval-declared-exact-value`).
//!
//! A crate-level single class is: a section with no per-operation header (`| Operation | … |` naming the five
//! property columns); a row whose Operation cell names the whole crate (`*`, `all operations`, `crate`, the crate's
//! name); or a prose line that is one §45.1 class name, or `Class:` / `Determinism class:` / `Crate class:` and one.
//! `cargo xtask check-contracts` refuses the same three forms (BD-604.03); this is the gauntlet's own reading, over the
//! cells [`super::rows::split_cells`] splits.
//!
//! What green does NOT prove: that a typed row is true of its code (CG5-02 replays, CG5-03 lints, BD-604.04 tests fs-ivl
//! soundness), or that the owners' ceilings hold (the ceiling arm of [`super::cg5_01`]).

use std::fmt;

use super::rows::split_cells;

/// The five §45.5 property columns a per-operation header names.
pub const PROPERTY_COLUMNS: [&str; 5] = [
    "Numerical semantics",
    "Bound provenance",
    "Replay scope",
    "Stochastic estimand",
    "Portability",
];

/// The §45.1 class names (and FrankenSim's `Fast`): one of them alone in prose declares a class for the crate.
pub const CLASS_NAMES: [&str; 7] = [
    "Exact",
    "Deterministic",
    "DeterministicPerIsa",
    "OneHost",
    "Statistical",
    "Uncontrolled",
    "Fast",
];

/// Operation cells that name the whole crate.
pub const CRATE_WIDE: [&str; 9] = [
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

/// One per-operation row: its line, Operation cell and five property cells (in [`PROPERTY_COLUMNS`] order).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyRow {
    /// 1-based line in `CONTRACT.md`.
    pub line: usize,
    /// The Operation cell.
    pub operation: String,
    /// The property cells.
    pub cells: [String; 5],
}

/// Why the map rejects a contract or a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapFinding {
    /// One class for the whole crate (no per-operation header, a crate-wide Operation cell, or a one-class line).
    CrateLevelClass {
        /// 1-based line (the heading's when there is no table).
        line: usize,
        /// What was read.
        text: String,
    },
    /// A per-operation header without every property column.
    MissingPropertyColumn {
        /// 1-based line.
        line: usize,
        /// The absent columns.
        missing: Vec<&'static str>,
    },
    /// The typed reader refused the row.
    Refused {
        /// 1-based line.
        line: usize,
        /// The Operation cell.
        operation: String,
        /// The reader's refusal slug.
        slug: String,
    },
}

impl MapFinding {
    /// A stable kebab-case name for log stages.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::CrateLevelClass { .. } => "crate-level-class",
            Self::MissingPropertyColumn { .. } => "missing-property-column",
            Self::Refused { .. } => "refused",
        }
    }
}

impl fmt::Display for MapFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CrateLevelClass { line, text } => {
                write!(
                    f,
                    "line {line}: one class for the crate ({text:?}); declare each operation's row"
                )
            }
            Self::MissingPropertyColumn { line, missing } => {
                write!(f, "line {line}: the per-operation header lacks {missing:?}")
            }
            Self::Refused {
                line,
                operation,
                slug,
            } => write!(f, "line {line} {operation}: {slug}"),
        }
    }
}

fn is_class_line(text: &str) -> bool {
    let t = text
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
        .find_map(|p| lower.strip_prefix(p).map(|_| t[p.len()..].trim()))
        .is_some_and(|rest| {
            let word: String = rest.chars().take_while(char::is_ascii_alphabetic).collect();
            CLASS_NAMES.contains(&word.as_str())
        })
}

fn is_crate_wide(operation: &str, krate: &str) -> bool {
    let t = operation.replace('`', "").trim().to_ascii_lowercase();
    t.is_empty() || CRATE_WIDE.contains(&t.as_str()) || t == krate || t == krate.replace('-', "_")
}

/// Read the section structurally: its per-operation rows and its crate-level and missing-column findings. A contract
/// without the `## Determinism class` heading has neither (the heading check is `check-contracts`').
#[must_use]
pub fn read(krate: &str, contract: &str) -> (Vec<PropertyRow>, Vec<MapFinding>) {
    let lines: Vec<&str> = contract.lines().collect();
    let Some(head) = lines
        .iter()
        .position(|l| l.trim_end() == "## Determinism class")
    else {
        return (Vec::new(), Vec::new());
    };
    let (mut rows, mut findings) = (Vec::new(), Vec::new());
    let mut cols: Option<Vec<Option<usize>>> = None;
    let mut headers = 0;
    for (i, l) in lines.iter().enumerate().skip(head + 1) {
        if l.starts_with("## ") {
            break;
        }
        let line = i + 1;
        if !l.starts_with('|') {
            cols = None;
            if is_class_line(l) {
                findings.push(MapFinding::CrateLevelClass {
                    line,
                    text: l.trim().to_owned(),
                });
            }
            continue;
        }
        let cells = split_cells(l);
        if cells.first().is_some_and(|c| c == "Operation") {
            headers += 1;
            let idx: Vec<Option<usize>> = PROPERTY_COLUMNS
                .iter()
                .map(|p| cells.iter().position(|c| c == p))
                .collect();
            let missing: Vec<&'static str> = PROPERTY_COLUMNS
                .iter()
                .zip(&idx)
                .filter(|(_, j)| j.is_none())
                .map(|(p, _)| *p)
                .collect();
            if !missing.is_empty() {
                findings.push(MapFinding::MissingPropertyColumn { line, missing });
            }
            cols = Some(idx);
            continue;
        }
        let Some(idx) = &cols else { continue };
        if cells
            .iter()
            .all(|c| c.chars().all(|ch| ch == '-' || ch == ':'))
        {
            continue;
        }
        let operation = cells.first().cloned().unwrap_or_default();
        if is_crate_wide(&operation, krate) {
            findings.push(MapFinding::CrateLevelClass {
                line,
                text: operation.clone(),
            });
        }
        let cell = |k: usize| {
            idx[k]
                .and_then(|j| cells.get(j).cloned())
                .unwrap_or_default()
        };
        rows.push(PropertyRow {
            line,
            operation,
            cells: [cell(0), cell(1), cell(2), cell(3), cell(4)],
        });
    }
    if headers == 0 {
        findings.insert(
            0,
            MapFinding::CrateLevelClass {
                line: head + 1,
                text: "no per-operation table".to_owned(),
            },
        );
    }
    (rows, findings)
}

/// Map a contract's rows through `typer` (the §45.5 typed reader). `Ok` holds every row with its typed properties;
/// `Err` every finding (structural first, then each row the reader refused, in table order).
///
/// # Errors
/// A crate-level single class, a missing property column, or a row the reader refuses.
pub fn map<T>(
    krate: &str,
    contract: &str,
    typer: impl Fn(&[String; 5]) -> Result<T, String>,
) -> Result<Vec<(PropertyRow, T)>, Vec<MapFinding>> {
    let (rows, mut findings) = read(krate, contract);
    let mut typed = Vec::new();
    for row in rows {
        match typer(&row.cells) {
            Ok(t) => typed.push((row, t)),
            Err(slug) => findings.push(MapFinding::Refused {
                line: row.line,
                operation: row.operation.clone(),
                slug,
            }),
        }
    }
    if findings.is_empty() {
        Ok(typed)
    } else {
        Err(findings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |\n|---|---|---|---|---|---|\n";

    fn contract(body: &str) -> String {
        format!("# c\n\n## Determinism class\n\n{body}\n## Cancellation behavior\n\nnone\n")
    }

    fn kinds(body: &str) -> Vec<&'static str> {
        match map("fchem-x", &contract(body), |c| {
            Ok::<_, String>(c[0].clone())
        }) {
            Ok(_) => Vec::new(),
            Err(f) => f.iter().map(MapFinding::kind).collect(),
        }
    }

    #[test]
    fn per_operation_rows_map_and_each_crate_level_form_is_rejected() {
        let rows = format!("{HEADER}| `a` | ExactValue | n/a | same-isa | none | x86_64 |\n");
        assert_eq!(kinds(&rows), Vec::<&str>::new());
        assert_eq!(
            kinds("Deterministic.\n"),
            ["crate-level-class", "crate-level-class"]
        );
        assert_eq!(
            kinds(&format!("Class: `Exact`\n\n{rows}")),
            ["crate-level-class"]
        );
        assert_eq!(
            kinds(&format!(
                "{HEADER}| all operations | ExactValue | n/a | same-isa | none | x86_64 |\n"
            )),
            ["crate-level-class"]
        );
        assert_eq!(
            kinds(
                "| Operation | Numerical semantics | Replay scope |\n|---|---|---|\n| `a` | ExactValue | same-isa |\n"
            ),
            ["missing-property-column"]
        );
        let refused = map("fchem-x", &contract(&rows), |_| {
            Err::<(), _>("properties/x".to_owned())
        });
        assert_eq!(refused.unwrap_err()[0].kind(), "refused");
    }
}
