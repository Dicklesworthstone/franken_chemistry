# PRP cycle 1 FIX3 re-check · agy_v1

**Verdict.** Zero open findings (0 High, 0 Medium, 0 Low). All five findings in `PRP_RECHECK2_cc_v8.md` — one Medium
(`M1`) and four Low (`L1`–`L4`) — are completely and accurately fixed in the live plan (`dc86cd9`, unchanged in the
working tree) and in live `br`. Each bead fix is complete across steps, tests, failure tables, Done when, evidence and
acceptance; no superseded acceptance item is left live in conflict with its replacement; no scope or epistemic rule
was narrowed; and §26.6 now states the same `KILL-GYM-151` and `KILL-GYM-152` conditions as §51.1 word for word.

**Scope.** I read `AGENTS.md`, `POLISH_PROPOSALS_BRIEF.md`, `D1_PROPOSALS_BRIEF.md` (with `R1_PROPOSALS_BRIEF.md` and
`R2_PROPOSALS_BRIEF.md`), `PRP_RECHECK2_cc_v8.md`, `PRP_FIX3_cc_v8.md`, the relevant `PRP_PROPOSALS.md` entries
(PRP-027, PRP-046, PRP-052) and the live plan sections (§10.5–§10.6, §26.6, §32.5, §41.5, §44.5, §48.2, §50.1–§50.2,
§51.1, §54.10, §56.0–§56.6 and App. K) to decide independently what each finding requires. I then inspected the plan
hunk in `dc86cd9` (and verified no plan diff since `dc86cd9`) and read the live text of all four issues
`PRP_FIX3_cc_v8.md` names with `RUST_LOG=error br show <id> --json --lock-timeout 60000 --no-auto-import
--no-auto-flush`: `BD-456.07` (`fc-bd-456-2c15.7`), `BD-181.02` (`fc-bd-181-cvn.2`), `FW-24.10` (`fc-fw-24-xpuv.10`)
and `BD-500.06` (`fc-bd-500-mbts.6`). I diffed each against pre-FIX3 (`658ee20`) and `dc86cd9`, confirmed exact match
between `dc86cd9`, working-tree `.beads/issues.jsonl` and live `br`, and checked parent containers, close-outs
(`BD-456.09`, `BD-500.08`, `BD-181.07`, `FW-24.13`), siblings (`BD-181.01/.03/.04/.05/.06`, `BD-456.01–.08`,
`BD-500.01–.07`), `FW-10.10`, `FW-38.11` and tracker-wide occurrences of `tree hash`, `KILL-GYM-151`, `KILL-GYM-152`
and `(beads D1; beads PRP)`.

I checked all `ROUND_*_*.md` logs newer than `dc86cd9` (`ROUND_12_cc_p15.md` in `0266b66`, finished
`ROUND_7_cc_p14.md`, and active `ROUND_9_cc_p13.md` and `ROUND_12_cc_p16.md`). At a final live read at 08:06:39 UTC
all four target issues still stood at their FIX3 timestamps (07:26:56–07:26:58 UTC), with unchanged statuses and
dependency counts. `ROUND_7_cc_p14.md` reviewed `BD-181` after FIX3 (07:49 UTC), making wording-only updates to
`BD-181` Evidence and `BD-181.05` Plan references (§32.5/§41.5 alignment) and leaving `BD-181.02` unchanged.
`ROUND_12_cc_p15.md` reviewed `FW-24` after FIX3 (wording-only on `FW-24.05`), leaving `FW-24.10` unchanged.
`ROUND_12_cc_p16.md` had not yet reached `BD-500` or `BD-456`.

## Open findings

None (0 High, 0 Medium, 0 Low).

## Checks of cc_v8's five findings

| cc_v8 | Result |
|---|---|
| M1 | **Fixed (`BD-456.07`, `fc-bd-456-2c15.7`, 07:26:56 UTC).** Step 3 drops `[U: entry form; default: gate id plus gate-record id]` and fixes each entry to §48.2's PRP-046 rule (one entry per gate arm or rule, naming its id, its planted defect where it has one, and its test names; only formatting syntax stays `[U]`), assigning entry checks to this bead's local read-back test and heading checks to `xtask check-contracts`. The Unit bullet specifies the local conformance read-back across both `fchem-vv/CONTRACT.md` (one entry per `G-DATA-04` extended arm and per `G-DATA-70` arm beside `BD-456.02/.05`'s CG5-01 rows) and `fchem-gym/CONTRACT.md` (`BD-456.01`'s contracts and both gates), with each entry citing id, planted defect where it has one (arm table: `PD-432`, `PD-177`, `PD-430`, improper scorers, CRPS on quantile-only, crossing repair) and test names; a planted list missing an arm, planted defect or test name fails, complete lists pass, and `xtask check-contracts` checks headings (§44.5, §48.2). The Failure table adds the missing-field row (`Local read-back fails; the entry is restored (§48.2)`). Done when and Evidence name both the local read-back result and the `check-contracts` heading check. Items 1–6 stay unchanged and in order; new item 7 explicitly supersedes item 5's `"entry form [U]"` and, for entry content, item 6's `"pass xtask check-contracts read-back"`. `GateKind` read-back from `BD-505`, all six gate arms, `PD-177`/`PD-430`/`PD-432`, tolerances, `ADR-074` citations and CG5-01 rows are preserved. Status (`open`) and deps (5) are unchanged. |
| L1 | **Fixed (plan §26.6 L5699–5700, commit `dc86cd9`).** The single plan hunk (`@@ -5696,8 +5696,8 @@`, unchanged in the working tree) aligns both rows with §51.1 L12549–12550. Programmatic comparison confirms byte-for-byte identity up to `(E036`: `KILL-GYM-151` now reads `"By the M4 exit G-GYM-61 has not passed on its planted worlds, or no recorded J-A or J-B campaign decision cites an envelope cell or a robust-front flag"`, and `KILL-GYM-152` now reads `"By the M4 exit G-GYM-62 has not passed on its planted worlds, or no physical measurement chosen by \`study.identify\` has identified a parameter combination that the gap-ladder design left flat"`. Both fallbacks (`per-candidate verdicts only`; `designs from the gap ladder only`) and prior citations survive, with `; beads PRP` appended. No new ID was minted, Appendix K L16279–16280 and §54.9 L13187–13188 remain consistent, and a tracker-wide sweep confirms no live bead quotes a weaker predicate (`FW-10.10` and `FW-38.11` match §51.1). |
| L2 | **Fixed (`BD-181.02`, `fc-bd-181-cvn.2`, 07:26:58 UTC).** End-to-end and logging replaces `` `inputs` the clone tree hash `` with `` `inputs` the clone's §41.5 `deps_clone_blake3` tracked-file hash `` (reflowed within 118 columns), and Plan references add `§41.5`. Steps, restoration property, failure table, Done when, evidence and acceptance items 1–4 require no change and remain consistent (no acceptance item named a tree hash). Sibling and tracker-wide checks confirm no unintended `tree hash` remains in `BD-181` (only `BD-181.01`'s planted negative control rejecting a substituted Git tree hash, plus legitimate Git-tree checks in `BD-073.05` and `BD-603`/`BD-603.04`). R7 `cc_p14` later left `BD-181.02` unchanged and brought `BD-181` Evidence and `BD-181.05` Plan references into alignment with §32.5/§41.5. Status (`open`) and deps (2) are unchanged. |
| L3 | **Fixed (`FW-24.10`, `fc-fw-24-xpuv.10`, 07:26:58 UTC).** Step 7 restores `(beads D1)` after `"recorded beside them"` and ends the quote `"(beads PRP)"`. After line-wrap whitespace normalization, the 682-character quoted span occurs verbatim in plan §54.10 L13213, so acceptance item 7's verbatim claim now holds. Step 7's cap-state logic, the 24-month cap property test, failure rows, Done when and acceptance items 1–7 (with item 7 explicitly superseding items 5–6 on the §54.10 cap rule) remain intact, preserving both incomplete-open-row (`UNMEASURED-KILLED`/`Unavailable`) and completed-before-M4 measured dispositions (never `MEASURED-MISS` without a measured miss). Tracker-wide check confirms `(beads D1; beads PRP)` appears only outside §54.10 quotes in `FW-31.06`, `FW-32.10`, `FW-33.08` and `FW-34.09` (whose inner §54.10 quotes match L13213 verbatim) and in an unrelated `G-GYM-103` line of `FW-44.08`. R12 `cc_p15` left `FW-24.10` unchanged. Status (`open`) and deps (5) are unchanged. |
| L4 | **Fixed (`BD-500.06`, `fc-bd-500-mbts.6`, 07:26:57 UTC).** Step 3 updates the truncated §48.2 quote to the full amended 240-character text (verbatim match to L11558–11560), drops the per-gate `[U: the entry's form …]` bracket and requires one entry per `G-CLM-80` arm (all four arms, each with id, planted defect — `PD-182` on the FDR-for-FWER arm and the others as in the arm table — and pair-test name) in both `fchem-vv/CONTRACT.md` and `fchem-claim/CONTRACT.md`, leaving only formatting syntax `[U]` (default: beside the `## Determinism class` table). The Unit bullet specifies a local read-back test over each arm entry in both files that fails a planted list missing an arm, planted defect or test name and passes complete lists, with `check-contracts` checking headings. A matching failure row is added, Done when and Evidence are updated, and new item 7 clarifies item 5's conformance listing (items 1–6 unchanged and in order; item 6 already supersedes item 5's `GateKind` declaration, and item 5's conformance text does not conflict with item 7). `GateKind` read-back from `BD-505`, all four `LivenessPair` arms and `PD-182` are preserved. Status (`open`) and deps (4) are unchanged. |

No §56 container, plan bead row or dependency edge changed, no scope or epistemic rule was narrowed, and no superseded
acceptance item is left live in conflict with its replacement. Minor non-blocking citation/wording residue noted
without opening a finding: `BD-500.06` item 7 closes `"check-contracts checks the headings (§48.2)"` rather than
`(§44.5, §48.2)` and its Plan references omit `§44.5` (though `BD-022` is in Inputs and Plan references), and its
Evidence cites the two `CONTRACT.md` diffs and the local read-back result without repeating `check-contracts` heading
output (already required by Unit, Done when and items 5 and 7).

## Read-only checks

- `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: `ALL OK` (258 beads,
  694 edges, chains 7/27/42/52, 75/75 projections OK, all negative controls refused).
- `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: 1,883 defined, 1,812
  referenced, 21 known undefined provenance references, `dup_in_K=0`, `cycles=0`, `topo_order_violations=0`.
- `python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews`:
  99 entries, 0 missing.
- `git diff dc86cd9 -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: empty; `git show dc86cd9 -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`
  contains only the two-line §26.6 hunk (L5699–5700).
- Prose wrap check over the four edited issue descriptions: 0 prose lines exceed 118 columns.
- `import_beads.py verify` was not run (read-only scope; `verify` rewrites generated files); `PRP_FIX3_cc_v8.md`
  records `VERIFY OK` and `lint` 0 problems. Nothing in the plan or `br` was edited, `--force` was never passed,
  nothing was committed and no file was deleted.

PASS PRP RECHECK3 agy_v1 DONE
