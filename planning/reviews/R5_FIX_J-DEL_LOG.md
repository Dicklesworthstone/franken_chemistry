# R5 fix integration — J-DEL

Verified the dispatch plan against the R4 snapshot (SHA-256 prefix `147cb27f8dfdc77c`). All twelve
assigned findings were checked against the live text before editing.

| Finding | Severity | Disposition | Plan sections changed | New IDs minted | Note |
|---|---|---|---|---|---|
| R5-agy_1-01 | High | Applied with correction | §37.5, §43.4, §46.1, §50.1, §53.1, §54.3, §54.10, §56.4, §56.5, §56.7 | None | BD-183 records host availability. BD-082 owns the M2 projection when the worker builds. Worker-free acceptance covers build, refusal, replay, finalization and gate activation as well as the journey stages. |
| R5-agy_1-02 | High | Applied with correction | §56.1, §56.2 BD-003, §56.5 BD-172 and BD-187, §56.7 | None | The checker fails closed, parses module-specific clauses, checks projected fallback producers and exercises the full branch matrix. |
| R5-agy_1-03 | Medium | Applied | §56.3 BD-026 | None | The initial tool registry includes `rch` and `sbh`, as required by §44.5 and §46.5. |
| R5-agy_1-04 | Medium | Applied with correction | §47.6, §53.1 OPEN-SUB-103, §56.3 BD-603 | None | DSR passes the exact HEAD from the clean candidate worktree. The qualification receipt and the DSR aggregate join by commit and resolved tree. |
| R5-agy_1-05 | Medium | Applied with correction | §47.2, §50.1 G-SUB-10, §56.3 BD-026 | None | Verify licensed normal, build and workspace-member dev closures, including the M2 FD-19 oracle. Resolve the root licence from the actual pinned package source. |
| R5-agy_1-06 | Medium | Applied | §41.5, §41.6, §56.2 BD-005 and BD-007, §56.3 BD-020 and BD-605 | None | Exclude the nested harness workspace explicitly, verify its committed lock, and rerun all six metadata checks on every FrankenSim bump. |
| R5-agy_1-07 | Low | Applied with correction | §44.4, §50.1 G-SUB-07, §56.3 BD-021, App. K PD-252 | None | Both record schemas and close evidence are specified. Fixed-date controls distinguish the due date from the following day and exercise the correctness exception. |
| R5-cc_5-03 | Low | Applied | §2 BET-02, §43.4, §43.5, §46.1, §51, §54.3, §54.10, §56.4 BD-082, App. K | None | KILL-WK-03 explicitly covers admission unavailable at its M1 due date. The host record can precede that date. |
| R5-cc_5-04 | Low | Applied | §43.4, §54.3, §56.4 BD-082 | None | G-WK-07 publishes its own performance result or its own reason for being unmeasured. |
| R5-cc_5-08 | Low | Applied | §47.6, §56.3 BD-027 and BD-603 | None | BD-027 tests its own nonzero status and check log. BD-603 plants an Actions-sourced receipt and a tracked workflow as separate refusals. |
| R5-cc_5-09 | Low | Applied with correction | §54.4 | None | The M2 rows cite G-CLM-72 and KILL-RUNG-40 by ID and phase. |
| R5-cc_5-10 | Low | Merged into R5-agy_1-02 | §56.1, §56.2 BD-003 | None | BD-003 names the R4 and R5 planted manifest families alongside the earlier controls. |

## Corrections and evidence

- **Host routing.** R002 is a compile probe (BD-008). §46.1 denies a live launch under the default host
  rules even when R002 passes. On the R4 graph, BD-082 was not upstream of BD-183, BD-606, BD-081,
  BD-088, BD-097, BD-110 or BD-607. BD-183 is upstream of each other bead whose host form changes.
  BD-079's bounded handler test is the same on every built-worker branch, so it needs no new dependency on
  BD-183. BD-607 consumes BD-081's lab replay on either worker-free path. BD-130, BD-132 and BD-186 keep
  their worker-free journey outcomes and mark their unavailable live arms.
  BD-120 and BD-189 already had unavailable timing forms. Under a measured G-WK-01 miss, live qualification
  receipts require an eligible runner and G-WK-07 keeps its own result under ADR-112.
- **Projection predicates.** On R4 the BD-172 mutation retained the ordinary BD-404 mention after removing it
  from the shelved-input clause. The original checker reported `ALL OK` and exited 0. A wrong scoped seed
  produced `FAILURES` with exit 0. The revised controls alter real clause text and require the intended
  predicate to fire. A distinct producer check resolves §56.5's D-003 producer lists through live projected
  dependencies. BD-187's alternate form is counted only in the widest manifest, which gates durability.
- **DSR contract.** Read-only at `doodlestein_self_releaser@e58169f330`. `dsr:6668–6675, 6727–6735` exposes
  the work-directory option and no candidate argument. `src/quality_gates.sh:252–254, 310–319, 405–407`
  loads static shell commands and runs them in the selected directory under Bash. Lines 157–205, 689 and
  761–770 show the Git-root snapshot and before/after comparison. Lines 673–689 and 732–734 show run-directory
  allocation and export. Lines 827–852 and 867–890 show the snapshot fields, `receipt.json` and exit 1.
  The aggregate contains a Git HEAD within each source snapshot. Integration resolves that commit's tree
  against the qualification receipt. Keep the adapter worktree outside the checked Git root and eligible
  for rch, and keep the run directory and large outputs outside the checked root. Actual DSR hosting stays [U]
  until BD-603.
- **Licence and lock provenance.** At `frankenscipy@f16c708bc`, `Cargo.toml:28–29` declares version 0.5.2
  and MIT, while `crates/fsci-integrate/Cargo.toml:1–7` inherits the licence and declares no licence file.
  The root `LICENSE` SHA-256 is `32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509`,
  the same as at `frankensim@819d36bd96`. §32.5's 0.4.0 sibling checkout serves the FrankenSim loader.
  The M0 test can exercise the later FD-19 dev case using a fixture. Read the six candidate package
  manifests at `frankensim@819d36bd96` and confirmed the nested metadata workspace remains a lock input
  independent of the harness's FD admission. BD-605 plants a stale nested lock.
- **LOC debt.** The proposed fields needed repayment and closure evidence, as well as a deterministic
  evaluation date. The amended PD-252 tests the overdue cutoff below the normal budget threshold, so the
  budget threshold itself cannot make the planted failure appear to pass. The ceiling case retains the
  existing exception for fixes backed by valid debt records.

## Checker runs

| Run | Result |
|---|---|
| `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | Exit 0 and `ALL OK`. 257 beads, 667 edges, 75/75 projections, 29/29 reported negative controls. The two previously missing all-shelved/widest combinations and both no-runner variants passed. |
| R2/R3 in-memory controls | 8/8 refused. Dropping projected D-003 edges or live BD-400 routes orphaned a bead. Cutting BD-178 → BD-143 fired projected recorder ancestry, lost phase ancestry and M2-ready-in-M1 on both composed worker branches. Cutting the BD-558 or BD-562 M2-entry edge fired the early-readiness predicate. |
| R4 in-memory controls | 9/9 refused. The wrong scoped closure and omitted BD-180 release failed. All four module-to-science clause removals and all three record-as-science projections blocked the exit. |
| R5 in-memory controls | 12/12 refused. The non-edge, live-to-live release, live-to-gated dependency, added edge touching gated work, unknown ID, cycle, gated and missing fallback producers, late and missing recorders, missed own exit and broken shelving-record clause all hit their named diagnostics. |
| Separate checker processes fed mutated plan text on stdin | 16/16 exited 1 with the intended diagnostic. Mutations covered the scoped closure and release, four science clauses, BD-180's record clause, NR recorder and form inventory, BD-187's widest form, invalid widest releases and additions, and gated or missing producers. The same process invocation exited 0 on the live plan. |
| `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | Exit 0. No duplicate Appendix K rows, unknown bead dependencies, cycles or topological-order violations. The 21 baseline undefined/provenance reports persisted. |
| `python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews` | Exit 0. 99 entries, zero missing dispositions or citations. |
| `git diff --check` | Exit 0. |

## Counts for consolidation

- 12 dispositions: 5 applied, 6 applied with correction, 1 merged, 0 rejected. Severity denominator is
  2 High, 4 Medium and 6 Low.
- J-DEL minted no IDs and added no ordinary graph edges. Gate, kill, OPEN, refusal, ADR, bead and crate
  register totals are unaffected by this partition. Update the shared plan line count at consolidation.
- The checker matrix changes from 43 projections to 75 and from 16 reported negative controls to 29.
  WK0 has 13 declared forms, WK1 has 7 and the widest D-003 freeze has 5. The host record alone declares
  12 forms. Its union with either worker projection has 16. The M1 live gate count under no-runner is
  derived from the activated arms and must be reported by BD-136.

## Cross-integrator notes

- J-STAT1 owns KILL-RUNG-40's consequences. The §54.4 milestone row only cites its month-12 ID.
  A transient concurrent BD-307 → BD-309 edge produced a WP-40 → WP-41 draw-on mismatch. The edge was
  absent at final verification and the work-package check passed. The M2 topology was left to J-STAT1.
- J-STAT2 owns PD-130 and the passivity/causality wording in the same M2 acceptance row. J-DEL's edit
  there was limited to the G-CLM-72 phase reference. J-EPI's reserved rows were left to that partition.

PASS R5-FIX J-DEL DONE

## 5. Final re-verification

Checked all **88 J-DEL edit locations** by content after the four integration passes. The audit was read-only.

| File | Locations checked | Result |
|---|---:|---|
| `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | 65 | Reconstructed 44 table rows from the R4 base and the final J-DEL replacements. All 44 matched verbatim. The full replacement text at all 21 prose locations matched with whitespace normalized for line wrapping. |
| `planning/tools/check_beads_dag.py` | 23 | Reviewed the full 23-hunk diff against the integration edits and matched 110 distinguishing code lines in their expected hunks. The obsolete patch scaffolding remained absent. |

**Reapplied edits:** none. Every audited change was present.

The consolidated plan passed all 75 projections and 29 built-in negative controls. All 16 mutated plan inputs
exited 1 with the expected diagnostic. The ID check reported no unknown bead dependencies, cycles,
topological-order violations or Appendix K duplicates. The R3X check covered all 99 entries with zero missing
dispositions or citations. `git diff --check` passed.

| Verified file | SHA-256 |
|---|---|
| Plan | `dad53cdb53d9f66e003ec5d6105663f86c315db3b8fc91a0b96fa30d98cba984` |
| Checker | `56232cb3c8ce9150dd8344e4ad86aa5167d2ce1db8c7a9fe8694a783dfc203cf` |

PASS R5-FIX J-DEL REVERIFIED
