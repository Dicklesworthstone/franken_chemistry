//! The SMILES writer.
//!
//! Output is valid OpenSMILES that the reader maps back to the same graph; it is not a
//! canonical SMILES (identity is `MoleculeId`, never a string). Atoms are written by a
//! depth-first walk per component, starting at each component's lowest vertex and visiting
//! neighbours in index order. Every output is re-read and compared with the graph it was
//! written from before it is returned; a mismatch is an error, never a silent output.

use super::read::parse_smiles;
use super::{
    Direction, has_lowercase_organic, has_lowercase_symbol, implicit_hydrogens, organic_valences,
};
use crate::graph::{
    BondOrder, DoubleBondConfig, Indeterminacy, Ligand, MolGraph, TetrahedralSpec, Vertex,
    sort_parity_is_odd,
};
use crate::perceive::Molecule;
use crate::refusal::Refusal;
use crate::rings::{heavy_adjacency, in_fixed_ring};
use std::collections::BTreeSet;
use std::fmt;

/// How aromatic bonds are written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AromaticForm {
    /// Lowercase atoms for the bonds the declared model perceives as aromatic. A molecule
    /// whose aromatic system contains an element with no lowercase SMILES symbol is written
    /// in Kekulé form instead (declared in CONTRACT.md).
    Perceived,
    /// One explicit Kekulé assignment, all uppercase.
    Kekule,
}

/// A written SMILES string and, per written atom, its graph vertex index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SmilesOutput {
    pub text: String,
    pub atom_order: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteError {
    /// SMILES has no syntax for the tautomer/protonation flags; a molecule with a
    /// non-default flag is not written (the flag would be lost).
    IndeterminacyNotRepresentable,
    /// A configuration the directional-bond notation cannot carry from this walk.
    StereoNotExpressible { atom: usize, reason: String },
    /// More than 99 ring bonds open at once.
    TooManyOpenRings,
    /// A count or label outside the SMILES ranges (hydrogens > 9, isotope > 999).
    NotRepresentable { atom: usize, reason: String },
    /// The input exceeds the size cap for canonical SMILES.
    Canonicalization(Refusal),
    /// The Kekulé assignment for the Kekulé form failed.
    Kekule(Refusal),
    /// The written text did not read back to the same graph (an internal defect).
    SelfCheck(String),
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WriteError::IndeterminacyNotRepresentable => f.write_str(
                "SMILES cannot carry the tautomer/protonation flags; this molecule asserts one",
            ),
            WriteError::StereoNotExpressible { atom, reason } => {
                write!(f, "stereo at atom {atom} is not expressible: {reason}")
            }
            WriteError::TooManyOpenRings => f.write_str("more than 99 ring bonds open at once"),
            WriteError::NotRepresentable { atom, reason } => {
                write!(f, "atom {atom} is not representable: {reason}")
            }
            WriteError::Canonicalization(refusal) => write!(f, "{refusal}"),
            WriteError::Kekule(refusal) => write!(f, "Kekulé form failed: {refusal}"),
            WriteError::SelfCheck(reason) => {
                write!(f, "written SMILES failed its read-back: {reason}")
            }
        }
    }
}

impl std::error::Error for WriteError {}

/// Write a perceived molecule as SMILES.
pub fn write_smiles(molecule: &Molecule, form: AromaticForm) -> Result<SmilesOutput, WriteError> {
    let graph = molecule.graph();
    if graph.indeterminacy() != Indeterminacy::default() {
        return Err(WriteError::IndeterminacyNotRepresentable);
    }
    if form == AromaticForm::Kekule || unspellable_aromatic_vertex(graph).is_some() {
        write_checked(&molecule.kekule_graph().map_err(WriteError::Kekule)?)
    } else {
        write_checked(graph)
    }
}

/// First aromatic vertex with no lowercase SMILES symbol.
pub(super) fn unspellable_aromatic_vertex(graph: &MolGraph) -> Option<usize> {
    graph
        .bonds()
        .iter()
        .filter(|bond| bond.order == BondOrder::Aromatic)
        .flat_map(|bond| [bond.a, bond.b])
        .find(|&v| {
            !graph.vertices()[v]
                .atom()
                .is_some_and(|a| has_lowercase_symbol(a.atomic_number()))
        })
}

pub(super) fn write_checked(written: &MolGraph) -> Result<SmilesOutput, WriteError> {
    let output = Writer::new(written).write()?;
    let parsed = parse_smiles(&output.text)
        .map_err(|refusal| WriteError::SelfCheck(format!("{} on {:?}", refusal, output.text)))?;
    let relabeled = parsed
        .relabeled(&output.atom_order)
        .map_err(|e| WriteError::SelfCheck(e.to_string()))?;
    if &relabeled != written {
        return Err(WriteError::SelfCheck(format!(
            "{:?} reads back to a different graph",
            output.text
        )));
    }
    Ok(output)
}

const NONE: usize = usize::MAX;

struct Writer<'a> {
    g: &'a MolGraph,
    aromatic: Vec<bool>,
    parent: Vec<usize>,
    parent_bond: Vec<usize>,
    children: Vec<Vec<usize>>,
    roots: Vec<usize>,
    order: Vec<usize>,
    openings: Vec<Vec<usize>>,
    closings: Vec<Vec<usize>>,
    is_tree: Vec<bool>,
    marks: Vec<Option<Direction>>,
    tetra: Vec<Option<TetrahedralSpec>>,
}

impl<'a> Writer<'a> {
    fn new(g: &'a MolGraph) -> Self {
        let n = g.vertex_count();
        let m = g.bonds().len();
        let mut aromatic = vec![false; n];
        for bond in g.bonds().iter().filter(|b| b.order == BondOrder::Aromatic) {
            aromatic[bond.a] = true;
            aromatic[bond.b] = true;
        }
        let mut tetra = vec![None; n];
        for spec in g.tetrahedral_specs() {
            tetra[spec.center] = Some(*spec);
        }
        let mut writer = Self {
            g,
            aromatic,
            parent: vec![NONE; n],
            parent_bond: vec![NONE; n],
            children: vec![Vec::new(); n],
            roots: Vec::new(),
            order: Vec::with_capacity(n),
            openings: vec![Vec::new(); n],
            closings: vec![Vec::new(); n],
            is_tree: vec![false; m],
            marks: vec![None; m],
            tetra,
        };
        writer.walk();
        writer
    }

    /// Depth-first pre-pass: tree, ring bonds and the written order.
    fn walk(&mut self) {
        let n = self.g.vertex_count();
        let neighbors: Vec<Vec<(usize, usize)>> = (0..n)
            .map(|v| {
                let mut list = self.g.neighbors(v).to_vec();
                list.sort_unstable();
                list
            })
            .collect();
        let mut visited = vec![false; n];
        let mut ring_seen = vec![false; self.g.bonds().len()];
        for root in 0..n {
            if visited[root] {
                continue;
            }
            self.roots.push(root);
            visited[root] = true;
            self.order.push(root);
            let mut stack = vec![(root, NONE, 0usize)];
            while let Some(frame) = stack.last_mut() {
                let (v, entry, next) = *frame;
                if next >= neighbors[v].len() {
                    stack.pop();
                    continue;
                }
                frame.2 += 1;
                let (w, bond) = neighbors[v][next];
                if bond == entry {
                    continue;
                }
                if !visited[w] {
                    visited[w] = true;
                    self.parent[w] = v;
                    self.parent_bond[w] = bond;
                    self.is_tree[bond] = true;
                    self.children[v].push(w);
                    self.order.push(w);
                    stack.push((w, bond, 0));
                } else if !ring_seen[bond] {
                    // `w` is an ancestor: the ring opens at `w` and closes here.
                    ring_seen[bond] = true;
                    self.openings[w].push(bond);
                    self.closings[v].push(bond);
                }
            }
        }
    }

    fn written_first(&self, bond: usize, end: usize) -> bool {
        if !self.is_tree[bond] {
            return self.openings[end].contains(&bond);
        }
        let other = self.g.bonds()[bond].other(end);
        self.parent[other] == end && self.parent_bond[other] == bond
    }

    fn select_mark(
        &self,
        end: usize,
        partner: usize,
        reference: Ligand,
        double_ends: &BTreeSet<usize>,
        selected: &mut [bool],
    ) -> Result<(), WriteError> {
        if self
            .g
            .neighbors(end)
            .iter()
            .any(|&(_, bond)| selected[bond])
        {
            return Ok(());
        }
        // Preserve the existing spelling when a tree bond can carry the
        // mark. The only single bond at a ring alkene may close the cycle.
        let candidate = self
            .g
            .neighbors(end)
            .iter()
            .filter(|&&(x, bond)| x != partner && self.g.bonds()[bond].order == BondOrder::Single)
            .min_by_key(|&&(x, bond)| {
                (
                    !self.is_tree[bond],
                    double_ends.contains(&x),
                    Ligand::Vertex(x) != reference,
                    x,
                    bond,
                )
            });
        let Some(&(_, bond)) = candidate else {
            return Err(WriteError::StereoNotExpressible {
                atom: end,
                reason: "no single bond at this double-bond end can carry a directional mark"
                    .to_string(),
            });
        };
        selected[bond] = true;
        Ok(())
    }

    fn assign_marks(&mut self) -> Result<(), WriteError> {
        let specs = self.g.double_bond_specs();
        if specs.is_empty() {
            return Ok(());
        }
        let heavy = heavy_adjacency(self.g);
        let double_ends: BTreeSet<_> = self
            .g
            .bonds()
            .iter()
            .filter(|b| b.order == BondOrder::Double)
            .flat_map(|b| [b.a, b.b])
            .collect();
        let mut selected = vec![false; self.marks.len()];
        for spec in specs {
            if self
                .g
                .bond_index(spec.begin, spec.end)
                .is_some_and(|bond| in_fixed_ring(self.g, &heavy, bond))
            {
                return Err(WriteError::StereoNotExpressible {
                    atom: spec.begin,
                    reason: "a configuration on a double bond in a ring of at most 7 atoms is not read back (the ring fixes it)"
                        .to_string(),
                });
            }
            self.select_mark(
                spec.begin,
                spec.end,
                spec.begin_ref,
                &double_ends,
                &mut selected,
            )?;
            self.select_mark(
                spec.end,
                spec.begin,
                spec.end_ref,
                &double_ends,
                &mut selected,
            )?;
        }

        // Each configuration fixes its marks only up to a simultaneous flip.
        // At a shared bond, flip[i] XOR flip[j] must equal the difference
        // between the two local slash choices. Collect all such constraints
        // before picking directions, including marks chosen by later neighbours.
        let mut owner: Vec<Option<(usize, bool)>> = vec![None; selected.len()];
        let mut links = vec![Vec::new(); specs.len()];
        for (i, spec) in specs.iter().enumerate() {
            for (end, reference, up) in [
                (spec.begin, spec.begin_ref, true),
                (spec.end, spec.end_ref, spec.config == DoubleBondConfig::Cis),
            ] {
                for &(x, bond) in self.g.neighbors(end) {
                    if !selected[bond] {
                        continue;
                    }
                    let ligand_up = up == (reference == Ligand::Vertex(x));
                    let slash = self.written_first(bond, end) == ligand_up;
                    if let Some((j, previous)) = owner[bond] {
                        links[i].push((j, previous != slash));
                        links[j].push((i, previous != slash));
                    } else {
                        owner[bond] = Some((i, slash));
                    }
                }
            }
        }
        // Anchor only the first configuration of each connected component.
        let mut flips = vec![None; specs.len()];
        for root in 0..specs.len() {
            if flips[root].is_some() {
                continue;
            }
            flips[root] = Some(false);
            let mut stack = vec![(root, false)];
            while let Some((i, flip)) = stack.pop() {
                for &(j, different) in &links[i] {
                    let required = flip ^ different;
                    match flips[j] {
                        Some(existing) if existing != required => {
                            return Err(WriteError::StereoNotExpressible {
                                atom: specs[j].begin,
                                reason: "inconsistent directions around a cycle of shared marks"
                                    .to_string(),
                            });
                        }
                        Some(_) => {}
                        None => {
                            flips[j] = Some(required);
                            stack.push((j, required));
                        }
                    }
                }
            }
        }
        for (mark, choice) in self.marks.iter_mut().zip(owner) {
            if let Some((i, slash)) = choice {
                *mark = Some(if slash ^ flips[i].expect("all components were visited") {
                    Direction::Slash
                } else {
                    Direction::Backslash
                });
            }
        }
        // A double bond without a configuration must not end up with marks on both sides.
        let specified: BTreeSet<(usize, usize)> = specs
            .iter()
            .map(|s| (s.begin.min(s.end), s.begin.max(s.end)))
            .collect();
        for (index, bond) in self.g.bonds().iter().enumerate() {
            // Marks next to a fixed-ring double bond set no configuration when read back.
            if bond.order != BondOrder::Double
                || specified.contains(&(bond.a, bond.b))
                || in_fixed_ring(self.g, &heavy, index)
            {
                continue;
            }
            let marked = |end: usize, partner: usize| {
                self.g
                    .neighbors(end)
                    .iter()
                    .any(|&(x, b)| x != partner && self.marks[b].is_some())
            };
            if marked(bond.a, bond.b) && marked(bond.b, bond.a) {
                return Err(WriteError::StereoNotExpressible {
                    atom: bond.a,
                    reason: "an unspecified double bond would read back as specified from its neighbours' marks"
                        .to_string(),
                });
            }
        }
        Ok(())
    }

    fn bond_symbol(&self, bond: usize, first: usize) -> &'static str {
        let b = self.g.bonds()[bond];
        match b.order {
            BondOrder::Single => match self.marks[bond] {
                Some(direction) => {
                    // The parent or ring opener is written first.
                    debug_assert!(self.written_first(bond, first));
                    match direction {
                        Direction::Slash => "/",
                        Direction::Backslash => "\\",
                    }
                }
                None if self.aromatic[b.a] && self.aromatic[b.b] => "-",
                None => "",
            },
            BondOrder::Double => "=",
            BondOrder::Triple => "#",
            BondOrder::Quadruple => "$",
            BondOrder::Aromatic => "",
        }
    }

    fn atom_token(&self, v: usize, ligands: &[Ligand]) -> Result<String, WriteError> {
        let atom = match self.g.vertices()[v] {
            Vertex::AttachmentSite => return Ok("*".to_string()),
            Vertex::Atom(atom) => atom,
        };
        let z = atom.atomic_number();
        let aromatic = self.aromatic[v];
        let orders = self
            .g
            .neighbors(v)
            .iter()
            .map(|&(_, b)| self.g.bonds()[b].order);
        let organic = organic_valences(z).is_some()
            && atom.charge == 0
            && atom.isotope().is_none()
            && self.tetra[v].is_none()
            && (!aromatic || has_lowercase_organic(z))
            && implicit_hydrogens(z, aromatic, orders) == atom.hydrogens;
        let symbol = if aromatic {
            atom.symbol().to_ascii_lowercase()
        } else {
            atom.symbol().to_string()
        };
        if organic {
            return Ok(symbol);
        }
        let mut token = String::from("[");
        if let Some(isotope) = atom.isotope() {
            if isotope > 999 {
                return Err(WriteError::NotRepresentable {
                    atom: v,
                    reason: format!("isotope {isotope} has more than three digits"),
                });
            }
            token.push_str(&isotope.to_string());
        }
        token.push_str(&symbol);
        if let Some(spec) = self.tetra[v] {
            let mut positions = [0usize; 4];
            for (slot, ligand) in ligands.iter().enumerate() {
                positions[slot] =
                    spec.ligands
                        .iter()
                        .position(|l| l == ligand)
                        .ok_or_else(|| {
                            WriteError::SelfCheck(format!(
                                "ligand {ligand:?} of atom {v} not in its specification"
                            ))
                        })?;
            }
            if ligands.len() != 4 {
                return Err(WriteError::SelfCheck(format!(
                    "atom {v} writes {} ligands",
                    ligands.len()
                )));
            }
            let odd = sort_parity_is_odd(&mut positions);
            token.push_str(match spec.chirality.flipped_if(odd) {
                crate::graph::Chirality::Anticlockwise => "@",
                crate::graph::Chirality::Clockwise => "@@",
            });
        }
        match atom.hydrogens {
            0 => {}
            1 => token.push('H'),
            h @ 2..=9 => {
                token.push('H');
                token.push_str(&h.to_string());
            }
            h => {
                return Err(WriteError::NotRepresentable {
                    atom: v,
                    reason: format!("{h} hydrogens exceed the one-digit SMILES count"),
                });
            }
        }
        match atom.charge {
            0 => {}
            1 => token.push('+'),
            -1 => token.push('-'),
            c if c > 0 => token.push_str(&format!("+{c}")),
            c => token.push_str(&format!("-{}", -i32::from(c))),
        }
        token.push(']');
        Ok(token)
    }

    fn write(mut self) -> Result<SmilesOutput, WriteError> {
        self.assign_marks()?;
        let n = self.g.vertex_count();
        let mut digit_of = vec![0u8; self.g.bonds().len()];
        let mut in_use = [false; 100];
        let mut is_branch = vec![false; n];
        let mut out = String::new();

        let roots = self.roots.clone();
        for (k, &root) in roots.iter().enumerate() {
            if k > 0 {
                out.push('.');
            }
            self.emit_atom(root, &mut out, &mut digit_of, &mut in_use)?;
            let mut stack = vec![(root, 0usize)];
            while let Some(top) = stack.last_mut() {
                let (v, next) = *top;
                if next < self.children[v].len() {
                    top.1 += 1;
                    let child = self.children[v][next];
                    let branch = next + 1 < self.children[v].len();
                    is_branch[child] = branch;
                    if branch {
                        out.push('(');
                    }
                    out.push_str(self.bond_symbol(self.parent_bond[child], v));
                    self.emit_atom(child, &mut out, &mut digit_of, &mut in_use)?;
                    stack.push((child, 0));
                } else {
                    stack.pop();
                    if is_branch[v] {
                        out.push(')');
                    }
                }
            }
        }
        Ok(SmilesOutput {
            text: out,
            atom_order: self.order,
        })
    }

    fn emit_atom(
        &self,
        v: usize,
        out: &mut String,
        digit_of: &mut [u8],
        in_use: &mut [bool; 100],
    ) -> Result<(), WriteError> {
        let mut ligands = Vec::with_capacity(4);
        if self.parent[v] != NONE {
            ligands.push(Ligand::Vertex(self.parent[v]));
        }
        if self.g.vertices()[v].hydrogens() == 1 {
            ligands.push(Ligand::ImplicitHydrogen);
        }
        for &bond in self.closings[v].iter().chain(&self.openings[v]) {
            ligands.push(Ligand::Vertex(self.g.bonds()[bond].other(v)));
        }
        for &child in &self.children[v] {
            ligands.push(Ligand::Vertex(child));
        }
        out.push_str(&self.atom_token(v, &ligands)?);

        let closing: Vec<u8> = self.closings[v].iter().map(|&b| digit_of[b]).collect();
        for &digit in &closing {
            push_digit(out, digit);
        }
        for &bond in &self.openings[v] {
            let Some(digit) = (1..100u8).find(|d| !in_use[*d as usize]) else {
                return Err(WriteError::TooManyOpenRings);
            };
            in_use[digit as usize] = true;
            digit_of[bond] = digit;
            out.push_str(self.bond_symbol(bond, v));
            push_digit(out, digit);
        }
        for digit in closing {
            in_use[digit as usize] = false;
        }
        Ok(())
    }
}

fn push_digit(out: &mut String, digit: u8) {
    if digit < 10 {
        out.push(char::from(b'0' + digit));
    } else {
        out.push('%');
        out.push_str(&format!("{digit:02}"));
    }
}
