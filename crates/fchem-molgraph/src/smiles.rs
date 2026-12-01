//! Bounded OpenSMILES subset for acyclic, aliphatic closed-shell graphs.
//!
//! Bare organic atoms acquire their normal valence hydrogens after all bonds
//! have been read. Bracket atoms acquire exactly their declared H count (zero
//! if absent). Explicit hydrogen vertices go through the graph's normalization.
//! Unsupported features always refuse the entire input.

mod write;
pub use write::write;

use crate::{Atom, Bond, BondOrder, MAX_ATOMS, Molecule};
use fchem_elements::{Element, Refusal, RefusalCode, Result};

pub const MAX_SMILES_BYTES: usize = 16 * 1024;

fn syntax(at: usize, message: &str) -> Refusal {
    Refusal::new(
        RefusalCode::SmilesSyntax,
        format!("SMILES byte {at}: {message}"),
        "Supply a single complete SMILES with balanced branches and valid bracket atoms.",
    )
}

fn unsupported(at: usize, feature: &str) -> Refusal {
    Refusal::new(
        RefusalCode::SmilesUnsupported,
        format!("SMILES byte {at}: {feature} is outside the supported acyclic aliphatic subset"),
        "Retain the original structure and use a reader supporting this feature.",
    )
}

/// Parse one complete notation without interpreting a title, whitespace, or query.
pub fn parse(text: &str) -> Result<Molecule> {
    parse_bytes(text.as_bytes())
}

/// Byte-oriented entry point. The grammar accepted here is ASCII.
pub fn parse_bytes(input: &[u8]) -> Result<Molecule> {
    if input.len() > MAX_SMILES_BYTES {
        return Err(syntax(0, "input exceeds the 16 KiB byte limit"));
    }
    let mut reader = Reader { input, at: 0 };
    let mut atoms: Vec<Atom> = Vec::new();
    let mut bonds = Vec::new();
    let mut infer_h = Vec::new();
    let mut bond_sums: Vec<u16> = Vec::new();
    let mut branches = Vec::new();
    let mut previous = None;
    let mut pending_order = None;
    let mut after_atom = false;
    while let Some(token) = reader.peek() {
        let at = reader.at;
        match token {
            b'(' => {
                if !after_atom {
                    return Err(syntax(at, "branch must follow an atom or completed branch"));
                }
                branches.push(previous);
                after_atom = false;
                reader.at += 1;
            }
            b')' => {
                if !after_atom {
                    return Err(syntax(at, "missing atom before closing branch"));
                }
                previous = branches
                    .pop()
                    .ok_or_else(|| syntax(at, "unmatched closing branch"))?;
                reader.at += 1;
            }
            b'.' => {
                if !after_atom {
                    return Err(syntax(at, "missing component before dot"));
                }
                if !branches.is_empty() {
                    return Err(unsupported(at, "disconnection inside a branch"));
                }
                previous = None;
                after_atom = false;
                reader.at += 1;
            }
            b'-' | b'=' | b'#' => {
                if previous.is_none() || pending_order.is_some() {
                    return Err(syntax(at, "misplaced or repeated bond"));
                }
                pending_order = Some(match token {
                    b'=' => (BondOrder::Double, 2),
                    b'#' => (BondOrder::Triple, 3),
                    _ => (BondOrder::Single, 1),
                });
                after_atom = false;
                reader.at += 1;
            }
            b'0'..=b'9' | b'%' => return Err(unsupported(at, "ring closures")),
            b'/' | b'\\' | b'@' => return Err(unsupported(at, "stereochemical notation")),
            b'*' => return Err(unsupported(at, "attachment sites")),
            b':' | b'b' | b'c' | b'n' | b'o' | b'p' | b's' => {
                return Err(unsupported(at, "aromatic notation"));
            }
            _ => {
                let next = atoms.len();
                if next >= MAX_ATOMS {
                    return Err(Refusal::new(
                        RefusalCode::GraphSizeCap,
                        "SMILES exceeds the atom limit before hydrogen normalization",
                        "Supply a structure inside the declared input budget.",
                    ));
                }
                let (atom, implicit) = reader.atom()?;
                let mut sum = 0;
                if let Some(a) = previous {
                    let (order, value) = pending_order.take().unwrap_or((BondOrder::Single, 1));
                    bonds.push(Bond { a, b: next, order });
                    bond_sums[a] += value;
                    sum = value;
                }
                bond_sums.push(sum);
                atoms.push(atom);
                infer_h.push(implicit);
                previous = Some(next);
                after_atom = true;
            }
        }
    }
    if !after_atom || !branches.is_empty() {
        return Err(syntax(
            reader.at,
            "missing atom, trailing bond or unclosed branch",
        ));
    }
    for ((atom, sum), infer) in atoms.iter_mut().zip(bond_sums).zip(infer_h) {
        if infer {
            let valence = Atom::closed_shell_valence(atom.element, atom.charge)?;
            // Over-valent atoms keep all their bonds. Molecule::new refuses them.
            atom.hydrogens = u16::from(valence).saturating_sub(sum) as u8;
        }
    }
    Molecule::new(atoms, bonds)
}

struct Reader<'a> {
    input: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.input.get(self.at).copied()
    }

    fn consume(&mut self, byte: u8) -> bool {
        if self.peek() != Some(byte) {
            return false;
        }
        self.at += 1;
        true
    }

    fn atom(&mut self) -> Result<(Atom, bool)> {
        if self.consume(b'[') {
            return Ok((self.bracket_atom()?, false));
        }
        let start = self.at;
        let symbol = match self.peek() {
            Some(b'C') if self.input[self.at..].starts_with(b"Cl") => "Cl",
            Some(b'B') if self.input[self.at..].starts_with(b"Br") => "Br",
            Some(b'C') => "C",
            Some(b'N') => "N",
            Some(b'O') => "O",
            Some(b'F') => "F",
            Some(b'I') => "I",
            Some(b'B' | b'P' | b'S') => return Err(unsupported(start, "this organic element")),
            _ => return Err(syntax(start, "expected a supported atom")),
        };
        self.at += symbol.len();
        Ok((
            Atom {
                element: Element::parse(symbol)?,
                isotope: None,
                charge: 0,
                hydrogens: 0,
            },
            true,
        ))
    }

    fn bracket_atom(&mut self) -> Result<Atom> {
        let start = self.at;
        let mut isotope = 0u16;
        while let Some(c @ b'0'..=b'9') = self.peek() {
            isotope = isotope
                .checked_mul(10)
                .and_then(|n| n.checked_add(u16::from(c - b'0')))
                .ok_or_else(|| unsupported(start, "isotope mass number above 65535"))?;
            self.at += 1;
        }
        let isotope = if start == self.at {
            None
        } else if isotope == 0 {
            return Err(unsupported(start, "zero isotope labels"));
        } else {
            Some(isotope)
        };
        let symbol_start = self.at;
        match self.peek() {
            Some(b'A'..=b'Z') => self.at += 1,
            Some(b'*') => return Err(unsupported(self.at, "attachment sites")),
            Some(b'a'..=b'z') => return Err(unsupported(self.at, "aromatic bracket atoms")),
            _ => return Err(syntax(self.at, "expected a bracket element symbol")),
        }
        if matches!(self.peek(), Some(b'a'..=b'z')) {
            self.at += 1;
        }
        let symbol = std::str::from_utf8(&self.input[symbol_start..self.at])
            .map_err(|_| syntax(symbol_start, "invalid element symbol"))?;
        let element =
            Element::parse(symbol).map_err(|_| syntax(symbol_start, "unknown element symbol"))?;
        if self.peek() == Some(b'@') {
            return Err(unsupported(self.at, "atom stereochemistry"));
        }
        let hydrogens = if self.consume(b'H') {
            if symbol == "H" {
                return Err(syntax(
                    self.at - 1,
                    "a hydrogen vertex cannot carry a bracket H count",
                ));
            }
            if let Some(value @ b'0'..=b'9') = self.peek() {
                self.at += 1;
                value - b'0'
            } else {
                1
            }
        } else {
            0
        };
        let mut charge = 0;
        if let Some(sign @ (b'+' | b'-')) = self.peek() {
            self.at += 1;
            let magnitude = if self.consume(sign) {
                2
            } else if let Some(first @ b'0'..=b'9') = self.peek() {
                self.at += 1;
                let mut magnitude = first - b'0';
                if let Some(second @ b'0'..=b'9') = self.peek() {
                    self.at += 1;
                    magnitude = magnitude * 10 + second - b'0';
                }
                if !(1..=15).contains(&magnitude) {
                    return Err(unsupported(
                        self.at,
                        "charge magnitude outside 1 through 15",
                    ));
                }
                magnitude as i8
            } else {
                1
            };
            charge = if sign == b'+' { magnitude } else { -magnitude };
        }
        if self.peek() == Some(b':') {
            return Err(unsupported(self.at, "atom classes"));
        }
        if !self.consume(b']') {
            return Err(syntax(
                self.at,
                "unexpected bracket field or missing closing bracket",
            ));
        }
        Ok(Atom {
            element,
            isotope,
            charge,
            hydrogens,
        })
    }
}
