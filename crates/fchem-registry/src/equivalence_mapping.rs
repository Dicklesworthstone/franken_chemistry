//! Immutable, attributed normalizer migrations (§30.8; BD-552.02).
//!
//! A migration relates versioned class preimages. It carries no claim, observation, evidence, or authority handle.
//! Even a one-to-one mapping supplies no scientific transfer rule. Author/reviewer fields are recorded attribution,
//! not authenticated signatures; the registry holds no signing keys.

use crate::equivalence::{
    EquivalenceClass, EquivalenceClassId, EquivalencePurpose, MAX_NORMALIZATION_BYTES,
    Normalization, required_text,
};
use crate::refusal::{Error, Result};
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Field, Id, IdKind};

/// Operational bounds on a retained migration record, not chemical or normalizer limits.
pub const MAX_MAPPING_CLASSES_PER_SIDE: usize = 1024;
pub const MAX_MAPPING_NORMALIZED_BYTES: usize = 16 * MAX_NORMALIZATION_BYTES;

/// Shape of a declared migration. An unresolved relation does not select any successor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MappingVariant {
    OneToOne,
    Split,
    Merge,
    Unresolved,
}

impl MappingVariant {
    fn tag(self) -> u8 {
        match self {
            Self::OneToOne => 1,
            Self::Split => 2,
            Self::Merge => 3,
            Self::Unresolved => 4,
        }
    }

    fn from_tag(tag: u8) -> fchem_elements::Result<Self> {
        match tag {
            1 => Ok(Self::OneToOne),
            2 => Ok(Self::Split),
            3 => Ok(Self::Merge),
            4 => Ok(Self::Unresolved),
            _ => Err(codec::malformed("unknown equivalence mapping variant")),
        }
    }

    fn accepts(self, old: usize, new: usize) -> bool {
        match self {
            Self::OneToOne => old == 1 && new == 1,
            Self::Split => old == 1 && new >= 2,
            Self::Merge => old >= 2 && new == 1,
            Self::Unresolved => old >= 1 && new >= 1,
        }
    }
}

#[derive(Debug)]
pub enum EquivalenceMappingKind {}
impl IdKind for EquivalenceMappingKind {
    const KIND: &'static str = "equivmap";
}
pub type EquivalenceMappingId = Id<EquivalenceMappingKind>;

/// Full class preimages bind both normalization identities/versions and the preserved purpose.
/// The ordered sets are canonical by full class ID, independently of caller insertion order.
///
/// No authority-bearing argument or result exists. In particular, split successors cannot receive an old claim
/// through this record; new claims require their own derivation in the claim/admission layer.
///
/// ```compile_fail
/// use fchem_registry::equivalence_mapping::EquivalenceMapping;
/// fn inherited_claims(mapping: &EquivalenceMapping) {
///     mapping.transfer_authority("old-class-authority");
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EquivalenceMapping {
    variant: MappingVariant,
    old_classes: Vec<EquivalenceClass>,
    new_classes: Vec<EquivalenceClass>,
    author: String,
    reviewer: String,
    rationale: String,
}

impl EquivalenceMapping {
    /// Record a normalizer upgrade. Every side must be nonempty, use one normalizer/version and one purpose;
    /// the purpose must agree across the relation and the normalizer/version must change.
    ///
    /// OneToOne is 1→1, Split is 1→many, Merge is many→1. Unresolved retains nonempty candidate sets on both
    /// sides without asserting which pair resolves. Duplicate and overlapping class identities refuse.
    pub fn new(
        variant: MappingVariant,
        mut old_classes: Vec<EquivalenceClass>,
        mut new_classes: Vec<EquivalenceClass>,
        author: impl Into<String>,
        reviewer: impl Into<String>,
        rationale: impl Into<String>,
    ) -> Result<Self> {
        check_sizes(variant, &old_classes, &new_classes)?;
        old_classes.sort_by_key(EquivalenceClass::id);
        new_classes.sort_by_key(EquivalenceClass::id);
        let value = Self {
            variant,
            old_classes,
            new_classes,
            author: author.into(),
            reviewer: reviewer.into(),
            rationale: rationale.into(),
        };
        value.validate()?;
        Ok(value)
    }

    fn validate(&self) -> Result<()> {
        required_text(&self.author, "mapping author", 512)?;
        required_text(&self.reviewer, "mapping reviewer", 512)?;
        required_text(&self.rationale, "mapping rationale", 16_384)?;
        check_sizes(self.variant, &self.old_classes, &self.new_classes)?;
        for classes in [&self.old_classes, &self.new_classes] {
            if classes.windows(2).any(|pair| pair[0].id() >= pair[1].id()) {
                return Err(Error::rejected(
                    "mapping classes must be distinct and strictly ordered by full ID",
                ));
            }
            let first = &classes[0];
            if classes.iter().any(|class| {
                class.normalization() != first.normalization() || class.purpose() != first.purpose()
            }) {
                return Err(Error::rejected(
                    "one mapping side mixes normalizations, versions, or purposes",
                ));
            }
        }
        if self.old_classes.iter().any(|old| {
            self.new_classes
                .binary_search_by_key(&old.id(), EquivalenceClass::id)
                .is_ok()
        }) {
            return Err(Error::rejected(
                "old and new mapping classes must be disjoint",
            ));
        }
        if self.old_normalization() == self.new_normalization() {
            return Err(Error::rejected(
                "a migration must change the normalization identity or version",
            ));
        }
        if self.old_classes[0].purpose() != self.new_classes[0].purpose() {
            return Err(Error::rejected(
                "a migration cannot change an equivalence relation's purpose",
            ));
        }
        Ok(())
    }

    pub fn id(&self) -> EquivalenceMappingId {
        Id::of(self)
    }
    pub fn variant(&self) -> MappingVariant {
        self.variant
    }
    pub fn old_classes(&self) -> &[EquivalenceClass] {
        &self.old_classes
    }
    pub fn new_classes(&self) -> &[EquivalenceClass] {
        &self.new_classes
    }
    pub fn old_normalization(&self) -> &Normalization {
        self.old_classes[0].normalization()
    }
    pub fn new_normalization(&self) -> &Normalization {
        self.new_classes[0].normalization()
    }
    pub fn purpose(&self) -> &EquivalencePurpose {
        self.old_classes[0].purpose()
    }
    pub fn author(&self) -> &str {
        &self.author
    }
    pub fn reviewer(&self) -> &str {
        &self.reviewer
    }
    pub fn rationale(&self) -> &str {
        &self.rationale
    }

    /// Full immutable class IDs, including every unresolved candidate; this does not choose a destination.
    pub fn old_ids(&self) -> impl Iterator<Item = EquivalenceClassId> + '_ {
        self.old_classes.iter().map(EquivalenceClass::id)
    }
    pub fn new_ids(&self) -> impl Iterator<Item = EquivalenceClassId> + '_ {
        self.new_classes.iter().map(EquivalenceClass::id)
    }
}

impl Canonical for EquivalenceMapping {
    type Kind = EquivalenceMappingKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.variant.tag());
        encoder.canonical_seq(&self.old_classes);
        encoder.canonical_seq(&self.new_classes);
        encoder.str_field(&self.author);
        encoder.str_field(&self.reviewer);
        encoder.str_field(&self.rationale);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let value = Self {
            variant: MappingVariant::from_tag(decoder.field()?)?,
            old_classes: decoder.field::<ClassSequence>()?.0,
            new_classes: decoder.field::<ClassSequence>()?.0,
            author: decoder.field()?,
            reviewer: decoder.field()?,
            rationale: decoder.field()?,
        };
        // Do not sort imported bytes: an alternate ordering is not a second encoding of one identity.
        value
            .validate()
            .map_err(|error| codec::malformed(&error.to_string()))?;
        Ok(value)
    }
}

fn check_sizes(
    variant: MappingVariant,
    old: &[EquivalenceClass],
    new: &[EquivalenceClass],
) -> Result<()> {
    if !variant.accepts(old.len(), new.len()) {
        return Err(Error::rejected(
            "class counts do not match the equivalence mapping variant",
        ));
    }
    if old.len() > MAX_MAPPING_CLASSES_PER_SIDE || new.len() > MAX_MAPPING_CLASSES_PER_SIDE {
        return Err(Error::rejected(
            "mapping class count exceeds the retained-record limit",
        ));
    }
    let total = old.iter().chain(new).try_fold(0_usize, |sum, class| {
        sum.checked_add(class.normalized_form().len())
    });
    if total.is_none_or(|size| size > MAX_MAPPING_NORMALIZED_BYTES) {
        return Err(Error::rejected(
            "mapping normalized payload exceeds the retained-record limit",
        ));
    }
    Ok(())
}

/// The same wire format as canonical_seq, with resource limits before allocating from an untrusted count.
struct ClassSequence(Vec<EquivalenceClass>);
impl Field for ClassSequence {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&(self.0.len() as u64).to_le_bytes());
        for class in &self.0 {
            encoder.canonical(class);
        }
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let count = decoder.count(8)?;
        if count == 0 || count > MAX_MAPPING_CLASSES_PER_SIDE {
            return Err(codec::malformed(
                "mapping class count is zero or exceeds the retained-record limit",
            ));
        }
        let mut values = Vec::with_capacity(count);
        let mut total = 0_usize;
        for _ in 0..count {
            let class: EquivalenceClass = decoder.canonical()?;
            total = total
                .checked_add(class.normalized_form().len())
                .ok_or_else(|| codec::malformed("mapping payload length overflows"))?;
            if total > MAX_MAPPING_NORMALIZED_BYTES {
                return Err(codec::malformed(
                    "mapping normalized payload exceeds the retained-record limit",
                ));
            }
            values.push(class);
        }
        Ok(Self(values))
    }
}
