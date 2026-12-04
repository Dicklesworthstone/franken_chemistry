//! Stable formulation concepts and checked, append-only recipe re-encodings (§30.8; BD-552.03).
//!
//! The concept hashes its founding FormulationId alone. Every subsequent link has its own immutable identity;
//! neither the lineage length nor its newest recipe enters the concept hash. A link records a reviewed migration
//! assertion, not a property-preservation proof. It carries no specimen, observation, or claim authority.
//!
//! M0 checks one OneToOne CanonicalGraphIdentity mapping per append. Only changed direct molecule references are
//! supported; nested ingredients, polymer identities and opaque-grade replacements need their own adapters.
//! Unchanged ingredients of those kinds remain legal.

use crate::equivalence::EquivalencePurpose;
use crate::equivalence_mapping::{EquivalenceMapping, EquivalenceMappingId, MappingVariant};
use crate::refusal::{Error, Result};
use crate::{FormulationId, IngredientRef, RecordStore};
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Id, IdKind};
use fchem_formulation::recipe::{FormulationContent, FormulationSpec};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug)]
pub enum FormulationConceptKind {}
impl IdKind for FormulationConceptKind {
    const KIND: &'static str = "formulation-concept";
}
pub type FormulationConceptId = Id<FormulationConceptKind>;

/// A logical lineage identity, distinct from every exact recipe identity.
/// It is never a property/evidence lookup alias, and no claim follows from membership in this lineage.
///
/// ```compile_fail
/// use fchem_registry::FormulationId;
/// use fchem_registry::formulation_concept::FormulationConceptId;
/// let concept = FormulationConceptId::from_full_bytes([1; 32]);
/// let exact_recipe: FormulationId = concept.into();
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulationConcept {
    founder: FormulationId,
}

impl FormulationConcept {
    pub fn new(founder: FormulationId) -> Self {
        Self { founder }
    }
    pub fn founder(&self) -> FormulationId {
        self.founder
    }
    pub fn id(&self) -> FormulationConceptId {
        Id::of(self)
    }
}

impl Canonical for FormulationConcept {
    type Kind = FormulationConceptKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.founder);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self::new(decoder.field()?))
    }
}

#[derive(Debug)]
pub enum FormulationReencodingKind {}
impl IdKind for FormulationReencodingKind {
    const KIND: &'static str = "formulation-reencoding";
}
pub type FormulationReencodingId = Id<FormulationReencodingKind>;

/// A separately addressed historical link. Decoding checks the local record shape; only
/// [FormulationLineage::append] checks its referenced mapping, recipe contents and ancestry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulationReencoding {
    concept: FormulationConceptId,
    prior: FormulationId,
    successor: FormulationId,
    mapping: EquivalenceMappingId,
}

impl FormulationReencoding {
    fn new(
        concept: FormulationConceptId,
        prior: FormulationId,
        successor: FormulationId,
        mapping: EquivalenceMappingId,
    ) -> Result<Self> {
        if prior == successor {
            return Err(Error::rejected(
                "a re-encoding must name a distinct successor recipe",
            ));
        }
        Ok(Self {
            concept,
            prior,
            successor,
            mapping,
        })
    }
    pub fn id(&self) -> FormulationReencodingId {
        Id::of(self)
    }
    pub fn concept(&self) -> FormulationConceptId {
        self.concept
    }
    pub fn prior(&self) -> FormulationId {
        self.prior
    }
    pub fn successor(&self) -> FormulationId {
        self.successor
    }
    pub fn mapping(&self) -> EquivalenceMappingId {
        self.mapping
    }
}

impl Canonical for FormulationReencoding {
    type Kind = FormulationReencodingKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.concept);
        encoder.field(&self.prior);
        encoder.field(&self.successor);
        encoder.field(&self.mapping);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Self::new(
            decoder.field()?,
            decoder.field()?,
            decoder.field()?,
            decoder.field()?,
        )
        .map_err(|error| codec::malformed(&error.to_string()))
    }
}

/// An append-only checked lineage with the original canonical bytes of every recipe and migration record.
/// Branching from a reachable historical recipe is allowed; no successor can reuse a recipe already in the
/// lineage, so duplicate appends, self-links, ancestor cycles and merges into an existing branch refuse.
///
/// The store has no mutation escape hatch. A failed append leaves records, reachable recipes and heads unchanged.
/// Complete submitted specs are also retained privately, because batch amounts, entry basis and conversion receipts
/// do not enter FormulationId. A later caller cannot alter that prior metadata while presenting the same recipe ID.
/// External historical receipts continue to cite the original recipe IDs; no receipt is rehashed or rewritten.
#[derive(Clone, Debug)]
pub struct FormulationLineage {
    concept: FormulationConcept,
    records: RecordStore,
    specifications: BTreeMap<FormulationId, FormulationSpec>,
    recipes: BTreeSet<FormulationId>,
    heads: BTreeSet<FormulationId>,
    reencodings: Vec<FormulationReencoding>,
}

impl FormulationLineage {
    pub fn new(founder: &FormulationSpec) -> Result<Self> {
        let concept = FormulationConcept::new(founder.id());
        let mut records = RecordStore::new();
        records.insert(&concept)?;
        records.insert(founder)?;
        Ok(Self {
            concept,
            records,
            specifications: BTreeMap::from([(founder.id(), founder.clone())]),
            recipes: BTreeSet::from([founder.id()]),
            heads: BTreeSet::from([founder.id()]),
            reencodings: Vec::new(),
        })
    }

    pub fn concept(&self) -> &FormulationConcept {
        &self.concept
    }
    pub fn id(&self) -> FormulationConceptId {
        self.concept.id()
    }
    pub fn records(&self) -> &RecordStore {
        &self.records
    }
    pub fn recipes(&self) -> &BTreeSet<FormulationId> {
        &self.recipes
    }
    /// All current branches, never an arbitrary choice of one "latest" interpretation.
    pub fn heads(&self) -> &BTreeSet<FormulationId> {
        &self.heads
    }
    pub fn reencodings(&self) -> &[FormulationReencoding] {
        &self.reencodings
    }

    /// Retain the complete attributed mapping before a recipe can cite it. Registering a Split, Merge or Unresolved
    /// mapping is legal for historical inspection; none can authorize this M0 re-encoding adapter.
    pub fn register_mapping(
        &mut self,
        mapping: &EquivalenceMapping,
    ) -> Result<EquivalenceMappingId> {
        self.records.insert(mapping)
    }

    /// Link two actual recipes after checking every changed molecule reference against the selected mapping.
    /// Amounts, entry basis, derived bases/steps, conversion receipts and all slot metadata must be unchanged.
    /// This checks the submitted recipe delta against the recorded assertion; it does not prove the normalizer's
    /// scientific correctness or transfer any material claim.
    pub fn append(
        &mut self,
        prior: &FormulationSpec,
        successor: &FormulationSpec,
        mapping: EquivalenceMappingId,
    ) -> Result<FormulationReencodingId> {
        let prior_id = prior.id();
        let successor_id = successor.id();
        if !self.recipes.contains(&prior_id) {
            return Err(Error::rejected(
                "the prior recipe is not reachable from this concept's founder",
            ));
        }
        if self.specifications.get(&prior_id) != Some(prior) {
            return Err(Error::rejected(
                "the supplied prior recipe differs from its retained command metadata",
            ));
        }
        if self.recipes.contains(&successor_id) {
            return Err(Error::rejected(
                "the successor recipe is already in this lineage",
            ));
        }
        if self.records.encoding(&prior_id) != Some(codec::encode(prior).as_slice()) {
            return Err(Error::rejected(
                "the supplied prior recipe does not reproduce its retained bytes",
            ));
        }
        let migration: EquivalenceMapping = self.records.get(&mapping)?.ok_or_else(|| {
            Error::rejected("the referenced equivalence mapping is not registered")
        })?;
        check_delta(prior, successor, &migration)?;
        let link = FormulationReencoding::new(self.id(), prior_id, successor_id, mapping)?;
        // Stage both insertions so a collision can never leave half a re-encoding in the store.
        let mut staged = self.records.clone();
        staged.insert(successor)?;
        let id = staged.insert(&link)?;
        let retained_successor = successor.clone();
        self.records = staged;
        self.specifications.insert(successor_id, retained_successor);
        self.recipes.insert(successor_id);
        self.heads.remove(&prior_id);
        self.heads.insert(successor_id);
        self.reencodings.push(link);
        Ok(id)
    }

    /// The complete retained submission, including batch metadata outside canonical recipe identity.
    /// Clone this immutable value if it will be passed back as the prior of a later mutable append.
    pub fn specification(&self, id: FormulationId) -> Option<&FormulationSpec> {
        self.specifications.get(&id)
    }

    /// Historical recipe content is decoded without reconstructing batch metadata that FormulationId never hashes.
    pub fn recipe(&self, id: FormulationId) -> Result<Option<FormulationContent>> {
        if !self.recipes.contains(&id) {
            return Ok(None);
        }
        self.records.get(&id)
    }
}

fn check_delta(
    prior: &FormulationSpec,
    successor: &FormulationSpec,
    mapping: &EquivalenceMapping,
) -> Result<()> {
    if mapping.variant() != MappingVariant::OneToOne
        || mapping.purpose() != &EquivalencePurpose::CanonicalGraphIdentity
    {
        return Err(Error::rejected(
            "recipe re-encoding requires a OneToOne CanonicalGraphIdentity mapping",
        ));
    }
    if prior.amounts() != successor.amounts()
        || prior.entry_basis() != successor.entry_basis()
        || prior.derived() != successor.derived()
        || prior.steps() != successor.steps()
        || prior.receipts() != successor.receipts()
        || prior.slots().keys().ne(successor.slots().keys())
    {
        return Err(Error::rejected(
            "re-encoding must preserve slot names, amounts, bases, steps and receipts",
        ));
    }
    let old = mapping.old_classes()[0].normalized_form();
    let new = mapping.new_classes()[0].normalized_form();
    let mut changes = 0;
    for (name, before) in prior.slots() {
        let after = &successor.slots()[name];
        if before.role() != after.role()
            || before.package() != after.package()
            || before.stage() != after.stage()
            || before.volatile() != after.volatile()
        {
            return Err(Error::rejected(
                "re-encoding must preserve every slot's role, package, stage and volatility",
            ));
        }
        if before.ingredient() == after.ingredient() {
            continue;
        }
        match (before.ingredient(), after.ingredient()) {
            (IngredientRef::Molecule(a), IngredientRef::Molecule(b))
                if a.as_bytes().as_slice() == old && b.as_bytes().as_slice() == new =>
            {
                changes += 1;
            }
            _ => {
                return Err(Error::rejected(
                    "each changed ingredient must be a direct molecule reference covered by the mapping",
                ));
            }
        }
    }
    if changes == 0 {
        return Err(Error::rejected(
            "a re-encoding must change at least one mapped molecule reference",
        ));
    }
    Ok(())
}
