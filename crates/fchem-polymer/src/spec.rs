//! `PolymerSpec` (plan §13.4, §30.2; BD-038.01): repeat units with typed attachment sites, architecture, end groups
//! and an MWD artefact with its basis.
//!
//! A repeat unit or end group is a perceived `fchem-molgraph` [`Molecule`] whose `*` vertices each carry a
//! [`SiteType`], the BigSMILES bonding descriptor `$`, `<` or `>` (§13.4). Its identity hashes the typing: the typed
//! graph is re-expressed as a molgraph graph in which a site of type `$`, `<` or `>` carries one, two or three
//! pendant `*` vertices, and that graph's canonical `MoleculeId` is the key. A real unit never has a site bonded to a
//! site (every site is terminal, checked here), so the re-expression is injective, and atom order cannot change the
//! key because `MoleculeId` is canonical (CG3-01).
//!
//! Sequence architecture, tacticity correlations and branch-length distributions are explicit [`Microstructure`]
//! declarations (BD-552.05). No API infers them from the repeat-unit graph (§13.4; §30.8).
//!
//! Mn and Mw are never integers: [`crate::Mwd`] holds exact rationals or intervals, and nothing here accepts an
//! integer molar mass (PD-14; CG0-01).

use crate::architecture::Architecture;
use crate::microstructure::Microstructure;
use crate::mwd::Mwd;
use crate::polymer::{PolymerSpecContent, PolymerSpecId, canonical_content};
use crate::refusal::{Refusal, SpecError};
use fchem_molgraph::{BondOrder, GraphBuilder, Molecule, MoleculeId, Vertex};
use std::collections::BTreeMap;
use std::fmt;

/// A BigSMILES bonding descriptor on an attachment site (§13.4): `$` bonds to `$`; `<` bonds to `>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SiteType {
    /// `[$]`: non-directional (AA-type).
    Dollar,
    /// `[<]`: bonds only to `[>]`.
    Lt,
    /// `[>]`: bonds only to `[<]`.
    Gt,
}

impl SiteType {
    pub const ALL: [SiteType; 3] = [SiteType::Dollar, SiteType::Lt, SiteType::Gt];

    /// The descriptor character.
    pub const fn symbol(self) -> char {
        match self {
            SiteType::Dollar => '$',
            SiteType::Lt => '<',
            SiteType::Gt => '>',
        }
    }

    /// The descriptor this one bonds to.
    pub const fn partner(self) -> SiteType {
        match self {
            SiteType::Dollar => SiteType::Dollar,
            SiteType::Lt => SiteType::Gt,
            SiteType::Gt => SiteType::Lt,
        }
    }

    /// Pendant `*` vertices in the identity re-expression. Never renumber: it changes every id.
    const fn marker_count(self) -> usize {
        match self {
            SiteType::Dollar => 1,
            SiteType::Lt => 2,
            SiteType::Gt => 3,
        }
    }
}

impl fmt::Display for SiteType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.symbol())
    }
}

/// A perceived graph with typed `*` sites: the shared body of [`RepeatUnit`] and [`EndGroup`].
#[derive(Clone, Debug, PartialEq, Eq)]
struct TypedGraph {
    molecule: Molecule,
    sites: BTreeMap<usize, SiteType>,
    /// Identity keys under the stated typing and under the conjugate typing (`<` and `>` swapped).
    keys: [[u8; 32]; 2],
}

fn terminal_site(molecule: &Molecule, vertex: usize) -> bool {
    let graph = molecule.graph();
    let neighbors = graph.neighbors(vertex);
    neighbors.len() == 1
        && graph.vertex(neighbors[0].0).is_some_and(|v| !v.is_site())
        && graph.bonds()[neighbors[0].1].order == BondOrder::Single
}

impl TypedGraph {
    fn new(
        molecule: Molecule,
        sites: impl IntoIterator<Item = (usize, SiteType)>,
        role: &'static str,
    ) -> Result<Self, SpecError> {
        let graph = molecule.graph();
        let mut typed = BTreeMap::new();
        for (vertex, site_type) in sites {
            if !graph.vertex(vertex).is_some_and(Vertex::is_site) {
                return Err(SpecError::SiteTyping(format!(
                    "vertex {vertex} of the {role} is not a * attachment site and takes no type"
                )));
            }
            if typed.insert(vertex, site_type).is_some() {
                return Err(SpecError::SiteTyping(format!(
                    "site {vertex} of the {role} is typed twice"
                )));
            }
        }
        for vertex in graph.attachment_sites() {
            if !typed.contains_key(&vertex) {
                return Err(SpecError::SiteTyping(format!(
                    "site {vertex} of the {role} has no descriptor type"
                )));
            }
            if !terminal_site(&molecule, vertex) {
                return Err(SpecError::SiteBond { vertex });
            }
        }
        let keys = [
            typed_key(&molecule, &typed, false)?,
            typed_key(&molecule, &typed, true)?,
        ];
        Ok(Self {
            molecule,
            sites: typed,
            keys,
        })
    }
}

/// The canonical id of the typed re-expression of `molecule` (see the module docs).
fn typed_key(
    molecule: &Molecule,
    sites: &BTreeMap<usize, SiteType>,
    conjugate: bool,
) -> Result<[u8; 32], SpecError> {
    let graph = molecule.graph();
    let mut builder = GraphBuilder::new();
    for vertex in graph.vertices() {
        match vertex {
            Vertex::Atom(atom) => builder.add_atom(*atom),
            Vertex::AttachmentSite => builder.add_site(),
        };
    }
    let malformed = |e: fchem_molgraph::GraphError| SpecError::SiteTyping(e.to_string());
    for bond in graph.bonds() {
        builder
            .add_bond(bond.a, bond.b, bond.order)
            .map_err(malformed)?;
    }
    for spec in graph.tetrahedral_specs() {
        builder.add_tetrahedral(*spec);
    }
    for spec in graph.double_bond_specs() {
        builder.add_double_bond_stereo(*spec);
    }
    builder.set_indeterminacy(graph.indeterminacy());
    for (&vertex, &site_type) in sites {
        let site_type = if conjugate {
            site_type.partner()
        } else {
            site_type
        };
        for _ in 0..site_type.marker_count() {
            let pendant = builder.add_site();
            builder
                .add_bond(vertex, pendant, BondOrder::Single)
                .map_err(malformed)?;
        }
    }
    let marked = builder.finish().map_err(malformed)?;
    let identity = Molecule::perceive(marked)
        .and_then(|m| MoleculeId::of(&m))
        .map_err(|r| Refusal::graph(r, "typed-site identity"))?;
    Ok(*identity.as_bytes())
}

/// A repeat unit: a molgraph with at least two typed `*` attachment sites (§13.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepeatUnit(TypedGraph);

impl RepeatUnit {
    /// `sites` types every `*` vertex of `molecule` by vertex index. Refuses fewer than two sites, an untyped or
    /// non-terminal site, and a type on an atom; a molgraph identity refusal (size cap) is passed through.
    pub fn new(
        molecule: Molecule,
        sites: impl IntoIterator<Item = (usize, SiteType)>,
    ) -> Result<Self, SpecError> {
        let typed = TypedGraph::new(molecule, sites, "repeat unit")?;
        if typed.sites.len() < 2 {
            return Err(SpecError::SiteCount {
                role: "repeat unit",
                found: typed.sites.len(),
            });
        }
        Ok(Self(typed))
    }

    /// The PSMILES path (G-WEDGE-00 row 4; BD-039): `molecule` is a PSMILES as `fchem_molgraph::read_smiles` reads
    /// it. A PSMILES repeat unit has exactly two `*` sites, and the second site of one unit bonds to the first site
    /// of the next, so the sites are typed head to tail: the first in text order `[<]`, the second `[>]` (the reader
    /// numbers vertices in text order and perception keeps that order). Every failure is a typed [`Refusal`]: a site
    /// count other than two, or a site that is not one single bond to one atom (a `=`, `#` or `$` bond to `*` is a
    /// double-, triple- or quadruple-bond descriptor, outside the M0 subset as on the BigSMILES path), refuses
    /// `FCHEM-IO-BIGSMILES-DESC`; a typed key above molgraph's size cap passes `FCHEM-IO-GRAPH-SIZE-CAP` through.
    /// Nothing is repaired.
    pub fn from_psmiles(molecule: Molecule) -> Result<Self, Refusal> {
        const CONNECTION: &str = "Check each * against the source structure. M0 requires one single bond to one atom \
                                  per site. Preserve the original bond order. If the connection is genuine, this \
                                  subset cannot represent the unit.";
        let sites = molecule.graph().attachment_sites();
        let &[head, tail] = sites.as_slice() else {
            let repair = if sites.len() < 2 {
                "Check the repeat boundaries in the source structure. PSMILES needs two * attachment sites. \
                 Supply both sites only if the source identifies them."
            } else if sites.iter().all(|&v| terminal_site(&molecule, v)) {
                "PSMILES describes two sites here. For a unit with more sites, keep all of them and use \
                 RepeatUnit::new with an explicit site type at each attachment."
            } else {
                CONNECTION
            };
            return Err(Refusal::psmiles(
                format!(
                    "a PSMILES repeat unit has exactly two * sites; this one has {}",
                    sites.len()
                ),
                repair,
            ));
        };
        Self::new(molecule, [(head, SiteType::Lt), (tail, SiteType::Gt)]).map_err(|error| {
            match error {
                SpecError::Refused(refusal) => refusal,
                other => Refusal::psmiles(other.to_string(), CONNECTION),
            }
        })
    }

    pub fn molecule(&self) -> &Molecule {
        &self.0.molecule
    }

    /// The typed sites by vertex index.
    pub fn sites(&self) -> &BTreeMap<usize, SiteType> {
        &self.0.sites
    }

    /// The typed identity key (32 bytes; the conjugate typing has its own).
    pub fn key(&self) -> [u8; 32] {
        self.0.keys[0]
    }

    pub(crate) fn keys(&self) -> [[u8; 32]; 2] {
        self.0.keys
    }
}

/// An end group: a molgraph with exactly one typed `*` site, capping a chain end (§13.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndGroup(TypedGraph);

impl EndGroup {
    pub fn new(
        molecule: Molecule,
        sites: impl IntoIterator<Item = (usize, SiteType)>,
    ) -> Result<Self, SpecError> {
        let typed = TypedGraph::new(molecule, sites, "end group")?;
        if typed.sites.len() != 1 {
            return Err(SpecError::SiteCount {
                role: "end group",
                found: typed.sites.len(),
            });
        }
        Ok(Self(typed))
    }

    pub fn molecule(&self) -> &Molecule {
        &self.0.molecule
    }

    /// The one site and its type.
    pub fn site(&self) -> (usize, SiteType) {
        let (&vertex, &site_type) = self
            .0
            .sites
            .iter()
            .next()
            .expect("one site by construction");
        (vertex, site_type)
    }

    pub fn key(&self) -> [u8; 32] {
        self.0.keys[0]
    }

    pub(crate) fn keys(&self) -> [[u8; 32]; 2] {
        self.0.keys
    }
}

/// End groups as stated, or explicitly unstated. "Unstated" is hashed as its own value, never as an empty list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EndGroups {
    Unstated,
    Stated(Vec<EndGroup>),
}

/// A polymer specification (§13.4). Its id is computed at construction and carries no colour (§13.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolymerSpec {
    repeat_units: Vec<RepeatUnit>,
    architecture: Architecture,
    end_groups: EndGroups,
    mwd: Mwd,
    microstructure: Microstructure,
    id: PolymerSpecId,
}

impl PolymerSpec {
    /// Refuses no repeat unit, a repeated unit or end group, an empty stated end-group list, and a linear
    /// architecture with a unit that does not have exactly two sites. The MWD is validated by its own constructor.
    pub fn new(
        repeat_units: Vec<RepeatUnit>,
        architecture: Architecture,
        end_groups: EndGroups,
        mwd: Mwd,
    ) -> Result<Self, SpecError> {
        if repeat_units.is_empty() {
            return Err(SpecError::NoRepeatUnits);
        }
        let mut seen = std::collections::BTreeSet::new();
        if !repeat_units.iter().all(|unit| seen.insert(unit.key())) {
            return Err(SpecError::Duplicate("repeat unit"));
        }
        if let EndGroups::Stated(groups) = &end_groups {
            if groups.is_empty() {
                return Err(SpecError::Field(
                    "a stated end-group list is empty; use EndGroups::Unstated when they are not known".to_owned(),
                ));
            }
            let mut seen = std::collections::BTreeSet::new();
            if !groups.iter().all(|group| seen.insert(group.key())) {
                return Err(SpecError::Duplicate("end group"));
            }
        }
        if architecture == Architecture::Linear
            && let Some(unit) = repeat_units.iter().find(|u| u.sites().len() != 2)
        {
            return Err(SpecError::Architecture(format!(
                "a linear architecture needs bifunctional units; one unit has {} sites",
                unit.sites().len()
            )));
        }
        let microstructure = Microstructure::default();
        let id = canonical_content(
            &repeat_units,
            &architecture,
            &end_groups,
            &mwd,
            &microstructure,
        )
        .id();
        Ok(Self {
            repeat_units,
            architecture,
            end_groups,
            mwd,
            microstructure,
            id,
        })
    }

    pub fn repeat_units(&self) -> &[RepeatUnit] {
        &self.repeat_units
    }

    pub fn architecture(&self) -> &Architecture {
        &self.architecture
    }

    pub fn end_groups(&self) -> &EndGroups {
        &self.end_groups
    }

    pub fn mwd(&self) -> &Mwd {
        &self.mwd
    }

    /// Declared partial knowledge; a legacy spec has three explicit unknowns.
    pub fn microstructure(&self) -> &Microstructure {
        &self.microstructure
    }

    /// Return this spec with the supplied declaration. Changes its identity whenever the declaration changes.
    ///
    /// A declaration with any stated field uses the v2 identity domain. Three unknowns retain the exact v1 bytes
    /// and id; old records are never rewritten. Contradictions with an explicitly linear/branched topology refuse.
    pub fn with_microstructure(
        mut self,
        microstructure: Microstructure,
    ) -> Result<Self, SpecError> {
        microstructure.validate(&self.architecture)?;
        self.microstructure = microstructure;
        self.id = self.content().id();
        Ok(self)
    }

    /// The `PolymerSpecId` (kind `polymer`). Identity, not a property claim: it carries no colour (§13.5).
    pub fn id(&self) -> PolymerSpecId {
        self.id
    }

    /// The §30.2 hashed content in canonical form; `content().id() == id()`.
    pub fn content(&self) -> PolymerSpecContent {
        canonical_content(
            &self.repeat_units,
            &self.architecture,
            &self.end_groups,
            &self.mwd,
            &self.microstructure,
        )
    }
}
