//! Ingredient identity and resolution: an ingredient reference is hashed into an identity record whatever its case,
//! and resolved to a [`StructureRef`] or a typed refusal (§30.2, §30.7 J-A note, §31.1; BD-043.07).
//!
//! [`IngredientRef`] here is an interim stand-in for BD-041.03's `IngredientRef` (owner `fchem-formulation`, §30.2
//! kind `ingredient`) with the same four cases, replaced by the owner's type when it lands. An opaque grade is a
//! first-class identity (§31.1 "structure may stay hidden"; §31.4): [`IngredientRef::id`] hashes it like any other
//! case, and only [`IngredientRef::resolve`], which asks for a structure, refuses it.
//!
//! [`OpaqueGrade`] carries §31.1's supplier, grade and [`SpecRevisionRef`] (`doc_hash`, `revision`, `tier`). §31.1
//! types the supplier as a `String`; a grade whose spec document names no supplier gets
//! [`Supplier::NOT_NAMED_BY_SPEC`], which is hashed as a distinct value, instead of an invented name. [`LicenseTier`]
//! is §33.2's enum, interim here until its owner lands; its display names are the §33.2 tier names.
//!
//! An ingredient reference carries no lot: a lot is a receipt and never part of an ingredient reference (INV-ID-08),
//! so there is no lot case or field to build:
//!
//! ```compile_fail
//! let _ = fchem_registry::IngredientRef::Lot("lot-0001".to_owned());
//! ```

use crate::refusal::{Refusal, RefusalCode};
use crate::structure::{FormulationId, FullHash, StructureRef};
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Id, IdKind};
use fchem_molgraph::MoleculeId;
use fs_blake3::ContentHash;
use std::fmt;

/// §33.2 `LicenseTier`. Interim here: no crate defines it yet, and BD-052 computes placement tiers at M0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LicenseTier {
    OpenRedistributable,
    ShareAlikeIsolated,
    AttributedFactsBounded,
    QuarantinedNoRedistribute,
}

impl LicenseTier {
    pub const ALL: [Self; 4] = [
        Self::OpenRedistributable,
        Self::ShareAlikeIsolated,
        Self::AttributedFactsBounded,
        Self::QuarantinedNoRedistribute,
    ];

    /// The stable encoding byte. Never renumber: it is hashed into every opaque-grade identity.
    pub const fn tag(self) -> u8 {
        match self {
            Self::OpenRedistributable => 1,
            Self::ShareAlikeIsolated => 2,
            Self::AttributedFactsBounded => 3,
            Self::QuarantinedNoRedistribute => 4,
        }
    }

    /// The §33.2 display name (`T-OPEN`, `T-SHAREALIKE`, `T-FACTS`, `T-QUARANTINE`).
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::OpenRedistributable => "T-OPEN",
            Self::ShareAlikeIsolated => "T-SHAREALIKE",
            Self::AttributedFactsBounded => "T-FACTS",
            Self::QuarantinedNoRedistribute => "T-QUARANTINE",
        }
    }

    /// The tier for a §33.2 display name; `None` for anything else (no case folding, no guessing).
    pub fn from_display_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|tier| tier.display_name() == name)
    }

    fn from_tag(tag: u8) -> fchem_elements::Result<Self> {
        Self::ALL
            .into_iter()
            .find(|tier| tier.tag() == tag)
            .ok_or_else(|| codec::malformed(&format!("licence tier byte {tag} is not a tier")))
    }
}

impl fmt::Display for LicenseTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display_name())
    }
}

fn missing(what: &str, repair: &str) -> Refusal {
    Refusal::new(
        RefusalCode::MissingAxis,
        format!("{what} is blank, so the reference names no single grade or datasheet revision"),
        repair,
    )
}

fn blank(text: &str) -> bool {
    text.trim().is_empty()
}

/// §31.1 `SpecRevisionRef`: a datasheet (or card) by content hash, its revision label and its licence tier. A new
/// datasheet revision is a new `SpecRevisionRef` (§31.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SpecRevisionRef {
    doc_hash: ContentHash,
    revision: String,
    tier: LicenseTier,
}

impl SpecRevisionRef {
    /// Refuses `FCHEM-ID-MISSING-AXIS` for a blank revision label.
    pub fn new(
        doc_hash: ContentHash,
        revision: impl Into<String>,
        tier: LicenseTier,
    ) -> Result<Self, Refusal> {
        let revision = revision.into();
        if blank(&revision) {
            return Err(missing(
                "the spec revision label",
                "State the datasheet's revision label as printed on it.",
            ));
        }
        Ok(Self {
            doc_hash,
            revision,
            tier,
        })
    }

    pub const fn doc_hash(&self) -> ContentHash {
        self.doc_hash
    }

    pub fn revision(&self) -> &str {
        &self.revision
    }

    pub const fn tier(&self) -> LicenseTier {
        self.tier
    }
}

/// The supplier of an opaque grade: a stated name, or [`Supplier::NOT_NAMED_BY_SPEC`] when the spec document names
/// none. The two never compare equal and hash differently.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Supplier(Option<String>);

impl Supplier {
    /// The spec document names no supplier. Recorded as such, never filled with a guess.
    pub const NOT_NAMED_BY_SPEC: Self = Self(None);

    /// A stated supplier name; refuses `FCHEM-ID-MISSING-AXIS` when blank.
    pub fn named(name: impl Into<String>) -> Result<Self, Refusal> {
        let name = name.into();
        if blank(&name) {
            return Err(missing(
                "the supplier name",
                "State the supplier the datasheet names, or record that it names none (Supplier::NOT_NAMED_BY_SPEC).",
            ));
        }
        Ok(Self(Some(name)))
    }

    /// The stated name; `None` when the spec names no supplier.
    pub fn name(&self) -> Option<&str> {
        self.0.as_deref()
    }
}

/// §31.1 `IngredientRef::OpaqueGrade`: a commercial or synthetic grade whose structure stays hidden.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OpaqueGrade {
    supplier: Supplier,
    grade: String,
    spec: SpecRevisionRef,
}

impl OpaqueGrade {
    /// Refuses `FCHEM-ID-MISSING-AXIS` for a blank grade name.
    pub fn new(
        supplier: Supplier,
        grade: impl Into<String>,
        spec: SpecRevisionRef,
    ) -> Result<Self, Refusal> {
        let grade = grade.into();
        if blank(&grade) {
            return Err(missing(
                "the grade name",
                "State the grade name as the datasheet prints it.",
            ));
        }
        Ok(Self {
            supplier,
            grade,
            spec,
        })
    }

    pub const fn supplier(&self) -> &Supplier {
        &self.supplier
    }

    pub fn grade(&self) -> &str {
        &self.grade
    }

    pub const fn spec(&self) -> &SpecRevisionRef {
        &self.spec
    }
}

/// Identity kind of an `IngredientRef` record (§30.2 kind `ingredient`).
#[derive(Debug)]
pub enum IngredientKind {}

impl IdKind for IngredientKind {
    const KIND: &'static str = "ingredient";
}

/// What an ingredient is, by identity (§30.2 `IngredientRef`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IngredientRef {
    /// A discrete molecule.
    Molecule(MoleculeId),
    /// A polymer, by its repeat-unit graph's `MoleculeId` (the graph with `*` attachment sites) until BD-038's
    /// `PolymerSpecId` lands.
    Polymer(MoleculeId),
    /// A phase-change-material capsule subassembly, by the subassembly's formulation identity.
    PcmSubassembly(FormulationId),
    /// An opaque grade with its supplier and spec revision: its composition is not known.
    OpaqueGrade(OpaqueGrade),
}

impl IngredientRef {
    /// The ingredient's identity record id, for every case, opaque grades included (§31.1).
    pub fn id(&self) -> Id<IngredientKind> {
        Id::of(self)
    }

    /// `fchem:ingredient:<hex64>` of the record id.
    pub fn display(&self) -> String {
        self.id().display()
    }

    /// The case name used in logs and fixtures.
    pub const fn case(&self) -> &'static str {
        match self {
            Self::Molecule(_) => "molecule",
            Self::Polymer(_) => "polymer",
            Self::PcmSubassembly(_) => "pcm-subassembly",
            Self::OpaqueGrade(_) => "opaque-grade",
        }
    }

    const fn tag(&self) -> u8 {
        match self {
            Self::Molecule(_) => 1,
            Self::Polymer(_) => 2,
            Self::PcmSubassembly(_) => 3,
            Self::OpaqueGrade(_) => 4,
        }
    }

    /// The ingredient's structure, or `FCHEM-ID-UNKNOWN-COMPOSITION` for an opaque grade. Nothing is inferred from a
    /// grade name. This is structure resolution, not identity: an opaque grade still has an [`IngredientRef::id`].
    pub fn resolve(&self) -> Result<StructureRef, Refusal> {
        match self {
            Self::Molecule(id) => Ok(StructureRef::molecule(id)),
            Self::Polymer(repeat_unit) => Ok(StructureRef::repeat_unit(repeat_unit)),
            Self::PcmSubassembly(id) => Ok(StructureRef::formulation(id)),
            Self::OpaqueGrade(grade) => Err(Refusal::new(
                RefusalCode::UnknownComposition,
                format!(
                    "opaque grade {:?} (supplier {}, spec revision {:?}, {}) has no stated composition",
                    grade.grade,
                    grade
                        .supplier
                        .name()
                        .map_or_else(|| "not named by its spec".to_owned(), |n| format!("{n:?}")),
                    grade.spec.revision,
                    grade.spec.tier,
                ),
                "Supply the grade's composition as molecules or a polymer spec, or keep it opaque and use measured \
                 cards only.",
            )),
        }
    }
}

impl Canonical for IngredientRef {
    type Kind = IngredientKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.tag());
        match self {
            Self::Molecule(id) | Self::Polymer(id) => encoder.field(&FullHash(id.content_hash())),
            Self::PcmSubassembly(id) => encoder.field(id),
            Self::OpaqueGrade(grade) => {
                encoder.field(&grade.supplier.0);
                encoder.str_field(&grade.grade);
                encoder.field(&FullHash(grade.spec.doc_hash));
                encoder.str_field(&grade.spec.revision);
                encoder.field(&grade.spec.tier.tag());
            }
        }
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let refused = |r: Refusal| codec::malformed(&r.reason);
        match decoder.field::<u8>()? {
            1 => Ok(Self::Molecule(MoleculeId::from_content_hash(
                decoder.field::<FullHash>()?.0,
            ))),
            2 => Ok(Self::Polymer(MoleculeId::from_content_hash(
                decoder.field::<FullHash>()?.0,
            ))),
            3 => Ok(Self::PcmSubassembly(decoder.field()?)),
            4 => {
                let supplier = match decoder.field::<Option<String>>()? {
                    None => Supplier::NOT_NAMED_BY_SPEC,
                    Some(name) => Supplier::named(name).map_err(refused)?,
                };
                let grade: String = decoder.field()?;
                let FullHash(doc_hash) = decoder.field()?;
                let revision: String = decoder.field()?;
                let tier = LicenseTier::from_tag(decoder.field::<u8>()?)?;
                let spec = SpecRevisionRef::new(doc_hash, revision, tier).map_err(refused)?;
                Ok(Self::OpaqueGrade(
                    OpaqueGrade::new(supplier, grade, spec).map_err(refused)?,
                ))
            }
            other => Err(codec::malformed(&format!(
                "ingredient case byte {other} is not one of the four cases"
            ))),
        }
    }
}
