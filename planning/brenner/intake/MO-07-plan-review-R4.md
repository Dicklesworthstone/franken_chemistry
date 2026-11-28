# Marching order: Phase 7 fresh-eyes plan review, round R4 (convergence confirmation)

Session `RS-20261127-how-should-frankenchemistry-be`. Coordination: ntm-inbox. Every repository is read-only to you,
including FrankenSim and the sibling franken_* projects. Never delete any file, including temp files you create. Write
only your own output file.

**Plan under review:** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. It
grew substantially in R3; read it in parts. The ID index is Appendix K and the glossary is Appendix A.

**What changed since R2.** Frozen snapshots and logs are in `/Users/jemanuel/projects/franken_chemistry/planning/reviews/`:

- `snapshots/PLAN_R2.md` is the input to round R3.
- `snapshots/PLAN_R3.md` is the plan after R3 integration and consolidation, byte-identical to the plan under review.
- R3 had two inputs:
  - one fresh-eyes review, `R3_agy_1.md`, integrated per `R3_agy_1_INTEGRATION.md`;
  - an owner-commissioned external deep review of 99 entries, `R3X_deep_review_external.md`, integrated by seven
    integrators (`R3X_I-*_INTEGRATION.md`, brief in `DEEP_REVIEW_INTEGRATION_BRIEF.md`). A consolidation pass
    followed (`CONSOLIDATION_LOG.md`).
- The deep review changed the foundations:
  - the evidence contract (§6.0, operation-specific grants, EndpointValidation, selection-aware admission);
  - physical handoffs (swelling, diffusion kind, mobile-species inventory, Stefan scope, G_N versus e_inf);
  - a new process-to-state rung (§20A, `fchem-process`);
  - verification-test corrections (FWER/FDR, confidence sequences, the causality controls, stochastic operating
    characteristics);
  - data identity (recipe versus realized composition, event-level dedup, transformation roles);
  - architecture (the OS execution boundary, durable receipts, runtime identity per workspace, the capacity-aware
    schedule);
  - ten ambition programs and three scorecards.
- `diff -u snapshots/PLAN_R2.md snapshots/PLAN_R3.md` shows every changed line. Earlier rounds' reviews and logs
  are alongside.

**Purpose of this round.** The planning workflow stops reviewing when a round produces only marginal changes. R1
was structural. R2 and R3 found no redesigns but did find critical and high wiring defects in the delivery plan
(Part IX). The R3X deep review then changed the plan's foundations, and integrating it was a large concurrent edit.
This round therefore has two jobs:

1. Check that the R3 and R3X integrations are correct and coherent: no contradictions between the new rules and
   older text, no broken wiring, no loosened epistemics.
2. Make the steady-state call.

A round with no critical or high findings ends the review. Report honestly in either direction; a clean result is as
useful as a defect.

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
| agy_1 | The R2→R3 diff and Part IX's week-1, M0 and M1 beads against the real FrankenSim and asupersync code at the pinned revisions. Would a fresh agent following §56 in order hit a build or wiring failure? Check the new `fchem-process` crate, §20A, the R3X architecture changes (OS execution boundary, durable receipts, runtime identity per workspace) and the new beads against the code they cite. |
| cc_4 | The whole plan read as its first implementer would read it: Part 0 and Part I, then Part IX, then the parts each early bead cites. Did the R3 and R3X integrations introduce contradictions, in particular between the new §6.0 evidence contract (operation-specific grants, EndpointValidation, selection policy) and older text that still assumes a permission ladder or "weakest input wins"? Do the fallback branches (worker never built, worker not admitted, D-003 freeze) read consistently in §37.5, §43, §50, §51, §54 and the beads? Did the integrations loosen any epistemic rule? Two specific checks from consolidation (`CONSOLIDATION_C-GRAPH_LOG.md`):<br>(a) BD-180, the M2 exit record, now depends on 12 M2 records that are not wedge rows, among them research lanes such as BD-400. Can a research lane that ADR-063 allows to be shelved block G-WEDGE-02? If so, propose the shelving edge semantics.<br>(b) §54.0 rule 7 and G-VV-101 scope a D-003 freeze to the work that depends on missing data, while §56.5 gates whole rows. Which is right, and how should the rows be split?<br>(c) GR-3 (§7) requires a passed G-CLM-01 record, which includes "≥ 0.10 above the frozen data-only arm". Under EP-15's separation of prediction quality from incremental utility (§25–§26), should that margin gate the contrast grant, or only the decision-value scorecard (§54.15)?<br>(d) NL-05 is stated in both §7.4 and §32.8. Are the two statements consistent?<br>Run your own DAG and ID checks. |
| cod_1 | (Only if quota allows.) The R2→R3 diff in Parts II, IV, VIII and IX: do the new statistical designs hold? Check the selection-aware admission, FWER/FDR typing, the confidence-sequence/e-process thresholds, stochastic operating characteristics, parameterized DUR4 sizing, the two-phase Stefan ledgers and the fallback graphs. |

## Output

Write `/Users/jemanuel/projects/franken_chemistry/planning/reviews/R4_<reviewer>.md` with:

1. A verdict that includes a steady-state call: STEADY (marginal changes only) or NOT STEADY (with the structural
   reason).
2. A findings table: id `R4-<reviewer>-NN` | severity | section | problem | fix.
3. Each revision, with rationale and a git-diff-style change against the exact current text.
4. A "Checked and sound" section.

Do not edit the plan. Cite file:line or a command for factual claims. Mark anything unverifiable **[U]**. End with a
final line of the form `PASS R4 DONE planning/reviews/R4_<reviewer>.md`.
