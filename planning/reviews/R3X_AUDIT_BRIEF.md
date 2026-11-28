# Second-pass audit: is every R3X deep-review entry fully and optimally reflected?

## Context

**Plan.** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (14,476 lines,
1.9 MB). It is byte-identical to `planning/reviews/snapshots/PLAN_R3.md`, so cite line numbers from either. Read it
in parts; `grep -n '^#'` gives the structure.

**Review.** `planning/reviews/R3X_deep_review_external.md` (99 entries). It was written against
`snapshots/PLAN_R2.md`, so its line numbers refer to R2.

- Each entry has a **Location**, an **Issue** or **Problem**, a **Proposed revision**, and usually an **Acceptance
  test**.
- The review also has non-entry sections: "The central contract change" (three normative replacements), "Minor
  scientific/document defects", "Additional consistency corrections", Part VI (the revision program), Part VII
  (data leads), and Part VIII (recomputed examples, and "corrections and checks that should survive").

**The owner's binding instruction:** "reflect ALL of that in revising the comprehensive plan in-place". The owner now
asks for a pass that ensures everything was fixed and that the feedback is reflected **optimally**.

**What already happened:**

- Seven integrators applied the review. Their logs are `planning/reviews/R3X_I-*_INTEGRATION.md`, and their rules
  are in `DEEP_REVIEW_INTEGRATION_BRIEF.md`.
- Two consolidators followed (`CONSOLIDATION_C-GRAPH_LOG.md`, `CONSOLIDATION_C-REG_LOG.md`).
- A fresh reviewer has already found defects in the result (`planning/reviews/R4_cc_4.md`). Do not re-report its
  findings R4-cc_4-01…10; cite them if your entry is affected. Treat them as known, and extend them only with new
  evidence or new locations.

The coverage script only proved each entry left *some* trace. Your job is to prove, entry by entry, that the trace is
complete and correct.

## For every entry you own, determine

1. **Normative implementation.** The proposed revision, or the integrator's documented correction of it, is stated as
   a binding rule, type, gate or design in the right section. A mention, a cross-reference, or "see R3X" does not
   count.
2. **Acceptance test.** The entry's acceptance test exists as an executable gate, planted defect (PD) or honest
   control, golden fixture (GF), or bead "Done when", with the right phase. Name the ID. If it is missing, write it.
3. **No residue.** Grep the whole plan for the *old* concept, wording, number, inequality, type or rule the entry
   replaces, including Part 0/I summaries, tables, Part IX beads, appendices, glossary and Appendix K descriptions.
   Every surviving contradiction is a finding. This is where the integration most likely failed: R4-cc_4-01 found
   "weakest input wins on every axis" surviving for permissions after EP-02/EP-03 were integrated.
4. **Correction check.** If the integrator marked the entry "Applied with correction", re-verify the correction
   independently: python3 for numbers, read-only code (`git -C /Users/jemanuel/projects/<repo> show <rev>:<path>`)
   for code claims. Say whether the correction is right, and whether it lost part of the review's intent.
5. **Optimality.** Is this the best reflection of the entry? For example:
   - an ambitious addition reduced to a vague roadmap row;
   - a type-level protection implemented only as prose;
   - a rule placed where implementers would not find it;
   - a weaker version than the review proposed, with no stated reason;
   - an over-broad version that loosens epistemics.
6. **Consistency with other entries.** For example, the selection policy (EP-01) must be carried by the grants
   (EP-02), endpoint validation (EP-03) and VOI (EP-16/17).

Also check the review's own **"Independently checked mathematics that should remain"** and **Part VIII
"corrections and checks that should survive"** lists for your area. Those items must still be intact. Integrators
must not have "fixed" something the review said was right.

## Rules

- **Read-only.** Do not edit the plan or any file except your own audit file. Never delete any file. Put any helper
  scripts under `$TMPDIR/<your-id>/` (mkdir -p).
- **Every finding must be directly applicable.** Give the plan line, the exact current text, copied verbatim and long
  enough to be unique, and the exact replacement text in the plan's style:
  - FACT/DESIGN/TARGET/OPEN labels;
  - prose wrapped at about 118 characters;
  - "(R3X review, <id>)" where provenance helps.
  Where a new ID is needed, use your audit block (below); a later integrator will mint it.
- **Severities:**
  - **High:** an entry not normatively implemented; a surviving contradiction that an implementer would follow;
    a wrong correction; or a missing acceptance test for a definite error.
  - **Medium:** a partial or suboptimal reflection, or residue in summaries.
  - **Low:** wording or citations.
- Report a clean entry as clean, in one line. Do not manufacture findings; a checked "fully reflected" is a valid
  result.

## New-ID blocks for proposed fixes

Use these only in your proposed text: V1 → 120–129, V2 → 130–139, V3 → 140–149 (PD-220…229), V4 → 150–159
(PD-230…239), V5 → 160–169 (PD-240…249), V6 → 170–179 (PD-250…259), V7 → 180–189 (PD-260…269). Before using a
number, grep to confirm it is unused.

## Output

Write `planning/reviews/R3X_AUDIT_<your-id>.md` with:

1. **A verdict table**, one row per entry you own: entry | verdict (FULLY REFLECTED / GAP / RESIDUE / WRONG /
   SUBOPTIMAL) | where it landed (§ and IDs) | acceptance test ID(s) | finding ids.
2. **Findings:** `R3XA-<your-id>-NN` | severity | entry | plan line | problem | exact old text | exact new text.
3. **A residue-sweep appendix:** each grep you ran, its hit count, and its disposition.

Final reply: at most 8 lines, giving verdict counts and the top findings.
