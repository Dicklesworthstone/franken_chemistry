//! Depth-2 truncated Chen-Lyons rough-path signature & antisymmetric Levy area (`FW-72.07`; Family 09).
//!
//! Strictly an order-sensitive feature and regime-distance diagnostic: [`crate::history::ExposureHistoryId`]
//! remains the sole 32-byte canonical identity and cache key (never pooled across distinct histories).
//! Uses exact [`fchem_elements::Rational`] arithmetic throughout (zero transcendentals, cross-ISA deterministic).

use std::collections::BTreeSet;

use crate::exposure::{ExposureSegment, SegmentKind};
use crate::history::ExposureHistory;
use crate::refusal::{Error, Refusal, RefusalCode, Result};
use fchem_elements::Rational;

/// The seven fixed continuous/kind channels always present in an [`ExposureSignature`].
pub const BASE_CHANNELS: &[&str] = &[
    "duration_s",
    "thermal_dose_k_s",
    "humidity_dose_s",
    "strain_dose_s",
    "irradiance_dose_j_m2",
    "recovery_dwell_s",
    "cycling_dwell_s",
];

fn half() -> Rational {
    Rational::new(1, 2).expect("1/2 is valid")
}

fn r_abs(r: Rational) -> Result<Rational> {
    if r.is_negative() {
        r.checked_neg().map_err(|e| Error::Refused(e.into()))
    } else {
        Ok(r)
    }
}

fn r_add(a: Rational, b: Rational) -> Result<Rational> {
    a.checked_add(b).map_err(|e| Error::Refused(e.into()))
}

fn r_sub(a: Rational, b: Rational) -> Result<Rational> {
    a.checked_sub(b).map_err(|e| Error::Refused(e.into()))
}

fn r_mul(a: Rational, b: Rational) -> Result<Rational> {
    a.checked_mul(b).map_err(|e| Error::Refused(e.into()))
}

/// Depth-2 truncated Chen-Lyons signature `(S^(1), S^(2))` in exact rational arithmetic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExposureSignature {
    channels: Vec<String>,
    level1: Vec<Rational>,
    level2: Vec<Rational>,
}

impl ExposureSignature {
    /// Identity signature (empty path) over the declared ordered channel basis.
    #[must_use]
    pub fn identity(channels: Vec<String>) -> Self {
        let d = channels.len();
        let z = Rational::integer(0);
        Self {
            channels,
            level1: vec![z; d],
            level2: vec![z; d * d],
        }
    }

    /// Build a signature for a single linear increment `delta` over `channels`:
    /// `S^(1)_i = delta_i`, `S^(2)_{ij} = (1/2) * delta_i * delta_j` (zero Levy area).
    pub fn from_linear_increment(channels: Vec<String>, delta: &[Rational]) -> Result<Self> {
        let d = channels.len();
        if delta.len() != d {
            return Err(Error::Refused(Refusal::new(
                RefusalCode::HistoryMismatch,
                format!("increment length {} != channel count {d}", delta.len()),
                "Supply one rational increment per declared signature channel.",
            )));
        }
        let h = half();
        let mut level2 = Vec::with_capacity(d * d);
        for &di in delta {
            for &dj in delta {
                let prod = r_mul(di, dj)?;
                level2.push(r_mul(h, prod)?);
            }
        }
        Ok(Self {
            channels,
            level1: delta.to_vec(),
            level2,
        })
    }

    /// Build a depth-2 signature over an ordered sequence of linear increments via Chen's identity.
    pub fn from_increments(channels: Vec<String>, steps: &[Vec<Rational>]) -> Result<Self> {
        let mut acc = Self::identity(channels.clone());
        for step in steps {
            let seg = Self::from_linear_increment(channels.clone(), step)?;
            acc = acc.chen_concat(&seg)?;
        }
        Ok(acc)
    }

    /// Canonical channel basis covering `BASE_CHANNELS` plus sorted `medium:<name>` channels from `histories`.
    #[must_use]
    pub fn shared_channels(histories: &[&ExposureHistory]) -> Vec<String> {
        let mut media = BTreeSet::new();
        for h in histories {
            for seg in h.segments() {
                media.insert(format!("medium:{}", seg.medium()));
            }
        }
        let mut out: Vec<String> = BASE_CHANNELS.iter().map(|&s| s.to_owned()).collect();
        out.extend(media);
        out
    }

    /// Compute the exact depth-2 signature of one [`ExposureHistory`] on its own canonical channel basis.
    pub fn from_history(history: &ExposureHistory) -> Result<Self> {
        let channels = Self::shared_channels(&[history]);
        Self::from_history_on_channels(history, &channels)
    }

    /// Compute the exact depth-2 signature of `history` projected onto an explicit `channels` basis.
    pub fn from_history_on_channels(history: &ExposureHistory, channels: &[String]) -> Result<Self> {
        let mut acc = Self::identity(channels.to_vec());
        for seg in history.segments() {
            let step = segment_increment(seg, channels)?;
            let seg_sig = Self::from_linear_increment(channels.to_vec(), &step)?;
            acc = acc.chen_concat(&seg_sig)?;
        }
        Ok(acc)
    }

    /// O(D^2) incremental **Chen's identity** concatenation `S(X * Y) = S(X) ⊗ S(Y)`:
    /// - `S^(1)(X * Y)_i = S^(1)(X)_i + S^(1)(Y)_i`
    /// - `S^(2)(X * Y)_{ij} = S^(2)(X)_{ij} + S^(2)(Y)_{ij} + S^(1)(X)_i * S^(1)(Y)_j`
    pub fn chen_concat(&self, rhs: &Self) -> Result<Self> {
        if self.channels != rhs.channels {
            return Err(Error::Refused(Refusal::new(
                RefusalCode::HistoryMismatch,
                "cannot concatenate ExposureSignatures with different channel bases",
                "Compute both signatures on `ExposureSignature::shared_channels(&[&x, &y])`.",
            )));
        }
        let d = self.channels.len();
        let mut level1 = Vec::with_capacity(d);
        for i in 0..d {
            level1.push(r_add(self.level1[i], rhs.level1[i])?);
        }
        let mut level2 = Vec::with_capacity(d * d);
        for i in 0..d {
            for j in 0..d {
                let idx = i * d + j;
                let base = r_add(self.level2[idx], rhs.level2[idx])?;
                let cross = r_mul(self.level1[i], rhs.level1[j])?;
                level2.push(r_add(base, cross)?);
            }
        }
        Ok(Self {
            channels: self.channels.clone(),
            level1,
            level2,
        })
    }

    #[must_use]
    pub fn channels(&self) -> &[String] {
        &self.channels
    }

    #[must_use]
    pub fn channel_index(&self, name: &str) -> Option<usize> {
        self.channels.iter().position(|c| c == name)
    }

    #[must_use]
    pub fn level1(&self) -> &[Rational] {
        &self.level1
    }

    #[must_use]
    pub fn level2_at(&self, i: usize, j: usize) -> Option<Rational> {
        let d = self.channels.len();
        (i < d && j < d).then(|| self.level2[i * d + j])
    }

    /// Antisymmetric Levy area `A_{ij} = (1/2) * (S^(2)_{ij} - S^(2)_{ji})`.
    pub fn levy_area(&self, i: usize, j: usize) -> Result<Rational> {
        let Some(s_ij) = self.level2_at(i, j) else {
            return Err(Error::Refused(Refusal::new(
                RefusalCode::HistoryMismatch,
                format!("channel index ({i}, {j}) out of range for dim {}", self.channels.len()),
                "Use valid channel indices from `channels()`.",
            )));
        };
        let s_ji = self.level2_at(j, i).expect("j, i in bounds");
        let diff = r_sub(s_ij, s_ji)?;
        r_mul(half(), diff)
    }

    /// Antisymmetric Levy area addressed by channel name.
    pub fn levy_area_by_name(&self, ch_a: &str, ch_b: &str) -> Result<Rational> {
        let (Some(i), Some(j)) = (self.channel_index(ch_a), self.channel_index(ch_b)) else {
            return Err(Error::Refused(Refusal::new(
                RefusalCode::HistoryMismatch,
                format!("unknown signature channel pair (`{ch_a}`, `{ch_b}`)"),
                "Ensure both channels exist in `shared_channels`.",
            )));
        };
        self.levy_area(i, j)
    }

    /// Exact L1 distance across `S^(1)` and `S^(2)` between two signatures sharing a channel basis.
    pub fn l1_distance(&self, other: &Self) -> Result<Rational> {
        if self.channels != other.channels {
            return Err(Error::Refused(Refusal::new(
                RefusalCode::HistoryMismatch,
                "cannot compare ExposureSignatures with different channel bases",
                "Project both histories onto `ExposureSignature::shared_channels` first.",
            )));
        }
        let mut sum = Rational::integer(0);
        for (&a, &b) in self.level1.iter().zip(&other.level1) {
            sum = r_add(sum, r_abs(r_sub(a, b)?)?)?;
        }
        for (&a, &b) in self.level2.iter().zip(&other.level2) {
            sum = r_add(sum, r_abs(r_sub(a, b)?)?)?;
        }
        Ok(sum)
    }

    /// Exact L1 distance over upper-triangular antisymmetric Levy-area entries `i < j`.
    pub fn levy_l1_distance(&self, other: &Self) -> Result<Rational> {
        if self.channels != other.channels {
            return Err(Error::Refused(Refusal::new(
                RefusalCode::HistoryMismatch,
                "cannot compare Levy areas with different channel bases",
                "Project both histories onto `ExposureSignature::shared_channels` first.",
            )));
        }
        let d = self.channels.len();
        let mut sum = Rational::integer(0);
        for i in 0..d {
            for j in (i + 1)..d {
                let da = r_sub(self.levy_area(i, j)?, other.levy_area(i, j)?)?;
                sum = r_add(sum, r_abs(da)?)?;
            }
        }
        Ok(sum)
    }

    /// Return the channel pair `(i, j)` with largest `|A_{ij}(self) - A_{ij}(other)|`, if non-zero.
    pub fn max_levy_discrepancy(&self, other: &Self) -> Result<Option<(String, String, Rational)>> {
        if self.channels != other.channels {
            return Err(Error::Refused(Refusal::new(
                RefusalCode::HistoryMismatch,
                "cannot compare Levy areas with different channel bases",
                "Project both histories onto `ExposureSignature::shared_channels` first.",
            )));
        }
        let d = self.channels.len();
        let zero = Rational::integer(0);
        let mut best: Option<(usize, usize, Rational)> = None;
        for i in 0..d {
            for j in (i + 1)..d {
                let mag = r_abs(r_sub(self.levy_area(i, j)?, other.levy_area(i, j)?)?)?;
                if mag > zero && best.as_ref().is_none_or(|b| mag > b.2) {
                    best = Some((i, j, mag));
                }
            }
        }
        Ok(best.map(|(i, j, mag)| (self.channels[i].clone(), self.channels[j].clone(), mag)))
    }
}

fn segment_increment(seg: &ExposureSegment, channels: &[String]) -> Result<Vec<Rational>> {
    let dt = seg.duration_s();
    let zero = Rational::integer(0);
    let mut out = Vec::with_capacity(channels.len());
    for ch in channels {
        let v = match ch.as_str() {
            "duration_s" => dt,
            "thermal_dose_k_s" => r_mul(dt, seg.temperature_k())?,
            "humidity_dose_s" => r_mul(dt, seg.ambient_rh())?,
            "strain_dose_s" => r_mul(dt, seg.strain())?,
            "irradiance_dose_j_m2" => r_mul(dt, seg.irradiance_w_m2())?,
            "recovery_dwell_s" => match seg.kind() {
                SegmentKind::Recovery => dt,
                SegmentKind::Exposure | SegmentKind::Cycling { .. } => zero,
            },
            "cycling_dwell_s" => match seg.kind() {
                SegmentKind::Cycling { .. } => dt,
                SegmentKind::Exposure | SegmentKind::Recovery => zero,
            },
            other => {
                if other.strip_prefix("medium:") == Some(seg.medium()) {
                    dt
                } else {
                    zero
                }
            }
        };
        out.push(v);
    }
    Ok(out)
}

/// Compare two [`ExposureHistory`] values by depth-2 Chen-Lyons signature distance.
///
/// Returns `Ok(distance)` if `distance <= max_l1_distance`; otherwise refuses with
/// `FCHEM-ID-HISTORY-MISMATCH` naming the exact signature discrepancy and dominant Levy-area pair.
pub fn check_signature_regime(
    expected: &ExposureHistory,
    candidate: &ExposureHistory,
    max_l1_distance: Rational,
) -> Result<Rational> {
    if max_l1_distance.is_negative() {
        return Err(Error::OutOfDomain {
            field: "max_l1_distance",
            value: max_l1_distance.to_string(),
        });
    }
    let channels = ExposureSignature::shared_channels(&[expected, candidate]);
    let s_exp = ExposureSignature::from_history_on_channels(expected, &channels)?;
    let s_can = ExposureSignature::from_history_on_channels(candidate, &channels)?;
    let dist = s_exp.l1_distance(&s_can)?;
    if dist <= max_l1_distance {
        return Ok(dist);
    }
    let levy_note = match s_exp.max_levy_discrepancy(&s_can)? {
        Some((a, b, mag)) => format!("; dominant Levy-area order discrepancy on ({a}, {b}) = {mag}"),
        None => String::new(),
    };
    Err(Error::Refused(Refusal::new(
        RefusalCode::HistoryMismatch,
        format!(
            "exposure signature distance {dist} exceeds bound {max_l1_distance}{levy_note}"
        ),
        "Run the measurement or simulation along the exact ordered exposure history (FCHEM-ID-HISTORY-MISMATCH).",
    )))
}
