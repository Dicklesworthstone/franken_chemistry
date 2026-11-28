# Marching order: Phase 7 fresh-eyes plan review, round R7 (convergence confirmation)

Session `RS-20261127-how-should-frankenchemistry-be`. Coordination: ntm-inbox. Every repository is read-only to you,
including FrankenSim and the sibling franken_* projects. Never delete any file, including temp files you create.
Write only your own output file.

**Plan under review:** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. Read it
in parts. The ID index is Appendix K and the glossary is Appendix A.

**What changed since R5.** Frozen snapshots and logs are in `/Users/jemanuel/projects/franken_chemistry/planning/reviews/`:

- `snapshots/PLAN_R5.md` is the input to round R6. `snapshots/PLAN_R6.md` is the plan after R6, byte-identical to
  the plan under review.
- R6 had three fresh reviews, one per model family, 24 findings in all (6 High):
  - `R6_agy_1.md` (Gemini; §56 under the default hosts, DSR, the bead checker): NOT STEADY;
  - `R6_cod_1.md` (Codex; every number and statistical design changed in R5): NOT STEADY;
  - `R6_cc_6.md` (Claude; coherence, plus R3X re-traces and a fresh sample): STEADY.
- Four integrators applied the findings (`R6_FIX_INTEGRATION_BRIEF.md`, logs `R6_FIX_J-*_LOG.md`), none taking its
  own model family's findings. The brief required the smallest sufficient fix and a decidability statement for every
  added or changed test. A consolidator followed (`R6_CONSOLIDATION_LOG.md`).
- `diff -u snapshots/PLAN_R5.md snapshots/PLAN_R6.md` shows every changed line. The tool changes are
  `git diff 8b8321b -- planning/tools/`.

**Main R6 changes:**

- Delivery and hosts:
  - BD-187 has a no-runner form, and BD-177/178 carry the worker-free M2 battery.
  - The BD-183 ↔ BD-606 cycle is gone. BD-606 owns host qualification, full-size arms and child e2e, and BD-081,
    BD-120 and BD-189 depend on it.
  - BD-451 depends on BD-505's OC driver.
- DSR qualification: a locked `xtask` alias (BD-017); candidate-pinned checkouts with `.deps/` materialized and a
  dirty-checkout refusal (BD-603).
- Build wiring: the trusted boundary adds `br`, shimmed `cargo`, the BD-181 binary and `frankenlab`, and the probes
  have standalone workspaces with intentional lock generation.
- The bead checker rejects orphan WPs, malformed rows and tokens and descending ranges, and parses full worker-form
  lists.
- §54.0 rule 2: §50 holds each milestone's gate inventory, and the acceptance lists name the exit-critical gates.
- Selection and seals:
  - PD-120's control has a fixed panel with computed gaps under both objectives.
  - The shared-cluster family is chosen at month 9 and adopted by digest.
  - The endpoint swap reverses the registered statistic, with receipt controls on BD-459's test-only grant path.
  - BD-306 uses the allocated α.
- Fixtures:
  - GF-41 integrates a pointwise bound and adds a capacity-and-work known answer.
  - GF-55's assay basis is sealed.
  - The tack sign test uses a sealed modulus-only bound.
  - PD-180 has a sealed negative-loss frequency.
- §9.7 is the one conforming-prognosis definition, and the M5 rows carry its exemption.
- G-GYM-44's false-transfer rate is defined, with a new planted defect, PD-395.
- Label and residue fixes (CG0-10/CG0-80, S11, AR10).

**Purpose of this round.** R2–R6 each found high-severity defects. In R5 and R6 most sat in mechanisms the previous fix pass had
added. The R6 pass therefore made smallest-sufficient fixes and required a decidability statement for each test.

This round has three jobs:

1. **Check the R6 integration.** Are the fixes correct, coherent with each other and with the rest of the plan? Did
   any of them introduce a new contradiction, break wiring, or loosen an epistemic rule?
2. **Confirm that the external deep review is reflected.** Re-trace R6's five PARTIAL entries, then a fresh random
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
| agy_1 | The R5→R6 diff in Parts VI and IX, §41–§47 and §54, and `planning/tools/` (`check_beads_dag.py`, `plan_beads_parse.py`), against the real FrankenSim, asupersync, frankenscipy and DSR code at the pinned revisions. Walk §56 in order from commit 1 under the default hosts (no qualified runner; OPEN-SUB-100, OPEN-SUB-170). Would an agent hit a build, wiring or confinement failure, or a "Done when" it cannot satisfy without the worker or a qualified host? Check: the BD-183 / BD-606 split and every qualified-host edge; the no-runner forms in M1–M3 (BD-187, BD-177, BD-178 and any other bead that needs the worker); BD-603's candidate-pinned checkout, `.deps/` materialization and dirty-checkout refusal; BD-017's `xtask` alias; BD-026's trusted boundary; and the probe workspaces and locks (BD-008, BD-009). Then audit the checker and parser. Do they test exactly what §56.1, §56.7 and BD-003 claim, no more and no less? Write your own mutations of the plan and confirm that each predicate's negative control bites. |
| cod_1 | Every number and statistical design that changed in R6. Recompute each with your own code. The logs `R6_FIX_J-STAT1_LOG.md`, `R6_FIX_J-STAT2_LOG.md` and `R6_FIX_J-EPI_LOG.md` list them, each with its decidability statement. They include: PD-120's fixed panel and its computed gaps; the month-9 family choice and adoption by digest; the statistic-reversing endpoint swap and BD-459's receipt arms; BD-306's allocated-α cutoff and its fixed α-wiring vector; GF-41's pointwise derivative bound and its capacity-and-work known answer; GF-55's sealed assay basis and Card A's verdicts; G-RUNG-62's absolute-difference test and its modulus-only bound; PD-180's sealed negative-loss frequency (13 rad/s, G″ ≈ −0.1067461); and G-GYM-44's false-transfer rate with PD-395. For every test added or changed in R6, verify its decidability statement independently: is it decidable as specified, and would it fail the defect it plants? Then check that every §54 row and every §56 "Done when" changed in R6 cites gates that exist in §50, with the same phase. |
| cc_7 | The whole plan read as its first implementer would read it: Part 0 and Part I, then Part IX, then the parts each early bead cites. **(a)** Is the R6 epistemic change coherent end to end? Check the conforming `ConditionalPrognosis` (§9.7 as the one definition, and every refusal-code site), utility kills versus grants, GR-8, the shared-cluster seal, and G-GYM-44's false-transfer rate. **(b)** Do the delivery semantics read consistently across M1–M3? Check the no-runner forms, the host-qualification edges, §54.0 rule 2's milestone lists and the M0–M6 exits, in §37.5, §43, §46, §50, §51, §54 and the beads. **(c)** Residue spot-check: grep the plan for every rule R6 replaced (listed in `R6_CONSOLIDATION_LOG.md`'s residue sweep and in the main changes above), and report any surviving contradiction. **(d)** The R3X sample, in two parts. First, re-trace R6's five PARTIAL entries (S01, S11, EP-18, AR10, A09) and give each a new verdict. Then draw a fresh sample of 15 entries at random (`python3 -c "import random; random.seed(7); print(sorted(random.sample(range(99),15)))"` gives positions in the entry order of `R3X_deep_review_external.md`). Trace each one to its normative rule, its executable acceptance test (gate, PD, GF or bead "Done when") and the absence of residue, and report each as REFLECTED, PARTIAL or MISSING. Run your own DAG and ID checks with the tools in `planning/tools/`, and confirm that `check_beads_dag.py` exits non-zero on a planted failure. |

## Output

Write `/Users/jemanuel/projects/franken_chemistry/planning/reviews/R7_<reviewer>.md` with:

1. A verdict that includes a steady-state call: STEADY (marginal changes only) or NOT STEADY (with the structural
   reason).
2. A findings table: id `R7-<reviewer>-NN` | severity | section | problem | fix.
3. Each revision, with rationale and a git-diff-style change against the exact current text.
4. A "Checked and sound" section. cc_7 also writes the R3X sample tables here.

Do not edit the plan. Cite file:line or a command for factual claims. Mark anything unverifiable **[U]**. End the
file with a final line of the form `PASS R7 DONE planning/reviews/R7_<reviewer>.md`.
