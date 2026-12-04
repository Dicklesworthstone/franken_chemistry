//! Immutable, purpose-specific equivalence with separately retained normalization receipts (§30.8; BD-552.01).
//! Input spellings never enter class identity. Declared retrieval relations support search, not material claims.

use crate::IngredientRef;
use crate::material::MaterialStateKind;
use crate::refusal::{Error, Refusal, RefusalCode, Result};
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Field, Id, IdKind};
use fchem_molgraph::{Molecule, MoleculeId, read_smiles};

/// A limit on retained record payloads, not a chemistry limit.
pub const MAX_NORMALIZATION_BYTES: usize = 1_048_576;

/// Procedure name, independent of its version.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NormalizationId(String);

impl NormalizationId {
    pub fn new(name: impl Into<String>) -> Result<Self> {
        let name = name.into();
        if name.is_empty()
            || name.len() > 128
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
        {
            return Err(Error::rejected(
                "normalization id must be 1-128 bytes of [A-Za-z0-9._-]",
            ));
        }
        Ok(Self(name))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A versioned declaration; naming a procedure does not attest to its implementation or accuracy.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Normalization {
    id: NormalizationId,
    version: u32,
}

impl Normalization {
    pub fn new(id: NormalizationId, version: u32) -> Result<Self> {
        if version == 0 {
            return Err(Error::rejected("normalization version must be positive"));
        }
        Ok(Self { id, version })
    }
    pub fn id(&self) -> &NormalizationId {
        &self.id
    }
    pub fn version(&self) -> u32 {
        self.version
    }
}

impl Field for Normalization {
    fn encode_payload(&self, e: &mut Encoder) {
        e.str_field(self.id.as_str());
        e.field(&self.version);
    }
    fn decode_payload(d: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let name: String = d.field()?;
        let version = d.field()?;
        NormalizationId::new(name)
            .and_then(|id| Self::new(id, version))
            .map_err(|e| codec::malformed(&e.to_string()))
    }
}

/// Preserved semantics declared by a relation. Retrieval never authorizes property transport (§30.8 ED-14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EquivalencePurpose {
    CanonicalGraphIdentity,
    ParentStructureRetrieval,
    TautomerFamilyRetrieval,
    IngredientSubstitution,
    PropertyTransfer {
        property: String,
        condition: String,
        material_state: Id<MaterialStateKind>,
    },
}

impl EquivalencePurpose {
    pub fn is_retrieval(&self) -> bool {
        matches!(
            self,
            Self::ParentStructureRetrieval | Self::TautomerFamilyRetrieval
        )
    }
    fn validate(&self) -> Result<()> {
        if let Self::PropertyTransfer {
            property,
            condition,
            ..
        } = self
        {
            required_text(property, "property", 128)?;
            required_text(condition, "condition", 4096)?;
        }
        Ok(())
    }
}

impl Field for EquivalencePurpose {
    fn encode_payload(&self, e: &mut Encoder) {
        let tag: u8 = match self {
            Self::CanonicalGraphIdentity => 1,
            Self::ParentStructureRetrieval => 2,
            Self::TautomerFamilyRetrieval => 3,
            Self::IngredientSubstitution => 4,
            Self::PropertyTransfer { .. } => 5,
        };
        e.field(&tag);
        if let Self::PropertyTransfer {
            property,
            condition,
            material_state,
        } = self
        {
            e.str_field(property);
            e.str_field(condition);
            e.field(material_state);
        }
    }
    fn decode_payload(d: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let purpose = match d.field::<u8>()? {
            1 => Self::CanonicalGraphIdentity,
            2 => Self::ParentStructureRetrieval,
            3 => Self::TautomerFamilyRetrieval,
            4 => Self::IngredientSubstitution,
            5 => Self::PropertyTransfer {
                property: d.field()?,
                condition: d.field()?,
                material_state: d.field()?,
            },
            _ => return Err(codec::malformed("unknown equivalence purpose")),
        };
        purpose
            .validate()
            .map_err(|e| codec::malformed(&e.to_string()))?;
        Ok(purpose)
    }
}

#[derive(Debug)]
pub enum EquivalenceKind {}
impl IdKind for EquivalenceKind {
    const KIND: &'static str = "equiv";
}
pub type EquivalenceClassId = Id<EquivalenceKind>;

/// Immutable class preimage. A class is neither a physical object nor an observation.
///
/// ```compile_fail
/// use fchem_registry::{EquivalenceClassId, FormulationId};
/// let class = EquivalenceClassId::from_full_bytes([1; 32]);
/// let recipe: FormulationId = class.into();
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EquivalenceClass {
    normalization: Normalization,
    purpose: EquivalencePurpose,
    normalized_form: Vec<u8>,
}

impl EquivalenceClass {
    /// Declare an external relation. No algorithm or property model is inferred from these bytes.
    pub fn declared(
        normalization: Normalization,
        purpose: EquivalencePurpose,
        normalized_form: Vec<u8>,
    ) -> Result<Self> {
        if purpose == EquivalencePurpose::CanonicalGraphIdentity {
            return Err(Error::rejected(
                "canonical graph equivalence requires the graph adapter",
            ));
        }
        Self::checked(normalization, purpose, normalized_form)
    }
    /// Recompute the full versioned MoleculeId; input SMILES spellings do not enter the class.
    pub fn canonical_graph(normalization: Normalization, molecule: &Molecule) -> Result<Self> {
        let id = MoleculeId::of(molecule).map_err(graph_error)?;
        Self::checked(
            normalization,
            EquivalencePurpose::CanonicalGraphIdentity,
            id.as_bytes().to_vec(),
        )
    }
    fn checked(
        normalization: Normalization,
        purpose: EquivalencePurpose,
        normalized_form: Vec<u8>,
    ) -> Result<Self> {
        purpose.validate()?;
        if normalized_form.is_empty() || normalized_form.len() > MAX_NORMALIZATION_BYTES {
            return Err(Error::rejected(
                "normalized form must contain 1..=1048576 bytes",
            ));
        }
        if purpose == EquivalencePurpose::CanonicalGraphIdentity && normalized_form.len() != 32 {
            return Err(Error::rejected(
                "canonical graph normalized form must contain a full MoleculeId",
            ));
        }
        Ok(Self {
            normalization,
            purpose,
            normalized_form,
        })
    }
    pub fn id(&self) -> EquivalenceClassId {
        Id::of(self)
    }
    pub fn normalization(&self) -> &Normalization {
        &self.normalization
    }
    pub fn purpose(&self) -> &EquivalencePurpose {
        &self.purpose
    }
    pub fn normalized_form(&self) -> &[u8] {
        &self.normalized_form
    }
}

impl Canonical for EquivalenceClass {
    type Kind = EquivalenceKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, e: &mut Encoder) {
        e.field(&self.normalization);
        e.field(&self.purpose);
        bytes_field(e, &self.normalized_form);
    }
    fn decode_fields(d: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let normalization = d.field()?;
        let purpose = d.field()?;
        let Bytes(form) = d.field()?;
        Self::checked(normalization, purpose, form).map_err(|e| codec::malformed(&e.to_string()))
    }
}

#[derive(Debug)]
pub enum NormalizationReceiptKind {}
impl IdKind for NormalizationReceiptKind {
    const KIND: &'static str = "normalization-receipt";
}
pub type NormalizationReceiptId = Id<NormalizationReceiptKind>;

/// Retained preimage and normalization record. Multiple receipts may cite the same class.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalizationReceipt {
    class: EquivalenceClass,
    source: IngredientRef,
    preimage: Vec<u8>,
    procedure: String,
}

impl NormalizationReceipt {
    /// Use the existing SMILES/perception/identity implementation, retaining the exact input spelling.
    pub fn from_smiles(normalization: Normalization, smiles: &str) -> Result<Self> {
        if smiles.is_empty() || smiles.len() > MAX_NORMALIZATION_BYTES {
            return Err(Error::rejected(
                "SMILES normalization input is empty or exceeds the record limit",
            ));
        }
        let molecule = read_smiles(smiles).map_err(graph_error)?;
        let class = EquivalenceClass::canonical_graph(normalization, &molecule)?;
        let mut digest = [0; 32];
        digest.copy_from_slice(class.normalized_form());
        Ok(Self {
            class,
            source: IngredientRef::Molecule(MoleculeId::from_full_bytes(digest)),
            preimage: smiles.as_bytes().to_vec(),
            procedure: "fchem-molgraph.read_smiles+MoleculeId.v1".to_owned(),
        })
    }
    /// Record an external assertion for a non-graph relation. The actual ingredient identity is retained, including
    /// counterions, hydration and grade information. This declaration is not a scientific transfer rule.
    pub fn declared(
        class: EquivalenceClass,
        source: IngredientRef,
        preimage: Vec<u8>,
        procedure: String,
    ) -> Result<Self> {
        if class.purpose() == &EquivalencePurpose::CanonicalGraphIdentity {
            return Err(Error::rejected(
                "canonical graph receipts require from_smiles",
            ));
        }
        let value = Self {
            class,
            source,
            preimage,
            procedure,
        };
        value.validate()?;
        Ok(value)
    }
    fn validate(&self) -> Result<()> {
        required_text(&self.procedure, "normalization procedure", 4096)?;
        if self.preimage.is_empty() || self.preimage.len() > MAX_NORMALIZATION_BYTES {
            return Err(Error::rejected(
                "normalization preimage must contain 1..=1048576 bytes",
            ));
        }
        if self.class.purpose() == &EquivalencePurpose::CanonicalGraphIdentity {
            let input = std::str::from_utf8(&self.preimage)
                .map_err(|_| Error::rejected("SMILES preimage is not UTF-8"))?;
            let checked = Self::from_smiles(self.class.normalization().clone(), input)?;
            if self != &checked {
                return Err(Error::rejected(
                    "canonical normalization receipt does not reproduce its class and source",
                ));
            }
        }
        Ok(())
    }
    pub fn id(&self) -> NormalizationReceiptId {
        Id::of(self)
    }
    pub fn class(&self) -> &EquivalenceClass {
        &self.class
    }
    pub fn source(&self) -> &IngredientRef {
        &self.source
    }
    pub fn preimage(&self) -> &[u8] {
        &self.preimage
    }
    pub fn procedure(&self) -> &str {
        &self.procedure
    }
}

impl Canonical for NormalizationReceipt {
    type Kind = NormalizationReceiptKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, e: &mut Encoder) {
        e.canonical(&self.class);
        e.canonical(&self.source);
        bytes_field(e, &self.preimage);
        e.str_field(&self.procedure);
    }
    fn decode_fields(d: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let value = Self {
            class: d.canonical()?,
            source: d.canonical()?,
            preimage: d.field::<Bytes>()?.0,
            procedure: d.field()?,
        };
        value
            .validate()
            .map_err(|e| codec::malformed(&e.to_string()))?;
        Ok(value)
    }
}

pub(crate) fn required_text(value: &str, field: &str, max: usize) -> Result<()> {
    if value.trim().is_empty() || value.len() > max || value.chars().any(char::is_control) {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            format!(
                "{field} must be nonblank, at most {max} bytes and contain no control characters"
            ),
            format!("Supply an explicit {field}."),
        )
        .into());
    }
    Ok(())
}

fn graph_error(error: fchem_molgraph::Refusal) -> Error {
    Refusal {
        code: RefusalCode::Molecular(error.code),
        reason: error.to_string(),
        next_actions: error.next_actions,
    }
    .into()
}

fn bytes_field(e: &mut Encoder, bytes: &[u8]) {
    e.raw(&(bytes.len() as u64).to_le_bytes());
    e.raw(bytes);
}
struct Bytes(Vec<u8>);
impl Field for Bytes {
    fn encode_payload(&self, e: &mut Encoder) {
        e.raw(&self.0);
    }
    fn decode_payload(d: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let bytes = d.rest();
        if bytes.len() > MAX_NORMALIZATION_BYTES {
            return Err(codec::malformed(
                "normalization payload exceeds its byte cap",
            ));
        }
        Ok(Self(bytes.to_vec()))
    }
}
