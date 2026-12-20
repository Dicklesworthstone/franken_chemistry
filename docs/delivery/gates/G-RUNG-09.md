# G-RUNG-09 — Slot-Registry Lint Mandatory-Semantics Extension Gate Record

- **Gate ID:** `G-RUNG-09` (extended by `BD-350.01` / `BD-350.03`; plan §12.2, §12.4, §12.7, §50.0, §50.2; **INV-RUNG-01**, **INV-RUNG-50**)
- **Owning Crate & Bead:** `xtask check-slots` (conformance owner `fchem-claim`, `BD-350.01` & `BD-350.09`; `WP-10`, M1)
- **Candidate Revision:** `df6094a3c2bff1f6b6ffd9505eb6296de721a8eb`
- **Source comparison:** The run used a clone at the named revision. Every registered execution input equals the file at `df6094a3c2bff1f6b6ffd9505eb6296de721a8eb` byte for byte.
- **Verified Execution-Input Digest:** `b3:9b74eba7ef54ead70cee7a1c96ac098e529a94d7db5fbf93d77cff21eddc540a`
- **Date:** `2026-12-20`
- **Outcome:** `PASS` (candidate-bound to `df6094a3c2bff1f6b6ffd9505eb6296de721a8eb` and execution-input digest `b3:9b74eba7ef54ead70cee7a1c96ac098e529a94d7db5fbf93d77cff21eddc540a`; any record bound to another revision, a superseded dependency, a mismatched input identity, or a missing artefact is stale and leaves the gate `PENDING` per §50.0)
- **New Lint Rules Enforced:**
  - `G-RUNG-09/missing-semantics` (`BD-350.01`): every registered `[[slot]]` in `slots.toml` must carry a valid §12.2 `SlotSemantics` (`mechanical`, `diffusion`, `source`, `tensor`, or `scalar`); omitting or mangling `semantics` fails `xtask check-slots` (exit `1`) and blocks merge.
  - `G-RUNG-09/incompatible-admission` (`BD-350.03`): an `[[admission]]` offering unequal `offered_semantics` without a matching registered §12.3 conversion row in `crates/fchem-claim/data/slot_conversions.toml` fails `xtask check-slots` (exit `1`).
- **Scheduled ledger handoff:** To be ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait).
- **Machine-Readable Record (`BD-063` form):** `docs/delivery/BD-350/gate_evidence.json` (`b3:4426f88d189c5168d7f1d599df3a5cb2c984f0418f1e0107dcbce59d3c7cdd65`)
- **Gate tests:** rch run finished 2026-12-20T07:53:46Z passed the `fchem-claim` arms and rch run finished 2026-12-20T07:55:21Z passed `xtask/tests/check_slots.rs`. The tests of the records themselves run after this file is written.

## `last_run` Receipt (§50.0)

| Field | Value |
|---|---|
| `commit` | `df6094a3c2bff1f6b6ffd9505eb6296de721a8eb` |
| `date` | `2026-12-20` |
| `gate_rev` | `df6094a3c2bff1f6b6ffd9505eb6296de721a8eb` |
| `execution_input_digest` | `b3:9b74eba7ef54ead70cee7a1c96ac098e529a94d7db5fbf93d77cff21eddc540a` |
| `contract_blake3` | `b3:a6da6f349b4d9d9b687cb06d6ac7e93dca726df17a1fcfdef9ceedbbb4314753` (`crates/fchem-claim/CONTRACT.md`) |
| `scope` | `xtask check-slots G-RUNG-09/missing-semantics and G-RUNG-09/incompatible-admission lint extension` |
| `run_env` | an rch worker, Linux x86_64, nightly-2026-08-31, RULE 1.1 cooperative limits |
| `outcome` | `PASS` |

## Two-Direction Extension Arm (CGR-06; §48.2; §50.2)

| Arm | Child | Planted (`FAIL`) | Honest (`PASS`) | Test Artefact & BLAKE3 Digest |
|---|---|---|---|---|
| `G-RUNG-53 G-RUNG-09 extension` | `BD-350.01` | `bd_350_01_planted_slot_spec_without_semantics_fails`: `SlotSpec` without `semantics` fails `G-RUNG-09/missing-semantics` (exit `1`, prints offending `SlotId`) | `bd_350_01_honest_all_slots_carry_semantics_passes`: all four §12.2 variants (`Mechanical`, `Diffusion`, `Source`, `Scalar`) pass `G-RUNG-09` (exit `0`); `bd_350_01_property_random_registries_fail_iff_missing_semantics` confirms 1,000 seeded random registries fail iff semantics are stripped (`seed=13633803451768377873`) | `xtask/tests/check_slots.rs` (`b3:3f64e7e6f78a2ab185b881193f9540c5278ffad07cc754cff0e05a83c05ce2eb`) |
