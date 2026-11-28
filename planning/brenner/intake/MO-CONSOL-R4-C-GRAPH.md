# Marching order: R4 consolidation, C-GRAPH (milestones, work packages, bead table)

You are consolidator **C-GRAPH** for round R4 of the FrankenChemistry plan. Work in the repo
`/Users/jemanuel/projects/franken_chemistry`. The plan is `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, about 15,025
lines; read it in parts.

**Read first.**

1. `AGENTS.md`.
2. `planning/reviews/R4_FIX_INTEGRATION_BRIEF.md`. Its hard rules bind you.
3. `planning/reviews/R4_CONSOLIDATION_NOTES.md`.
4. All ten `planning/reviews/R4_FIX_I-*_LOG.md`. Focus on I-DEL, I-SUB, I-PROC and I-RT, and on every
   "cross-integrator notes" section.
5. `planning/reviews/CONSOLIDATION_C-GRAPH_LOG.md`, the previous round's graph consolidation, for the method.

**Context.**

- Ten integrators applied 156 findings from the R3X second-pass audit and the R4 reviews. Their work is committed as
  `3f060fa`.
- The checkers pass: 257 beads, 667 edges, and `planning/tools/check_beads_dag.py` reports `ALL OK`. I-DEL extended
  that checker with shelving and freeze projections.
- An earlier C-GRAPH attempt stopped on a usage limit and wrote no log; `git diff 3f060fa` shows anything it changed.
  Recount everything from the text itself.
- A second consolidator, **C-REG** (a Claude pane), works concurrently on everything outside §54–§56: counts, App. K,
  glossary and residue. It may leave items for you in `planning/reviews/R4_CONSOLIDATION_C-REG_LOG.md`.

**Your region:** §54 (the milestones and M0–M6 rows, §54.15 scorecards, §54.16 capacity), §55 (work packages) and §56
(the bead table and rules). Do not edit outside it; record anything outside it in your log for C-REG.

## Tasks

1. **Notes items.** Work through items 1, 2 (the BD-026 row only), 3, 3a, 3b, 10 and 12 of
   `R4_CONSOLIDATION_NOTES.md`.
   - **3b is safety-relevant.** BD-606 must never run a planted fork-bomb arm on a host without a hard OS process
     cap, which under the defaults means macOS. Use the pattern PD-250 uses for memory: a scaled, self-limiting
     fixture on macOS, and the real arm only on a qualified host class.
   - **10 is evaluate-only.** Do not add a bead; record your recommendation.
2. **Cross-integrator items.** Verify every cross-integrator item in your region from all ten logs, and apply any
   that are still unaddressed. Examples:
   - I-RT's no-runner forms for BD-081, §54.3 and BD-142;
   - I-SCI2's G-RUNG-64 SR3 arm in the §54.9 SR3-crate row;
   - I-PROC's G-RUNG-140 in the §54.5 and §54.12 rows;
   - I-AMB's §54.6 arm names.
3. **Milestone rows against gates.** Every gate named in a §54 row exists in §50 with the same phase. Every new gate,
   kill and planted-defect ID from this round appears where its milestone requires it. The M0–M6 exits must be
   consistent with three rules:
   - the shelving semantics: `UNMEASURED-KILLED`, and shelving never blocks BD-180 or G-WEDGE-02;
   - the scoped D-003 freeze default;
   - the no-runner `Unavailable` rule.
4. **Recount and correct every count in your region.**
   - §56.1's bead and edge counts, and the chain table. BD-180's longest chain is now 51; recompute every figure.
   - §54.16's chain figures.
   - The §55.1 "Draws on" cells, which must match the WPs derived from the §56 edges. The derivation is in the
     previous C-GRAPH log, and `planning/tools/check_beads_dag.py` prints the mismatches.
5. **Self-containment.** Pick five beads changed this round. Read each as a fresh implementer would, and fix any
   "Done when" that does not name its tests and gates.

## Rules

- **Targeted edits only.** Make each change as a small patch against the exact current text. Never rewrite the
  whole file, and never use `sed -i`, a redirect or a script that writes the plan. Other agents edit the same file
  concurrently: re-read the region before each patch.
- Never delete any file.
- Keep §56 in topological order.
- Do not loosen any epistemic rule.
- `check_beads_dag.py` reads exact phrases in §56.5, §56.7 item 5 and BD-180's text. Keep those phrases, or update
  the tool consistently: add checks, never weaken them.
- New IDs only if truly needed, from block 300–309 (PD-325–329), each with its register row and an App. K row.
- No new beads.

## Finish

Run all three checkers listed in `AGENTS.md`. The bead check must end `ALL OK`.

Write `planning/reviews/R4_CONSOLIDATION_C-GRAPH_LOG.md` with:

- each item and its disposition;
- the counts table (old → new);
- the gate-phase consistency table;
- the self-containment sample;
- items for C-REG;
- the checker outputs.

End the log with the line `PASS C-GRAPH DONE planning/reviews/R4_CONSOLIDATION_C-GRAPH_LOG.md`.
