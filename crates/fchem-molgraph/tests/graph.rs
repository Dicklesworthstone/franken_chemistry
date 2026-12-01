//! BD-036.01: the graph model and its construction API.
//!
//! Green proves: each §13.3 content kind is held and read back exactly; the heavy-atom
//! count excludes hydrogens and sites; malformed construction returns an error and no
//! graph; components are kept; two insertion orders give graphs equal up to relabelling.
//! Green does NOT prove identity invariance (that is CG3-01, `cg3_01_permutation.rs`).

mod support;

use fchem_molgraph::{
    AtomSpec, BondOrder, GraphBuilder, GraphError, H_CONVENTION, MolGraph, Vertex,
};
use std::time::Instant;
use support::{Log, Rng, describe};

fn c() -> AtomSpec {
    AtomSpec::element("C").unwrap()
}

#[test]
fn each_content_kind_reads_back_exactly() {
    let mut log = Log::new("bd036_01_graph.jsonl", "BD-036.01");
    let started = Instant::now();
    let mut b = GraphBuilder::new();
    let d = b.add_atom(AtomSpec::element("H").unwrap().with_isotope(2).unwrap());
    let c13 = b.add_atom(c().with_isotope(13).unwrap().with_hydrogens(2));
    let o = b.add_atom(AtomSpec::element("O").unwrap().with_charge(-1));
    let n = b.add_atom(
        AtomSpec::element("N")
            .unwrap()
            .with_charge(1)
            .with_hydrogens(3),
    );
    let s1 = b.add_site();
    let s2 = b.add_site();
    b.add_bond(d, c13, BondOrder::Single).unwrap();
    b.add_bond(c13, o, BondOrder::Single).unwrap();
    b.add_bond(n, s1, BondOrder::Single).unwrap();
    b.add_bond(s2, n, BondOrder::Single).unwrap();
    let g = b.finish().unwrap();
    let ok = g.vertex_count() == 6
        && g.vertex(d)
            .and_then(Vertex::atom)
            .map(|a| (a.symbol(), a.isotope()))
            == Some(("H", Some(2)))
        && g.vertex(c13)
            .and_then(Vertex::atom)
            .map(|a| (a.isotope(), a.hydrogens))
            == Some((Some(13), 2))
        && g.vertex(o).and_then(Vertex::atom).map(|a| a.charge) == Some(-1)
        && g.vertex(n)
            .and_then(Vertex::atom)
            .map(|a| (a.charge, a.hydrogens))
            == Some((1, 3))
        && g.attachment_sites() == vec![s1, s2]
        && g.bonds().len() == 4
        && g.bond_order(o, c13) == Some(BondOrder::Single)
        && g.component_count() == 2
        && g.heavy_atom_count() == 3
        && g.h_convention() == H_CONVENTION;
    log.fixture(
        "graph-construction/content-kinds",
        &describe(&g),
        ok,
        None,
        started,
    );
    log.emit();
    assert!(
        ok,
        "accessor disagreed with the built graph: {}",
        describe(&g)
    );
}

#[test]
fn heavy_atom_count_excludes_hydrogens_and_sites() {
    let mut log = Log::new("bd036_01_heavy.jsonl", "BD-036.01");
    let started = Instant::now();
    let mut b = GraphBuilder::new();
    let mut previous = b.add_site();
    for i in 0..200 {
        let atom = b.add_atom(c().with_hydrogens(if i == 199 { 3 } else { 2 }));
        b.add_bond(previous, atom, BondOrder::Single).unwrap();
        previous = atom;
    }
    let h = b.add_atom(AtomSpec::element("H").unwrap());
    let lone = b.add_atom(AtomSpec::element("H").unwrap());
    b.add_bond(h, lone, BondOrder::Single).unwrap();
    let g = b.finish().unwrap();
    let ok = g.heavy_atom_count() == 200 && g.vertex_count() == 203;
    log.fixture(
        "graph-construction/heavy-200-chain",
        &describe(&g),
        ok,
        None,
        started,
    );
    log.emit();
    assert!(
        ok,
        "heavy {} of {} vertices",
        g.heavy_atom_count(),
        g.vertex_count()
    );
}

#[test]
fn malformed_construction_returns_an_error_and_no_graph() {
    let mut log = Log::new("bd036_01_malformed.jsonl", "BD-036.01");
    type Step = Box<dyn Fn(&mut GraphBuilder) -> Result<(), GraphError>>;
    let cases: Vec<(&str, Step, GraphError)> = vec![
        (
            "missing-atom",
            Box::new(|b| b.add_bond(0, 7, BondOrder::Single)),
            GraphError::MissingVertex {
                index: 7,
                vertex_count: 2,
            },
        ),
        (
            "self-bond",
            Box::new(|b| b.add_bond(1, 1, BondOrder::Single)),
            GraphError::SelfBond { vertex: 1 },
        ),
        (
            "duplicate-bond",
            Box::new(|b| {
                b.add_bond(0, 1, BondOrder::Single)?;
                b.add_bond(1, 0, BondOrder::Double)
            }),
            GraphError::DuplicateBond { a: 0, b: 1 },
        ),
    ];
    for (name, act, expected) in cases {
        let started = Instant::now();
        let mut b = GraphBuilder::new();
        b.add_atom(c());
        b.add_atom(c());
        let first = act(&mut b);
        let finished = b.finish();
        let ok =
            first.as_ref().err() == Some(&expected) && finished.as_ref().err() == Some(&expected);
        log.fixture(
            &format!("graph-construction/{name}"),
            name,
            ok,
            None,
            started,
        );
        assert!(
            ok,
            "{name}: call gave {first:?}, finish gave {:?}",
            finished.map(|g| describe(&g))
        );
    }
    let started = Instant::now();
    assert_eq!(
        AtomSpec::element("Xx").unwrap_err(),
        GraphError::UnknownElement("Xx".into())
    );
    assert_eq!(c().with_isotope(0).unwrap_err(), GraphError::ZeroIsotope);
    let mut b = GraphBuilder::new();
    let s = b.add_site();
    assert_eq!(
        b.set_charge(s, 1).unwrap_err(),
        GraphError::PropertyOnSite { vertex: s }
    );
    assert!(
        b.finish().is_err(),
        "an ignored error must still poison the builder"
    );
    log.fixture(
        "graph-construction/invalid-atoms",
        "Xx;iso0;site-charge",
        true,
        None,
        started,
    );
    log.emit();
}

#[test]
fn components_are_never_merged_or_dropped() {
    let mut log = Log::new("bd036_01_components.jsonl", "BD-036.01");
    let started = Instant::now();
    let mut b = GraphBuilder::new();
    b.add_atom(c().with_hydrogens(4));
    b.add_atom(AtomSpec::element("O").unwrap().with_hydrogens(2));
    let g = b.finish().unwrap();
    let ok = g.component_count() == 2 && g.components() == vec![0, 1];
    log.fixture(
        "graph-construction/two-components",
        &describe(&g),
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok, "{}", describe(&g));
}

/// Ethanol-like fragment with a site, built in the given atom order.
fn build_in_order(order: &[usize]) -> MolGraph {
    let specs = [
        c().with_hydrogens(3),
        c().with_hydrogens(2),
        AtomSpec::element("O").unwrap(),
    ];
    let mut b = GraphBuilder::new();
    let mut index = [0; 4];
    for &k in order {
        index[k] = if k == 3 {
            b.add_site()
        } else {
            b.add_atom(specs[k])
        };
    }
    b.add_bond(index[0], index[1], BondOrder::Single).unwrap();
    b.add_bond(index[1], index[2], BondOrder::Single).unwrap();
    b.add_bond(index[2], index[3], BondOrder::Single).unwrap();
    b.finish().unwrap()
}

#[test]
fn two_insertion_orders_give_graphs_equal_up_to_relabelling() {
    let mut log = Log::new("bd036_01_orders.jsonl", "BD-036.01");
    let seed = support::master_seed(0x0BD0_3601);
    let started = Instant::now();
    let mut rng = Rng::new(seed);
    let reference = build_in_order(&[0, 1, 2, 3]);
    let cases = 50;
    for case in 0..cases {
        let mut order = vec![0, 1, 2, 3];
        rng.shuffle(&mut order);
        let other = build_in_order(&order);
        // Built position of each original vertex k is order.position(k): relabel back.
        let perm: Vec<usize> = (0..4).map(|v| order[v]).collect();
        let relabeled = other.relabeled(&perm).unwrap();
        assert_eq!(
            relabeled,
            reference,
            "seed {seed} case {case}: order {order:?} gives {}",
            describe(&other)
        );
    }
    log.property(
        "graph-construction/insertion-orders",
        seed,
        cases,
        true,
        started,
    );
    log.emit();
}
