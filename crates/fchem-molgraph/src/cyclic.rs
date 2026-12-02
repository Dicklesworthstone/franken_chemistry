//! Exact fixed-bond cyclic identities. No aromaticity or ring perception.

use super::{Atom, Neighbours, Result, rooted_code, unsupported};
use std::collections::{BTreeMap, VecDeque};

/// Per-construction bound on refinement/encoding work for multicyclic graphs.
/// Exhaustion refuses the entire graph; a partial search never yields an ID.
pub const MAX_CANONICAL_WORK: usize = 2_000_000;

pub(super) fn canonical_code(
    component: &[usize],
    atoms: &[Atom],
    neighbours: &Neighbours,
    ports: Option<&[u8]>,
    unicyclic: bool,
    work: &mut usize,
) -> Result<Vec<u8>> {
    if unicyclic {
        return Ok(unicyclic_code(component, atoms, neighbours, ports));
    }
    let mut groups = BTreeMap::<Vec<u8>, Vec<usize>>::new();
    for &i in component {
        groups
            .entry(atom_label(i, atoms, ports))
            .or_default()
            .push(i);
    }
    let mut best = None;
    search(
        groups.into_values().collect(),
        atoms,
        neighbours,
        ports,
        work,
        &mut best,
    )?;
    Ok(best.expect("a completed nonempty search has a discrete labelling"))
}

fn atom_label(i: usize, atoms: &[Atom], ports: Option<&[u8]>) -> Vec<u8> {
    let atom = atoms[i];
    let mut label = vec![atom.element.atomic_number()];
    label.extend(atom.isotope.unwrap_or(0).to_le_bytes());
    label.extend([atom.charge as u8, atom.hydrogens]);
    if let Some(ports) = ports {
        label.push(ports[i]);
    }
    label
}

/// Strip branches, then minimize the cycle's complete decorated necklace over
/// both orientations and every rotation. Attached trees reuse the exact old
/// tree grammar; their length prefixes make the necklace self-delimiting.
fn unicyclic_code(
    component: &[usize],
    atoms: &[Atom],
    neighbours: &Neighbours,
    ports: Option<&[u8]>,
) -> Vec<u8> {
    let mut degree: Vec<_> = neighbours.iter().map(Vec::len).collect();
    let mut core = vec![false; atoms.len()];
    let mut leaves = VecDeque::new();
    for &i in component {
        core[i] = true;
        if degree[i] == 1 {
            leaves.push_back(i);
        }
    }
    while let Some(i) = leaves.pop_front() {
        core[i] = false;
        for &(j, _) in &neighbours[i] {
            if core[j] {
                degree[j] -= 1;
                if degree[j] == 1 {
                    leaves.push_back(j);
                }
            }
        }
    }
    let start = component
        .iter()
        .copied()
        .find(|&i| core[i])
        .expect("one cycle");
    let mut cycle = vec![start];
    let mut orders = Vec::new();
    let mut previous = None;
    let mut current = start;
    loop {
        let (next, order) = neighbours[current]
            .iter()
            .copied()
            .find(|&(j, _)| core[j] && Some(j) != previous)
            .expect("each cycle vertex has two cycle neighbours");
        orders.push(order as u8);
        if next == start {
            break;
        }
        cycle.push(next);
        previous = Some(current);
        current = next;
    }
    let branches: Neighbours = neighbours
        .iter()
        .enumerate()
        .map(|(i, adjacent)| {
            adjacent
                .iter()
                .copied()
                .filter(|&(j, _)| !(core[i] && core[j]))
                .collect()
        })
        .collect();
    let trees: Vec<_> = cycle
        .iter()
        .map(|&i| rooted_code(i, None, atoms, &branches, ports))
        .collect();
    let n = cycle.len();
    let mut best: Option<Vec<u8>> = None;
    for start in 0..n {
        for reverse in [false, true] {
            let mut candidate = vec![255, 1];
            candidate.extend((n as u16).to_le_bytes());
            for offset in 0..n {
                let index = if reverse {
                    (start + n - offset) % n
                } else {
                    (start + offset) % n
                };
                candidate.extend((trees[index].len() as u16).to_le_bytes());
                candidate.extend(&trees[index]);
                candidate.push(orders[if reverse { (index + n - 1) % n } else { index }]);
            }
            if best.as_ref().is_none_or(|old| candidate < *old) {
                best = Some(candidate);
            }
        }
    }
    best.expect("a cycle has rotations")
}

fn charge(work: &mut usize, amount: usize) -> Result<()> {
    *work = work.checked_sub(amount).ok_or_else(|| {
        unsupported(
            "cyclic canonicalization exceeded its deterministic work limit; no identity was issued",
        )
    })?;
    Ok(())
}

/// Stable equitable refinement is only a partitioning aid. It is NOT used as
/// the identity: every remaining cell is individualized exhaustively, and each
/// leaf emits the complete labelled adjacency matrix. This distinguishes even
/// regular graphs that refinement alone cannot separate.
fn search(
    mut partition: Vec<Vec<usize>>,
    atoms: &[Atom],
    neighbours: &Neighbours,
    ports: Option<&[u8]>,
    work: &mut usize,
    best: &mut Option<Vec<u8>>,
) -> Result<()> {
    loop {
        let mut cells = vec![0; atoms.len()];
        for (cell, members) in partition.iter().enumerate() {
            for &i in members {
                cells[i] = cell;
            }
        }
        let mut refined = Vec::new();
        for members in &partition {
            let mut groups = BTreeMap::<Vec<(usize, u8)>, Vec<usize>>::new();
            for &i in members {
                charge(work, 1 + neighbours[i].len())?;
                let mut signature: Vec<_> = neighbours[i]
                    .iter()
                    .map(|&(j, order)| (cells[j], order as u8))
                    .collect();
                signature.sort_unstable();
                groups.entry(signature).or_default().push(i);
            }
            refined.extend(groups.into_values());
        }
        let stable = refined.len() == partition.len();
        partition = refined;
        if stable {
            break;
        }
    }
    let choice = partition
        .iter()
        .enumerate()
        .filter(|(_, cell)| cell.len() > 1)
        .min_by_key(|(i, cell)| (cell.len(), *i))
        .map(|(i, _)| i);
    if let Some(index) = choice {
        for &vertex in &partition[index] {
            let mut next = partition.clone();
            next[index].retain(|&i| i != vertex);
            next.insert(index, vec![vertex]);
            search(next, atoms, neighbours, ports, work, best)?;
        }
    } else {
        let order: Vec<_> = partition.iter().map(|cell| cell[0]).collect();
        charge(work, order.len() * order.len())?;
        let mut code = vec![255, 2];
        code.extend((order.len() as u16).to_le_bytes());
        for &i in &order {
            code.extend(atom_label(i, atoms, ports));
        }
        for (position, &i) in order.iter().enumerate() {
            for &j in &order[position + 1..] {
                code.push(
                    neighbours[i]
                        .iter()
                        .find(|&&(k, _)| k == j)
                        .map_or(0, |&(_, bond)| bond as u8),
                );
            }
        }
        if best.as_ref().is_none_or(|old| code < *old) {
            *best = Some(code);
        }
    }
    Ok(())
}
