# Consolidation pass after R3 and R3X integration

## Context

**Plan.** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (14,392 lines,
1.89 MB). Read it in parts; `grep -n '^#'` gives the structure.

**Two consolidators work at once, on disjoint regions.**

| Consolidator | Owns | Must not touch |
|---|---|---|
| C-GRAPH | Task 1 only: §55 and §56 (beads, "Draws on", §56.1 graph facts, §56.6), plus §54 text that states bead-graph facts or fallback-branch wiring | §54.11 crate rows, registers, Appendices, §29.6 |
| C-REG | Tasks 2–8: registers, counts, Appendix K, §29.6, the crate schedule (§44, §44.3, §54.11), Appendices A/F/J, sweeps, collisions, traceability, glossary, hygiene, everywhere outside §55–§56 | §55 and §56 |

- C-GRAPH adds edges only, never beads, so the bead count stays 257.
- If a terminology sweep (Task 4) finds a hit inside §55–§56, C-REG lists it in its log instead of editing it, and
  C-GRAPH fixes it there.
- If an Edit fails because the file changed, re-read that region and retry.

**Baseline from the lead's checks:**

- **Bead graph:** beads=257, edges=630, unknown_deps=0, cycles=0, topo_order_violations=0.
- **Sinks** not named as exits: BD-454, BD-457, BD-458, BD-554, BD-556, BD-562.
- **Undefined IDs:** 21, all known provenance false positives (UA-1…9, BET-1/2/7, NL-1/4/8, GF-1, AN-001, G-FC-4,
  OPEN-GYM-1, OPEN-OWN-LAB/RIDER).
- **Appendix K duplicates:** 0.
- **R3X coverage:** every entry has a disposition in its owner's log. Four entries lack a plan citation: A04, A05,
  A09, A10.

ID checker:
`python3 /Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/395f2f7d-bc20-42e3-902f-30854d7a1c3c/scratchpad/plan_parts/tools/check_plan_ids.py <plan>`.

**What happened.** Eight integrators edited the plan, seven of them concurrently. Their logs are in
`/Users/jemanuel/projects/franken_chemistry/planning/reviews/`:

- `R3_agy_1_INTEGRATION.md`, covering review round R3.
- `R3X_I-A_INTEGRATION.md`, `R3X_I-S1_INTEGRATION.md`, `R3X_I-S2_INTEGRATION.md`, `R3X_I-EP1_INTEGRATION.md`,
  `R3X_I-EP2_INTEGRATION.md`, `R3X_I-D_INTEGRATION.md` and `R3X_I-AR_INTEGRATION.md`, covering an external deep
  review of 99 entries (`R3X_deep_review_external.md`). Their shared rules are in `DEEP_REVIEW_INTEGRATION_BRIEF.md`.

By rule, none of them edited counts, summaries, §55.1 "Draws on" or the §56.1 graph facts. Each log ends with
"consolidation notes"; read every one of them first.

Your job is to make the plan internally consistent again, without changing any decision the integrators made.

## Tasks

1. **Bead graph (§56).**
   - Parse every bead table.
   - Every dependency must exist, and the table order must be topological.
   - No cycles.
   - No orphans: every new bead (BD-194…, BD-300…, BD-350…, BD-400…, BD-450…, BD-500…, BD-550…, BD-600…) must feed
     a later bead or be named as a milestone exit. Wire each orphan to the correct phase-exit record bead (e.g.
     BD-075 for G-WEDGE-00, BD-142 for G-WEDGE-01, BD-180 for G-WEDGE-02), or to the bead that consumes its output,
     based on what the bead delivers and which phase its gates belong to. Never wire in a way that creates a cycle,
     or that pulls M2 work into an M0 or M1 exit.
   - Re-verify the fallback branches that `R2_cod_1_INTEGRATION.md` and `R3_agy_1_INTEGRATION.md` made executable:
     worker never built, worker built but not admitted, D-003 freeze, and their combinations.
   - Regenerate §55.1 "Draws on" from the bead edges.
   - Regenerate §56.1's graph facts: counts, sources, sinks, longest chains.
   - Use your own python3 script in a scratch dir under `$TMPDIR`.
2. **Registers and counts.** Recount from the actual rows and fix every stated count, including:
   - Appendix K: every group header count and the total. Every ID defined in the plan must appear in K exactly once.
     Add missing rows, merge duplicates, and keep K's stated rule for WP and BD.
   - §50, §51 and §53 summary counts; the §50.3 G-VV count; the §53.2 owner-packet list, now including the new
     OPEN-OWN-4x.
   - The §44 crate count, the §44.3 creation schedule (crates by month 2, 6, 12 and 18) and §54.11. `fchem-process`
     and any I-AR crate must have consistent crate numbers.
   - Appendix F (the upstream-ask list, now including the new UA-*) and Appendix J (ADRs, including ADR-040…119
     blocks).
3. **Refusal catalogue (§29.6).** Merge the duplicate area rows the integrators added, e.g. the separate ID and IO
   rows I-D mentions. Every FCHEM-* code used anywhere appears exactly once, with its area and owner. Appendix K's
   FCHEM group follows §29.6.
4. **Terminology sweeps.** I-EP1 changed "Rank-capped" to "Rank-only" and `permission_ceiling` to `permitted_uses`,
   and replaced the permission ladder with operation-specific grants. Grep the whole plan, including Part IX,
   appendices and glossary, for leftovers and fix them consistently. Do the same for any other renamed term the logs
   list.
5. **Numbering collisions.** Find and fix appendix subsection collisions (e.g. App. E.21–E.23), duplicated section
   numbers (e.g. new §20A, §28A, §16.8, §16.9), and any ID defined twice with different meanings. Renumber only the
   newer duplicate, and update its references.
6. **Traceability.** For each of the 99 deep-review entries (S01–S23, EP-01–EP-27, D01–D14, AR01–AR25, A01–A10),
   make sure the plan carries at least one "(R3X review, <id>)" citation at the main place where the entry landed.
   Use the integrators' logs to locate it. Then run
   `python3 /Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/395f2f7d-bc20-42e3-902f-30854d7a1c3c/scratchpad/plan_parts/tools/r3x_coverage.py /Users/jemanuel/projects/franken_chemistry/planning/reviews/R3X_deep_review_external.md /Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md /Users/jemanuel/projects/franken_chemistry/planning/reviews`
   and get both "missing" lists to zero. If an entry has no disposition in any log, report it; do not invent one.
7. **Glossary (Appendix A).** Add entries for the major new terms, including ProcessModel/SRP, EndpointValidation,
   ComposedEvidence, operation-specific grant, selection policy, mobile-species inventory, scientific capsule,
   coupling namespace and three scorecards.
8. **Hygiene.**
   - Balanced code fences; table rows whose cell counts match their headers.
   - No review-process chatter in plan prose.
   - Prose wrapped at about 118 characters where you touch it.
   - No duplicated paragraphs from concurrent edits.

## Rules

- Edit ONLY with the Edit tool, as targeted exact-string replacements. Never rewrite the file with a script, Write,
  sed -i or redirection.
- Never delete any file. All repositories are read-only. Write only the plan and your log.
- Do not change design decisions. If two integrators contradict each other on substance, do not pick a winner
  silently. Choose the reading that is more fail-closed, and list it in the log under "substantive conflicts for the
  lead".

## Log and final reply

Write your log to `/Users/jemanuel/projects/franken_chemistry/planning/reviews/CONSOLIDATION_<C-GRAPH|C-REG>_LOG.md`.
Include whichever of these apply to your region:

- every count changed (old → new);
- the orphans wired, with the edges added;
- the collisions fixed;
- the sweeps, with hit counts;
- the coverage-script output before and after;
- the final DAG check;
- substantive conflicts for the lead.

Final reply: at most 10 lines.
