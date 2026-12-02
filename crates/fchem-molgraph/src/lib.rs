//! Canonical identities for bounded, closed-shell, fixed-bond molecular graphs.
//! All stereochemistry is unassigned. A caller with specified stereo must use
//! a representation that retains it. Bond orders and isotope labels are exact.

#![forbid(unsafe_code)]

pub mod smiles;

mod composition;
mod cyclic;
pub use cyclic::MAX_CANONICAL_WORK;

mod repeat;
pub use repeat::{AttachmentSite, RepeatUnit};

use fchem_elements::codec::{Canonical, Encoder, Id, IdKind};
use fchem_elements::{Element, Refusal, RefusalCode, Result};
use std::collections::{BTreeSet, VecDeque};

/// Bound all submitted vertices, including separately submitted hydrogen atoms.
pub const MAX_ATOMS: usize = 200;
/// Maximum bonds under the supported four-valent closed-shell rules.
pub const MAX_BONDS: usize = 2 * MAX_ATOMS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Atom {
    pub element: Element,
    pub isotope: Option<u16>,
    pub charge: i8,
    /// Unlabelled attached hydrogen atoms that have no separate graph vertex.
    pub hydrogens: u8,
}

impl Atom {
    /// Bond-order sum including hydrogens required by this restricted model.
    pub fn closed_shell_valence(element: Element, charge: i8) -> Result<u8> {
        match (element.atomic_number(), charge) {
            (1 | 9 | 17 | 35 | 53, 0) | (8, -1) => Ok(1),
            (8, 0) | (7, -1) => Ok(2),
            (7, 0) | (8, 1) => Ok(3),
            (6, 0) | (7, 1) => Ok(4),
            (1, 1 | -1) | (9 | 17 | 35 | 53, -1) => Ok(0),
            _ => Err(unsupported(format!(
                "no closed-shell rule in this subset for {element} with charge {charge}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum BondOrder {
    Single = 1,
    Double = 2,
    Triple = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bond {
    pub a: usize,
    pub b: usize,
    pub order: BondOrder,
}

pub enum MoleculeKind {}
impl IdKind for MoleculeKind {
    const KIND: &'static str = "molecule";
}
pub type MoleculeId = Id<MoleculeKind>;

/// A constitution with unspecified stereochemistry. Getter indices refer to
/// the graph after attached ordinary hydrogens are folded into atom counts.
#[derive(Debug, Clone)]
pub struct Molecule {
    atoms: Vec<Atom>,
    bonds: Vec<Bond>,
    // Sorted, self-delimiting canonical graph codes, one per component.
    components: Vec<Vec<u8>>,
}

impl Molecule {
    pub fn new(atoms: Vec<Atom>, bonds: Vec<Bond>) -> Result<Self> {
        validate_graph(&atoms, &bonds, &[])?;
        let (atoms, bonds) = fold_hydrogens(atoms, bonds, &mut []);
        let components = canonical_components(&atoms, &bonds, None)?;
        Ok(Self {
            atoms,
            bonds,
            components,
        })
    }

    pub fn atoms(&self) -> &[Atom] {
        &self.atoms
    }

    pub fn bonds(&self) -> &[Bond] {
        &self.bonds
    }

    pub fn id(&self) -> Result<MoleculeId> {
        MoleculeId::of(self)
    }
}

impl PartialEq for Molecule {
    fn eq(&self, other: &Self) -> bool {
        self.components == other.components
    }
}
impl Eq for Molecule {}

impl Canonical for Molecule {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        let cyclic = self.components.iter().any(|code| code[0] == 255);
        encoder.record(
            if cyclic {
                "molecule.fixed-bonds.v2"
            } else {
                "molecule.forest.v1"
            },
            |e| {
                e.text("hydrogen.attached-unlabelled-count.v1")?;
                e.text("stereo.unassigned.v1")?;
                e.text(if cyclic {
                    "aromaticity.unperceived.fixed-bonds.v1"
                } else {
                    "aromaticity.none.acyclic.v1"
                })?;
                e.text("tautomer.as-entered.v1")?;
                e.sequence(|e| {
                    for component in &self.components {
                        e.bytes(component)?;
                    }
                    Ok(())
                })
            },
        )
    }
}

fn validate_graph(atoms: &[Atom], bonds: &[Bond], sites: &[AttachmentSite]) -> Result<()> {
    if atoms.is_empty() {
        return Err(syntax("molecule requires at least one atom"));
    }
    if atoms.len().saturating_add(sites.len()) > MAX_ATOMS {
        return Err(Refusal::new(
            RefusalCode::GraphSizeCap,
            "more than 200 submitted atom vertices",
            "Use a graph representation supporting this size; do not omit atoms.",
        ));
    }
    if bonds.len() > MAX_BONDS {
        return Err(unsupported("the bounded graph supports at most 400 bonds"));
    }
    let mut order_sums = vec![0u16; atoms.len()];
    let mut edges = BTreeSet::new();
    for bond in bonds {
        if bond.a >= atoms.len() || bond.b >= atoms.len() || bond.a == bond.b {
            return Err(syntax("invalid bond endpoint or self bond"));
        }
        if !edges.insert((bond.a.min(bond.b), bond.a.max(bond.b))) {
            return Err(syntax("duplicate bond; specify the bond order once"));
        }
        order_sums[bond.a] += bond.order as u16;
        order_sums[bond.b] += bond.order as u16;
    }
    for site in sites {
        let host = atoms
            .get(site.atom)
            .ok_or_else(|| syntax("invalid attachment-site atom index"))?;
        if host.element.atomic_number() == 1 {
            return Err(unsupported(
                "a repeat-unit port must attach to a non-hydrogen atom",
            ));
        }
        order_sums[site.atom] += 1;
    }
    for (i, atom) in atoms.iter().enumerate() {
        if atom.isotope == Some(0) {
            return Err(syntax("isotope mass number must be positive"));
        }
        if atom.element.atomic_number() == 1 && atom.hydrogens != 0 {
            return Err(unsupported(
                "hydrogen bound to hydrogen requires separate vertices",
            ));
        }
        let valence = Atom::closed_shell_valence(atom.element, atom.charge)?;
        let sum = order_sums[i] + u16::from(atom.hydrogens);
        if sum != u16::from(valence) {
            return Err(Refusal::new(
                RefusalCode::SmilesValence,
                format!(
                    "atom {i} ({}) has bond-order sum {sum}, expected {valence}",
                    atom.element
                ),
                "Check bond orders, attached hydrogens and charge; radicals and unsupported valences require another representation.",
            ));
        }
    }
    Ok(())
}

fn unsupported(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::SmilesUnsupported,
        reason,
        "Use a representation supporting this chemistry; do not discard unsupported structure.",
    )
}

fn syntax(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::SmilesSyntax,
        reason,
        "Supply a complete labelled graph with valid atom indices, isotope labels and non-repeated bonds.",
    )
}

/// Only a validated neutral, unlabelled hydrogen with one heavy-atom bond
/// is equivalent to a count on that neighbour. H2, isotope-H and ions survive.
fn fold_hydrogens(
    mut atoms: Vec<Atom>,
    mut bonds: Vec<Bond>,
    sites: &mut [AttachmentSite],
) -> (Vec<Atom>, Vec<Bond>) {
    let mut folded = vec![false; atoms.len()];
    bonds.retain(|bond| {
        for (h, host) in [(bond.a, bond.b), (bond.b, bond.a)] {
            if atoms[h].element.atomic_number() == 1
                && atoms[h].charge == 0
                && atoms[h].isotope.is_none()
                && atoms[host].element.atomic_number() != 1
            {
                atoms[host].hydrogens += 1;
                folded[h] = true;
                return false;
            }
        }
        true
    });
    let mut indices = vec![0; atoms.len()];
    let mut kept = Vec::with_capacity(atoms.len());
    for (i, atom) in atoms.into_iter().enumerate() {
        if !folded[i] {
            indices[i] = kept.len();
            kept.push(atom);
        }
    }
    for bond in &mut bonds {
        bond.a = indices[bond.a];
        bond.b = indices[bond.b];
    }
    for site in sites {
        site.atom = indices[site.atom];
    }
    (kept, bonds)
}

type Neighbours = Vec<Vec<(usize, BondOrder)>>;

fn canonical_components(
    atoms: &[Atom],
    bonds: &[Bond],
    ports: Option<&[u8]>,
) -> Result<Vec<Vec<u8>>> {
    let mut neighbours: Neighbours = vec![Vec::new(); atoms.len()];
    for bond in bonds {
        neighbours[bond.a].push((bond.b, bond.order));
        neighbours[bond.b].push((bond.a, bond.order));
    }
    let mut visited = vec![false; atoms.len()];
    let mut degrees: Vec<_> = neighbours.iter().map(Vec::len).collect();
    let mut codes = Vec::new();
    let mut work = MAX_CANONICAL_WORK;
    for start in 0..atoms.len() {
        if visited[start] {
            continue;
        }
        let mut leaves = VecDeque::new();
        let mut count = 0;
        let mut degree_sum = 0;
        let mut pending = vec![start];
        let mut component = Vec::new();
        visited[start] = true;
        while let Some(i) = pending.pop() {
            component.push(i);
            count += 1;
            degree_sum += degrees[i];
            if degrees[i] <= 1 {
                leaves.push_back(i);
            }
            for &(j, _) in &neighbours[i] {
                if !visited[j] {
                    visited[j] = true;
                    pending.push(j);
                }
            }
        }
        if degree_sum != 2 * (count - 1) {
            // 0..99 are the ring labels in the supported OpenSMILES grammar.
            // Bounding the cycle rank guarantees the infallible writer has a
            // distinct label for every non-tree edge of one component.
            if degree_sum / 2 + 1 - count > 100 {
                return Err(unsupported(
                    "a component exceeds the 100 ring-closure limit",
                ));
            }
            codes.push(cyclic::canonical_code(
                &component,
                atoms,
                &neighbours,
                ports,
                degree_sum == 2 * count,
                &mut work,
            )?);
            continue;
        }
        // Removing full layers of leaves identifies the unique centre or
        // adjacent pair of centres, independently of input numbering.
        while count > 2 {
            let layer = leaves.len();
            count -= layer;
            for _ in 0..layer {
                let i = leaves.pop_front().expect("one leaf per layer entry");
                for &(j, _) in &neighbours[i] {
                    if degrees[j] > 1 {
                        degrees[j] -= 1;
                        if degrees[j] == 1 {
                            leaves.push_back(j);
                        }
                    }
                }
            }
        }
        let code = leaves
            .into_iter()
            .map(|centre| rooted_code(centre, None, atoms, &neighbours, ports))
            .min()
            .expect("every nonempty tree has a centre");
        codes.push(code);
    }
    codes.sort_unstable();
    Ok(codes)
}

/// Prefix tree grammar: atomic number, u16 LE isotope (zero = absent),
/// i8 charge, H count, child count; then sorted (bond order, child tree)
/// records. Fixed-width node fields plus child arity give unique decoding.
fn rooted_code(
    i: usize,
    parent: Option<usize>,
    atoms: &[Atom],
    neighbours: &Neighbours,
    ports: Option<&[u8]>,
) -> Vec<u8> {
    let atom = atoms[i];
    let mut children = Vec::new();
    for &(j, order) in &neighbours[i] {
        if Some(j) != parent {
            children.push((order, rooted_code(j, Some(i), atoms, neighbours, ports)));
        }
    }
    children.sort_unstable();
    let mut output = vec![atom.element.atomic_number()];
    output.extend_from_slice(&atom.isotope.unwrap_or(0).to_le_bytes());
    output.extend_from_slice(&[atom.charge as u8, atom.hydrogens, children.len() as u8]);
    if let Some(counts) = ports {
        output.push(counts[i]);
    }
    for (order, code) in children {
        output.push(order as u8);
        output.extend(code);
    }
    output
}
