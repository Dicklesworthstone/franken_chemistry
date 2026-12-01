//! BD-036.06: tri-state stereo and the indeterminacy flags in the identity.
//!
//! Green proves: E, Z and unspecified give three ids (API and reader agree on which is
//! which); R, S and unspecified give three ids; `CC(C)=CC`'s double bond is not
//! stereogenic; a meaningless specification is dropped; ring cis/trans centres are
//! "possible"; the tautomer flag is hashed; an unspecified element survives every crate
//! operation; states and ids are invariant under seeded permutation and change with any
//! state change. Green does NOT prove complete stereoisomer enumeration (see CONTRACT.md:
//! elements needing three or more others configured are reported not stereogenic).

mod support;

use fchem_molgraph::{
    AromaticForm, AtomSpec, BondOrder, Chirality, Determination, DoubleBondConfig, DoubleBondSpec,
    GraphBuilder, Indeterminacy, Ligand, MolGraph, Molecule, MoleculeId, StereoAssignment,
    StereoElement, StereoState, TetrahedralSpec, read_smiles, write_smiles,
};
use std::collections::BTreeSet;
use std::time::Instant;
use support::generator::{Class, GenConfig, SizeMode, case_seed, generate};
use support::{Log, Rng, describe};

fn id(graph: MolGraph) -> MoleculeId {
    Molecule::perceive(graph).unwrap().id().unwrap()
}

fn sid(smiles: &str) -> MoleculeId {
    read_smiles(smiles).unwrap().id().unwrap()
}

fn difluoroethene(config: Option<DoubleBondConfig>) -> MolGraph {
    let mut b = GraphBuilder::new();
    let f1 = b.add_atom(AtomSpec::element("F").unwrap());
    let c1 = b.add_atom(AtomSpec::element("C").unwrap().with_hydrogens(1));
    let c2 = b.add_atom(AtomSpec::element("C").unwrap().with_hydrogens(1));
    let f2 = b.add_atom(AtomSpec::element("F").unwrap());
    b.add_bond(f1, c1, BondOrder::Single).unwrap();
    b.add_bond(c1, c2, BondOrder::Double).unwrap();
    b.add_bond(c2, f2, BondOrder::Single).unwrap();
    if let Some(config) = config {
        b.add_double_bond_stereo(DoubleBondSpec {
            begin: c1,
            end: c2,
            begin_ref: Ligand::Vertex(f1),
            end_ref: Ligand::Vertex(f2),
            config,
        });
    }
    b.finish().unwrap()
}

#[test]
fn e_z_and_unspecified_give_three_ids() {
    let mut log = Log::new("bd036_06_ez.jsonl", "BD-036.06");
    let started = Instant::now();
    let trans = id(difluoroethene(Some(DoubleBondConfig::Trans)));
    let cis = id(difluoroethene(Some(DoubleBondConfig::Cis)));
    let none = id(difluoroethene(None));
    let ok = trans != cis
        && trans != none
        && cis != none
        && sid("F/C=C/F") == trans
        && sid("F\\C=C\\F") == trans
        && sid("C(\\F)=C/F") == trans
        && sid("F/C=C\\F") == cis
        && sid("FC=CF") == none;
    log.fixture(
        "stereo/e-z-unspecified",
        "F/C=C/F F/C=C\\F FC=CF",
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok, "trans {trans} cis {cis} none {none}");
}

fn bromochlorofluoromethane(chirality: Option<Chirality>) -> MolGraph {
    let mut b = GraphBuilder::new();
    let c = b.add_atom(AtomSpec::element("C").unwrap().with_hydrogens(1));
    let ligands: Vec<usize> = ["F", "Cl", "Br"]
        .iter()
        .map(|s| {
            let x = b.add_atom(AtomSpec::element(s).unwrap());
            b.add_bond(c, x, BondOrder::Single).unwrap();
            x
        })
        .collect();
    if let Some(chirality) = chirality {
        b.add_tetrahedral(TetrahedralSpec {
            center: c,
            ligands: [
                Ligand::Vertex(ligands[0]),
                Ligand::ImplicitHydrogen,
                Ligand::Vertex(ligands[1]),
                Ligand::Vertex(ligands[2]),
            ],
            chirality,
        });
    }
    b.finish().unwrap()
}

#[test]
fn r_s_and_unspecified_give_three_ids() {
    let mut log = Log::new("bd036_06_rs.jsonl", "BD-036.06");
    let started = Instant::now();
    let anti = id(bromochlorofluoromethane(Some(Chirality::Anticlockwise)));
    let clock = id(bromochlorofluoromethane(Some(Chirality::Clockwise)));
    let none = id(bromochlorofluoromethane(None));
    // F[C@H](Cl)Br lists F, H, Cl, Br anticlockwise: the API spec above.
    let ok = anti != clock
        && anti != none
        && clock != none
        && sid("F[C@H](Cl)Br") == anti
        && sid("[C@@H](F)(Cl)Br") == anti
        && sid("Br[C@@H](Cl)F") == anti
        && sid("F[C@@H](Cl)Br") == clock
        && sid("FC(Cl)Br") == none;
    log.fixture(
        "stereo/r-s-unspecified",
        "F[C@H](Cl)Br F[C@@H](Cl)Br FC(Cl)Br",
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok, "@ {anti} @@ {clock} none {none}");
}

fn states(molecule: &Molecule) -> Vec<StereoAssignment> {
    molecule.stereo_elements().unwrap()
}

#[test]
fn not_stereogenic_and_possible_cases() {
    let mut log = Log::new("bd036_06_states.jsonl", "BD-036.06");
    let cases: [(&str, &str, &[StereoState]); 6] = [
        (
            "trisubstituted-alkene",
            "CC(C)=CC",
            &[StereoState::NotStereogenic],
        ),
        ("2-butene", "CC=CC", &[StereoState::UnspecifiedPossible]),
        (
            "isopropanol-spec-dropped",
            "C[C@H](C)O",
            &[StereoState::NotStereogenic],
        ),
        (
            "methylcyclohexane",
            "CC1CCCCC1",
            &[StereoState::NotStereogenic],
        ),
        (
            "1,4-dimethylcyclohexane",
            "CC1CCC(C)CC1",
            &[
                StereoState::UnspecifiedPossible,
                StereoState::UnspecifiedPossible,
            ],
        ),
        ("cyclohexene-small-ring", "C1=CCCCC1", &[]),
    ];
    for (name, smiles, expected) in cases {
        let started = Instant::now();
        let molecule = read_smiles(smiles).unwrap();
        let found: Vec<StereoState> = states(&molecule).iter().map(|a| a.state).collect();
        let ok = found == expected;
        log.fixture(&format!("stereo/{name}"), smiles, ok, None, started);
        assert!(ok, "{name} {smiles}: {:?}", states(&molecule));
    }
    let started = Instant::now();
    let ok = sid("C[C@H](C)O") == sid("CC(C)O")
        && sid("C[C@H]1CC[C@@H](C)CC1") != sid("C[C@H]1CC[C@H](C)CC1")
        && sid("C[C@H]1CC[C@@H](C)CC1") != sid("CC1CCC(C)CC1");
    log.fixture(
        "stereo/dropped-and-ring-cis-trans",
        "isopropanol; 1,4-dimethylcyclohexane",
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok);
}

#[test]
fn tautomer_flag_is_in_the_encoding() {
    let mut log = Log::new("bd036_06_tautomer.jsonl", "BD-036.06");
    let started = Instant::now();
    let base = difluoroethene(None);
    let mut b = GraphBuilder::new();
    for v in base.vertices() {
        b.add_atom(*v.atom().unwrap());
    }
    for bond in base.bonds() {
        b.add_bond(bond.a, bond.b, bond.order).unwrap();
    }
    b.set_indeterminacy(Indeterminacy {
        tautomer: Determination::Asserted,
        protonation: Determination::Undetermined,
    });
    let flipped = b.finish().unwrap();
    let ok = id(base) != id(flipped.clone())
        && Molecule::perceive(flipped)
            .unwrap()
            .graph()
            .indeterminacy()
            .tautomer
            == Determination::Asserted;
    log.fixture(
        "stereo/tautomer-flag",
        "FC=CF tautomer asserted",
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok);
}

#[test]
fn unspecified_stereo_survives_every_operation() {
    let mut log = Log::new("bd036_06_survives.jsonl", "BD-036.06");
    let seed = support::master_seed(0x0BD0_3606);
    let mut rng = Rng::new(seed);
    for smiles in ["FC=CF", "FC(Cl)Br", "CC1CCC(C)CC1", "OC(F)C=CC"] {
        let started = Instant::now();
        let molecule = read_smiles(smiles).unwrap();
        let base_states: BTreeSet<StereoState> =
            states(&molecule).iter().map(|a| a.state).collect();
        assert!(
            base_states.contains(&StereoState::UnspecifiedPossible),
            "{smiles}"
        );
        let id = molecule.id().unwrap();
        let mut paths: Vec<(&str, Molecule)> = Vec::new();
        for form in [AromaticForm::Perceived, AromaticForm::Kekule] {
            let text = write_smiles(&molecule, form).unwrap().text;
            paths.push(("write-read", read_smiles(&text).unwrap()));
        }
        let perm = rng.permutation(molecule.graph().vertex_count());
        paths.push((
            "permute",
            Molecule::perceive(molecule.graph().relabeled(&perm).unwrap()).unwrap(),
        ));
        paths.push((
            "perceive-again",
            Molecule::perceive(molecule.graph().clone()).unwrap(),
        ));
        for (path, other) in &paths {
            let other_states: BTreeSet<StereoState> =
                states(other).iter().map(|a| a.state).collect();
            assert_eq!(
                other_states, base_states,
                "seed {seed}: {smiles} via {path}"
            );
            assert_eq!(other.id().unwrap(), id, "seed {seed}: {smiles} via {path}");
        }
        log.fixture("stereo/unspecified-survives", smiles, true, None, started);
    }
    log.emit();
}

fn map_element(element: StereoElement, perm: &[usize]) -> StereoElement {
    match element {
        StereoElement::Tetrahedral { center } => StereoElement::Tetrahedral {
            center: perm[center],
        },
        StereoElement::DoubleBond { begin, end } => {
            let (a, b) = (perm[begin], perm[end]);
            StereoElement::DoubleBond {
                begin: a.min(b),
                end: a.max(b),
            }
        }
    }
}

/// Rebuild `graph` with its specifications replaced.
fn with_specs(
    graph: &MolGraph,
    tetra: Vec<TetrahedralSpec>,
    double: Vec<DoubleBondSpec>,
) -> MolGraph {
    let mut b = GraphBuilder::new();
    for v in graph.vertices() {
        match v.atom() {
            Some(atom) => {
                b.add_atom(*atom);
            }
            None => {
                b.add_site();
            }
        }
    }
    for bond in graph.bonds() {
        b.add_bond(bond.a, bond.b, bond.order).unwrap();
    }
    tetra.into_iter().for_each(|s| b.add_tetrahedral(s));
    double.into_iter().for_each(|s| b.add_double_bond_stereo(s));
    b.set_indeterminacy(graph.indeterminacy());
    b.finish().unwrap()
}

#[test]
fn states_are_permutation_invariant_and_every_state_change_changes_the_id() {
    let mut log = Log::new("bd036_06_property.jsonl", "BD-036.06");
    let seed = support::master_seed(0x0BD0_3616);
    let cases = 60;
    let started = Instant::now();
    let mut rng = Rng::new(seed);
    let classes = [
        Class::StereoSpecified,
        Class::StereoPossible,
        Class::StereoNotStereogenic,
    ];
    for case in 0..cases {
        let config = GenConfig {
            size: SizeMode::AtMost(40),
            forced: Some(classes[case % 3]),
        };
        let generated = generate(case_seed(seed, case), &config);
        let molecule = Molecule::perceive(generated.graph).unwrap();
        let g = molecule.graph();
        let id0 = molecule.id().unwrap();
        let base: BTreeSet<(StereoElement, StereoState)> = states(&molecule)
            .iter()
            .map(|a| (a.element, a.state))
            .collect();
        for _ in 0..5 {
            let perm = rng.permutation(g.vertex_count());
            let other = Molecule::perceive(g.relabeled(&perm).unwrap()).unwrap();
            let mapped: BTreeSet<(StereoElement, StereoState)> = base
                .iter()
                .map(|(e, s)| (map_element(*e, &perm), *s))
                .collect();
            let found: BTreeSet<(StereoElement, StereoState)> = states(&other)
                .iter()
                .map(|a| (a.element, a.state))
                .collect();
            assert_eq!(
                found,
                mapped,
                "seed {seed} case {case}: states moved under permutation\n{}",
                describe(g)
            );
            assert_eq!(other.id().unwrap(), id0, "seed {seed} case {case}");
        }
        // Each specified element: removing its specification (-> possible) and flipping it
        // both change the id.
        for (i, spec) in g.tetrahedral_specs().iter().enumerate() {
            if !base.contains(&(
                StereoElement::Tetrahedral {
                    center: spec.center,
                },
                StereoState::Specified,
            )) {
                continue;
            }
            let mut removed = g.tetrahedral_specs().to_vec();
            removed.remove(i);
            let mut flipped = g.tetrahedral_specs().to_vec();
            flipped[i].chirality = flipped[i].chirality.flipped();
            let doubles = g.double_bond_specs().to_vec();
            assert_ne!(
                id(with_specs(g, removed, doubles.clone())),
                id0,
                "seed {seed} case {case}: removal"
            );
            assert_ne!(
                id(with_specs(g, flipped, doubles)),
                id0,
                "seed {seed} case {case}: flip"
            );
        }
        for (i, spec) in g.double_bond_specs().iter().enumerate() {
            let element = StereoElement::DoubleBond {
                begin: spec.begin.min(spec.end),
                end: spec.begin.max(spec.end),
            };
            if !base.contains(&(element, StereoState::Specified)) {
                continue;
            }
            let mut removed = g.double_bond_specs().to_vec();
            removed.remove(i);
            let mut flipped = g.double_bond_specs().to_vec();
            flipped[i].config = flipped[i].config.flipped();
            let tetra = g.tetrahedral_specs().to_vec();
            assert_ne!(
                id(with_specs(g, tetra.clone(), removed)),
                id0,
                "seed {seed} case {case}: removal"
            );
            assert_ne!(
                id(with_specs(g, tetra, flipped)),
                id0,
                "seed {seed} case {case}: flip"
            );
        }
    }
    log.property(
        "stereo/permutation-and-state-change",
        seed,
        cases,
        true,
        started,
    );
    log.emit();
}
