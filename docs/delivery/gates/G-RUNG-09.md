# G-RUNG-09 — Slot-Registry Lint Mandatory-Semantics Extension Gate Record

- **Gate ID:** `G-RUNG-09` (extended by `BD-350.01` / `BD-350.03`; plan §12.2, §12.4, §12.7, §50.0, §50.2; **INV-RUNG-01**, **INV-RUNG-50**)
- **Owning Crate & Bead:** `xtask check-slots` (conformance owner `fchem-claim`, `BD-350.01` & `BD-350.09`; `WP-10`, M1)
- **Candidate Revision:** `dd4e6d2bee541030b61ec22acb12e636f8a6ac68`
- **Source comparison:** RCH ran from the dirty f0aefa8 checkout. All registered execution inputs, root crates, xtask, registries, journey data and root lock matched the named revision byte for byte. The annex, tracker and heating replay are outside these gates.
- **Verified Execution-Input Digest:** `b3:43adb9728c5d5b0c1cf9586ff229f16ea417831db4eb768b305c9e40916180a0`
- **Date:** `2026-12-14`
- **Outcome:** `PASS` (candidate-bound to `dd4e6d2bee541030b61ec22acb12e636f8a6ac68` and execution-input digest `b3:43adb9728c5d5b0c1cf9586ff229f16ea417831db4eb768b305c9e40916180a0`; any record bound to another revision, a superseded dependency, a mismatched input identity, or a missing artefact is stale and leaves the gate `PENDING` per §50.0)
- **New Lint Rules Enforced:**
  - `G-RUNG-09/missing-semantics` (`BD-350.01`): every registered `[[slot]]` in `slots.toml` must carry a valid §12.2 `SlotSemantics` (`mechanical`, `diffusion`, `source`, `tensor`, or `scalar`); omitting or mangling `semantics` fails `xtask check-slots` (exit `1`) and blocks merge.
  - `G-RUNG-09/incompatible-admission` (`BD-350.03`): an `[[admission]]` offering unequal `offered_semantics` without a matching registered §12.3 conversion row in `crates/fchem-claim/data/slot_conversions.toml` fails `xtask check-slots` (exit `1`).
- **Scheduled ledger handoff:** To be ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait).
- **Machine-Readable Record (`BD-063` form):** `docs/delivery/BD-350/gate_evidence.json` (`b3:c0401bf21c2cba89bc16b65f464dc548abc6d88fca06372945358db79089aa16`)
- **Gate tests:** j-30152259505491566 passed all 57 producer tests across 13 targets, including all 16 check_slots tests and the live registry. The two tests of the resulting records run separately.

## `last_run` Receipt (§50.0)

| Field | Value |
|---|---|
| `commit` | `dd4e6d2bee541030b61ec22acb12e636f8a6ac68` |
| `date` | `2026-12-14` |
| `gate_rev` | `dd4e6d2bee541030b61ec22acb12e636f8a6ac68` |
| `execution_input_digest` | `b3:43adb9728c5d5b0c1cf9586ff229f16ea417831db4eb768b305c9e40916180a0` |
| `contract_blake3` | `b3:c6314ebb86dc615539d74ad3b29a3bf785ca5d985a4548c8a8d569da3869587f` (`crates/fchem-claim/CONTRACT.md`) |
| `scope` | `xtask check-slots G-RUNG-09/missing-semantics and G-RUNG-09/incompatible-admission lint extension` |
| `run_env` | rch Linux x86_64 vmi1264463, nightly-2026-08-31, RULE 1.1 cooperative limits |
| `outcome` | `PASS` |

## Two-Direction Extension Arm (CGR-06; §48.2; §50.2)

| Arm | Child | Planted (`FAIL`) | Honest (`PASS`) | Test Artefact & BLAKE3 Digest |
|---|---|---|---|---|
| `G-RUNG-53 G-RUNG-09 extension` | `BD-350.01` | `bd_350_01_planted_slot_spec_without_semantics_fails`: `SlotSpec` without `semantics` fails `G-RUNG-09/missing-semantics` (exit `1`, prints offending `SlotId`) | `bd_350_01_honest_all_slots_carry_semantics_passes`: all four §12.2 variants (`Mechanical`, `Diffusion`, `Source`, `Scalar`) pass `G-RUNG-09` (exit `0`); `bd_350_01_property_random_registries_fail_iff_missing_semantics` confirms 1,000 seeded random registries fail iff semantics are stripped (`seed=13633803451768377873`) | `xtask/tests/check_slots.rs` (`b3:3f64e7e6f78a2ab185b881193f9540c5278ffad07cc754cff0e05a83c05ce2eb`) |
