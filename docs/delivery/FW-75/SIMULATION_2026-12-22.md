# Refresh Policy Simulation (FW-75.08)

Deterministic replay of the five refresh policies over the recorded commit stream against `registries/gate_inputs.toml`, with invariants I1–I4 checked on every simulated step.

## Winner

- **Selected policy for FW-74.04:** `now`
- **Rule and basis:** least median time to all-green (3.00 h) among policies with zero blocked peer hours and >= 90% all-green within 24 h (100.0%).
- **Times source:** `synthetic` — Synthetic uniform distribution: 20 minutes (1200 s) per gate (FW-75.08 default; replace with FW-75.01 measured times in FW-74.04).

## Summary table

| Policy | Attempts | <=24h | Med time (h) | P90 time (h) | Max time (h) | Med rch (h) | P90 rch (h) | Med blocked (h) | P90 blocked (h) | Max blocked (h) | Med/P90/Max rounds |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `now` | 49 | 100.0% | 3.00 | 15.00 | 24.00 | 11.33 | 56.67 | 0.00 | 0.00 | 0.00 | 1.0 / 5.0 / 8 |
| `quiet` | 49 | 89.8% | 5.76 | 24.62 | 46.11 | 11.33 | 56.67 | 0.00 | 0.00 | 0.00 | 1.0 / 5.0 / 9 |
| `certify` | 49 | 100.0% | 3.00 | 6.00 | 7.00 | 11.33 | 22.67 | 0.00 | 1.36 | 17.73 | 1.0 / 2.0 / 3 |
| `quiet+certify` | 49 | 100.0% | 4.83 | 7.45 | 13.45 | 11.33 | 22.67 | 0.00 | 3.57 | 17.73 | 1.0 / 2.0 / 3 |
| `freeze` | 49 | 100.0% | 3.00 | 3.00 | 3.00 | 11.33 | 11.33 | 0.00 | 8.26 | 16.27 | 1.0 / 1.0 / 1 |

## Quiet-start table (A3, `start_rule.toml`)

Policy constants: `theta = 0.6`, `min_n = 20`, `fallback_e_hours = 2.0`.

| Refresh length p (h) | e*(p) (h) | n | k surviving | S_hat(e+p)/S_hat(e) | Wilson 90% LB | Status |
|---:|---:|---:|---:|---:|---:|---|
| 0.25 | 0.25 | 93 | 75 | 0.806 | 0.731 | `ok` |
| 0.50 | 0.25 | 93 | 58 | 0.624 | 0.539 | `ok` |
| 1.00 | 0.75 | 58 | 36 | 0.621 | 0.513 | `ok` |
| 1.50 | 1.50 | 37 | 25 | 0.676 | 0.541 | `ok` |
| 2.00 | 1.50 | 37 | 23 | 0.622 | 0.486 | `ok` |
| 3.00 | 2.00 | 32 | 13 | 0.406 | 0.276 | `insufficient` |
| 4.00 | 2.00 | 32 | 12 | 0.375 | 0.249 | `insufficient` |
| 6.00 | 2.00 | 32 | 10 | 0.312 | 0.197 | `insufficient` |
| 8.00 | 2.00 | 32 | 9 | 0.281 | 0.172 | `insufficient` |

## Reproducibility and digests

- **Trace:** `docs/delivery/FW-75/TRACE.tsv` (`b3:34cf429dadf6d2758a43caf90a7345d76f8fcd8445a22011cc4654eb81aa1a89`; rev `a4985db91f3f59ba4ec1c0b00052d8ac078c1f6c`, since `2026-12-08T08:19:49Z`, 474 commits, 187 voiding)
- **Registry:** `registries/gate_inputs.toml` at `0c5a87369f1fb632f0084a135c2a1eb9aff8aa27` (`b3:eebdaf1b6bfa06b95685a887af663a82e64702d007ed535c7566f9b9d5a00e92`, 34 gates)
- **Times:** `synthetic` (`b3:095365af8d86bf395b3b13cbdd803716155ba8586d867214707e299b9a20dd83`, default 1200 s per gate)
- **Runners (`k`):** `4`
- **Seed:** `7508`
- **Start opportunities:** 49 (every 6 h with full 24 h horizon)
- **Canonical simulation output digest:** `b3:7d6b9ba88bd03e3282c0658292858534772aad9287d21d6bf2a5e789c5b726b2`
- **Start-rule table:** `docs/delivery/FW-75/start_rule.toml` (`b3:558d04c41d97baeccfe771ee0d020fc273b17c1f6fe07e9b7cc19b33f0dda195`)
- **§56.0 JSONL log:** `docs/delivery/FW-75/log.jsonl` (`b3:ede26a93373403922c2c2ecf773a1ad41beb5c30d4f6823606e73f654b276565`, 245 rows)

## Invariants checked on every simulated step

- **I1:** No candidate is declared all-green while any of its receipts was voided after its run.
- **I2:** No receipt's validity interval extends past a commit touching any declared input path.
- **I3:** No freeze holds an input that no unrefreshed gate declares.
- **I4:** At most `k` gate jobs run concurrently.

## What this does not show

- Synthetic 20-minute gate durations are used until FW-75.01 records real per-gate wall and queue times; FW-74.04 must rerun `simulate.py` with FW-75.01's measured `TIMES.toml` before finalizing the live policy.
- The simulator assumes past commit arrival bursts over the recorded 14-day window represent the next refresh.
- Only paths declared in `registries/gate_inputs.toml` void gates; undeclared reads are checked separately by FW-75.02 / FW-75.06.
