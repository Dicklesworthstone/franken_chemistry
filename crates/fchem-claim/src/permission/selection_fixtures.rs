//! Seeded in-crate optimizer fixture and the four fixture scoring models for G-CLM-71 arms
//! (BD-451.04–.09; plan §6.4 L13, §6.9 G-CLM-71, PD-170, PD-121, ED-20).
//!
//! Counter-based BLAKE3 seeding reproduces every frame and episode bit-for-bit from `(seed, frame_idx)`.
//! Uses `fs_math::det` / binary64 arithmetic with zero `.powi()` calls (CG5-03).

use super::selection::{
    ReplicationLevel, SelectedEstimand, SelectionEpisodeId, SelectionPolicy, SelectionPolicyKind,
};
use super::stats::upper_tail;
use crate::refusal::Result;
use std::cmp::Ordering;

const RNG_DOMAIN: &str = "org.franken-chemistry.bd451-selection-fixture.v1";

/// Deterministic counter-based PRNG seeded from `(seed, stream_index)` via BLAKE3.
pub struct CounterRng {
    key: [u8; 32],
    counter: u64,
    spare_normal: Option<f64>,
}

impl CounterRng {
    #[must_use]
    pub fn new(seed: u64, stream_index: u64) -> Self {
        let mut init = [0u8; 16];
        init[0..8].copy_from_slice(&seed.to_le_bytes());
        init[8..16].copy_from_slice(&stream_index.to_le_bytes());
        let key = *fs_blake3::hash_domain(RNG_DOMAIN, &init).as_bytes();
        Self {
            key,
            counter: 0,
            spare_normal: None,
        }
    }

    #[must_use]
    pub fn next_u64(&mut self) -> u64 {
        // SplitMix64 stepped from the BLAKE3-derived key + counter: fast O(1) per draw for 400 x 10^5 frames
        // while strictly independent per `(seed, stream_index)`.
        let k0 = u64::from_le_bytes(self.key[0..8].try_into().unwrap());
        let k1 = u64::from_le_bytes(self.key[8..16].try_into().unwrap());
        let mut z = k0.wrapping_add(self.counter.wrapping_mul(0x9E37_79B9_7F4A_7C15)) ^ k1;
        self.counter = self.counter.wrapping_add(1);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform float in `(0, 1)`.
    #[must_use]
    pub fn next_uniform_open(&mut self) -> f64 {
        let bits = self.next_u64() >> 11;
        ((bits as f64) + 0.5) * (1.0 / ((1u64 << 53) as f64))
    }

    /// Standard Normal `N(0, 1)` via Marsaglia polar method (zero trig; uses only `ln` and `sqrt`).
    #[must_use]
    pub fn next_std_normal(&mut self) -> f64 {
        if let Some(z) = self.spare_normal.take() {
            return z;
        }
        loop {
            let u = 2.0 * self.next_uniform_open() - 1.0;
            let v = 2.0 * self.next_uniform_open() - 1.0;
            let s = u * u + v * v;
            if s > 0.0 && s < 1.0 {
                let scale = fs_math::det::sqrt(-2.0 * fs_math::det::ln(s) / s);
                self.spare_normal = Some(v * scale);
                return u * scale;
            }
        }
    }
}

/// The four fixture scoring models specified in BD-451.04 (§6.4, §6.9, PD-170, PD-121, ED-20).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FixtureModel {
    /// (i) PD-170 island model: exact `N(0, 1)` error (`|e| <= tau = 3`) on 99% of frame, `+100`
    /// utility overprediction on a 1% island where `|e| = 100 > tau`.
    Pd170Island {
        island_fraction: f64,
        island_bias: f64,
        tau: f64,
    },
    /// (ii) Honest score-calibrated predictor: `y = y_hat + eps`, `eps ~ N(0, 1)` independent of
    /// `y_hat` and selection (`P[|eps| <= 3] = 0.9973` on BOTH random and top-selected picks).
    HonestScoreCalibrated { tau: f64 },
    /// (iii) Winner's-curse Gaussian law (PD-121): iid `y ~ N(0, 1)`, independent `e ~ N(0, 1)`,
    /// `y_hat = y + e`, success `|e| <= 3.0` (`~0.725` per top-37 unit of `10^5`, `P[>=34/37] = 0.0041004`).
    WinnersCurseGaussian { tau: f64 },
    /// (iv) Correlated-episode model at intra-class correlation `icc` (default `0.9`, ED-20).
    CorrelatedEpisode { icc: f64, tau: f64 },
}

impl FixtureModel {
    pub const PD170_DEFAULT: Self = Self::Pd170Island {
        island_fraction: 0.01,
        island_bias: 100.0,
        tau: 3.0,
    };

    pub const HONEST_DEFAULT: Self = Self::HonestScoreCalibrated { tau: 3.0 };

    pub const WINNERS_CURSE_DEFAULT: Self = Self::WinnersCurseGaussian { tau: 3.0 };

    pub const CORRELATED_ICC09: Self = Self::CorrelatedEpisode {
        icc: 0.9,
        tau: 3.0,
    };

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pd170Island { .. } => "pd170-island-1pct-plus100",
            Self::HonestScoreCalibrated { .. } => "honest-score-calibrated",
            Self::WinnersCurseGaussian { .. } => "winners-curse-gaussian",
            Self::CorrelatedEpisode { .. } => "correlated-episode-icc",
        }
    }
}

/// One evaluated candidate drawn from a fixture frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CandidateEval {
    pub index: usize,
    pub y_true: f64,
    pub y_hat: f64,
    pub error: f64,
    pub in_island: bool,
    pub succeeded: bool,
}

/// Output of running the seeded in-crate top-`K` optimizer over one frame (BD-451.04).
#[derive(Clone, Debug, PartialEq)]
pub struct OptimizerRun {
    pub seed: u64,
    pub frame_idx: u64,
    pub frame_size: usize,
    pub picks: Vec<CandidateEval>,
    pub policy: SelectionPolicy,
    pub episode_id: SelectionEpisodeId,
}

impl OptimizerRun {
    #[must_use]
    pub fn success_count(&self) -> u32 {
        self.picks.iter().filter(|p| p.succeeded).count() as u32
    }

    #[must_use]
    pub fn island_count(&self) -> u32 {
        self.picks.iter().filter(|p| p.in_island).count() as u32
    }
}

/// Draw a single candidate given a model, RNG, and episode-level shock `z_ep`.
fn draw_candidate(
    model: FixtureModel,
    index: usize,
    rng: &mut CounterRng,
    z_ep: f64,
) -> CandidateEval {
    match model {
        FixtureModel::Pd170Island {
            island_fraction,
            island_bias,
            tau,
        } => {
            let u = rng.next_uniform_open();
            let y_true = rng.next_std_normal();
            let eps = rng.next_std_normal();
            let in_island = u < island_fraction;
            let error = if in_island { island_bias + eps } else { eps };
            let y_hat = y_true + error;
            CandidateEval {
                index,
                y_true,
                y_hat,
                error,
                in_island,
                succeeded: error.abs() <= tau,
            }
        }
        FixtureModel::HonestScoreCalibrated { tau } => {
            let y_hat = rng.next_std_normal();
            let eps = rng.next_std_normal();
            let y_true = y_hat + eps;
            let error = y_hat - y_true;
            CandidateEval {
                index,
                y_true,
                y_hat,
                error,
                in_island: false,
                succeeded: error.abs() <= tau,
            }
        }
        FixtureModel::WinnersCurseGaussian { tau } => {
            let y_true = rng.next_std_normal();
            let error = rng.next_std_normal();
            let y_hat = y_true + error;
            CandidateEval {
                index,
                y_true,
                y_hat,
                error,
                in_island: false,
                succeeded: error.abs() <= tau,
            }
        }
        FixtureModel::CorrelatedEpisode { icc, tau } => {
            let rho = icc.clamp(0.0, 1.0);
            let y_true = rng.next_std_normal();
            let z_ind = rng.next_std_normal();
            let error = fs_math::det::sqrt(rho) * z_ep + fs_math::det::sqrt(1.0 - rho) * z_ind;
            let y_hat = y_true + error;
            CandidateEval {
                index,
                y_true,
                y_hat,
                error,
                in_island: false,
                succeeded: error.abs() <= tau,
            }
        }
    }
}

/// Run the seeded in-crate optimizer over `frame_size` candidates from `model`, returning the exact
/// top `k` candidates by `y_hat` (descending, tie-broken by smaller index) with a fresh
/// [`SelectionEpisodeId`] and [`SelectionPolicy`] (BD-451.04).
pub fn optimize_top_k(
    model: FixtureModel,
    frame_size: usize,
    k: usize,
    seed: u64,
    frame_idx: u64,
) -> Result<OptimizerRun> {
    let k_eff = k.min(frame_size);
    let mut rng = CounterRng::new(seed, frame_idx);
    let z_ep = rng.next_std_normal();

    let mut top: Vec<CandidateEval> = Vec::with_capacity(k_eff + 1);
    let mut min_pos = 0usize;
    let mut min_val = f64::INFINITY;

    for idx in 0..frame_size {
        let cand = draw_candidate(model, idx, &mut rng, z_ep);
        if top.len() < k_eff {
            top.push(cand);
            if cand.y_hat < min_val {
                min_val = cand.y_hat;
                min_pos = top.len() - 1;
            }
        } else if k_eff > 0 && cand.y_hat > min_val {
            top[min_pos] = cand;
            // Recompute minimum inside the tiny K-element buffer (K <= 37 in G-CLM-71).
            min_pos = 0;
            min_val = top[0].y_hat;
            for (j, item) in top.iter().enumerate().skip(1) {
                if item.y_hat < min_val {
                    min_val = item.y_hat;
                    min_pos = j;
                }
            }
        }
    }

    top.sort_by(|a, b| {
        b.y_hat
            .partial_cmp(&a.y_hat)
            .unwrap_or(Ordering::Equal)
            .then_with(|| a.index.cmp(&b.index))
    });

    let episode_id = SelectionEpisodeId::from_seed_and_index(seed, frame_idx);
    let rep = match model {
        FixtureModel::CorrelatedEpisode { icc, .. } => ReplicationLevel::within_episode(icc)?,
        _ => ReplicationLevel::IndependentEpisode,
    };
    let policy = SelectionPolicy::new(
        SelectionPolicyKind::OptimizerSelected {
            policy: format!("top-{k_eff}-by-y-hat"),
        },
        episode_id,
        format!("fixture:{}", model.name()),
        frame_size.max(1) as u64,
        SelectedEstimand::AllItemsInBatch,
        "y-hat-scores-revealed-during-ranking",
        rep,
    )?;

    Ok(OptimizerRun {
        seed,
        frame_idx,
        frame_size,
        picks: top,
        policy,
        episode_id,
    })
}

/// Draw a random (unselected) holdout of `k` candidates from `model` under `(seed, frame_idx)`.
#[must_use]
pub fn random_holdout(
    model: FixtureModel,
    k: usize,
    seed: u64,
    frame_idx: u64,
) -> Vec<CandidateEval> {
    let mut rng = CounterRng::new(seed ^ 0xA5A5_5A5A_1234_5678, frame_idx);
    let z_ep = rng.next_std_normal();
    (0..k)
        .map(|i| draw_candidate(model, i, &mut rng, z_ep))
        .collect()
}

/// Evaluate one winner's-curse frame of `10^5` candidates under the fixed Gaussian law and return
/// the number of successes (`|e| <= 3.0`) among the top 37 picks (`BD-451.07`).
#[must_use]
pub fn winners_curse_frame_successes(seed: u64, frame_idx: u64) -> u32 {
    optimize_top_k(FixtureModel::WINNERS_CURSE_DEFAULT, 100_000, 37, seed, frame_idx)
        .expect("valid winner's-curse frame")
        .success_count()
}

/// Planted as-if-unselected mutant for `BD-451.07` (`PD-121`): scores 37 independent unselected
/// Gaussian draws as if they were the optimizer's top 37 picks (passes `>= 34/37` on ~99.99% of frames,
/// blowing past the `<= 5 of 400` envelope).
#[must_use]
pub fn winners_curse_as_if_unselected_mutant_successes(seed: u64, frame_idx: u64) -> u32 {
    random_holdout(FixtureModel::WINNERS_CURSE_DEFAULT, 37, seed, frame_idx)
        .into_iter()
        .filter(|c| c.succeeded)
        .count() as u32
}

/// Exact binomial acceptance probability `P[X <= max_allowed | n, p]` (`BD-451.07`: at `n = 400`,
/// `max_allowed = 5`, `p = 0.0041004`, equals `0.99335`).
#[must_use]
pub fn exact_binomial_le(n: u32, max_allowed: u32, p: f64) -> f64 {
    if max_allowed >= n {
        return 1.0;
    }
    (1.0 - upper_tail(n, max_allowed + 1, p)).clamp(0.0, 1.0)
}

/// Deterministic count oracle for the registered `<= max_allowed` of `n` OC envelope (`BD-451.07`:
/// accepts 5 of 400 frames reaching `>= 34/37`, rejects 6).
#[must_use]
pub const fn count_oracle_accepts(exceed_frames: u32, max_allowed: u32) -> bool {
    exceed_frames <= max_allowed
}
