# G-ID-70 — Estimand, ProtocolTransfer, and Comparability Check Gate Record

- **Gate ID:** `G-ID-70` (plan §8.1, §8.7, §50.0, §50.1; **INV-ID-04**, **INV-ID-06**, **OPEN-ID-01**, **PD-176**)
- **Decision Record:** **ADR-073** (App. J; COVERAGE_CLOSURE row ADR-073), whose sibling arms are owned by:
  - **BD-452**: joint uncertainty source graph and `fs-qty` unit-sensitivity budget compiler in `fchem-claim::budget` (`G-CLM-73`);
  - **BD-453**: target-scoped `MeasurementModel` with typed components (`σ_r`, `σ_L`, `u_cal`) and `ReferenceScope` (`SameLab` / `CrossLab`) in `fchem-specimen` (`G-ID-04`).
- **Owning Crate & Bead:** `fchem-registry` (`BD-454`; `BD-454.09` gate record; `BD-454.10` close-out)
- **Candidate Revision:** `55cc5477a5b3e0f0c6465c4247fc5a5e37f41d15`
- **Verified Execution-Input Digest:** `b3:60786a1495518fdfb3836b0baeb0a947d508b9ac43059ec86aa6d995a18d6523`
- **Date:** `2026-12-11`
- **Outcome:** `PASS` (candidate-bound to `55cc5477a5b3e0f0c6465c4247fc5a5e37f41d15` and execution-input digest `b3:60786a1495518fdfb3836b0baeb0a947d508b9ac43059ec86aa6d995a18d6523`; any record bound to another revision, a superseded dependency, a mismatched input identity, or a missing artefact is stale and leaves `G-ID-70` `PENDING` per §50.0 & §49.3 rule 2)
- **Fallback if Any Arm Is Red (§8.1, §50.1):** Gate stays red; no cross-protocol pooling (§8.1).
- **Ledger Ingestion (D1P-025):** ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)
- **Machine-Readable Record (`BD-063` form):** `docs/delivery/BD-454/gate_evidence.json` (`b3:4d1b16c2b27ac2e359be45c70db5d749b5470318703f48f6edba620d8d4ee274`)
- **E2E `J-A-01` (`J0-touch`) Identity Tg Estimand Log (`BD-454.08`):** `docs/delivery/BD-454/e2e_j0_touch_identity.jsonl` (`b3:76ef99cdb9adc5a3510236284e9efb9d2fe9d53cb9f193020ec88d3faeff8b57`, job `j-30148345230000193`; `ProtocolCard` digest carriage verified at `BD-142`)
- **RH-13 Clippy Verification:** `cargo clippy --workspace --all-targets -- -D warnings` PASS (`j-30148345230000191`, `vmi1152480`, exit 0)
- **Single-Revision Crate Verification:** `cargo test -p fchem-registry` PASS (`22` suites/doctests, `89` passed, `0` failed, `0` ignored; `j-30148345230000193`, `vmi1152480`)

## `last_run` Receipt (§50.0)

| Field | Value |
|---|---|
| `commit` | `55cc5477a5b3e0f0c6465c4247fc5a5e37f41d15` |
| `date` | `2026-12-11` |
| `gate_rev` | `55cc5477a5b3e0f0c6465c4247fc5a5e37f41d15` |
| `execution_input_digest` | `b3:60786a1495518fdfb3836b0baeb0a947d508b9ac43059ec86aa6d995a18d6523` |
| `contract_blake3` | `b3:9ece9c677ff084e856244f1d879e1af35d5fb2c3f10e56901a41d737d6a701ae` (`crates/fchem-registry/CONTRACT.md`) |
| `scope` | `fchem-registry::estimand first-class Estimand, ProtocolTransfer, canonical estimand_digest, comparable, FCHEM-ID-SOURCE-AMBIGUOUS, FCHEM-ID-JOINT-SUPPORT, G-ID-70 arms (BD-454; ADR-073)` |
| `run_env` | `rch Linux x86_64 vmi1152480 (nightly-2026-08-31; RULE 1.1 <=16 GiB <=8 cores <=3600s)` |
| `outcome` | `PASS` |

## Two-Direction Arms (CGR-06; §48.2; §50.1)

| Arm | Child | Planted (`FAIL`) | Honest (`PASS`) | Test Artefact & BLAKE3 Digest |
|---|---|---|---|---|
| `G-ID-70 relabelled convention` (`PD-176`) | `BD-454.07` | `g_id_70_relabelled_convention_planted_pd176_fails`: DSC half-step midpoint relabelled as extrapolated onset without a transfer accepted as `Same` (caught by shared gate predicate; fails `FCHEM-ID-ESTIMAND-MISMATCH` check) | `g_id_70_relabelled_convention_honest_refuses_estimand_mismatch`: honest `comparable` returns `Incomparable(FCHEM-ID-ESTIMAND-MISMATCH)` | `crates/fchem-registry/tests/g_id_70.rs` (`b3:33c9a7433c950eb9146b10c4695eef3b17bd4fe3548d00026e6025dcbf5a9f17`) |
| `G-ID-70 software revision` | `BD-454.07` | `g_id_70_software_revision_without_transfer_refuses`: instrument software revision (`impl:ta-q2000-sw-v1` vs `sw-v2`) without a registered transfer refuses `FCHEM-ID-ESTIMAND-MISMATCH` | `g_id_70_software_revision_honest_with_registered_transfer_pools`: registered in-domain `ProtocolTransfer` pools via `TransferRequired` carrying `uncertainty = xfer:ta-q2000-sw-v1-v2:u_cal` | `crates/fchem-registry/tests/g_id_70.rs` (`b3:33c9a7433c950eb9146b10c4695eef3b17bd4fe3548d00026e6025dcbf5a9f17`) |
| `G-ID-70 uncalibrated axis` | `BD-454.07` | `g_id_70_uncalibrated_axis_planted_same_code_equiv_fails`: identical extraction code (`impl:extract-v3`) on an uncalibrated axis wrongly treated as `Same` (caught by shared gate predicate) | `g_id_70_uncalibrated_axis_honest_is_incomparable`: honest `comparable` returns `Incomparable(FCHEM-ID-ESTIMAND-MISMATCH)` for both `(calibrated, uncalibrated)` and `(uncalibrated, uncalibrated)`, even if a transfer is registered | `crates/fchem-registry/tests/g_id_70.rs` (`b3:33c9a7433c950eb9146b10c4695eef3b17bd4fe3548d00026e6025dcbf5a9f17`) |
