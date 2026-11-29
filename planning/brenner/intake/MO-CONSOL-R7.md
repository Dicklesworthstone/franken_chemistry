# Marching order: R7 consolidation (hunks, decidability, registers, counts, residue), then a cross-family check

Two roles run in sequence:
- **C-R7** (Gemini) consolidates the R7 fix pass over the whole plan.
- **V-R7** (Claude) then checks the hunks that Gemini wrote: F-GEM's and C-R7's own.

The roles follow capacity. The Claude account is near its weekly limit, so the long consolidation runs on Gemini.
Each role still checks the other family's work.

Work in the repo `/Users/jemanuel/projects/franken_chemistry`. The plan is `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`;
read it in parts. Usage limits are tight: work directly and run at most two subagents at once.

**Read first, in this order:**

1. `AGENTS.md`.
2. `planning/reviews/R7_FIX_INTEGRATION_BRIEF.md`. Its hard rules and reconciliation rules bind you.
3. The five fix logs `planning/reviews/R7_FIX_F-*_LOG.md`, especially:
   - the decidability statements;
   - the corrections;
   - "counts affected";
   - "cross-integrator notes".
4. The five reviews `planning/reviews/R7_*.md`, as needed to check a disposition.

**Context.** Round R7 combined a fresh review with the entry-by-entry audit of the R6X integration. It found
55 findings (12 High, 28 Medium, 15 Low). Five integrators applied them:

| Integrator | Family | Findings |
|---|---|---|
| F-SCI-A | Claude | R7-agy_1-02, -03, -04, -10, -11, -12; R7-cc_9-09 |
| F-SCI-B | Claude | R7-agy_1-01, -05, -06, -07, -08, -09, -13, -14; R7-cc_9-06, -07, -10 |
| F-STAT | Claude | R7-cc_7-02 … -12; R7-cc_9-02, -03, -04, -05, -11 |
| F-GEM | Gemini | R7-cc_8-01 … -08; R7-cc_7-01; R7-cc_9-01 |
| F-GOV | Claude | every R7-agy_2 finding; R7-cc_9-08 |

F-STAT took Claude-found findings because Codex is limited until 2026-12-05. C-R7's review of F-STAT's hunks is
therefore also the independent audit of its dispositions (task 1).

Before their work the plan was `planning/reviews/snapshots/PLAN_R6X.md` (commit `daa9f03`). Their re-verified work
is commit `9f6da02`. To see everything they changed, run
`git diff daa9f03 9f6da02 -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/tools/`.

## C-R7 (Gemini): tasks

1. **Review every integrator edit against its finding,** hunk by hunk. Check five things:
   - Does it do what the log claims?
   - Is it coherent with the rest of the plan and with the other integrators' edits?
   - Does it loosen no epistemic rule?
   - Is it the smallest sufficient fix?
   - Does it keep the architecture R6X asked to preserve?

   Pay most attention to the High findings and to every new mechanism (arm, fixture, PD, field, edge or bead). In
   R5, R6 and R7, most High findings sat in text the previous fix pass had added. Correct a fix that is wrong,
   incomplete or needlessly large, and state why. For F-STAT, also judge each disposition (`Applied`, `Applied with
   correction`, `Rejected`, `Merged`) against its finding.
2. **Check every decidability statement.** For each test the integrators added or changed:
   - recompute (i) the defect's failing outcome and (ii) the honest arm's passing outcome, with python3 under
     `$TMPDIR/c-r7/`;
   - confirm (iii) that the plan states the decision rule exactly as the log does.

   A test with no statement, or with a statement that does not hold, is a finding for you to fix.
3. **Check the reconciliation rules.** Each shared concept must have exactly one owning definition, which the others
   cite.
4. **Verify every "cross-integrator notes" item.** Apply each one, or record why none is needed.
5. **Check for concurrent-write losses.** For every finding, confirm that the final plan carries the change its log
   describes. A log claim with no matching plan text is a lost edit: reapply it.
   - Each integrator's content-check script is in the repository: `planning/reviews/r7_verify/*.py` and
     `planning/reviews/R7_FIX_F-STAT_reverify.py`. Run each from the repository root as
     `python3 -I <script> COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. At commit `9f6da02` all five pass. Rerun them
     after your own edits; any failure is an edit of yours that undid an integrator's.
   - Integrators re-verified as they finished, so an edit made after a re-verification is caught only by this
     rerun.
6. **Walk §56 as the importer will see it.** Every bead whose row or "Done when" changed must be satisfiable by its
   ancestors under the default hosts, or name the branch record that covers it.
   - Run `python3 -I planning/tools/plan_beads_parse.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, or the
     equivalent import, and confirm that no row is malformed.
   - Confirm that each changed bead parses with its BD id, dependencies, work package and Done-when intact.
7. **Recount every stated count from the text itself,** never from the logs, and correct it. Write a counter under
   `$TMPDIR/c-r7/` and record its output. Recount:
   - the App. K total and family headers;
   - §50.0 and §51.0;
   - §53.0 and the §53.2 owner packet;
   - §29.6 and the glossary;
   - §48.0 and §48.14;
   - the Part VIII and Part IX maps;
   - §56's bead and edge counts and the §56.1 chain-length and component sentences;
   - every count in the Part 0 and Part I summaries.
8. **§0.6.1 and the version row.**
   - Fill in the R7 row: the five reviewers and their verdicts, the findings by severity, the five integrators with
     their dispositions, this consolidation, and the churn PLAN_R6X → your final line count, with bead and edge
     counts.
   - The version row becomes 0.9, incorporating R1–R7 and R6X.
9. **Residue sweep** for every rule R7 replaced. Fix true residue and leave correct uses alone. At minimum check:
   - `V·dp/dt` as the general pressure term;
   - R = 8.314 with fewer digits than the constant of record;
   - a thermal Biot number as the only lumped-film test;
   - "capsule damage stays a hypothesis" against INV-RUNG-490;
   - every new kill and gate on the milestone lists the §54.0 rule 2 requires. F-SCI-B reports the same gap at M4,
     outside its partition: KILL-GYM-510, -511 and -530 … -533 trigger by the M4 exit, but are absent from §54.0's
     M4 kills cell, §54.6's kill row and §54.12's Month-24 row (`R7_FIX_F-SCI-B_LOG.md` §5, note 2). Apply rule 2
     there;
   - `IdentifiedResult` defined in more than one place;
   - a marginal-only crossing bound stated for combinations it does not cover;
   - every build on a default host made `Unavailable`;
   - an arm owned by a bead whose ancestors lack the records it exercises.

**Rules.**
- Edit the plan with targeted exact-string edits only: the `replace` tool with an exact `old_string`. Never use
  `write_file`, scripts, `sed -i` or whole-file rewrites.
- Never delete any file.
- Do not loosen any epistemic rule, reduce scope or renumber IDs.
- New IDs only if a fix truly needs them: block 735–744 (PD-530–534), each with its register row and an App. K row.

**Finish.**
1. Run the checkers below.
2. Write `planning/reviews/R7_CONSOLIDATION_LOG.md`. It holds the hunk review, the decidability check, the
   reconciliation check, the cross-integrator items, the presence check, the §56 walk, the counts table, the residue
   sweep and the checker outputs.
3. End it with the line `PASS C-R7 DONE planning/reviews/R7_CONSOLIDATION_LOG.md`.

## V-R7 (Claude): tasks

After C-R7 finishes, check every hunk that a Gemini agent wrote in this pass: F-GEM's and C-R7's. `git diff daa9f03 -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` shows the whole pass; the logs say
which integrator wrote which hunk.

1. **F-GEM's dispositions.** For each of its findings, judge whether the disposition (`Applied`, `Applied with
   correction`, `Rejected`, `Merged`) is right, and whether its decidability statements hold. Recompute them with
   your own code.
2. **New text, fresh eyes.** For every new mechanism in those hunks, ask whether an implementer following it would:
   - build the wrong thing;
   - hit a contradiction it cannot resolve;
   - be unable to satisfy a bead's "Done when";
   - or produce a claim the epistemic contract forbids.

   Each such case is High. Check every new number with python3.
3. **Severity.** Use MO-07's scale. Do not inflate a severity to be useful, or deflate one to converge. A clean
   result is a valid result.

Write `planning/reviews/R7_VERIFY_cc.md` with:
- a verdict: no High, or the High findings;
- a table: hunk or finding | verdict | evidence;
- for each finding, the exact current text and its exact replacement.

Do not edit the plan. End the file with the line `PASS V-R7 DONE planning/reviews/R7_VERIFY_cc.md`.

## Addendum (sent to C-R7 during its run)

V-R7 part 1 (Claude) checked F-GEM's hunks at `9f6da02` and found no High; it found 3 Medium and 5 Low
(`planning/reviews/R7_VERIFY_cc.md`, Part 1).
- C-R7 verifies and applies V-R7-01 … V-R7-07 (plan edits), recording each in its log.
- For V-R7-08 (a tool gap), C-R7 either adds the missing in-memory negative controls to
  `planning/tools/check_beads_dag.py`, recording the mutated-plan and real-plan runs, or rewords §56.1 and BD-003 so
  that they claim only what the checker does.
- V-R7 part 2 then checks C-R7's hunks, including these.

## Checkers

- `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`
- `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md; echo exit=$?`
- `python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews`
- `python3 -I planning/tools/r6x_coverage.py planning/reviews/R6X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews; echo exit=$?`
- Code fences balanced.
