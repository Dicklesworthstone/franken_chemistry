//! `NetworkModelId` records (kind `network`; plan §30.2; DR-X1-6; BD-038.04).
//!
//! A [`NetworkModelRecord`] records which network model produced an output: the model, its support (the input
//! identities it was evaluated over), the estimator, and the seed or ensemble receipt. It is an output, never an
//! action: no design input in this crate (spec, architecture, MWD) accepts a network record or id, and achieved
//! network state is never editable through it (INV-DATA-14). There are no network maths here (gel point, w_sol, ν_e,
//! G = νRT are `fchem-rung-network`'s, M1, ADR-016.3).
//!
//! A network id cannot stand in for an architecture's functionality distribution:
//!
//! ```compile_fail,E0308
//! use fchem_polymer::{Architecture, NetworkModelId};
//! let id = NetworkModelId::from_full_bytes([1; 32]);
//! let _ = Architecture::NetworkPrecursor(id);
//! ```

use crate::polymer::Bytes32;
use crate::refusal::SpecError;
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Id, IdKind, is_valid_kind};

/// Identity kind `network` (§30.2).
#[derive(Debug)]
pub enum NetworkKind {}

impl IdKind for NetworkKind {
    const KIND: &'static str = "network";
}

/// The content identity of a [`NetworkModelRecord`]: all 32 bytes, display `fchem:network:<hex64>`.
pub type NetworkModelId = Id<NetworkKind>;

/// One input identity a network model was evaluated over: its §30.2 kind and all 32 bytes of its id.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SupportRef {
    kind: String,
    bytes: [u8; 32],
}

impl SupportRef {
    /// The support entry for any full-width identity.
    pub fn of<K: IdKind>(id: &Id<K>) -> Self {
        Self {
            kind: K::KIND.to_owned(),
            bytes: *id.as_bytes(),
        }
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn bytes(&self) -> &[u8; 32] {
        &self.bytes
    }
}

/// How the output was drawn: deterministically, from one seed, or as an ensemble with its receipt digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EnsembleReceipt {
    Deterministic,
    Seed(u64),
    Ensemble { members: u64, digest: [u8; 32] },
}

/// The record behind a `NetworkModelId`: model, support, estimator and seed/ensemble receipt (§30.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetworkModelRecord {
    model: String,
    support: Vec<SupportRef>,
    estimator: String,
    receipt: EnsembleReceipt,
}

fn named(what: &str, text: &str) -> Result<(), SpecError> {
    if text.trim().is_empty() || text.len() > 128 || text.chars().any(char::is_control) {
        return Err(SpecError::Field(format!(
            "the network record's {what} {text:?} is blank, over 128 bytes or holds a control character"
        )));
    }
    Ok(())
}

impl NetworkModelRecord {
    /// Refuses a blank model or estimator, an empty support, an ensemble of zero members, and a support kind that
    /// is not a valid identity kind. The support is kept as a sorted set.
    pub fn new(
        model: impl Into<String>,
        support: impl IntoIterator<Item = SupportRef>,
        estimator: impl Into<String>,
        receipt: EnsembleReceipt,
    ) -> Result<Self, SpecError> {
        let (model, estimator) = (model.into(), estimator.into());
        named("model", &model)?;
        named("estimator", &estimator)?;
        let mut support: Vec<SupportRef> = support.into_iter().collect();
        support.sort();
        support.dedup();
        if support.is_empty() {
            return Err(SpecError::Field(
                "a network record names the inputs it was evaluated over; the support is empty"
                    .to_owned(),
            ));
        }
        if let Some(bad) = support.iter().find(|s| !is_valid_kind(&s.kind)) {
            return Err(SpecError::Field(format!(
                "support kind {:?} is not an identity kind",
                bad.kind
            )));
        }
        if matches!(receipt, EnsembleReceipt::Ensemble { members: 0, .. }) {
            return Err(SpecError::Field(
                "an ensemble receipt has zero members".to_owned(),
            ));
        }
        Ok(Self {
            model,
            support,
            estimator,
            receipt,
        })
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    pub fn support(&self) -> &[SupportRef] {
        &self.support
    }

    pub fn estimator(&self) -> &str {
        &self.estimator
    }

    pub fn receipt(&self) -> EnsembleReceipt {
        self.receipt
    }

    pub fn id(&self) -> NetworkModelId {
        Id::of(self)
    }
}

impl Canonical for NetworkModelRecord {
    type Kind = NetworkKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.str_field(&self.model);
        let kinds: Vec<String> = self.support.iter().map(|s| s.kind.clone()).collect();
        let hashes: Vec<Bytes32> = self.support.iter().map(|s| Bytes32(s.bytes)).collect();
        encoder.field(&kinds);
        encoder.field(&hashes);
        encoder.str_field(&self.estimator);
        match self.receipt {
            EnsembleReceipt::Deterministic => encoder.field(&1u8),
            EnsembleReceipt::Seed(seed) => {
                encoder.field(&2u8);
                encoder.field(&seed);
            }
            EnsembleReceipt::Ensemble { members, digest } => {
                encoder.field(&3u8);
                encoder.field(&members);
                encoder.field(&Bytes32(digest));
            }
        }
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let model: String = decoder.field()?;
        let kinds: Vec<String> = decoder.field()?;
        let hashes: Vec<Bytes32> = decoder.field()?;
        if kinds.len() != hashes.len() {
            return Err(codec::malformed(
                "support kinds and hashes differ in length",
            ));
        }
        let support: Vec<SupportRef> = kinds
            .into_iter()
            .zip(hashes)
            .map(|(kind, hash)| SupportRef {
                kind,
                bytes: hash.0,
            })
            .collect();
        if support.windows(2).any(|w| w[0] >= w[1]) {
            return Err(codec::malformed(
                "support entries are not strictly ascending",
            ));
        }
        let estimator: String = decoder.field()?;
        let receipt = match decoder.field::<u8>()? {
            1 => EnsembleReceipt::Deterministic,
            2 => EnsembleReceipt::Seed(decoder.field()?),
            3 => EnsembleReceipt::Ensemble {
                members: decoder.field()?,
                digest: decoder.field::<Bytes32>()?.0,
            },
            tag => return Err(codec::malformed(&format!("receipt tag {tag} is unknown"))),
        };
        Self::new(model, support, estimator, receipt).map_err(|e| codec::malformed(&e.to_string()))
    }
}
