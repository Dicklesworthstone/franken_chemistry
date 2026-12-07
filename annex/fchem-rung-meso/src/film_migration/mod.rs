//! Conservative finite-film transport for declared nonreacting species.
//!
//! The numerical chain supports the local finite-volume fallback of plan §16.4
//! and BD-190. Time-step error estimates are diagnostics, not certified bounds.
//! Model results are Estimated and unadmitted.

pub mod solver;
