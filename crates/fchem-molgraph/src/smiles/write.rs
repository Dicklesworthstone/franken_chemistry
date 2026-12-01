//! Plain SMILES for the validated acyclic subset. Traversal follows the
//! stored atom and bond order; only MoleculeId is a canonical identity.

use crate::{Atom, AttachmentSite, Bond, BondOrder, Molecule, RepeatUnit};

/// Serialize every atom label, H count, charge, bond order, and component.
/// This function accepts only graphs already validated by `Molecule::new`.
pub fn write(molecule: &Molecule) -> String {
    write_graph(molecule.atoms(), molecule.bonds(), &[])
}

/// Write the complete repeat unit including every terminal attachment site.
pub fn write_repeat_unit(unit: &RepeatUnit) -> String {
    write_graph(unit.atoms(), unit.bonds(), unit.sites())
}

fn write_graph(atoms: &[Atom], bonds: &[Bond], sites: &[AttachmentSite]) -> String {
    let mut ports = vec![0u8; atoms.len()];
    for site in sites {
        ports[site.atom] += 1;
    }
    let mut adjacent = vec![Vec::new(); atoms.len()];
    for bond in bonds {
        adjacent[bond.a].push((bond.b, bond.order));
        adjacent[bond.b].push((bond.a, bond.order));
    }
    let mut visited = vec![false; adjacent.len()];
    let mut output = String::new();
    for root in 0..adjacent.len() {
        if !visited[root] {
            if !output.is_empty() {
                output.push('.');
            }
            emit_tree(
                root,
                None,
                atoms,
                &ports,
                &adjacent,
                &mut visited,
                &mut output,
            );
        }
    }
    output
}

// The graph constructor guarantees a forest of at most MAX_ATOMS vertices.
fn emit_tree(
    node: usize,
    parent: Option<usize>,
    atoms: &[Atom],
    ports: &[u8],
    adjacent: &[Vec<(usize, BondOrder)>],
    visited: &mut [bool],
    output: &mut String,
) {
    visited[node] = true;
    let atom = atoms[node];
    output.push('[');
    if let Some(mass) = atom.isotope {
        output.push_str(&mass.to_string());
    }
    output.push_str(atom.element.symbol());
    if atom.hydrogens > 0 {
        output.push('H');
        if atom.hydrogens > 1 {
            output.push_str(&atom.hydrogens.to_string());
        }
    }
    if atom.charge != 0 {
        output.push(if atom.charge > 0 { '+' } else { '-' });
        let magnitude = atom.charge.unsigned_abs();
        if magnitude != 1 {
            output.push_str(&magnitude.to_string());
        }
    }
    output.push(']');
    for _ in 0..ports[node] {
        output.push_str("(*)");
    }
    let mut children = adjacent[node]
        .iter()
        .copied()
        .filter(|(child, _)| Some(*child) != parent)
        .peekable();
    while let Some((child, order)) = children.next() {
        let branch = children.peek().is_some();
        if branch {
            output.push('(');
        }
        match order {
            BondOrder::Single => {}
            BondOrder::Double => output.push('='),
            BondOrder::Triple => output.push('#'),
        }
        emit_tree(child, Some(node), atoms, ports, adjacent, visited, output);
        if branch {
            output.push(')');
        }
    }
}
