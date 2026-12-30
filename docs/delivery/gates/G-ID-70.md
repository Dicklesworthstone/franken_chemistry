# G-ID-70 — Estimand, ProtocolTransfer, and Comparability Check Gate Record

- **Gate ID:** `G-ID-70` (plan §8.1, §8.7, §50.0, §50.1; **INV-ID-04**, **INV-ID-06**, **OPEN-ID-01**, **PD-176**)
- **Decision Record:** **ADR-073** (App. J; COVERAGE_CLOSURE row ADR-073), whose sibling arms are owned by:
  - **BD-452**: joint uncertainty source graph and `fs-qty` unit-sensitivity budget compiler in `fchem-claim::budget` (`G-CLM-73`);
  - **BD-453**: target-scoped `MeasurementModel` with typed components (`σ_r`, `σ_L`, `u_cal`) and `ReferenceScope` (`SameLab` / `CrossLab`) in `fchem-specimen` (`G-ID-04`).
- **Owning Crate & Bead:** `fchem-registry` (`BD-454`; `BD-454.09` gate record; `BD-454.10` close-out)
- **Candidate Revision:** `7cf85cb3bd3c01a22d808f625a25a5c1cf8c5741`
- **Verified Execution-Input Digest:** `b3:ca89367132a1fd99649b6a041e8385f6addc1f71bd04556c35e2971b0941f4f2`
- **Date:** `2026-12-30`
- **Outcome:** `PASS` (candidate-bound to `7cf85cb3bd3c01a22d808f625a25a5c1cf8c5741` and execution-input digest `b3:ca89367132a1fd99649b6a041e8385f6addc1f71bd04556c35e2971b0941f4f2`; any record bound to another revision, a superseded dependency, a mismatched input identity, or a missing artefact is stale and leaves `G-ID-70` `PENDING` per §50.0 & §49.3 rule 2)
- **Fallback if Any Arm Is Red (§8.1, §50.1):** Gate stays red; no cross-protocol pooling (§8.1).
- **Ledger Ingestion (D1P-025):** ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)
- **Machine-Readable Record (`BD-063` form):** `docs/delivery/BD-454/gate_evidence.json` (`b3:97e3f695d17d599fbd619098dce210a2e9e2ac90eab005bc955a295c3c55840d`)
- **E2E `J-A-01` (`J0-touch`) Identity Tg Estimand Log (`BD-454.08`):** `docs/delivery/BD-454/e2e_j0_touch_identity_7cf85cb.jsonl` (`b3:c8aba65f16ea377adc0fa2bcc7dd1c2129936340dc0e31084477edb1472d038a`, from the crate run below; `ProtocolCard` digest carriage verified at `BD-142`)
- **RH-13 Clippy Verification:** `cargo clippy --workspace --all-targets -- -D warnings` at `7cf85cb` on an rch worker, 2026-12-29: exit 0, no warnings
- **Single-Revision Crate Verification:** `cargo test -p fchem-registry` at `7cf85cb` on an rch worker: 22 suites and doctests, 91 passed, 1 failed, 0 ignored. The failure is `bd_454_09_gate_record_schema_and_stale_binding_check`, which read the record of 2026-12-11 and found it stale. Lines of the run: `docs/delivery/BD-454/log_7cf85cb.jsonl` (`b3:8a8f527641d76f54cd3764d470ad336e631d978c77f057500fff852c9027174c`)

## `last_run` Receipt (§50.0)

| Field | Value |
|---|---|
| `commit` | `7cf85cb3bd3c01a22d808f625a25a5c1cf8c5741` |
| `date` | `2026-12-30` |
| `gate_rev` | `7cf85cb3bd3c01a22d808f625a25a5c1cf8c5741` |
| `execution_input_digest` | `b3:ca89367132a1fd99649b6a041e8385f6addc1f71bd04556c35e2971b0941f4f2` |
| `contract_blake3` | `b3:9ece9c677ff084e856244f1d879e1af35d5fb2c3f10e56901a41d737d6a701ae` (`crates/fchem-registry/CONTRACT.md`) |
| `scope` | `fchem-registry::estimand first-class Estimand, ProtocolTransfer, canonical estimand_digest, comparable, FCHEM-ID-SOURCE-AMBIGUOUS, FCHEM-ID-JOINT-SUPPORT, G-ID-70 arms (BD-454; ADR-073)` |
| `run_env` | `rch worker, Linux x86_64 (nightly-2026-08-31; RULE 1.1 <=16 GiB <=8 cores <=3600s)` |
| `outcome` | `PASS` |

## Two-Direction Arms (CGR-06; §48.2; §50.1)

| Arm | Child | Planted (`FAIL`) | Honest (`PASS`) | Test Artefact & BLAKE3 Digest |
|---|---|---|---|---|
| `G-ID-70 relabelled convention` (`PD-176`) | `BD-454.07` | `g_id_70_relabelled_convention_planted_pd176_fails`: DSC half-step midpoint relabelled as extrapolated onset without a transfer accepted as `Same` (caught by shared gate predicate; fails `FCHEM-ID-ESTIMAND-MISMATCH` check) | `g_id_70_relabelled_convention_honest_refuses_estimand_mismatch`: honest `comparable` returns `Incomparable(FCHEM-ID-ESTIMAND-MISMATCH)` | `crates/fchem-registry/tests/g_id_70.rs` (`b3:33c9a7433c950eb9146b10c4695eef3b17bd4fe3548d00026e6025dcbf5a9f17`) |
| `G-ID-70 software revision` | `BD-454.07` | `g_id_70_software_revision_without_transfer_refuses`: instrument software revision (`impl:ta-q2000-sw-v1` vs `sw-v2`) without a registered transfer refuses `FCHEM-ID-ESTIMAND-MISMATCH` | `g_id_70_software_revision_honest_with_registered_transfer_pools`: registered in-domain `ProtocolTransfer` pools via `TransferRequired` carrying `uncertainty = xfer:ta-q2000-sw-v1-v2:u_cal` | `crates/fchem-registry/tests/g_id_70.rs` (`b3:33c9a7433c950eb9146b10c4695eef3b17bd4fe3548d00026e6025dcbf5a9f17`) |
| `G-ID-70 uncalibrated axis` | `BD-454.07` | `g_id_70_uncalibrated_axis_planted_same_code_equiv_fails`: identical extraction code (`impl:extract-v3`) on an uncalibrated axis wrongly treated as `Same` (caught by shared gate predicate) | `g_id_70_uncalibrated_axis_honest_is_incomparable`: honest `comparable` returns `Incomparable(FCHEM-ID-ESTIMAND-MISMATCH)` for both `(calibrated, uncalibrated)` and `(uncalibrated, uncalibrated)`, even if a transfer is registered | `crates/fchem-registry/tests/g_id_70.rs` (`b3:33c9a7433c950eb9146b10c4695eef3b17bd4fe3548d00026e6025dcbf5a9f17`) |
