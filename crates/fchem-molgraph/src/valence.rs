//! Allowed valences as data and the never-repair valence check (plan §13.3; BD-036.02).

use crate::aromaticity;
use crate::graph::{BondOrder, MolGraph, Vertex, parse_element};
use crate::refusal::Refusal;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The built-in table text, compiled into the crate.
pub const VALENCE_TABLE_TEXT: &str = include_str!("valence_table.txt");

/// One table row: an element at one formal charge, its allowed valences and source key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValenceRow {
    pub symbol: String,
    pub atomic_number: u8,
    pub charge: i8,
    pub valences: Vec<u8>,
    pub source: String,
}

/// A parsed allowed-valence table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValenceTable {
    rows: BTreeMap<(u8, i8), ValenceRow>,
    sources: BTreeMap<String, String>,
}

impl ValenceTable {
    /// Parse a table; every row must cite a defined source, and malformed text is an error.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut sources = BTreeMap::new();
        let mut pending = Vec::new();
        for (number, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line.strip_prefix("@source") {
                let rest = rest.trim();
                let (key, citation) = rest.split_once(char::is_whitespace).ok_or_else(|| {
                    format!("line {}: @source needs a key and a citation", number + 1)
                })?;
                let citation = citation.trim();
                if citation.is_empty() {
                    return Err(format!(
                        "line {}: source {key} has an empty citation",
                        number + 1
                    ));
                }
                if sources
                    .insert(key.to_string(), citation.to_string())
                    .is_some()
                {
                    return Err(format!("line {}: source {key} defined twice", number + 1));
                }
                continue;
            }
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() != 4 {
                return Err(format!(
                    "line {}: a row needs SYMBOL CHARGE VALENCES SOURCE (found {} fields)",
                    number + 1,
                    fields.len()
                ));
            }
            pending.push((number + 1, fields[0], fields[1], fields[2], fields[3]));
        }
        let mut rows = BTreeMap::new();
        for (number, symbol, charge, valences, source) in pending {
            let nuclide = parse_element(symbol).map_err(|e| format!("line {number}: {e}"))?;
            let charge: i8 = charge
                .parse()
                .map_err(|_| format!("line {number}: bad charge {charge:?}"))?;
            let mut list = Vec::new();
            for item in valences.split(',') {
                let value: u8 = item
                    .parse()
                    .map_err(|_| format!("line {number}: bad valence {item:?}"))?;
                if list.last().is_some_and(|last| *last >= value) {
                    return Err(format!(
                        "line {number}: valences must be strictly increasing"
                    ));
                }
                list.push(value);
            }
            if !sources.contains_key(source) {
                return Err(format!(
                    "line {number}: row cites undefined source {source:?}"
                ));
            }
            let key = (nuclide.element.atomic_number(), charge);
            let row = ValenceRow {
                symbol: symbol.to_string(),
                atomic_number: key.0,
                charge,
                valences: list,
                source: source.to_string(),
            };
            if rows.insert(key, row).is_some() {
                return Err(format!(
                    "line {number}: duplicate row for {symbol} charge {charge}"
                ));
            }
        }
        if rows.is_empty() {
            return Err("the table has no rows".to_string());
        }
        Ok(Self { rows, sources })
    }

    /// Allowed valences for an element (atomic number) at a formal charge, if a row exists.
    pub fn allowed(&self, atomic_number: u8, charge: i8) -> Option<&[u8]> {
        self.rows
            .get(&(atomic_number, charge))
            .map(|row| row.valences.as_slice())
    }

    pub fn rows(&self) -> impl Iterator<Item = &ValenceRow> {
        self.rows.values()
    }

    pub fn sources(&self) -> &BTreeMap<String, String> {
        &self.sources
    }
}

/// The built-in table. A table that fails to parse makes every check refuse (fail-closed).
pub fn valence_table() -> Result<&'static ValenceTable, String> {
    static TABLE: OnceLock<Result<ValenceTable, String>> = OnceLock::new();
    TABLE
        .get_or_init(|| ValenceTable::parse(VALENCE_TABLE_TEXT))
        .as_ref()
        .map_err(Clone::clone)
}

pub(crate) fn table_or_refusal() -> Result<&'static ValenceTable, Refusal> {
    valence_table().map_err(|error| {
        Refusal::valence(
            None,
            format!("the allowed-valence table failed to load: {error}"),
        )
    })
}

/// Check every atom against the allowed-valence table without changing anything.
///
/// A graph with aromatic bonds is first assigned a Kekulé form by the declared aromaticity
/// model on a copy; an aromatic system with no assignment refuses. On any violation the
/// result is `FCHEM-IO-SMILES-VALENCE` naming the atom, its element, charge, computed
/// valence and allowed set. No hydrogen count, charge or bond order is ever altered.
pub fn check_valence(graph: &MolGraph) -> Result<(), Refusal> {
    if graph
        .bonds()
        .iter()
        .any(|bond| bond.order == BondOrder::Aromatic)
    {
        let kekule = aromaticity::kekulize(graph)?;
        check_kekule(&kekule)
    } else {
        check_kekule(graph)
    }
}

/// Valence check on a graph that has no aromatic bonds.
pub(crate) fn check_kekule(graph: &MolGraph) -> Result<(), Refusal> {
    let table = table_or_refusal()?;
    for (index, vertex) in graph.vertices().iter().enumerate() {
        let Vertex::Atom(atom) = vertex else {
            continue;
        };
        let mut valence = u32::from(atom.hydrogens);
        for &(_, bond) in graph.neighbors(index) {
            let Some(order) = graph.bonds()[bond].order.kekule_valence() else {
                return Err(Refusal::valence(
                    Some(index),
                    format!("atom {index} has an aromatic bond without a Kekulé assignment"),
                ));
            };
            valence += order;
        }
        match table.allowed(atom.atomic_number(), atom.charge) {
            None => {
                return Err(Refusal::valence(
                    Some(index),
                    format!(
                        "atom {index} ({}, charge {:+}) has no allowed-valence row; computed valence {valence}",
                        atom.symbol(),
                        atom.charge
                    ),
                ));
            }
            Some(allowed) if !allowed.iter().any(|v| u32::from(*v) == valence) => {
                return Err(Refusal::valence(
                    Some(index),
                    format!(
                        "atom {index} ({}, charge {:+}) has valence {valence}; allowed {:?}",
                        atom.symbol(),
                        atom.charge,
                        allowed
                    ),
                ));
            }
            Some(_) => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_table_parses_with_a_source_on_every_row() {
        let table = valence_table().expect("built-in table parses");
        for row in table.rows() {
            assert!(
                table.sources().contains_key(&row.source),
                "row {} {} cites missing source",
                row.symbol,
                row.charge
            );
        }
    }

    #[test]
    fn no_row_lists_consecutive_valences() {
        let table = valence_table().unwrap();
        for row in table.rows() {
            for pair in row.valences.windows(2) {
                assert!(
                    pair[1] - pair[0] >= 2,
                    "{} {:+} lists consecutive valences {:?}",
                    row.symbol,
                    row.charge,
                    row.valences
                );
            }
        }
    }

    #[test]
    fn planted_row_without_source_fails_to_parse() {
        let planted = "@source X some citation\nC 0 4\n";
        let error = ValenceTable::parse(planted).unwrap_err();
        assert!(error.contains("SOURCE"), "{error}");
        let undefined = "@source X some citation\nC 0 4 Y\n";
        assert!(
            ValenceTable::parse(undefined)
                .unwrap_err()
                .contains("undefined source")
        );
    }
}
