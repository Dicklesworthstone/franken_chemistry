//! Bounded OpenSMILES subset for aliphatic closed-shell, fixed-bond graphs.
//!
//! Bare organic atoms acquire their normal valence hydrogens after all bonds
//! have been read. Bracket atoms acquire exactly their declared H count (zero
//! if absent). Explicit hydrogen vertices go through the graph's normalization.
//! Unsupported features always refuse the entire input.

mod write;
pub use write::{write, write_repeat_unit};

use crate::{Atom, AttachmentSite, Bond, BondOrder, MAX_ATOMS, Molecule, RepeatUnit};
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
        format!("SMILES byte {at}: {feature} is outside the supported fixed-bond aliphatic subset"),
        "Retain the original structure and use a reader supporting this feature.",
    )
}

/// Parse one complete notation without interpreting a title, whitespace, or query.
pub fn parse(text: &str) -> Result<Molecule> {
    parse_bytes(text.as_bytes())
}

/// Byte-oriented entry point. The grammar accepted here is ASCII.
pub fn parse_bytes(input: &[u8]) -> Result<Molecule> {
    let graph = read_graph(input, false)?;
    Molecule::new(graph.atoms, graph.bonds)
}

/// Read a PSMILES repeat unit with anonymous terminal single-bonded `*`
/// or `[*]` attachment sites. The caller explicitly requests this semantics.
pub fn parse_repeat_unit(input: &str) -> Result<RepeatUnit> {
    let graph = read_graph(input.as_bytes(), true)?;
    RepeatUnit::new(graph.atoms, graph.bonds, graph.sites)
}

struct ParsedGraph {
    atoms: Vec<Atom>,
    bonds: Vec<Bond>,
    sites: Vec<AttachmentSite>,
}

type EnteredBond = (BondOrder, u16);
type OpenRing = (usize, Option<EnteredBond>);

fn read_graph(input: &[u8], allow_sites: bool) -> Result<ParsedGraph> {
    if input.len() > MAX_SMILES_BYTES {
        return Err(syntax(0, "input exceeds the 16 KiB byte limit"));
    }
    let mut reader = Reader { input, at: 0 };
    let mut vertices = Vec::new();
    let mut bonds = Vec::new();
    let mut infer_h = Vec::new();
    let mut bond_sums: Vec<u16> = Vec::new();
    let mut branches = Vec::new();
    let mut previous = None;
    let mut pending_order = None;
    let mut after_atom = false;
    let mut ring_allowed = false;
    let mut rings: [Option<OpenRing>; 100] = [None; 100];
    while let Some(token) = reader.peek() {
        let at = reader.at;
        match token {
            b'(' => {
                if !after_atom {
                    return Err(syntax(at, "branch must follow an atom or completed branch"));
                }
                branches.push(previous);
                after_atom = false;
                ring_allowed = false;
                reader.at += 1;
            }
            b')' => {
                if !after_atom {
                    return Err(syntax(at, "missing atom before closing branch"));
                }
                previous = branches
                    .pop()
                    .ok_or_else(|| syntax(at, "unmatched closing branch"))?;
                ring_allowed = true;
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
                ring_allowed = false;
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
            b'0'..=b'9' | b'%' => {
                let atom = previous.ok_or_else(|| syntax(at, "ring label requires an atom"))?;
                if !ring_allowed || (!after_atom && pending_order.is_none()) {
                    return Err(syntax(at, "misplaced ring label"));
                }
                let label = reader.ring_label()?;
                let declared = pending_order.take();
                if let Some((other, opened)) = rings[label].take() {
                    if atom == other {
                        return Err(syntax(at, "ring closure cannot connect an atom to itself"));
                    }
                    if opened.is_some() && declared.is_some() && opened != declared {
                        return Err(syntax(at, "ring closure bond orders disagree"));
                    }
                    let (order, value) = declared.or(opened).unwrap_or((BondOrder::Single, 1));
                    bonds.push(Bond {
                        a: other,
                        b: atom,
                        order,
                    });
                    bond_sums[other] += value;
                    bond_sums[atom] += value;
                } else {
                    rings[label] = Some((atom, declared));
                }
                after_atom = true;
            }
            b'/' | b'\\' | b'@' => return Err(unsupported(at, "stereochemical notation")),
            b'*' if !allow_sites => return Err(unsupported(at, "attachment sites")),
            b':' | b'b' | b'c' | b'n' | b'o' | b'p' | b's' => {
                return Err(unsupported(at, "aromatic notation"));
            }
            _ => {
                let next = vertices.len();
                if next >= MAX_ATOMS {
                    return Err(Refusal::new(
                        RefusalCode::GraphSizeCap,
                        "SMILES exceeds the atom limit before hydrogen normalization",
                        "Supply a structure inside the declared input budget.",
                    ));
                }
                let (atom, implicit) = if allow_sites && reader.consume(b'*') {
                    (None, false)
                } else if allow_sites && input[reader.at..].starts_with(b"[*]") {
                    reader.at += 3;
                    (None, false)
                } else {
                    let (atom, implicit) = reader.atom()?;
                    (Some(atom), implicit)
                };
                let mut sum = 0;
                if let Some(a) = previous {
                    let (order, value) = pending_order.take().unwrap_or((BondOrder::Single, 1));
                    bonds.push(Bond { a, b: next, order });
                    bond_sums[a] += value;
                    sum = value;
                }
                bond_sums.push(sum);
                vertices.push(atom);
                infer_h.push(implicit);
                previous = Some(next);
                after_atom = true;
                ring_allowed = true;
            }
        }
    }
    if !after_atom || !branches.is_empty() {
        return Err(syntax(
            reader.at,
            "missing atom, trailing bond or unclosed branch",
        ));
    }
    if rings.iter().any(Option::is_some) {
        return Err(syntax(reader.at, "unclosed ring label"));
    }
    let mut atoms = Vec::with_capacity(vertices.len());
    let mut real_indices = Vec::with_capacity(vertices.len());
    for ((vertex, sum), infer) in vertices.into_iter().zip(bond_sums).zip(infer_h) {
        if let Some(mut atom) = vertex {
            if infer {
                let valence = Atom::closed_shell_valence(atom.element, atom.charge)?;
                // Preserve excess bonds for the graph's valence refusal.
                atom.hydrogens = u16::from(valence).saturating_sub(sum) as u8;
            }
            real_indices.push(Some(atoms.len()));
            atoms.push(atom);
        } else {
            if sum != 1 {
                return Err(Refusal::new(
                    RefusalCode::SmilesUnsupported,
                    "a repeat-unit attachment site needs exactly one single bond",
                    "Declare each anonymous site as a terminal single bond to one real atom.",
                ));
            }
            real_indices.push(None);
        }
    }
    let mut real_bonds = Vec::with_capacity(bonds.len());
    let mut sites = Vec::new();
    for bond in bonds {
        match (real_indices[bond.a], real_indices[bond.b]) {
            (Some(a), Some(b)) => real_bonds.push(Bond {
                a,
                b,
                order: bond.order,
            }),
            (None, Some(atom)) | (Some(atom), None) => sites.push(AttachmentSite { atom }),
            (None, None) => {
                return Err(Refusal::new(
                    RefusalCode::SmilesUnsupported,
                    "bond between two attachment sites",
                    "Attach each site to a real repeat-unit atom.",
                ));
            }
        }
    }
    Ok(ParsedGraph {
        atoms,
        bonds: real_bonds,
        sites,
    })
}

struct Reader<'a> {
    input: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn ring_label(&mut self) -> Result<usize> {
        let at = self.at;
        if self.consume(b'%') {
            let digits = self
                .input
                .get(self.at..self.at + 2)
                .filter(|digits| digits.iter().all(u8::is_ascii_digit))
                .ok_or_else(|| syntax(at, "a percent ring label requires exactly two digits"))?;
            self.at += 2;
            Ok(usize::from(digits[0] - b'0') * 10 + usize::from(digits[1] - b'0'))
        } else {
            let value = self.input[self.at] - b'0';
            self.at += 1;
            Ok(usize::from(value))
        }
    }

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
