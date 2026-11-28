# Marching order: R4 consolidation, C-REG (registers, counts, residue)

You are consolidator **C-REG** for round R4 of the FrankenChemistry plan. Work in the repo
`/Users/jemanuel/projects/franken_chemistry`; the plan is `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, about 15,025
lines. Read it in parts.

**Read first, in this order:**

1. `AGENTS.md`.
2. `planning/reviews/R4_FIX_INTEGRATION_BRIEF.md`. Its hard rules bind you.
3. `planning/reviews/R4_CONSOLIDATION_NOTES.md`.
4. All ten logs `planning/reviews/R4_FIX_I-*_LOG.md`, especially their "counts affected" and "cross-integrator
   notes" sections.

**Context.** Ten integrators applied 156 findings: the R3X second-pass audit `R3X_AUDIT_V1…V7.md` and the R4 reviews
`R4_cc_4.md` and `R4_agy_1.md`. Their work is committed as `3f060fa`, and `git diff 3f060fa` shows anything changed
since. All checkers pass. An earlier C-REG attempt stopped part-way, with no log, on a usage limit. It may have
corrected a few counts already. Recount everything from the text itself, so redoing its work is harmless. A second
consolidator, **C-GRAPH** (Codex pane), works concurrently and owns §54, §55 and §56 (the milestones, work packages
and bead table). Do not edit those three sections. Put anything in them in your log for C-GRAPH.

**Your region:** everything except §54–§56. That includes Parts 0–VIII, §0.6.1, the glossary (App. A), App. J,
App. K and §29.6.

## Tasks

1. **Recount every stated count from the text itself,** never from the logs, and correct it. Write a small python3
   counter under `$TMPDIR/c-reg/` and record its output in your log. The counts are:
   - the App. K total and every family header (G, PD, KILL, BET, OPEN, INV, FCHEM and so on);
   - the §50 and §51.0 totals, and §51.0's per-family counts;
   - §53's OPEN counts;
   - §29.6's catalogue totals (canonical codes, area rows);
   - the glossary term count;
   - the §48 section-map counts, such as "108 planted defects";
   - every count in the Part 0 and Part I summaries.
2. **Work through items 2, 3c, 3d, 7, 8, 9, 11, 13 and 14 of `R4_CONSOLIDATION_NOTES.md`.**
   - Item 2 covers §47.2 only; the BD-026 row belongs to C-GRAPH.
   - **3c, KILL-RUNG-03 / BET-07:** rewrite this utility kill the way V2-01 rewrote KILL-RUNG-01, so that it never
     removes a grant.
   - **7, §0.6.1:**
     - the snapshot list becomes R0–R4 (PLAN_R4 is the plan after this consolidation);
     - correct the R3X line figure and the bead count;
     - add an R4 row: reviewers agy_1 and cc_4, both NOT STEADY with 18 findings; the second-pass audit V1–V7 with
       138 findings; 156 integrated by ten integrators, with dispositions summarized from the logs; and this
       consolidation;
     - R5 stays "Pending";
     - this closes R4-cc_4-10.
   - **11, chatter sweep:** convert review-process tags to the plan's provenance style.
3. **Verify every "cross-integrator notes" item in all ten logs that falls in your region.** Apply any still
   unaddressed, or record why none is needed.
4. **Residue sweep across your region.** Fix true residue and leave correct uses alone. Sweep for:
   - "weakest input wins" used for permissions;
   - "beating a cheaper null" as an admission rule;
   - "deciding measurement" without "or experiment set / irreducible-ambiguity";
   - "measured card" for fitted cards;
   - `RunReceipt` ancestry bans;
   - a single weakest-wins determinism class;
   - "no DUR4 under a 24-month cap";
   - a hard-coded "≥ 59";
   - unqualified service-life kills;
   - PU cure kinetics through the bridge;
   - "max permission" columns.

## Rules

- Edit the plan with targeted exact-string edits only (the Edit tool). Never use scripts, `sed -i` or whole-file
  rewrites.
- Never delete any file.
- Do not loosen any epistemic rule. Do not renumber IDs.
- New IDs only if a fix truly needs them: block 290–299 (PD-320–324), each with its register row and an App. K row.

## Finish

Run:

- `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`
- `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`
- `python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews`

Also check that the code fences are balanced.

Write `planning/reviews/R4_CONSOLIDATION_C-REG_LOG.md` with:

- the counts table (old → new);
- every notes item and its disposition;
- the cross-integrator items and their dispositions;
- the residue sweep: each grep, its hit count and the disposition;
- items for C-GRAPH;
- the checker outputs.

End the log with a final line: `PASS C-REG DONE planning/reviews/R4_CONSOLIDATION_C-REG_LOG.md`.
