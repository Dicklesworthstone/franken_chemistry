//! The ingredient catalogue: `IngredientRef`, `SpecRevisionRef`, `LotReceipt` and `IngredientCard` (§31.1, §31.4;
//! §30.2 kind `ingredient`; BD-041.03).
//!
//! An ingredient is named by identity: a molecule (`MoleculeId`), a polymer (`PolymerSpecId`), a PCM capsule
//! subassembly (core, shell and the core mass fraction interval), or an opaque grade with its supplier and spec
//! revision. An opaque grade is a first-class ingredient: it has an identity, a card and datasheet lookups, all legal
//! with its structure hidden (B4). Only a composition-dependent operation (an element balance, a group contribution,
//! composition closure) asks for a resolved composition, and it refuses `FCHEM-ID-UNKNOWN-COMPOSITION` for an opaque
//! grade, or for a composition held only as a ledger hypothesis (an IW-06 grade-ensemble member), naming what is
//! needed (§29.6 ID row; §31.4).
//!
//! The opaque-grade design (`Supplier` with an explicit "not named by spec" value, `SpecRevisionRef` with `doc_hash`,
//! `revision` and `tier`, and the §33.2 `LicenseTier`) was first built as an interim stand-in in `fchem-registry`
//! (BD-043.07) and lives here with its owner (§30.2).
//!
//! A lot is a receipt bound to a physical specimen (§35), never part of an ingredient's or a recipe's identity: there
//! is no lot case of `IngredientRef`, and a [`LotReceipt`] cannot stand where an ingredient is expected:
//!
//! ```compile_fail,E0308
//! use fchem_formulation::formulation::{IngredientRef, LotReceipt};
//! fn slot_ingredient(_: IngredientRef) {}
//! fn record(lot: LotReceipt) {
//!     slot_ingredient(lot);
//! }
//! ```

use crate::refusal::{FormulationCode, FormulationRefusal, FormulationResult};
use crate::units::{AcidNumber, Density, EquivalentWeight, NcoContent, OhNumber};
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Field, Id, IdKind};
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_molgraph::MoleculeId;
use fchem_polymer::{
    Architecture, FCHEM_IO_BIGSMILES_DESC, MolarMass, Moments, Mwd, MwdBasis, MwdForm,
    ParametricFamily, PolymerSpecId, parse_bigsmiles,
};
use fs_blake3::ContentHash;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

const MAX_TEXT_BYTES: usize = 512;
/// A PCM subassembly nests at most this deep (a capsule inside a capsule inside …).
pub const MAX_NESTING: usize = 4;

fn missing(what: &str, repair: &str) -> FormulationRefusal {
    FormulationRefusal::core(
        RefusalCode::MissingAxis,
        format!(
            "{what} is blank or longer than {MAX_TEXT_BYTES} bytes, so the reference names no single grade or datasheet revision"
        ),
        repair,
    )
}
fn bad_text(text: &str) -> bool {
    text.trim().is_empty() || text.len() > MAX_TEXT_BYTES
}

/// §33.2 `LicenseTier`. Owned here until a licence-placement owner below `fchem-formulation` exists; BD-052 computes
/// placement tiers at M0.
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
    ) -> FormulationResult<Self> {
        let revision = revision.into();
        if bad_text(&revision) {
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
    pub fn named(name: impl Into<String>) -> FormulationResult<Self> {
        let name = name.into();
        if bad_text(&name) {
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
    ) -> FormulationResult<Self> {
        let grade = grade.into();
        if bad_text(&grade) {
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

    fn describe(&self) -> String {
        format!(
            "opaque grade {:?} (supplier {}, spec revision {:?}, {})",
            self.grade,
            self.supplier
                .name()
                .map_or_else(|| "not named by its spec".to_owned(), |n| format!("{n:?}")),
            self.spec.revision,
            self.spec.tier,
        )
    }
}

/// Identity kind of an `IngredientRef` record (§30.2 kind `ingredient`).
#[derive(Debug)]
pub enum IngredientKind {}

impl IdKind for IngredientKind {
    const KIND: &'static str = "ingredient";
}
/// `fchem:ingredient:<hex64>`.
pub type IngredientId = Id<IngredientKind>;

/// What an ingredient is, by identity (§31.1; §30.2 `IngredientRef`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum IngredientRef {
    /// A discrete molecule, with its actual stoichiometric species (counterions and hydration explicit).
    Molecule(MoleculeId),
    /// A polymer, by its `PolymerSpecId` (repeat units with typed sites, architecture, MWD with basis, end groups).
    Polymer(PolymerSpecId),
    /// A phase-change capsule: its core and shell ingredients and the core mass fraction of the capsule.
    PcmSubassembly {
        core: Box<IngredientRef>,
        shell: Box<IngredientRef>,
        core_mass_fraction: RationalInterval,
    },
    /// An opaque grade with its supplier and spec revision: its composition is not known.
    OpaqueGrade(OpaqueGrade),
}

impl IngredientRef {
    /// A capsule subassembly. Refuses a core fraction outside [0, 1] (`FCHEM-ID-COMPOSITION-UNCLOSED`) or nesting
    /// deeper than [`MAX_NESTING`].
    pub fn pcm_subassembly(
        core: IngredientRef,
        shell: IngredientRef,
        core_mass_fraction: RationalInterval,
    ) -> FormulationResult<Self> {
        if core_mass_fraction.lo() < Rational::ZERO || core_mass_fraction.hi() > Rational::ONE {
            return Err(FormulationRefusal::core(
                RefusalCode::CompositionUnclosed,
                format!("core mass fraction {core_mass_fraction} lies outside [0, 1]"),
                "State the capsule's core mass fraction as an interval inside [0, 1].",
            ));
        }
        let made = Self::PcmSubassembly {
            core: Box::new(core),
            shell: Box::new(shell),
            core_mass_fraction,
        };
        if made.depth() > MAX_NESTING {
            return Err(FormulationRefusal::core(
                RefusalCode::CompositionUnclosed,
                format!("capsule subassemblies nest deeper than {MAX_NESTING}"),
                "Flatten the subassembly description.",
            ));
        }
        Ok(made)
    }

    fn depth(&self) -> usize {
        match self {
            Self::PcmSubassembly { core, shell, .. } => 1 + core.depth().max(shell.depth()),
            _ => 0,
        }
    }

    /// The ingredient's identity record id, for every case, opaque grades included (§31.1).
    pub fn id(&self) -> IngredientId {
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
            Self::PcmSubassembly { .. } => "pcm-subassembly",
            Self::OpaqueGrade(_) => "opaque-grade",
        }
    }

    const fn tag(&self) -> u8 {
        match self {
            Self::Molecule(_) => 1,
            Self::Polymer(_) => 2,
            Self::PcmSubassembly { .. } => 3,
            Self::OpaqueGrade(_) => 4,
        }
    }

    /// The resolved composition a composition-dependent operation needs, or `FCHEM-ID-UNKNOWN-COMPOSITION` naming
    /// what is missing. Identity, cards and datasheet lookups never call this; an opaque grade keeps all of them.
    pub fn resolved_composition(
        &self,
        purpose: CompositionUse,
    ) -> FormulationResult<ResolvedComposition> {
        match self {
            Self::Molecule(id) => Ok(ResolvedComposition::Molecule(*id)),
            Self::Polymer(id) => Ok(ResolvedComposition::Polymer(*id)),
            Self::PcmSubassembly {
                core,
                shell,
                core_mass_fraction,
            } => Ok(ResolvedComposition::Subassembly {
                core: Box::new(core.resolved_composition(purpose)?),
                shell: Box::new(shell.resolved_composition(purpose)?),
                core_mass_fraction: *core_mass_fraction,
            }),
            Self::OpaqueGrade(grade) => Err(FormulationRefusal::new(
                FormulationCode::UnknownComposition,
                format!(
                    "{} has no stated composition; {} needs one",
                    grade.describe(),
                    purpose.name()
                ),
                "Supply the grade's composition as molecules or a polymer spec, or keep it opaque and use measured \
                 cards only.",
            )
            .needing(vec![
                format!(
                    "the composition of grade {:?} at spec revision {:?}: its molecules (MoleculeId) or its \
                     PolymerSpec, from the datasheet or an analytical record",
                    grade.grade, grade.spec.revision
                ),
                format!(
                    "or a measured card for the property {} would have estimated, keeping the grade opaque",
                    purpose.name()
                ),
            ])),
        }
    }
}

/// A composition-dependent operation: the operations §29.6 lets refuse an unknown composition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CompositionUse {
    ElementBalance,
    GroupContribution,
    CompositionClosure,
}

impl CompositionUse {
    pub const fn name(self) -> &'static str {
        match self {
            Self::ElementBalance => "an element balance",
            Self::GroupContribution => "a group-contribution estimate",
            Self::CompositionClosure => "composition closure",
        }
    }
}

/// A composition known by structure identity.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ResolvedComposition {
    Molecule(MoleculeId),
    Polymer(PolymerSpecId),
    Subassembly {
        core: Box<ResolvedComposition>,
        shell: Box<ResolvedComposition>,
        core_mass_fraction: RationalInterval,
    },
}

/// How a composition reaches a composition-dependent operation: as an ingredient reference, or as one member of an
/// IW-06 grade ensemble (a structure consistent with an opaque grade's datasheet), which is a ledger hypothesis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompositionOffer {
    Ingredient(IngredientRef),
    /// `member` is a structure consistent with `grade`'s datasheet, held as a ledger hypothesis (§31.4). [U] default
    /// (BD-041.03): this is an "unverified composition" in the §29.6 sense.
    EnsembleMember {
        grade: OpaqueGrade,
        member: IngredientRef,
    },
}

/// Require a resolved composition for `purpose`. Both §29.6 arms refuse `FCHEM-ID-UNKNOWN-COMPOSITION`: an opaque grade,
/// and an unverified composition (an ensemble member offered in place of the grade's resolved composition).
pub fn require_resolved(
    offer: &CompositionOffer,
    purpose: CompositionUse,
) -> FormulationResult<ResolvedComposition> {
    match offer {
        CompositionOffer::Ingredient(ingredient) => ingredient.resolved_composition(purpose),
        CompositionOffer::EnsembleMember { grade, member } => Err(FormulationRefusal::new(
            FormulationCode::UnknownComposition,
            format!(
                "a {} member offered for {} is a ledger hypothesis consistent with the datasheet, not a resolved \
                 composition; {} needs a resolved one",
                member.case(),
                grade.describe(),
                purpose.name()
            ),
            "Resolve the grade's composition (datasheet structure or analytical record), or report the verdict over \
             the whole ensemble as robust or as a named load-bearing unknown.",
        )
        .needing(vec![format!(
            "a resolved composition of grade {:?} at spec revision {:?} (datasheet structure or an analytical record \
             selecting this ensemble member)",
            grade.grade, grade.spec.revision
        )])),
    }
}

impl Canonical for IngredientRef {
    type Kind = IngredientKind;
    /// v2: `Polymer` carries a `PolymerSpecId` and `PcmSubassembly` its core, shell and core fraction (§31.1); v1 was
    /// the registry stand-in's layout (polymer by repeat-unit `MoleculeId`, subassembly by formulation id).
    const VERSION: u32 = 2;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.tag());
        match self {
            Self::Molecule(id) => encoder.field(&FullHash(id.content_hash())),
            Self::Polymer(id) => encoder.field(id),
            Self::PcmSubassembly {
                core,
                shell,
                core_mass_fraction,
            } => {
                encoder.canonical(core.as_ref());
                encoder.canonical(shell.as_ref());
                encoder.field(&core_mass_fraction.lo());
                encoder.field(&core_mass_fraction.hi());
            }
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
        let refused = |r: FormulationRefusal| codec::malformed(&r.reason);
        match decoder.field::<u8>()? {
            1 => Ok(Self::Molecule(MoleculeId::from_content_hash(
                decoder.field::<FullHash>()?.0,
            ))),
            2 => Ok(Self::Polymer(decoder.field()?)),
            3 => {
                let core: IngredientRef = decoder.canonical()?;
                let shell: IngredientRef = decoder.canonical()?;
                let lo: Rational = decoder.field()?;
                let hi: Rational = decoder.field()?;
                Self::pcm_subassembly(core, shell, RationalInterval::new(lo, hi)?).map_err(refused)
            }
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

/// A 32-byte hash as a field: exactly 32 payload bytes, so a shorter one refuses on decode (INV-ID-09).
pub(crate) struct FullHash(pub(crate) ContentHash);

impl Field for FullHash {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&self.0.0);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(ContentHash(decoder.raw::<32>()?)))
    }
}

/// A lot: a receipt bound to a physical specimen (§35), never part of a recipe's identity (§31.4). There is no
/// `Canonical` impl and no path from a lot into a `FormulationSpec`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LotReceipt {
    ingredient: IngredientRef,
    lot: String,
    coa: Option<ContentHash>,
}

impl LotReceipt {
    /// Refuses `FCHEM-ID-MISSING-AXIS` for a blank lot label.
    pub fn new(
        ingredient: IngredientRef,
        lot: impl Into<String>,
        coa: Option<ContentHash>,
    ) -> FormulationResult<Self> {
        let lot = lot.into();
        if bad_text(&lot) {
            return Err(missing(
                "the lot label",
                "State the lot number as the container or CoA prints it.",
            ));
        }
        Ok(Self {
            ingredient,
            lot,
            coa,
        })
    }
    pub const fn ingredient(&self) -> &IngredientRef {
        &self.ingredient
    }
    pub fn lot(&self) -> &str {
        &self.lot
    }
    /// The certificate of analysis, by content hash, when one was received.
    pub const fn coa(&self) -> Option<ContentHash> {
        self.coa
    }
}

/// A formulation role (§31.1 `IngredientCard.roles`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    Polyol,
    Isocyanate,
    Extender,
    Crosslinker,
    Catalyst,
    Plasticizer,
    Water,
    Surfactant,
    Solvent,
    PcmCapsule,
    Filler,
    /// The finished host a dispersed phase is loaded into (a PCM composite's foam pad; §38.8 stage 2's matrix card).
    /// Tag 12, appended so every earlier role keeps its tag and every earlier `FormulationId` its bytes (BD-067).
    Matrix,
}

impl Role {
    pub const ALL: [Self; 12] = [
        Self::Polyol,
        Self::Isocyanate,
        Self::Extender,
        Self::Crosslinker,
        Self::Catalyst,
        Self::Plasticizer,
        Self::Water,
        Self::Surfactant,
        Self::Solvent,
        Self::PcmCapsule,
        Self::Filler,
        Self::Matrix,
    ];

    /// The recipe-file spelling.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Polyol => "polyol",
            Self::Isocyanate => "isocyanate",
            Self::Extender => "extender",
            Self::Crosslinker => "crosslinker",
            Self::Catalyst => "catalyst",
            Self::Plasticizer => "plasticizer",
            Self::Water => "water",
            Self::Surfactant => "surfactant",
            Self::Solvent => "solvent",
            Self::PcmCapsule => "pcm_capsule",
            Self::Filler => "filler",
            Self::Matrix => "matrix",
        }
    }

    /// The role for a recipe-file spelling; `None` for anything else.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.name() == name)
    }

    /// The stable encoding byte. Never renumber: it is hashed into every `FormulationId`.
    pub const fn tag(self) -> u8 {
        match self {
            Self::Polyol => 1,
            Self::Isocyanate => 2,
            Self::Extender => 3,
            Self::Crosslinker => 4,
            Self::Catalyst => 5,
            Self::Plasticizer => 6,
            Self::Water => 7,
            Self::Surfactant => 8,
            Self::Solvent => 9,
            Self::PcmCapsule => 10,
            Self::Filler => 11,
            Self::Matrix => 12,
        }
    }

    pub(crate) fn from_tag(tag: u8) -> fchem_elements::Result<Self> {
        Self::ALL
            .into_iter()
            .find(|role| role.tag() == tag)
            .ok_or_else(|| codec::malformed(&format!("role byte {tag} is not a role")))
    }
}

/// A functional group counted on a card, in eq/kg (§31.1 `IngredientCard.groups`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FunctionalGroup {
    Hydroxyl,
    Isocyanate,
    Carboxyl,
    /// Active hydrogen counted through a declared equivalent weight (OH and NH sites the datasheet declares).
    ActiveHydrogen,
}

/// A datasheet value on a card (§31.1 `IngredientCard.kinds`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SemanticValue {
    OhNumber(OhNumber),
    AcidNumber(AcidNumber),
    NcoContent(NcoContent),
    EquivalentWeight(EquivalentWeight),
    Density(Density),
}

/// An ingredient's card: identity, roles, functional groups in eq/kg as intervals, datasheet kinds and licence tier.
/// Every lookup is legal for an opaque grade; none needs its structure (§31.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IngredientCard {
    r#ref: IngredientRef,
    roles: BTreeSet<Role>,
    groups: BTreeMap<FunctionalGroup, RationalInterval>,
    kinds: Vec<SemanticValue>,
    tier: LicenseTier,
}

impl IngredientCard {
    /// Build a card; the functional-group contents (eq/kg) are derived exactly from the kinds under `PU-CONV-1`.
    /// Refuses an empty role set or two values of one kind (`FCHEM-ID-COMPOSITION-UNCLOSED`).
    pub fn new(
        r#ref: IngredientRef,
        roles: BTreeSet<Role>,
        kinds: Vec<SemanticValue>,
        tier: LicenseTier,
    ) -> FormulationResult<Self> {
        if roles.is_empty() {
            return Err(FormulationRefusal::core(
                RefusalCode::CompositionUnclosed,
                "an ingredient card needs at least one role",
                "State the role(s) the ingredient plays.",
            ));
        }
        let constants = crate::equivalents::pu_constants()?;
        let koh_mg = constants.m_koh;
        let nco_eq_per_kg_per_percent = Rational::integer(10).checked_div(constants.m_nco)?;
        let mut groups = BTreeMap::new();
        let mut seen = BTreeSet::new();
        for kind in &kinds {
            let (name, group) = match kind {
                SemanticValue::OhNumber(oh) => (
                    "oh_number",
                    Some((
                        FunctionalGroup::Hydroxyl,
                        oh.input()
                            .bounds()
                            .checked_div(RationalInterval::point(koh_mg))?,
                    )),
                ),
                SemanticValue::AcidNumber(an) => (
                    "acid_number",
                    Some((
                        FunctionalGroup::Carboxyl,
                        an.input()
                            .bounds()
                            .checked_div(RationalInterval::point(koh_mg))?,
                    )),
                ),
                SemanticValue::NcoContent(nco) => (
                    "nco_content",
                    Some((
                        FunctionalGroup::Isocyanate,
                        nco.input()
                            .bounds()
                            .checked_mul(RationalInterval::point(nco_eq_per_kg_per_percent))?,
                    )),
                ),
                SemanticValue::EquivalentWeight(ew) => (
                    "equivalent_weight",
                    Some((
                        FunctionalGroup::ActiveHydrogen,
                        RationalInterval::point(Rational::integer(1000))
                            .checked_div(ew.input().bounds())?,
                    )),
                ),
                SemanticValue::Density(_) => ("density", None),
            };
            if !seen.insert(name) {
                return Err(FormulationRefusal::core(
                    RefusalCode::CompositionUnclosed,
                    format!("the card states {name} twice"),
                    "State each datasheet kind once, as an interval with an optional labelled nominal.",
                ));
            }
            if let Some((group, content)) = group {
                groups.insert(group, content);
            }
        }
        Ok(Self {
            r#ref,
            roles,
            groups,
            kinds,
            tier,
        })
    }

    pub const fn ingredient(&self) -> &IngredientRef {
        &self.r#ref
    }
    pub const fn roles(&self) -> &BTreeSet<Role> {
        &self.roles
    }
    /// Functional-group contents in eq/kg, as intervals.
    pub const fn groups(&self) -> &BTreeMap<FunctionalGroup, RationalInterval> {
        &self.groups
    }
    pub fn kinds(&self) -> &[SemanticValue] {
        &self.kinds
    }
    pub const fn tier(&self) -> LicenseTier {
        self.tier
    }
    pub fn oh_number(&self) -> Option<&OhNumber> {
        self.kinds.iter().find_map(|k| match k {
            SemanticValue::OhNumber(v) => Some(v),
            _ => None,
        })
    }
    pub fn acid_number(&self) -> Option<&AcidNumber> {
        self.kinds.iter().find_map(|k| match k {
            SemanticValue::AcidNumber(v) => Some(v),
            _ => None,
        })
    }
    pub fn nco_content(&self) -> Option<&NcoContent> {
        self.kinds.iter().find_map(|k| match k {
            SemanticValue::NcoContent(v) => Some(v),
            _ => None,
        })
    }
    pub fn equivalent_weight(&self) -> Option<&EquivalentWeight> {
        self.kinds.iter().find_map(|k| match k {
            SemanticValue::EquivalentWeight(v) => Some(v),
            _ => None,
        })
    }
    pub fn density(&self) -> Option<&Density> {
        self.kinds.iter().find_map(|k| match k {
            SemanticValue::Density(v) => Some(v),
            _ => None,
        })
    }
}

/// Parse a SMILES string through `fchem-molgraph` and return its canonical [`MoleculeId`].
///
/// Refuses invalid SMILES syntax or unclosed molecule graphs with `fchem-molgraph`'s canonical §29.6 IO code.
pub fn parse_canonical_molecule_smiles(smiles: &str) -> FormulationResult<MoleculeId> {
    let molecule = fchem_molgraph::read_smiles(smiles)?;
    Ok(molecule.id()?)
}

/// Parse a linear Flory–Schulz polymer specification (BigSMILES + exact `Mn`, `Mw` moments) through `fchem-polymer`
/// and return its canonical [`PolymerSpecId`].
///
/// Refuses invalid BigSMILES syntax or invalid MWD constraints (`Mw < Mn`, non-positive moments) with `fchem-polymer`'s
/// canonical §29.6 IO code.
pub fn parse_linear_flory_schulz_polymer(
    bigsmiles: &str,
    mn: Rational,
    mw: Rational,
) -> FormulationResult<PolymerSpecId> {
    let mwd = Mwd::new(
        MwdBasis::Number,
        MwdForm::Parametric {
            family: ParametricFamily::FlorySchulz,
            moments: Moments::MnMw {
                mn: MolarMass::exact(mn),
                mw: MolarMass::exact(mw),
            },
        },
    )
    .map_err(|r| {
        FormulationRefusal::new(
            FormulationCode::Io(r.code.as_str()),
            r.to_string(),
            "Provide valid positive Mn and Mw moments with Mw >= Mn.",
        )
    })?;
    let spec = parse_bigsmiles(bigsmiles)
        .map_err(|r| {
            FormulationRefusal::new(
                FormulationCode::Io(r.code.as_str()),
                r.to_string(),
                "Provide a valid M0-subset BigSMILES string.",
            )
        })?
        .into_spec(Architecture::Linear, mwd)
        .map_err(|r| {
            FormulationRefusal::new(
                FormulationCode::Io(r.code().unwrap_or(FCHEM_IO_BIGSMILES_DESC)),
                r.to_string(),
                "Ensure the BigSMILES repeat units and architecture are consistent.",
            )
        })?;
    Ok(spec.id())
}

#[cfg(test)]
mod polymer_tests {
    use super::*;

    #[test]
    fn parse_linear_flory_schulz_polymer_accepts_valid_and_refuses_invalid_with_canonical_codes() {
        let mn = Rational::integer(2000);
        let mw = Rational::integer(3900);
        let id = parse_linear_flory_schulz_polymer(
            "{[][<]OCCCCO[<],[>]C(=O)CCCCC(=O)[>];[>][H][]}",
            mn,
            mw,
        )
        .expect("valid poly(butylene adipate) BigSMILES + Flory-Schulz MWD");
        assert!(id.display().starts_with("fchem:polymer:"));

        // Mw < Mn must refuse with canonical FCHEM-IO-MWD-INVALID.
        let mwd_err = parse_linear_flory_schulz_polymer(
            "{[][<]OCCCCO[<],[>]C(=O)CCCCC(=O)[>];[>][H][]}",
            Rational::integer(4000),
            Rational::integer(2000),
        )
        .expect_err("Mw < Mn must refuse");
        assert_eq!(mwd_err.code.as_str(), "FCHEM-IO-MWD-INVALID");

        // Malformed BigSMILES must refuse with canonical FCHEM-IO-BIGSMILES-DESC.
        let bs_err = parse_linear_flory_schulz_polymer("not-bigsmiles", mn, mw)
            .expect_err("invalid BigSMILES must refuse");
        assert_eq!(bs_err.code.as_str(), FCHEM_IO_BIGSMILES_DESC);
    }

    #[test]
    fn parse_canonical_molecule_smiles_accepts_valid_and_refuses_malformed() {
        let id = parse_canonical_molecule_smiles("CCC(CO)(CO)CO")
            .expect("valid TMP triol SMILES parses");
        assert!(id.display().starts_with("fchem:molecule:"));

        let err = parse_canonical_molecule_smiles("NOT-A-VALID-SMILES@@@")
            .expect_err("malformed SMILES must refuse");
        assert!(
            err.code.as_str().starts_with("FCHEM-"),
            "expected canonical refusal code, got {}",
            err.code.as_str()
        );
    }
}
