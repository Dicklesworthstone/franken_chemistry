//! `StateCheckpointRef` (kind `checkpoint`): a realized state of one specimen after a prefix of its ordered exposure
//! history, bound to its parent (§8.6, §24, §30.2; BD-045.03), and the readout binding a cache keys on (G-ID-01).
//!
//! Hashed content: the parent hash (the specimen as made for the chain's root, else the previous checkpoint), the
//! specimen, the history prefix applied so far, its length, the time since the age reference, the age reference, the
//! reservoirs and fields, and their schema. §30.2 lists time, age reference, parent hash, reservoirs/fields and schema;
//! the specimen and the history prefix are bound as well, so two chains split at their first divergent segment even
//! when no reservoir value is known (BD-045.03 step 2).
//!
//! Every readout binds to a realized checkpoint, never to a protocol hash alone (§24): [`ReadoutBinding`] is
//! `(protocol hash, checkpoint id)` and its cache key is the full 32-byte hash of both. A readout is never pooled across
//! checkpoints (INV-GYM-13): the key has no field that two checkpoints share.

use crate::history::{ExposureHistory, ExposureHistoryId};
use crate::refusal::{Refusal, RefusalCode, Result};
use crate::specimen::{SpecimenId, SpecimenRef};
use crate::{Hash32, blank, undecodable};
use fchem_elements::Rational;
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Field, Id, IdKind};
use fs_blake3::ContentHash;
use std::collections::BTreeMap;

/// Identity kind of a state checkpoint (§30.2 kind `checkpoint`; its pack-safe form, 81 bytes, is the longest, §30.1).
#[derive(Debug)]
pub enum CheckpointKind {}

impl IdKind for CheckpointKind {
    const KIND: &'static str = "checkpoint";
}

/// The 32-byte id of a state checkpoint.
pub type CheckpointId = Id<CheckpointKind>;

/// Named state reservoirs and fields (water uptake, migrant inventory, latent fraction recharged, specimen moisture,
/// ...) as exact values, under the checkpoint's schema. Empty when no state variable is tracked.
pub type Reservoirs = BTreeMap<String, Rational>;

/// What a checkpoint's parent hash names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CheckpointParent {
    /// The specimen as made: the chain's root.
    Specimen(SpecimenId),
    /// The previous checkpoint.
    Checkpoint(CheckpointId),
}

/// A realized state checkpoint. Built only by [`StateCheckpointRef::root`] and [`StateCheckpointRef::advance`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StateCheckpointRef {
    parent: CheckpointParent,
    specimen: SpecimenId,
    exposure: ExposureHistoryId,
    depth: u64,
    time_s: Rational,
    age_reference: String,
    reservoirs: Reservoirs,
    schema: String,
}

fn mismatch(reason: String) -> Refusal {
    Refusal::new(
        RefusalCode::HistoryMismatch,
        reason,
        "Bind the readout to the checkpoint chain of this specimen under this ordered history; rebuild the chain \
         from its root instead of reusing a checkpoint from another history.",
    )
}

fn check_reservoirs(reservoirs: &Reservoirs) -> std::result::Result<(), Refusal> {
    if reservoirs.keys().any(|k| blank(k)) {
        return Err(Refusal::missing(
            "a reservoir name",
            "Name every reservoir or field.",
        ));
    }
    Ok(())
}

impl StateCheckpointRef {
    /// The chain's root: `specimen` as made, at time 0 from `age_reference`, before any segment. Refuses
    /// `FCHEM-ID-MISSING-AXIS` for a blank age reference, schema or reservoir name.
    pub fn root(
        specimen: &SpecimenRef,
        age_reference: &str,
        schema: &str,
        reservoirs: Reservoirs,
    ) -> Result<Self> {
        if blank(age_reference) {
            return Err(Refusal::missing(
                "the age reference",
                "State what time 0 is (end of cure, as received, ...).",
            )
            .into());
        }
        if blank(schema) {
            return Err(Refusal::missing(
                "the reservoir schema",
                "Name the schema of the checkpoint's reservoirs and fields.",
            )
            .into());
        }
        check_reservoirs(&reservoirs)?;
        Ok(Self {
            parent: CheckpointParent::Specimen(specimen.id()),
            specimen: specimen.id(),
            exposure: ExposureHistory::default().id(),
            depth: 0,
            time_s: Rational::integer(0),
            age_reference: age_reference.to_owned(),
            reservoirs,
            schema: schema.to_owned(),
        })
    }

    /// The checkpoint after the next segment of `history`, with this checkpoint as its parent. Refuses
    /// `FCHEM-ID-HISTORY-MISMATCH` when this checkpoint is not at a prefix of `history` or `history` has no next
    /// segment.
    pub fn advance(&self, history: &ExposureHistory, reservoirs: Reservoirs) -> Result<Self> {
        let depth = usize::try_from(self.depth).unwrap_or(usize::MAX);
        let at = history.prefix(depth).ok_or_else(|| {
            mismatch(format!(
                "the checkpoint is {depth} segments in, but the history has {}",
                history.len()
            ))
        })?;
        if at.id() != self.exposure {
            return Err(mismatch(format!(
                "the checkpoint's applied history {} is not the first {depth} segments of {}",
                self.exposure.display(),
                history.display()
            ))
            .into());
        }
        let Some(segment) = history.segments().get(depth) else {
            return Err(mismatch(format!(
                "the history has no segment after the checkpoint's {depth}"
            ))
            .into());
        };
        check_reservoirs(&reservoirs)?;
        let time_s = self
            .time_s
            .checked_add(segment.duration_s())
            .map_err(Refusal::from)?;
        let next = history.prefix(depth + 1).expect("segment depth exists");
        Ok(Self {
            parent: CheckpointParent::Checkpoint(self.id()),
            specimen: self.specimen,
            exposure: next.id(),
            depth: self.depth + 1,
            time_s,
            age_reference: self.age_reference.clone(),
            reservoirs,
            schema: self.schema.clone(),
        })
    }

    /// The whole chain of `specimen` under `history` with no reservoir values: the root and one checkpoint per
    /// segment.
    pub fn chain(
        specimen: &SpecimenRef,
        history: &ExposureHistory,
        age_reference: &str,
        schema: &str,
    ) -> Result<Vec<Self>> {
        let mut chain = vec![Self::root(
            specimen,
            age_reference,
            schema,
            Reservoirs::new(),
        )?];
        for _ in history.segments() {
            let next = chain
                .last()
                .expect("root")
                .advance(history, Reservoirs::new())?;
            chain.push(next);
        }
        Ok(chain)
    }

    /// Check that `chain` (root first) is a chain of `specimen` under `history`: each link binds its parent, the
    /// specimen, the history prefix and the elapsed time. Refuses `FCHEM-ID-HISTORY-MISMATCH` naming the first link
    /// that does not match.
    pub fn verify_chain(
        chain: &[Self],
        specimen: &SpecimenRef,
        history: &ExposureHistory,
    ) -> std::result::Result<(), Refusal> {
        let Some(root) = chain.first() else {
            return Err(mismatch("an empty checkpoint chain".to_owned()));
        };
        if chain.len() > history.len() + 1 {
            return Err(mismatch(format!(
                "{} checkpoints for a history of {} segments",
                chain.len(),
                history.len()
            )));
        }
        let mut time = Rational::integer(0);
        for (k, link) in chain.iter().enumerate() {
            let parent = if k == 0 {
                CheckpointParent::Specimen(specimen.id())
            } else {
                CheckpointParent::Checkpoint(chain[k - 1].id())
            };
            if k > 0 {
                time = time
                    .checked_add(history.segments()[k - 1].duration_s())
                    .map_err(Refusal::from)?;
            }
            let prefix = history.prefix(k).expect("k <= len").id();
            let bad = if link.parent != parent {
                Some("its parent hash")
            } else if link.specimen != specimen.id() {
                Some("its specimen")
            } else if link.exposure != prefix || link.depth != k as u64 {
                Some("its applied history")
            } else if link.time_s != time {
                Some("its elapsed time")
            } else if link.age_reference != root.age_reference || link.schema != root.schema {
                Some("its age reference or schema")
            } else {
                None
            };
            if let Some(what) = bad {
                return Err(mismatch(format!(
                    "checkpoint {k} ({}) does not match {what} for specimen {} under history {}",
                    link.display(),
                    specimen.display(),
                    history.display()
                )));
            }
        }
        Ok(())
    }

    pub const fn parent(&self) -> CheckpointParent {
        self.parent
    }

    pub const fn specimen(&self) -> SpecimenId {
        self.specimen
    }

    /// The id of the history prefix applied up to this checkpoint.
    pub const fn exposure(&self) -> ExposureHistoryId {
        self.exposure
    }

    /// The number of segments applied.
    pub const fn depth(&self) -> u64 {
        self.depth
    }

    pub const fn time_s(&self) -> Rational {
        self.time_s
    }

    pub fn age_reference(&self) -> &str {
        &self.age_reference
    }

    pub fn reservoirs(&self) -> &Reservoirs {
        &self.reservoirs
    }

    pub fn schema(&self) -> &str {
        &self.schema
    }

    /// The checkpoint's id: BLAKE3 over its canonical encoding under `org.franken-chemistry.checkpoint.v1`.
    pub fn id(&self) -> CheckpointId {
        Id::of(self)
    }

    /// `fchem:checkpoint:<hex64>`.
    pub fn display(&self) -> String {
        self.id().display()
    }

    /// `fchem.checkpoint.<hex64>`: 81 bytes.
    pub fn pack_safe(&self) -> String {
        self.id().pack_safe()
    }
}

impl Field for CheckpointParent {
    fn encode_payload(&self, encoder: &mut Encoder) {
        match self {
            Self::Specimen(id) => {
                encoder.field(&1u8);
                encoder.field(id);
            }
            Self::Checkpoint(id) => {
                encoder.field(&2u8);
                encoder.field(id);
            }
        }
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        match decoder.field::<u8>()? {
            1 => Ok(Self::Specimen(decoder.field()?)),
            2 => Ok(Self::Checkpoint(decoder.field()?)),
            other => Err(codec::malformed(&format!(
                "checkpoint parent byte {other} is neither specimen (1) nor checkpoint (2)"
            ))),
        }
    }
}

impl Canonical for StateCheckpointRef {
    type Kind = CheckpointKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.parent);
        encoder.field(&self.specimen);
        encoder.field(&self.exposure);
        encoder.field(&self.depth);
        encoder.field(&self.time_s);
        encoder.str_field(&self.age_reference);
        encoder.field(&self.reservoirs);
        encoder.str_field(&self.schema);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let checkpoint = Self {
            parent: decoder.field()?,
            specimen: decoder.field()?,
            exposure: decoder.field()?,
            depth: decoder.field()?,
            time_s: decoder.field()?,
            age_reference: decoder.field()?,
            reservoirs: decoder.field()?,
            schema: decoder.field()?,
        };
        if blank(&checkpoint.age_reference) || blank(&checkpoint.schema) {
            return Err(undecodable("a blank age reference or schema"));
        }
        check_reservoirs(&checkpoint.reservoirs).map_err(undecodable)?;
        let empty_exposure = ExposureHistory::default().id();
        let zero = Rational::integer(0);
        if checkpoint.depth == 0 {
            if checkpoint.parent != CheckpointParent::Specimen(checkpoint.specimen) {
                return Err(undecodable(
                    "a root checkpoint's parent must be its own specimen",
                ));
            }
            if checkpoint.exposure != empty_exposure {
                return Err(undecodable(
                    "a root checkpoint's applied history must be the empty history",
                ));
            }
            if checkpoint.time_s != zero {
                return Err(undecodable("a root checkpoint's elapsed time must be 0"));
            }
        } else {
            if !matches!(checkpoint.parent, CheckpointParent::Checkpoint(_)) {
                return Err(undecodable(
                    "only a root checkpoint's parent may be a specimen",
                ));
            }
            if checkpoint.exposure == empty_exposure {
                return Err(undecodable(
                    "a non-root checkpoint cannot carry the empty exposure history",
                ));
            }
            if checkpoint.time_s <= zero {
                return Err(undecodable(
                    "a non-root checkpoint's elapsed time must be strictly positive",
                ));
            }
        }
        Ok(checkpoint)
    }
}

/// Domain tag of a readout cache key (§30.1 form).
pub const READOUT_KEY_DOMAIN: &str = "org.franken-chemistry.readout-key.v1";

/// A readout bound to a realized checkpoint under a protocol (§24: "every readout binds to a realised checkpoint and
/// its receipt, not to a protocol hash").
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReadoutBinding {
    protocol: ContentHash,
    checkpoint: CheckpointId,
}

impl ReadoutBinding {
    pub fn new(protocol: ContentHash, checkpoint: &StateCheckpointRef) -> Self {
        Self {
            protocol,
            checkpoint: checkpoint.id(),
        }
    }

    pub const fn protocol(&self) -> ContentHash {
        self.protocol
    }

    pub const fn checkpoint(&self) -> CheckpointId {
        self.checkpoint
    }

    /// The cache key: BLAKE3 under [`READOUT_KEY_DOMAIN`] over the framed protocol hash and full checkpoint id.
    pub fn cache_key(&self) -> ContentHash {
        let mut encoder = Encoder::new();
        encoder.field(&Hash32(self.protocol));
        encoder.field(&self.checkpoint);
        fs_blake3::hash_domain(READOUT_KEY_DOMAIN, &encoder.finish())
    }
}
