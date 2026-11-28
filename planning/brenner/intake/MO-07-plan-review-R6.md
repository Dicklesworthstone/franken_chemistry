# Marching order: Phase 7 fresh-eyes plan review, round R6 (convergence confirmation)

Session `RS-20261127-how-should-frankenchemistry-be`. Coordination: ntm-inbox. Every repository is read-only to you,
including FrankenSim and the sibling franken_* projects. Never delete any file, including temp files you create.
Write only your own output file.

**Plan under review:** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. Read it
in parts. The ID index is Appendix K and the glossary is Appendix A.

**What changed since R4.** Frozen snapshots and logs are in `/Users/jemanuel/projects/franken_chemistry/planning/reviews/`:

- `snapshots/PLAN_R4.md` is the input to round R5. `snapshots/PLAN_R5.md` is the plan after R5, byte-identical to
  the plan under review.
- R5 had three fresh reviews, one per model family, 32 findings in all (6 High):
  - `R5_agy_1.md` (Gemini; build, wiring and the bead checker): NOT STEADY;
  - `R5_cod_1.md` (Codex; every number and statistical design changed in R4): NOT STEADY;
  - `R5_cc_5.md` (Claude; coherence, plus a seeded random sample of 15 R3X entries): STEADY.
- Four integrators applied the findings (`R5_FIX_INTEGRATION_BRIEF.md`, logs `R5_FIX_J-*_LOG.md`). None of them took
  its own model family's findings. A consolidator followed (`R5_CONSOLIDATION_LOG.md`).
- `diff -u snapshots/PLAN_R4.md snapshots/PLAN_R5.md` shows every changed line. The bead checker's change is
  `git diff 11e549e -- planning/tools/check_beads_dag.py`.

**Main R5 changes:**

- M1 has a worker-free path under the default no-runner hosts. BD-183 records host availability, and every M1 bead
  that launched the worker has a no-runner form.
- KILL-WK-03 names the no-runner branch. G-WK-07 keeps its own status (ADR-112).
- `check_beads_dag.py` now:
  - fails closed;
  - parses clause-level shelved-input forms;
  - covers 75 projections;
  - carries 29 negative controls.
- DSR hosting matches the pinned DSR code. The licence check covers dev closures, and the nested `a-star-check` lock
  is checked.
- G-RUNG-40 and G-RUNG-140 get slot and endpoint authority only from a sealed risk predicate through GR-8. The CRPS
  comparison is a `UtilityComparison`.
- KILL-RUNG-01, KILL-RUNG-40 and KILL-WEDGE-12 are utility kills that revoke no grant.
- One joint seal covers analyses scored on shared route clusters.
- PD-120 and PD-121 have fixed truth laws and operating-characteristic envelopes.
- The qualified-prognosis exemption is bound to a sealed model bank that is independent of the payload.
- DUR4's exact bound counts independent units: the lot, unless an admitted clustered-outcome law applies.
- GF-41 and GF-54 state their hypotheses and boundary conditions, and every GF-55 verdict is computable.
- CG0-80 records loss sign and representation separately.
- The tack control has a separating fixture.
- PD-230, -231, -262 and -268 have discriminating values.
- Residue fixes for D11 (fitted cards are calibrated, not measured), AR20, EP-21 and INV-SUB-12.

**Purpose of this round.** R2–R5 each found high-severity defects. R5's were concentrated in two places:
- the R4 changes themselves (new gates whose statistics were underdetermined);
- delivery paths under the default hosts.

This round has three jobs:

1. **Check the R5 integration.** Are the fixes correct, coherent with each other and with the rest of the plan? Did
   any of them introduce a new contradiction, break wiring, or loosen an epistemic rule?
2. **Confirm that the external deep review is reflected.** Re-trace R5's five PARTIAL entries, then a fresh random
   sample (below).
3. **Make the steady-state call.** A round with no Critical or High findings ends the review.

Report honestly in either direction; a clean result is as useful as a defect. Severity has a fixed meaning:
- **High:** an implementer following the plan would build the wrong thing, hit a contradiction it cannot resolve
  from the text, or produce a claim the epistemic contract forbids.
- **Medium:** a real defect with a local fix that the plan's own rules already determine.
- **Low:** wording, residue, or an index row.

Do not inflate a severity to be useful, or deflate one to converge.

You are a fresh reviewer. Do not defer to the plan, the reviewers, the integrators or the consolidator. Do not
re-raise a point an integration log rejected unless you have new evidence against the rejection.

## The review prompt (planning-workflow, verbatim)

> Carefully review this entire plan for me and come up with your best revisions in terms of better architecture,
> new features, changed features, etc. to make it better, more robust/reliable, more performant, more
> compelling/useful, etc. For each proposed change, give me your detailed analysis and rationale/justification for
> why it would make the project better along with the git-diff style change versus the original plan.

## Your focus

| Reviewer | Focus |
|---|---|
| agy_1 | The R4→R5 diff in Parts VI and IX, §41–§47 and §54, and `planning/tools/check_beads_dag.py`, against the real FrankenSim, asupersync, frankenscipy and DSR code at the pinned revisions. Walk §56 in order from commit 1 under the default hosts (no qualified runner; OPEN-SUB-100, OPEN-SUB-170). Would an agent hit a build, wiring or confinement failure, or a "Done when" it cannot satisfy without the worker? Check the BD-183 host record and the no-runner forms; KILL-WK-03 and G-WK-07; BD-603's DSR adapter and receipt join; BD-026's licence and tool registry; and the nested-lock checks in BD-005, BD-007, BD-020 and BD-605. Then audit the checker itself. Does it test exactly what §56.1, §56.7 and BD-003 claim, no more and no less? Write your own mutations of the plan and confirm that each predicate's negative control bites. |
| cod_1 | Every number and statistical design that changed in R5. Recompute each with your own code; the logs `R5_FIX_J-STAT1_LOG.md` and `R5_FIX_J-STAT2_LOG.md` list them. They include: the G-RUNG-140 / G-RUNG-40 split between risk predicate and utility comparison; the joint-seal design and its eligibility rule; PD-121's law and its 400-frame envelope (≤ 5 passing; quoted 0.0041004 per frame and 0.99335 for the envelope); PD-120's 100-candidate panel; BD-505's separation at 0.05; DUR4's lot-unit rule and the 0.540360 / 0.220922 / 0.049508 figures; GF-41's C_min / Q_max hypotheses; GF-54's similarity rear face and 4.47e-6 J·m⁻² tail; GF-55's 0.607 and 0.538419; G-RUNG-62's √2 Kendall-ratio fixture; and PD-130, PD-230, PD-231, PD-262 and PD-268. For every test added or changed in R5, check two things: that it is decidable as specified, and that it would fail the defect it plants. Then check that every §54 row and every §56 "Done when" changed in R5 cites gates that exist in §50, with the same phase. |
| cc_6 | The whole plan read as its first implementer would read it: Part 0 and Part I, then Part IX, then the parts each early bead cites. **(a)** Is the R5 epistemic change coherent end to end? Utility kills versus grants, GR-8, `EndpointValidation`, the joint seal, the conforming `ConditionalPrognosis`, and FCHEM-DUR-SERVICE-LIFE's scope. **(b)** Do the no-runner delivery semantics read consistently in §37.5, §43, §46, §50, §51, §54 and the beads? **(c)** Residue spot-check: grep the plan for every rule R5 replaced (listed in `R5_CONSOLIDATION_LOG.md`'s residue sweep and in the main changes above), and report any surviving contradiction. **(d)** The R3X sample, in two parts. First, re-trace R5's five PARTIAL entries (S07, D11, AR04, AR16, AR20) and give each a new verdict. Then draw a fresh sample of 15 entries at random (`python3 -c "import random; random.seed(6); print(sorted(random.sample(range(99),15)))"` gives positions in the entry order of `R3X_deep_review_external.md`). Trace each one to its normative rule, its executable acceptance test (gate, PD, GF or bead "Done when") and the absence of residue. Report each as REFLECTED, PARTIAL or MISSING. Run your own DAG and ID checks with the tools in `planning/tools/`, and confirm that `check_beads_dag.py` exits non-zero on a planted failure. |

## Output

Write `/Users/jemanuel/projects/franken_chemistry/planning/reviews/R6_<reviewer>.md` with:

1. A verdict that includes a steady-state call: STEADY (marginal changes only) or NOT STEADY (with the structural
   reason).
2. A findings table: id `R6-<reviewer>-NN` | severity | section | problem | fix.
3. Each revision, with rationale and a git-diff-style change against the exact current text.
4. A "Checked and sound" section. cc_6 also writes the R3X sample tables here.

Do not edit the plan. Cite file:line or a command for factual claims. Mark anything unverifiable **[U]**. End the
file with a final line of the form `PASS R6 DONE planning/reviews/R6_<reviewer>.md`.
