# Marching order: Phase 7 fresh-eyes plan review, round R3 (convergence check)

Session `RS-20261127-how-should-frankenchemistry-be`. Coordination: ntm-inbox. Every repository is read-only to you,
including FrankenSim and the sibling franken_* projects. Never delete any file, including temp files you create. Write
only your own output file.

**Plan under review:** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`,
about 10,200 lines. Read it in parts; the ID index is Appendix K and the glossary is Appendix A.

**What changed since R2.** Frozen snapshots and logs are in `/Users/jemanuel/projects/franken_chemistry/planning/reviews/`:

- `snapshots/PLAN_R1.md` is the R2 input.
- `snapshots/PLAN_R2.md` is the plan after R2 integration, byte-identical to the plan under review.
- R2 had three reviews (`R2_*.md`) and two integration logs (`R2_*_INTEGRATION.md`).
- `diff -u snapshots/PLAN_R1.md snapshots/PLAN_R2.md` shows every changed line.

**Purpose of this round.** The planning workflow stops reviewing when a round produces only marginal changes. R1
was structural. R2 found no redesigns but did find critical and high wiring defects in the delivery plan (Part IX). This
round decides whether the plan has reached steady state. A round with no critical or high findings ends the review.
Report honestly in either direction; a clean result is as useful as a defect.

You are a fresh reviewer. Do not defer to the plan or to earlier integrators. Do not re-raise a point an integration
log rejected unless you have new evidence against the rejection.

## The review prompt (planning-workflow, verbatim)

> Carefully review this entire plan for me and come up with your best revisions in terms of better architecture,
> new features, changed features, etc. to make it better, more robust/reliable, more performant, more
> compelling/useful, etc. For each proposed change, give me your detailed analysis and rationale/justification for
> why it would make the project better along with the git-diff style change versus the original plan.

## Your focus

| Reviewer | Focus |
|---|---|
| agy_1 | The R1→R2 diff and Part IX's week-1, M0 and M1 beads against the real FrankenSim and asupersync code at the pinned revisions. Would a fresh agent following §56 in order hit a build or wiring failure? |
| cc_4 | The whole plan read as its first implementer would read it: Part 0 and Part I, then Part IX, then the parts each early bead cites. Did R2's fixes introduce contradictions? Do the fallback branches (worker never built, worker not admitted, D-003 freeze) read consistently in §37.5, §43, §50, §51, §54 and the beads? Run your own DAG and ID checks. |
| cod_1 | (Only if quota allows.) The R1→R2 diff in Parts II, IV, VIII and IX: do the new statistical designs (ER-V sizing, K1 units, DUR4 bound, GF-11 fluxes) and the fallback graphs hold? |

## Output

Write `/Users/jemanuel/projects/franken_chemistry/planning/reviews/R3_<reviewer>.md` with:

1. A verdict that includes a steady-state call: STEADY (marginal changes only) or NOT STEADY (with the structural
   reason).
2. A findings table: id `R3-<reviewer>-NN` | severity | section | problem | fix.
3. Each revision, with rationale and a git-diff-style change against the exact current text.
4. A "Checked and sound" section.

Do not edit the plan. Cite file:line or a command for factual claims. Mark anything unverifiable **[U]**. End with a
final line of the form `PASS R3 DONE planning/reviews/R3_<reviewer>.md`.
