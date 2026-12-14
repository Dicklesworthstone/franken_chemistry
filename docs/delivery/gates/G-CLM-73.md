# G-CLM-73 — Joint Uncertainty Source Graph and Budget Compiler Gate Record

- **Gate ID:** `G-CLM-73` (plan §6.7, §6.9, §50.0, §50.2; **INV-CLM-73**)
- **Decision Record:** **ADR-073** (App. J; COVERAGE_CLOSURE row ADR-073), whose sibling arms are owned by:
  - **BD-453**: target-scoped `MeasurementModel` with typed components (`σ_r`, `σ_L`, `u_cal`) and `ReferenceScope` (`SameLab` / `CrossLab`) in `fchem-specimen` (`G-ID-04`);
  - **BD-454**: `Estimand` and registered `ProtocolTransfer` comparability in `fchem-registry` (`G-ID-70`).
- **Owning Crate & Bead:** `fchem-claim` (BD-452.11 gate record, BD-452.12 historical close-out)
- **Candidate Revision:** `dd4e6d2bee541030b61ec22acb12e636f8a6ac68`
- **Source comparison:** RCH ran from the dirty f0aefa8 checkout. All registered execution inputs, root crates, xtask, registries, journey data and root lock matched the named revision byte for byte. The annex, tracker and heating replay are outside these gates.
- **Verified Execution-Input Digest:** `b3:7dd91cacb80793b82649db4cb1872357fb698d3f5e74c48c4b7af0ae5b45e5bf`
- **Date:** `2026-12-14`
- **Outcome:** `PASS` (candidate-bound to `dd4e6d2bee541030b61ec22acb12e636f8a6ac68` and execution-input digest `b3:7dd91cacb80793b82649db4cb1872357fb698d3f5e74c48c4b7af0ae5b45e5bf`; any record bound to another revision, a superseded dependency, a mismatched input identity, or a missing artefact is stale and leaves `G-CLM-73` `PENDING` per §50.0 & §49.3 rule 2)
- **Fallback if Any Arm Is Red (§6.7, §50.2):** Gate stays red; budgets use the conservative sum over unknown dependence (`Σ |s_i| * u_i`).
- **Scheduled ledger handoff:** To be ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait).
- **Machine-Readable Record (`BD-063` form):** `docs/delivery/BD-452/gate_evidence.json` (`b3:9a81d7abcea3a44a076b18d5ee2080e2b055f41aaa835e52054a7ef7a8fdad93`)
- **E2E `J-A-01` Ingredient Budget Log (`BD-452.10`):** `docs/delivery/BD-452/e2e_j0_touch_budget_dd4e6d2.jsonl` (`b3:e2c180237af5984826db6a0dcce4a85da0d423ed7096f94d4d5f697656c943c8`, j-30152259505491566, synthetic known answer evaluated and real anchor indeterminate)
- **RH-13 Clippy Verification:** cargo clippy --workspace --all-targets --locked -j 1 -- -D warnings passed (j-30152259505491481, vmi1264463).
- **Gate tests:** j-30152259505491566 passed all 57 producer tests across 13 targets, including all 16 check_slots tests and the live registry. The two tests of the resulting records run separately.

## `last_run` Receipt (§50.0)

| Field | Value |
|---|---|
| `commit` | `dd4e6d2bee541030b61ec22acb12e636f8a6ac68` |
| `date` | `2026-12-14` |
| `gate_rev` | `dd4e6d2bee541030b61ec22acb12e636f8a6ac68` |
| `execution_input_digest` | `b3:7dd91cacb80793b82649db4cb1872357fb698d3f5e74c48c4b7af0ae5b45e5bf` |
| `contract_blake3` | `b3:c6314ebb86dc615539d74ad3b29a3bf785ca5d985a4548c8a8d569da3869587f` (`crates/fchem-claim/CONTRACT.md`) |
| `scope` | `fchem-claim::budget joint uncertainty source graph, fs-qty unit-sensitivity checks, PD-173/PD-174 arms, GR-0/GR-3/IR-2 consumer wiring (G-CLM-73; ADR-073; INV-CLM-73)` |
| `run_env` | rch Linux x86_64 vmi1264463, nightly-2026-08-31, RULE 1.1 cooperative limits |
| `outcome` | `PASS` |

## Two-Direction Arms (CGR-06; §48.2; §50.2)

| Arm | Child | Planted (`FAIL`) | Honest (`PASS`) | Test Artefact & BLAKE3 Digest |
|---|---|---|---|---|
| `G-CLM-73 shared anchor` | `BD-452.07` | `g_clm_73_shared_anchor_planted_anchor_as_independent_fails`: drops shared anchor edge (`SD = 10.012492 K`, fails `0.71 K` shared-anchor check) | `g_clm_73_shared_anchor_honest_cancels_to_0_71_k`: shared `10 K` anchor cancels analytically (`SD = 0.707107 K`) | `crates/fchem-claim/tests/g_clm_73_cancellation.rs` (`b3:6e193f3283aaacc19b637832c2771dc2c9b171d745c3fa758f5273b9d574e1f9`) |
| `G-CLM-73 independent anchors` | `BD-452.07` | `g_clm_73_independent_anchors_planted_cancelled_fails`: conflates two independent `10 K` anchors (`SD = 0.707107 K`, fails `14.16 K` check) | `g_clm_73_independent_anchors_honest_stays_14_16_k`: two independent `10 K` anchors do not cancel (`SD = 14.159802 K`) | `crates/fchem-claim/tests/g_clm_73_cancellation.rs` (`b3:6e193f3283aaacc19b637832c2771dc2c9b171d745c3fa758f5273b9d574e1f9`) |
| `G-CLM-73 covariance deletion` (`PD-173`) | `BD-452.08` | `g_clm_73_pd173_planted_deletion_narrows_fixed_and_1000_seeded_fails`: independence-assuming variant narrows fixed `ρ = -0.5` graph (`3.464102 -> 2.828427` vs honest `4.000000`) and narrows seeded case 0 (`seed=13638342265293312000`, `30.876947 -> 14.145081`) | `g_clm_73_pd173_honest_deletion_never_narrows_fixed_and_1000_seeded_passes`: fixed deletion widens `3.464102 -> 4.000000`; `0` narrowings across `1,000` seeded graphs (`1,123` block deletions, `seed=13638342265293377536`) | `crates/fchem-claim/tests/g_clm_73_pd173.rs` (`b3:f8925920711b0efa833b2d5d82e6e855ad40be4deb3e719c7b90a4b2565fad59`) |
| `G-CLM-73 double count` (`PD-174`) | `BD-452.09` | `g_clm_73_pd174_planted_readded_reference_noise_refuses`: fitted discrepancy `2.390837` re-adding contained reference noise `1.31` (naive `2.726206`) refuses `FCHEM-CLM-SOURCE-DOUBLE-COUNT` | `g_clm_73_pd174_honest_fitted_discrepancy_2_39_stands`: honest fitted discrepancy `2.390837` stands | `crates/fchem-claim/tests/g_clm_73_refusals.rs` (`b3:895b1f13bfd1f053f84e8241e04a8568ff8bfd9a210054ad1ddc245ec5ae6c63`) |
| `G-CLM-73 mis-scaling` | `BD-452.09` | `g_clm_73_mis_scaling_planted_wrong_unit_and_unmatched_rescale_refuse`: both wrong sensitivity unit (`Pa/K`) and unmatched unit rescale (`mK` source with `K/K` sensitivity) refuse `FCHEM-CLM-UNIT-SENSITIVITY` | `g_clm_73_mis_scaling_honest_matched_rescale_passes`: matched rescale (`2000 mK * 0.001 K/mK = 2.000000 K`) passes identically to `2.0 K` | `crates/fchem-claim/tests/g_clm_73_refusals.rs` (`b3:895b1f13bfd1f053f84e8241e04a8568ff8bfd9a210054ad1ddc245ec5ae6c63`) |
