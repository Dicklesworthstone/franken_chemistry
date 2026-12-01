//! The molecular graph and its construction API (plan §13.3 "Content"; BD-036.01).
//!
//! A graph holds atoms (element, isotope, formal charge, hydrogen count under the declared
//! H convention), attachment sites, bonds with orders, every disconnected component, the
//! specified stereo configurations, and the tautomer/protonation indeterminacy flags.
//! The graph is structure only: it claims no property (INV-RUNG-07). Input atom order is
//! an input artefact and never reaches the identity (PD-27).

use fchem_formula::{Atom as FormulaAtom, Formula};
use std::collections::BTreeSet;
use std::fmt;

/// An element with an optional isotope mass-number label, as `fchem-formula` defines it.
///
/// Element identities reach this crate only through `fchem-formula` (its one `fchem-*`
/// dependency, §44.2 row 3).
pub type Nuclide = FormulaAtom;

/// A declared, named and versioned convention or model that enters the identity domain.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Convention {
    pub id: &'static str,
    pub version: u32,
}

impl fmt::Display for Convention {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.id, self.version)
    }
}

/// The one M0 hydrogen convention (hashed into every `MoleculeId`, §30.2).
///
/// Hydrogens are counts on the atom that carries them. A hydrogen stays a graph vertex
/// only when it carries information a count cannot: an isotope label, a charge, its own
/// hydrogen count, or a neighbour that is not exactly one non-hydrogen element atom
/// joined by a single bond (H2, a bare proton, a bridging hydrogen, a hydrogen on a site).
/// Perception folds every other hydrogen vertex into its neighbour's count.
pub const H_CONVENTION: Convention = Convention {
    id: "fchem.h-convention.counted-plain-h",
    version: 1,
};

/// Bond orders OpenSMILES distinguishes. `Aromatic` is meaningful only under the declared
/// aromaticity model (`crate::AROMATICITY_MODEL`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BondOrder {
    Single,
    Double,
    Triple,
    Quadruple,
    Aromatic,
}

impl BondOrder {
    /// Stable one-byte code used by the identity encoding.
    pub const fn code(self) -> u8 {
        match self {
            BondOrder::Single => 1,
            BondOrder::Double => 2,
            BondOrder::Triple => 3,
            BondOrder::Quadruple => 4,
            BondOrder::Aromatic => 5,
        }
    }

    /// Integer valence contribution of a Kekulé order; `None` for `Aromatic`.
    pub const fn kekule_valence(self) -> Option<u32> {
        match self {
            BondOrder::Single => Some(1),
            BondOrder::Double => Some(2),
            BondOrder::Triple => Some(3),
            BondOrder::Quadruple => Some(4),
            BondOrder::Aromatic => None,
        }
    }
}

/// One atom's content (§13.3): nuclide, formal charge and hydrogen count.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AtomSpec {
    pub nuclide: Nuclide,
    pub charge: i8,
    pub hydrogens: u8,
}

impl AtomSpec {
    /// A neutral atom of the element with this exact, case-sensitive symbol, no isotope
    /// label and no hydrogens.
    pub fn element(symbol: &str) -> Result<Self, GraphError> {
        Ok(Self {
            nuclide: parse_element(symbol)?,
            charge: 0,
            hydrogens: 0,
        })
    }

    /// The same atom with an isotope mass-number label (positive; a label asserts no mass).
    pub fn with_isotope(mut self, mass_number: u16) -> Result<Self, GraphError> {
        if mass_number == 0 {
            return Err(GraphError::ZeroIsotope);
        }
        self.nuclide.isotope = Some(mass_number);
        Ok(self)
    }

    pub fn with_charge(mut self, charge: i8) -> Self {
        self.charge = charge;
        self
    }

    pub fn with_hydrogens(mut self, hydrogens: u8) -> Self {
        self.hydrogens = hydrogens;
        self
    }

    pub fn atomic_number(&self) -> u8 {
        self.nuclide.element.atomic_number()
    }

    pub fn symbol(&self) -> &'static str {
        self.nuclide.element.symbol()
    }

    pub fn isotope(&self) -> Option<u16> {
        self.nuclide.isotope
    }

    pub fn is_hydrogen(&self) -> bool {
        self.atomic_number() == 1
    }
}

/// Resolve one element symbol through `fchem-formula`'s parser.
pub(crate) fn parse_element(symbol: &str) -> Result<Nuclide, GraphError> {
    let bytes = symbol.as_bytes();
    let shaped = !bytes.is_empty()
        && bytes.len() <= 3
        && bytes[0].is_ascii_uppercase()
        && bytes[1..].iter().all(u8::is_ascii_lowercase);
    if !shaped {
        return Err(GraphError::UnknownElement(symbol.to_string()));
    }
    let formula =
        Formula::parse(symbol).map_err(|_| GraphError::UnknownElement(symbol.to_string()))?;
    let mut atoms = formula.atoms().iter();
    match (atoms.next(), atoms.next()) {
        (Some((atom, 1)), None) if formula.charge() == 0 && atom.isotope.is_none() => Ok(*atom),
        _ => Err(GraphError::UnknownElement(symbol.to_string())),
    }
}

/// A graph vertex: an atom, or a repeat-unit attachment site (`*`), which is no element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Vertex {
    Atom(AtomSpec),
    AttachmentSite,
}

impl Vertex {
    pub fn atom(&self) -> Option<&AtomSpec> {
        match self {
            Vertex::Atom(atom) => Some(atom),
            Vertex::AttachmentSite => None,
        }
    }

    pub fn is_site(&self) -> bool {
        matches!(self, Vertex::AttachmentSite)
    }

    /// Hydrogen count carried by the vertex (zero for a site).
    pub fn hydrogens(&self) -> u8 {
        self.atom().map_or(0, |atom| atom.hydrogens)
    }

    /// True for a non-hydrogen element atom (the size cap counts these).
    pub fn is_heavy_atom(&self) -> bool {
        self.atom().is_some_and(|atom| !atom.is_hydrogen())
    }
}

/// A bond between two distinct vertices, stored with `a < b`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Bond {
    pub a: usize,
    pub b: usize,
    pub order: BondOrder,
}

impl Bond {
    pub fn other(&self, vertex: usize) -> usize {
        if self.a == vertex { self.b } else { self.a }
    }
}

/// One ligand of a stereo element: a neighbouring vertex or the centre's single counted
/// hydrogen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ligand {
    ImplicitHydrogen,
    Vertex(usize),
}

/// Tetrahedral handedness in OpenSMILES terms: looking from the first ligand, the other
/// three run anticlockwise (`@`) or clockwise (`@@`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Chirality {
    Anticlockwise,
    Clockwise,
}

impl Chirality {
    pub const fn flipped(self) -> Self {
        match self {
            Chirality::Anticlockwise => Chirality::Clockwise,
            Chirality::Clockwise => Chirality::Anticlockwise,
        }
    }

    pub(crate) const fn flipped_if(self, flip: bool) -> Self {
        if flip { self.flipped() } else { self }
    }
}

/// A specified tetrahedral configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TetrahedralSpec {
    pub center: usize,
    pub ligands: [Ligand; 4],
    pub chirality: Chirality,
}

/// Relation of the two reference ligands across a double bond.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DoubleBondConfig {
    /// Reference ligands on the same side.
    Cis,
    /// Reference ligands on opposite sides.
    Trans,
}

impl DoubleBondConfig {
    pub const fn flipped(self) -> Self {
        match self {
            DoubleBondConfig::Cis => DoubleBondConfig::Trans,
            DoubleBondConfig::Trans => DoubleBondConfig::Cis,
        }
    }
}

/// A specified double-bond configuration between `begin_ref` (a ligand of `begin`) and
/// `end_ref` (a ligand of `end`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DoubleBondSpec {
    pub begin: usize,
    pub end: usize,
    pub begin_ref: Ligand,
    pub end_ref: Ligand,
    pub config: DoubleBondConfig,
}

/// Whether a tautomeric or protonation state is determined.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum Determination {
    /// The drawn state is one representative; the state itself is not determined (default).
    #[default]
    Undetermined,
    /// The caller asserts the drawn state.
    Asserted,
}

/// The explicit indeterminacy flags carried in the identity (§13.3; INV-ID-10, INV-RUNG-08).
/// Tautomers are not canonicalized in v1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Indeterminacy {
    pub tautomer: Determination,
    pub protonation: Determination,
}

/// A malformed construction: no graph is returned. These are crate-local errors, not
/// `FCHEM-*` codes (no code is minted for an API-built malformed graph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphError {
    UnknownElement(String),
    ZeroIsotope,
    MissingVertex { index: usize, vertex_count: usize },
    SelfBond { vertex: usize },
    DuplicateBond { a: usize, b: usize },
    PropertyOnSite { vertex: usize },
    InvalidStereo(String),
    InvalidPermutation,
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GraphError::UnknownElement(symbol) => write!(f, "unknown element symbol {symbol:?}"),
            GraphError::ZeroIsotope => {
                f.write_str("an isotope label must be a positive mass number")
            }
            GraphError::MissingVertex {
                index,
                vertex_count,
            } => {
                write!(f, "vertex {index} does not exist ({vertex_count} vertices)")
            }
            GraphError::SelfBond { vertex } => write!(f, "vertex {vertex} cannot bond to itself"),
            GraphError::DuplicateBond { a, b } => {
                write!(f, "vertices {a} and {b} are already bonded")
            }
            GraphError::PropertyOnSite { vertex } => {
                write!(
                    f,
                    "vertex {vertex} is an attachment site and carries no atom property"
                )
            }
            GraphError::InvalidStereo(reason) => {
                write!(f, "invalid stereo specification: {reason}")
            }
            GraphError::InvalidPermutation => {
                f.write_str("relabelling is not a permutation of the vertices")
            }
        }
    }
}

impl std::error::Error for GraphError {}

/// Builds a [`MolGraph`] through the API (CG3-11's "built through the API" path).
///
/// The first construction error poisons the builder: `finish` then returns it and no graph,
/// so an ignored error can never yield a graph with a silently missing bond.
#[derive(Clone, Debug, Default)]
pub struct GraphBuilder {
    vertices: Vec<Vertex>,
    bonds: Vec<Bond>,
    bond_set: BTreeSet<(usize, usize)>,
    tetrahedral: Vec<TetrahedralSpec>,
    double_bonds: Vec<DoubleBondSpec>,
    indeterminacy: Indeterminacy,
    error: Option<GraphError>,
}

impl GraphBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    pub fn add_atom(&mut self, atom: AtomSpec) -> usize {
        self.vertices.push(Vertex::Atom(atom));
        self.vertices.len() - 1
    }

    pub fn add_site(&mut self) -> usize {
        self.vertices.push(Vertex::AttachmentSite);
        self.vertices.len() - 1
    }

    fn fail(&mut self, error: GraphError) -> Result<(), GraphError> {
        if self.error.is_none() {
            self.error = Some(error.clone());
        }
        Err(error)
    }

    fn check_vertex(&self, index: usize) -> Result<(), GraphError> {
        if index < self.vertices.len() {
            Ok(())
        } else {
            Err(GraphError::MissingVertex {
                index,
                vertex_count: self.vertices.len(),
            })
        }
    }

    pub fn add_bond(&mut self, a: usize, b: usize, order: BondOrder) -> Result<(), GraphError> {
        if let Err(error) = self.check_vertex(a).and_then(|()| self.check_vertex(b)) {
            return self.fail(error);
        }
        if a == b {
            return self.fail(GraphError::SelfBond { vertex: a });
        }
        let key = (a.min(b), a.max(b));
        if !self.bond_set.insert(key) {
            return self.fail(GraphError::DuplicateBond { a: key.0, b: key.1 });
        }
        self.bonds.push(Bond {
            a: key.0,
            b: key.1,
            order,
        });
        Ok(())
    }

    fn atom_mut(&mut self, vertex: usize) -> Result<&mut AtomSpec, GraphError> {
        self.check_vertex(vertex)?;
        match &mut self.vertices[vertex] {
            Vertex::Atom(atom) => Ok(atom),
            Vertex::AttachmentSite => Err(GraphError::PropertyOnSite { vertex }),
        }
    }

    pub fn set_hydrogens(&mut self, vertex: usize, hydrogens: u8) -> Result<(), GraphError> {
        match self.atom_mut(vertex) {
            Ok(atom) => {
                atom.hydrogens = hydrogens;
                Ok(())
            }
            Err(error) => self.fail(error),
        }
    }

    pub fn set_charge(&mut self, vertex: usize, charge: i8) -> Result<(), GraphError> {
        match self.atom_mut(vertex) {
            Ok(atom) => {
                atom.charge = charge;
                Ok(())
            }
            Err(error) => self.fail(error),
        }
    }

    pub fn add_tetrahedral(&mut self, spec: TetrahedralSpec) {
        self.tetrahedral.push(spec);
    }

    pub fn add_double_bond_stereo(&mut self, spec: DoubleBondSpec) {
        self.double_bonds.push(spec);
    }

    pub fn set_indeterminacy(&mut self, indeterminacy: Indeterminacy) {
        self.indeterminacy = indeterminacy;
    }

    /// Validate structure and stereo references and return the graph, or the first error.
    pub fn finish(self) -> Result<MolGraph, GraphError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        let graph = MolGraph::assemble(
            self.vertices,
            self.bonds,
            self.tetrahedral,
            self.double_bonds,
            self.indeterminacy,
        );
        graph.validate_stereo()?;
        Ok(graph)
    }
}

/// A validated molecular graph (§13.3 content). Construct it with [`GraphBuilder`] or the
/// SMILES reader.
#[derive(Clone, Debug)]
pub struct MolGraph {
    vertices: Vec<Vertex>,
    bonds: Vec<Bond>,
    adjacency: Vec<Vec<(usize, usize)>>,
    tetrahedral: Vec<TetrahedralSpec>,
    double_bonds: Vec<DoubleBondSpec>,
    indeterminacy: Indeterminacy,
}

impl MolGraph {
    pub(crate) fn assemble(
        vertices: Vec<Vertex>,
        bonds: Vec<Bond>,
        tetrahedral: Vec<TetrahedralSpec>,
        double_bonds: Vec<DoubleBondSpec>,
        indeterminacy: Indeterminacy,
    ) -> Self {
        let mut adjacency = vec![Vec::new(); vertices.len()];
        for (index, bond) in bonds.iter().enumerate() {
            adjacency[bond.a].push((bond.b, index));
            adjacency[bond.b].push((bond.a, index));
        }
        Self {
            vertices,
            bonds,
            adjacency,
            tetrahedral,
            double_bonds,
            indeterminacy,
        }
    }

    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    pub fn vertices(&self) -> &[Vertex] {
        &self.vertices
    }

    pub fn vertex(&self, index: usize) -> Option<&Vertex> {
        self.vertices.get(index)
    }

    pub fn bonds(&self) -> &[Bond] {
        &self.bonds
    }

    /// Neighbours of a vertex as `(neighbour, bond index)` in bond insertion order.
    pub fn neighbors(&self, vertex: usize) -> &[(usize, usize)] {
        self.adjacency.get(vertex).map_or(&[], Vec::as_slice)
    }

    pub fn degree(&self, vertex: usize) -> usize {
        self.neighbors(vertex).len()
    }

    pub fn bond_index(&self, a: usize, b: usize) -> Option<usize> {
        self.neighbors(a)
            .iter()
            .find(|(neighbor, _)| *neighbor == b)
            .map(|(_, bond)| *bond)
    }

    pub fn bond_order(&self, a: usize, b: usize) -> Option<BondOrder> {
        self.bond_index(a, b).map(|index| self.bonds[index].order)
    }

    pub fn tetrahedral_specs(&self) -> &[TetrahedralSpec] {
        &self.tetrahedral
    }

    pub fn double_bond_specs(&self) -> &[DoubleBondSpec] {
        &self.double_bonds
    }

    pub fn indeterminacy(&self) -> Indeterminacy {
        self.indeterminacy
    }

    /// The declared hydrogen convention this graph is read under.
    pub fn h_convention(&self) -> Convention {
        H_CONVENTION
    }

    /// Non-hydrogen element atoms; attachment sites and hydrogen vertices are excluded.
    pub fn heavy_atom_count(&self) -> usize {
        self.vertices.iter().filter(|v| v.is_heavy_atom()).count()
    }

    pub fn attachment_sites(&self) -> Vec<usize> {
        (0..self.vertices.len())
            .filter(|&i| self.vertices[i].is_site())
            .collect()
    }

    /// Component number per vertex, numbered in order of each component's lowest vertex.
    pub fn components(&self) -> Vec<usize> {
        let mut component = vec![usize::MAX; self.vertices.len()];
        let mut next = 0;
        let mut stack = Vec::new();
        for start in 0..self.vertices.len() {
            if component[start] != usize::MAX {
                continue;
            }
            component[start] = next;
            stack.push(start);
            while let Some(vertex) = stack.pop() {
                for &(neighbor, _) in &self.adjacency[vertex] {
                    if component[neighbor] == usize::MAX {
                        component[neighbor] = next;
                        stack.push(neighbor);
                    }
                }
            }
            next += 1;
        }
        component
    }

    pub fn component_count(&self) -> usize {
        self.components().into_iter().max().map_or(0, |max| max + 1)
    }

    /// The ligands of a would-be tetrahedral centre: neighbours plus counted hydrogens.
    pub(crate) fn ligand_count(&self, vertex: usize) -> usize {
        self.degree(vertex) + usize::from(self.vertices[vertex].hydrogens())
    }

    /// Ligands at one end of a double bond (neighbours except the partner, plus the end's
    /// single counted hydrogen if it has exactly one).
    pub(crate) fn end_ligands(&self, end: usize, partner: usize) -> Vec<Ligand> {
        let mut ligands: Vec<Ligand> = self
            .neighbors(end)
            .iter()
            .filter(|(neighbor, _)| *neighbor != partner)
            .map(|(neighbor, _)| Ligand::Vertex(*neighbor))
            .collect();
        if self.vertices[end].hydrogens() == 1 {
            ligands.push(Ligand::ImplicitHydrogen);
        }
        ligands
    }

    pub(crate) fn validate_stereo(&self) -> Result<(), GraphError> {
        let invalid = |reason: String| Err(GraphError::InvalidStereo(reason));
        let mut centers = BTreeSet::new();
        for spec in &self.tetrahedral {
            let center = spec.center;
            let Some(Vertex::Atom(atom)) = self.vertices.get(center) else {
                return invalid(format!("tetrahedral centre {center} is not an atom"));
            };
            if !centers.insert(center) {
                return invalid(format!("two tetrahedral configurations on atom {center}"));
            }
            if atom.hydrogens > 1 || self.ligand_count(center) != 4 {
                return invalid(format!(
                    "atom {center} has {} ligands and {} hydrogens; a tetrahedral centre needs four ligands and at most one hydrogen",
                    self.ligand_count(center),
                    atom.hydrogens
                ));
            }
            let mut expected: BTreeSet<Ligand> = self
                .neighbors(center)
                .iter()
                .map(|(neighbor, _)| Ligand::Vertex(*neighbor))
                .collect();
            if atom.hydrogens == 1 {
                expected.insert(Ligand::ImplicitHydrogen);
            }
            let given: BTreeSet<Ligand> = spec.ligands.iter().copied().collect();
            if given.len() != 4 || given != expected {
                return invalid(format!(
                    "the ligands of atom {center} must be its four neighbours and counted hydrogen, each once"
                ));
            }
        }
        let mut bonds = BTreeSet::new();
        for spec in &self.double_bonds {
            let (begin, end) = (spec.begin, spec.end);
            if self.bond_order(begin, end) != Some(BondOrder::Double) {
                return invalid(format!(
                    "atoms {begin} and {end} are not joined by a double bond"
                ));
            }
            if !bonds.insert((begin.min(end), begin.max(end))) {
                return invalid(format!(
                    "two configurations on the double bond {begin}={end}"
                ));
            }
            for (side, partner, reference) in
                [(begin, end, spec.begin_ref), (end, begin, spec.end_ref)]
            {
                if self.vertices[side].is_site() || self.vertices[side].hydrogens() > 1 {
                    return invalid(format!(
                        "double-bond end {side} must be an atom with at most one hydrogen"
                    ));
                }
                let ligands = self.end_ligands(side, partner);
                if ligands.is_empty() || ligands.len() > 2 || !ligands.contains(&reference) {
                    return invalid(format!(
                        "double-bond end {side} needs one or two ligands, and the reference must be one of them"
                    ));
                }
            }
        }
        Ok(())
    }

    /// The same graph with vertex `i` moved to `permutation[i]`; bonds and stereo follow.
    pub fn relabeled(&self, permutation: &[usize]) -> Result<MolGraph, GraphError> {
        let n = self.vertices.len();
        if permutation.len() != n {
            return Err(GraphError::InvalidPermutation);
        }
        let mut seen = vec![false; n];
        for &target in permutation {
            if target >= n || std::mem::replace(&mut seen[target], true) {
                return Err(GraphError::InvalidPermutation);
            }
        }
        let mut vertices = vec![Vertex::AttachmentSite; n];
        for (old, vertex) in self.vertices.iter().enumerate() {
            vertices[permutation[old]] = *vertex;
        }
        let map_ligand = |ligand: Ligand| match ligand {
            Ligand::Vertex(v) => Ligand::Vertex(permutation[v]),
            Ligand::ImplicitHydrogen => Ligand::ImplicitHydrogen,
        };
        let bonds = self
            .bonds
            .iter()
            .map(|bond| {
                let (a, b) = (permutation[bond.a], permutation[bond.b]);
                Bond {
                    a: a.min(b),
                    b: a.max(b),
                    order: bond.order,
                }
            })
            .collect();
        let tetrahedral = self
            .tetrahedral
            .iter()
            .map(|spec| TetrahedralSpec {
                center: permutation[spec.center],
                ligands: spec.ligands.map(map_ligand),
                chirality: spec.chirality,
            })
            .collect();
        let double_bonds = self
            .double_bonds
            .iter()
            .map(|spec| DoubleBondSpec {
                begin: permutation[spec.begin],
                end: permutation[spec.end],
                begin_ref: map_ligand(spec.begin_ref),
                end_ref: map_ligand(spec.end_ref),
                config: spec.config,
            })
            .collect();
        Ok(MolGraph::assemble(
            vertices,
            bonds,
            tetrahedral,
            double_bonds,
            self.indeterminacy,
        ))
    }

    /// Tetrahedral specs with ligands sorted (hydrogen first, then vertex index) and the
    /// handedness adjusted for the permutation parity, sorted by centre.
    pub(crate) fn normalized_tetrahedral(&self) -> Vec<TetrahedralSpec> {
        let mut specs: Vec<TetrahedralSpec> = self
            .tetrahedral
            .iter()
            .map(|spec| {
                let mut ligands = spec.ligands;
                let odd = sort_parity_is_odd(&mut ligands);
                TetrahedralSpec {
                    center: spec.center,
                    ligands,
                    chirality: spec.chirality.flipped_if(odd),
                }
            })
            .collect();
        specs.sort_by_key(|spec| spec.center);
        specs
    }

    /// Double-bond specs with `begin < end` and each reference the least ligand of its end.
    pub(crate) fn normalized_double_bonds(&self) -> Vec<DoubleBondSpec> {
        let mut specs: Vec<DoubleBondSpec> = self
            .double_bonds
            .iter()
            .map(|spec| {
                let (begin, end, begin_ref, end_ref) = if spec.begin < spec.end {
                    (spec.begin, spec.end, spec.begin_ref, spec.end_ref)
                } else {
                    (spec.end, spec.begin, spec.end_ref, spec.begin_ref)
                };
                let least_begin = self.end_ligands(begin, end).into_iter().min();
                let least_end = self.end_ligands(end, begin).into_iter().min();
                let mut config = spec.config;
                let mut out_begin = begin_ref;
                let mut out_end = end_ref;
                if let Some(least) = least_begin
                    && least != begin_ref
                {
                    config = config.flipped();
                    out_begin = least;
                }
                if let Some(least) = least_end
                    && least != end_ref
                {
                    config = config.flipped();
                    out_end = least;
                }
                DoubleBondSpec {
                    begin,
                    end,
                    begin_ref: out_begin,
                    end_ref: out_end,
                    config,
                }
            })
            .collect();
        specs.sort_by_key(|spec| (spec.begin, spec.end));
        specs
    }

    pub(crate) fn into_parts(
        self,
    ) -> (
        Vec<Vertex>,
        Vec<Bond>,
        Vec<TetrahedralSpec>,
        Vec<DoubleBondSpec>,
        Indeterminacy,
    ) {
        (
            self.vertices,
            self.bonds,
            self.tetrahedral,
            self.double_bonds,
            self.indeterminacy,
        )
    }
}

/// Equality of indexed graphs: same vertices in order, same bond set, same stereo meaning
/// (ligand order and reference choice normalized) and same flags. Two isomorphic graphs
/// with different atom orders are *not* equal here; identity equality is `MoleculeId`'s.
impl PartialEq for MolGraph {
    fn eq(&self, other: &Self) -> bool {
        let mut mine = self.bonds.clone();
        let mut theirs = other.bonds.clone();
        mine.sort();
        theirs.sort();
        self.vertices == other.vertices
            && mine == theirs
            && self.normalized_tetrahedral() == other.normalized_tetrahedral()
            && self.normalized_double_bonds() == other.normalized_double_bonds()
            && self.indeterminacy == other.indeterminacy
    }
}

impl Eq for MolGraph {}

/// Sort four ligands ascending and report whether the sorting permutation was odd.
pub(crate) fn sort_parity_is_odd<T: Ord + Copy>(items: &mut [T]) -> bool {
    let mut odd = false;
    for i in 1..items.len() {
        let mut j = i;
        while j > 0 && items[j - 1] > items[j] {
            items.swap(j - 1, j);
            odd = !odd;
            j -= 1;
        }
    }
    odd
}
