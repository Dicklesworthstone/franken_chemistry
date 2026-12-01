//! P-FCHEM-ADMIT-1 (§7.2): the checked-in policy text, hashed into the fingerprint every decision and receipt names
//! (A10), and the three decision kinds (§7.1).

use crate::admit::digest::hash_as;
use fchem_elements::codec::{Encoder, Id, IdKind};

/// The policy id.
pub const POLICY_ID: &str = "P-FCHEM-ADMIT-1";

/// The policy text, byte for byte as checked in (`policy/P-FCHEM-ADMIT-1.md`).
pub const POLICY_TEXT: &str = include_str!("../policy/P-FCHEM-ADMIT-1.md");

#[doc(hidden)]
#[derive(Debug)]
pub enum PolicyKind {}

impl IdKind for PolicyKind {
    const KIND: &'static str = "admission-policy";
}

/// The BLAKE3 fingerprint of a policy id and text, `fchem:admission-policy:<hex64>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PolicyFingerprint(Id<PolicyKind>);

impl PolicyFingerprint {
    /// The fingerprint of `text` under `id`.
    pub fn of(id: &str, text: &str) -> Self {
        let mut encoder = Encoder::new();
        encoder.str_field(id);
        encoder.str_field(text);
        Self(hash_as(encoder.finish()))
    }

    /// P-FCHEM-ADMIT-1, the policy this build decides under.
    pub fn current() -> Self {
        Self::of(POLICY_ID, POLICY_TEXT)
    }

    pub fn id(&self) -> Id<PolicyKind> {
        self.0
    }

    /// `fchem:admission-policy:<hex64>`.
    pub fn display(&self) -> String {
        self.0.display()
    }

    /// `b3:<hex64>`, the §56.0 log form.
    pub fn b3(&self) -> String {
        format!("b3:{}", self.0.content_hash().to_hex())
    }
}

/// The three decision kinds (§7.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DecisionKind {
    /// `Verified` from a recomputed model-free enclosure; live at M0 (D-005).
    KVer,
    /// `Validated` on one measured observation; deny-all at M0 (OPEN-CLM-01).
    KObs,
    /// ER-V for a computed capability's predictions of one endpoint; deny-all at M0.
    KPromo,
}

impl DecisionKind {
    pub const ALL: [Self; 3] = [Self::KVer, Self::KObs, Self::KPromo];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::KVer => "K-VER",
            Self::KObs => "K-OBS",
            Self::KPromo => "K-PROMO",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == text)
    }
}
