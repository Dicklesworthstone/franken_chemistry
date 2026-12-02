//! Plain SMILES for the validated fixed-bond subset. Traversal follows the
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
    for (index, bond) in bonds.iter().enumerate() {
        adjacent[bond.a].push((bond.b, bond.order, index));
        adjacent[bond.b].push((bond.a, bond.order, index));
    }
    let mut visited = vec![false; adjacent.len()];
    let mut tree_edges = vec![false; bonds.len()];
    let mut children = vec![Vec::new(); atoms.len()];
    let mut components = vec![0; atoms.len()];
    let mut roots = Vec::new();
    for root in 0..adjacent.len() {
        if !visited[root] {
            roots.push(root);
            spanning_tree(
                root,
                root,
                &adjacent,
                &mut visited,
                &mut tree_edges,
                &mut children,
                &mut components,
            );
        }
    }
    let mut labels = vec![0usize; atoms.len()];
    let mut rings = vec![Vec::new(); atoms.len()];
    for (index, bond) in bonds.iter().enumerate() {
        if !tree_edges[index] {
            let component = components[bond.a];
            let label = labels[component];
            labels[component] += 1;
            // Construction bounds every component's cycle rank to 100.
            debug_assert!(label < 100);
            rings[bond.a].push((label, bond.order));
            rings[bond.b].push((label, bond.order));
        }
    }
    let mut output = String::new();
    for root in roots {
        if !output.is_empty() {
            output.push('.');
        }
        emit_tree(root, atoms, &ports, &children, &rings, &mut output);
    }
    output
}

fn spanning_tree(
    node: usize,
    component: usize,
    adjacent: &[Vec<(usize, BondOrder, usize)>],
    visited: &mut [bool],
    tree_edges: &mut [bool],
    children: &mut [Vec<(usize, BondOrder)>],
    components: &mut [usize],
) {
    visited[node] = true;
    components[node] = component;
    for &(next, order, edge) in &adjacent[node] {
        if !visited[next] {
            tree_edges[edge] = true;
            children[node].push((next, order));
            spanning_tree(
                next, component, adjacent, visited, tree_edges, children, components,
            );
        }
    }
}

// The spanning tree has at most MAX_ATOMS vertices.
fn emit_tree(
    node: usize,
    atoms: &[Atom],
    ports: &[u8],
    children: &[Vec<(usize, BondOrder)>],
    rings: &[Vec<(usize, BondOrder)>],
    output: &mut String,
) {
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
    for &(label, order) in &rings[node] {
        emit_order(order, output);
        if label < 10 {
            output.push(char::from(b'0' + label as u8));
        } else {
            output.push('%');
            output.push_str(&label.to_string());
        }
    }
    for _ in 0..ports[node] {
        output.push_str("(*)");
    }
    let mut branches = children[node].iter().copied().peekable();
    while let Some((child, order)) = branches.next() {
        let branch = branches.peek().is_some();
        if branch {
            output.push('(');
        }
        emit_order(order, output);
        emit_tree(child, atoms, ports, children, rings, output);
        if branch {
            output.push(')');
        }
    }
}

fn emit_order(order: BondOrder, output: &mut String) {
    match order {
        BondOrder::Single => {}
        BondOrder::Double => output.push('='),
        BondOrder::Triple => output.push('#'),
    }
}
