# Marching order: Phase 7 fresh-eyes plan review, round R1

Session `RS-20261127-how-should-frankenchemistry-be`. Coordination: ntm-inbox. Every repository is read-only to you,
including FrankenSim and the sibling franken_* projects. Never delete any file, including temp files you create. Write
only your own output file.

**Plan under review:** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`,
about 9,800 lines. Read it in parts: headings first (`grep -n '^#' <plan>`), then your focus parts in full, then
enough of the rest to check cross-part consistency. Appendix K is the ID index and Appendix A the glossary.

**What the plan is for:** FrankenChemistry is a bottom-up, pure-Rust virtual chemistry and materials-design system
and "gym" for virtual experiments. It is built on asupersync, the franken suite and FrankenSim (which has an existing
materials database; read-only at `/Users/jemanuel/projects/frankensim`). Its flagship tasks include designing a new
viscoelastic foam with cooling properties and a soft-touch electronics coating that will not degrade and turn sticky.

You are a fresh reviewer. Do not defer to the plan because it is long or confident. A checked "this part is sound"
is a valid result. Do not manufacture findings to fill space.

## The review prompt (planning-workflow, verbatim)

> Carefully review this entire plan for me and come up with your best revisions in terms of better architecture,
> new features, changed features, etc. to make it better, more robust/reliable, more performant, more
> compelling/useful, etc. For each proposed change, give me your detailed analysis and rationale/justification for
> why it would make the project better along with the git-diff style change versus the original plan.

## Your focus

| Pane | Focus parts | Special lens |
|---|---|---|
| cod_1 | Part II (claims, admission, identity, durability), Part III (scale ladder), Part IV (gym), Part VIII (verification, gates, kills) | Statistical and epistemic soundness: can a claim be laundered? Are gate thresholds computable and decisive? Are kill criteria actually checkable? |
| agy_1 | Part V (materials data), Part VI (flagship journeys), Part VII (substrate and engineering) | Buildability on the real FrankenSim and asupersync code: spot-check pinned crates, APIs and paths against `/Users/jemanuel/projects/frankensim` and `/Users/jemanuel/projects/asupersync`. Are the journeys achievable in their months? |
| cc_1 | Part 0, Part I (thesis, bets, North-Star scenarios), Part IX (milestones, work packages, beads) | Self-containment and executability: pick the five most obscure beads and decide whether a fresh agent could implement each one from the plan alone. Check that the bead DAG is acyclic, has no orphans, and that milestone acceptance names real gates. |
| cc_2 | Whole plan | Cross-part coherence: IDs used but never defined, the same ID with two meanings, contradictory numbers or months, crate names that differ across parts, dangling section references. Prefer a script over eyeballing; report the commands you ran. |
| cc_3 | Whole plan, physical-chemistry content | Domain correctness as a polymer and materials scientist: network statistics (Flory–Stockmayer, Macosko–Miller, rubber elasticity), WLF and time–temperature superposition, PCM thermal behaviour and supercooling, PU foam and coating chemistry, degradation mechanisms (hydrolysis, plasticiser and oil migration, oxidation), and test standards. Flag anything physically wrong, missing or overclaimed. |

## Output

Write `/Users/jemanuel/projects/franken_chemistry/planning/reviews/R1_<pane>.md` (for example `R1_cod_1.md`). Use
this structure:

1. **Verdict.** One paragraph: is the plan sound in your focus area? What is the single most important change?
2. **Findings table.** Columns: id (`R1-<pane>-NN`) | severity (critical / high / medium / low) | section (§n.m) |
   one-line problem | one-line fix.
   - *Critical*: the plan would build the wrong thing or certify a false claim.
   - *High*: a fresh agent would be blocked or would make an inconsistent local decision.
   - *Medium*: a clear improvement.
   - *Low*: polish.
3. **Each revision in full.** Analysis and rationale, then a git-diff-style change (`-` old lines / `+` new lines)
   against the exact current plan text, quoting enough context lines that the integrator can find the spot.
4. **Checked and sound.** The sections you checked and found sound, so the integrator knows what was reviewed.

Do not edit the plan. Cite file:line or a command for every factual claim about code or data. Mark anything you
cannot verify **[U]**. When done, print exactly: `PASS R1 DONE planning/reviews/R1_<pane>.md`.
