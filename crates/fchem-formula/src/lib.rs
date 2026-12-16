//! Bounded, exact chemical formula parsing (plan §13.2).
//!
//! Formula identities preserve isotope labels and net charge. They contain no
//! atomic masses and confer no claim about physical existence or feasibility.
//! Charges are sign-first: `SO4-2`, not guessed from the count in `SO42-`.

#![forbid(unsafe_code)]

pub mod conservation;
pub mod matrix;
pub mod stoichiometry;

pub use fchem_elements::{
    Element, Refusal as FormulaRefusal, RefusalCode as FormulaRefusalCode, Result as FormulaResult,
};
pub use stoichiometry::{
    BalancedReaction, BalancedTerm, MAX_BALANCE_CELLS, MAX_BALANCE_OPERATIONS, MAX_BALANCE_SPECIES,
    balance_reaction,
};

use fchem_elements::molar_mass::ElementCounts;
use fchem_elements::{Refusal, RefusalCode, Result};
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

/// Both submitted and canonical formula encodings must fit this byte limit.
pub const MAX_FORMULA_BYTES: usize = 16_384;
/// Maximum number of simultaneously open parentheses or group brackets.
pub const MAX_GROUP_DEPTH: usize = 64;

/// An elemental identity and an optional syntactic isotope mass-number label.
///
/// A label does not assert the existence of that nuclide or a known isotope mass.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Atom {
    pub element: Element,
    pub isotope: Option<u16>,
}

/// A fully parsed composition, ordered by atomic number then isotope label.
///
/// Unlabelled atoms sort before labelled atoms of the same element. This is a
/// composition representation, not a molecular graph or a record of adduct bonds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Formula {
    atoms: BTreeMap<Atom, i128>,
    charge: i128,
}

impl Formula {
    /// Parse the full input or return a typed refusal; no partial result escapes.
    pub fn parse(input: &str) -> Result<Self> {
        if input.is_empty() || input.len() > MAX_FORMULA_BYTES {
            return Err(syntax(
                0,
                "formula is empty or exceeds the 16 KiB input limit",
            ));
        }
        let mut parser = Parser {
            input: input.as_bytes(),
            position: 0,
        };
        let mut result = parser.part()?;
        let mut charges = vec![result.charge];
        while parser.position < parser.input.len() {
            if !parser.consume_dot() {
                return Err(syntax(
                    parser.position,
                    "expected a middle-dot adduct separator or end of formula",
                ));
            }
            let multiplier = parser.count()?;
            let part = parser.part()?;
            merge(&mut result.atoms, part.atoms, multiplier)?;
            let part_charge = part.charge.checked_mul(multiplier).ok_or_else(overflow)?;
            charges.push(part_charge);
        }
        result.charge = sum_charges(&charges)?;
        // A compact group can expand into many long counts. Check the canonical
        // encoding too so every accepted value can round-trip under these limits.
        if result.canonical().len() > MAX_FORMULA_BYTES {
            return Err(syntax(
                0,
                "expanded canonical formula exceeds the 16 KiB limit",
            ));
        }
        Ok(result)
    }

    /// Byte-input entry point: invalid UTF-8 is a refusal, never a panic.
    pub fn parse_bytes(input: &[u8]) -> Result<Self> {
        if input.len() > MAX_FORMULA_BYTES {
            return Err(syntax(0, "formula exceeds the 16 KiB input limit"));
        }
        let input = std::str::from_utf8(input)
            .map_err(|error| syntax(error.valid_up_to(), "formula is not valid UTF-8"))?;
        Self::parse(input)
    }

    /// Build a composition from validated positive atom counts and net charge.
    pub fn from_counts(atoms: BTreeMap<Atom, i128>, charge: i128) -> Result<Self> {
        if atoms.is_empty() || atoms.values().any(|count| *count <= 0) {
            return Err(syntax(
                0,
                "formula composition must have at least one atom and strictly positive counts",
            ));
        }
        if atoms.keys().any(|atom| atom.isotope == Some(0)) {
            return Err(syntax(0, "isotope mass numbers must be positive integers"));
        }
        let result = Self { atoms, charge };
        if result.canonical().len() > MAX_FORMULA_BYTES {
            return Err(syntax(
                0,
                "expanded canonical formula exceeds the 16 KiB limit",
            ));
        }
        Ok(result)
    }

    pub fn atoms(&self) -> &BTreeMap<Atom, i128> {
        &self.atoms
    }

    pub const fn charge(&self) -> i128 {
        self.charge
    }

    /// Canonical grammar-valid composition string, with no implied bond graph.
    ///
    /// Ordering is atomic number, then isotope (`None` first). Adduct parts and
    /// groups are flattened; charge is a final sign followed by its magnitude.
    pub fn canonical(&self) -> String {
        let mut output = String::new();
        for (atom, count) in &self.atoms {
            if let Some(isotope) = atom.isotope {
                output.push('[');
                output.push_str(&isotope.to_string());
                output.push(']');
            }
            output.push_str(atom.element.symbol());
            if *count != 1 {
                output.push_str(&count.to_string());
            }
        }
        if self.charge != 0 {
            output.push(if self.charge > 0 { '+' } else { '-' });
            let magnitude = self.charge.unsigned_abs();
            if magnitude != 1 {
                output.push_str(&magnitude.to_string());
            }
        }
        output
    }

    /// Element counts for `fchem_elements::molar_mass` (the BD-032 interval molar mass over exact counts).
    ///
    /// Refuses an isotope-labelled atom (`FCHEM-ID-UNKNOWN-ELEMENT`: a standard atomic weight does not apply to a
    /// labelled nuclide; isotope masses are BD-551's) and a charged formula (`FCHEM-ID-COMPOSITION-UNCLOSED`: an ion's
    /// molar mass needs the electron-mass term, about 5.5e-4 g/mol per charge, wider than many atomic-weight
    /// intervals, which these counts cannot carry). The label and the charge are never dropped to obtain counts.
    pub fn neutral_element_counts(&self) -> Result<ElementCounts> {
        if self.charge != 0 {
            return Err(Refusal::new(
                RefusalCode::CompositionUnclosed,
                format!("{self} is charged; element counts alone cannot state an ion's molar mass"),
                "Use the neutral formula, or add the electron-mass term explicitly outside this bridge.",
            ));
        }
        let mut counts = ElementCounts::new();
        for (atom, count) in &self.atoms {
            if let Some(mass_number) = atom.isotope {
                return Err(Refusal::new(
                    RefusalCode::UnknownElement,
                    format!(
                        "[{mass_number}]{} has no standard atomic weight; isotope-specific masses are not in the pinned pack",
                        atom.element
                    ),
                    "Use an unlabelled formula for material of natural isotopic composition, or the nuclide-mass table when it lands (BD-551); never drop the label.",
                ));
            }
            // Unlabelled atoms have one key per element, so no two entries merge here.
            counts.insert(atom.element, *count);
        }
        Ok(counts)
    }
}

impl FromStr for Formula {
    type Err = Refusal;

    fn from_str(input: &str) -> Result<Self> {
        Self::parse(input)
    }
}

impl fmt::Display for Formula {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.canonical())
    }
}

struct Parser<'a> {
    input: &'a [u8],
    position: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.input.get(self.position).copied()
    }

    fn consume_dot(&mut self) -> bool {
        if self.input[self.position..].starts_with("·".as_bytes()) {
            self.position += "·".len();
            true
        } else {
            false
        }
    }

    fn part(&mut self) -> Result<Formula> {
        let atoms = self.groups(None, 0)?;
        let charge = if matches!(self.peek(), Some(b'+' | b'-')) {
            let negative = self.peek() == Some(b'-');
            self.position += 1;
            let magnitude = if self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                self.number(if negative {
                    i128::MAX as u128 + 1
                } else {
                    i128::MAX as u128
                })?
            } else {
                1
            };
            if negative && magnitude == i128::MAX as u128 + 1 {
                i128::MIN
            } else {
                let magnitude = magnitude as i128;
                if negative { -magnitude } else { magnitude }
            }
        } else {
            0
        };
        Ok(Formula { atoms, charge })
    }

    fn groups(&mut self, closing: Option<u8>, depth: usize) -> Result<BTreeMap<Atom, i128>> {
        let start = self.position;
        let mut atoms = BTreeMap::new();
        loop {
            match self.peek() {
                Some(byte) if Some(byte) == closing => {
                    if self.position == start {
                        return Err(syntax(self.position, "empty groups are not formulas"));
                    }
                    self.position += 1;
                    return Ok(atoms);
                }
                Some(b'(' | b'[') if !self.is_isotope_prefix() => {
                    if depth >= MAX_GROUP_DEPTH {
                        return Err(syntax(
                            self.position,
                            "formula exceeds the 64-level grouping limit",
                        ));
                    }
                    let expected = if self.peek() == Some(b'(') {
                        b')'
                    } else {
                        b']'
                    };
                    self.position += 1;
                    let group = self.groups(Some(expected), depth + 1)?;
                    let multiplier = self.count()?;
                    merge(&mut atoms, group, multiplier)?;
                }
                Some(b'A'..=b'Z') => {
                    let atom = self.atom(None)?;
                    let count = self.count()?;
                    add_atom(&mut atoms, atom, count)?;
                }
                Some(b'[') if self.is_isotope_prefix() => {
                    self.position += 1;
                    let isotope = self.number(u16::MAX.into())?;
                    if isotope == 0 || self.peek() != Some(b']') {
                        return Err(syntax(
                            self.position,
                            "isotope labels require a positive mass number followed by ]",
                        ));
                    }
                    self.position += 1;
                    let atom = self.atom(Some(isotope as u16))?;
                    let count = self.count()?;
                    add_atom(&mut atoms, atom, count)?;
                }
                _ => {
                    if closing.is_some() {
                        return Err(syntax(
                            self.position,
                            "unclosed or mismatched group; charges and adduct dots belong outside groups",
                        ));
                    }
                    if atoms.is_empty() {
                        return Err(syntax(
                            self.position,
                            "expected an element or a nonempty group",
                        ));
                    }
                    return Ok(atoms);
                }
            }
        }
    }

    fn is_isotope_prefix(&self) -> bool {
        self.peek() == Some(b'[')
            && self
                .input
                .get(self.position + 1)
                .is_some_and(u8::is_ascii_digit)
    }

    fn atom(&mut self, isotope: Option<u16>) -> Result<Atom> {
        if !self.peek().is_some_and(|byte| byte.is_ascii_uppercase()) {
            return Err(syntax(
                self.position,
                "expected a case-sensitive element symbol after isotope label",
            ));
        }
        let start = self.position;
        self.position += 1;
        while self.peek().is_some_and(|byte| byte.is_ascii_lowercase()) {
            self.position += 1;
        }
        // The loop admits ASCII bytes only, so this conversion cannot fail; keep
        // the fallible path to avoid a panic even if the grammar changes later.
        let symbol = std::str::from_utf8(&self.input[start..self.position])
            .map_err(|_| syntax(start, "element symbol must be ASCII"))?;
        Ok(Atom {
            element: Element::parse(symbol)?,
            isotope,
        })
    }

    fn count(&mut self) -> Result<i128> {
        if !self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            return Ok(1);
        }
        // `C02` is most often CO2 mistyped; reading it as two carbons would answer a question nobody asked.
        // Found by the FW-58.03 differential check against fchem-xcheck, which refuses it.
        let start = self.position;
        if self.peek() == Some(b'0') && self.input.get(start + 1).is_some_and(u8::is_ascii_digit) {
            return Err(syntax(start, "atom and group counts must not start with a zero"));
        }
        let count = self.number(i128::MAX as u128)?;
        if count == 0 {
            return Err(syntax(
                self.position,
                "atom and group counts must be positive integers",
            ));
        }
        Ok(count as i128)
    }

    fn number(&mut self, maximum: u128) -> Result<u128> {
        let mut value = 0_u128;
        let start = self.position;
        while let Some(byte @ b'0'..=b'9') = self.peek() {
            value = value
                .checked_mul(10)
                .and_then(|value| value.checked_add(u128::from(byte - b'0')))
                .filter(|value| *value <= maximum)
                .ok_or_else(overflow)?;
            self.position += 1;
        }
        if self.position == start {
            return Err(syntax(start, "expected decimal digits"));
        }
        Ok(value)
    }
}

fn add_atom(atoms: &mut BTreeMap<Atom, i128>, atom: Atom, count: i128) -> Result<()> {
    let existing = atoms.entry(atom).or_insert(0);
    *existing = existing.checked_add(count).ok_or_else(overflow)?;
    Ok(())
}

fn merge(
    destination: &mut BTreeMap<Atom, i128>,
    source: BTreeMap<Atom, i128>,
    multiplier: i128,
) -> Result<()> {
    for (atom, count) in source {
        add_atom(
            destination,
            atom,
            count.checked_mul(multiplier).ok_or_else(overflow)?,
        )?;
    }
    Ok(())
}

/// Cancel opposite signs before adding same-sign residues. A representable net
/// charge must not overflow merely because adduct parts were reordered.
fn sum_charges(charges: &[i128]) -> Result<i128> {
    let mut positives: Vec<u128> = charges
        .iter()
        .filter(|charge| **charge > 0)
        .map(|charge| charge.unsigned_abs())
        .collect();
    let mut negatives: Vec<u128> = charges
        .iter()
        .filter(|charge| **charge < 0)
        .map(|charge| charge.unsigned_abs())
        .collect();
    let (mut positive, mut negative) = (0, 0);
    while positive < positives.len() && negative < negatives.len() {
        let cancelled = positives[positive].min(negatives[negative]);
        positives[positive] -= cancelled;
        negatives[negative] -= cancelled;
        if positives[positive] == 0 {
            positive += 1;
        }
        if negatives[negative] == 0 {
            negative += 1;
        }
    }
    let is_negative = negative < negatives.len();
    let remainder = if is_negative {
        &negatives[negative..]
    } else {
        &positives[positive..]
    };
    let magnitude = remainder.iter().try_fold(0_u128, |sum, value| {
        sum.checked_add(*value).ok_or_else(overflow)
    })?;
    if is_negative && magnitude == i128::MAX as u128 + 1 {
        return Ok(i128::MIN);
    }
    let value = i128::try_from(magnitude).map_err(|_| overflow())?;
    Ok(if is_negative { -value } else { value })
}

fn syntax(position: usize, reason: &str) -> Refusal {
    Refusal::new(
        RefusalCode::FormulaSyntax,
        format!("formula byte {position}: {reason}"),
        "Supply a complete formula using positive integer counts, matched groups, explicit isotopes and sign-first charge (for example SO4-2).",
    )
}

fn overflow() -> Refusal {
    Refusal::new(
        RefusalCode::Overflow,
        "formula integer, label or count arithmetic exceeds its exact representable range",
        "Supply a formula whose atom counts and charge fit i128 and whose isotope labels fit positive u16 values; do not round counts.",
    )
}
