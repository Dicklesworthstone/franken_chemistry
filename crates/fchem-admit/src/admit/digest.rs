//! The canonical claim digest an admission binds (§7.3): one BLAKE3 sub-digest per covered field, and the digest of
//! those. It covers subject and state checkpoint, property key and method, origin (the model source and run, so the
//! model version), value, uncertainty, model evidence, provenance, form and quantity kind; it excludes the derived
//! `rung` and the `authority`, `grants` and `dur` fields (absent from `ChemClaim` at M0), so it has no
//! self-reference. Per-field sub-digests let a refusal name the first field that differs.

use fchem_claim::evidence_bridge::ClaimValue;
use fchem_claim::{ChemClaim, claim::QuantityKind};
use fchem_elements::Result as CodecResult;
use fchem_elements::codec::{Canonical, Decoder, Encoder, Id, IdKind};
use fs_evidence::{NumericalKind, StatisticalCertificate};
use std::collections::BTreeMap;
use std::marker::PhantomData;

/// Bytes hashed under version `V` of kind `K`'s domain tag: the shared codec's identity function over an opaque payload.
struct Raw<K, const V: u32>(Vec<u8>, PhantomData<fn() -> K>);

impl<K: IdKind, const V: u32> Canonical for Raw<K, V> {
    type Kind = K;
    const VERSION: u32 = V;
    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.raw(&self.0);
    }
    fn decode_fields(decoder: &mut Decoder<'_>) -> CodecResult<Self> {
        Ok(Self(decoder.rest().to_vec(), PhantomData))
    }
}

/// `Id::of` over `bytes` under `org.franken-chemistry.<K::KIND>.v1`.
pub(crate) fn hash_as<K: IdKind>(bytes: Vec<u8>) -> Id<K> {
    hash_as_version::<K, 1>(bytes)
}

/// `Id::of` over `bytes` under `org.franken-chemistry.<K::KIND>.v<V>`: `V` rises when a kind frames its fields anew.
pub(crate) fn hash_as_version<K: IdKind, const V: u32>(bytes: Vec<u8>) -> Id<K> {
    Id::of(&Raw::<K, V>(bytes, PhantomData))
}

/// A covered field of the claim digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DigestField {
    /// Subject and state checkpoint.
    Subject,
    /// Property key and method (`ClaimKey` is method-keyed, §8).
    Key,
    /// Origin: model source (model version) and run, calibration split, or observation.
    Origin,
    /// The value and the QoI it reports.
    Value,
    /// The numerical certificate, statistical certificate, sensitivities and the declared `Estimated` colour.
    Uncertainty,
    /// Model evidence: cards, assumptions, validity domain, discrepancy and the in-domain flag.
    Model,
    /// The provenance hash and adjoint reference.
    Provenance,
    Form,
    /// Quantity kind (definitional or empirical) and the stated provider maturity.
    Quantity,
}

impl DigestField {
    pub const ALL: [Self; 9] = [
        Self::Subject,
        Self::Key,
        Self::Origin,
        Self::Value,
        Self::Uncertainty,
        Self::Model,
        Self::Provenance,
        Self::Form,
        Self::Quantity,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Subject => "subject",
            Self::Key => "key",
            Self::Origin => "origin",
            Self::Value => "value",
            Self::Uncertainty => "uncertainty",
            Self::Model => "model",
            Self::Provenance => "provenance",
            Self::Form => "form",
            Self::Quantity => "quantity",
        }
    }
}

#[doc(hidden)]
#[derive(Debug)]
pub enum ClaimDigestKind {}

impl IdKind for ClaimDigestKind {
    const KIND: &'static str = "admission-claim-digest";
}

/// The canonical claim digest: the whole digest and the nine field sub-digests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ClaimDigest {
    whole: [u8; 32],
    fields: [[u8; 32]; 9],
}

const fn kind_tag(kind: NumericalKind) -> u8 {
    match kind {
        NumericalKind::Exact => 0,
        NumericalKind::Enclosure => 1,
        NumericalKind::Estimate => 2,
        NumericalKind::NoClaim => 3,
    }
}

impl ClaimDigest {
    /// The digest of `claim`, recomputed from its fields every time.
    pub fn of<T: ClaimValue>(claim: &ChemClaim<T>) -> Self {
        let evidence = claim.evidence();
        let mut fields = [[0u8; 32]; 9];
        for (slot, field) in fields.iter_mut().zip(DigestField::ALL) {
            let mut e = Encoder::new();
            e.field(&(field as u8));
            match field {
                DigestField::Subject => e.field(claim.subject()),
                DigestField::Key => e.str_field(claim.key().as_str()),
                DigestField::Origin => e.raw(&claim.origin().encode()),
                DigestField::Value => {
                    evidence.value.encode_value(&mut e);
                    e.field(&evidence.qoi.to_bits());
                }
                DigestField::Uncertainty => {
                    let n = &evidence.numerical;
                    e.field(&kind_tag(n.kind));
                    e.field(&n.lo.to_bits());
                    e.field(&n.hi.to_bits());
                    let statistical: Vec<u64> = match evidence.statistical {
                        StatisticalCertificate::None => vec![0],
                        StatisticalCertificate::EValue { e, alpha } => {
                            vec![1, e.to_bits(), alpha.to_bits()]
                        }
                        StatisticalCertificate::HalfWidth {
                            half_width,
                            confidence,
                        } => vec![2, half_width.to_bits(), confidence.to_bits()],
                    };
                    e.field(&statistical);
                    let sensitivity: BTreeMap<String, u64> = evidence
                        .sensitivity
                        .d_qoi
                        .iter()
                        .map(|(k, v)| (k.clone(), v.to_bits()))
                        .collect();
                    e.field(&sensitivity);
                    e.field(&claim.declared().map(|d| d.encode()));
                }
                DigestField::Model => {
                    let m = &evidence.model;
                    e.field(&m.cards);
                    e.field(&m.assumptions);
                    let bounds: BTreeMap<String, Vec<u64>> = m
                        .validity
                        .bounds()
                        .iter()
                        .map(|(axis, (lo, hi))| (axis.clone(), vec![lo.to_bits(), hi.to_bits()]))
                        .collect();
                    e.field(&bounds);
                    let typed: BTreeMap<String, Vec<u8>> = m
                        .validity
                        .axis_quantities()
                        .iter()
                        .map(|(axis, q)| (axis.clone(), q.canonical_bytes().to_vec()))
                        .collect();
                    e.field(&typed);
                    e.field(&m.discrepancy_rel.to_bits());
                    e.field(&m.in_domain);
                }
                DigestField::Provenance => {
                    e.field(&evidence.provenance.0);
                    e.field(&evidence.adjoint_ref.map(|p| p.0));
                }
                DigestField::Form => e.raw(&claim.form().encode()),
                DigestField::Quantity => {
                    e.field(&u8::from(claim.quantity() == QuantityKind::Empirical));
                    e.field(&(claim.provider_level() as u8));
                }
            }
            *slot = *hash_as::<ClaimDigestKind>(e.finish()).as_bytes();
        }
        let mut whole = Encoder::new();
        for field in &fields {
            whole.raw(field);
        }
        Self {
            whole: *hash_as::<ClaimDigestKind>(whole.finish()).as_bytes(),
            fields,
        }
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.whole
    }

    /// Lowercase hex of the whole digest.
    pub fn hex(&self) -> String {
        hex(&self.whole)
    }

    /// The sub-digest of one covered field.
    pub fn field(&self, field: DigestField) -> [u8; 32] {
        self.fields[field as usize]
    }

    /// The first covered field whose sub-digest differs, if any.
    pub fn first_difference(&self, other: &Self) -> Option<DigestField> {
        DigestField::ALL
            .into_iter()
            .find(|f| self.field(*f) != other.field(*f))
    }
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
