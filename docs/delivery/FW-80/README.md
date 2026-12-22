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
