//! The OpenSMILES reader: an iterative state machine with an explicit branch stack, so no
//! input depth can exhaust the call stack.

use super::{Direction, Side, implicit_hydrogens, side_of};
use crate::graph::{
    AtomSpec, BondOrder, Chirality, DoubleBondConfig, DoubleBondSpec, GraphBuilder, GraphError,
    Ligand, MolGraph, TetrahedralSpec, parse_element,
};
use crate::perceive::Molecule;
use crate::refusal::Refusal;
use crate::rings::without_fixed_ring_configurations;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BondSym {
    Single,
    Double,
    Triple,
    Quadruple,
    Aromatic,
    Directional(Direction),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tok {
    Start,
    Atom,
    Bond,
    Dot,
    Open,
    Close,
    Ring,
}

struct AtomRec {
    /// `None` for an attachment site.
    nuclide: Option<crate::graph::Nuclide>,
    aromatic: bool,
    /// Bracket atoms carry an explicit hydrogen count; organic-subset atoms get theirs from
    /// the shared implicit-hydrogen rule after all bonds are read.
    hydrogens: Option<u8>,
    charge: i8,
    chirality: Option<Chirality>,
    offset: usize,
    ligands: Vec<Option<Ligand>>,
}

struct BondRec {
    /// The atom written first.
    first: usize,
    second: usize,
    sym: Option<BondSym>,
    offset: usize,
}

struct RingOpen {
    atom: usize,
    sym: Option<BondSym>,
    slot: usize,
    offset: usize,
}

struct Parser<'a> {
    text: &'a str,
    bytes: &'a [u8],
    end: usize,
    i: usize,
    atoms: Vec<AtomRec>,
    bonds: Vec<BondRec>,
    bond_set: BTreeSet<(usize, usize)>,
    rings: BTreeMap<u16, RingOpen>,
    stack: Vec<(usize, usize)>,
    prev: Option<usize>,
    pending: Option<(BondSym, usize)>,
    dot: bool,
    last: Tok,
    before_bond: Tok,
}

/// Read a SMILES string into a graph without perception: the graph exactly as written,
/// with implicit hydrogens assigned by the OpenSMILES rule. Refuses
/// `FCHEM-IO-SMILES-SYNTAX` or `FCHEM-IO-SMILES-STEREO-AMBIG`; `FCHEM-IO-SMILES-VALENCE`
/// only for aromatic-bond misuse visible without perception.
pub fn parse_smiles(text: &str) -> Result<MolGraph, Refusal> {
    parse_with_offsets(text).map(|(graph, _)| graph)
}

/// Read and perceive: the graph, the declared H convention and aromaticity model, and the
/// valence check. Refusals carry the byte offset of the atom they name.
pub fn read_smiles(text: &str) -> Result<Molecule, Refusal> {
    let (graph, offsets) = parse_with_offsets(text)?;
    Molecule::perceive(graph).map_err(|refusal| {
        let offset = refusal.atom.and_then(|atom| offsets.get(atom).copied());
        refusal.at_offset(offset)
    })
}

pub(crate) fn parse_with_offsets(text: &str) -> Result<(MolGraph, Vec<usize>), Refusal> {
    let bytes = text.as_bytes();
    if let Some(position) = bytes.iter().position(|b| !b.is_ascii()) {
        return Err(Refusal::syntax(
            position,
            "SMILES is ASCII; found a non-ASCII byte",
        ));
    }
    let end = bytes
        .iter()
        .position(|b| b.is_ascii_whitespace())
        .unwrap_or(bytes.len());
    if let Some(extra) = bytes[end..].iter().position(|b| !b.is_ascii_whitespace()) {
        return Err(Refusal::syntax(
            end + extra,
            "text after whitespace (a title or second record) is not read",
        ));
    }
    if end == 0 {
        return Err(Refusal::syntax(0, "empty SMILES"));
    }
    let mut parser = Parser {
        text,
        bytes,
        end,
        i: 0,
        atoms: Vec::new(),
        bonds: Vec::new(),
        bond_set: BTreeSet::new(),
        rings: BTreeMap::new(),
        stack: Vec::new(),
        prev: None,
        pending: None,
        dot: false,
        last: Tok::Start,
        before_bond: Tok::Start,
    };
    parser.run()?;
    parser.finish()
}

impl Parser<'_> {
    fn peek(&self, ahead: usize) -> Option<u8> {
        let at = self.i + ahead;
        (at < self.end).then(|| self.bytes[at])
    }

    fn run(&mut self) -> Result<(), Refusal> {
        while self.i < self.end {
            let c = self.bytes[self.i];
            match c {
                b'(' => {
                    if !matches!(self.last, Tok::Atom | Tok::Ring | Tok::Close) {
                        return Err(Refusal::syntax(self.i, "a branch must follow an atom"));
                    }
                    let point = self.prev.expect("an atom precedes a branch");
                    self.stack.push((point, self.i));
                    self.last = Tok::Open;
                    self.i += 1;
                }
                b')' => {
                    if !matches!(self.last, Tok::Atom | Tok::Ring | Tok::Close) {
                        return Err(Refusal::syntax(
                            self.i,
                            "a branch must contain an atom and cannot end in a bond or dot",
                        ));
                    }
                    let Some((point, _)) = self.stack.pop() else {
                        return Err(Refusal::syntax(self.i, "unbalanced ')'"));
                    };
                    self.prev = Some(point);
                    self.last = Tok::Close;
                    self.i += 1;
                }
                b'.' => {
                    if !matches!(self.last, Tok::Atom | Tok::Ring | Tok::Close | Tok::Open) {
                        return Err(Refusal::syntax(self.i, "a dot must separate two atoms"));
                    }
                    self.dot = true;
                    self.last = Tok::Dot;
                    self.i += 1;
                }
                b'-' | b'=' | b'#' | b'$' | b':' | b'/' | b'\\' => {
                    if !matches!(self.last, Tok::Atom | Tok::Ring | Tok::Close | Tok::Open) {
                        return Err(Refusal::syntax(self.i, "a bond symbol must follow an atom"));
                    }
                    let sym = match c {
                        b'-' => BondSym::Single,
                        b'=' => BondSym::Double,
                        b'#' => BondSym::Triple,
                        b'$' => BondSym::Quadruple,
                        b':' => BondSym::Aromatic,
                        b'/' => BondSym::Directional(Direction::Slash),
                        _ => BondSym::Directional(Direction::Backslash),
                    };
                    self.before_bond = self.last;
                    self.pending = Some((sym, self.i));
                    self.last = Tok::Bond;
                    self.i += 1;
                }
                b'0'..=b'9' | b'%' => self.ring_bond()?,
                b'[' => self.bracket_atom()?,
                _ => self.organic_atom()?,
            }
        }
        if !matches!(self.last, Tok::Atom | Tok::Ring | Tok::Close) {
            return Err(Refusal::syntax(
                self.end,
                "SMILES ends in a bond, a dot or an open branch",
            ));
        }
        if let Some(&(_, offset)) = self.stack.last() {
            return Err(Refusal::syntax(offset, "unclosed branch '('"));
        }
        if let Some((digit, open)) = self.rings.iter().next() {
            return Err(Refusal::syntax(
                open.offset,
                format!("ring bond {digit} is never closed"),
            ));
        }
        Ok(())
    }

    fn add_bond(
        &mut self,
        first: usize,
        second: usize,
        sym: Option<BondSym>,
        offset: usize,
    ) -> Result<(), Refusal> {
        if first == second {
            return Err(Refusal::syntax(offset, "an atom cannot bond to itself"));
        }
        if !self.bond_set.insert((first.min(second), first.max(second))) {
            return Err(Refusal::syntax(
                offset,
                format!("atoms {first} and {second} are bonded twice"),
            ));
        }
        self.bonds.push(BondRec {
            first,
            second,
            sym,
            offset,
        });
        Ok(())
    }

    fn ring_bond(&mut self) -> Result<(), Refusal> {
        let start = self.i;
        let ok_position = matches!(self.last, Tok::Atom | Tok::Ring)
            || (self.last == Tok::Bond && matches!(self.before_bond, Tok::Atom | Tok::Ring));
        if !ok_position {
            return Err(Refusal::syntax(
                start,
                "a ring bond number must follow an atom",
            ));
        }
        let digit: u16 = if self.bytes[self.i] == b'%' {
            let (Some(d1), Some(d2)) = (self.peek(1), self.peek(2)) else {
                return Err(Refusal::syntax(start, "'%' needs two digits"));
            };
            if !(d1.is_ascii_digit() && d2.is_ascii_digit()) {
                return Err(Refusal::syntax(
                    start,
                    "'%' needs exactly two digits ('%(nnn)' is not read)",
                ));
            }
            self.i += 3;
            u16::from(d1 - b'0') * 10 + u16::from(d2 - b'0')
        } else {
            self.i += 1;
            u16::from(self.bytes[start] - b'0')
        };
        let current = self.prev.expect("an atom precedes a ring bond");
        let sym = self.pending.take().map(|(sym, _)| sym);
        if let Some(open) = self.rings.remove(&digit) {
            if open.atom == current {
                return Err(Refusal::syntax(
                    start,
                    format!("ring bond {digit} closes on the atom that opened it"),
                ));
            }
            // add_bond stores the edge from opener to closer. A mark at the
            // closing label describes the reverse traversal of that same edge.
            let closing = match sym {
                Some(BondSym::Directional(Direction::Slash)) => {
                    Some(BondSym::Directional(Direction::Backslash))
                }
                Some(BondSym::Directional(Direction::Backslash)) => {
                    Some(BondSym::Directional(Direction::Slash))
                }
                other => other,
            };
            let resolved = match (open.sym, closing) {
                (Some(BondSym::Directional(a)), Some(BondSym::Directional(b))) if a != b => {
                    return Err(Refusal::stereo(
                        Some(current),
                        format!("ring bond {digit} has conflicting directions"),
                    )
                    .at_offset(Some(start)));
                }
                (Some(a), Some(b)) if a != b => {
                    return Err(Refusal::syntax(
                        start,
                        format!("ring bond {digit} has conflicting bond symbols"),
                    ));
                }
                (a, b) => a.or(b),
            };
            self.add_bond(open.atom, current, resolved, start)?;
            self.atoms[open.atom].ligands[open.slot] = Some(Ligand::Vertex(current));
            self.atoms[current]
                .ligands
                .push(Some(Ligand::Vertex(open.atom)));
        } else {
            let slot = self.atoms[current].ligands.len();
            self.atoms[current].ligands.push(None);
            self.rings.insert(
                digit,
                RingOpen {
                    atom: current,
                    sym,
                    slot,
                    offset: start,
                },
            );
        }
        self.last = Tok::Ring;
        Ok(())
    }

    fn push_atom(&mut self, mut atom: AtomRec) -> Result<(), Refusal> {
        let index = self.atoms.len();
        let from = if self.dot { None } else { self.prev };
        self.dot = false;
        if let Some(previous) = from {
            atom.ligands.push(Some(Ligand::Vertex(previous)));
        }
        if atom.hydrogens == Some(1) {
            atom.ligands.push(Some(Ligand::ImplicitHydrogen));
        }
        let offset = atom.offset;
        self.atoms.push(atom);
        let sym = self.pending.take();
        if let Some(previous) = from {
            self.add_bond(
                previous,
                index,
                sym.map(|(s, _)| s),
                sym.map_or(offset, |(_, o)| o),
            )?;
            self.atoms[previous]
                .ligands
                .push(Some(Ligand::Vertex(index)));
        } else if let Some((_, at)) = sym {
            return Err(Refusal::syntax(
                at,
                "a bond symbol needs an atom on each side",
            ));
        }
        self.prev = Some(index);
        self.last = Tok::Atom;
        Ok(())
    }

    fn organic_atom(&mut self) -> Result<(), Refusal> {
        let start = self.i;
        let c = self.bytes[start];
        let next = self.peek(1);
        let (symbol, aromatic, width): (&str, bool, usize) = match c {
            b'C' if next == Some(b'l') => ("Cl", false, 2),
            b'B' if next == Some(b'r') => ("Br", false, 2),
            b'B' => ("B", false, 1),
            b'C' => ("C", false, 1),
            b'N' => ("N", false, 1),
            b'O' => ("O", false, 1),
            b'P' => ("P", false, 1),
            b'S' => ("S", false, 1),
            b'F' => ("F", false, 1),
            b'I' => ("I", false, 1),
            b'b' => ("B", true, 1),
            b'c' => ("C", true, 1),
            b'n' => ("N", true, 1),
            b'o' => ("O", true, 1),
            b'p' => ("P", true, 1),
            b's' => ("S", true, 1),
            b'*' => ("*", false, 1),
            b'~' | b'?' | b'!' | b'&' | b';' | b',' | b'>' | b'{' | b'}' | b'<' => {
                return Err(Refusal::syntax(
                    start,
                    format!(
                        "'{}' is a SMARTS, reaction or BigSMILES token, not OpenSMILES",
                        c as char
                    ),
                ));
            }
            _ => {
                return Err(Refusal::syntax(
                    start,
                    format!(
                        "unexpected '{}': not an organic-subset atom (other elements need brackets)",
                        c as char
                    ),
                ));
            }
        };
        self.i += width;
        let nuclide = if symbol == "*" {
            None
        } else {
            Some(parse_element(symbol).map_err(|e| Refusal::syntax(start, e.to_string()))?)
        };
        self.push_atom(AtomRec {
            nuclide,
            aromatic,
            hydrogens: None,
            charge: 0,
            chirality: None,
            offset: start,
            ligands: Vec::new(),
        })
    }

    fn bracket_atom(&mut self) -> Result<(), Refusal> {
        let start = self.i;
        self.i += 1;
        let err = |at: usize, reason: &str| Refusal::syntax(at, reason.to_string());

        // Isotope.
        let iso_start = self.i;
        while self.peek(0).is_some_and(|b| b.is_ascii_digit()) {
            self.i += 1;
        }
        let isotope = if self.i > iso_start {
            if self.i - iso_start > 3 {
                return Err(err(iso_start, "an isotope has at most three digits"));
            }
            let value: u16 = self.text[iso_start..self.i].parse().expect("digits");
            if value == 0 {
                return Err(err(
                    iso_start,
                    "isotope 0 is not read; omit the label for an unspecified isotope",
                ));
            }
            Some(value)
        } else {
            None
        };

        // Symbol.
        let Some(c) = self.peek(0) else {
            return Err(err(self.i, "unterminated bracket atom"));
        };
        let sym_start = self.i;
        if c == b'*' {
            self.i += 1;
            if isotope.is_some() || self.peek(0) != Some(b']') {
                return Err(err(
                    sym_start,
                    "an attachment site [*] carries no isotope, chirality, hydrogens, charge or class",
                ));
            }
            self.i += 1;
            return self.push_atom(AtomRec {
                nuclide: None,
                aromatic: false,
                hydrogens: Some(0),
                charge: 0,
                chirality: None,
                offset: start,
                ligands: Vec::new(),
            });
        }
        let (mut nuclide, aromatic) = if c.is_ascii_uppercase() {
            let two = self
                .peek(1)
                .filter(u8::is_ascii_lowercase)
                .and_then(|_| parse_element(&self.text[self.i..self.i + 2]).ok());
            match two {
                Some(n) => {
                    self.i += 2;
                    (n, false)
                }
                None => {
                    let n = parse_element(&self.text[self.i..self.i + 1])
                        .map_err(|e| Refusal::syntax(sym_start, e.to_string()))?;
                    self.i += 1;
                    (n, false)
                }
            }
        } else if c.is_ascii_lowercase() {
            let pair = self.peek(1).map(|d| [c, d]);
            let symbol = match pair {
                Some([b's', b'e']) => "Se",
                Some([b'a', b's']) => "As",
                _ => match c {
                    b'b' => "B",
                    b'c' => "C",
                    b'n' => "N",
                    b'o' => "O",
                    b'p' => "P",
                    b's' => "S",
                    _ => {
                        return Err(err(sym_start, "not an aromatic symbol (b c n o p s se as)"));
                    }
                },
            };
            self.i += if symbol.len() == 2 { 2 } else { 1 };
            (
                parse_element(symbol).map_err(|e| Refusal::syntax(sym_start, e.to_string()))?,
                true,
            )
        } else {
            return Err(err(
                sym_start,
                "expected an element symbol in the bracket atom",
            ));
        };
        nuclide.isotope = isotope;

        // Chirality.
        let mut chirality = None;
        if self.peek(0) == Some(b'@') {
            let at = self.i;
            self.i += 1;
            if self.peek(0) == Some(b'@') {
                self.i += 1;
                chirality = Some(Chirality::Clockwise);
            } else if self.peek(0) == Some(b'T') && self.peek(1) == Some(b'H') {
                chirality = match self.peek(2) {
                    Some(b'1') => Some(Chirality::Anticlockwise),
                    Some(b'2') => Some(Chirality::Clockwise),
                    _ => return Err(err(at, "@TH must be followed by 1 or 2")),
                };
                self.i += 3;
            } else if matches!(
                (self.peek(0), self.peek(1)),
                (Some(b'A'), Some(b'L'))
                    | (Some(b'S'), Some(b'P'))
                    | (Some(b'T'), Some(b'B'))
                    | (Some(b'O'), Some(b'H'))
            ) {
                return Err(err(
                    at,
                    "non-tetrahedral chirality classes (@AL, @SP, @TB, @OH) are not read",
                ));
            } else {
                chirality = Some(Chirality::Anticlockwise);
            }
        }

        // Hydrogen count.
        let mut hydrogens = 0u8;
        if self.peek(0) == Some(b'H') {
            if nuclide.element.atomic_number() == 1 {
                return Err(err(
                    self.i,
                    "hydrogen cannot carry a hydrogen count. Write both atoms explicitly, as in [H][H]",
                ));
            }
            self.i += 1;
            hydrogens = 1;
            if let Some(d) = self.peek(0).filter(u8::is_ascii_digit) {
                hydrogens = d - b'0';
                self.i += 1;
            }
        }

        // Charge.
        let mut charge: i32 = 0;
        if let Some(sign_byte @ (b'+' | b'-')) = self.peek(0) {
            let at = self.i;
            let sign = if sign_byte == b'+' { 1 } else { -1 };
            self.i += 1;
            if self.peek(0).is_some_and(|b| b.is_ascii_digit()) {
                let digits_start = self.i;
                while self.peek(0).is_some_and(|b| b.is_ascii_digit()) {
                    self.i += 1;
                }
                if self.i - digits_start > 2 {
                    return Err(err(digits_start, "a charge has at most two digits"));
                }
                charge = sign
                    * self.text[digits_start..self.i]
                        .parse::<i32>()
                        .expect("digits");
            } else {
                let mut count = 1;
                while self.peek(0) == Some(sign_byte) {
                    count += 1;
                    self.i += 1;
                }
                charge = sign * count;
            }
            if charge.abs() > 15 {
                return Err(err(at, "a charge is between -15 and +15"));
            }
        }
        if self.peek(0) == Some(b':') {
            return Err(err(self.i, "atom classes are not read"));
        }
        if self.peek(0) != Some(b']') {
            return Err(match self.peek(0) {
                None => err(start, "unterminated bracket atom"),
                Some(_) => err(self.i, "unexpected byte in bracket atom"),
            });
        }
        self.i += 1;
        self.push_atom(AtomRec {
            nuclide: Some(nuclide),
            aromatic,
            hydrogens: Some(hydrogens),
            charge: charge as i8,
            chirality,
            offset: start,
            ligands: Vec::new(),
        })
    }

    /// V1 assigns a single double bond, not an axis of consecutive double bonds.
    /// Without this check the two end marks look like unrelated partial marks
    /// and opposite configurations receive the same identity.
    fn check_cumulenes(&self, incident: &[Vec<usize>]) -> Result<(), Refusal> {
        if !self
            .bonds
            .iter()
            .any(|b| matches!(b.sym, Some(BondSym::Directional(_))))
        {
            return Ok(());
        }
        let mut seen = vec![false; incident.len()];
        let mut pending = Vec::new();
        for bond in &self.bonds {
            if bond.sym != Some(BondSym::Double) || seen[bond.first] {
                continue;
            }
            seen[bond.first] = true;
            pending.push(bond.first);
            let mut vertices = 0;
            let mut marked = 0;
            let mut first_mark = None;
            let mut distinct_marks = false;
            while let Some(v) = pending.pop() {
                vertices += 1;
                let mut has_mark = false;
                for &edge in &incident[v] {
                    let b = &self.bonds[edge];
                    if matches!(b.sym, Some(BondSym::Directional(_))) {
                        has_mark = true;
                        distinct_marks |= *first_mark.get_or_insert(edge) != edge;
                    }
                    if b.sym == Some(BondSym::Double) {
                        let other = if b.first == v { b.second } else { b.first };
                        if !seen[other] {
                            seen[other] = true;
                            pending.push(other);
                        }
                    }
                }
                if has_mark {
                    marked += 1;
                }
                // One marked ring closure can touch the same system twice.
                if vertices >= 3 && marked >= 2 && distinct_marks {
                    let mut error = Refusal::stereo(
                        Some(bond.first),
                        "v1 cannot encode directional stereo across consecutive double bonds",
                    )
                    .at_offset(Some(bond.offset));
                    error.next_actions = vec![
                        "Keep the original stereo record. Use a representation that supports cumulene stereochemistry.".to_string(),
                    ];
                    return Err(error);
                }
            }
        }
        Ok(())
    }

    fn finish(self) -> Result<(MolGraph, Vec<usize>), Refusal> {
        let n = self.atoms.len();
        let mut incident: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut orders = Vec::with_capacity(self.bonds.len());
        for (index, bond) in self.bonds.iter().enumerate() {
            let both_aromatic = self.atoms[bond.first].aromatic && self.atoms[bond.second].aromatic;
            let order = match bond.sym {
                Some(BondSym::Single | BondSym::Directional(_)) => BondOrder::Single,
                Some(BondSym::Double) => BondOrder::Double,
                Some(BondSym::Triple) => BondOrder::Triple,
                Some(BondSym::Quadruple) => BondOrder::Quadruple,
                Some(BondSym::Aromatic) if !both_aromatic => {
                    let atom = if self.atoms[bond.first].aromatic {
                        bond.second
                    } else {
                        bond.first
                    };
                    return Err(Refusal::valence(
                        Some(atom),
                        format!("':' joins atom {atom}, which is not aromatic"),
                    )
                    .at_offset(Some(bond.offset)));
                }
                Some(BondSym::Aromatic) => BondOrder::Aromatic,
                None if both_aromatic => BondOrder::Aromatic,
                None => BondOrder::Single,
            };
            orders.push(order);
            incident[bond.first].push(index);
            incident[bond.second].push(index);
        }

        let mut builder = GraphBuilder::new();
        for (index, atom) in self.atoms.iter().enumerate() {
            let Some(nuclide) = atom.nuclide else {
                builder.add_site();
                continue;
            };
            if atom.aromatic
                && !incident[index]
                    .iter()
                    .any(|&b| orders[b] == BondOrder::Aromatic)
            {
                return Err(Refusal::valence(
                    Some(index),
                    format!("aromatic atom {index} has no aromatic bond"),
                )
                .at_offset(Some(atom.offset)));
            }
            let hydrogens = atom.hydrogens.unwrap_or_else(|| {
                implicit_hydrogens(
                    nuclide.element.atomic_number(),
                    atom.aromatic,
                    incident[index].iter().map(|&b| orders[b]),
                )
            });
            builder.add_atom(AtomSpec {
                nuclide,
                charge: atom.charge,
                hydrogens,
            });
        }
        for (bond, order) in self.bonds.iter().zip(&orders) {
            builder
                .add_bond(bond.first, bond.second, *order)
                .map_err(|e| Refusal::syntax(bond.offset, e.to_string()))?;
        }

        // Tetrahedral centres, ligands in written order.
        for (index, atom) in self.atoms.iter().enumerate() {
            let Some(chirality) = atom.chirality else {
                continue;
            };
            let stereo =
                |reason: String| Refusal::stereo(Some(index), reason).at_offset(Some(atom.offset));
            if atom.hydrogens.unwrap_or(0) > 1 {
                return Err(stereo(format!(
                    "chirality marked on atom {index}, which carries {} hydrogens",
                    atom.hydrogens.unwrap_or(0)
                )));
            }
            let ligands: Vec<Ligand> = atom
                .ligands
                .iter()
                .map(|l| l.expect("rings closed"))
                .collect();
            let Ok(ligands) = <[Ligand; 4]>::try_from(ligands.as_slice()) else {
                return Err(stereo(format!(
                    "chirality marked on atom {index}, which has {} ligands; v1 reads tetrahedral centres with four",
                    atom.ligands.len()
                )));
            };
            builder.add_tetrahedral(TetrahedralSpec {
                center: index,
                ligands,
                chirality,
            });
        }

        self.check_cumulenes(&incident)?;
        // Double-bond configurations from directional marks on both sides.
        for (index, bond) in self.bonds.iter().enumerate() {
            if orders[index] != BondOrder::Double {
                continue;
            }
            let mut refs = Vec::with_capacity(2);
            for end in [bond.first, bond.second] {
                let mut marks: Vec<(usize, Side)> = Vec::new();
                for &other in &incident[end] {
                    if other == index {
                        continue;
                    }
                    let mark = &self.bonds[other];
                    if let Some(BondSym::Directional(direction)) = mark.sym {
                        let neighbor = if mark.first == end {
                            mark.second
                        } else {
                            mark.first
                        };
                        marks.push((neighbor, side_of(direction, mark.first == end)));
                    }
                }
                if marks.len() >= 2 && marks.iter().skip(1).any(|m| m.1 == marks[0].1) {
                    return Err(Refusal::stereo(
                        Some(end),
                        format!("conflicting directional bonds at double-bond atom {end}"),
                    )
                    .at_offset(Some(self.atoms[end].offset)));
                }
                refs.push(marks.first().copied());
            }
            if let (Some((begin_ref, begin_side)), Some((end_ref, end_side))) = (refs[0], refs[1]) {
                builder.add_double_bond_stereo(DoubleBondSpec {
                    begin: bond.first,
                    end: bond.second,
                    begin_ref: Ligand::Vertex(begin_ref),
                    end_ref: Ligand::Vertex(end_ref),
                    config: if begin_side == end_side {
                        DoubleBondConfig::Cis
                    } else {
                        DoubleBondConfig::Trans
                    },
                });
            }
        }

        let offsets: Vec<usize> = self.atoms.iter().map(|a| a.offset).collect();
        let graph = builder.finish().map_err(|error| match error {
            GraphError::InvalidStereo(reason) => Refusal::stereo(None, reason),
            other => Refusal::syntax(0, other.to_string()),
        })?;
        // Marks across a double bond on a ring of at most seven atoms set no configuration:
        // the ring fixes it (rings::FIXED_RING_MAX). Conflicting marks were refused above.
        Ok((without_fixed_ring_configurations(graph), offsets))
    }
}
