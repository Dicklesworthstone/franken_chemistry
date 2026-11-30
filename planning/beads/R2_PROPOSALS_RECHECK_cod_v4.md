# Round-2 Phase C re-check of the cc_v4 fixes

**Verdict: two Low findings in L2.** H1, M1 and L1 hold in the live plan and beads. The L2 checklist fixes retain
their required arms, tests and evidence. Two checklists still carry conflicting criteria beside their corrections.

## Findings

### Low · L2 · BD-157.06 gives cases 5 and 6 two outward refusal codes

**Live text.** In `fc-bd-157-zgfm.6`, acceptance item 1 opens with ``Planted pre-seal measurements all refuse `[850]`:``.
Its list includes ``(5) an exposed public benchmark requesting the blind-novelty label
(`FCHEM-CLM-EXPOSED-BENCHMARK`)`` and ``(6) a retrospective cohort lacking §9.6 enrollment and ascertainment design
offered for DUR4 (`FCHEM-DUR-INSUFFICIENT-UNITS`, naming the missing §9.6 element; §27.3 and §50.2 G-GYM-09)``.
The R5 body and item 5 explicitly limit top-level `[850]` to cases 1–4, with the K-OBS clause code in cause
metadata. Applying item 1's lead-in to all six cases would assert the wrong outward code for cases 5 and 6.
The lead-in survived `ff636e4`; R5 recorded the correction as a separate item.

**Fix.** Replace only the item 1 lead-in, through its colon, with the following. Retain all six case descriptions
and items 2–4 verbatim. The rewritten item 1 absorbs item 5.

~~~text
Planted cases (1)–(4) refuse top-level `FCHEM-GYM-PRESEAL-INGEST` [850] with the K-OBS clause code in cause metadata. Cases (5) and (6) refuse with their own codes below (§27.3, §50.2 G-GYM-09; BD-157.04):
~~~

### Low · L2 · BD-189's checklist can require a rerun for a covered frozen tuple

**Live text.** In `fc-bd-189-ryba.1`, item 3 still says `every value copied from BD-188 (timestep, constraint set,
electrostatics scheme, C1 decomposition) equals its source in BD-188.02/.05/.07, or BD-188.07's drift control is
rerun at the frozen values and its pass recorded before any timed run (unit-tested)`. Item 1 and the live design
instead require the timestep and constraint set to be `covered by BD-188's passing energy-drift control or by a
passing rerun at the frozen values before timing`, matching §56.5 BD-189. R5 appended item 4 to supersede the
equality condition and test both a covered and uncovered tuple. In `fc-bd-189-ryba.2`, item 2 still says
`the original tuple passing while a distinct frozen tuple fails, or has no rerun, denies launch and yields no
eligible timing receipt`. Taken literally, the missing-rerun clause admits no distinct covered tuple, although
the first half of that item and the body admit a tuple already covered by a passing control.

**Fix.** Replace BD-189.01 item 3 with the following and keep items 1 and 2 verbatim. This incorporates the
superseding item 4. In BD-189.02 item 2 replace `a distinct frozen tuple fails, or has no rerun` with
`a distinct frozen tuple outside that passing control's coverage has a failed or missing rerun`. The denial of
launch and the ineligible-receipt check stay in place.

~~~text
The compiled configuration carries BD-188.05's declared C1 decomposition and C2 worker partition. The frozen timestep and constraint set are covered by BD-188.07's passing energy-drift control or by a recorded passing rerun at the frozen values before timing. The electrostatics scheme and C1 decomposition still equal their source in BD-188.02/.05 or such a rerun exists. A unit test passes a covered frozen tuple with no rerun and fails an uncovered tuple with no rerun. Every JSON line carries the full §56.0 field set (`bead` = `BD-189.01`).
~~~

## Verification

- **H1 · `656a22e`.** The five live containers BD-172, BD-180, BD-188, BD-189 and BD-501 each match their §56
  Done-when in both the dedicated body section and acceptance item 1, ignoring whitespace. Items 2 and 3 survived
  the edit. Item 4 retains the extra obligations, including BD-180's same-assertions, SHADOW, ER-V and deferral rules.
- **M1 · `ff636e4`.** The live §47.3 hunk retains the cooperative-default attribution and authenticated-signature
  boundary, per-type signer and reviewer requirements, independently authenticated evidence and the owner-channel
  rule. Live BD-068.07 retains the guard in its body and acceptance items 1 and 4, with the missing-field tests intact.
- **L1 · `ff636e4`.** BD-501's decomposition row for .05 still quotes the live §56 clause. The child keeps both FPR
  comparisons, the honest nominal-level control over independent seeds, CGR-80, PD-183a and both directions.
- **L2 · `ff636e4`.** Compared all 11 named children with the fix log, committed issue snapshots and live
  `br show --json`. The sampler and confirmation alternatives, oracle hashes, conditional OS result, four journey
  forms, local drift evidence and Shadow replay controls survive. BD-142.07's later item 5 corrects a self-reference
  in item 4 while retaining the ledger checks.

Read-only verify and decomposed lint passed on the existing issue snapshot. The verifier's normal flush and
generated-file writes were suppressed in memory. The live dependency cycle check returned zero, and the plan DAG
checker returned `ALL OK` (258 plan beads, 693 plan edges).

PASS R2P RECHECK cod_v4 DONE
