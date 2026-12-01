//! Planted defects, each test-code only and each asserted to be caught by its gate arm.
//!
//! - PD-27: a canonicalizer that refines colours and then breaks the remaining ties by input
//!   atom order (CG3-01, CG3-02).
//! - PD-47: a key that keeps only the first 8 id bytes (CGX-04).
//! - The isotope-dropping and kekulizing writers (G-RUNG-01 round-trip clause), built by
//!   post-processing the real writer's output.

use fchem_molgraph::{
    AromaticForm, BondOrder, Ligand, MolGraph, Molecule, MoleculeId, Vertex, write_smiles,
};
use std::collections::BTreeMap;

fn attr_key(vertex: &Vertex) -> (u8, u8, u16, i8, u8) {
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

fn order_byte(order: BondOrder) -> u8 {
    match order {
        BondOrder::Single => 1,
        BondOrder::Double => 2,
        BondOrder::Triple => 3,
        BondOrder::Quadruple => 4,
        BondOrder::Aromatic => 5,
    }
}

/// PD-27: colour refinement to a stable partition, then ties broken by input index.
pub fn pd27_identity(molecule: &Molecule) -> [u8; 32] {
    let g: &MolGraph = molecule.graph();
    let n = g.vertex_count();
    let rank = |keys: &[Vec<u64>]| -> Vec<u64> {
        let mut sorted: Vec<&Vec<u64>> = keys.iter().collect();
        sorted.sort();
        sorted.dedup();
        keys.iter()
            .map(|k| sorted.binary_search(&k).expect("present") as u64)
            .collect()
    };
    let initial: Vec<Vec<u64>> = g
        .vertices()
        .iter()
        .map(|v| {
            let (a, b, c, d, e) = attr_key(v);
            vec![
                u64::from(a),
                u64::from(b),
                u64::from(c),
                d as u8 as u64,
                u64::from(e),
            ]
        })
        .collect();
    let mut colour = rank(&initial);
    loop {
        let keys: Vec<Vec<u64>> = (0..n)
            .map(|v| {
                let mut neighbours: Vec<u64> = g
                    .neighbors(v)
                    .iter()
                    .map(|&(w, b)| colour[w] * 8 + u64::from(order_byte(g.bonds()[b].order)))
                    .collect();
                neighbours.sort_unstable();
                let mut key = vec![colour[v]];
                key.extend(neighbours);
                key
            })
            .collect();
        let next = rank(&keys);
        let before = colour
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let after = next.iter().collect::<std::collections::BTreeSet<_>>().len();
        colour = next;
        if after == before {
            break;
        }
    }
    // The defect: remaining ties are broken by input index.
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&v| (colour[v], v));
    let mut position = vec![0usize; n];
    for (p, &v) in order.iter().enumerate() {
        position[v] = p;
    }
    let mut bytes = Vec::new();
    for &v in &order {
        let (a, b, c, d, e) = attr_key(&g.vertices()[v]);
        bytes.extend_from_slice(&[a, b]);
        bytes.extend_from_slice(&c.to_le_bytes());
        bytes.extend_from_slice(&[d as u8, e]);
    }
    let mut edges: Vec<(usize, usize, u8)> = g
        .bonds()
        .iter()
        .map(|bond| {
            let (x, y) = (position[bond.a], position[bond.b]);
            (x.min(y), x.max(y), order_byte(bond.order))
        })
        .collect();
    edges.sort_unstable();
    for (x, y, o) in edges {
        bytes.extend_from_slice(&(x as u32).to_le_bytes());
        bytes.extend_from_slice(&(y as u32).to_le_bytes());
        bytes.push(o);
    }
    let map = |l: Ligand| match l {
        Ligand::ImplicitHydrogen => u32::MAX,
        Ligand::Vertex(v) => position[v] as u32,
    };
    for spec in g.tetrahedral_specs() {
        bytes.extend_from_slice(&(position[spec.center] as u32).to_le_bytes());
        for l in spec.ligands {
            bytes.extend_from_slice(&map(l).to_le_bytes());
        }
        bytes.push(spec.chirality as u8);
    }
    for spec in g.double_bond_specs() {
        for v in [
            map(Ligand::Vertex(spec.begin)),
            map(Ligand::Vertex(spec.end)),
            map(spec.begin_ref),
            map(spec.end_ref),
        ] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        bytes.push(spec.config as u8);
    }
    *fs_blake3::hash_bytes(&bytes).as_bytes()
}

/// PD-47: the first 8 bytes of an id used as a key.
pub fn pd47_prefix_key(id: &MoleculeId) -> [u8; 8] {
    let mut key = [0u8; 8];
    key.copy_from_slice(&id.as_bytes()[..8]);
    key
}

/// The gate check: how many distinct ids collapse onto an existing entry of a map keyed
/// by `key`. Zero means every key path kept every id distinct.
pub fn aliases<K: Ord>(ids: &[MoleculeId], key: impl Fn(&MoleculeId) -> K) -> usize {
    let mut map: BTreeMap<K, MoleculeId> = BTreeMap::new();
    let mut collisions = 0;
    for id in ids {
        if let Some(previous) = map.insert(key(id), *id)
            && previous != *id
        {
            collisions += 1;
        }
    }
    collisions
}

/// Planted writer: the real writer's text with every isotope label removed.
pub fn write_dropping_isotopes(molecule: &Molecule) -> Option<String> {
    let text = write_smiles(molecule, AromaticForm::Perceived).ok()?.text;
    let mut out = String::with_capacity(text.len());
    let mut after_bracket = false;
    for c in text.chars() {
        if after_bracket && c.is_ascii_digit() {
            continue;
        }
        after_bracket = c == '[';
        out.push(c);
    }
    Some(out)
}

/// Planted writer: aromatic atoms written uppercase, so every aromatic bond reads as single.
pub fn write_kekulized_case(molecule: &Molecule) -> Option<String> {
    let text = write_smiles(molecule, AromaticForm::Perceived).ok()?.text;
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut in_bracket = false;
    let mut symbol_next = false;
    for (i, &c) in bytes.iter().enumerate() {
        let ch = c as char;
        if c == b'[' {
            in_bracket = true;
            symbol_next = true;
            out.push(ch);
            continue;
        }
        if c == b']' {
            in_bracket = false;
            out.push(ch);
            continue;
        }
        if in_bracket {
            if symbol_next && c.is_ascii_digit() {
                out.push(ch);
                continue;
            }
            if symbol_next && c.is_ascii_lowercase() {
                out.push(ch.to_ascii_uppercase());
                symbol_next = false;
                continue;
            }
            symbol_next = false;
            out.push(ch);
            continue;
        }
        // Outside brackets: the lowercase organic symbols, never the 'l' of Cl or 'r' of Br.
        let prev = if i > 0 { bytes[i - 1] } else { b' ' };
        if matches!(c, b'b' | b'c' | b'n' | b'o' | b'p' | b's') && !(prev == b'C' && c == b'l') {
            out.push(ch.to_ascii_uppercase());
        } else {
            out.push(ch);
        }
    }
    Some(out)
}
