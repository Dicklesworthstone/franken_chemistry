# G-RUNG-53 — Slot Semantics and Registered-Conversion Table Gate Record

- **Gate ID:** `G-RUNG-53` (plan §12.2, §12.3, §12.7, §50.0, §50.2; **INV-RUNG-50**; **ADR-050**)
- **Owning Crate & Bead:** `fchem-claim` (`BD-350`; children `BD-350.01`–`BD-350.09`; `WP-10`, M1)
- **Candidate Revision:** `5a16ae2ef7169dbd9f0b8b91f2f82a59994676be`
- **Verified Execution-Input Digest:** `b3:0af2ee5322c81e4ff4cd776acb705639463a5a75420ad34c92433c2685455840`
- **Date:** `2026-12-11`
- **Outcome:** `PASS` (candidate-bound to `5a16ae2ef7169dbd9f0b8b91f2f82a59994676be` and execution-input digest `b3:0af2ee5322c81e4ff4cd776acb705639463a5a75420ad34c92433c2685455840`; any record bound to another revision, a superseded dependency, a mismatched input identity, or a missing artefact is stale and leaves `G-RUNG-53` `PENDING` per §50.0 & §49.3 rule 2)
- **Fallback if Any Arm Is Red (§12.7, §50.2):** Equal-unit substitution refuses `FCHEM-RUNG-SLOT-SEMANTICS`; gate stays red.
- **Ledger Ingestion (D1P-025):** ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)
- **Machine-Readable Record (`BD-063` form):** `docs/delivery/BD-350/gate_evidence.json` (`b3:4e00276b84c58b710fd7b2c96b1d44837635c07557f6a9af112a1f26adf0a82c`)
- **Companion Lint Extension Record:** `docs/delivery/gates/G-RUNG-09.md`
- **Conversion Table Data File:** `crates/fchem-claim/data/slot_conversions.toml` (`b3:6ee4395d09495e3a46366de7238514057ba98855fbb443d00bb101853b47c75a`, 10 §12.3 rows, order-independent canonical digest `b3:711515d6d41e22ab5e6897f82bd33d590afecae9b220c26223a55725499c9015`)
- **GF-70 Fixture Data File:** `crates/fchem-claim/tests/fixtures/gf_70_constrained_film.toml` (`b3:f03b70c020feb50deea1c80be0b13332d8e0158bac06cb56dabb76ea737e1635`)
- **E2E `J-B-01` (`J0-network`) Log (`BD-350.08`):** `docs/delivery/BD-350/e2e_j0_network_slot.jsonl` (`b3:ac4350d35f84a8f11add6e07eeb4d117471608a74a44ac2c2670d0d245d76cf3`, validated by `xtask check-log`; `BD-116` hand-off recorded)
- **Consolidated §56.0 Verification Log:** `docs/delivery/BD-350/log.jsonl` (`b3:aa155012884d3c5038b3de850242be64c10a976d59adc5c55a9c9b1c93444a48`, 24 lines, validated by `xtask check-log`)
- **RH-13 Clippy Verification:** `cargo clippy --workspace --all-targets -- -D warnings` PASS (`j-30148345230000425`, 162 crates, exit 0)
- **Remote Test Verification:** Full unfiltered `cargo test -p fchem-claim` PASS (`j-30148345230000442`, `vmi1227854`: `218` passed, `0` failed, `0` ignored, `0` filtered out — `126` unit + `68` integration across `21` binaries + `24` doctests, with live `FCHEM_BD350_REQUIRE_RECORD=1` and `FCHEM_BD452_REQUIRE_RECORD=1`), `cargo test -p xtask --test check_slots` PASS (`j-30148345230000376`, `16/16`), and downstream `cargo test -p fchem-admit -p fchem-vv` PASS (`j-30148345230000390`, `38/38`)

## `last_run` Receipt (§50.0)

| Field | Value |
|---|---|
| `commit` | `5a16ae2ef7169dbd9f0b8b91f2f82a59994676be` |
| `date` | `2026-12-11` |
| `gate_rev` | `5a16ae2ef7169dbd9f0b8b91f2f82a59994676be` |
| `execution_input_digest` | `b3:0af2ee5322c81e4ff4cd776acb705639463a5a75420ad34c92433c2685455840` |
| `contract_blake3` | `b3:c6314ebb86dc615539d74ad3b29a3bf785ca5d985a4548c8a8d569da3869587f` (`crates/fchem-claim/CONTRACT.md`) |
| `scope` | `fchem-claim::slot mandatory SlotSemantics, §12.3 conversion table as data, admission fill rule, GF-56, GF-70, PD-156, PD-151, PD-411, and G-RUNG-09 lint extension` |
| `run_env` | `rch Linux x86_64 vmi1227854 + vmi1152480 (nightly-2026-08-31; RULE 1.1 <=16 GiB <=8 cores <=3600s)` |
| `outcome` | `PASS` |

## Two-Direction Runtime Arms (CGR-06; §48.2; §50.2)

| Arm | Child | Planted (`FAIL`) | Honest (`PASS`) | Test Artefact & BLAKE3 Digest |
|---|---|---|---|---|
| `G-RUNG-53 GF-56 shear to Young` | `BD-350.04` | `gf_56_shear_to_young_missing_axis_and_anisotropic_refuse`: missing `ν`/`K` refuses `FCHEM-ID-MISSING-AXIS`; anisotropic & cellular cards refuse `FCHEM-RUNG-SLOT-SEMANTICS`; complex `G*(ω)` without bulk/`ν` refuses `FCHEM-ID-MISSING-AXIS` | `gf_56_shear_to_young_honest_incompressible_compressible_and_complex`: `E = 3G` only in incompressible limit; compressible card gives `E = 9KG/(3K+G)`; `E*(ω) = 9K*G*/(3K*+G*)` yields complex `ν*(ω)`; constant real `ν` flagged; 1,000-case property agrees to `1e-12` | `crates/fchem-claim/tests/g_rung_53_mechanical.rs` (`b3:9622d38fb6b29c16cef991488c3a02bcad8ca67ad7b1fc7981db07d789f97d76`) |
| `G-RUNG-53 GF-56 plateau / melt` (`PD-156`) | `BD-350.04` | `gf_56_plateau_melt_planted_pd156_fails`: SR1b `G_N` plateau written directly to `GeneralizedMaxwell::e_inf` without conversion refuses `FCHEM-RUNG-SLOT-SEMANTICS`; melt plateau written as nonzero `e_inf` fails | `gf_56_plateau_melt_honest_melt_zero_and_above_gel_permanent_only`: uncrosslinked melt & below-gel keep `e_inf = 0`; above-gel carries `Permanent` part only while temporary entanglement routes to relaxing Prony branches | `crates/fchem-claim/tests/g_rung_53_mechanical.rs` (`b3:9622d38fb6b29c16cef991488c3a02bcad8ca67ad7b1fc7981db07d789f97d76`) |
| `G-RUNG-53 GF-56 volume basis` | `BD-350.05` | `gf_56_volume_basis_unknown_j_scalar_stress_and_unknown_partial_vol_refuse`: unknown `J`, unknown `F`, scalar-`J` stress rescaling, and unknown partial specific volumes refuse | `gf_56_volume_basis_honest_densities_energy_and_frame_change`: `ρ = ρ₀/J`, `cᵢ = Cᵢ/J`, `ψ = Ψ/J` preserve mass and energy; 2-species partial-specific-volume frame changes (`Volume↔Mass↔Polymer↔Molar`); 1,000-case round-trip (`max_rel = 1.950e-16`) & `P:Ḟ = J·σ:D` (`max_rel = 7.737e-13`) | `crates/fchem-claim/tests/g_rung_53_volume_frame.rs` (`b3:753173f85c901f8904f6b6fe86f615327d04e6d0a4fe3bb017b1046706c48fb4`) |
| `G-RUNG-53 GF-70 tangent` (`PD-411`) | `BD-350.06` | `gf_70_tangent_planted_pd411_and_pure_shear_fail`: `PD-411` `J`-rescaled modulus (`0.125G₀` at `J=8`, `G₀/J` for all shears) & stress (`>16%` power mismatch) fail and refuse `FCHEM-RUNG-SLOT-SEMANTICS`; symmetric pure-shear modulus (`0.413239 MPa`) written to undrained simple-shear slot fails | `gf_70_tangent_honest_swollen_constrained_film_and_30deg_rotation`: full binary64 GF-50 root `J = 3.027930171992235` & App. E `R = 8.31446261815324`; `J=8` `0.5G₀`; constrained film `G₁₂ = G₃₁ = G₀/J`, `G₁₃ = G₀J`, `G₁₃ - G₃₁ = Π`; 30° rotated `G₁₃ = 0.579218 MPa`; central-FD cross-check; 1,000 random 3D rotations `< 1e-6` relative | `crates/fchem-claim/tests/g_rung_53_gf70_tangent.rs` (`b3:8a504c7e99d866f6897b275a6fb2dca9b9ae2db7e2b15c16c0df66782252ec17`) |
| `G-RUNG-53 diffusion kind` (`PD-151`) | `BD-350.07` | `g_rung_53_diffusion_kind_planted_pd151_fails`: MSD self-`D` written to Fick slot at finite loading without `Γ` refuses `FCHEM-RUNG-DIFFUSION-KIND` (direct fill refuses `FCHEM-RUNG-SLOT-SEMANTICS`); spinodal `Γ ≤ 0` refuses `FCHEM-RUNG-SPINODAL-UNREGULARIZED`; scalar `w_sol` refuses `FCHEM-RUNG-SOURCE-UNRESOLVED`; unbooked change in any of the 6 reservoirs (`counterface` included) refuses `FCHEM-DUR-TRANSITION-UNDECLARED` | `g_rung_53_diffusion_kind_honest_dilute_and_finite_refusal`: dilute `D* → D_Fick` passes inside explicit bound with `+∞` unfitted discrepancy; 1,000 random finite-loading claims all refuse `FCHEM-RUNG-DIFFUSION-KIND`; closed 6-reservoir species-resolved inventory passes | `crates/fchem-claim/tests/g_rung_53_diffusion_source.rs` (`b3:bd9e67b811e987dbb2424b8b4e03d0f01c32b07c5e74b227d1ade19278e86d28`) |
