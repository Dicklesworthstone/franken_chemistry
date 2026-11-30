# PRP cycle 1 Phase C fix recheck · cod_r1

**Verdict.** Another fix pass is needed. Of cc_v7's 39 graded findings, 29 are closed and 10 have remaining work. The
open findings below group those 10 rows into two High, four Medium and three Low findings. The physical-measurement
requirement is present in FW-10.10, and all four determinism beads require the five §45.5 properties. The two Highs
concern the exact M4 kill conditions and the SR3 timing bracket's pre-evaluation seal.

**Scope.** I checked `PRP_VERIFY_cc_v7.md`, the live plan, P1–P22 and B1–B55 in `PRP_FIX_cc_v7.md`, and the parent and
result of `08e4204`. I read 107 distinct issues with `RUST_LOG=error br show … --json --lock-timeout 60000`, with
automatic import and export disabled. The read-back included issues the fix log credits to prior polishers and issues
needed to follow the hand-offs. R11 cod_p13's changes to FW-47.04–.05 and FW-26.05, R11 cc_p12's BD-130.04 reflow,
and the concurrent R9 cc_p13 update to BD-100.07 were judged on their current text. The plan and tracker were read-only
for this recheck.

## High

### H1 · FW-10.10 gives the KILL-GYM-152 conditions an apparent order and leaves KILL-GYM-151's planted-world scope implicit

B1 restores `physical` and `on its planted worlds` for KILL-GYM-152 in step 2. §51.1 requires both conditions by the M4
cut. Acceptance item 13's `after` can instead disqualify a physical result obtained before the gate pass. The adjacent
KILL-GYM-151 bullet still omits `on its planted worlds`, which is explicit in §51.1 and in FW-38.11's verbatim predicate.
The two cases change which evidence can keep a module eligible. The virtual-receipt plant appears only in acceptance.

Exact current text

~~~text
Step 2: KILL-GYM-151: check G-GYM-61 and a recorded J-A or J-B decision citing an envelope cell or robust-front flag.
Item 13: KILL-GYM-152 counts only a physical measurement chosen by `study.identify` that identified a combination the gap-ladder design left flat, after G-GYM-62 passed on its planted worlds (§51.1). A planted virtual-measurement receipt still fires the kill.
Property tests: Verify
   measured misses keep their measured disposition and each of the three gym fallbacks follows its module state.
~~~

**Fix.** In step 2 replace the KILL-GYM-151 opening sentence with “By the M4 exit, fire KILL-GYM-151 if G-GYM-61 has
not passed on its planted worlds or no recorded J-A or J-B campaign decision cites an envelope cell or a robust-front
flag (§51.1).” Keep the per-candidate-only fallback and preserve the `study.envelope` harness. State KILL-GYM-152 as
“By the M4 exit, fire KILL-GYM-152 if G-GYM-62 has not passed on its planted worlds or no physical measurement chosen
by `study.identify` has identified a parameter combination that the gap-ladder design left flat (§51.1).” Keep the
gap-ladder-only fallback and preserve the `study.identify` harness.

Replace item 13 with “KILL-GYM-152 stays unfired only if both §51.1 conditions are met by the M4 exit. A planted
virtual-only receipt or a non-passing planted-world gate fires the kill. The honest physical receipt qualifies even
when it was recorded before the gate pass, provided both conditions are met by the cut.” Put those cases in the module
decision tests. Add the corresponding KILL-GYM-151 test with a qualifying campaign citation and no planted-world pass,
plus the honest control with both. Add to item 10 “A campaign citation without G-GYM-61's planted-world pass still
fires KILL-GYM-151. Both conditions met by the cut keep it unfired.” In the failure table add “A §51.1 condition for
keeping either module is unmet at the M4 exit | Apply that kill's fallback and retain its harness.” Require the two
§51.1 checks and the named controls in the unified record's Done when and evidence.

### H2 · L12's quotation is fixed, but FW-36.08 accepts an unsealed SR3 bracket

§18.5 requires that the same declared ratio be sealed per model family before evaluation. The default gives the
bounds to seal. B19 fixes the quotation, step 5 and the acceptance item on ratio direction. The unit test still says
that an absent seal supplies the default at evaluation time, in conflict with the Done when and items 4–5.

Exact current text

~~~text
Unit: A bracket ratio sealed after the first measured SR3 run is rejected; with no sealed ratio, [0.5×, 3×] applies.
Done when: the wall time within its declared ratio (sealed per model family before evaluation; default [0.5×, 3×]), with
timing receipts; all runs through rch under RULE 1.1.
~~~

**Fix.** Replace the unit bullet with “An absent seal or a seal made after evaluation starts blocks SR3 bracket
scoring. With no ADR tightening the bounds, seal [0.5×, 3×] per model family before evaluation. The honest control
uses that seal and checks estimate ÷ measured wall time on the measured runs.” Add the failure row “Missing or late
model-family ratio seal | Bracket unscored and never PASS (§18.5).” Bind the seal digest in the arm record and timing
evidence. Make item 5 require that test and the seal, keeping the over-cap and benchmark-times-count plants and the
three-run criterion.

## Medium

### M1 · BD-354.04 still specifies a five-reservoir oracle in Purpose and acceptance

P1–P4 close the plan side. BD-354's Done when and item 1 match §56.5, its clause coverage includes the counterface,
and BD-354.09 quotes and reruns the amended clause. BD-354.04's property-test text includes the counterface, but its
summary and item 1 omit it. Item 4 requires a six-reservoir generator. A six-reservoir generator can still feed a
five-reservoir oracle, so item 4 leaves the old acceptance rule live.

Exact current text

~~~text
Purpose: The parent's acceptance wording: n_i(t)-n_i(0)=sum_r nu_ir*xi_r+net_transfer_i across bulk/surface/wipe/medium/vapour.
Item 1: Property: for random transition sequences, reactions included, each species closes `n_i(t)−n_i(0)=Σ_r ν_{ir}·ξ_r+net_transfer_i` across bulk, surface, wipe, medium and vapour (and bound network groups) to `≤ 1e-12` relative; element and charge inventories close exactly (`fs_qty::verify_conservation`)
~~~

**Fix.** In Purpose use `bulk/surface/wipe/counterface/medium/vapour`. In item 1 use `across bulk, surface, wipe,
counterface, medium and vapour (and bound network groups)` and preserve the tolerance, reaction arm and exact closure.
In design step 2 and Done when explicitly require the property oracle to include `counterface`, as the property test
already does. Keep item 4's generator scope and item 2's reaction-free arm.

### M2 · M3 re-open defaults are restored, but the M4 writer cannot produce them when an M3 receipt is missing (cc_v7 M3)

FW-35.06, FW-36.09 and FW-38.11 each carry the original default in step 1. PRP-015 requires the M4 assembler to decide
at month 24 even if a producer is unfinished. FW-10.10's test exercises that case, yet its decision step only names
the trigger field. The M3 receipt is optional, so relying on it leaves the M4 writer without a fail-closed value.

Exact current text

~~~text
Inputs: At the M4 cut cite the available FW-35.06, FW-36.09 and FW-38.11 M3 module-entry digests.
Step 2: Without required evidence at the cut, record `UNMEASURED-KILLED` with its typed disposition, conclusion,
      action, fallback and re-open trigger.
Property tests: Test the five module decisions at the cut, also with their M3 producer unfinished. Missing evidence must yield
   the typed unmeasured fallback, with its re-open trigger.
~~~

**Fix.** Add to FW-10.10 step 2 “Use the recorded re-open trigger when available. With none recorded, use these [U]
defaults: KILL-DUR-61, a new measured PROT-SURF-60 series with sealed held-out counts. KILL-RUNG-150, a new G-RUNG-06
attempt on held-out measured network data. KILL-GYM-150…152, a new passing gate record for the affected module plus
the missing evidence.” Assert the exact trigger in each missing-receipt plant and reject a shelving with no trigger.
Add “Shelved module has no re-open trigger | Module record fails validation” to the failure table, and require the
trigger and test results in the month-24 entry's Done when and item 10. Keep all decision dispositions and the no-wait
handoff.

### M3 · FW-10.10 retains the ADR-015 guards, but the recorder tests leave the restored branches implicit (cc_v7 M4 and L18)

The durability retention step and failure row are present, and the comfort fallback explicitly retains its harness.
KILL-RUNG-150 now gives a state for absent data or a never-opened `fchem-rung-md`, and a `Continue` outcome. The
recorder test never asserts that the named artifacts survive a kill, or that a failed gate with eligible data shelves
SpatialCure even if the other gate passes. The graph-first fallback test leaves these inputs and the positive arm
unspecified.

Exact current text

~~~text
Step 2: Without eligible data, or if
     `fchem-rung-md` never opened (KILL-RUNG-04), record `UNMEASURED-KILLED`, `Unavailable`. Both passing keeps
     `SpatialCure` eligible (`Continue`). Retain graph-first-only cells, the harness, the planted builders and
     FCHEM-RUNG-TOPOLOGY-ALTERED if shelved.
Property tests: Test the graph-first fallback and rejection of a shelving without a trigger.
Failure table: | A fired module kill deletes or renames the module, its harness or planted arms | ADR-015 violated; G-WEDGE-04 row 5 red |
~~~

**Fix.** In step 2 say “At M4, a failed G-VV-CG3-61 known-small-network arm or a failed G-RUNG-06 held-out measured
comparison against graph-first fires KILL-RUNG-150 (§51.1). Without eligible data or if `fchem-rung-md` never opened
(KILL-RUNG-04), record `UNMEASURED-KILLED`, `Unavailable`. If the crate opened and both eligible arms passed, retain
`SpatialCure` as eligible and record `Continue`.” Keep the graph-first, harness, builder and refusal clauses. Name
each failed gate with the other passing, absent data, unopened crate and both passing as fixture cases. Verify the
held-out data are w_sol, ν_e or swelling, as §51.1 specifies. Also plant a fired KILL-DUR-61 record that omits its
retained design, cards, harness, planted arms or FW-35.06 record, and a KILL-GYM-150 fallback that drops the virtual
harness. Assert that both fail row 5. The honest records retain those artifacts and apply the §51.1 fallbacks. On
KILL-GYM-150, TASK-J-A-60-01 is scored on measured values and the `J0-touch` trade-off report remains. Add the named
checks to Done when and item 10. Include retained cards and the hand-off record in the ADR-015 failure row.

### M4 · BD-181 still has two live hash definitions (cc_v7 M8)

BD-181.01 step 2, its log field and Done when specify §41.5. BD-181.03 names the same input, and BD-181.05 consumes it.
BD-181.01 item 4 gives a negative control without superseding items 1–2. Its body tests only HEAD equality. BD-181.07
step 1 independently requires tree hashes even though its item 4 and closing evidence require the §41.5 hash. A HEAD
check can pass with locally modified tracked bytes. A Git tree object ID does not attest the §41.5 byte stream.

Exact current text

~~~text
BD-181.01 item 1: each revision is recorded with its reason and its tree hash
BD-181.01 item 2: Revision check: each sibling's HEAD equals its recorded revision; tree hashes recorded
BD-181.01 item 4: Each sibling's recorded hash is the §41.5 tracked-file hash, and a planted git tree hash in its place fails the record check.
BD-181.01 test: Revision check: each sibling's HEAD equals its recorded revision.
BD-181.07 step 1: At one git rev, re-verify: sibling revisions and tree hashes; the clone's tracked files at the lock-rev hashes;
~~~

**Fix.** In BD-181.01 items 1–2 replace `tree hash` or `tree hashes` with `§41.5 tracked-file hash` or `§41.5
tracked-file hashes`, keeping the workspace-only qualification, pin reasons and HEAD check. Extend the existing
record check to recompute each sibling digest from the ordered `git ls-files` path/byte pairs and domain (§41.5).
Require the honest recomputation to match, a planted Git tree hash to fail, and a changed tracked file at unchanged
HEAD to fail. Add “Recorded §41.5 sibling digest differs from recomputation | Reject the sibling record and do not
release the `upstream.lock` hand-off” to the failure table. In Done when require both HEAD and digest checks to pass.
In BD-181.07 step 1 replace `sibling revisions and tree hashes` with `sibling revisions and recomputed §41.5 tracked-file
hashes against upstream.lock`. Use that same check in the close-out test and failure table. Retain the wrong-revision
and resolution controls and the separate re-hash of FrankenSim's tracked files after lock restoration.

## Low

### L1 · FW-26.04 leaves the probe-only closure ambiguous (cc_v7 L15)

Purpose, references and the opening precondition name both engines, and FW-26.01 keeps a no-engine row gated. The
FW-26.04 title and positive closure criteria still say “SR3 engine” while item 5 says “neither leaves this child open”.
The probe-only path should be unambiguous from the required result.

~~~text
Title: Run the same workflow on FrankenChemistry's SR3 engine and export its provenance graph and outputs
Done when: The frozen workflow ran on the SR3 engine at both states on a BD-606-qualified host
Item 5: neither leaves this child open
~~~

**Fix.** Use `FrankenChemistry's admitted row-26 engine` in the title and “the admitted row-26 engine (`fchem-rung-md`
or the live BD-402-passing probe engine)” in Done when and item 1. Replace the item 5 fragment with “If neither engine
qualifies, the child stays open and gated under ADR-015.” Preserve the gas-leg `Unavailable` case and no-runner
refusal. In the translation control use a qualified live probe with `fchem-rung-md` closed, alongside the row-1 case.

### L2 · BD-176.08's tests show when the kill fires but do not check the corrected action (cc_v7 L20)

Item 5 and the Purpose are now unambiguous. Step 2, the test and Done when leave the two actions implicit.

~~~text
Step 2: Decide each trigger; record the disposition (`CriterionNotMet` if any fires) and, if fired, the fallback.
Done when: The three measurements and the disposition are recorded with the three-field status, the threshold tests pass, and the
liveness arm is live.
~~~

**Fix.** Add to step 2 “With no separately registered policy, a fired kill records `Stop` for the standalone foil
audit and retains the in-campaign winning-candidate check. An unfired kill records `Continue` (§51.1, §54.0 rule 7).”
Extend the existing fired and honest fixtures to assert those actions and the retained check. In the firing failure
row name `Stop` and the retained check. Add “the default action checks pass” to Done when and to item 5. Keep the
three thresholds and field separation.

### L3 · BD-163.04 still labels its unit test `check-contracts` read-back (cc_v7 L24)

BD-457.06 now has one conformance-list writer step and separates its local test from the heading check. BD-163.04
item 8 supersedes the incorrect attribution in item 6. Its Unit section still uses the old attribution as the test
label, and its closure evidence only calls out the diff and `check-contracts` output.

~~~text
Unit: - `check-contracts` read-back: `fchem-gym/CONTRACT.md` `## Conformance tests` lists `G-GYM-05` with its planted arms
  and test names, and `xtask check-contracts` passes (§44.5, §48.2).
Done when: `fchem-gym/CONTRACT.md` accepted by `check-contracts`.
~~~

**Fix.** Replace the unit bullet with “The local conformance read-back checks G-GYM-05 in `fchem-gym/CONTRACT.md` for
each arm, its planted defect where applicable and its test names. A missing arm or test name fails. `xtask
check-contracts` checks the headings (§44.5, §48.2).” In Done when and the evidence list require the local read-back
result alongside the heading check. Keep item 8 and the separate GateKind read-back, ≥ 90 / 100 criterion and
gap-ladder-only outcome.

## Checks of all verifier findings

| cc_v7 | Result |
|---|---|
| H1 | **Partial, High H1 above.** B1 restores the physical observation and planted worlds in FW-10.10. Item 13's apparent chronology, the receiver's adjacent G-GYM-61 predicate and the recorder tests need the exact §51.1 conditions. |
| H2 | **Closed.** B25–B28 declare numerical semantics, bound provenance, replay scope, stochastic estimand and portability in all four BD-308 children. Each has a local missing-row or missing-property unit test and a superseding item covering all five; .02 and .03 explicitly correct the templated operation names. Existing constructor, tensor refusal and optimizer tests remain. |
| M1 | **Partial, Medium M1 above.** P1–P4 add counterface without losing the bound groups, element or charge closure, no-reaction requirement or `1e-12` relative criterion. B29–B31 update the parent and child copies. BD-354.04's Purpose and item 1 still describe a five-reservoir oracle. |
| M2 | **Closed.** B8–B10 move the decision criteria out of FW-35.06 items 2, 3 and 5, FW-36.09 items 2 and 4, and FW-38.11 items 1, 2, 4 and 5 with explicit supersession. The local digest and shelving-trigger checks remain. FW-10.10 tests measured/unmeasured separation, post-firing PROT-AGE-07 refusal and the unset-tolerance replay. Step 2 forbids `CAP-QUEUED` in the missing-evidence branch. The producing children close on their M3 evidence. |
| M3 | **Partial, Medium M2 above.** B8–B10 restore each original step-1 default. FW-10.10's no-receipt branch still has no local default. |
| M4 | **Partial, Medium M3 above.** B1 restores the two retention clauses and adds an ADR-015 failure row. The record still needs the artifact-retention plants. |
| M5 | **Closed by R10 agy_p5.** FW-10.10's Inputs and step 4 cover unopened or opened-but-incomplete arms without a producer receipt, its property test plants a missing opened-but-incomplete manifest kill, the honest control includes it, and item 12 extends the superseding cap item 9. Completed measured dispositions survive. |
| M6 | **Closed by R10 agy_p5, holds after R11 cod_p13.** FW-47.04 item 8 clearly supersedes item 7's misdirected pointer and item 4's `[U]`, while keeping item 6's reserve-preserving scaling. The property test still adds the unchanged reserve and uses each pathway's own wall-time receipt. R11's available-receipt and no-receipt changes in .04–.05 preserve the ratio, seal and deferral. |
| M7 | **Closed for decision ownership.** B11–B16 and B24 plus R10 agy_p5 give the five M4 decisions to FW-10.10 in the epics, FW-35.02/.03, FW-36.06 and FW-38.04/.07/.10. FW-38.10's item 6 supersedes the old .11 pointer. BD-175.07 distinguishes the FW-38.11 M3 hand-off while still allowing an already decided record from FW-30.10. FW-38's separate virtual-arm dependency is covered by the later proposal below. |
| M8 | **Partial, Medium M4 above.** B2–B4 and P13 agree on the §41.5 encoding and recorded digest. The two stale producer items and the close-out step still require tree hashes. |
| M9 | **Closed.** BD-167 lists BD-152 as a live direct `blocks` prerequisite. BD-167.02/.04/.06 run the BD-152-backed cases in their Done when text and supersede their old waits. B32 explicitly supersedes BD-167.06 item 6's deferral. BD-167.09 requires all three results; synthetic provenance and the BD-180 rerun survive. |
| M10 | **Closed.** B33–B36 give conformance content to each bead's own read-back and headings to `check-contracts`. Design steps, unit tests and superseding items agree for BD-302.08/.10 and BD-303.02/.03. BD-303.04 retains its local GF-44 test-name check and its no-plant case. |
| M11 | **Closed.** B37's item 7 supersedes BD-163.04 item 2's redeclaration. Step 3, Unit and Done when read BD-505's registered kind. The 90/89 boundary, interval control and gap-ladder-only consequence are retained. |
| L1 | **Closed.** P5 reports 1,586 distinct App. K rows, including backticked `J0-rise` and `trace-0`. |
| L2 | **Closed.** P6 points PD-637 to §50.2's G-RUNG-51 register row. §56.5 and BD-353.06 keep the ternary cross-term plant and honest frame control. |
| L3 | **Closed.** P7's meaning has twelve words and covers dynamics absent, rate requested from free energy and unequal-spec reuse. The §18.5 and §29.6 references remain. |
| L4 | **Closed.** P8–P10 record the PRP rerun and the single BD-167 → BD-152 edge. The history and live `blocks` edge agree. |
| L5 | **Closed.** P11–P15 preserve the words and put all five specified blocks within 118 columns, with new maxima 115, 117, 118, 118 and 117. |
| L6 | **Closed.** P16 reads `SO42- is S, O42, charge -1`, consistent with the atom-count grammar and sign-first charge. |
| L7 | **Closed.** P17–P18 add §16.7 to FH-NO-BRIDGE and §23.3 to PARTITION-UNMEASURED in App. K. Both existing codes still have §29.6 entries and the previous references. |
| L8 | **Closed for the named set.** 52/52 named children have zero over-width description prose lines, excluding tables, headings and verbatim plan cells. BD-130.04's R11 cc_p12 reference reflow and FW-47.04's R11 cod_p13 changes also pass that check. |
| L9 | **Closed.** B17 gives FW-30's Work cell the amended row 30 verbatim, including `Pending`/`OperationallyBlocked` for missing registration. R11's .11 close-out still verifies deferred and eligible outcomes separately. |
| L10 | **Closed by R10 agy_p5.** FW-37.01 gives the verbatim unequal-spec clause and provenance, and retains the typed unequal-spec refusal and separate mandatory-axis test. |
| L11 | **Closed.** B18 and R10 agy_p5 restore month 30 for KILL-GYM-494, the earlier A05 tranche exception for KILL-PORT-40, and clean indentation and punctuation. Item 6 supersedes the old quote. |
| L12 | **Partial, High H2 above.** FW-36.08 now quotes §18.5 correctly and item 5 removes the `[U]` ratio qualifier. Its Unit section still permits scoring without a seal. |
| L13 | **Closed by R10 agy_p5.** FW-28.08's failure row cites §20.4 KILL-RUNG-62. The contaminated or unsealed comparator remains unscored. Only the discovery statistic and optional internal split remain `[U]`. |
| L14 | **Closed by R10 agy_p5.** FW-24.10, FW-31.06, FW-32.10, FW-33.08 and FW-34.09 apply the amended cap rule in Purpose and steps, test unfinished and completed measured arms, and supersede the old scope in acceptance. An evaluated transfer arm retains its measured disposition. |
| L15 | **Partial, Low L1 above.** B20 and B21 fix Purpose, references and FW-26.01's gated state. FW-26.04's positive closure text still varies from its opening alternatives. R11 FW-26.05 preserves density evidence with the gas leg unavailable. |
| L16 | **Closed.** B22 calls G-CLM-40 the perception-study arm. Tests, failure and acceptance still use its decision date or tranche end, with missing registration unmeasured. |
| L17 | **Closed.** B16 has FW-38.10 cite KILL-GYM-150's §51.1 fallback and FW-10.10 as its consumer. The unset-tolerance receipt remains `Pending` before the cut and `OperationallyBlocked` at it. |
| L18 | **Partial, Medium M3 above.** B1 restores `UNMEASURED-KILLED`/`Unavailable` and `Continue`. FW-10.10 still needs explicit both-gate, absent-data, never-opened and eligible-passing decision controls. |
| L19 | **Closed.** B23 item 7 states that a KILL-RUNG-151 decision recorded before M4 keeps its disposition. FW-10.10 item 8 preserves an earlier measured decision. The capped, never-admitted-host control and rejection of later-dated records survive. |
| L20 | **Partial, Low L2 above.** B38 fixes item 5 in place and retains items 1–4. Body tests cover triggers rather than verifying their default actions. |
| L21 | **Closed.** B39–B40 explicitly supersede both older `[U]` clauses. BD-174.06 and BD-171.07 read the fallback-as-policy rule from §54.0 rule 7 and keep the trigger and three-field tests. |
| L22 | **Closed.** B41 has BD-503.06 read BD-505's `GateKind` in Done when, consistent with its step and register read-back. Item 5 already supersedes the original declaration clause; the four arms and planted policies stand. |
| L23 | **Closed.** B41–B44 replace the undocumented conformance form with one entry per gate arm or rule and the required fields. Only formatting syntax stays `[U]`. The local content and register reads remain. |
| L24 | **Partial, Low L3 above.** B45 unifies BD-457.06's writer in step 4 and its item 8 assigns the content check locally. B37 does the same for BD-163.04's acceptance. Its Unit section and closure evidence still need to make the distinction. |
| L25 | **Closed by R8 cc_p11.** BD-139.05 has the parent clause in Delivers, the manifest and check in Files, §54.10/§56.7/FW-10.10 in references, BD-175.07 named at the hand-off and an independent §51.1 dated-kill oracle with all six examples. The missing-kill and unbound-manifest plants, 36-month H and late-roster rule, and the owner-default path remain. |
| L26 | **Closed.** R8 cc_p11's PASS is present. BD-141.01 requires 254 canonical codes (80 + 174), 6 named and 32 numeric aliases, checks no. 959 and explicitly supersedes both 253 items. BD-100.07 still refuses `FCHEM-CLM-GATE-AS-EVIDENCE` with no KILL-WEDGE-14 event in the step, unit test, failure table, Done when and superseding item. The live R9 cc_p13 revision adds conformance entries and preserves that behavior. |
| Outside 1 | **Closed by P19–P20.** App. K's FCHEM group is 292 rows, comprising 254 canonical codes, 6 named aliases and 32 numeric aliases. |
| Outside 2 | **Closed by P21–P22.** §56.1 distinguishes the historic post-R3X chains 7/27/41/50 from the current 7/27/42/52, confirmed by the checker. |
| Outside 3 | **Still open, outside the graded totals.** §26.6's KILL-GYM-152 row reads “By the M4 exit G-GYM-62 has not passed, or no measurement chosen by `study.identify` has identified a combination the gap-ladder design left flat”. Replace that fragment with “By the M4 exit G-GYM-62 has not passed on its planted worlds, or no physical measurement chosen by `study.identify` has identified a parameter combination that the gap-ladder design left flat”. Keep the gap-ladder fallback. No new ID is needed. |

R11 cod_p13 separately proposed moving FW-38.10's M4 virtual comfort arm out of the M3 close-out dependency. FW-38.12
now cites M3 hand-off digests in place of M4 kill decisions, as M7 requires. Its dependency on FW-38.10 remains, and
§56.6 row 39 still closes on `G-GYM-60, G-GYM-61, G-GYM-62`. The phase split is documented in `ROUND_11_cod_p13.md`
and remains a plan proposal outside this fix pass.

## Read-only checks

- Replayed all 22 logged exact-string plan replacements against `08e4204^`. Every old block matched once in sequence
  and the result is byte-identical to the committed plan and to the live plan. Git coalesces the replacements into 18
  hunks, with 44 insertions and 37 deletions. The fix introduces no new plan IDs. Relative to `3512c3b`, the five new
  PRP IDs are PD-634 through PD-638. Each has exactly one App. K row and a §50.2 gate-register occurrence, respectively
  G-RUNG-491, G-GYM-494 (two), G-RUNG-51 and G-DUR-50. Refusal no. 959 already has its §29.6 and App. K entries.
- Checked the 55 issue edit headings and their logged replacement blocks against live descriptions and acceptance,
  allowing whitespace reflow. BD-139, BD-167 and BD-354 each match their plan Done-when cell and acceptance item 1
  verbatim. FW-30's Work cell matches row 30. The BD-354.09 quote carries the updated parent closure domain.
- `check_beads_dag.py` exited 0 with `ALL OK`, 258 beads, 694 edges, 75/75 branch projections and all negative controls
  refused. `check_plan_ids.py` exited 0 with 1,883 defined, 1,812 referenced, the 21 known undefined references, no
  App. K duplicates, zero cycles and zero topological-order violations.
- `bead_coverage.py` exited 0 with 3,052 issues, 358 named subsections, one exemption and zero uncovered. It matched
  1,584 App. K IDs with zero uncovered. Its regex skips the two backticked rows. The direct row count is 1,586.
- The three checker results above are from this recheck. The fixer log contains the integration's `verify` and `lint`
  results. The recheck scope excluded the importer and all writes to the plan or tracker.

PASS PRP RECHECK cod_r1 DONE
