# BD-402.01–BD-402.04 Delivery Record (Ensemble Samplers, Frozen-α Statistics & Pilot Receipt)

- **Candidate Revision:** `63699f777b0667921b489975822b10dbc0b591ca`
- **Date:** `2026-12-10`
- **Scope Delivered:** `BD-402.01` (`fc-bd-402-oqq.1`), `BD-402.02` (`fc-bd-402-oqq.2`), `BD-402.03` (`fc-bd-402-oqq.3`), `BD-402.04` (`fc-bd-402-oqq.4`).
- **Remaining Open Under `BD-402`:** `BD-402.05`–`BD-402.10` and parent `BD-402` (`fc-bd-402-oqq`) remain **OPEN** (blocked on parent `BD-505` -> `BD-075` policy edge / multi-seed OC-envelope arms `PD-167`, `PD-168`, `PD-545`); both `Bussi-CSVR` and `MC-Barostat` stay honestly marked `SamplerStatus::Unverified` until `BD-402.09`.

## Artefacts & BLAKE3 Digests

| Artefact | Lines / Scope | BLAKE3 Digest |
|---|---|---|
| `docs/delivery/BD-402/log.jsonl` | 4 verbatim §56.0 non-journey lines (`BD-402.01`–`.04`) | `b3:7df0aa96827c9df4616e99cd2ec7fe8573b313c5a62b7f048200094b50c96ef3` |
| `docs/delivery/BD-402/e2e_receipt.jsonl` | 9 verbatim §56.0 pilot receipt lines (1 header + 8 per-seed rows) | `b3:c2cf4c3c2ddaa677a7b88e5b4f62aeb24c2ab579d9032d1755d77f143ebf5fd9` |

## Remote Verification Receipts (`rch`, RULE 1.1: `<= 16 GiB`, `<= 8 cores`, `<= 3600 s`)

1. **RH-13 Clippy `-D warnings` (strictly preceding final test run at `63699f7`):**
   - `rch exec --clean-overlay --base HEAD --no-overlay -- cargo clippy --manifest-path probes/w7-md-pilot/Cargo.toml --locked -j 2 --all-targets -- -D warnings`
   - Worker `vmi1227854`, Job `j-30147264391414740`, `exit=0` in `4.0s`, `0 warnings` (`2026-12-10T22:50:42Z`).
2. **Full `w7-md-pilot` Test Suite & Verbatim Capture at `63699f7`:**
   - `cargo test --manifest-path probes/w7-md-pilot/Cargo.toml --locked -j 2 -- --nocapture`
   - Worker `vmi1153651`, Job `j-30147264391414741`, `exit=0` (`BD-402.01`–`.04` + all `BD-119` tests + `b3` unit test PASS).
3. **`ADR-016.8` Off-Graph Probe Isolation Check at `63699f7`:**
   - `cargo run --locked -j 2 -p xtask -- check-schedule`
   - Worker `vmi1167313`, Job `j-30147264391414742`, remote `exit=0` (`<= 2` probes, `0` dependents linking `w7-md-pilot`).
4. **§56.0 Log & Receipt Schema Validation (`xtask check-log`):**
   - `xtask check-log docs/delivery/BD-402/log.jsonl`: Worker `vmi1227854`, Job `j-30147264391414743`, remote `exit=0` (4/4 lines valid).
   - `xtask check-log docs/delivery/BD-402/e2e_receipt.jsonl`: Worker `vmi1167313`, Job `j-30147264391414744`, remote `exit=0` (9/9 lines valid).
   - `xtask check-closures`: Worker `vmi1227854`, Job `j-30147264391414745`, remote `exit=0` (`0` findings across `772` closed beads; `import_beads.py verify` = `VERIFY OK`).
   - Independent read-only SM-1 audit (`90ef3d97-5ffd-4cc6-b3b9-8c042e3313bf`): `VERDICT: CLEAN — 0 blocking findings`.

## Summary of Measured Verification Results

- **`BD-402.01` (`probes/w7-md-pilot/src/csvr.rs`):** Exact Bussi–Donadio–Parrinello (2007) Eq. A7/A8 CSVR velocity rescaling with Marsaglia–Tsang Gamma/χ² sampling, signed `N_f = 1` factor, `SamplerStatus::Unverified`, and bitwise `MdCheckpoint` round-trip (`b3:aace2340c2d31c4981566bd7c6f17e31a3631064fdae902f6966479686bd8fd0`). On harmonic oscillators at `ConventionVector::pilot_harmonic_csvr()` (`seed = 0xbd4020010000001d` 1D, `0xbd40200100000001` 10-DOF): 1D KE mean/var/Gamma KS and Gaussian `q ~ N(0, 1)` KS (`p = 0.569464`) all PASS at frozen `α = 0.01`; 10-DOF `ke_mean = 4.991286` (exact `5.0`), `ke_var = 4.868354` (exact `5.0`), `n_eff = 10,216.18` PASS.
- **`BD-402.02` (`probes/w7-md-pilot/src/mc_barostat.rs`):** Isotropic MC barostat with explicit `N·ln(V'/V)` Jacobian and exact Hastings ratio across `LogVolume` (`ln-V`), `LinearVolume` (`linear-V`), and strictly asymmetric `BiasedLogNormal` (`biased-ln-V`), `SamplerStatus::Unverified`, and bitwise `MdCheckpoint` round-trip (`b3:5c04b37422b834767f6e1179300a50790d68433798e071b2fd285096d001f371`). Ideal gas `N = 100, k_BT = 1, P = 1` (`seed = 0xbd40200200000001`): `v_mean = 101.106040` (exact `101.0`), `v_var = 100.238400` (exact `101.0`), `n_eff = 25,865.16`, `Gamma(101, 1)` KS PASS; asymmetric `BiasedLogNormal(bias=0.08, sigma=0.20)` PASS; fixed-pair detailed balance max relative error `5.100e-15 < 1e-12`; doubling-`P` metamorphic ratio `0.499925` (exact `0.5`).
- **`BD-402.03` (`probes/w7-md-pilot/src/ensemble_stats.rs`):** Frozen `ALPHA = 0.01`, Geyer initial-positive-sequence `n_eff` from measured autocorrelation (plus squared-deviation autocorrelation for variance and KS decorrelation), exact χ² power-`0.90` planner (`ratio 0.8 -> n_eff = 537 ≈ 540`), explicit raw-count rejection (`StatsError::RawCountRejected`), `StatOutcome::Underpowered` on underpowered runs (never `Pass`), and `1,000`-case seeded AR(1) property (`seed = 0xbd40200310000001`, `n = 1,000,000`, `φ ~ U[0, 0.8]`, `<= 8` threads): all `1,000/1,000` within `10%`, max observed relative error `5.52%` (`0.05520656`).
- **`BD-402.04` (`probes/w7-md-pilot/src/receipt.rs`):** Writes complete §56.0 non-journey JSON-lines (`journey: null`, `colour: null`, `grants: []`, `stage` naming fixture, plus `sampler`, `seed`, `statistic`, `n_eff`) with `convention` vector and `seeds` list recorded once per receipt; negative missing-field schema checks pass; volatile-field-stripped determinism check (`ts`/`run`/`elapsed_ms`/`budget`) matches byte-for-byte.
