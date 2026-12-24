//! Stereo elements and their tri-state (plan §13.3 "stereo indeterminacy is explicit";
//! BD-036.06, INV-ID-10, INV-RUNG-08).
//!
//! Every candidate stereo element has one of three states: `Specified`,
//! `UnspecifiedPossible` (not given, and the structure admits a configuration that changes
//! the molecule) or `NotStereogenic` (no configuration of it changes the molecule). The
//! state is encoded in the identity, so "unknown" is never collapsed into "known" or into
//! "absent".
//!
//! Candidates are structural. A tetrahedral candidate is an atom with exactly four ligands
//! (neighbours plus counted hydrogens) and at most one hydrogen. A double-bond candidate is
//! a double bond, not in a ring of fewer than eight atoms, whose two ends are atoms with
//! one or two ligands besides the partner, at most one hydrogen and no other multiple
//! bond. Configurations on other elements (three-ligand centres such as sulfoxides,
//! cumulenes, double bonds in small rings) are not encoded in v1.
//!
//! **Specified elements.** A specification that changes nothing (flipping it gives a
//! graph isomorphic to the original, stereo included) is dropped so the element re-enters
//! the unspecified pool (becoming `NotStereogenic` when genuinely achiral, or
//! `UnspecifiedPossible` when part of an unresolved conditionally stereogenic pair such
//! as 1,4-dimethylcyclohexane with only one centre marked). Dropping runs in rounds, each
//! removing at once every specification that is meaningless given the current set, so the
//! result does not depend on input order. A specification whose ligands lie in pairwise
//! distinct cells of the stereo-free equitable partition is kept without the flip test:
//! any isomorphism maps the element to one in its orbit, and some power of it fixes the
//! element and, the ligands being in distinct orbits, each ligand, so it preserves the
//! configuration and cannot undo a flip.
//!
//! **Unspecified elements.** Distinct ligand cells (as above) give `UnspecifiedPossible`.
//! Otherwise the element is configured alone, then with each other unresolved candidate of
//! its component configured both ways; if flipping it changes the certificate in any of
//! these, it is `UnspecifiedPossible`, otherwise `NotStereogenic`. This catches
//! pseudo-asymmetric centres and ring cis/trans pairs (1,4-disubstituted cyclohexanes). It
//! is not a complete stereoisomer enumeration: an element whose stereogenicity needs three
//! or more other elements configured together is reported `NotStereogenic`. That limit is
//! declared in CONTRACT.md.

use crate::canon::{
    Canonical, ColoredGraph, NOT_STEREOGENIC, POSSIBLE, Prepared, Setting, Settings,
    canonicalize_prepared, prepare, setting_byte,
};
use crate::graph::{BondOrder, Chirality, DoubleBondConfig, Ligand, MolGraph, Vertex};
use crate::id::check_size_cap;
use crate::perceive::Molecule;
use crate::refusal::Refusal;
use crate::rings::{heavy_adjacency, in_fixed_ring};
use std::collections::{BTreeMap, BTreeSet};

/// A stereo element of a graph, named by its input vertex indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StereoElement {
    Tetrahedral { center: usize },
    DoubleBond { begin: usize, end: usize },
}

/// The tri-state of one stereo element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StereoState {
    Specified,
    UnspecifiedPossible,
    NotStereogenic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StereoAssignment {
    pub element: StereoElement,
    pub state: StereoState,
}

/// The graph as canonicalization sees it (stereo-free colouring).
pub(crate) fn colored_graph(graph: &MolGraph) -> ColoredGraph {
    let attrs = graph
        .vertices()
        .iter()
        .map(|vertex| match vertex {
            Vertex::Atom(atom) => {
                let iso = atom.isotope().unwrap_or(0).to_le_bytes();
                [
                    0,
                    atom.atomic_number(),
                    iso[0],
                    iso[1],
                    atom.charge as u8,
                    atom.hydrogens,
                ]
            }
            Vertex::AttachmentSite => [1, 0, 0, 0, 0, 0],
        })
        .collect();
    let bonds = graph
        .bonds()
        .iter()
        .map(|bond| (bond.a as u32, bond.b as u32, bond.order.code()))
        .collect();
    ColoredGraph::new(attrs, bonds)
}

#[derive(Clone, Debug)]
struct Candidate {
    element: StereoElement,
    /// Vertex (tetrahedral) or bond index (double bond).
    slot: usize,
    /// Tetrahedral: the four ligands. Double bond: begin ligands, then end ligands.
    ligands: Vec<Ligand>,
    begin_count: usize,
    component: usize,
}

/// Classification result: canonical labelling, assignments, and (for tests) colored graph/settings.
pub(crate) struct Classified {
    #[cfg(test)]
    pub(crate) colored: ColoredGraph,
    #[cfg(test)]
    pub(crate) settings: Settings,
    pub(crate) canonical: Canonical,
    pub(crate) assignments: Vec<StereoAssignment>,
}

fn is_double_candidate(graph: &MolGraph, heavy: &[Vec<(usize, usize)>], bond_index: usize) -> bool {
    let bond = graph.bonds()[bond_index];
    if bond.order != BondOrder::Double {
        return false;
    }
    for (end, partner) in [(bond.a, bond.b), (bond.b, bond.a)] {
        let Vertex::Atom(atom) = graph.vertices()[end] else {
            return false;
        };
        if atom.hydrogens > 1 {
            return false;
        }
        let ligands = graph.end_ligands(end, partner);
        if ligands.is_empty() || ligands.len() > 2 {
            return false;
        }
        let other_multiple = graph
            .neighbors(end)
            .iter()
            .any(|&(_, b)| b != bond_index && graph.bonds()[b].order != BondOrder::Single);
        if other_multiple {
            return false;
        }
    }
    !in_fixed_ring(graph, heavy, bond_index)
}

fn candidates(graph: &MolGraph, components: &[usize]) -> Vec<Candidate> {
    let heavy = heavy_adjacency(graph);
    let mut out = Vec::new();
    for (v, vertex) in graph.vertices().iter().enumerate() {
        let Vertex::Atom(atom) = vertex else {
            continue;
        };
        if atom.hydrogens <= 1 && graph.ligand_count(v) == 4 {
            let mut ligands: Vec<Ligand> = graph
                .neighbors(v)
                .iter()
                .map(|&(w, _)| Ligand::Vertex(w))
                .collect();
            if atom.hydrogens == 1 {
                ligands.push(Ligand::ImplicitHydrogen);
            }
            out.push(Candidate {
                element: StereoElement::Tetrahedral { center: v },
                slot: v,
                ligands,
                begin_count: 4,
                component: components[v],
            });
        }
    }
    for (index, bond) in graph.bonds().iter().enumerate() {
        if is_double_candidate(graph, &heavy, index) {
            let mut ligands = graph.end_ligands(bond.a, bond.b);
            let begin_count = ligands.len();
            ligands.extend(graph.end_ligands(bond.b, bond.a));
            out.push(Candidate {
                element: StereoElement::DoubleBond {
                    begin: bond.a,
                    end: bond.b,
                },
                slot: index,
                ligands,
                begin_count,
                component: components[bond.a],
            });
        }
    }
    out
}

fn pair(ligands: &[Ligand]) -> [Option<Ligand>; 2] {
    [ligands.first().copied(), ligands.get(1).copied()]
}

/// An arbitrary but explicit configuration of a candidate.
fn arbitrary(candidate: &Candidate) -> Setting {
    match candidate.element {
        StereoElement::Tetrahedral { .. } => Setting::Tetra {
            ligands: [
                candidate.ligands[0],
                candidate.ligands[1],
                candidate.ligands[2],
                candidate.ligands[3],
            ],
            chirality: Chirality::Anticlockwise,
        },
        StereoElement::DoubleBond { .. } => {
            let (begin, end) = candidate.ligands.split_at(candidate.begin_count);
            Setting::Double {
                begin_ref: begin[0],
                end_ref: end[0],
                begin_ligands: pair(begin),
                end_ligands: pair(end),
                config: DoubleBondConfig::Cis,
            }
        }
    }
}

fn flipped(setting: Setting) -> Setting {
    match setting {
        Setting::Tetra { ligands, chirality } => Setting::Tetra {
            ligands,
            chirality: chirality.flipped(),
        },
        Setting::Double {
            begin_ref,
            end_ref,
            begin_ligands,
            end_ligands,
            config,
        } => Setting::Double {
            begin_ref,
            end_ref,
            begin_ligands,
            end_ligands,
            config: config.flipped(),
        },
        other => other,
    }
}

/// True when the ligands provably keep any configuration distinct (see module docs).
fn distinct_cells(candidate: &Candidate, cells: &[u32]) -> bool {
    let cell = |ligand: &Ligand| match ligand {
        Ligand::ImplicitHydrogen => u32::MAX,
        Ligand::Vertex(v) => cells[*v],
    };
    match candidate.element {
        StereoElement::Tetrahedral { .. } => {
            let l = &candidate.ligands;
            let (a, b, c, d) = (cell(&l[0]), cell(&l[1]), cell(&l[2]), cell(&l[3]));
            a != b && a != c && a != d && b != c && b != d && c != d
        }
        StereoElement::DoubleBond { .. } => {
            let (begin, end) = candidate.ligands.split_at(candidate.begin_count);
            [begin, end]
                .iter()
                .all(|side| side.len() < 2 || cell(&side[0]) != cell(&side[1]))
        }
    }
}

/// Canonical inverse permutations of two equal-certificate configurations.
struct Witness {
    base_pos: Vec<u32>,
    flip_pos: Vec<u32>,
}

fn positions(lab: &[u32]) -> Vec<u32> {
    let mut pos = vec![0u32; lab.len()];
    for (i, &v) in lab.iter().enumerate() {
        pos[v as usize] = i as u32;
    }
    pos
}

#[inline]
fn set_slot(settings: &mut Settings, candidate: &Candidate, setting: Setting) {
    match candidate.element {
        StereoElement::Tetrahedral { .. } => settings.tetra[candidate.slot] = setting,
        StereoElement::DoubleBond { .. } => settings.double[candidate.slot] = setting,
    }
}

/// True when flipping `candidate` leaves the canonical certificate unchanged against `base_cert`.
fn flip_matches_base(
    prepared: &Prepared<'_>,
    work: &mut Settings,
    base_cert: &[u8],
    candidate: &Candidate,
    setting: Setting,
) -> bool {
    set_slot(work, candidate, flipped(setting));
    let flip = canonicalize_prepared(prepared, work);
    set_slot(work, candidate, setting);
    base_cert == flip.certificate
}

/// Flip candidate `target` against `base_cert` (already canonicalized for `work`): `None`
/// when flipping changes the canonical certificate, otherwise the equal-certificate witness.
fn flip_against_base(
    prepared: &Prepared<'_>,
    work: &mut Settings,
    base_lab: &[u32],
    base_cert: &[u8],
    candidate: &Candidate,
    setting: Setting,
) -> Option<Witness> {
    set_slot(work, candidate, flipped(setting));
    let flip = canonicalize_prepared(prepared, work);
    set_slot(work, candidate, setting);
    (base_cert == flip.certificate).then(|| Witness {
        base_pos: positions(base_lab),
        flip_pos: positions(&flip.lab),
    })
}

fn flip_test(
    prepared: &Prepared<'_>,
    work: &mut Settings,
    candidate: &Candidate,
    setting: Setting,
) -> Option<Witness> {
    set_slot(work, candidate, setting);
    let base = canonicalize_prepared(prepared, work);
    let witness = flip_against_base(
        prepared,
        work,
        &base.lab,
        &base.certificate,
        candidate,
        setting,
    );
    set_slot(work, candidate, Setting::State(0));
    witness
}

/// Exact O(1) certificate invariance check when `witness` already equates `(trial)` and
/// `(with_flipped(trial, target))`, and `pair_trial` adds only `other` (which was `State(0)`).
///
/// Since `base.certificate == flip.certificate` prior to adding `other`, every byte outside
/// `other`'s single canonical vertex or bond slot matches; adding a non-zero `Setting` (`3`
/// or `4`) to `other` preserves equality iff `other` occupies the identical canonical slot
/// with the identical relative parity byte under both canonical orderings.
fn witnessed_unchanged(witness: &Witness, other: &Candidate, other_setting: Setting) -> bool {
    let b1 = setting_byte(&other_setting, &witness.base_pos);
    let b2 = setting_byte(&other_setting, &witness.flip_pos);
    if b1 != b2 {
        return false;
    }
    match other.element {
        StereoElement::Tetrahedral { center } => {
            witness.base_pos[center] == witness.flip_pos[center]
        }
        StereoElement::DoubleBond { begin, end } => {
            let b_lo = witness.base_pos[begin].min(witness.base_pos[end]);
            let b_hi = witness.base_pos[begin].max(witness.base_pos[end]);
            let f_lo = witness.flip_pos[begin].min(witness.flip_pos[end]);
            let f_hi = witness.flip_pos[begin].max(witness.flip_pos[end]);
            (b_lo, b_hi) == (f_lo, f_hi)
        }
    }
}

type Chosen = BTreeMap<usize, (StereoElement, Setting)>;

fn spec_settings(graph: &MolGraph, all: &[Candidate]) -> Chosen {
    let mut by_center = BTreeMap::new();
    for spec in graph.tetrahedral_specs() {
        by_center.insert(spec.center, *spec);
    }
    let mut by_bond = BTreeMap::new();
    for spec in graph.double_bond_specs() {
        by_bond.insert((spec.begin.min(spec.end), spec.begin.max(spec.end)), *spec);
    }
    let mut chosen = BTreeMap::new();
    for (index, candidate) in all.iter().enumerate() {
        match candidate.element {
            StereoElement::Tetrahedral { center } => {
                if let Some(spec) = by_center.get(&center) {
                    chosen.insert(
                        index,
                        (
                            candidate.element,
                            Setting::Tetra {
                                ligands: spec.ligands,
                                chirality: spec.chirality,
                            },
                        ),
                    );
                }
            }
            StereoElement::DoubleBond { begin, end } => {
                if let Some(spec) = by_bond.get(&(begin, end)) {
                    let (b, e, br, er) = if spec.begin == begin {
                        (begin, end, spec.begin_ref, spec.end_ref)
                    } else {
                        (begin, end, spec.end_ref, spec.begin_ref)
                    };
                    chosen.insert(
                        index,
                        (
                            candidate.element,
                            Setting::Double {
                                begin_ref: br,
                                end_ref: er,
                                begin_ligands: pair(&graph.end_ligands(b, e)),
                                end_ligands: pair(&graph.end_ligands(e, b)),
                                config: spec.config,
                            },
                        ),
                    );
                }
            }
        }
    }
    chosen
}

/// Classify every stereo element of a perceived graph. Callers apply the size cap first.
pub(crate) fn classify(graph: &MolGraph) -> Classified {
    classify_inner(graph, true)
}

fn classify_inner(graph: &MolGraph, local_flips: bool) -> Classified {
    let colored = colored_graph(graph);
    let prepared = prepare(&colored);
    let cells = prepared.cells();
    let components = graph.components();
    let all = candidates(graph, &components);
    // A flip changes just one component. Isomorphism compares multisets of connected
    // components, so identical spectators cancel even when they are copies of the
    // active component. A local witness extends by the identity on all spectators.
    // The final labelling below must still search the entire unrestricted graph.
    let mut trials = BTreeMap::new();
    if local_flips && components.iter().any(|&c| c != 0) {
        for candidate in &all {
            if !distinct_cells(candidate, cells) {
                let c = candidate.component;
                trials
                    .entry(c)
                    .or_insert_with(|| prepared.for_flip(&components, c));
            }
        }
    }
    let trial = |i: usize| trials.get(&all[i].component).unwrap_or(&prepared);
    let n = graph.vertex_count();
    let m = graph.bonds().len();
    let mut specified = spec_settings(graph, &all);
    let mut work_settings = Settings::empty(n, m);
    for (index, (_, setting)) in &specified {
        set_slot(&mut work_settings, &all[*index], *setting);
    }
    let mut states: BTreeMap<usize, StereoState> = BTreeMap::new();

    // Specified elements: drop meaningless specifications in order-independent rounds.
    loop {
        let undecided: Vec<usize> = specified
            .keys()
            .copied()
            .filter(|&i| !distinct_cells(&all[i], cells))
            .collect();
        if undecided.is_empty() {
            break;
        }
        // All comparisons in a round see the same set of specifications.
        let mut bases = BTreeMap::new();
        let mut drop = Vec::new();
        for i in undecided {
            let root = trial(i);
            let base = bases
                .entry(all[i].component)
                .or_insert_with(|| canonicalize_prepared(root, &work_settings).certificate);
            let setting = specified[&i].1;
            if flip_matches_base(root, &mut work_settings, base, &all[i], setting) {
                drop.push(i);
            }
        }
        if drop.is_empty() {
            break;
        }
        for index in drop {
            specified.remove(&index);
            set_slot(&mut work_settings, &all[index], Setting::State(0));
        }
    }
    for index in specified.keys() {
        states.insert(*index, StereoState::Specified);
    }

    // Unspecified elements.
    let unresolved: Vec<usize> = (0..all.len()).filter(|i| !states.contains_key(i)).collect();
    let mut hard = Vec::new();
    for &index in &unresolved {
        if distinct_cells(&all[index], cells) {
            states.insert(index, StereoState::UnspecifiedPossible);
        } else {
            hard.push(index);
        }
    }
    let mut decided = BTreeMap::new();
    for &index in &hard {
        let root = trial(index);
        let base_setting = arbitrary(&all[index]);
        let witness = flip_test(root, &mut work_settings, &all[index], base_setting);
        let mut possible = witness.is_none();
        if let Some(witness) = &witness {
            'pairs: for &other in unresolved.iter().filter(|&&o| o != index) {
                if all[other].component != all[index].component {
                    continue;
                }
                let mut setting = arbitrary(&all[other]);
                for orientation in [false, true] {
                    if orientation {
                        setting = flipped(setting);
                    }
                    // Most pairs are settled by the isomorphism already found for the
                    // element alone (it fixes the other element's configuration); only the
                    // rest are canonicalized.
                    if witnessed_unchanged(witness, &all[other], setting) {
                        continue;
                    }
                    set_slot(&mut work_settings, &all[other], setting);
                    let changed =
                        flip_test(root, &mut work_settings, &all[index], base_setting).is_none();
                    set_slot(&mut work_settings, &all[other], Setting::State(0));
                    if changed {
                        possible = true;
                        break 'pairs;
                    }
                }
            }
        }
        decided.insert(
            index,
            if possible {
                StereoState::UnspecifiedPossible
            } else {
                StereoState::NotStereogenic
            },
        );
    }
    states.extend(decided);
    drop(trials);

    // Final settings: configurations for kept specifications, states for the rest.
    for (index, state) in &states {
        let candidate = &all[*index];
        let code = match state {
            StereoState::Specified => continue,
            StereoState::UnspecifiedPossible => POSSIBLE,
            StereoState::NotStereogenic => NOT_STEREOGENIC,
        };
        set_slot(&mut work_settings, candidate, Setting::State(code));
    }
    let canonical = canonicalize_prepared(&prepared, &work_settings);

    // Report: every candidate, plus specifications on non-candidates (not encoded).
    let mut assignments: Vec<StereoAssignment> = states
        .iter()
        .map(|(index, state)| StereoAssignment {
            element: all[*index].element,
            state: *state,
        })
        .collect();
    let known: BTreeSet<StereoElement> = assignments.iter().map(|a| a.element).collect();
    for spec in graph.tetrahedral_specs() {
        let element = StereoElement::Tetrahedral {
            center: spec.center,
        };
        if !known.contains(&element) {
            assignments.push(StereoAssignment {
                element,
                state: StereoState::NotStereogenic,
            });
        }
    }
    for spec in graph.double_bond_specs() {
        let element = StereoElement::DoubleBond {
            begin: spec.begin.min(spec.end),
            end: spec.begin.max(spec.end),
        };
        if !known.contains(&element) {
            assignments.push(StereoAssignment {
                element,
                state: StereoState::NotStereogenic,
            });
        }
    }
    assignments.sort_by_key(|a| a.element);
    drop(prepared);
    Classified {
        #[cfg(test)]
        colored,
        #[cfg(test)]
        settings: work_settings,
        canonical,
        assignments,
    }
}

pub(crate) fn stereo_assignments(molecule: &Molecule) -> Result<Vec<StereoAssignment>, Refusal> {
    check_size_cap(molecule.graph())?;
    Ok(classify(molecule.graph()).assignments)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_smiles;

    #[test]
    fn local_flip_search_preserves_global_assignments_certificate_and_label() {
        for text in [
            "CC(C)(C)C.CC(C)(C)C",
            "[C@](F)(F)(Cl)Br.FC(F)(Cl)Br",
            "C[C@H]1CCC(C)CC1.CC1CCC(C)CC1",
            "CC(C)=CC.CC(C)=CC.F/C=C/F",
            "F[C@H](Cl)Br.F[C@@H](Cl)Br.CC(C)(C)C",
            "C1C2CC3CC1CC(C2)C3.C1C2CC3CC1CC(C2)C3",
            "C12C3C4C1C5C2C3C45.C12C3C4C1C5C2C3C45",
        ] {
            let molecule = read_smiles(text).unwrap();
            let g = molecule.graph();
            // Interleave disconnected parts in the input, including the stereo references.
            let perm: Vec<_> = (0..g.vertex_count())
                .step_by(2)
                .chain((1..g.vertex_count()).step_by(2))
                .collect();
            let reordered = g.relabeled(&perm).unwrap();
            for graph in [g, &reordered] {
                let full = classify_inner(graph, false);
                let local = classify(graph);
                assert_eq!(local.assignments, full.assignments, "{text}");
                assert_eq!(
                    local.canonical.certificate, full.canonical.certificate,
                    "{text}"
                );
                assert_eq!(local.canonical.lab, full.canonical.lab, "{text}");
            }
        }
    }
}
