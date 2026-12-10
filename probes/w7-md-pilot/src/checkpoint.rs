//! Full §17.1 checkpoint state and bitwise IEEE-754 serialization for C2 resume (`BD-119.05`).
//!
//! Captures every state field mandated by §17.1: positions, velocities, periodic box, RNG state
//! and draw counter, thermostat state, barostat state, neighbour-list epoch and reference
//! positions, integrator history (`step`, `dt`, `last_forces`, `potential_energy`), stage cursor,
//! and fixed worker count (`C2` determinism at fixed worker count).

#![forbid(unsafe_code)]

use std::fmt;

use crate::b3;
use crate::verlet::IntegratorHistory;

const MAGIC: &[u8; 8] = b"W7CKPT01";

/// Thermostat internal state saved in every checkpoint (§17.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThermostatState {
    pub steps_applied: u64,
    pub cumulative_scale_log: f64,
    pub last_alpha: f64,
}

impl Default for ThermostatState {
    fn default() -> Self {
        Self {
            steps_applied: 0,
            cumulative_scale_log: 0.0,
            last_alpha: 1.0,
        }
    }
}

/// Barostat internal state saved in every checkpoint (§17.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarostatState {
    pub attempts: u64,
    pub accepts: u64,
    pub max_delta_v: f64,
    pub steps_since_move: u64,
}

impl Default for BarostatState {
    fn default() -> Self {
        Self {
            attempts: 0,
            accepts: 0,
            max_delta_v: 1.0,
            steps_since_move: 0,
        }
    }
}

/// Complete §17.1 MD checkpoint for bit-for-bit identical resume at a fixed worker count.
#[derive(Clone, Debug, PartialEq)]
pub struct MdCheckpoint {
    pub stage_index: usize,
    pub stage_step: u64,
    pub worker_threads: usize,
    pub box_dims: [f64; 3],
    pub positions: Vec<[f64; 3]>,
    pub velocities: Vec<[f64; 3]>,
    pub rng_state: u64,
    pub rng_draws: u64,
    pub thermostat_state: ThermostatState,
    pub barostat_state: BarostatState,
    pub neighbour_list_epoch: u64,
    pub neighbour_ref_positions: Vec<[f64; 3]>,
    pub integrator: IntegratorHistory,
}

/// Error decoding or verifying a serialized [`MdCheckpoint`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckpointError {
    Truncated,
    BadMagic,
    DigestMismatch { expected: String, actual: String },
    InvalidLayout(String),
}

impl fmt::Display for CheckpointError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => f.write_str("checkpoint buffer truncated"),
            Self::BadMagic => f.write_str("checkpoint header magic mismatch"),
            Self::DigestMismatch { expected, actual } => write!(
                f,
                "checkpoint integrity BLAKE3 mismatch: expected `{expected}`, got `{actual}`"
            ),
            Self::InvalidLayout(msg) => write!(f, "invalid checkpoint layout: {msg}"),
        }
    }
}

impl std::error::Error for CheckpointError {}

impl MdCheckpoint {
    /// Deterministic little-endian binary encoding with trailing 32-byte BLAKE3 integrity digest.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(MAGIC);
        put_u64(&mut buf, u64::try_from(self.stage_index).unwrap_or(0));
        put_u64(&mut buf, self.stage_step);
        put_u64(&mut buf, u64::try_from(self.worker_threads).unwrap_or(0));
        put_vec3(&mut buf, self.box_dims);
        put_u64(&mut buf, self.rng_state);
        put_u64(&mut buf, self.rng_draws);
        put_u64(&mut buf, self.thermostat_state.steps_applied);
        put_f64(&mut buf, self.thermostat_state.cumulative_scale_log);
        put_f64(&mut buf, self.thermostat_state.last_alpha);
        put_u64(&mut buf, self.barostat_state.attempts);
        put_u64(&mut buf, self.barostat_state.accepts);
        put_f64(&mut buf, self.barostat_state.max_delta_v);
        put_u64(&mut buf, self.barostat_state.steps_since_move);
        put_u64(&mut buf, self.neighbour_list_epoch);
        put_u64(&mut buf, self.integrator.step);
        put_f64(&mut buf, self.integrator.dt);
        put_f64(&mut buf, self.integrator.potential_energy);

        put_vec3_slice(&mut buf, &self.positions);
        put_vec3_slice(&mut buf, &self.velocities);
        put_vec3_slice(&mut buf, &self.neighbour_ref_positions);
        put_vec3_slice(&mut buf, &self.integrator.last_forces);

        let tag = b3::hash_bytes(&buf);
        buf.extend_from_slice(&tag);
        buf
    }

    /// BLAKE3 digest (`b3:<64hex>`) of the serialized checkpoint bytes.
    #[must_use]
    pub fn digest(&self) -> String {
        b3::digest(&self.to_bytes())
    }

    /// Decode and integrity-check a checkpoint buffer produced by [`Self::to_bytes`].
    pub fn from_bytes(raw: &[u8]) -> Result<Self, CheckpointError> {
        if raw.len() < MAGIC.len() + 32 {
            return Err(CheckpointError::Truncated);
        }
        let (body, sig) = raw.split_at(raw.len() - 32);
        let computed = b3::hash_bytes(body);
        if computed.as_slice() != sig {
            let mut exp_arr = [0u8; 32];
            exp_arr.copy_from_slice(sig);
            return Err(CheckpointError::DigestMismatch {
                expected: b3::to_hex(&exp_arr),
                actual: b3::to_hex(&computed),
            });
        }
        if &body[..8] != MAGIC {
            return Err(CheckpointError::BadMagic);
        }
        let mut cur = &body[8..];
        let stage_index = usize::try_from(take_u64(&mut cur)?)
            .map_err(|_| CheckpointError::InvalidLayout("stage_index overflow".to_owned()))?;
        let stage_step = take_u64(&mut cur)?;
        let worker_threads = usize::try_from(take_u64(&mut cur)?)
            .map_err(|_| CheckpointError::InvalidLayout("worker_threads overflow".to_owned()))?;
        let box_dims = take_vec3(&mut cur)?;
        let rng_state = take_u64(&mut cur)?;
        let rng_draws = take_u64(&mut cur)?;
        let thermostat_state = ThermostatState {
            steps_applied: take_u64(&mut cur)?,
            cumulative_scale_log: take_f64(&mut cur)?,
            last_alpha: take_f64(&mut cur)?,
        };
        let barostat_state = BarostatState {
            attempts: take_u64(&mut cur)?,
            accepts: take_u64(&mut cur)?,
            max_delta_v: take_f64(&mut cur)?,
            steps_since_move: take_u64(&mut cur)?,
        };
        let neighbour_list_epoch = take_u64(&mut cur)?;
        let step = take_u64(&mut cur)?;
        let dt = take_f64(&mut cur)?;
        let potential_energy = take_f64(&mut cur)?;

        let positions = take_vec3_vec(&mut cur)?;
        let velocities = take_vec3_vec(&mut cur)?;
        let neighbour_ref_positions = take_vec3_vec(&mut cur)?;
        let last_forces = take_vec3_vec(&mut cur)?;
        if !cur.is_empty() {
            return Err(CheckpointError::InvalidLayout(format!(
                "{} trailing byte(s) in checkpoint payload",
                cur.len()
            )));
        }
        if positions.len() != velocities.len() || positions.len() != last_forces.len() {
            return Err(CheckpointError::InvalidLayout(
                "positions/velocities/last_forces length mismatch".to_owned(),
            ));
        }
        Ok(Self {
            stage_index,
            stage_step,
            worker_threads,
            box_dims,
            positions,
            velocities,
            rng_state,
            rng_draws,
            thermostat_state,
            barostat_state,
            neighbour_list_epoch,
            neighbour_ref_positions,
            integrator: IntegratorHistory {
                step,
                dt,
                last_forces,
                potential_energy,
            },
        })
    }

    /// Compare two checkpoints bitwise (`f64::to_bits()`), returning `Ok(())` or a diagnostic
    /// naming the first differing state field (`BD-119.05`).
    pub fn assert_bitwise_eq(&self, other: &Self) -> Result<(), String> {
        if self.stage_index != other.stage_index {
            return Err(format!(
                "stage_index: {} != {}",
                self.stage_index, other.stage_index
            ));
        }
        if self.stage_step != other.stage_step {
            return Err(format!(
                "stage_step: {} != {}",
                self.stage_step, other.stage_step
            ));
        }
        if self.worker_threads != other.worker_threads {
            return Err(format!(
                "worker_threads: {} != {}",
                self.worker_threads, other.worker_threads
            ));
        }
        for a in 0..3 {
            if self.box_dims[a].to_bits() != other.box_dims[a].to_bits() {
                return Err(format!(
                    "box_dims[{a}]: {} != {}",
                    self.box_dims[a], other.box_dims[a]
                ));
            }
        }
        if self.rng_state != other.rng_state || self.rng_draws != other.rng_draws {
            return Err(format!(
                "rng: ({:#x}, {}) != ({:#x}, {})",
                self.rng_state, self.rng_draws, other.rng_state, other.rng_draws
            ));
        }
        if self.thermostat_state.steps_applied != other.thermostat_state.steps_applied
            || self.thermostat_state.cumulative_scale_log.to_bits()
                != other.thermostat_state.cumulative_scale_log.to_bits()
            || self.thermostat_state.last_alpha.to_bits()
                != other.thermostat_state.last_alpha.to_bits()
        {
            return Err(format!(
                "thermostat_state: {:?} != {:?}",
                self.thermostat_state, other.thermostat_state
            ));
        }
        if self.barostat_state.attempts != other.barostat_state.attempts
            || self.barostat_state.accepts != other.barostat_state.accepts
            || self.barostat_state.max_delta_v.to_bits()
                != other.barostat_state.max_delta_v.to_bits()
            || self.barostat_state.steps_since_move != other.barostat_state.steps_since_move
        {
            return Err(format!(
                "barostat_state: {:?} != {:?}",
                self.barostat_state, other.barostat_state
            ));
        }
        if self.neighbour_list_epoch != other.neighbour_list_epoch {
            return Err(format!(
                "neighbour_list_epoch: {} != {}",
                self.neighbour_list_epoch, other.neighbour_list_epoch
            ));
        }
        if self.integrator.step != other.integrator.step
            || self.integrator.dt.to_bits() != other.integrator.dt.to_bits()
            || self.integrator.potential_energy.to_bits()
                != other.integrator.potential_energy.to_bits()
        {
            return Err(format!(
                "integrator scalar mismatch: step {}/{}, U {}/{}",
                self.integrator.step,
                other.integrator.step,
                self.integrator.potential_energy,
                other.integrator.potential_energy
            ));
        }
        cmp_vec3_slice("positions", &self.positions, &other.positions)?;
        cmp_vec3_slice("velocities", &self.velocities, &other.velocities)?;
        cmp_vec3_slice(
            "neighbour_ref_positions",
            &self.neighbour_ref_positions,
            &other.neighbour_ref_positions,
        )?;
        cmp_vec3_slice(
            "integrator.last_forces",
            &self.integrator.last_forces,
            &other.integrator.last_forces,
        )?;
        Ok(())
    }
}

fn cmp_vec3_slice(label: &str, a: &[[f64; 3]], b: &[[f64; 3]]) -> Result<(), String> {
    if a.len() != b.len() {
        return Err(format!("{label}.len(): {} != {}", a.len(), b.len()));
    }
    for (i, (va, vb)) in a.iter().zip(b.iter()).enumerate() {
        for axis in 0..3 {
            if va[axis].to_bits() != vb[axis].to_bits() {
                return Err(format!(
                    "{label}[{i}][{axis}]: {} ({:#x}) != {} ({:#x})",
                    va[axis],
                    va[axis].to_bits(),
                    vb[axis],
                    vb[axis].to_bits()
                ));
            }
        }
    }
    Ok(())
}

fn put_u64(buf: &mut Vec<u8>, v: u64) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn put_f64(buf: &mut Vec<u8>, v: f64) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn put_vec3(buf: &mut Vec<u8>, v: [f64; 3]) {
    put_f64(buf, v[0]);
    put_f64(buf, v[1]);
    put_f64(buf, v[2]);
}

fn put_vec3_slice(buf: &mut Vec<u8>, slice: &[[f64; 3]]) {
    put_u64(buf, u64::try_from(slice.len()).unwrap_or(0));
    for &v in slice {
        put_vec3(buf, v);
    }
}

fn take_u64(cur: &mut &[u8]) -> Result<u64, CheckpointError> {
    if cur.len() < 8 {
        return Err(CheckpointError::Truncated);
    }
    let (head, tail) = cur.split_at(8);
    *cur = tail;
    let mut arr = [0u8; 8];
    arr.copy_from_slice(head);
    Ok(u64::from_le_bytes(arr))
}

fn take_f64(cur: &mut &[u8]) -> Result<f64, CheckpointError> {
    Ok(f64::from_bits(take_u64(cur)?))
}

fn take_vec3(cur: &mut &[u8]) -> Result<[f64; 3], CheckpointError> {
    Ok([take_f64(cur)?, take_f64(cur)?, take_f64(cur)?])
}

fn take_vec3_vec(cur: &mut &[u8]) -> Result<Vec<[f64; 3]>, CheckpointError> {
    let len = usize::try_from(take_u64(cur)?)
        .map_err(|_| CheckpointError::InvalidLayout("vec length overflow".to_owned()))?;
    if cur.len() < len.saturating_mul(24) {
        return Err(CheckpointError::Truncated);
    }
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        out.push(take_vec3(cur)?);
    }
    Ok(out)
}
