//! Canonical SMILES under the molecule identity conventions (§13.3, BD-182.05).

use super::write::{unspellable_aromatic_vertex, write_checked};
use super::{AromaticForm, SmilesOutput, WriteError};
use crate::aromaticity::kekulize;
use crate::graph::{Indeterminacy, MolGraph};
use crate::id::check_size_cap;
use crate::perceive::Molecule;
use crate::stereo::{StereoElement, StereoState, classify};
use std::collections::BTreeSet;

/// Write SMILES in the canonical atom numbering used for `MoleculeId`. The
/// returned `atom_order` maps each output atom back to the input molecule.
/// Selecting `Kekule` makes the matching deterministic in that same numbering.
pub fn write_canonical_smiles(
    molecule: &Molecule,
    form: AromaticForm,
) -> Result<SmilesOutput, WriteError> {
    let graph = molecule.graph();
    if graph.indeterminacy() != Indeterminacy::default() {
        return Err(WriteError::IndeterminacyNotRepresentable);
    }
    check_size_cap(graph).map_err(WriteError::Canonicalization)?;
    if form == AromaticForm::Perceived
        && let Some(atom) = unspellable_aromatic_vertex(graph)
    {
        return Err(WriteError::NotRepresentable {
            atom,
            reason: "no aromatic symbol for this element; request the Kekulé form".into(),
        });
    }
    let classified = classify(graph);
    let lab = classified.canonical.lab;
    let mut rank = vec![0; lab.len()];
    for (position, &vertex) in lab.iter().enumerate() {
        rank[vertex as usize] = position;
    }
    let specified: BTreeSet<_> = classified
        .assignments
        .into_iter()
        .filter(|a| a.state == StereoState::Specified)
        .map(|a| a.element)
        .collect();

    // Only configurations in the certificate determine the canonical spelling.
    // An '@' on an atom with identical ligands, for example, has no handedness.
    let omitted =
        specified.len() < graph.tetrahedral_specs().len() + graph.double_bond_specs().len();
    let relabeled = graph
        .relabeled(&rank)
        .map_err(|e| WriteError::SelfCheck(e.to_string()))?;
    let mut tetra = relabeled.normalized_tetrahedral();
    tetra.retain(|t| {
        specified.contains(&StereoElement::Tetrahedral {
            center: lab[t.center] as usize,
        })
    });
    let mut double = relabeled.normalized_double_bonds();
    double.retain(|d| {
        let (a, b) = (lab[d.begin] as usize, lab[d.end] as usize);
        specified.contains(&StereoElement::DoubleBond {
            begin: a.min(b),
            end: a.max(b),
        })
    });
    let (vertices, mut bonds, _, _, flags) = relabeled.into_parts();
    // Matchers must see canonical edge order as well as canonical atom numbers.
    bonds.sort_unstable();
    let ordered = MolGraph::assemble(vertices, bonds, tetra, double, flags);
    if omitted && classify(&ordered).canonical.certificate != classified.canonical.certificate {
        return Err(WriteError::SelfCheck(
            "omitting a stereo marker would change the molecule identity".into(),
        ));
    }

    let mut output = match form {
        AromaticForm::Perceived => write_checked(&ordered),
        AromaticForm::Kekule => kekulize(&ordered)
            .map_err(WriteError::Kekule)
            .and_then(|kekule| write_checked(&kekule)),
    }
    .map_err(|mut error| {
        match &mut error {
            WriteError::NotRepresentable { atom, .. }
            | WriteError::StereoNotExpressible { atom, .. } => *atom = lab[*atom] as usize,
            WriteError::Kekule(refusal) => {
                refusal.atom = refusal.atom.map(|atom| lab[atom] as usize)
            }
            _ => {}
        }
        error
    })?;
    for atom in &mut output.atom_order {
        *atom = lab[*atom] as usize;
    }
    Ok(output)
}
