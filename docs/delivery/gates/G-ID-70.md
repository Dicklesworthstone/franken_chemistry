# G-ID-70 — Estimand, ProtocolTransfer, and Comparability Check Gate Record

- **Gate ID:** `G-ID-70` (plan §8.1, §8.7, §50.0, §50.1; **INV-ID-04**, **INV-ID-06**, **OPEN-ID-01**, **PD-176**)
- **Decision Record:** **ADR-073** (App. J; COVERAGE_CLOSURE row ADR-073), whose sibling arms are owned by:
  - **BD-452**: joint uncertainty source graph and `fs-qty` unit-sensitivity budget compiler in `fchem-claim::budget` (`G-CLM-73`);
  - **BD-453**: target-scoped `MeasurementModel` with typed components (`σ_r`, `σ_L`, `u_cal`) and `ReferenceScope` (`SameLab` / `CrossLab`) in `fchem-specimen` (`G-ID-04`).
- **Owning Crate & Bead:** `fchem-registry` (`BD-454`; `BD-454.09` gate record; `BD-454.10` close-out)
- **Candidate Revision:** `060082bc623bf8e4ecc9c91178aa1cd0487a97a0`
- **Verified Execution-Input Digest:** `b3:dc2dc5df0fa449ffafbcd10f089e5e9360c0d369bf09ecffc658475e1e4814aa`
- **Date:** `2026-12-11`
- **Outcome:** `PASS` (candidate-bound to `060082bc623bf8e4ecc9c91178aa1cd0487a97a0` and execution-input digest `b3:dc2dc5df0fa449ffafbcd10f089e5e9360c0d369bf09ecffc658475e1e4814aa`; any record bound to another revision, a superseded dependency, a mismatched input identity, or a missing artefact is stale and leaves `G-ID-70` `PENDING` per §50.0 & §49.3 rule 2)
- **Fallback if Any Arm Is Red (§8.1, §50.1):** Gate stays red; no cross-protocol pooling (§8.1).
- **Ledger Ingestion (D1P-025):** ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)
- **Machine-Readable Record (`BD-063` form):** `docs/delivery/BD-454/gate_evidence.json` (`b3:0f5c62dec059a368ce8a6ca3bbed1de53b0c167b159576345886141c9f51e477`)
- **E2E `J-A-01` (`J0-touch`) Identity Tg Estimand Log (`BD-454.08`):** `docs/delivery/BD-454/e2e_j0_touch_identity.jsonl` (`b3:8b50131f6d184f78e3b739323b0b7d3536703010826986dfdadaa0e5452883f4`, job `j-30148345230000177`; `ProtocolCard` digest carriage verified at `BD-142`)
- **RH-13 Clippy Verification:** `cargo clippy --workspace --all-targets -- -D warnings` PASS (`j-30148345230000173`, `hz3`, exit 0)
- **Single-Revision Crate Verification:** `cargo test -p fchem-registry` PASS (`22` suites/doctests, `89` passed, `0` failed, `0` ignored; `j-30148345230000177`, `hz3`)

## `last_run` Receipt (§50.0)

| Field | Value |
|---|---|
| `commit` | `060082bc623bf8e4ecc9c91178aa1cd0487a97a0` |
| `date` | `2026-12-11` |
| `gate_rev` | `060082bc623bf8e4ecc9c91178aa1cd0487a97a0` |
| `execution_input_digest` | `b3:dc2dc5df0fa449ffafbcd10f089e5e9360c0d369bf09ecffc658475e1e4814aa` |
| `contract_blake3` | `b3:e7a3526756e41c49b6a6e7144d3e8dfccd76f215411fbf9ca20c53fe7aa9b3f6` (`crates/fchem-registry/CONTRACT.md`) |
| `scope` | `fchem-registry::estimand first-class Estimand, ProtocolTransfer, canonical estimand_digest, comparable, FCHEM-ID-SOURCE-AMBIGUOUS, FCHEM-ID-JOINT-SUPPORT, G-ID-70 arms (BD-454; ADR-073)` |
| `run_env` | `rch Linux x86_64 hz3 (nightly-2026-08-31; RULE 1.1 <=16 GiB <=8 cores <=3600s)` |
| `outcome` | `PASS` |

## Two-Direction Arms (CGR-06; §48.2; §50.1)

| Arm | Child | Planted (`FAIL`) | Honest (`PASS`) | Test Artefact & BLAKE3 Digest |
|---|---|---|---|---|
| `G-ID-70 relabelled convention` (`PD-176`) | `BD-454.07` | `g_id_70_relabelled_convention_planted_pd176_fails`: DSC half-step midpoint relabelled as extrapolated onset without a transfer accepted as `Same` (caught by shared gate predicate; fails `FCHEM-ID-ESTIMAND-MISMATCH` check) | `g_id_70_relabelled_convention_honest_refuses_estimand_mismatch`: honest `comparable` returns `Incomparable(FCHEM-ID-ESTIMAND-MISMATCH)` | `crates/fchem-registry/tests/g_id_70.rs` (`b3:f3a6b9c420a87b82979961a96d4dd77e051d0b8a63ba8b00beccb67976a0bc41`) |
| `G-ID-70 software revision` | `BD-454.07` | `g_id_70_software_revision_without_transfer_refuses`: instrument software revision (`impl:ta-q2000-sw-v1` vs `sw-v2`) without a registered transfer refuses `FCHEM-ID-ESTIMAND-MISMATCH` | `g_id_70_software_revision_honest_with_registered_transfer_pools`: registered in-domain `ProtocolTransfer` pools via `TransferRequired` carrying `uncertainty = xfer:ta-q2000-sw-v1-v2:u_cal` | `crates/fchem-registry/tests/g_id_70.rs` (`b3:f3a6b9c420a87b82979961a96d4dd77e051d0b8a63ba8b00beccb67976a0bc41`) |
| `G-ID-70 uncalibrated axis` | `BD-454.07` | `g_id_70_uncalibrated_axis_planted_same_code_equiv_fails`: identical extraction code (`impl:extract-v3`) on an uncalibrated axis wrongly treated as `Same` (caught by shared gate predicate) | `g_id_70_uncalibrated_axis_honest_is_incomparable`: honest `comparable` returns `Incomparable(FCHEM-ID-ESTIMAND-MISMATCH)` for both `(calibrated, uncalibrated)` and `(uncalibrated, uncalibrated)`, even if a transfer is registered | `crates/fchem-registry/tests/g_id_70.rs` (`b3:f3a6b9c420a87b82979961a96d4dd77e051d0b8a63ba8b00beccb67976a0bc41`) |
