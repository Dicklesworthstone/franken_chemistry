//! `ExposureHistoryId = Id<exposure>` over an ordered sequence of segments (§8.6, §30.2; G-ID-01; A-4; BD-045.02).
//!
//! The id hashes the segments in order. There is no dose, sum or sorted form anywhere in this API, so wet→hot and
//! hot→wet, which have one wet and one hot interval each and so the same additive dose, get different ids (§24.2 FACT;
//! B4 §2). A consumer's cache key is the full 32-byte id and never pools across histories.

use crate::exposure::ExposureSegment;
use fchem_elements::Rational;
use fchem_elements::codec::{Canonical, Decoder, Encoder, Id, IdKind};

/// Depth-2 truncated Chen-Lyons rough-path signature & antisymmetric Levy area diagnostic (`FW-72.07`).
pub mod signature;

/// Identity kind of an exposure history (§30.2 kind `exposure`).
#[derive(Debug)]
pub enum ExposureKind {}

impl IdKind for ExposureKind {
    const KIND: &'static str = "exposure";
}

/// The 32-byte id of an ordered exposure history.
pub type ExposureHistoryId = Id<ExposureKind>;

/// An ordered exposure history. The empty history is the specimen as made, before any exposure.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ExposureHistory {
    segments: Vec<ExposureSegment>,
}

impl ExposureHistory {
    pub fn new(segments: Vec<ExposureSegment>) -> Self {
        Self { segments }
    }

    /// This history followed by `segment`.
    #[must_use]
    pub fn then(mut self, segment: ExposureSegment) -> Self {
        self.segments.push(segment);
        self
    }

    pub fn segments(&self) -> &[ExposureSegment] {
        &self.segments
    }

    pub fn len(&self) -> usize {
        self.segments.len()
    }

    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    /// The first `n` segments, or `None` when the history is shorter.
    pub fn prefix(&self, n: usize) -> Option<Self> {
        self.segments.get(..n).map(|s| Self::new(s.to_vec()))
    }

    /// The exact total commanded duration in seconds; `None` on `i128` overflow.
    pub fn total_duration_s(&self) -> Option<Rational> {
        self.segments
            .iter()
            .try_fold(Rational::integer(0), |sum, s| {
                sum.checked_add(s.duration_s()).ok()
            })
    }

    /// The history's id: BLAKE3 over the ordered segments under `org.franken-chemistry.exposure.v1`.
    pub fn id(&self) -> ExposureHistoryId {
        Id::of(self)
    }

    /// `fchem:exposure:<hex64>`.
    pub fn display(&self) -> String {
        self.id().display()
    }

    /// `fchem.exposure.<hex64>`.
    pub fn pack_safe(&self) -> String {
        self.id().pack_safe()
    }
}

impl Canonical for ExposureHistory {
    type Kind = ExposureKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.segments);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self {
            segments: decoder.field()?,
        })
    }
}
