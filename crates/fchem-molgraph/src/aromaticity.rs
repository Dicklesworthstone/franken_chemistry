//! The declared aromaticity perception model (plan §13.3; BD-036.04).
//!
//! **Model `fchem.aromaticity.kekule-resonance` v1.** Take a Kekulé form. The π graph has
//! the atoms with exactly one double bond, no triple or quadruple bond, whose double-bond
//! partner satisfies the same; its edges are the single and double bonds between them.
//! The double bonds form a perfect matching of the π graph. A bond is *aromatic* exactly
//! when it lies in some but not every perfect matching of the π graph, that is, on an
//! alternating cycle. Every other bond keeps its Kekulé order.
//!
//! Because the rule depends only on the π graph and not on which perfect matching was
//! written, every Kekulé form of a molecule, and its aromatic (lowercase) spelling,
//! perceive to one representation (CG3-11, PD-541). This is a resonance model, not Hückel
//! aromaticity: benzenoids and azines are aromatic; pyrrole, furan and thiophene have one
//! Kekulé structure and stay in Kekulé form; cyclobutadiene and cyclooctatetraene are
//! marked aromatic. Its id and version are hashed into every `MoleculeId`, so a later model
//! is a version bump that mints new identities (§30.8).
//!
//! Aromatic input is first assigned a Kekulé form. An aromatic atom needs one π bond when
//! its valence without it (`s`, aromatic bonds counted as 1, plus hydrogens) is not allowed
//! and `s + 1` is; it needs none when `s` is allowed. The allowed-valence table has no
//! consecutive valences, so this is never ambiguous. An aromatic system with no assignment
//! refuses `FCHEM-IO-SMILES-VALENCE`; nothing is silently kekulized or repaired.

use crate::graph::{Bond, BondOrder, Convention, MolGraph, Vertex};
use crate::matching::{Matcher, NONE};
use crate::refusal::Refusal;
use crate::rings::{bridges, heavy_adjacency};
use crate::valence::table_or_refusal;
use std::collections::VecDeque;

/// The one M0 aromaticity model; its id and version enter the identity domain.
pub const AROMATICITY_MODEL: Convention = Convention {
    id: "fchem.aromaticity.kekule-resonance",
    version: 1,
};

/// Assign single and double orders to every aromatic bond, on a copy.
pub(crate) fn kekulize(graph: &MolGraph) -> Result<MolGraph, Refusal> {
    let n = graph.vertex_count();
    let bonds = graph.bonds();
    let mut aromatic = vec![false; n];
    for bond in bonds.iter().filter(|b| b.order == BondOrder::Aromatic) {
        aromatic[bond.a] = true;
        aromatic[bond.b] = true;
    }
    if !aromatic.iter().any(|a| *a) {
        return Ok(graph.clone());
    }
    let table = table_or_refusal()?;
    let heavy = heavy_adjacency(graph);
    let is_bridge = bridges(&heavy, bonds.len());
    let mut needs_pi = vec![false; n];
    for v in (0..n).filter(|&v| aromatic[v]) {
        let Vertex::Atom(atom) = graph.vertices()[v] else {
            return Err(Refusal::valence(
                Some(v),
                format!("attachment site {v} cannot carry an aromatic bond"),
            ));
        };
        let in_ring = heavy[v].iter().any(|(_, bond)| !is_bridge[*bond]);
        if !in_ring {
            return Err(Refusal::valence(
                Some(v),
                format!(
                    "aromatic atom {v} ({}) is in no ring; the declared model assigns aromatic bonds only within rings",
                    atom.symbol()
                ),
            ));
        }
        let mut s = u32::from(atom.hydrogens);
        for &(_, bond) in graph.neighbors(v) {
            s += bonds[bond].order.kekule_valence().unwrap_or(1);
        }
        let Some(allowed) = table.allowed(atom.atomic_number(), atom.charge) else {
            return Err(Refusal::valence(
                Some(v),
                format!(
                    "aromatic atom {v} ({}, charge {:+}) has no allowed-valence row",
                    atom.symbol(),
                    atom.charge
                ),
            ));
        };
        let has = |value: u32| allowed.iter().any(|a| u32::from(*a) == value);
        if has(s) {
            continue;
        }
        if has(s + 1) {
            needs_pi[v] = true;
        } else {
            return Err(Refusal::valence(
                Some(v),
                format!(
                    "aromatic atom {v} ({}, charge {:+}) has valence {s} without a π bond and {} with one; allowed {:?}",
                    atom.symbol(),
                    atom.charge,
                    s + 1,
                    allowed
                ),
            ));
        }
    }
    let mut adj = vec![Vec::new(); n];
    for bond in bonds.iter().filter(|b| b.order == BondOrder::Aromatic) {
        if needs_pi[bond.a] && needs_pi[bond.b] {
            adj[bond.a].push(bond.b);
            adj[bond.b].push(bond.a);
        }
    }
    let mate = Matcher::new(&adj).maximum(&needs_pi);
    if let Some(v) = (0..n).find(|&v| needs_pi[v] && mate[v] == NONE) {
        return Err(Refusal::valence(
            Some(v),
            format!(
                "the aromatic system containing atom {v} has no Kekulé assignment under {}",
                AROMATICITY_MODEL
            ),
        ));
    }
    let new_bonds: Vec<Bond> = bonds
        .iter()
        .map(|bond| {
            if bond.order != BondOrder::Aromatic {
                return *bond;
            }
            let order = if mate[bond.a] == bond.b {
                BondOrder::Double
            } else {
                BondOrder::Single
            };
            Bond { order, ..*bond }
        })
        .collect();
    let (vertices, _, tetrahedral, double_bonds, indeterminacy) = graph.clone().into_parts();
    Ok(MolGraph::assemble(
        vertices,
        new_bonds,
        tetrahedral,
        double_bonds,
        indeterminacy,
    ))
}

/// Mark every resonant bond of a Kekulé graph aromatic. Double-bond configurations on a
/// bond that becomes aromatic carry no configuration and are not kept.
pub(crate) fn perceive_resonance(graph: &MolGraph) -> MolGraph {
    let resonant = resonant_bonds(graph);
    if !resonant.iter().any(|r| *r) {
        return graph.clone();
    }
    let (vertices, bonds, tetrahedral, double_bonds, indeterminacy) = graph.clone().into_parts();
    let new_bonds: Vec<Bond> = bonds
        .iter()
        .enumerate()
        .map(|(i, bond)| {
            if resonant[i] {
                Bond {
                    order: BondOrder::Aromatic,
                    ..*bond
                }
            } else {
                *bond
            }
        })
        .collect();
    let probe = MolGraph::assemble(
        vertices.clone(),
        new_bonds.clone(),
        Vec::new(),
        Vec::new(),
        indeterminacy,
    );
    let kept: Vec<_> = double_bonds
        .into_iter()
        .filter(|spec| probe.bond_order(spec.begin, spec.end) == Some(BondOrder::Double))
        .collect();
    MolGraph::assemble(vertices, new_bonds, tetrahedral, kept, indeterminacy)
}

/// Bonds in some but not every perfect matching of the π graph of a Kekulé graph.
pub(crate) fn resonant_bonds(graph: &MolGraph) -> Vec<bool> {
    let n = graph.vertex_count();
    let bonds = graph.bonds();
    let mut doubles = vec![0u32; n];
    let mut higher = vec![false; n];
    let mut partner = vec![NONE; n];
    for bond in bonds {
        match bond.order {
            BondOrder::Double => {
                doubles[bond.a] += 1;
                doubles[bond.b] += 1;
                partner[bond.a] = bond.b;
                partner[bond.b] = bond.a;
            }
            BondOrder::Triple | BondOrder::Quadruple | BondOrder::Aromatic => {
                higher[bond.a] = true;
                higher[bond.b] = true;
            }
            BondOrder::Single => {}
        }
    }
    let simple =
        |v: usize| matches!(graph.vertices()[v], Vertex::Atom(_)) && doubles[v] == 1 && !higher[v];
    let in_pi: Vec<bool> = (0..n).map(|v| simple(v) && simple(partner[v])).collect();
    let mate: Vec<usize> = (0..n)
        .map(|v| if in_pi[v] { partner[v] } else { NONE })
        .collect();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut pi_bonds = Vec::new();
    for (index, bond) in bonds.iter().enumerate() {
        if in_pi[bond.a]
            && in_pi[bond.b]
            && matches!(bond.order, BondOrder::Single | BondOrder::Double)
        {
            adj[bond.a].push(bond.b);
            adj[bond.b].push(bond.a);
            pi_bonds.push(index);
        }
    }
    let mut resonant = vec![false; bonds.len()];
    if pi_bonds.is_empty() {
        return resonant;
    }

    // Components of the π graph and a bipartiteness test for each.
    let mut component = vec![NONE; n];
    let mut colour = vec![0u8; n];
    let mut bipartite = Vec::new();
    for start in 0..n {
        if !in_pi[start] || component[start] != NONE {
            continue;
        }
        let id = bipartite.len();
        let mut ok = true;
        component[start] = id;
        let mut queue = VecDeque::from([start]);
        while let Some(v) = queue.pop_front() {
            for &w in &adj[v] {
                if component[w] == NONE {
                    component[w] = id;
                    colour[w] = colour[v] ^ 1;
                    queue.push_back(w);
                } else if colour[w] == colour[v] {
                    ok = false;
                }
            }
        }
        bipartite.push(ok);
    }

    // Bipartite components: a non-matching edge (u, v) lies on an alternating cycle exactly
    // when mate(u) and v share a strongly connected component of the digraph a -> b for
    // each non-matching edge (mate(a), b).
    let mut arcs: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &index in &pi_bonds {
        let bond = bonds[index];
        if bond.order == BondOrder::Single && bipartite[component[bond.a]] {
            arcs[mate[bond.a]].push(bond.b);
            arcs[mate[bond.b]].push(bond.a);
        }
    }
    let scc = strongly_connected(&arcs);
    for &index in &pi_bonds {
        let bond = bonds[index];
        if bond.order == BondOrder::Single
            && bipartite[component[bond.a]]
            && scc[mate[bond.a]] == scc[bond.b]
        {
            resonant[index] = true;
        }
    }

    // Other components: test each non-matching edge exactly, by searching for a perfect
    // matching of the π graph without its two ends; the symmetric difference with the
    // given matching is a set of alternating cycles, all of whose bonds are resonant.
    let matcher = Matcher::new(&adj);
    for &index in &pi_bonds {
        let bond = bonds[index];
        if bond.order != BondOrder::Single || bipartite[component[bond.a]] || resonant[index] {
            continue;
        }
        let (u, v) = (bond.a, bond.b);
        let mut trial = mate.clone();
        let (mu, mv) = (mate[u], mate[v]);
        for x in [u, v, mu, mv] {
            trial[x] = NONE;
        }
        let mut blocked = vec![false; n];
        blocked[u] = true;
        blocked[v] = true;
        if matcher.augment_from(mu, &mut trial, &blocked) {
            trial[u] = v;
            trial[v] = u;
            for x in 0..n {
                if in_pi[x] && trial[x] != mate[x] {
                    for y in [trial[x], mate[x]] {
                        if let Some(b) = graph.bond_index(x, y) {
                            resonant[b] = true;
                        }
                    }
                }
            }
        }
    }

    // A matching (double) bond is resonant exactly when a resonant single bond meets it.
    let mut resonant_atom = vec![false; n];
    for &index in &pi_bonds {
        if resonant[index] && bonds[index].order == BondOrder::Single {
            resonant_atom[bonds[index].a] = true;
            resonant_atom[bonds[index].b] = true;
        }
    }
    for &index in &pi_bonds {
        let bond = bonds[index];
        if bond.order == BondOrder::Double && (resonant_atom[bond.a] || resonant_atom[bond.b]) {
            resonant[index] = true;
        }
    }
    resonant
}

/// Strongly connected component id per vertex (iterative Tarjan).
fn strongly_connected(arcs: &[Vec<usize>]) -> Vec<usize> {
    let n = arcs.len();
    let mut index = vec![NONE; n];
    let mut low = vec![0usize; n];
    let mut on_stack = vec![false; n];
    let mut stack = Vec::new();
    let mut component = vec![NONE; n];
    let mut next_index = 0;
    let mut next_component = 0;
    let mut call: Vec<(usize, usize)> = Vec::new();
    for start in 0..n {
        if index[start] != NONE {
            continue;
        }
        call.push((start, 0));
        index[start] = next_index;
        low[start] = next_index;
        next_index += 1;
        stack.push(start);
        on_stack[start] = true;
        while let Some(frame) = call.last_mut() {
            let (v, i) = *frame;
            if i < arcs[v].len() {
                frame.1 += 1;
                let w = arcs[v][i];
                if index[w] == NONE {
                    index[w] = next_index;
                    low[w] = next_index;
                    next_index += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    call.push((w, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
            } else {
                call.pop();
                if let Some(&(parent, _)) = call.last() {
                    low[parent] = low[parent].min(low[v]);
                }
                if low[v] == index[v] {
                    while let Some(w) = stack.pop() {
                        on_stack[w] = false;
                        component[w] = next_component;
                        if w == v {
                            break;
                        }
                    }
                    next_component += 1;
                }
            }
        }
    }
    component
}
