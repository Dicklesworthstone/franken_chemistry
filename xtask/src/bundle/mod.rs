//! Portable Evidence Bundle v1 locator resolver and `cargo xtask bundle-check` verifier
//! (BD-553.03, BD-553.04; plan §0.6, §50.1 G-DATA-94, ADR-098).
//!
//! Resolves every `Resolved` entry strictly against its recorded 40-hex `(commit, tree, blob)`
//! git object IDs (from the local repo or a BLAKE3-verified authorized `git bundle`), NEVER
//! against `HEAD`, the working tree, or the author's `$HOME`.

pub mod check;
pub mod locator;
