//! Recursive-descent parser for the declared SMARTS subset (`SMARTS_SUBSET_ID`, BD-182.01).
//!
//! Operates strictly on byte slices with checked indexing (zero panics on any byte string)
//! and refuses every out-of-subset construct or recursion depth above `MAX_RECURSION_DEPTH`
//! with `FCHEM-IO-SMARTS-UNSUPPORTED`.

use super::{
    AtomExpr, AtomPrimitive, BondExpr, BondPrimitive, ElementAromaticity, MAX_QUERY_ATOMS,
    MAX_RECURSION_DEPTH, QueryAtom, QueryBond, QueryLigand, SmartsPattern,
};
use crate::graph::{Chirality, parse_element};
use crate::refusal::Refusal;
use std::collections::BTreeSet;

const MAX_NEGATION_DEPTH: usize = 16;

pub(crate) fn parse_smarts(input: &str) -> Result<SmartsPattern, Refusal> {
    if input.is_empty() {
        return Err(Refusal::smarts_unsupported(
            0,
            "empty SMARTS pattern is not allowed",
        ));
    }
    let mut total_atoms = 0usize;
    let mut parser = Parser {
        bytes: input.as_bytes(),
        pos: 0,
        depth: 0,
        total_atoms: &mut total_atoms,
    };
    let pat = parser.parse_pattern(false)?;
    if parser.pos < parser.bytes.len() {
        let ch = describe_byte(parser.bytes[parser.pos]);
        return Err(Refusal::smarts_unsupported(
            parser.pos,
            format!("unexpected trailing token {ch} in SMARTS pattern"),
        ));
    }
    Ok(pat)
}

fn describe_byte(b: u8) -> String {
    if b.is_ascii_graphic() {
        format!("'{}'", b as char)
    } else {
        format!("0x{b:02x}")
    }
}

struct OpenRing {
    atom: usize,
    bond_expr: Option<BondExpr>,
    slot_idx: usize,
}

struct Parser<'a, 'b> {
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
    total_atoms: &'b mut usize,
}

impl Parser<'_, '_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.pos.checked_add(offset)?).copied()
    }

    fn err(&self, pos: usize, msg: impl Into<String>) -> Refusal {
        Refusal::smarts_unsupported(pos, msg)
    }

    fn parse_pattern(&mut self, stop_at_rparen: bool) -> Result<SmartsPattern, Refusal> {
        let mut atoms: Vec<QueryAtom> = Vec::new();
        let mut bonds: Vec<QueryBond> = Vec::new();
        let mut bond_pairs: BTreeSet<(usize, usize)> = BTreeSet::new();
        let mut open_rings: [Option<OpenRing>; 10] = Default::default();
        let mut branch_stack: Vec<usize> = Vec::new();
        let mut current: Option<usize> = None;
        let mut pending_bond: Option<(BondExpr, usize)> = None;
        let mut max_depth: usize = self.depth;
        let mut expect_atom_after_dot = false;

        while let Some(b) = self.peek() {
            if b >= 0x80 || b.is_ascii_control() || b == b' ' || b == b'\t' {
                return Err(self.err(
                    self.pos,
                    format!(
                        "unsupported character {} in SMARTS pattern",
                        describe_byte(b)
                    ),
                ));
            }
            match b {
                b')' => {
                    if let Some((_, bp)) = pending_bond {
                        return Err(self.err(bp, "dangling bond expression before ')'"));
                    }
                    if expect_atom_after_dot {
                        return Err(self.err(self.pos, "expected atom after '.' before ')'"));
                    }
                    if let Some(prev) = branch_stack.pop() {
                        if current.is_none() {
                            return Err(self.err(self.pos, "empty branch '()' in SMARTS"));
                        }
                        self.pos += 1;
                        current = Some(prev);
                        continue;
                    }
                    if stop_at_rparen {
                        break;
                    }
                    return Err(self.err(self.pos, "unmatched closing parenthesis ')'"));
                }
                b'(' => {
                    if let Some((_, bp)) = pending_bond {
                        return Err(self.err(bp, "bond expression must follow '(', not precede it"));
                    }
                    let Some(anchor) = current else {
                        return Err(self.err(
                            self.pos,
                            "component-level grouping '(...)' is outside the declared SMARTS subset",
                        ));
                    };
                    self.pos += 1;
                    branch_stack.push(anchor);
                    // Wait for branch body: disallow immediate ')' by resetting current after checking?
                    // Actually branches attach to `anchor`, so keep `current = Some(anchor)` while
                    // forbidding empty `()` directly:
                    if self.peek() == Some(b')') {
                        return Err(self.err(self.pos, "empty branch '()' in SMARTS"));
                    }
                }
                b'.' => {
                    if let Some((_, bp)) = pending_bond {
                        return Err(self.err(bp, "dangling bond expression before '.'"));
                    }
                    if current.is_none() || expect_atom_after_dot {
                        return Err(self.err(self.pos, "unexpected '.' without preceding atom"));
                    }
                    if !branch_stack.is_empty() {
                        return Err(self.err(
                            self.pos,
                            "disconnected component '.' inside branch is unsupported",
                        ));
                    }
                    self.pos += 1;
                    current = None;
                    expect_atom_after_dot = true;
                }
                b'>' => {
                    return Err(self.err(
                        self.pos,
                        "reaction SMARTS token '>' is outside the declared SMARTS subset",
                    ));
                }
                b'/' | b'\\' => {
                    return Err(self.err(
                        self.pos,
                        format!(
                            "directional bond token {} is outside the declared SMARTS subset",
                            describe_byte(b)
                        ),
                    ));
                }
                b'%' => {
                    return Err(self.err(
                        self.pos,
                        "multi-digit ring closure '%nn' is outside the declared SMARTS subset",
                    ));
                }
                b'1'..=b'9' => {
                    let Some(atom_idx) = current else {
                        return Err(self.err(
                            self.pos,
                            format!(
                                "ring closure '{}' requires a preceding atom",
                                b as char
                            ),
                        ));
                    };
                    let digit = (b - b'0') as usize;
                    let ring_pos = self.pos;
                    self.pos += 1;
                    let explicit = pending_bond.take().map(|(e, _)| e);
                    if let Some(open) = open_rings[digit].take() {
                        if open.atom == atom_idx {
                            return Err(self.err(ring_pos, "self-loop ring closure is unsupported"));
                        }
                        let expr = match (open.bond_expr, explicit) {
                            (Some(a), Some(b)) if a != b => {
                                return Err(self.err(
                                    ring_pos,
                                    "conflicting bond expressions on opening and closing ring digits",
                                ));
                            }
                            (Some(a), _) => a,
                            (None, Some(b)) => b,
                            (None, None) => BondExpr::Implicit,
                        };
                        let pair = (open.atom.min(atom_idx), open.atom.max(atom_idx));
                        if !bond_pairs.insert(pair) {
                            return Err(self.err(
                                ring_pos,
                                "duplicate bond between the same pair of query atoms",
                            ));
                        }
                        bonds.push(QueryBond {
                            a: pair.0,
                            b: pair.1,
                            expr,
                        });
                        // Patch placeholder slot on opening atom and push closing slot.
                        atoms[open.atom].stereo_slots[open.slot_idx] = QueryLigand::Atom(atom_idx);
                        atoms[atom_idx]
                            .stereo_slots
                            .push(QueryLigand::Atom(open.atom));
                    } else {
                        let slot_idx = atoms[atom_idx].stereo_slots.len();
                        atoms[atom_idx]
                            .stereo_slots
                            .push(QueryLigand::Atom(usize::MAX));
                        open_rings[digit] = Some(OpenRing {
                            atom: atom_idx,
                            bond_expr: explicit,
                            slot_idx,
                        });
                    }
                }
                b'0' => {
                    return Err(self.err(
                        self.pos,
                        "ring closure '0' is outside the declared SMARTS subset (use 1..9)",
                    ));
                }
                b'-' | b'=' | b'#' | b'$' | b':' | b'~' | b'@' | b'!' => {
                    if current.is_none() {
                        return Err(self.err(
                            self.pos,
                            format!(
                                "bond expression starting with {} requires a preceding atom",
                                describe_byte(b)
                            ),
                        ));
                    }
                    if pending_bond.is_some() {
                        return Err(self.err(self.pos, "consecutive bond expressions without atom"));
                    }
                    let bp = self.pos;
                    let be = self.parse_bond_expr()?;
                    pending_bond = Some((be, bp));
                }
                b'[' | b'*' | b'A' | b'a' | b'B' | b'C' | b'N' | b'O' | b'P' | b'S' | b'F'
                | b'I' | b'b' | b'c' | b'n' | b'o' | b'p' | b's' => {
                    if *self.total_atoms >= MAX_QUERY_ATOMS {
                        return Err(self.err(
                            self.pos,
                            format!("SMARTS pattern exceeds maximum of {MAX_QUERY_ATOMS} query atoms"),
                        ));
                    }
                    *self.total_atoms += 1;
                    let (expr, atom_depth, has_h_slot) = self.parse_atom()?;
                    max_depth = max_depth.max(atom_depth);
                    let idx = atoms.len();
                    let mut stereo_slots = Vec::new();
                    let tree_parent = if let Some(prev) = current {
                        let be = pending_bond
                            .take()
                            .map_or(BondExpr::Implicit, |(e, _)| e);
                        let pair = (prev.min(idx), prev.max(idx));
                        bond_pairs.insert(pair);
                        bonds.push(QueryBond {
                            a: pair.0,
                            b: pair.1,
                            expr: be,
                        });
                        atoms[prev].stereo_slots.push(QueryLigand::Atom(idx));
                        stereo_slots.push(QueryLigand::Atom(prev));
                        Some(prev)
                    } else {
                        if let Some((_, bp)) = pending_bond {
                            return Err(self.err(bp, "leading bond expression without preceding atom"));
                        }
                        None
                    };
                    if has_h_slot {
                        stereo_slots.push(QueryLigand::ImplicitHydrogen);
                    }
                    atoms.push(QueryAtom {
                        expr,
                        tree_parent,
                        stereo_slots,
                    });
                    current = Some(idx);
                    expect_atom_after_dot = false;
                }
                _ => {
                    return Err(self.err(
                        self.pos,
                        format!(
                            "token {} is outside the declared SMARTS subset",
                            describe_byte(b)
                        ),
                    ));
                }
            }
        }

        if let Some((_, bp)) = pending_bond {
            return Err(self.err(bp, "dangling bond expression at end of SMARTS pattern"));
        }
        if expect_atom_after_dot {
            return Err(self.err(self.pos, "dangling '.' at end of SMARTS pattern"));
        }
        if !branch_stack.is_empty() {
            return Err(self.err(self.pos, "unclosed branch '(' in SMARTS pattern"));
        }
        if let Some(digit) = open_rings.iter().position(Option::is_some) {
            return Err(self.err(
                self.pos,
                format!("unclosed ring closure '{digit}' in SMARTS pattern"),
            ));
        }
        if atoms.is_empty() {
            return Err(self.err(self.pos, "empty SMARTS pattern"));
        }

        bonds.sort_by_key(|bond| (bond.a, bond.b));
        Ok(SmartsPattern {
            atoms,
            bonds,
            max_depth,
        })
    }

    // ---- Bond expressions: ';' < ',' < '&'/implicit < '!' < primitive ----

    fn parse_bond_expr(&mut self) -> Result<BondExpr, Refusal> {
        let mut items = vec![self.parse_bond_or()?];
        while self.peek() == Some(b';') {
            self.pos += 1;
            items.push(self.parse_bond_or()?);
        }
        Ok(if items.len() == 1 {
            items.pop().unwrap()
        } else {
            BondExpr::AndLow(items)
        })
    }

    fn parse_bond_or(&mut self) -> Result<BondExpr, Refusal> {
        let mut items = vec![self.parse_bond_high_and()?];
        while self.peek() == Some(b',') {
            self.pos += 1;
            items.push(self.parse_bond_high_and()?);
        }
        Ok(if items.len() == 1 {
            items.pop().unwrap()
        } else {
            BondExpr::Or(items)
        })
    }

    fn parse_bond_high_and(&mut self) -> Result<BondExpr, Refusal> {
        let mut items = vec![self.parse_bond_not()?];
        loop {
            if self.peek() == Some(b'&') {
                self.pos += 1;
                items.push(self.parse_bond_not()?);
            } else if self.peek().is_some_and(is_bond_prim_start) {
                items.push(self.parse_bond_not()?);
            } else {
                break;
            }
        }
        Ok(if items.len() == 1 {
            items.pop().unwrap()
        } else {
            BondExpr::AndHigh(items)
        })
    }

    fn parse_bond_not(&mut self) -> Result<BondExpr, Refusal> {
        let mut negs = 0usize;
        while self.peek() == Some(b'!') {
            self.pos += 1;
            negs += 1;
            if negs > MAX_NEGATION_DEPTH {
                return Err(self.err(
                    self.pos - 1,
                    format!("bond negation nesting exceeds limit {MAX_NEGATION_DEPTH}"),
                ));
            }
        }
        let mut expr = self.parse_bond_prim()?;
        for _ in 0..negs {
            expr = BondExpr::Not(Box::new(expr));
        }
        Ok(expr)
    }

    fn parse_bond_prim(&mut self) -> Result<BondExpr, Refusal> {
        let pos = self.pos;
        let Some(b) = self.peek() else {
            return Err(self.err(pos, "expected bond primitive"));
        };
        if b == b'/' || b == b'\\' {
            return Err(self.err(
                pos,
                format!(
                    "directional bond {} is outside the declared SMARTS subset",
                    describe_byte(b)
                ),
            ));
        }
        let prim = match b {
            b'-' => BondPrimitive::Single,
            b'=' => BondPrimitive::Double,
            b'#' => BondPrimitive::Triple,
            b'$' => {
                if self.peek_at(1) == Some(b'(') {
                    return Err(self.err(
                        pos,
                        "recursive environment '$(...)' belongs inside bracket atom '[...]'",
                    ));
                }
                BondPrimitive::Quadruple
            }
            b':' => BondPrimitive::Aromatic,
            b'~' => BondPrimitive::Any,
            b'@' => BondPrimitive::Ring,
            _ => {
                return Err(self.err(
                    pos,
                    format!(
                        "expected bond primitive, found {}",
                        describe_byte(b)
                    ),
                ));
            }
        };
        self.pos += 1;
        Ok(BondExpr::Prim(prim))
    }

    // ---- Atoms (bare or bracketed) ----

    fn parse_atom(&mut self) -> Result<(AtomExpr, usize, bool), Refusal> {
        let pos = self.pos;
        let b = self.peek().ok_or_else(|| self.err(pos, "expected atom"))?;
        if b == b'[' {
            self.pos += 1;
            let (expr, depth, has_h) = self.parse_bracket_atom(pos)?;
            return Ok((expr, depth, has_h));
        }
        // Bare organic/wildcard SMARTS atom.
        let prim = match b {
            b'*' => {
                self.pos += 1;
                AtomPrimitive::Wildcard
            }
            b'A' => {
                self.pos += 1;
                AtomPrimitive::AnyAliphatic
            }
            b'a' => {
                self.pos += 1;
                AtomPrimitive::AnyAromatic
            }
            b'C' if self.peek_at(1) == Some(b'l') => {
                self.pos += 2;
                AtomPrimitive::Element {
                    atomic_number: 17,
                    aromaticity: ElementAromaticity::Aliphatic,
                }
            }
            b'B' if self.peek_at(1) == Some(b'r') => {
                self.pos += 2;
                AtomPrimitive::Element {
                    atomic_number: 35,
                    aromaticity: ElementAromaticity::Aliphatic,
                }
            }
            b'B' | b'C' | b'N' | b'O' | b'P' | b'S' | b'F' | b'I' => {
                self.pos += 1;
                let z = organic_atomic_number(b);
                AtomPrimitive::Element {
                    atomic_number: z,
                    aromaticity: ElementAromaticity::Aliphatic,
                }
            }
            b'b' | b'c' | b'n' | b'o' | b'p' | b's' => {
                self.pos += 1;
                let z = organic_atomic_number(b.to_ascii_uppercase());
                AtomPrimitive::Element {
                    atomic_number: z,
                    aromaticity: ElementAromaticity::Aromatic,
                }
            }
            _ => {
                return Err(self.err(
                    pos,
                    format!("unsupported bare atom token {}", describe_byte(b)),
                ));
            }
        };
        Ok((AtomExpr::Prim(prim), self.depth, false))
    }

    fn parse_bracket_atom(&mut self, open_pos: usize) -> Result<(AtomExpr, usize, bool), Refusal> {
        if self.peek() == Some(b']') {
            return Err(self.err(open_pos, "empty bracket atom '[]' is unsupported"));
        }
        let mut max_depth = self.depth;
        let expr = self.parse_atom_low_and(&mut max_depth)?;
        match self.peek() {
            Some(b']') => {
                self.pos += 1;
                let has_h_slot = bracket_mentions_single_h(&expr);
                Ok((expr, max_depth, has_h_slot))
            }
            Some(b':') => Err(self.err(
                self.pos,
                "atom-map class ':n' is outside the declared SMARTS subset",
            )),
            Some(other) => Err(self.err(
                self.pos,
                format!(
                    "unexpected token {} inside bracket atom (expected ']')",
                    describe_byte(other)
                ),
            )),
            None => Err(self.err(open_pos, "unclosed bracket atom '['")),
        }
    }

    fn parse_atom_low_and(&mut self, max_depth: &mut usize) -> Result<AtomExpr, Refusal> {
        let mut items = vec![self.parse_atom_or(max_depth, true)?];
        while self.peek() == Some(b';') {
            self.pos += 1;
            items.push(self.parse_atom_or(max_depth, false)?);
        }
        Ok(if items.len() == 1 {
            items.pop().unwrap()
        } else {
            AtomExpr::AndLow(items)
        })
    }

    fn parse_atom_or(
        &mut self,
        max_depth: &mut usize,
        allow_standalone_h: bool,
    ) -> Result<AtomExpr, Refusal> {
        let mut items = vec![self.parse_atom_high_and(max_depth, allow_standalone_h)?];
        while self.peek() == Some(b',') {
            self.pos += 1;
            items.push(self.parse_atom_high_and(max_depth, allow_standalone_h)?);
        }
        Ok(if items.len() == 1 {
            items.pop().unwrap()
        } else {
            AtomExpr::Or(items)
        })
    }

    fn parse_atom_high_and(
        &mut self,
        max_depth: &mut usize,
        allow_standalone_h: bool,
    ) -> Result<AtomExpr, Refusal> {
        let mut items = vec![self.parse_atom_not(max_depth, allow_standalone_h)?];
        loop {
            let allow_iso_h = items.len() == 1
                && matches!(items[0], AtomExpr::Prim(AtomPrimitive::Isotope(_)));
            match self.peek() {
                Some(b'&') => {
                    self.pos += 1;
                    items.push(self.parse_atom_not(max_depth, allow_iso_h)?);
                }
                Some(b']') | Some(b',') | Some(b';') | None => break,
                Some(b':') => {
                    return Err(self.err(
                        self.pos,
                        "atom-map class ':n' is outside the declared SMARTS subset",
                    ));
                }
                Some(_) => {
                    items.push(self.parse_atom_not(max_depth, allow_iso_h)?);
                }
            }
        }
        Ok(if items.len() == 1 {
            items.pop().unwrap()
        } else {
            AtomExpr::AndHigh(items)
        })
    }

    fn parse_atom_not(
        &mut self,
        max_depth: &mut usize,
        is_term_start: bool,
    ) -> Result<AtomExpr, Refusal> {
        let mut negs = 0usize;
        while self.peek() == Some(b'!') {
            self.pos += 1;
            negs += 1;
            if negs > MAX_NEGATION_DEPTH {
                return Err(self.err(
                    self.pos - 1,
                    format!("atom negation nesting exceeds limit {MAX_NEGATION_DEPTH}"),
                ));
            }
        }
        let mut expr = self.parse_atom_prim(max_depth, is_term_start && negs == 0)?;
        for _ in 0..negs {
            expr = AtomExpr::Not(Box::new(expr));
        }
        Ok(expr)
    }

    fn parse_atom_prim(
        &mut self,
        max_depth: &mut usize,
        is_term_start: bool,
    ) -> Result<AtomExpr, Refusal> {
        let pos = self.pos;
        let Some(b) = self.peek() else {
            return Err(self.err(pos, "expected atom primitive inside '[...]'"));
        };
        if b >= 0x80 || b.is_ascii_control() || b == b' ' {
            return Err(self.err(
                pos,
                format!("unsupported character {} inside '[...]'", describe_byte(b)),
            ));
        }

        // 1. Atomic number `#<n>` (including `#0` for attachment sites `*`)
        if b == b'#' {
            self.pos += 1;
            let z = self.parse_u8_required(pos, "atomic number after '#'")?;
            if z > 118 {
                return Err(self.err(pos, format!("atomic number #{z} is out of range 0..=118")));
            }
            return Ok(AtomExpr::Prim(AtomPrimitive::Element {
                atomic_number: z,
                aromaticity: ElementAromaticity::Any,
            }));
        }

        // 2. Recursive SMARTS `$(...)`
        if b == b'$' {
            if self.peek_at(1) != Some(b'(') {
                return Err(self.err(
                    pos,
                    "expected '(' after '$' for recursive SMARTS '$(...)'",
                ));
            }
            if self.depth >= MAX_RECURSION_DEPTH {
                return Err(self.err(
                    pos,
                    format!(
                        "recursive SMARTS nesting depth exceeds MAX_RECURSION_DEPTH ({MAX_RECURSION_DEPTH})"
                    ),
                ));
            }
            self.pos += 2;
            let mut inner_parser = Parser {
                bytes: self.bytes,
                pos: self.pos,
                depth: self.depth + 1,
                total_atoms: self.total_atoms,
            };
            let inner_pat = inner_parser.parse_pattern(true)?;
            self.pos = inner_parser.pos;
            if self.peek() != Some(b')') {
                return Err(self.err(pos, "unclosed recursive SMARTS '$(...'"));
            }
            self.pos += 1;
            *max_depth = (*max_depth).max(inner_pat.max_depth.max(self.depth + 1));
            return Ok(AtomExpr::Prim(AtomPrimitive::Recursive(Box::new(inner_pat))));
        }

        // 3. Wildcard `*`
        if b == b'*' {
            self.pos += 1;
            return Ok(AtomExpr::Prim(AtomPrimitive::Wildcard));
        }

        // 4. Isotope mass number `<digits>`
        if b.is_ascii_digit() {
            let mass = self.parse_u16_digits(pos, "isotope mass number")?;
            if mass == 0 || mass > 999 {
                return Err(self.err(pos, format!("isotope mass {mass} must be in 1..=999")));
            }
            return Ok(AtomExpr::Prim(AtomPrimitive::Isotope(mass)));
        }

        // 5. Formal charge `+` / `-`
        if b == b'+' || b == b'-' {
            let sign: i8 = if b == b'+' { 1 } else { -1 };
            self.pos += 1;
            let mag: u8 = if self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.parse_u8_required(pos, "charge magnitude")?
            } else {
                let mut count: u8 = 1;
                while self.peek() == Some(b) {
                    self.pos += 1;
                    count = count
                        .checked_add(1)
                        .ok_or_else(|| self.err(pos, "charge magnitude overflow"))?;
                }
                count
            };
            if mag > 15 {
                return Err(self.err(pos, format!("charge magnitude {mag} exceeds limit 15")));
            }
            let charge = sign
                .checked_mul(mag as i8)
                .ok_or_else(|| self.err(pos, "charge overflow"))?;
            return Ok(AtomExpr::Prim(AtomPrimitive::Charge(charge)));
        }

        // 6. Tetrahedral chirality `@` / `@@` (refuse `@?`, `@TH`, `@AL`, `@SP`, `@TB`, `@OH`)
        if b == b'@' {
            self.pos += 1;
            let chirality = if self.peek() == Some(b'@') {
                self.pos += 1;
                Chirality::Clockwise
            } else {
                Chirality::Anticlockwise
            };
            let is_non_tetra_tag = matches!(
                (self.peek(), self.peek_at(1)),
                (Some(b'T'), Some(b'H' | b'B'))
                    | (Some(b'A'), Some(b'L'))
                    | (Some(b'S'), Some(b'P'))
                    | (Some(b'O'), Some(b'H'))
            );
            if matches!(self.peek(), Some(b'?' | b'@')) || is_non_tetra_tag {
                return Err(self.err(
                    pos,
                    "permissive ('@?') or non-tetrahedral ('@AL/@SP/@TB/@OH/@TH') chirality queries are outside the declared SMARTS subset",
                ));
            }
            return Ok(AtomExpr::Prim(AtomPrimitive::Chirality(chirality)));
        }

        // 7. Lowercase atom primitives: `a`, `b`, `c`, `h`, `n`, `o`, `p`, `r`, `s`, `v`, `x`
        if b.is_ascii_lowercase() {
            return match b {
                b'a' => {
                    self.pos += 1;
                    Ok(AtomExpr::Prim(AtomPrimitive::AnyAromatic))
                }
                b'b' | b'c' | b'n' | b'o' | b'p' | b's' => {
                    self.pos += 1;
                    Ok(AtomExpr::Prim(AtomPrimitive::Element {
                        atomic_number: organic_atomic_number(b.to_ascii_uppercase()),
                        aromaticity: ElementAromaticity::Aromatic,
                    }))
                }
                b'h' => {
                    self.pos += 1;
                    let n = self.parse_optional_u8(pos, "implicit H count")?;
                    Ok(AtomExpr::Prim(AtomPrimitive::ImplicitHydrogens(n)))
                }
                b'r' => {
                    self.pos += 1;
                    let n = self.parse_optional_u8(pos, "smallest ring size")?;
                    if n == Some(0) || n == Some(1) || n == Some(2) {
                        return Err(self.err(
                            pos,
                            "smallest ring size r<n> requires n >= 3 (use R0 for acyclic)",
                        ));
                    }
                    Ok(AtomExpr::Prim(AtomPrimitive::SmallestRingSize(n)))
                }
                b'v' => {
                    self.pos += 1;
                    let n = self.parse_optional_u8(pos, "valence")?.unwrap_or(1);
                    Ok(AtomExpr::Prim(AtomPrimitive::Valence(n)))
                }
                b'x' => {
                    self.pos += 1;
                    let n = self.parse_optional_u8(pos, "ring bond count")?;
                    Ok(AtomExpr::Prim(AtomPrimitive::RingBondCount(n)))
                }
                _ => Err(self.err(
                    pos,
                    format!(
                        "atom primitive {} is outside the declared SMARTS subset",
                        describe_byte(b)
                    ),
                )),
            };
        }

        // 8. Uppercase SMARTS primitives (`D`, `X`, `R`, `H`, `A`) vs 1-/2-letter element symbols.
        if b.is_ascii_uppercase() {
            let next = self.peek_at(1);
            let next2 = self.peek_at(2);

            // Disambiguate `<Upper><r|h|v|x><digit>` (e.g. `[Cr6]` = `C` + `r6`, `[Ar6]` = `A` + `r6`,
            // `[Rh1]` = `R` + `h1`): if `next` is a lowercase SMARTS numeric primitive followed by a
            // digit, do NOT greedily consume a 2-letter element symbol.
            let next_is_prim_with_digit = next
                .is_some_and(|c| matches!(c, b'r' | b'h' | b'v' | b'x'))
                && next2.is_some_and(|c| c.is_ascii_digit());

            // Try 2-letter element symbol first if it does not collide with `<prim><digit>`
            // AND is a valid periodic table element (e.g. Cl, Br, Si, Na, Fe, He, Mg, Ca, Zn, ...).
            if !next_is_prim_with_digit
                && let Some(c2) = next
                && c2.is_ascii_lowercase()
            {
                let sym = [b, c2];
                if let Ok(sym_str) = std::str::from_utf8(&sym)
                    && let Ok(nuclide) = parse_element(sym_str)
                {
                    self.pos += 2;
                    return Ok(AtomExpr::Prim(AtomPrimitive::Element {
                        atomic_number: nuclide.element.atomic_number(),
                        aromaticity: ElementAromaticity::Aliphatic,
                    }));
                }
            }

            // Single-letter SMARTS query primitives: `D`, `X`, `R`, `H`, `A`
            match b {
                b'D' => {
                    self.pos += 1;
                    let n = self.parse_optional_u8(pos, "degree")?.unwrap_or(1);
                    return Ok(AtomExpr::Prim(AtomPrimitive::Degree(n)));
                }
                b'X' => {
                    self.pos += 1;
                    let n = self.parse_optional_u8(pos, "connectivity")?.unwrap_or(1);
                    return Ok(AtomExpr::Prim(AtomPrimitive::Connectivity(n)));
                }
                b'R' => {
                    self.pos += 1;
                    let n = self.parse_optional_u8(pos, "ring membership")?;
                    return Ok(AtomExpr::Prim(AtomPrimitive::RingMembership(n)));
                }
                b'A' => {
                    self.pos += 1;
                    return Ok(AtomExpr::Prim(AtomPrimitive::AnyAliphatic));
                }
                b'H' => {
                    self.pos += 1;
                    if let Some(n) = self.parse_optional_u8(pos, "total H count")? {
                        return Ok(AtomExpr::Prim(AtomPrimitive::TotalHydrogens(n)));
                    }
                    // Daylight rule: bare `H` at the start of a bracket/OR branch (`[H]`,
                    // `[H+]`, `[H&+1]`, `[H,C]`) is element H (#1); after another primitive or
                    // `;` (`[CH]`, `[OX2H]`, `[C;H]`) it is TotalHydrogens(1).
                    let standalone_h = is_term_start
                        && matches!(self.peek(), Some(b']' | b'+' | b'-' | b',' | b';' | b'&'));
                    if standalone_h {
                        return Ok(AtomExpr::Prim(AtomPrimitive::Element {
                            atomic_number: 1,
                            aromaticity: ElementAromaticity::Aliphatic,
                        }));
                    }
                    return Ok(AtomExpr::Prim(AtomPrimitive::TotalHydrogens(1)));
                }
                _ => {}
            }

            // Single-letter periodic table element (`B, C, F, I, K, N, O, P, S, U, V, W, Y`)
            let sym = [b];
            if let Ok(sym_str) = std::str::from_utf8(&sym)
                && let Ok(nuclide) = parse_element(sym_str)
            {
                self.pos += 1;
                return Ok(AtomExpr::Prim(AtomPrimitive::Element {
                    atomic_number: nuclide.element.atomic_number(),
                    aromaticity: ElementAromaticity::Aliphatic,
                }));
            }
        }

        Err(self.err(
            pos,
            format!(
                "atom token {} is outside the declared SMARTS subset",
                describe_byte(b)
            ),
        ))
    }

    fn parse_u8_required(&mut self, start: usize, what: &str) -> Result<u8, Refusal> {
        let mut val: u16 = 0;
        let mut digits = 0usize;
        while let Some(b) = self.peek() {
            if !b.is_ascii_digit() {
                break;
            }
            self.pos += 1;
            digits += 1;
            val = val
                .checked_mul(10)
                .and_then(|v| v.checked_add(u16::from(b - b'0')))
                .ok_or_else(|| self.err(start, format!("{what} integer overflow")))?;
            if val > u16::from(u8::MAX) {
                return Err(self.err(start, format!("{what} exceeds 255")));
            }
        }
        if digits == 0 {
            return Err(self.err(start, format!("expected digits for {what}")));
        }
        Ok(val as u8)
    }

    fn parse_optional_u8(&mut self, start: usize, what: &str) -> Result<Option<u8>, Refusal> {
        if self.peek().is_some_and(|b| b.is_ascii_digit()) {
            Ok(Some(self.parse_u8_required(start, what)?))
        } else {
            Ok(None)
        }
    }

    fn parse_u16_digits(&mut self, start: usize, what: &str) -> Result<u16, Refusal> {
        let mut val: u32 = 0;
        let mut digits = 0usize;
        while let Some(b) = self.peek() {
            if !b.is_ascii_digit() {
                break;
            }
            self.pos += 1;
            digits += 1;
            val = val
                .checked_mul(10)
                .and_then(|v| v.checked_add(u32::from(b - b'0')))
                .ok_or_else(|| self.err(start, format!("{what} integer overflow")))?;
            if val > u32::from(u16::MAX) {
                return Err(self.err(start, format!("{what} exceeds 65535")));
            }
        }
        if digits == 0 {
            return Err(self.err(start, format!("expected digits for {what}")));
        }
        Ok(val as u16)
    }
}

fn is_bond_prim_start(b: u8) -> bool {
    matches!(b, b'-' | b'=' | b'#' | b'$' | b':' | b'~' | b'@' | b'!')
}

fn organic_atomic_number(upper: u8) -> u8 {
    match upper {
        b'B' => 5,
        b'C' => 6,
        b'N' => 7,
        b'O' => 8,
        b'F' => 9,
        b'P' => 15,
        b'S' => 16,
        b'I' => 53,
        _ => unreachable!("only organic symbols reach organic_atomic_number"),
    }
}

/// True when a bracket atom carrying `@`/`@@` also constrains a single H (`H1` or `h1`),
/// placing `ImplicitHydrogen` into the atom's SMARTS tetrahedral ligand order.
fn bracket_mentions_single_h(expr: &AtomExpr) -> bool {
    fn has_h1(e: &AtomExpr) -> bool {
        match e {
            AtomExpr::Prim(
                AtomPrimitive::TotalHydrogens(1) | AtomPrimitive::ImplicitHydrogens(Some(1)),
            ) => true,
            AtomExpr::Prim(_) | AtomExpr::Not(_) => false,
            AtomExpr::AndHigh(v) | AtomExpr::Or(v) | AtomExpr::AndLow(v) => v.iter().any(has_h1),
        }
    }
    expr.contains_chirality() && has_h1(expr)
}
