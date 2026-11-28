# Consolidation log: C-GRAPH (Task 1, the bead graph)

Target: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. I edited it in place with the Edit tool only, as targeted
exact-string replacements. No script, Write, sed or redirection touched the plan, and no file was deleted.

- **Region:** §55, §56, and the §54 text that states bead-graph facts or fallback wiring (§54.16 and the Part IX map
  rows for §55 and §56). C-REG edited other regions at the same time, and every Edit applied cleanly.
- **Base:** SHA-256 `cd55d2f1…e75917d1`, 14,392 lines, copied to `$TMPDIR/cgraph/plan_before.md`.
- **Result:** SHA-256 `d2667835…7d3941d6`, 14,463 lines, copied to `$TMPDIR/cgraph/plan_final.md` after my last plan
  edit. This hash includes C-REG's concurrent edits up to that point.

## Scripts

All scripts are mine, in `$TMPDIR/cgraph/` (`/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/cgraph/`). They read
the plan and never write to it.

- `parse.py`: the bead-table parser.
- `phase.py`: which phase exit each bead reaches.
- `gates.py`: each new bead's gates and their §50 phase.
- `check.py`: the full check, described below.
- `drawson.py`: regenerates the §55.1 "Draws on" column.

`check.py` covers:
- **Structure:** duplicates, unknown or not-earlier dependencies, Kahn's algorithm, sources and sinks.
- **Phase exits:** every bead must reach its own phase exit.
- **Branch projections:** the six projections. Their manifests are parsed from the §56.5 text, the D-003 closure is
  recomputed and compared with the list the text gives, and recorder ancestry is checked on both the ordinary and the
  projected graph.
- **M2 readiness:** no M2 bead may be ready in M1.
- **Negative controls.**
- **§55.1:** "Draws on" drift and the WP strongly connected component.

The `--patch` option simulated the edits before I made them.

## Baseline findings

- **Matches the brief:** 257 beads, 630 edges, no unknown dependencies, no cycles, topological order intact.
- **33 beads reached no phase exit, not 6.** There were 21 sinks besides BD-180. The brief's six (BD-454, BD-457,
  BD-458, BD-554, BD-556, BD-562) were the sinks not cited anywhere in Part IX. The other 15 were cited in §54.12 or
  §56.6, but a citation is not an edge, and §56.7 item 5 refuses any projection in which "a live bead fails to reach
  its exit". The projections then failed even the ordinary graph.
- **Wrong-phase paths:**
  - BD-450 (M0, G-CLM-70) and BD-552 (M0, G-ID-90) reached only M1 or M2 work.
  - BD-300 (M1, G-GYM-15; §54.15 calls it M1) reached only M2 work.
- **M2 gates ready in M1:** BD-558 (G-DATA-96) and BD-562 (G-ID-91) are in the M2 table but did not descend from
  BD-143.
- **D-003 freeze holes:** BD-500 (G-CLM-80, live under the freeze) reached the exit only through the gated BD-159.
  The closure listed in §56.5 also lacked 10 beads that are in the computed closure.
- **Worker-branch hole:** on WK0 and WK1, BD-400 (G-RUNG-61, which needs no worker) reached the exit only through
  the gated BD-169. The new beads reopened this hole.
- **BD-178 → BD-143 still holds:** BD-178's projected dependencies under D3+WK0 and D3+WK1 are BD-136 and BD-143.

## Edges added (27; no bead added; no edge removed or moved)

| Dependent | New dependencies | Why |
|---|---|---|
| BD-075 (M0 exit) | BD-450, BD-551, BD-552, BD-553, BD-561 | They own the M0 gates G-CLM-70, G-ID-92, G-ID-90, G-DATA-94 and G-DATA-95. BD-550 (G-DATA-93) reaches BD-075 through BD-561. |
| BD-142 (M1 exit) | BD-300, BD-451, BD-453, BD-454, BD-554, BD-556 | They own the M1 gates G-GYM-15 (the §54.15 worked trace), G-CLM-71's M1 arm, G-ID-04's scope arms, G-ID-70, G-DATA-90 and G-DATA-92. BD-452 (G-CLM-73) reaches BD-142 through BD-453 and BD-454. |
| BD-172 (J-B-05) | BD-403, BD-404 | Their e2e stages are J-B-05's cleaner-wipe segment and measurement plan, and under §56.0 rule 3 the stage reruns them. This is the same rule I-S1 used for BD-354. Both beads are gated under the freeze, as BD-172 is. |
| BD-180 (M2 exit) | BD-301, BD-307, BD-308, BD-309, BD-310, BD-311, BD-400, BD-457, BD-458, BD-459, BD-460, BD-562 | These are M2 records. The edges settle I-A's note 5 (BD-307 and BD-311) and I-EP1's note 2. BD-400 closes the worker-branch hole. None of these records becomes a G-WEDGE-02 row. |
| BD-558, BD-562 | BD-143 | They own M2 gates, so they must not be ready in M1. |

No M2 bead is upstream of BD-075 or BD-142, and every edge points to an earlier row, so no row moved.

## Fallback branches (§56.5 manifest edits)

**D-003 freeze changes:**
- **Closure list:** regenerated from the graph. It gained BD-302…BD-305, BD-307, BD-400, BD-403, BD-404, BD-504 and
  BD-506, for 23 beads besides the 6 seeds.
- **Released edges:** BD-180 → BD-307 and BD-180 → BD-400 were added. Each records its gate (G-RUNG-40 and G-RUNG-61)
  as "deferred with its slipped row", in the same pattern as row 6.
- **Projected edge:** BD-180 → BD-500 was added. BD-180's row and §56.1 say so.

**Worker branches:** one sentence explains why BD-400 stays live on them. BD-143 gets no new edge.

**Results before and after (`check.py`):**

| Projection | Before | After |
|---|---|---|
| normal | FAIL (33 not reaching their exit; BD-558, BD-562 ready in M1) | OK, 257 live |
| WK0 (worker never built) | FAIL (34, including BD-400) | OK: 5 gated, 4 released, 12 forms |
| WK1 (built, not admitted) | FAIL (34) | OK: 3 gated, 3 released, 7 forms |
| D3 (D-003 freeze) | FAIL (27, including BD-500; closure list stale) | OK: 29 gated, 17 released, 5 added |
| D3+WK0 | FAIL | OK: 32 gated, 19 released, 5 added |
| D3+WK1 | FAIL | OK: 30 gated, 18 released, 5 added |

**Negative controls.** Each one must fail, and each was refused:
- D3 without its added edges orphans BD-162, BD-191, BD-500 and BD-503.
- Removing BD-178 → BD-143 makes BD-178 ready in M1 under both composed branches.
- Removing BD-180 → BD-500 orphans BD-500 under D3.
- Removing BD-180 → BD-400 orphans BD-400 under WK0 and WK1.
- Removing BD-558 → BD-143 or BD-562 → BD-143 makes that bead ready in M1.

Under every projection, every live bead reaches its own phase exit. Recorder ancestry passes on both graphs. The four
by-design M2 beads outside BD-143's descendants (BD-173, BD-174, BD-188, BD-189) are unchanged.

## Capacity layer (§54.16)

The per-bead record (BD-601: "filled for every bead") already covers the new beads. I added:
- item 4, the inheritance rule: a split or later bead inherits the resource class of the bead it splits from or
  extends, and a Done when that needs a scarce resource holds that resource in any case;
- a sentence classifying the 27 edges as `policy` edges, except BD-172 → BD-403 and BD-404, which are `science`;
- the new beads in the scarce-resource table:
  - Owner: BD-301, BD-310.
  - Operator: BD-553, BD-601, BD-603, BD-605.
  - Data and corpus leads; counsel: BD-306, BD-550, BD-561.
  - Maintainers: BD-301 (UA-40, UA-41).

I also updated the chain lengths it states, 7/27/39/47 → 7/27/41/50.

## Counts and facts changed (old → new)

**§56.1 graph facts:**
- Beads 193 → 257, split week 1 / M0 / M1 / M2 as 17/60/72/44 → 17/72/94/74.
- Edges 459 (at R3) → 657: 630 before C-GRAPH plus the 27 above.
- Sources: BD-001 and BD-013, unchanged.
- Sinks: 22 → 1 (BD-180).
- Longest chains: 7/27/39/47 → 7/27/41/50. BD-098 → BD-502 → BD-100 adds two to M1, and BD-177 → BD-311 → BD-180
  adds one to M2.
- WP strongly connected component: 33 of 39 → 35 of 41. Outside it: WP-04, -15, -16, -21, -39 and -41.
- A new FACT on the branch projections after R3X; the R2 FACT's counts are marked as superseded.
- The chain table and the Reading.

**Other count lines:**
- §56.0 and the Part IX map: "193 beads" → 257. The R3X id blocks are listed; the R3X beads sit above their first
  dependents, but not always directly above (28 of 64).
- §56.6: "ids continue after BD-193" → BD-610.
- §56.7 item 1: "193 issues" → 257.
- Part IX map, §55 row: 39 WPs → 41.
- §55.0 group table: WP-40 added under Ladder (with `fchem-process`) and WP-41 under Bench (M1–M3 → M1–M6).
- Staged G-VV counts, aligned with C-REG's §48.14 recount:
  - BD-063: 67 → 74 rows, and 38 → 45 "other rows".
  - BD-136: 46 → 47 live.
  - BD-178: 61 → 64 live, and "15 gates" → 17.
  - WP-28: (29/46/61/67) → (29/47/64/74).
  - §56.6 M3 row: "67 G-VV gates" → "all 74 tier gates".
- BD-180 crates: "26 (25 without io)" → "27 (26 without io, or before `fchem-process`'s data condition holds)",
  matching C-REG's §44.3.

**§55.1 "Draws on":** 24 rows regenerated (WP-01, -02, -03, -05, -06, -07, -08, -09, -12, -13, -17, -18, -19, -20,
-22, -23, -28, -32, -34, -35, -37, -39, -40, -41). Every change only adds WPs, and each addition comes from an
integrator's R3X edge. My edges all touch phase-control records, except BD-172's, whose WP-33 → WP-17 dependency was
already listed. After regeneration the drift is zero.

**Bead text in my region:**
- BD-075, BD-142 and BD-180 cite the gates their new edges carry, each "without becoming wedge rows". This keeps I-A's
  decision that G-RUNG-40 and G-GYM-40 are not wedge rows.
- BD-142 records KILL-SUB-03 for `macos-dev` under BD-606's no-runner form (I-AR note 9).
- BD-146 points to BD-403 (I-S2 note 4).
- BD-172 names BD-403's and BD-404's stages.
- BD-558 and BD-562 give the reason for their BD-143 edge.

## Terminology sweep inside §55–§56

C-REG had not written its log when I finished, so it listed nothing for me. My own grep of §55–§56:

| Term | Hits | Action |
|---|---|---|
| "Rank-capped" | 0 | none |
| `permission_ceiling` | 0 | none |
| The ladder `SeedPrior < Rank < AnchoredDelta < AbsoluteThreshold` as an order | 0 | none |
| `source_sol_fraction`, `relative_barrier`, "high G′", "hard cap" | 0 | none |
| "byte-identical" | 6 | I fixed one, in a replay context: BD-110's KILL-WK-03 form said that receipts replay byte-identically. That contradicts ADR-106 and G-WK-06, so it now says scientific digests replay at their replay scope, each replay with its own `ExecutionReceipt`. The other 5 hits are lock files, re-keys, an index rebuild and serialization round trips, which are correct as written. |

The one ordinal-permission leftover I saw outside my region ("no more than the permission its G-RUNG-06 test
earned", in §54) had already been fixed by C-REG.

## Final DAG check

```
beads 257 edges 657 badcols []
duplicate ids [] | duplicate deps in a row [] | unknown or not-earlier deps []
kahn visited 257 of 257 (cycle-free)
sources ['BD-001', 'BD-013'] | sinks ['BD-180']
beads not reaching their own phase exit: []     beads not reaching BD-180: []
M2 beads upstream of an M0/M1 exit: []
chains BD-016 7, BD-075 27, BD-142 41, BD-180 50
D3 closure: listed == computed (23)
normal OK | WK0 OK | WK1 OK | D3 OK | D3+WK0 OK | D3+WK1 OK; 8 negative controls refused
§55.1 WPs 41, draws-on mismatches []; largest WP SCC 35, outside WP-04, -15, -16, -21, -39, -41
ALL OK
check_plan_ids.py: undefined=21 (the 21 known false positives), beads=257 edges=657, cycles=0,
sinks_not_named_elsewhere=0, topo_order_violations=0
```

## Substantive conflicts for the lead

1. **Scoped freeze vs. the fixed freeze manifest.** These two readings disagree:
   - I-AR's reading: §54.0 rule 7, the §54.10 D-003 row ("a row with its own eligible data opens by BD-123's scoped
     record"), G-VV-101 ("PCM thermal and crystallization work still schedules") and §54.15.
   - R2's reading: §56.5's manifest, which gates whole rows (BD-144…BD-148 and BD-153). Its closure includes PCM work
     (BD-145, BD-169, BD-170, BD-400) and SRP (BD-302…BD-307; §54.11 agrees that `fchem-process` is "gated with the
     bridge").

   I kept the widest, fail-closed manifest. I added one sentence to §56.5: the list is the freeze at its widest, and
   where BD-123's scoped record opens a row, BD-143 gates only the closure that remains and reruns the projection
   check. Which rows count as having "their own eligible data" is still undecided.
2. **Non-wedge records at the M2 exit.** BD-180 now waits for BD-307, BD-309, BD-310, BD-311, BD-400, BD-457…BD-460
   and BD-562. It waits on their records, not on PASS, and they do not become G-WEDGE-02 rows. I-A asked for this
   decision explicitly. If the lead wants them outside the exit instead, a sink rule is needed, because §56.7 item 5
   would otherwise refuse the projection.
3. **Placement rule.** §56.0's rule is "directly above the first dependent". 28 of the 64 R3X beads are not directly
   above it; 20 of those 28 have an exit record as first dependent. I described this in §56.0 and §56.1 instead of
   moving 28 rows, because the order is topological and nothing requires a move.
