# What the 71 open M0-exit beads still need (FW-80.01)

Surveyed on 2026-12-22 at `4402c246`. `CLASSIFICATION.tsv` has one line per bead; `check_classification.py` checks it
against the tracker and the plan.

| What is left | Beads |
|---|---:|
| a run at one candidate; the code is on `main` | 51 |
| a close-out or record, once the others are done | 10 |
| code that does not exist yet | 9 |
| the owner's action | 1 |

**The chain is long, but the work in it is not.** The longest path through the tracker is 23 beads. Yet
the 51 share seven runs, all for the same candidate:

| Run | What it is | Beads it serves |
|---|---|---:|
| A | `cargo test -p xtask` | 32 |
| B | `cargo test -p fchem-vv --features gauntlet` | 8 |
| C | the gate refresh, then `check-gates --strict-m0` | 8 |
| D | `xtask ci --lane merge`, once green and once with a check that must fail | 9 |
| E | the ten incremental builds, with and without `xtask` | 2 |
| F | one hosted `dsr quality` run and one real integration | 4 |
| G | the three live interop checks of BD-075.07 | 1 |

**Two runs have to wait for records** (found on 2026-12-22, when these tests failed on a worker):

- A comes after C. `bd_600_12_m0_exit_record_form_and_coercion_refusals` and
  `merge_compares_gate_records_to_the_requested_revision_even_when_arms_pass` pass only when every M0 gate receipt is
  at one commit.
- B needs a committed J-A-01 receipt for each profile. Its journey files changed in `998bfd0b`, after the last ones.
  D writes both, so commit D's receipts before B starts.

No run here includes the `fchem-claim` suite, but two of its tests fail too, because the G-CLM-73, G-RUNG-53 and
G-RUNG-09 records are stale. They hash `crates/fchem-claim/CONTRACT.md`, so renew them after its last edit.

Some beads need two runs. BD-074.04 needs none of them, only a comparison of five records with Appendix J. The beads then
close in the tracker's order, each citing the same candidate.

**The missing code is BD-075.01 to .09,** the checks on the M0 exit record. If they were written in `xtask` after the
gate refresh, they would void receipts, because `xtask/` is a declared gate input. `docs/delivery/BD-075/` is not one, so
the checks go there. BD-075.07 is the exception: its three live checks are tests in `crates/`, which has to be on `main`
before the refresh.

**Dropping beads would save nothing.** Five serve no exit row: BD-068.13, BD-069.05, BD-069.06, BD-075.13 and BD-075.14.
Four of them are written and use runs A and C, which are needed anyway. BD-069.05 adds the builds without `xtask` to run
E. No change to the graph is proposed.

**One action is the owner's:** BD-561.05, sending the three data requests. The plan makes BD-561 a blocker of the exit.

What this does not show: that a run will pass, or how long the beads will take. FW-80.02 estimates that.

## Estimates and calibration (FW-80.02)

`ESTIMATES.tsv` gives least, likely and most hours, with a basis, for the 95 rows of the exit graph: the 66
exit-required beads, the five that serve no row but are children of exit epics BD-075 waits on, five FW beads on the
way to the snapshot refresh, six epics (milestones that close with their children) and 13 model rows. The model rows are
not beads: the outstanding code landing (`CODE-*`), the first pin (`LANDED`), failed candidate attempts (`RETRY`), the
pin whose runs pass (`PIN`), and the seven shared runs (`RUN-A` to `RUN-G`) that the 51 run beads cite.
`python3 -I planning/tools/m0_finish.py check ESTIMATES.tsv` checks it.

The likely values of the 67 open agent beads without an estimate are in the tracker. Not written there: the five beads
in progress (their rows hold remaining work, not the whole), the two owner rows (calendar waits, not agent effort), and
FW-74.04 and FW-75.05, which had estimates.

`calibration.toml` (`m0_finish.py calibrate`, snapshot of 12:45Z, before those 67 estimates existed): 49 closed beads,
median ratio of ready-to-close time to estimate 0.75, 63% within their estimate, conformal factor 2.83 at α = 0.2
(the 40th smallest) and 5.89 at α = 0.1. Kaplan–Meier with the ten open, ready, estimated beads censored: 80th
percentile 4.15, 90th 6.15. The closed-only figures are a lower estimate of the tail. Owner rulings are left out (one
closed at ratio 107): their time is the owner's reply, which the forecast models as a calendar wait.

Recalibrating after 12:45Z censors the 67 newly estimated beads at ages that measure waiting for the candidate's runs,
not work. Read such a curve with that in mind, or give the run beads a `blocks` edge on the run they cite.

**Blind check: 7 of 10 inside their 80% bound, the minimum expected.** `BLIND.tsv` holds estimates for the ten most
recently closed M0-chain beads without an estimate, written from their bodies alone and digested
(`b3:2ed0c0ca…59e9`, 12:28:56Z) before any time was computed. Five of the seven inside are test or verification beads
that closed within a minute of the implementation bead they depended on. Of the five that carried their own work, two
fell inside: the 2.83 factor is too narrow for implementation beads, as the Kaplan–Meier tail also says.

## Forecast (FW-80.03)

`FORECAST_2026-12-22.md`, from `m0_finish.py --estimates ESTIMATES.tsv --agents 4 --seed 8003 --runs 10000
--attempt-pass 0.5`. Read its assumptions first. The graph says the remaining work is small and finishes in late
December in almost every run, with an owner action (BD-561.05, FW-79.10) on the critical sequence in about six runs in
ten. The chain's history says otherwise: over 14 days it gained 45 beads and closed 48, a net drain that would take 331
days. The gap is what the graph leaves out: new beads, failures found by the runs beyond the retry row, and runs that
cannot start (the rch queue, the disk gate). The finish depends less on agent hours than on one candidate passing,
on arrivals stopping, and on the two owner actions.

`planning/tools/test_m0_finish.py` (30 tests) covers the calibration, the estimate checks, the planted defects of both
beads, Graham's bound on every run, his 1969 anomaly (3 agents finish at 12, 4 at 15), and an independent unit-step
scheduler that the event-driven one must match on 150 random graphs. Not done: the cross-check with
`xtask plan schedule --exact`, which schedules operations from the typed plan spec and `registries/capacity.toml`, not
tracker beads, and solves for the optimal schedule, which a list schedule need not match.
