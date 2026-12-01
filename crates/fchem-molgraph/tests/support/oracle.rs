//! An exhaustive isomorphism oracle for graphs of at most nine vertices (BD-036.12).
//!
//! It shares no code with the crate's canonical labelling. It enumerates bijections by
//! backtracking, extending a partial map only while atoms and bonds agree so far (a pruned
//! enumeration of all permutations: every bijection consistent on atoms and bonds is
//! reached), and accepts the first one under which the stereo meaning and flags agree too.
//! Stereo is normalized here independently of the crate.

use fchem_molgraph::{BondOrder, Chirality, DoubleBondConfig, Ligand, MolGraph, Vertex};
use std::collections::BTreeSet;

pub const ORACLE_MAX_VERTICES: usize = 9;

#[derive(Debug, PartialEq, Eq)]
pub enum OracleError {
    TooLarge { vertices: usize },
}

fn attrs(vertex: &Vertex) -> (u8, u8, u16, i8, u8) {
    match vertex {
        Vertex::AttachmentSite => (1, 0, 0, 0, 0),
        Vertex::Atom(atom) => (
            0,
            atom.atomic_number(),
            atom.isotope().unwrap_or(0),
            atom.charge,
            atom.hydrogens,
        ),
    }
}

fn order_code(order: Option<BondOrder>) -> u8 {
    match order {
        None => 0,
        Some(BondOrder::Single) => 1,
        Some(BondOrder::Double) => 2,
        Some(BondOrder::Triple) => 3,
        Some(BondOrder::Quadruple) => 4,
        Some(BondOrder::Aromatic) => 5,
    }
}

/// Parity of the permutation that sorts `keys` (bubble count).
fn odd_sort(keys: &mut [u64]) -> bool {
    let mut odd = false;
    for i in 0..keys.len() {
        for j in 0..keys.len() - 1 - i {
            if keys[j] > keys[j + 1] {
                keys.swap(j, j + 1);
                odd = !odd;
            }
        }
    }
    odd
}

fn key(ligand: Ligand, map: &dyn Fn(usize) -> usize) -> u64 {
    match ligand {
        Ligand::ImplicitHydrogen => 0,
        Ligand::Vertex(v) => map(v) as u64 + 1,
    }
}

fn tetra_signature(graph: &MolGraph, map: &dyn Fn(usize) -> usize) -> BTreeSet<(usize, bool)> {
    graph
        .tetrahedral_specs()
        .iter()
        .map(|spec| {
            let mut keys = spec.ligands.map(|l| key(l, map));
            let odd = odd_sort(&mut keys);
            let clockwise = (spec.chirality == Chirality::Clockwise) != odd;
            (map(spec.center), clockwise)
        })
        .collect()
}

fn least_end_key(
    graph: &MolGraph,
    end: usize,
    partner: usize,
    map: &dyn Fn(usize) -> usize,
) -> u64 {
    let mut keys: Vec<u64> = graph
        .neighbors(end)
        .iter()
        .filter(|(w, _)| *w != partner)
        .map(|(w, _)| map(*w) as u64 + 1)
        .collect();
    if graph.vertex(end).map_or(0, Vertex::hydrogens) == 1 {
        keys.push(0);
    }
    keys.into_iter().min().unwrap_or(0)
}

fn double_signature(
    graph: &MolGraph,
    map: &dyn Fn(usize) -> usize,
) -> BTreeSet<(usize, usize, bool)> {
    graph
        .double_bond_specs()
        .iter()
        .map(|spec| {
            let mut cis = spec.config == DoubleBondConfig::Cis;
            for (end, partner, reference) in [
                (spec.begin, spec.end, spec.begin_ref),
                (spec.end, spec.begin, spec.end_ref),
            ] {
                if key(reference, map) != least_end_key(graph, end, partner, map) {
                    cis = !cis;
                }
            }
            let (a, b) = (map(spec.begin), map(spec.end));
            (a.min(b), a.max(b), cis)
        })
        .collect()
}

struct Search<'a> {
    a: &'a MolGraph,
    b: &'a MolGraph,
    map: Vec<usize>,
    used: Vec<bool>,
    b_tetra: BTreeSet<(usize, bool)>,
    b_double: BTreeSet<(usize, usize, bool)>,
}

impl Search<'_> {
    fn extend(&mut self, v: usize) -> bool {
        let n = self.a.vertex_count();
        if v == n {
            let map = |x: usize| self.map[x];
            return tetra_signature(self.a, &map) == self.b_tetra
                && double_signature(self.a, &map) == self.b_double;
        }
        for w in 0..n {
            if self.used[w] || attrs(&self.a.vertices()[v]) != attrs(&self.b.vertices()[w]) {
                continue;
            }
            if self.a.degree(v) != self.b.degree(w) {
                continue;
            }
            let consistent = (0..v).all(|u| {
                order_code(self.a.bond_order(u, v)) == order_code(self.b.bond_order(self.map[u], w))
            });
            if !consistent {
                continue;
            }
            self.map[v] = w;
            self.used[w] = true;
            if self.extend(v + 1) {
                return true;
            }
            self.used[w] = false;
        }
        false
    }
}

/// Is there a bijection mapping `a` onto `b` (atoms, bonds, stereo meaning, flags)?
pub fn isomorphic(a: &MolGraph, b: &MolGraph) -> Result<bool, OracleError> {
    for g in [a, b] {
        if g.vertex_count() > ORACLE_MAX_VERTICES {
            return Err(OracleError::TooLarge {
                vertices: g.vertex_count(),
            });
        }
    }
    if a.vertex_count() != b.vertex_count()
        || a.bonds().len() != b.bonds().len()
        || a.indeterminacy() != b.indeterminacy()
        || a.tetrahedral_specs().len() != b.tetrahedral_specs().len()
        || a.double_bond_specs().len() != b.double_bond_specs().len()
    {
        return Ok(false);
    }
    let identity = |v: usize| v;
    let mut search = Search {
        a,
        b,
        map: vec![usize::MAX; a.vertex_count()],
        used: vec![false; a.vertex_count()],
        b_tetra: tetra_signature(b, &identity),
        b_double: double_signature(b, &identity),
    };
    Ok(search.extend(0))
}
