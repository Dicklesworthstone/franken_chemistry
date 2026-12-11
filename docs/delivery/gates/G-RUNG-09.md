# G-RUNG-09 — Slot-Registry Lint Mandatory-Semantics Extension Gate Record

- **Gate ID:** `G-RUNG-09` (extended by `BD-350.01` / `BD-350.03`; plan §12.2, §12.4, §12.7, §50.0, §50.2; **INV-RUNG-01**, **INV-RUNG-50**)
- **Owning Crate & Bead:** `xtask check-slots` (conformance owner `fchem-claim`, `BD-350.01` & `BD-350.09`; `WP-10`, M1)
- **Candidate Revision:** `5a16ae2ef7169dbd9f0b8b91f2f82a59994676be`
- **Verified Execution-Input Digest:** `b3:0af2ee5322c81e4ff4cd776acb705639463a5a75420ad34c92433c2685455840`
- **Date:** `2026-12-11`
- **Outcome:** `PASS` (candidate-bound to `5a16ae2ef7169dbd9f0b8b91f2f82a59994676be` and execution-input digest `b3:0af2ee5322c81e4ff4cd776acb705639463a5a75420ad34c92433c2685455840`; any record bound to another revision, a superseded dependency, a mismatched input identity, or a missing artefact is stale and leaves the gate `PENDING` per §50.0)
- **New Lint Rules Enforced:**
  - `G-RUNG-09/missing-semantics` (`BD-350.01`): every registered `[[slot]]` in `slots.toml` must carry a valid §12.2 `SlotSemantics` (`mechanical`, `diffusion`, `source`, `tensor`, or `scalar`); omitting or mangling `semantics` fails `xtask check-slots` (exit `1`) and blocks merge.
  - `G-RUNG-09/incompatible-admission` (`BD-350.03`): an `[[admission]]` offering unequal `offered_semantics` without a matching registered §12.3 conversion row in `crates/fchem-claim/data/slot_conversions.toml` fails `xtask check-slots` (exit `1`).
- **Ledger Ingestion (D1P-025):** ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)
- **Machine-Readable Record (`BD-063` form):** `docs/delivery/BD-350/gate_evidence.json` (`b3:4e00276b84c58b710fd7b2c96b1d44837635c07557f6a9af112a1f26adf0a82c`)
- **Remote Test Verification:** `cargo test -p xtask --test check_slots` PASS (`16` passed, `0` failed, `0` ignored; `j-30148345230000376`) and `cargo xtask check-slots` PASS (`0` findings on workspace registry)

## `last_run` Receipt (§50.0)

| Field | Value |
|---|---|
| `commit` | `5a16ae2ef7169dbd9f0b8b91f2f82a59994676be` |
| `date` | `2026-12-11` |
| `gate_rev` | `5a16ae2ef7169dbd9f0b8b91f2f82a59994676be` |
| `execution_input_digest` | `b3:0af2ee5322c81e4ff4cd776acb705639463a5a75420ad34c92433c2685455840` |
| `contract_blake3` | `b3:c6314ebb86dc615539d74ad3b29a3bf785ca5d985a4548c8a8d569da3869587f` (`crates/fchem-claim/CONTRACT.md`) |
| `scope` | `xtask check-slots G-RUNG-09/missing-semantics and G-RUNG-09/incompatible-admission lint extension` |
| `run_env` | `rch Linux x86_64 vmi1152480 (nightly-2026-08-31; RULE 1.1 <=16 GiB <=8 cores <=3600s)` |
| `outcome` | `PASS` |

## Two-Direction Extension Arm (CGR-06; §48.2; §50.2)

| Arm | Child | Planted (`FAIL`) | Honest (`PASS`) | Test Artefact & BLAKE3 Digest |
|---|---|---|---|---|
| `G-RUNG-53 G-RUNG-09 extension` | `BD-350.01` | `bd_350_01_planted_slot_spec_without_semantics_fails`: `SlotSpec` without `semantics` fails `G-RUNG-09/missing-semantics` (exit `1`, prints offending `SlotId`) | `bd_350_01_honest_all_slots_carry_semantics_passes`: all four §12.2 variants (`Mechanical`, `Diffusion`, `Source`, `Scalar`) pass `G-RUNG-09` (exit `0`); `bd_350_01_property_random_registries_fail_iff_missing_semantics` confirms 1,000 seeded random registries fail iff semantics are stripped (`seed=13633803451768377873`) | `xtask/tests/check_slots.rs` (`b3:63a736d1bfd898bcaf9bcb92001583d61136060e4f0750d677d66730538fdcbd`) |
