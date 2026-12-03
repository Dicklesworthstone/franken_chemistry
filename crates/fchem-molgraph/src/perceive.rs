//! Perception: the declared H convention, the aromaticity model and the valence check,
//! applied once to give a [`Molecule`], the form that is hashed and written.

use crate::aromaticity::{kekulize, perceive_resonance};
use crate::graph::{Bond, BondOrder, DoubleBondSpec, Ligand, MolGraph, TetrahedralSpec, Vertex};
use crate::id::MoleculeId;
use crate::refusal::Refusal;
use crate::rings::{RingInfo, perceive_rings};
use crate::stereo::{StereoAssignment, stereo_assignments};
use crate::valence::check_kekule;

/// A perceived molecular graph: hydrogens under the declared H convention, aromatic bonds
/// exactly the resonant bonds of the declared model, every atom within its allowed
/// valences. Charges, isotopes, components, sites and stereo specifications are those
/// supplied; nothing is repaired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Molecule {
    graph: MolGraph,
}

impl Molecule {
    /// Perceive a graph, or refuse with a typed code (`-VALENCE`, `-STEREO-AMBIG`).
    pub fn perceive(graph: MolGraph) -> Result<Self, Refusal> {
        perceive_inner(graph, true)
    }

    pub fn graph(&self) -> &MolGraph {
        &self.graph
    }

    pub fn into_graph(self) -> MolGraph {
        self.graph
    }

    /// The canonical identity (refuses above the size cap).
    pub fn id(&self) -> Result<MoleculeId, Refusal> {
        MoleculeId::of(self)
    }

    /// Every stereo element with its tri-state (refuses above the size cap, because
    /// stereogenicity is decided with the canonical labelling).
    pub fn stereo_elements(&self) -> Result<Vec<StereoAssignment>, Refusal> {
        stereo_assignments(self)
    }

    pub fn rings(&self) -> RingInfo {
        perceive_rings(&self.graph)
    }

    /// One explicit Kekulé assignment of the aromatic bonds (for the Kekulé writer form).
    pub fn kekule_graph(&self) -> Result<MolGraph, Refusal> {
        kekulize(&self.graph)
    }

    /// Exact elemental, isotope, and formal-charge composition projected from the perceived graph
    /// (harmonized from `origin/main` `composition.rs`). Refuses graphs carrying open attachment sites (`*`).
    pub fn formula(&self) -> fchem_formula::FormulaResult<fchem_formula::Formula> {
        let hydrogen = fchem_formula::Atom {
            element: fchem_formula::Element::from_atomic_number(1)?,
            isotope: None,
        };
        let mut counts = std::collections::BTreeMap::new();
        let mut charge = 0_i128;
        for (idx, vertex) in self.graph.vertices().iter().enumerate() {
            let Some(atom_spec) = vertex.atom() else {
                return Err(fchem_formula::FormulaRefusal::new(
                    fchem_formula::FormulaRefusalCode::CompositionUnclosed,
                    format!(
                        "vertex {idx} is an open repeat-unit attachment site (*), which has no stoichiometric formula"
                    ),
                    "Cap attachment sites or supply a closed molecular graph before projecting a stoichiometric formula.",
                ));
            };
            let atom = fchem_formula::Atom {
                element: atom_spec.nuclide.element,
                isotope: atom_spec.nuclide.isotope,
            };
            let entry = counts.entry(atom).or_insert(0_i128);
            *entry = entry.checked_add(1).ok_or_else(|| {
                fchem_formula::FormulaRefusal::new(
                    fchem_formula::FormulaRefusalCode::Overflow,
                    "atom count overflow projecting graph formula",
                    "Use a smaller closed molecular graph.",
                )
            })?;
            if atom_spec.hydrogens > 0 {
                let h_entry = counts.entry(hydrogen).or_insert(0_i128);
                *h_entry = h_entry
                    .checked_add(i128::from(atom_spec.hydrogens))
                    .ok_or_else(|| {
                        fchem_formula::FormulaRefusal::new(
                            fchem_formula::FormulaRefusalCode::Overflow,
                            "hydrogen count overflow projecting graph formula",
                            "Use a smaller closed molecular graph.",
                        )
                    })?;
            }
            charge = charge
                .checked_add(i128::from(atom_spec.charge))
                .ok_or_else(|| {
                    fchem_formula::FormulaRefusal::new(
                        fchem_formula::FormulaRefusalCode::Overflow,
                        "formal charge overflow projecting graph formula",
                        "Use a smaller closed molecular graph.",
                    )
                })?;
        }
        fchem_formula::Formula::from_counts(counts, charge)
    }
}

/// `resonance = false` is used only by an in-crate planted test (PD-541); the public path
/// always perceives.
pub(crate) fn perceive_inner(graph: MolGraph, resonance: bool) -> Result<Molecule, Refusal> {
    let (folded, back) = fold_plain_hydrogens(graph)?;
    // Refusals name input vertex indices, not the folded ones.
    let remap = |mut refusal: Refusal| {
        if let Some(atom) = refusal.atom {
            refusal.atom = Some(back.get(atom).copied().unwrap_or(atom));
        }
        refusal
    };
    let kekule = kekulize(&folded).map_err(remap)?;
    check_kekule(&kekule).map_err(remap)?;
    let graph = if resonance {
        perceive_resonance(&kekule)
    } else if folded
        .bonds()
        .iter()
        .any(|b| b.order == BondOrder::Aromatic)
    {
        folded
    } else {
        kekule
    };
    Ok(Molecule { graph })
}

/// Fold every plain hydrogen vertex into its neighbour's count (the H convention).
/// Returns the folded graph and, per folded vertex, its input index.
fn fold_plain_hydrogens(graph: MolGraph) -> Result<(MolGraph, Vec<usize>), Refusal> {
    let n = graph.vertex_count();
    let plain: Vec<bool> = (0..n)
        .map(|v| {
            let Vertex::Atom(atom) = graph.vertices()[v] else {
                return false;
            };
            if !atom.is_hydrogen()
                || atom.isotope().is_some()
                || atom.charge != 0
                || atom.hydrogens != 0
                || graph.degree(v) != 1
            {
                return false;
            }
            let (neighbor, bond) = graph.neighbors(v)[0];
            graph.bonds()[bond].order == BondOrder::Single
                && graph.vertices()[neighbor].is_heavy_atom()
        })
        .collect();
    if !plain.iter().any(|p| *p) {
        return Ok((graph, (0..n).collect()));
    }
    let mut added = vec![0u32; n];
    for v in (0..n).filter(|&v| plain[v]) {
        added[graph.neighbors(v)[0].0] += 1;
    }
    let mut new_index = vec![usize::MAX; n];
    let mut back = Vec::new();
    for v in 0..n {
        if !plain[v] {
            new_index[v] = back.len();
            back.push(v);
        }
    }
    let next = back.len();
    let (vertices, bonds, tetrahedral, double_bonds, indeterminacy) = graph.into_parts();
    let mut out_vertices = Vec::with_capacity(next);
    for (v, vertex) in vertices.into_iter().enumerate() {
        if plain[v] {
            continue;
        }
        let vertex = match vertex {
            Vertex::Atom(mut atom) if added[v] > 0 => {
                let total = u32::from(atom.hydrogens) + added[v];
                atom.hydrogens = u8::try_from(total).map_err(|_| {
                    Refusal::valence(Some(v), format!("atom {v} carries {total} hydrogens"))
                })?;
                Vertex::Atom(atom)
            }
            other => other,
        };
        out_vertices.push(vertex);
    }
    let out_bonds: Vec<Bond> = bonds
        .into_iter()
        .filter(|bond| !plain[bond.a] && !plain[bond.b])
        .map(|bond| {
            let (a, b) = (new_index[bond.a], new_index[bond.b]);
            Bond {
                a: a.min(b),
                b: a.max(b),
                order: bond.order,
            }
        })
        .collect();
    let map = |ligand: Ligand| match ligand {
        Ligand::Vertex(v) if plain[v] => Ligand::ImplicitHydrogen,
        Ligand::Vertex(v) => Ligand::Vertex(new_index[v]),
        Ligand::ImplicitHydrogen => Ligand::ImplicitHydrogen,
    };
    let out_tetrahedral: Vec<TetrahedralSpec> = tetrahedral
        .into_iter()
        .map(|spec| TetrahedralSpec {
            center: new_index[spec.center],
            ligands: spec.ligands.map(map),
            chirality: spec.chirality,
        })
        .collect();
    let out_double: Vec<DoubleBondSpec> = double_bonds
        .into_iter()
        .map(|spec| DoubleBondSpec {
            begin: new_index[spec.begin],
            end: new_index[spec.end],
            begin_ref: map(spec.begin_ref),
            end_ref: map(spec.end_ref),
            config: spec.config,
        })
        .collect();
    let folded = MolGraph::assemble(
        out_vertices,
        out_bonds,
        out_tetrahedral,
        out_double,
        indeterminacy,
    );
    folded.validate_stereo().map_err(|error| {
        Refusal::stereo(
            None,
            format!("after folding explicit hydrogens under the H convention: {error}"),
        )
    })?;
    Ok((folded, back))
}

#[cfg(test)]
mod tests {
    //! The PD-541 planted arm of G-VV-CG3-11 (BD-036.13). It lives in the crate because it
    //! needs the private switch that turns resonance perception off; the honest arms are in
    //! `tests/cg3_11_paths.rs`. Green proves the gate's aromatic-versus-Kekulé check fails
    //! when perception does not unify the two spellings.
    use super::*;
    use crate::smiles::parse_smiles;

    const PAIRS: [(&str, &str); 3] = [
        ("c1ccccc1", "C1=CC=CC=C1"),
        ("c1ccc2ccccc2c1", "C1=CC=C2C=CC=CC2=C1"),
        ("c1ccncc1", "C1=CC=NC=C1"),
    ];

    fn id(text: &str, resonance: bool) -> MoleculeId {
        perceive_inner(parse_smiles(text).unwrap(), resonance)
            .unwrap()
            .id()
            .unwrap()
    }

    #[test]
    fn cg3_11_planted_pd541_unperceived_aromaticity_fails() {
        // Honest control: with the declared model both spellings give one id.
        for (aromatic, kekule) in PAIRS {
            assert_eq!(
                id(aromatic, true),
                id(kekule, true),
                "{aromatic} / {kekule}"
            );
        }
        // Planted: perception without the resonance step keeps each spelling's bond orders,
        // so the aromatic and Kekulé paths disagree on every pair and the gate fails.
        let disagreements = PAIRS
            .iter()
            .filter(|(aromatic, kekule)| id(aromatic, false) != id(kekule, false))
            .count();
        assert_eq!(
            disagreements,
            PAIRS.len(),
            "PD-541 escaped the CG3-11 check"
        );
    }
}
