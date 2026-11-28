# Marching order: Phase 7 fresh-eyes plan review, round R2

Session `RS-20261127-how-should-frankenchemistry-be`. Coordination: ntm-inbox. Every repository is read-only to you,
including FrankenSim and the sibling franken_* projects. Never delete any file, including temp files you create. Write
only your own output file.

**Plan under review:** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`,
about 10,000 lines. Read it in parts: headings first (`grep -n '^#' <plan>`), then your focus, then enough of the
rest to check cross-part consistency. Appendix K is the ID index and Appendix A the glossary.

**What changed since round R1.**
- The R1 input is frozen at `/Users/jemanuel/projects/franken_chemistry/planning/reviews/snapshots/PLAN_R0.md`.
- The plan after R1 integration is `snapshots/PLAN_R1.md` in the same folder; it is byte-identical to the plan
  under review.
- R1 had five reviews (`planning/reviews/R1_*.md`) and four integration logs (`R1_*_INTEGRATION.md`). Read the logs:
  they say what was accepted, adapted and rejected, and why.
- Part IX (milestones, work packages, 180+ beads) is new since R1. It was reviewed only once, by one reviewer.
- A `diff -u PLAN_R0.md PLAN_R1.md` shows every changed line.

**What the plan is for:** FrankenChemistry is a bottom-up, pure-Rust virtual chemistry and materials-design system
and "gym" for virtual experiments. It is built on asupersync, the franken suite and FrankenSim (which has an existing
materials database; read-only at `/Users/jemanuel/projects/frankensim`). Its flagship tasks include designing a new
viscoelastic foam with cooling properties and a soft-touch electronics coating that will not degrade and turn sticky.

You are a fresh reviewer. Do not defer to the plan, or to R1's integrators, because they are long or confident. A
checked "this part is sound" is a valid result. Do not manufacture findings. Do not re-raise an R1 point that an
integration log rejected unless you have new evidence against the rejection; say what the new evidence is.

## The review prompt (planning-workflow, verbatim)

> Carefully review this entire plan for me and come up with your best revisions in terms of better architecture,
> new features, changed features, etc. to make it better, more robust/reliable, more performant, more
> compelling/useful, etc. For each proposed change, give me your detailed analysis and rationale/justification for
> why it would make the project better along with the git-diff style change versus the original plan.

## Your focus

| Reviewer | Focus | Special lens |
|---|---|---|
| cod_1 | The R1 changes to Parts II, III, IV and VIII (use the diff), and Part IX | Did R1's fixes create new holes? Are the new gates, kills and statistics computable and decisive? Can the delivery plan in Part IX actually turn those gates green in the stated months? |
| agy_1 | Part IX against Parts V–VII and the real code | Can each M0/M1 bead be implemented on the actual FrankenSim and asupersync code at the pinned revisions? Spot-check the beads that name crates, APIs and paths. Are the thin M0 slices (ADR-016.13) and the worker airlock achievable? |
| cc_2 | Whole plan | Cross-part coherence after four integrators edited it concurrently: IDs used but never defined, one ID with two meanings, contradictory numbers or months, crate names that differ across parts, register counts (Appendix K totals, §50–§53 summary counts) that no longer sum, dangling § references, and duplicated or orphaned text from concurrent edits. Prefer scripts; report the commands. |

## Output

Write `/Users/jemanuel/projects/franken_chemistry/planning/reviews/R2_<reviewer>.md`, with the same structure as R1:

1. **Verdict.** Is the plan sound in your focus? What is the single most important change? Is the plan converging
   (changes now marginal) or still structurally unstable?
2. **Findings table.** Columns: id (`R2-<reviewer>-NN`) | severity (critical / high / medium / low) | section |
   problem | fix.
3. **Each revision in full.** Rationale, then a git-diff-style change against the exact current plan text.
4. **Checked and sound.**

Do not edit the plan. Cite file:line or a command for every factual claim about code or data. Mark anything you
cannot verify **[U]**. When done, print a final line of the form `PASS R2 DONE planning/reviews/R2_<reviewer>.md`.
