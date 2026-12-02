//! RULE 1.1 envelopes, kernel budgets and run identities (plan §42.2 sketch; BD-029.01).
//!
//! These are plain data types. Charging retries and resumes to a [`LineageId`] and enforcing an [`Envelope`]
//! against a running process are BD-030's; this module only fixes the shapes and the `meet` that nesting uses.

pub mod threads;

use std::time::Duration;

/// Resource caps for one lineage (a run and its retries and resumes). Cooperative here; a hard limit exists only
/// where a qualified host class's OS boundary enforces it (§46.3, §46.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Envelope {
    /// Resident-memory cap in bytes.
    pub mem_bytes: u64,
    /// Runnable-core grant.
    pub cores: u16,
    /// Wall-clock cap, charged cumulatively across a lineage's attempts (§46.2).
    pub wall: Duration,
}

/// The per-run machine law of AGENTS.md RULE 1.1 and plan §46.1: 16 GiB, 8 cores, 3600 s.
pub const RULE_1_1: Envelope = Envelope {
    mem_bytes: 16 << 30,
    cores: 8,
    wall: Duration::from_secs(3600),
};

impl Envelope {
    /// The tighter of two envelopes, field by field. Nesting never loosens a cap.
    #[must_use]
    pub fn meet(self, other: Self) -> Self {
        Self {
            mem_bytes: self.mem_bytes.min(other.mem_bytes),
            cores: self.cores.min(other.cores),
            wall: self.wall.min(other.wall),
        }
    }

    /// Whether every field of `self` is at most the matching field of `outer`.
    #[must_use]
    pub fn fits_within(&self, outer: &Self) -> bool {
        self.mem_bytes <= outer.mem_bytes && self.cores <= outer.cores && self.wall <= outer.wall
    }

    /// The wall time left after a lineage has been charged `charged` (§46.2). Saturates at zero.
    #[must_use]
    pub fn remaining_wall(&self, charged: Duration) -> Duration {
        self.wall.saturating_sub(charged)
    }
}

/// The Cx-free budget a rung kernel receives with its [`crate::Checkpoint`] (B1 I-2; DR-X5-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KernelBudget {
    /// Wall time the kernel may use from its start.
    pub wall: Duration,
    /// Declared work units (`cost_quota`), or `u64::MAX` when the study declared none.
    pub steps: u64,
    /// Bytes the kernel may hold; the envelope's memory cap at M0.
    pub bytes: u64,
}

/// The workspace's 32-byte content hash (FrankenSim `fs-blake3`, the hash owner the plan uses everywhere), reused
/// rather than redefined.
pub use fs_blake3::ContentHash;

/// The root of a retry/resume chain; charges accumulate here (§46.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LineageId(pub ContentHash);

/// One protocol run or batch: a run region (§42.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RunId(pub u64);

/// A study region (§42.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StudyId(pub u64);

/// A session region: one per client or agent (§42.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionId(pub u64);

#[cfg(test)]
mod tests {
    use super::*;

    // Green proves the constant's three values and the field-wise meet; it does not prove any cap is enforced.
    #[test]
    fn rule_1_1_is_16_gib_8_cores_3600_s() {
        assert_eq!(RULE_1_1.mem_bytes, 17_179_869_184);
        assert_eq!(RULE_1_1.cores, 8);
        assert_eq!(RULE_1_1.wall, Duration::from_secs(3600));
    }

    #[test]
    fn envelope_meet_takes_each_tighter_field() {
        let a = Envelope {
            mem_bytes: 1 << 30,
            cores: 8,
            wall: Duration::from_secs(60),
        };
        let b = Envelope {
            mem_bytes: 4 << 30,
            cores: 2,
            wall: Duration::from_secs(600),
        };
        let m = a.meet(b);
        assert_eq!(
            m,
            Envelope {
                mem_bytes: 1 << 30,
                cores: 2,
                wall: Duration::from_secs(60)
            }
        );
        assert!(m.fits_within(&a) && m.fits_within(&b));
        assert!(!RULE_1_1.fits_within(&m));
    }

    #[test]
    fn remaining_wall_saturates() {
        assert_eq!(
            RULE_1_1.remaining_wall(Duration::from_secs(600)),
            Duration::from_secs(3000)
        );
        assert_eq!(
            RULE_1_1.remaining_wall(Duration::from_secs(9000)),
            Duration::ZERO
        );
    }

    #[test]
    fn lineage_id_wraps_the_fs_blake3_content_hash() {
        let lineage = LineageId(fs_blake3::hash_bytes(b"lineage"));
        assert_eq!(lineage.0.to_hex().len(), 64);
        assert_ne!(lineage, LineageId(fs_blake3::hash_bytes(b"other lineage")));
    }
}
