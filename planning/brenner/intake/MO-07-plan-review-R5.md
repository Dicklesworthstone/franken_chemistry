# Marching order: Phase 7 fresh-eyes plan review, round R5 (convergence confirmation)

Session `RS-20261127-how-should-frankenchemistry-be`. Coordination: ntm-inbox. Every repository is read-only to you,
including FrankenSim and the sibling franken_* projects. Never delete any file, including temp files you create.
Write only your own output file.

**Plan under review:** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. Read it
in parts. The ID index is Appendix K and the glossary is Appendix A.

**What changed since R3.** Frozen snapshots and logs are in `/Users/jemanuel/projects/franken_chemistry/planning/reviews/`:

- `snapshots/PLAN_R3.md` is the input to round R4. `snapshots/PLAN_R4.md` is the plan after R4, byte-identical to
  the plan under review.
- R4 had three inputs, 156 findings in all (21 High):
  - two fresh-eyes reviews, `R4_agy_1.md` and `R4_cc_4.md`, both NOT STEADY;
  - a seven-auditor second-pass audit, `R3X_AUDIT_V1.md`…`V7.md`. It checked entry by entry whether the owner's
    99-entry external deep review (`R3X_deep_review_external.md`) was fully and optimally reflected: normative rule,
    executable acceptance test, no residue, corrections re-verified.
- Ten integrators applied the findings (`R4_FIX_INTEGRATION_BRIEF.md`, logs `R4_FIX_I-*_LOG.md`), and two
  consolidators followed (`R4_CONSOLIDATION_C-REG_LOG.md`, `R4_CONSOLIDATION_C-GRAPH_LOG.md`).
- `diff -u snapshots/PLAN_R3.md snapshots/PLAN_R4.md` shows every changed line.

**Main R4 changes:**

- "weakest input wins" now has a per-axis meaning;
- prediction quality is separated from incremental utility, so no utility kill gates a permission grant;
- refusals name the measurement or experiment set that would decide the question, or return an irreducible-ambiguity
  result;
- three provenance root kinds, and a sealed `data/inferred/` partition for latent-state inferences;
- ADR-063 shelving semantics, so a shelved module never blocks the M2 exit, with `UNMEASURED-KILLED`;
- the scoped D-003 freeze is the default;
- under the defaults no host runs the worker, so those gates are `Unavailable`, never a miss;
- replay no longer compares execution cost, and determinism is reported per property;
- worker attestation hashes the full resolved closure;
- the week-1 and M0 bootstrap wiring is fixed;
- `fchem-process` stack-lock and dev-oracle confinement;
- the route→decision tests get M3 and synthetic arms;
- BET-180 makes the integration-novelty claim falsifiable.

The bead checker (`planning/tools/check_beads_dag.py`) gained shelving and freeze projections.

**Purpose of this round.** R1 was structural. R2, R3 and R4 each found high-severity wiring or consistency defects. R4
also showed that integrating a large review can leave the old rule standing elsewhere in the plan ("residue"). This
round has three jobs:

1. **Check the R4 integration.** Are the fixes correct, coherent with each other and with the rest of the plan? Did
   any of them introduce a new contradiction, break wiring, or loosen an epistemic rule?
2. **Independently confirm that the external deep review is reflected.** Sample entries at random and trace each
   one end to end (below).
3. **Make the steady-state call.** A round with no Critical or High findings ends the review.

Report honestly in either direction; a clean result is as useful as a defect.

You are a fresh reviewer. Do not defer to the plan, the auditors or the integrators. Do not re-raise a point an
integration log rejected unless you have new evidence against the rejection.

## The review prompt (planning-workflow, verbatim)

> Carefully review this entire plan for me and come up with your best revisions in terms of better architecture,
> new features, changed features, etc. to make it better, more robust/reliable, more performant, more
> compelling/useful, etc. For each proposed change, give me your detailed analysis and rationale/justification for
> why it would make the project better along with the git-diff style change versus the original plan.

## Your focus

| Reviewer | Focus |
|---|---|
| agy_1 | The R3→R4 diff in Parts VI and IX, and §41–§47, against the real FrankenSim, asupersync and frankenscipy code at the pinned revisions. Would a fresh agent following §56 in order from commit 1 hit a build, wiring or confinement failure? Check in particular: the `xtask worker-attest` closure and the `depgraph-receipt` invocation; `check-stack-lock`, now in BD-017/BD-020; the week-1 host workspace for BD-007/BD-010; FD-19's dev-only confinement; the `CONTRACT.md` heading; BD-021's `DEBT-nnn`; the no-runner forms (BD-081, BD-082, BD-183) and the scaled macOS fixtures (PD-250, BD-606). Then check `planning/tools/check_beads_dag.py` itself: does it test what §56.7 claims, and do its negative controls still bite? |
| cc_5 | The whole plan read as its first implementer would read it: Part 0 and Part I, then Part IX, then the parts each early bead cites. **(a)** Are the R4 epistemic changes coherent end to end: §6.0 rules 1–6, GR-1…GR-8, the per-axis weakest-input meaning, utility kills versus grants, EndpointValidation, the selection policy, data roots and `data/inferred/`, KILL-WEDGE-05's qualified-prognosis exemption? **(b)** Do the delivery semantics read consistently in §37.5, §43, §50, §51, §54 and the beads: shelving, the scoped freeze, the no-runner `Unavailable` rule, the M0–M6 exits? **(c)** Residue spot-check: grep the plan for the replaced rules listed above and report any surviving contradiction. **(d)** Independent R3X sample: take 15 entries at random (`python3 -c "import random; random.seed(5); print(sorted(random.sample(range(99),15)))"` gives positions in the entry order of `R3X_deep_review_external.md`) and trace each one to its normative rule, its executable acceptance test (gate, PD, GF or bead "Done when") and the absence of residue. Report each as REFLECTED, PARTIAL or MISSING. Run your own DAG and ID checks with the tools in `planning/tools/`. |
| cod_1 | Every number and statistical design that changed in R4. Recompute each with your own code; the integration logs `R4_FIX_I-*_LOG.md` list them. They include: the GF-41 heated-mould peak (323.826 K) and its bound; the GF-54 rear-plane heat fraction (19.109 %); the confidence-sequence restart figures (0.454 and 0.568 for full-α restarts, against 0.008 and 0.002 under spending); the S21 sampling budget (×10 on a 210 s pathway inside 3,240 s); the winner's-curse arm of G-CLM-71 (an unbiased-noise predictor's top picks fail in about 99.5 % of seeds); the passivity statement (Eᵢ ≥ 0 sufficient, not necessary); the qualified-prognosis exemption of KILL-WEDGE-05; and DUR4 sizing without a hard-coded n. For every planted defect (PD) and honest arm added in R4, check two things: that the test is decidable as specified, and that it would actually fail the defect it plants. Then check that every §54 milestone row and every §56 "Done when" changed in R4 cites gates that exist in §50, with the same phase. |

## Output

Write `/Users/jemanuel/projects/franken_chemistry/planning/reviews/R5_<reviewer>.md` with:

1. A verdict that includes a steady-state call: STEADY (marginal changes only) or NOT STEADY (with the structural
   reason).
2. A findings table: id `R5-<reviewer>-NN` | severity | section | problem | fix.
3. Each revision, with rationale and a git-diff-style change against the exact current text.
4. A "Checked and sound" section. cc_5 also writes the R3X sample table here.

Do not edit the plan. Cite file:line or a command for factual claims. Mark anything unverifiable **[U]**. End the
file with a final line of the form `PASS R5 DONE planning/reviews/R5_<reviewer>.md`.
