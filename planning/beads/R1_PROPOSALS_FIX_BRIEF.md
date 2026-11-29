# Brief: applying the Phase C findings on the round-1 proposal integration

Phase C checked Phase B's integration (`e995d35`) of the round-1 proposals. Three Claude verifiers wrote
`planning/beads/R1_PROPOSALS_VERIFY_cc_v1.md`, `…_cc_v2.md` and `…_cc_v3.md`, each with a verdict and every finding's
exact current text and replacement, for the plan and for `br`.

There are six Highs: cc_v1 H1–H3, cc_v2 H1 and cc_v3 H1–H2. Five follow one pattern: a Done-when rewrite dropped a
test, an output or a guard that the Done-when carried before. Under `BEADS_BRIEF.md` that is never allowed ("Drop
nothing"). The sixth, cc_v1 H3 (R1P-023), is a change of meaning: the text must defer to the existing OPEN-OWN-100,
and BD-552 gets back its two guards.

The lead raises one Medium to High, as its author allowed: cc_v2 M4 (R1P-085). Phase B narrowed §17.1's
ensemble-admissibility rule to production `fchem-rung-md`, and AGENTS.md forbids loosening an epistemic rule. Apply
cc_v2's replacement, which makes the rule universal again, with the Highs. This pass restores them all and applies
the remaining Mediums and the Lows.

cc_v2 corrected 15 plan line numbers in its file after `185547a`; use the working-tree copy. Line numbers are hints
only, and the exact current text decides.

Read `AGENTS.md`, then this brief, then the three verify files, then `planning/beads/R1_PROPOSALS_BRIEF.md`. Its
Phase B rules and its rules for every phase bind you.

## Work

1. **Highs first, then Mediums, then Lows.** For each finding:
   - verify it against the plan text, and against `br show` (resolve ids through `docs/delivery/bead_map.tsv`);
   - apply it, or a corrected form, to the plan and to `br` together;
   - log its disposition: `Applied`, `Applied with correction`, or `Rejected` with evidence.

   A finding you reject must quote the plan text that refutes it. If a finding's fix would need an edge, follow the
   edge rules of the Phase B brief and rerun `check_beads_dag.py`.
2. **A restored clause goes back in full:** into the Done-when cell, the body's `## Done when (plan text, verbatim)`
   section, acceptance item 1, and every body section that states it. A body that contradicts its Done-when is fixed
   in the body.
3. **After each severity level**, run `check_plan_ids.py`, `check_beads_dag.py`, `import_beads.py verify` and
   `import_beads.py lint`. `verify` must report `VERIFY OK` and `lint` must report 0 with problems.
4. **Provenance** is "(beads R1, Phase C)". New IDs, only if a fix truly needs one, come from what is left of block
   750–799 and PD-540…579, with register and Appendix K rows.

## Output

Write `planning/beads/R1_PROPOSALS_FIX_<id>.md`, with one row per finding (source file, finding id, severity,
disposition, plan change, `br` change) and the checker outputs. Write it incrementally, so that a quota stop loses
nothing. End it with `PASS R1P FIX <id> DONE`.

Afterwards, each Claude verifier re-checks the fixes for its own findings.
