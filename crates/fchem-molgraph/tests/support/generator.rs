//! Seeded, std-only molecular-graph generator (BD-036.09).
//!
//! Graphs are grown from fragments that each replace one counted hydrogen of an anchor
//! atom with a single bond, so every generated graph is within its allowed valences by
//! construction (a test checks this). Each feature class can be forced alone. Atoms are
//! emitted in construction order; tests apply their own seeded permutations.

use super::Rng;
use fchem_molgraph::{
    AtomSpec, BondOrder, Chirality, DoubleBondConfig, DoubleBondSpec, GraphBuilder, Ligand,
    MolGraph, TetrahedralSpec,
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Class {
    Isotopes,
    Charges,
    ExplicitH,
    Components,
    FusedRings,
    SpiroRings,
    Aromatic,
    StereoSpecified,
    StereoPossible,
    StereoNotStereogenic,
    Sites,
    /// Components that colour refinement cannot tell apart and no automorphism exchanges
    /// (a three-ring and a six-ring of CH2): the case where tie-breaking by input order
    /// (PD-27) shows.
    WlTied,
}

pub const ALL_CLASSES: [Class; 12] = [
    Class::Isotopes,
    Class::Charges,
    Class::ExplicitH,
    Class::Components,
    Class::FusedRings,
    Class::SpiroRings,
    Class::Aromatic,
    Class::StereoSpecified,
    Class::StereoPossible,
    Class::StereoNotStereogenic,
    Class::Sites,
    Class::WlTied,
];

impl Class {
    pub fn name(self) -> &'static str {
        match self {
            Class::Isotopes => "isotopes",
            Class::Charges => "charges",
            Class::ExplicitH => "explicit_h",
            Class::Components => "components",
            Class::FusedRings => "fused_rings",
            Class::SpiroRings => "spiro_rings",
            Class::Aromatic => "aromatic",
            Class::StereoSpecified => "stereo_specified",
            Class::StereoPossible => "stereo_possible",
            Class::StereoNotStereogenic => "stereo_not_stereogenic",
            Class::Sites => "sites",
            Class::WlTied => "wl_tied",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeMode {
    /// 1 to 200 heavy atoms (most graphs small; a tail up to the cap).
    Normal,
    /// At most `max` heavy atoms (for permutation-heavy arms).
    AtMost(usize),
    /// 201 to about 235 heavy atoms.
    AboveCap,
    /// Grow until at least this many heavy atoms (the last fragment may overshoot).
    Target(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct GenConfig {
    pub size: SizeMode,
    pub forced: Option<Class>,
}

impl GenConfig {
    pub fn normal() -> Self {
        Self {
            size: SizeMode::Normal,
            forced: None,
        }
    }
}

pub struct Generated {
    pub graph: MolGraph,
    pub classes: BTreeSet<Class>,
    pub seed: u64,
    pub heavy: usize,
}

#[derive(Clone, Copy)]
struct DAtom {
    symbol: &'static str,
    isotope: Option<u16>,
    charge: i8,
    h: u8,
    site: bool,
    locked: bool,
}

#[derive(Default)]
struct Draft {
    atoms: Vec<DAtom>,
    bonds: Vec<(usize, usize, BondOrder)>,
    tetra: Vec<TetrahedralSpec>,
    double: Vec<DoubleBondSpec>,
    flags: BTreeSet<Class>,
}

impl Draft {
    fn atom(&mut self, symbol: &'static str, h: u8) -> usize {
        self.atoms.push(DAtom {
            symbol,
            isotope: None,
            charge: 0,
            h,
            site: false,
            locked: false,
        });
        self.atoms.len() - 1
    }

    fn bond(&mut self, a: usize, b: usize, order: BondOrder) {
        self.bonds.push((a, b, order));
    }

    /// Attach `new` to `anchor` by a single bond, consuming one anchor hydrogen (`new`
    /// was created with its final hydrogen count).
    fn attach(&mut self, anchor: usize, new: usize) {
        self.atoms[anchor].h -= 1;
        self.bond(anchor, new, BondOrder::Single);
    }

    /// Attach a ring atom created with the hydrogens of the unsubstituted ring: one
    /// hydrogen on each side is replaced by the bond.
    fn attach_ring(&mut self, anchor: usize, ring_atom: usize) {
        self.atoms[ring_atom].h -= 1;
        self.attach(anchor, ring_atom);
    }

    fn heavy(&self) -> usize {
        self.atoms
            .iter()
            .filter(|a| !a.site && a.symbol != "H")
            .count()
    }

    fn anchors(&self) -> Vec<usize> {
        (0..self.atoms.len())
            .filter(|&i| {
                let a = self.atoms[i];
                !a.site && !a.locked && a.symbol != "H" && a.h >= 1
            })
            .collect()
    }

    /// A ring of `size` saturated carbons; returns its atoms.
    fn ring(&mut self, size: usize) -> Vec<usize> {
        let atoms: Vec<usize> = (0..size).map(|_| self.atom("C", 2)).collect();
        for i in 0..size {
            self.bond(atoms[i], atoms[(i + 1) % size], BondOrder::Single);
        }
        atoms
    }

    fn build(self) -> MolGraph {
        let mut builder = GraphBuilder::new();
        for atom in &self.atoms {
            if atom.site {
                builder.add_site();
                continue;
            }
            let mut spec = AtomSpec::element(atom.symbol)
                .expect("generator symbols are elements")
                .with_charge(atom.charge)
                .with_hydrogens(atom.h);
            if let Some(isotope) = atom.isotope {
                spec = spec.with_isotope(isotope).expect("positive isotope");
            }
            builder.add_atom(spec);
        }
        for &(a, b, order) in &self.bonds {
            builder
                .add_bond(a, b, order)
                .expect("generator bonds are valid");
        }
        for spec in self.tetra {
            builder.add_tetrahedral(spec);
        }
        for spec in self.double {
            builder.add_double_bond_stereo(spec);
        }
        builder.finish().expect("generator graphs are valid")
    }
}

fn target_size(rng: &mut Rng, mode: SizeMode) -> usize {
    match mode {
        SizeMode::Normal => match rng.below(20) {
            0 => 81 + rng.below(110),
            1..=5 => 31 + rng.below(50),
            _ => 3 + rng.below(28),
        },
        SizeMode::AtMost(max) => 3 + rng.below(max.saturating_sub(12).max(1)),
        SizeMode::AboveCap => 201 + rng.below(25),
        SizeMode::Target(n) => n,
    }
}

/// Add one fragment of `class` at a random anchor (or as a new component).
fn add_class_fragment(d: &mut Draft, rng: &mut Rng, class: Class) {
    let anchors = d.anchors();
    let anchor = if anchors.is_empty() {
        let c = d.atom("C", 4);
        d.flags.insert(Class::Components);
        c
    } else {
        anchors[rng.below(anchors.len())]
    };
    match class {
        Class::Isotopes => {
            if rng.chance(1, 2) {
                let c = d.atom("C", 3);
                d.atoms[c].isotope = Some(13);
                d.attach(anchor, c);
            } else {
                let h = d.atom("H", 0);
                d.atoms[h].isotope = Some(2);
                d.attach(anchor, h);
            }
        }
        Class::Charges => {
            if rng.chance(1, 2) {
                let c = d.atom("C", 0);
                let o1 = d.atom("O", 0);
                let o2 = d.atom("O", 0);
                d.atoms[o2].charge = -1;
                d.attach(anchor, c);
                d.bond(c, o1, BondOrder::Double);
                d.bond(c, o2, BondOrder::Single);
            } else {
                let n = d.atom("N", 3);
                d.atoms[n].charge = 1;
                d.attach(anchor, n);
            }
        }
        Class::ExplicitH => {
            let h = d.atom("H", 0);
            d.attach(anchor, h);
        }
        Class::Components => {
            match rng.below(3) {
                0 => {
                    d.atom("O", 2);
                }
                1 => {
                    let na = d.atom("Na", 0);
                    d.atoms[na].charge = 1;
                    let cl = d.atom("Cl", 0);
                    d.atoms[cl].charge = -1;
                }
                _ => {
                    let c1 = d.atom("C", 3);
                    let c2 = d.atom("C", 3);
                    d.bond(c1, c2, BondOrder::Single);
                }
            }
            d.flags.insert(Class::Components);
        }
        Class::FusedRings => {
            // Decalin skeleton: rings 0-1-2-3-4-5 and 5-6-7-8-9-0, fused at 0-5.
            let r: Vec<usize> = (0..10)
                .map(|i| d.atom("C", if i == 0 || i == 5 { 1 } else { 2 }))
                .collect();
            for (a, b) in [
                (0, 1),
                (1, 2),
                (2, 3),
                (3, 4),
                (4, 5),
                (5, 0),
                (5, 6),
                (6, 7),
                (7, 8),
                (8, 9),
                (9, 0),
            ] {
                d.bond(r[a], r[b], BondOrder::Single);
            }
            d.attach_ring(anchor, r[2]);
            d.flags.insert(Class::FusedRings);
        }
        Class::SpiroRings => {
            // Spiro[4.4]nonane: spiro atom 0 in rings 0-1-2-3-4 and 0-5-6-7-8.
            let r: Vec<usize> = (0..9)
                .map(|i| d.atom("C", if i == 0 { 0 } else { 2 }))
                .collect();
            for (a, b) in [
                (0, 1),
                (1, 2),
                (2, 3),
                (3, 4),
                (4, 0),
                (0, 5),
                (5, 6),
                (6, 7),
                (7, 8),
                (8, 0),
            ] {
                d.bond(r[a], r[b], BondOrder::Single);
            }
            d.attach_ring(anchor, r[2]);
            d.flags.insert(Class::SpiroRings);
        }
        Class::Aromatic => {
            if rng.chance(1, 3) {
                // Naphthalene, Kekulé form.
                let r: Vec<usize> = (0..10)
                    .map(|i| d.atom("C", if i == 4 || i == 9 { 0 } else { 1 }))
                    .collect();
                use BondOrder::{Double as D, Single as S};
                for (a, b, o) in [
                    (0, 1, D),
                    (1, 2, S),
                    (2, 3, D),
                    (3, 4, S),
                    (4, 9, S),
                    (9, 0, S),
                    (4, 5, D),
                    (5, 6, S),
                    (6, 7, D),
                    (7, 8, S),
                    (8, 9, D),
                ] {
                    d.bond(r[a], r[b], o);
                }
                d.attach_ring(anchor, r[0]);
                d.flags.insert(Class::FusedRings);
            } else {
                // Benzene or pyridine, Kekulé form.
                let pyridine = rng.chance(1, 3);
                let r: Vec<usize> = (0..6)
                    .map(|i| {
                        if pyridine && i == 3 {
                            d.atom("N", 0)
                        } else {
                            d.atom("C", 1)
                        }
                    })
                    .collect();
                for i in 0..6 {
                    let order = if i % 2 == 0 {
                        BondOrder::Double
                    } else {
                        BondOrder::Single
                    };
                    d.bond(r[i], r[(i + 1) % 6], order);
                }
                d.attach_ring(anchor, r[0]);
            }
            d.flags.insert(Class::Aromatic);
        }
        Class::StereoSpecified | Class::StereoPossible => {
            let specify = class == Class::StereoSpecified;
            if rng.chance(1, 2) {
                // anchor-CH(F)Cl: four ligands in distinct classes, so always stereogenic.
                let c = d.atom("C", 3);
                let f = d.atom("F", 0);
                let cl = d.atom("Cl", 0);
                d.attach(anchor, c);
                d.attach(c, f);
                d.attach(c, cl);
                d.atoms[c].locked = true;
                if specify {
                    d.tetra.push(TetrahedralSpec {
                        center: c,
                        ligands: [
                            Ligand::Vertex(anchor),
                            Ligand::Vertex(f),
                            Ligand::Vertex(cl),
                            Ligand::ImplicitHydrogen,
                        ],
                        chirality: if rng.chance(1, 2) {
                            Chirality::Anticlockwise
                        } else {
                            Chirality::Clockwise
                        },
                    });
                }
            } else {
                // anchor-CH=CH-Cl.
                let c1 = d.atom("C", 1);
                let c2 = d.atom("C", 2);
                let cl = d.atom("Cl", 0);
                d.attach(anchor, c1);
                d.bond(c1, c2, BondOrder::Double);
                d.attach(c2, cl);
                d.atoms[c1].locked = true;
                d.atoms[c2].locked = true;
                if specify {
                    d.double.push(DoubleBondSpec {
                        begin: c1,
                        end: c2,
                        begin_ref: Ligand::Vertex(anchor),
                        end_ref: Ligand::Vertex(cl),
                        config: if rng.chance(1, 2) {
                            DoubleBondConfig::Cis
                        } else {
                            DoubleBondConfig::Trans
                        },
                    });
                }
            }
            d.flags.insert(class);
        }
        Class::StereoNotStereogenic => {
            if rng.chance(1, 2) {
                // anchor-CH(CH3)2: the two methyls are exchanged by an automorphism. Half
                // the time it carries a (meaningless) specification, which perception drops.
                let c = d.atom("C", 3);
                let m1 = d.atom("C", 3);
                let m2 = d.atom("C", 3);
                d.attach(anchor, c);
                d.attach(c, m1);
                d.attach(c, m2);
                for v in [c, m1, m2] {
                    d.atoms[v].locked = true;
                }
                if rng.chance(1, 2) {
                    d.tetra.push(TetrahedralSpec {
                        center: c,
                        ligands: [
                            Ligand::Vertex(anchor),
                            Ligand::Vertex(m1),
                            Ligand::Vertex(m2),
                            Ligand::ImplicitHydrogen,
                        ],
                        chirality: Chirality::Clockwise,
                    });
                }
            } else {
                // anchor-CH=C(CH3)2.
                let c1 = d.atom("C", 1);
                let c2 = d.atom("C", 2);
                let m1 = d.atom("C", 3);
                let m2 = d.atom("C", 3);
                d.attach(anchor, c1);
                d.bond(c1, c2, BondOrder::Double);
                d.attach(c2, m1);
                d.attach(c2, m2);
                for v in [c1, c2, m1, m2] {
                    d.atoms[v].locked = true;
                }
            }
            d.flags.insert(Class::StereoNotStereogenic);
        }
        Class::Sites => {
            d.atoms.push(DAtom {
                symbol: "*",
                isotope: None,
                charge: 0,
                h: 0,
                site: true,
                locked: true,
            });
            let s = d.atoms.len() - 1;
            d.attach(anchor, s);
        }
        Class::WlTied => {
            for size in [3, 6] {
                let ring = d.ring(size);
                for v in ring {
                    d.atoms[v].locked = true;
                }
            }
            d.flags.insert(Class::WlTied);
            d.flags.insert(Class::Components);
        }
    }
}

/// Plain growth: a carbon, hydroxyl, amine, carbonyl, small ring or halogen.
fn add_basic_fragment(d: &mut Draft, rng: &mut Rng) {
    let anchors = d.anchors();
    let anchor = if anchors.is_empty() {
        let c = d.atom("C", 4);
        d.flags.insert(Class::Components);
        c
    } else {
        anchors[rng.below(anchors.len())]
    };
    match rng.below(12) {
        0..=4 => {
            let c = d.atom("C", 3);
            d.attach(anchor, c);
        }
        5 => {
            let o = d.atom("O", 1);
            d.attach(anchor, o);
        }
        6 => {
            let n = d.atom("N", 2);
            d.attach(anchor, n);
        }
        7 => {
            let c = d.atom("C", 1);
            let o = d.atom("O", 0);
            d.attach(anchor, c);
            d.bond(c, o, BondOrder::Double);
        }
        8 | 9 => {
            let size = 3 + rng.below(6);
            let ring = d.ring(size);
            d.attach_ring(anchor, ring[0]);
        }
        10 => {
            let o = d.atom("O", 0);
            let c = d.atom("C", 3);
            d.attach(anchor, o);
            d.bond(o, c, BondOrder::Single);
        }
        _ => {
            let x = ["F", "Cl", "Br"][rng.below(3)];
            let a = d.atom(x, 0);
            d.attach(anchor, a);
        }
    }
}

/// Generate one graph from `seed`.
pub fn generate(seed: u64, config: &GenConfig) -> Generated {
    let mut rng = Rng::new(seed);
    let target = target_size(&mut rng, config.size);
    let enabled: Vec<Class> = match config.forced {
        Some(class) => vec![class],
        None => ALL_CLASSES
            .iter()
            .copied()
            .filter(|_| rng.chance(3, 10))
            .collect(),
    };
    let mut d = Draft::default();
    d.atom("C", 4);
    for &class in &enabled {
        add_class_fragment(&mut d, &mut rng, class);
    }
    while d.heavy() < target {
        if !enabled.is_empty() && rng.chance(1, 6) {
            let class = enabled[rng.below(enabled.len())];
            add_class_fragment(&mut d, &mut rng, class);
        } else {
            add_basic_fragment(&mut d, &mut rng);
        }
    }
    let mut classes = d.flags.clone();
    if d.atoms.iter().any(|a| a.isotope.is_some()) {
        classes.insert(Class::Isotopes);
    }
    if d.atoms.iter().any(|a| a.charge != 0) {
        classes.insert(Class::Charges);
    }
    if d.atoms
        .iter()
        .any(|a| a.symbol == "H" && a.isotope.is_none())
    {
        classes.insert(Class::ExplicitH);
    }
    if d.atoms.iter().any(|a| a.site) {
        classes.insert(Class::Sites);
    }
    let heavy = d.heavy();
    let graph = d.build();
    if graph.component_count() > 1 {
        classes.insert(Class::Components);
    }
    Generated {
        graph,
        classes,
        seed,
        heavy,
    }
}

/// Per-case seed derived from a master seed and a case index.
pub fn case_seed(master: u64, case: usize) -> u64 {
    let mut rng = Rng::new(master ^ (case as u64).wrapping_mul(0xa076_1d64_78bd_642f));
    rng.next_u64()
}

/// Shrink a failing case: regenerate the same seed at smaller `AtMost` sizes and return
/// the smallest graph on which `fails` still holds.
pub fn shrink(
    seed: u64,
    forced: Option<Class>,
    fails: impl Fn(&MolGraph) -> bool,
) -> Option<Generated> {
    let mut best = None;
    for max in [8usize, 12, 16, 24, 32, 48, 64, 96, 128, 200] {
        let generated = generate(
            seed,
            &GenConfig {
                size: SizeMode::AtMost(max),
                forced,
            },
        );
        if fails(&generated.graph) {
            best = Some(generated);
            break;
        }
    }
    best
}
