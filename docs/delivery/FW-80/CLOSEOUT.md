# FW-80 close-out (FW-80.05)

Tracker snapshot `b3:24a4313193b7dd980ce0d3f719c1e4b774149f13a825a6910291e6802ae7401f` taken at 2026-12-22T14:26:00Z, `main` at `efaeb56b`. Everything below was rerun at that snapshot.

## The four children

| Bead | Done when | Rerun at the snapshot |
|---|---|---|
| FW-80.01 | every open M0-chain bead classified, citing its row | `check_classification.py`: 71 open beads, each listed once |
| FW-80.02 | three-point estimates with basis; calibration; blind check | `m0_finish.py check ESTIMATES.tsv`: 95 rows, every open exit-required bead estimated, graph acyclic; `test_m0_finish.py`: 30 tests OK; blind check as recorded (7 of 10 inside the 80% bound; 2 of the 5 beads that carried their own work) |
| FW-80.03 | finish probability by 2027-01-28 and criticality | rerun below (seed 8003, 10,000 runs, 4 agents, attempt pass 0.5) |
| FW-80.04 | ruling recorded | ruled yes on 2026-12-22 under the owner's delegation; rule line in `AGENTS.md`; lint deferred until a violation is seen |

## Forecast rerun

| Model | P(by 28 Jan) | Median | 90th percentile |
|---|---:|---|---|
| Calibrated (primary) | 1.00 | 119 h (27 Dec) | 187 h (30 Dec) |
| PERT | 1.00 | 95 h (26 Dec) | 178 h (30 Dec) |

94 rows (FW-79.10's owner row dropped when it was ruled). Most critical: BD-075.10 (0.87), BD-075.13 and .14 (0.61),
BD-075.06 (0.58). The one remaining owner row, BD-561.05 (sending the three data requests), is on the critical
sequence in 47% of runs.

## Flow of the exit chain, 14 days to 2026-12-22

45 beads arrived and 48 closed (3.2 and 3.4 a day); 71 are open. At the net rate the chain takes 331 days to drain; if
arrivals stopped, 21 days. The graph forecast assumes no arrivals, so the date depends on arrivals stopping (FW-80.04's
rule), on one candidate passing, on rch admitting the runs, and on BD-561.05, more than on agent hours.

## Why FW-80 closes without two weeks of closures above arrivals

FW-80 closes on two consecutive weeks of closures above arrivals, or on a report saying why not. This is that report.
The two weeks were not both net positive:

| Week (each ending at 14:26Z) | Arrivals | Closures |
|---|---:|---:|
| 8 to 15 December | 17 | 27 |
| 15 to 22 December | 28 | 21 |

All 28 arrivals in the second week were one batch, created between 23:21 and 23:22Z on 18 December by a gap-planning
round (BD-027.22 to .36, BD-063.10 and .11, BD-068.12 and .13, BD-069.05 and .06, BD-074.07 and .08, BD-075.13 and .14,
BD-561.09, BD-603.13 and .14). Nineteen of them have since closed. In the 3.6 days after the batch, no bead arrived on
the chain and 21 closed. The chain grows by planning rounds, not by a steady inflow. FW-80.04's rule makes each new
bead name the exit row it serves, but it does not stop a round. A future gap round under these epics should therefore
be weighed against the forecast's no-arrival assumption before it is filed. Counts use `m0_finish.littles_law` at the
snapshot above.
