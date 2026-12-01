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
//! graph isomorphic to the original, stereo included) is dropped and the element reported
//! `NotStereogenic`. Dropping runs in rounds, each removing at once every specification
//! that is meaningless given the current set, so the result does not depend on input
//! order. A specification whose ligands lie in pairwise distinct cells of the stereo-free
//! equitable partition is kept without the flip test: any isomorphism maps the element to
//! one in its orbit, and some power of it fixes the element and, the ligands being in
//! distinct orbits, each ligand, so it preserves the configuration and cannot undo a flip.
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
    ColoredGraph, NOT_STEREOGENIC, POSSIBLE, Setting, Settings, canonicalize, certificate,
    equitable_cells,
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
    let adj = (0..graph.vertex_count())
        .map(|v| {
            graph
                .neighbors(v)
                .iter()
                .map(|&(w, bond)| (w as u32, graph.bonds()[bond].order.code()))
                .collect()
        })
        .collect();
    let bonds = graph
        .bonds()
        .iter()
        .map(|bond| (bond.a as u32, bond.b as u32, bond.order.code()))
        .collect();
    ColoredGraph::new(attrs, adj, bonds)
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

/// Classification result: final settings for the identity certificate and the report.
pub(crate) struct Classified {
    pub(crate) colored: ColoredGraph,
    pub(crate) settings: Settings,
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

fn candidates(graph: &MolGraph) -> Vec<Candidate> {
    let components = graph.components();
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
            let set: BTreeSet<u32> = candidate.ligands.iter().map(cell).collect();
            set.len() == candidate.ligands.len()
        }
        StereoElement::DoubleBond { .. } => {
            let (begin, end) = candidate.ligands.split_at(candidate.begin_count);
            [begin, end]
                .iter()
                .all(|side| side.len() < 2 || cell(&side[0]) != cell(&side[1]))
        }
    }
}

struct Tester<'a> {
    colored: &'a ColoredGraph,
    n: usize,
    m: usize,
}

type Chosen = BTreeMap<usize, (StereoElement, Setting)>;

/// The leaf orders of two canonicalizations with equal certificates. Mapping
/// `base_lab[i]` to `flip_lab[i]` is an isomorphism between the two configured graphs.
struct Witness {
    base_lab: Vec<u32>,
    base_pos: Vec<u32>,
    flip_lab: Vec<u32>,
    flip_pos: Vec<u32>,
}

fn positions(lab: &[u32]) -> Vec<u32> {
    let mut pos = vec![0u32; lab.len()];
    for (i, &v) in lab.iter().enumerate() {
        pos[v as usize] = i as u32;
    }
    pos
}

fn with_flipped(chosen: &Chosen, target: usize) -> Chosen {
    let mut other = chosen.clone();
    if let Some(entry) = other.get_mut(&target) {
        entry.1 = flipped(entry.1);
    }
    other
}

impl Tester<'_> {
    fn settings(&self, chosen: &Chosen, all: &[Candidate]) -> Settings {
        let mut settings = Settings::empty(self.n, self.m);
        for (index, (_, setting)) in chosen {
            let candidate = &all[*index];
            match candidate.element {
                StereoElement::Tetrahedral { .. } => settings.tetra[candidate.slot] = *setting,
                StereoElement::DoubleBond { .. } => settings.double[candidate.slot] = *setting,
            }
        }
        settings
    }

    /// Flip candidate `target` (configured in `chosen`): `None` when the flip changes the
    /// molecule, otherwise the isomorphism that shows it does not.
    fn flip_test(&self, chosen: &Chosen, all: &[Candidate], target: usize) -> Option<Witness> {
        let base = canonicalize(self.colored, &self.settings(chosen, all));
        let other = with_flipped(chosen, target);
        let flip = canonicalize(self.colored, &self.settings(&other, all));
        (base.certificate == flip.certificate).then(|| Witness {
            base_pos: positions(&base.lab),
            base_lab: base.lab,
            flip_pos: positions(&flip.lab),
            flip_lab: flip.lab,
        })
    }

    /// Does flipping candidate `target` (configured in `chosen`) change the molecule?
    fn flip_matters(&self, chosen: &Chosen, all: &[Candidate], target: usize) -> bool {
        self.flip_test(chosen, all, target).is_none()
    }

    /// True when the isomorphism in `witness` also carries `chosen` onto `chosen` with
    /// `target` flipped. Equal certificates at any two leaves mean the two configured graphs
    /// are isomorphic, so their canonical certificates are equal and `flip_matters` would
    /// return false: this is an exact shortcut, not an approximation. False concludes
    /// nothing, and the caller then canonicalizes.
    fn witnessed_unchanged(
        &self,
        witness: &Witness,
        chosen: &Chosen,
        all: &[Candidate],
        target: usize,
    ) -> bool {
        let base = certificate(
            self.colored,
            &self.settings(chosen, all),
            &witness.base_lab,
            &witness.base_pos,
        );
        let flip = certificate(
            self.colored,
            &self.settings(&with_flipped(chosen, target), all),
            &witness.flip_lab,
            &witness.flip_pos,
        );
        base == flip
    }
}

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
    let colored = colored_graph(graph);
    let all = candidates(graph);
    let n = graph.vertex_count();
    let m = graph.bonds().len();
    let tester = Tester {
        colored: &colored,
        n,
        m,
    };
    let mut specified = spec_settings(graph, &all);
    let mut states: BTreeMap<usize, StereoState> = BTreeMap::new();
    let needs_cells = !all.is_empty();
    let cells = if needs_cells {
        equitable_cells(&colored)
    } else {
        Vec::new()
    };

    // Specified elements: drop meaningless specifications in order-independent rounds.
    loop {
        let undecided: Vec<usize> = specified
            .keys()
            .copied()
            .filter(|&i| !distinct_cells(&all[i], &cells))
            .collect();
        let drop: Vec<usize> = undecided
            .into_iter()
            .filter(|&i| !tester.flip_matters(&specified, &all, i))
            .collect();
        if drop.is_empty() {
            break;
        }
        for index in drop {
            specified.remove(&index);
            states.insert(index, StereoState::NotStereogenic);
        }
    }
    for index in specified.keys() {
        states.insert(*index, StereoState::Specified);
    }

    // Unspecified elements.
    let unresolved: Vec<usize> = (0..all.len()).filter(|i| !states.contains_key(i)).collect();
    let mut hard = Vec::new();
    for &index in &unresolved {
        if distinct_cells(&all[index], &cells) {
            states.insert(index, StereoState::UnspecifiedPossible);
        } else {
            hard.push(index);
        }
    }
    let mut decided = BTreeMap::new();
    for &index in &hard {
        let mut trial = specified.clone();
        trial.insert(index, (all[index].element, arbitrary(&all[index])));
        let witness = tester.flip_test(&trial, &all, index);
        let mut possible = witness.is_none();
        if let Some(witness) = &witness {
            'pairs: for &other in unresolved.iter().filter(|&&o| o != index) {
                if all[other].component != all[index].component {
                    continue;
                }
                for orientation in [false, true] {
                    let mut pair_trial = trial.clone();
                    let setting = arbitrary(&all[other]);
                    let setting = if orientation {
                        flipped(setting)
                    } else {
                        setting
                    };
                    pair_trial.insert(other, (all[other].element, setting));
                    // Most pairs are settled by the isomorphism already found for the
                    // element alone (it fixes the other element's configuration); only the
                    // rest are canonicalized.
                    if tester.witnessed_unchanged(witness, &pair_trial, &all, index) {
                        continue;
                    }
                    if tester.flip_matters(&pair_trial, &all, index) {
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

    // Final settings: configurations for kept specifications, states for the rest.
    let mut settings = tester.settings(&specified, &all);
    for (index, state) in &states {
        let candidate = &all[*index];
        let code = match state {
            StereoState::Specified => continue,
            StereoState::UnspecifiedPossible => POSSIBLE,
            StereoState::NotStereogenic => NOT_STEREOGENIC,
        };
        match candidate.element {
            StereoElement::Tetrahedral { .. } => {
                settings.tetra[candidate.slot] = Setting::State(code)
            }
            StereoElement::DoubleBond { .. } => {
                settings.double[candidate.slot] = Setting::State(code)
            }
        }
    }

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
    Classified {
        colored,
        settings,
        assignments,
    }
}

pub(crate) fn stereo_assignments(molecule: &Molecule) -> Result<Vec<StereoAssignment>, Refusal> {
    check_size_cap(molecule.graph())?;
    Ok(classify(molecule.graph()).assignments)
}
