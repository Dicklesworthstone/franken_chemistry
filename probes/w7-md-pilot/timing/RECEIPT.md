# X-B2-1 Timing Receipt & OPEN-RUNG-05 Disposition (`probes/w7-md-pilot/timing/RECEIPT.md`)

> Bead: `BD-009` (`BD-009.01`..`.05`; plan §21.2, §44.3, ADR-016.8, OPEN-RUNG-05, OPEN-RUNG-17).
> Date: `2026-12-04`
> Authority: `NoClaim` (timing receipt only; mints no physical claim, does not close `BET-09` or `G-RUNG-07`).

## Measured x86_64-linux Receipt (via `rch`, worker `vmi1152480`)

- **Command:** `RCH_TEST_SLOTS=1 RCH_PRIORITY=high cargo test -j 1 --release --manifest-path probes/w7-md-pilot/Cargo.toml --test timing_suite -- --ignored --nocapture`
- **Unit tests & clippy (debug, worker `vmi1264463`, jobs `j-30138198403319250` & `j-30138198403319253`, exit 0):** `cargo clippy --all-targets -- -D warnings` 0 warnings; `cargo test` `5 passed; 0 failed` (`pair_force_and_energy_match_closed_form_and_finite_difference`, `multithreaded_forces_match_single_thread_deterministically` bit-for-bit identical 1t vs 4t, `cell_linked_neighbour_list_matches_exhaustive_all_pairs_and_rebuilds` with `nc >= 3`, `nve_energy_drift_stays_small_over_1000_steps`, `refuses_cutoff_violating_minimum_image_convention`).
- **Release suite (worker `vmi1152480`, job `j-30138198403319008`, exit 0, 133.07 s runtime / 145.6 s total, well within RULE 1.1 `<= 8 cores`, `<= 16 GiB`, `<= 3600 s`):**

| Kernel | `N` | Threads | Steps | Parallel list | Neigh/atom | `ns/atom-step` | `list_frac` | `drift/atom` | `rel_drift` | Final `T*` | Arch |
|---|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|---|
| `lj-rc2.5` | 32,000 | 1 | 200 | `true` | 76.0 | 2,360.7 | 0.371 | `2.927e-4` | `5.572e-5` | 0.391 | `x86_64-linux` |
| `lj-rc2.5` | 32,000 | 8 | 200 | `true` | 76.0 | 1,367.8 | 0.276 | `2.927e-4` | `5.572e-5` | 0.391 | `x86_64-linux` |
| `aa-equiv-rc5.88+erfc` | 32,000 | 1 | 40 | `true` | 843.0 | 36,111.5 | 0.246 | `3.102e-4` | `5.109e-5` | 0.341 | `x86_64-linux` |
| `aa-equiv-rc5.88+erfc` | 32,000 | 8 | 40 | `true` | 843.0 | 10,149.2 | 0.214 | `3.102e-4` | `5.109e-5` | 0.341 | `x86_64-linux` |
| `aa-equiv-rc5.88+erfc` | 32,000 | 8 | 40 | `false` | 843.0 | 16,856.2 | 0.519 | `3.102e-4` | `5.109e-5` | 0.341 | `x86_64-linux` |

### Observations (DERIVATION from measured rows above)

1. **Deterministic parallel dynamics:** Across 1 and 8 threads (and serial vs parallel list builds), `drift_per_atom`, `rel_drift`, and final `T*` match identically (`2.927e-4` / `5.572e-5` / `0.391` for `lj-rc2.5`; `3.102e-4` / `5.109e-5` / `0.341` for `aa-equiv-rc5.88+erfc`).
2. **Amdahl verification (§17 / B2):** At 8 threads on `aa-equiv-rc5.88+erfc`, switching from serial list build (`list_frac = 0.519`, `16,856.2 ns/atom-step`) to parallel cell-linked list build (`list_frac = 0.214`, `10,149.2 ns/atom-step`) delivers a **1.66× total speedup** and **3.56× total speedup** over 1 thread on a loaded shared host.
3. **Consistency with X-B2-1 reference (`planning/brenner/analyses/B2_scale_ladder.md:132-139`):** FCC melting drops `T*` from `0.72` to `0.391` (vs `0.39` in B2); `neigh_per_atom = 76.0` / `843.0` (vs `78.0` / `886.0` in B2); NVE relative drift `5.1–5.6 × 10⁻⁵`.

## Apple-Silicon (`aarch64`) Path & `OPEN-RUNG-05` Disposition

- **Sanctioned aarch64 runner status:** Per `docs/delivery/SINGLE_ISA_BRANCH.md` (and live `rch status --workers` on `2026-12-04`), there are **zero healthy sanctioned `aarch64` `rch` workers** (the single macOS worker `mminiold` is unreachable under critical storage pressure, and running `cargo` bypassing `rch` is forbidden by RULE 0.5 / §46.5).
- **Disposition (`OPEN-RUNG-05`):** Default governs — no unmeasured Apple-silicon throughput figure is used in MD planning; x86-64 reference figures above and in `B2_scale_ladder.md` remain explicitly labelled **projected** for Apple-silicon until a sanctioned `aarch64` `rch` lane exists (`OPEN-SUB-102`).
- **Bead status:** `BD-009` remains open in `br` because its ancestor `BD-003` (`BD-003.01`) is open on the owner's bare-repo ruling; no `--force` close was taken.
