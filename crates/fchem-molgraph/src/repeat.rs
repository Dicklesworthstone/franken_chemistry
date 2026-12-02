//! Terminal anonymous polymer attachment sites in fixed-bond repeat-unit records.

use super::*;

/// One terminal, anonymous single-bond attachment on a real atom. A site
/// consumes one unit of local valence and contributes zero chemical atoms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AttachmentSite {
    pub atom: usize,
}

/// A connected graph with open attachment sites, not a stoichiometric molecule.
/// This names the repeat-unit constitution; a complete polymer also requires
/// architecture, connectivity conventions, end groups and distribution data.
#[derive(Debug, Clone)]
pub struct RepeatUnit {
    atoms: Vec<Atom>,
    bonds: Vec<Bond>,
    sites: Vec<AttachmentSite>,
    code: Vec<u8>,
}

impl RepeatUnit {
    pub fn new(atoms: Vec<Atom>, bonds: Vec<Bond>, mut sites: Vec<AttachmentSite>) -> Result<Self> {
        if sites.is_empty() {
            return Err(syntax(
                "an open repeat unit requires at least one attachment site",
            ));
        }
        validate_graph(&atoms, &bonds, &sites)?;
        let (atoms, bonds) = fold_hydrogens(atoms, bonds, &mut sites);
        sites.sort_unstable();
        let mut counts = vec![0; atoms.len()];
        for site in &sites {
            counts[site.atom] += 1;
        }
        let mut components = canonical_components(&atoms, &bonds, Some(&counts))?;
        if components.len() != 1 {
            return Err(unsupported(
                "a repeat unit must form one connected real-atom component",
            ));
        }
        Ok(Self {
            atoms,
            bonds,
            sites,
            code: components.pop().expect("one checked component"),
        })
    }

    pub fn atoms(&self) -> &[Atom] {
        &self.atoms
    }
    pub fn bonds(&self) -> &[Bond] {
        &self.bonds
    }
    pub fn sites(&self) -> &[AttachmentSite] {
        &self.sites
    }

    /// Full graph identity in the molecule namespace. The separate repeat-unit
    /// schema precludes aliases with closed molecule records or a PolymerSpec.
    pub fn id(&self) -> Result<MoleculeId> {
        MoleculeId::of(self)
    }
}

impl PartialEq for RepeatUnit {
    fn eq(&self, other: &Self) -> bool {
        self.code == other.code
    }
}
impl Eq for RepeatUnit {}

impl Canonical for RepeatUnit {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        let cyclic = self.code[0] == 255;
        encoder.record(
            if cyclic {
                "molecule.repeat-unit.fixed-bonds.v2"
            } else {
                "molecule.repeat-unit.forest.v1"
            },
            |e| {
                e.text("attachment.anonymous-terminal-single.v1")?;
                e.text("hydrogen.attached-unlabelled-count.v1")?;
                e.text("stereo.unassigned.v1")?;
                e.text(if cyclic {
                    "aromaticity.unperceived.fixed-bonds.v1"
                } else {
                    "aromaticity.none.acyclic.v1"
                })?;
                e.text("tautomer.as-entered.v1")?;
                e.bytes(&self.code)
            },
        )
    }
}
