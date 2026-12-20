# G-RUNG-53 — Slot Semantics and Registered-Conversion Table Gate Record

- **Gate ID:** `G-RUNG-53` (plan §12.2, §12.3, §12.7, §50.0, §50.2; **INV-RUNG-50**; **ADR-050**)
- **Owning Crate & Bead:** `fchem-claim` (`BD-350`; children `BD-350.01`–`BD-350.09`; `WP-10`, M1)
- **Candidate Revision:** `83ea7f32a195dd9889f1a4b64aa963cf8003fefb`
- **Source comparison:** The run used a clone at the named revision. Every registered execution input equals the file at `83ea7f32a195dd9889f1a4b64aa963cf8003fefb` byte for byte.
- **Verified Execution-Input Digest:** `b3:eb5eb234734ec82f10dd23e66f7319a534cfda340f0e842bf5113304be10fee2`
- **Date:** `2026-12-20`
- **Outcome:** `PASS` (candidate-bound to `83ea7f32a195dd9889f1a4b64aa963cf8003fefb` and execution-input digest `b3:eb5eb234734ec82f10dd23e66f7319a534cfda340f0e842bf5113304be10fee2`; any record bound to another revision, a superseded dependency, a mismatched input identity, or a missing artefact is stale and leaves `G-RUNG-53` `PENDING` per §50.0 & §49.3 rule 2)
- **Fallback if Any Arm Is Red (§12.7, §50.2):** Equal-unit substitution refuses `FCHEM-RUNG-SLOT-SEMANTICS`; gate stays red.
- **Scheduled ledger handoff:** To be ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait).
- **Machine-Readable Record (`BD-063` form):** `docs/delivery/BD-350/gate_evidence.json` (`b3:b58d11ca05c27d4875b791b6823f0c04fe02e31169940cee3183a656208459d0`)
- **Companion Lint Extension Record:** `docs/delivery/gates/G-RUNG-09.md`
- **Conversion Table Data File:** `crates/fchem-claim/data/slot_conversions.toml` (`b3:6ee4395d09495e3a46366de7238514057ba98855fbb443d00bb101853b47c75a`, 10 §12.3 rows, order-independent canonical digest `b3:711515d6d41e22ab5e6897f82bd33d590afecae9b220c26223a55725499c9015`)
- **GF-70 Fixture Data File:** `crates/fchem-claim/tests/fixtures/gf_70_constrained_film.toml` (`b3:f03b70c020feb50deea1c80be0b13332d8e0158bac06cb56dabb76ea737e1635`)
- **E2E `J-B-01` (`J0-network`) Log (`BD-350.08`):** `docs/delivery/BD-350/e2e_j0_network_slot_83ea7f3.jsonl` (`b3:c2466fc83d57b77a5f0edfa1c8be30904c98039c6fadb6ab7f96db6f52a36262`, validated by `xtask check-log`; `BD-116` hand-off recorded)
- **Consolidated §56.0 Verification Log:** `docs/delivery/BD-350/log_83ea7f3.jsonl` (`b3:ad9f95ccb74248cc31b467daf4948a15ec0f3e05059bb7d761ac93fe32231c7e`, 24 lines, validated by `xtask check-log`)
- **RH-13 Clippy Verification:** `cargo clippy --workspace --all-targets --locked -- -D warnings` passed (rch run finished 2026-12-20T06:10:10Z, an rch worker).
- **Gate tests:** rch run finished 2026-12-20T06:10:19Z passed the `fchem-claim` arms and rch run finished 2026-12-20T06:07:52Z passed `xtask/tests/check_slots.rs`. The tests of the records themselves run after this file is written.

## `last_run` Receipt (§50.0)

| Field | Value |
|---|---|
| `commit` | `83ea7f32a195dd9889f1a4b64aa963cf8003fefb` |
| `date` | `2026-12-20` |
| `gate_rev` | `83ea7f32a195dd9889f1a4b64aa963cf8003fefb` |
| `execution_input_digest` | `b3:eb5eb234734ec82f10dd23e66f7319a534cfda340f0e842bf5113304be10fee2` |
| `contract_blake3` | `b3:643c5d560082eacb4215d8c1be588c593816fe98f5ee26b536495888b9c0053c` (`crates/fchem-claim/CONTRACT.md`) |
| `scope` | `fchem-claim::slot mandatory SlotSemantics, §12.3 conversion table as data, admission fill rule, GF-56, GF-70, PD-156, PD-151, PD-411, and G-RUNG-09 lint extension` |
| `run_env` | an rch worker, Linux x86_64, nightly-2026-08-31, RULE 1.1 cooperative limits |
| `outcome` | `PASS` |

## Two-Direction Runtime Arms (CGR-06; §48.2; §50.2)

| Arm | Child | Planted (`FAIL`) | Honest (`PASS`) | Test Artefact & BLAKE3 Digest |
|---|---|---|---|---|
| `G-RUNG-53 GF-56 shear to Young` | `BD-350.04` | `gf_56_shear_to_young_missing_axis_and_anisotropic_refuse`: missing `ν`/`K` refuses `FCHEM-ID-MISSING-AXIS`; anisotropic & cellular cards refuse `FCHEM-RUNG-SLOT-SEMANTICS`; complex `G*(ω)` without bulk/`ν` refuses `FCHEM-ID-MISSING-AXIS` | `gf_56_shear_to_young_honest_incompressible_compressible_and_complex`: `E = 3G` only in incompressible limit; compressible card gives `E = 9KG/(3K+G)`; `E*(ω) = 9K*G*/(3K*+G*)` yields complex `ν*(ω)`; constant real `ν` flagged; 1,000-case property agrees to `1e-12` | `crates/fchem-claim/tests/g_rung_53_mechanical.rs` (`b3:edbca1a59aadb4e996a16847329b9fbc8d2fc78646671585a85cc4535d695dca`) |
| `G-RUNG-53 GF-56 plateau / melt` (`PD-156`) | `BD-350.04` | `gf_56_plateau_melt_planted_pd156_fails`: SR1b `G_N` plateau written directly to `GeneralizedMaxwell::e_inf` without conversion refuses `FCHEM-RUNG-SLOT-SEMANTICS`; melt plateau written as nonzero `e_inf` fails | `gf_56_plateau_melt_honest_melt_zero_and_above_gel_permanent_only`: uncrosslinked melt & below-gel keep `e_inf = 0`; above-gel carries `Permanent` part only while temporary entanglement routes to relaxing Prony branches | `crates/fchem-claim/tests/g_rung_53_mechanical.rs` (`b3:edbca1a59aadb4e996a16847329b9fbc8d2fc78646671585a85cc4535d695dca`) |
| `G-RUNG-53 GF-56 volume basis` | `BD-350.05` | `gf_56_volume_basis_unknown_j_scalar_stress_and_unknown_partial_vol_refuse`: unknown `J`, unknown `F`, scalar-`J` stress rescaling, and unknown partial specific volumes refuse | `gf_56_volume_basis_honest_densities_energy_and_frame_change`: `ρ = ρ₀/J`, `cᵢ = Cᵢ/J`, `ψ = Ψ/J` preserve mass and energy; 2-species partial-specific-volume frame changes (`Volume↔Mass↔Polymer↔Molar`); 1,000-case round-trip (`max_rel = 1.950e-16`) & `P:Ḟ = J·σ:D` (`max_rel = 7.737e-13`) | `crates/fchem-claim/tests/g_rung_53_volume_frame.rs` (`b3:816031e1cfcef5d427124fd19df085364a0980fe5e87c1681939d4d1238b0f8f`) |
| `G-RUNG-53 GF-70 tangent` (`PD-411`) | `BD-350.06` | `gf_70_tangent_planted_pd411_and_pure_shear_fail`: `PD-411` `J`-rescaled modulus (`0.125G₀` at `J=8`, `G₀/J` for all shears) & stress (`>16%` power mismatch) fail and refuse `FCHEM-RUNG-SLOT-SEMANTICS`; symmetric pure-shear modulus (`0.413239 MPa`) written to undrained simple-shear slot fails | `gf_70_tangent_honest_swollen_constrained_film_and_30deg_rotation`: full binary64 GF-50 root `J = 3.027930171992235` & App. E `R = 8.31446261815324`; `J=8` `0.5G₀`; constrained film `G₁₂ = G₃₁ = G₀/J`, `G₁₃ = G₀J`, `G₁₃ - G₃₁ = Π`; 30° rotated `G₁₃ = 0.579218 MPa`; central-FD cross-check; 1,000 random 3D rotations `< 1e-6` relative | `crates/fchem-claim/tests/g_rung_53_gf70_tangent.rs` (`b3:60be1995dc70774408ed05a22a443a479180e032c8590746e4d38c6f98c3af79`) |
| `G-RUNG-53 diffusion kind` (`PD-151`) | `BD-350.07` | `g_rung_53_diffusion_kind_planted_pd151_fails`: MSD self-`D` written to Fick slot at finite loading without `Γ` refuses `FCHEM-RUNG-DIFFUSION-KIND` (direct fill refuses `FCHEM-RUNG-SLOT-SEMANTICS`); spinodal `Γ ≤ 0` refuses `FCHEM-RUNG-SPINODAL-UNREGULARIZED`; scalar `w_sol` refuses `FCHEM-RUNG-SOURCE-UNRESOLVED`; unbooked change in any of the 6 reservoirs (`counterface` included) refuses `FCHEM-DUR-TRANSITION-UNDECLARED` | `g_rung_53_diffusion_kind_honest_dilute_and_finite_refusal`: dilute `D* → D_Fick` passes inside explicit bound with `+∞` unfitted discrepancy; 1,000 random finite-loading claims all refuse `FCHEM-RUNG-DIFFUSION-KIND`; closed 6-reservoir species-resolved inventory passes | `crates/fchem-claim/tests/g_rung_53_diffusion_source.rs` (`b3:2d9a141c29b999497f3e5da3ff7e38d75e3469bb058a2e712bc5baa1805d0a46`) |
