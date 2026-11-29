# Round D1: lead rulings on decomposition questions

The decomposition agents' "Questions for the lead" (`planning/beads/ROUND_D1*_<agent>.md`) each carry a fail-closed
default. This file records the lead's ruling on each. "Default accepted" means the agent's default governs, and its
children stand as written. A ruling never changes a plan bead's Done-when, acceptance item 1, id, title or edges.

The agents' **Proposals** are plan defects. They are not ruled on here; they go to the D1 proposals cycle after the
round, which runs like the R1 and R2 cycles (register, integration into the plan and `br` together, cross-family
check). Each proposal's default stands in the beads until then.

## cc_d2 (pilot: BD-002, BD-004, BD-020, BD-130)

| Question | Ruling |
|---|---|
| Q-01 bundle authority (BD-004.01) | Default accepted: the owner, in writing, with name and date recorded; missing revisions are `Unavailable` until then. |
| Q-02 sibling clones in the §41.7 record (BD-004.06) | Default accepted: covered, marked "workspace-load input, not a pin". |
| Q-03 the `bead` log field for a child | Default accepted, and now in `DECOMPOSE_BRIEF.md`: the child's own ref. |
| Q-04 bundle and record storage (BD-004.01, .06) | Default accepted: the bundle outside git with path and digest recorded; the record under `docs/delivery/`. |
| Q-05 BLAKE3 in std-only xtask (BD-020.06) | Default accepted: an in-house std-only implementation checked against the published test vectors. |
| Q-06 lock-diff base and bump-PR recognition (BD-020.07) | Default accepted: `--base <rev>` set by CI to bare `main`'s head, failing closed if absent; a bump PR edits `franken-stack.lock` and reconciles every workspace lock in the same change (§41.6 rule 6). |
| Q-07 `adapters/mcp/` in the active workspace set (BD-020.02) | Default accepted: yes, when present. |
| Q-08 the `recharge` code in unadmitted forms (BD-130.07) | Default accepted: the same code in every form, raised at the card boundary; the test accepts any refusal and never `Evaluated`. |
| Q-09 KILL-WEDGE-11's disposition (BD-130.13) | Default accepted: `Unavailable` under no-runner; `OperationallyBlocked` on a G-WK-00 failure or a measured G-WK-01 miss; `Pending` with owner BD-135 in the admitted form. |
| Q-10 the ledger for `contact_heat_integral` (BD-130.05) | Default accepted: ledger (1), total heat in at the contact surface. |
| Q-11 a manifest and deferred-list mismatch (BD-130.12) | Default accepted: report to the manifest's writer and stay open; BD-130 never edits the manifest. |
| Q-12 NULL-2 (BD-130) | Default accepted: out of scope for BD-130; BD-154 joins it at M2. |

Proposals D2P-01 to D2P-07 go to the D1 proposals cycle.
