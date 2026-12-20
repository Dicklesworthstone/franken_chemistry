# FW-72 Close-Out: Alien-Artifact & Graveyard Scientific Engines and Autonomous Falsification

- **Epic:** `FW-72` (`fc-bd-001-fw-72-9n6q8`)
- **Base revision:** `ae70c30ded5ae2fd930e4a854f3cb7aff521b4f1`
- **Log:** `docs/delivery/FW-72/log.jsonl` (§56.0 validated, 13 entries covering `FW-72.01`..`FW-72.13`)
- **Safety & determinism invariants verified:** `#![forbid(unsafe_code)]` preserved across every workspace and annex crate; zero raw `f64::ln`/`exp`/`powi` verified by `xtask/tests/det_lints.rs` (`10/10 PASS`, RCH `rch-worker` `j-30158497307956698`); all 14 `formal/rust_source_pins.toml` pins intact (`xtask/tests/formal_pins.rs`, `2/2 PASS`, RCH `rch-worker` `j-30158497307956698`).

## Child Delivery Summary (`FW-72.01`..`FW-72.12`)

| Child | Bead ID | Scope | Verified Tests | Counts | RCH Job |
|---|---|---|---|---|---|
| `FW-72.01` | `fc-bd-001-fw-72-9n6q8.1` | LDFI (§13.13), provenance-semiring audit & HDD shrinker (`xtask/src/ci/ldfi/`) | `xtask/tests/ldfi_hdd.rs`, `xtask/tests/docs_checks.rs` | 8/8 PASS, 0 fail, 0 ignored | `rch-worker` `j-30158497307955030` |
| `FW-72.02` | `fc-bd-001-fw-72-9n6q8.2` | Planted dead-gate discovery (`qualify.rs:491` class) & minimal HDD witness tests | `xtask/tests/ldfi_hdd.rs` | 3/3 PASS, 0 fail, 0 ignored | `rch-worker` `j-30158497307955030` |
| `FW-72.03` | `fc-bd-001-fw-72-9n6q8.3` | Exact rational stoichiometric left-nullspace conservation & Feinberg CRNT deficiency (`crates/fchem-formula/src/conservation/crnt.rs`) | `crates/fchem-formula/tests/reaction_network.rs`, `crates/fchem-formula/tests/crnt_deficiency.rs` | 10/10 PASS, 0 fail, 0 ignored | `rch-worker` `j-30158497307956580` |
| `FW-72.04` | `fc-bd-001-fw-72-9n6q8.4` | Known-answer CRNT deficiency, planted `PD-423`/`PD-140`, 500 seeded random networks, RK4 Lyapunov descent, overflow cap | `crates/fchem-formula/tests/crnt_deficiency.rs`, `crates/fchem-formula/tests/reaction_network.rs` | 10/10 PASS, 0 fail, 0 ignored | `rch-worker` `j-30158497307956580` |
| `FW-72.05` | `fc-bd-001-fw-72-9n6q8.5` | Certified Michelsen TPD global phase-stability engine (`crates/fchem-elements/src/enclosure/phase_tpd.rs`, `annex/fchem-rung-meso/src/migration/phase_tpd.rs`) + tiny-TCB `K-VER` verifier (`crates/fchem-admit/src/phase_tpd.rs`, 47 LOC, zero edits to pinned `enclosure.rs`) | `crates/fchem-elements/tests/phase_tpd.rs`, `crates/fchem-admit/tests/phase_tpd_kver.rs`, `annex/fchem-rung-meso/tests/phase_tpd.rs`, `xtask/tests/det_lints.rs` | 25/25 PASS (2+2+11+10), 0 fail, 0 ignored | `rch-worker` `j-30158497307956580`, `j-30158497307956698`, `j-30158497307956983` |
| `FW-72.06` | `fc-bd-001-fw-72-9n6q8.6` | Symmetric/asymmetric Flory-Huggins metastable binodal catches (`chi=1.5`, `chi=2.5 @ 0.18`, `N=100, chi=0.80 @ 0.01/0.05/0.15/0.45`, ternary `4 ln 2`), forged-witness `K-VER` rejection, critical-point budget refusal (`BoundUnproven`) | `annex/fchem-rung-meso/tests/phase_tpd.rs`, `crates/fchem-admit/tests/phase_tpd_kver.rs`, `crates/fchem-elements/tests/phase_tpd.rs` | 15/15 PASS (11+2+2), 0 fail, 0 ignored | `rch-worker` `j-30158497307956983`, `j-30158497307956580` |
| `FW-72.07` | `fc-bd-001-fw-72-9n6q8.7` | Truncated Chen-Lyons rough-path exposure-history signatures (`crates/fchem-specimen/src/history/signature.rs`) | `crates/fchem-specimen/tests/exposure_signature.rs`, `crates/fchem-specimen/tests/exposure_history.rs` | 7/7 PASS, 0 fail, 0 ignored | `rch-worker` `j-30158497307955030` |
| `FW-72.08` | `fc-bd-001-fw-72-9n6q8.8` | Chen-identity, time-reparameterization invariance & reversed-history separation tests | `crates/fchem-specimen/tests/exposure_signature.rs` | 4/4 PASS, 0 fail, 0 ignored | `rch-worker` `j-30158497307955030` |
| `FW-72.09` | `fc-bd-001-fw-72-9n6q8.9` | Seeded Sliced Wasserstein-1 covariate-shift gate & cross-fitted MLMC control variates (`crates/fchem-claim/src/evidence_bridge/{shift_ot,multifidelity_cv}.rs`) | `crates/fchem-claim/tests/shift_and_mlmc.rs` | 3/3 PASS, 0 fail, 0 ignored | `rch-worker` `j-30158497307955278` |
| `FW-72.10` | `fc-bd-001-fw-72-9n6q8.10` | Exact 1D-EMD, cluster-pseudoreplication, out-of-regime shift refusal & MLMC variance-reduction tests | `crates/fchem-claim/tests/shift_and_mlmc.rs` | 3/3 PASS, 0 fail, 0 ignored | `rch-worker` `j-30158497307955278` |
| `FW-72.11` | `fc-bd-001-fw-72-9n6q8.11` | Galaxy-Brain transparency cards (Levels 0–3), Unified Artifact Graph (`crates/fchem-claim/src/passport/`), and Helly/Čech 1-cocycle conflict certificates (`crates/fchem-admit/src/enclosure/cech_conflict.rs`) | `crates/fchem-claim/tests/galaxy_brain_graph.rs`, `crates/fchem-admit/tests/cech_conflict.rs` | 4/4 PASS, 0 fail, 0 ignored | `rch-worker` `j-30158497307955278`, `rch-worker` `j-30158497307956580` |
| `FW-72.12` | `fc-bd-001-fw-72-9n6q8.12` | Golden-render, Artifact-Graph integrity, and Helly/Čech 1-cocycle conflict certificate tests | `crates/fchem-claim/tests/galaxy_brain_graph.rs`, `crates/fchem-admit/tests/cech_conflict.rs` | 4/4 PASS, 0 fail, 0 ignored | `rch-worker` `j-30158497307955278`, `rch-worker` `j-30158497307956580` |

## Composition-Compatibility Matrix Verification (`FW-72.13`)

Every composed pair across the six `FW-72` engines adheres to the Composition Compatibility Matrix with zero unreconciled tensions and strict epistemic separation:

1. **Exact Rational Algebra (`FW-72.03` CRNT + `FW-72.07` Chen-Lyons Signatures + `FW-72.11` Helly/Čech Conflict):** Pure `Rational` / `RationalInterval` arithmetic with overflow-checked `i128` caps (`FCHEM-NUM-OVERFLOW`) and deterministic canonical ordering; no floating-point nondeterminism leaks across crate boundaries.
2. **Outward-Rounded Interval Physics (`FW-72.05` Michelsen TPD) + Tiny-TCB Admission (`fchem-admit/src/phase_tpd.rs`):** Untrusted branch-and-bound solver lives outside the TCB in `annex/fchem-rung-meso`; `fchem-admit::phase_tpd::verify_phase_tpd_witness` re-evaluates `model.tangent_plane_distance(feed, trial)` in 47 LOC without touching pinned `fchem-admit/src/enclosure.rs` (`formal/rust_source_pins.toml` 14/14 intact). Budget exhaustion returns `RefusalCode::BoundUnproven`, never `CertifiedGloballyStable`.
3. **Distribution Shift & Multi-Fidelity Estimation (`FW-72.09` Sliced W1 + Cross-Fit MLMC) + Claim Epistemics (`fchem-claim`):** All MLMC outputs remain strictly `Estimated` (never promoted to `Verified` or `Validated`); cross-fitting respects cluster boundaries to prevent pseudoreplication, and Sliced W1 uses seeded deterministic projections refusing out-of-regime queries cleanly.
4. **Transparency Cards & Artifact Graph (`FW-72.11`) + Fault Injection (`FW-72.01` LDFI/HDD):** Deterministic BLAKE3 content-addressed graph edges compose directly with provenance-semiring audit trails; neither mutates measured evidence or weakens denial gates.

## What Green Does Not Prove

- `FW-72` closes the software, exact-algebra, interval-enclosure, and synthetic/analytical verification foundations for these six engines at M0; it does **not** grant `Validated(regime)` on real laboratory mixtures or experimental durability lifetimes (which still require independent anchored measurements through the deny-all admission verifier per §6.0).
