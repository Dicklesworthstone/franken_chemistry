# X-B2-1 MD Kernel Timing Specification (`probes/w7-md-pilot/timing/SPEC.md`)

> Bead: `BD-009.02` (plan §21.2, §44.3, ADR-016.8, OPEN-RUNG-05, OPEN-RUNG-17).
> Probe expiry: month-12 K2 decision (folded into `fchem-rung-md` or frozen).
> No external crates; `#![forbid(unsafe_code)]`; `f64` throughout; `std::thread::scope` only; ≤ 8 threads (RULE 1.1).

## Parameters and Provenance

Every parameter below states whether it comes from the `X-B2-1` session record
(`planning/brenner/analyses/B2_scale_ladder.md` §2.3 & Reproduction note, line 412) or is marked **chosen** where the
session record did not pin it.

| Parameter | Value | Provenance |
|---|---|---|
| Atom count `N` | `32,000` (`4 × 20³` FCC unit cells) | session record (`B2_scale_ladder.md:132-135, 412`) |
| Reduced density `ρ*` | `0.8442` (`L = (N / ρ*)^(1/3) ≈ 33.5924 σ`) | session record (`B2_scale_ladder.md:121, 412`) |
| Initial lattice | Face-centered cubic (FCC), `20 × 20 × 20` cells | session record (`B2_scale_ladder.md:121, 412`) |
| Initial temperature `T*_0` | `0.72` (zero center-of-mass momentum, rescaled) | session record (`B2_scale_ladder.md:121, 412`) |
| Initial velocity RNG seed | `0x5842_3231_0000_0001_u64` (xorshift64*) | **chosen** (session record names deterministic xorshift without literal seed) |
| Benchmark 1 (`lj-rc2.5`) LJ cutoff `r_c` | `2.5 σ` (LJ 12-6 shifted to 0 at `r_c` for continuous NVE energy; identical forces; no Coulomb) | session record (`B2_scale_ladder.md:123, 132, 412`), potential shift **chosen** |
| Benchmark 2 (`aa-equiv-rc5.88+erfc`) cutoff `r_c` | `5.88 σ` (LJ 12-6 + erfc-damped Coulomb, shifted to 0 at `r_c`) | session record (`B2_scale_ladder.md:124, 134, 412`), potential shift **chosen** |
| Ewald real-space splitting `α` | `0.53 σ⁻¹` | session record (`B2_scale_ladder.md:412`) |
| `erfc(x)` approximation | Abramowitz & Stegun 7.1.26 (max error `< 1.5 × 10⁻⁷`) | session record (`B2_scale_ladder.md:124, 412`) |
| Partial charges `q_i` | Alternating `+0.05` (even `i`) and `-0.05` (odd `i`) | session record (`B2_scale_ladder.md:412`) |
| Neighbour-list skin | `0.3 σ` (`r_list = r_c + 0.3 σ`) | session record (`B2_scale_ladder.md:412`) |
| Neighbour-list rebuild interval | Every `10` steps (step `0, 10, 20, …`) | session record (`B2_scale_ladder.md:121, 412`) |
| Neighbour-list layout | Full Verlet list (both `(i, j)` and `(j, i)` stored so force loop has zero write races) | session record (`B2_scale_ladder.md:121`) |
| Neighbour-list build parallelism | Parallel cell-linked build (§17 requirement; serial flag available for X-B2-1 Amdahl reproduction) | **chosen** (parallel build per §17/§21.2; `--serial-list` reproduces X-B2-1's serial build) |
| Precision & threading | `f64` throughout; `std::thread::scope` only; threads `∈ {1, 8}` (≤ 8 per RULE 1.1) | session record + RULE 1.1 |
| Timestep `dt` | `0.005` reduced LJ time units | session record (`B2_scale_ladder.md:412`) |
| Warm-up steps (excluded from timing window) | `10` steps (1 full rebuild cycle) | **chosen** |
| Timed steps (`lj-rc2.5` / `aa-equiv-rc5.88+erfc`) | `200` / `40` steps at 1 and 8 threads | session record (`B2_scale_ladder.md:132, 134`) |
| Primary throughput metric | `ns_per_atom_step = wall_ns / (N × timed_steps)` | session record (`B2_scale_ladder.md:132-135`; §21.2) |
| NVE energy-drift test | `N = 500` (`5 × 5 × 5` FCC), `dt = 0.005`, `1,000` steps, seed `0x5842_3231_0000_0001_u64`, `|E(1000) - E(0)| / |E(0)| < 1e-3` | **chosen** (smaller `N` for fast unit-test drift verification; full `N = 32,000` available via CLI) |

## Non-Claims

- No PME reciprocal space, bonded terms, SHAKE/RATTLE constraints, thermostat or barostat are modeled.
- Passing unit tests or timing runs here mints no epistemic claim (`NoClaim`) and does not close `BET-09` or `G-RUNG-07`.
- Timings on loaded shared hosts are conservative observations, not capacity guarantees.
