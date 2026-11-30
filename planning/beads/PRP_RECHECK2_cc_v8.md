# PRP cycle 1 FIX2 re-check · cc_v8

**Verdict.** One Medium and four Low findings remain. None of them is in the text cod_f4 wrote. All nine cod_r1
findings are fixed in live `br`, in steps, tests, failure tables, Done when, evidence and acceptance. None of these
fixes needed a plan edit, and no scope or epistemic rule was narrowed. Of the 29 findings cod_r1 marked closed, 28 are
still closed. The 29th, L14, is partial on FW-24.10, whose "verbatim" §54.10 quote moves a provenance tag. The other
findings are residue that cc_v7 and cod_r1 did not name:
- the plan's §26.6 rows for KILL-GYM-151 and -152 (cod_r1 Outside 3, still open);
- BD-181.02's log field;
- the PRP-046 conformance-entry rule in BD-456.07 and BD-500.06.

**Scope.** I read `PRP_RECHECK_cod_r1.md`, `PRP_FIX2_cod_f4.md` and the cc_v7 verify and fix logs. For each cod_r1
finding I decided from the plan what a complete fix needs. I then read the live text of every issue cod_f4 names with
`RUST_LOG=error br show <id> --json --lock-timeout 60000 --no-auto-import --no-auto-flush`: FW-10.10, FW-36.08,
BD-354.04, BD-181.01, BD-181.07, FW-26.04, FW-26, BD-176.08 and BD-163.04. I diffed each against its a940c32 text and
read its neighbours: FW-35.06, FW-36.09, FW-38.10–.12, BD-181.02/.03/.05 and FW-26.01/.05/.06. A final read at
07:20 UTC found all nine issues still at their cod_f4 timestamps (06:57–07:03 UTC). No polisher has rewritten them
since ebea303. R11 cc_p12's BD-176 and BD-354 lines (L55–L56) are wording-only rejoins, and cod_f4's held writes kept
them. ROUND_7_cod_p14, ROUND_9_cc_p13 and ROUND_6_cc_p10 do not touch the nine. Two read-only subagents rechecked
the 29 closed findings against live text read between 07:05 and 07:16 UTC. I verified their two non-closed results
myself.

## Medium

### M1 · BD-456.07 leaves the `CONTRACT.md` entry form `[U]`, with a default narrower than §48.2, and checks it only by `check-contracts`

PRP-046 amended §48.2 to fix the entry: "one entry per gate arm or rule, naming its id, its planted defect where it
has one, and its test names, written by the bead that runs that arm". `check-contracts` checks headings only. The
cc_v7 fix gave the four beads M10 and L23 named a local read-back of entry content, plus §48.2's fixed form. BD-456.07
was not named, and it still has both defects:
- its default entry is "gate id plus gate-record id", which drops the planted defects (PD-432, PD-177 and the
  improper-score plants) and the test names;
- its only content check is `xtask check-contracts`, so an entry missing an arm or a test name passes.

This is the M10 defect class, so it is graded Medium. R11 cc_p12 judged BD-456 unchanged (L28).

Exact current text

~~~text
Step 3: `fchem-gym`'s names the `ForecastRegistration` contracts BD-456.01 adds and the two gates that check them [U: entry form; default: gate id
   plus gate-record id].
Unit: - `check-contracts` read-back: `fchem-vv/CONTRACT.md` (G-DATA-04 extended, G-DATA-70 and BD-456.02/.05's CG5-01 rows)
  and `fchem-gym/CONTRACT.md` (BD-456.01's contracts and both gates) pass `xtask check-contracts` (§44.5, §48.2), and
  a list missing either fails the check.
Item 5: ... and fchem-gym (BD-456.01's ForecastRegistration contracts and the two gates that check them; entry form [U]) are updated (CG5-01), with a unit check
Item 6: ... and both fchem-vv/CONTRACT.md and fchem-gym/CONTRACT.md pass xtask check-contracts read-back
~~~

**Fix.** In step 3 replace the bracket with "§48.2 fixes the entry: one per gate arm or rule with its id, planted
defect where it has one, and test names; only formatting syntax is [U]." Replace the Unit bullet with: "Local
conformance read-back: each G-DATA-04 extended arm, each G-DATA-70 arm and BD-456.02/.05's CG5-01 rows in
`fchem-vv/CONTRACT.md`, and BD-456.01's contracts and both gates in `fchem-gym/CONTRACT.md`, are listed with id,
planted defect where it has one, and test names. A planted entry missing an arm or a test name fails the local test,
and the complete lists pass. `xtask check-contracts` checks the headings (§44.5, §48.2)." Add the failure row
"Conformance list omits an arm, planted defect or test name | Local read-back fails". Name the local result in Done
when and evidence. Append one item: "Supersedes item 5's '[U]' entry form and item 6's 'check-contracts read-back' for
entry content: this bead's read-back test checks the §48.2 entry fields, and `check-contracts` checks the headings
(§48.2)."
Keep the GateKind read-back, both gates' arms and the CG5-01 rows.

## Low

### L1 · §26.6 still states weaker KILL-GYM-151 and KILL-GYM-152 predicates than §51.1 (cod_r1 Outside 3, extended)

cod_f4 made FW-10.10 follow §51.1, which is right: §51.1 is the kill register. FW-38.11 quotes §51.1 verbatim, and no
bead follows §26.6. The plan itself still disagrees, though. §26.6 drops "on its planted worlds" from both gates. Its
KILL-GYM-152 row also drops "physical", so a virtual measurement would keep the module. Its KILL-GYM-151 row drops
"recorded J-A or J-B". cod_r1 listed only the -152 row, outside its graded totals; the -151 row has the same gap. This
is the only part of H1 that needs a plan edit.

Exact current text

~~~text
L5699: | **KILL-GYM-151** | By the M4 exit G-GYM-61 has not passed, or no campaign decision cites an envelope cell or a robust-front flag (E036): per-candidate verdicts only (ADR-063; R3X review, S23). |
L5700: | **KILL-GYM-152** | By the M4 exit G-GYM-62 has not passed, or no measurement chosen by `study.identify` has identified a combination the gap-ladder design left flat (E036): designs from the gap ladder only (§27.4; ADR-063; R3X review, S23). |
~~~

**Fix (plan, two exact-string edits, no new ID).** In L5699 replace "G-GYM-61 has not passed, or no campaign decision
cites" with "G-GYM-61 has not passed on its planted worlds, or no recorded J-A or J-B campaign decision cites". In
L5700 replace "G-GYM-62 has not passed, or no measurement chosen by `study.identify` has identified a combination the
gap-ladder design left flat" with "G-GYM-62 has not passed on its planted worlds, or no physical measurement chosen by
`study.identify` has identified a parameter combination that the gap-ladder design left flat". Keep both fallbacks.
App. K's one-line meanings (L16279–16280) can stay as they are.

### L2 · BD-181.02 still logs the FrankenSim "clone tree hash" (M4 residue)

cod_f4 removed the sibling tree hash from BD-181.01 and BD-181.07. BD-181.02's log field still names a "clone tree
hash" for the FrankenSim clone. That clone's lock-rev hash is §41.5's `deps_clone_blake3`, which `check-stack-lock`
compares (§32.5, §41.5 L9597, L9626–9632). A Git tree object ID is a different value, and the same bead's §56.0 line
says `inputs` holds BLAKE3 hashes. BD-181 is in ROUND_7_cod_p14's partition.

~~~text
BD-181.02 logging: `xtask-smoke/<build|re-resolve|restore|re-hash>` [U], `crate` `xtask`, `git_rev`, `inputs` the clone tree hash,
~~~

**Fix.** Replace "`inputs` the clone tree hash" with "`inputs` the clone's §41.5 `deps_clone_blake3` tracked-file
hash". Add §41.5 to Plan references. No test changes.

### L3 · FW-24.10's "verbatim" §54.10 quote moves the `(beads D1)` tag (cod_r1 L14, partial)

cc_v7 L14 is otherwise closed in all five producers. FW-31.06, FW-32.10, FW-33.08 and FW-34.09 quote the amended
§54.10 row exactly. FW-24.10's step 7 quote leaves out the `(beads D1)` that the plan has after "recorded beside
them". It then appends the tag to the quote's end as "(beads D1; beads PRP)". Item 7 claims a verbatim quote. The
rule's substance is right.

~~~text
Plan L13213: ... with `OPEN-DUR-80`'s governing default recorded beside them (beads D1); an arm measured to completion before the M4 exit keeps its measured disposition, never `MEASURED-MISS` without a measured miss (beads PRP) |
FW-24.10 step 7: governing default recorded beside them; an arm measured to completion before the M4 exit keeps its measured
   disposition, never `MEASURED-MISS` without a measured miss (beads D1; beads PRP)".
~~~

**Fix.** In step 7 replace "recorded beside them; an arm measured" with "recorded beside them (beads D1); an arm
measured", and replace "without a measured miss (beads D1; beads PRP)\"" with "without a measured miss (beads PRP)\"".

### L4 · BD-500.06 keeps the `[U]` entry form that L23 removed elsewhere

This is the L23 defect in a bead that cc_v7 did not name. Its default carries planted defects and test names, and it
has a local read-back (Unit: "a test reads back the G-CLM-80 entry"). Only the form is wrongly left open, and it is
keyed per gate rather than per arm.

~~~text
Step 3: BD-500.01's, BD-500.02's and BD-500.03's. [U: the entry's form; default one line per gate id with its planted
   defects and test names, beside the `## Determinism class` table.]
~~~

**Fix.** Replace the bracket with "§48.2 fixes the entry: one per gate arm or rule with its id, planted defect where
it has one, and test names; only formatting syntax is [U]." Keep the location beside the `## Determinism class` table
as the [U] formatting default.

Not graded: 56 live issues still contain "check-contracts read-back" or "verified by xtask check-contracts", among
them BD-144.09–.11, BD-145.10–.12 and BD-153.04–.10. Some later supersede it in place, such as BD-163.04 item 8 and
BD-302.08. I did not judge the rest one by one. The next polishing pass of each family should apply PRP-046 there.

## Checks of cod_r1's nine findings (fixed by cod_f4)

| cod_r1 | Result |
|---|---|
| H1 | **Fixed in `br`.** FW-10.10 step 2 states both §51.1 predicates. KILL-GYM-151 fires "if G-GYM-61 has not passed on its planted worlds or no recorded J-A or J-B campaign decision cites an envelope cell or a robust-front flag". KILL-GYM-152 requires a "physical measurement chosen by `study.identify`", met "by the cut in either order". Both fallbacks and harnesses are kept. Item 13 is replaced in place, with no `after`. The module tests cover campaign-without-pass, pass-without-citation, virtual-only with pass, physical-without-pass and honest-physical-before-pass. There is a new failure row, and Done when, evidence and item 10 require the controls. No bead quotes a weaker predicate. The plan's §26.6 rows remain: see L1. |
| H2 | **Fixed.** FW-36.08's Unit bullet now says an absent or late seal blocks bracket scoring. The honest control seals [0.5×, 3×] per model family before evaluation, and a record missing or misbinding the seal digest is rejected. Step 5 scores only against the timely seal. Step 6, the log `inputs` and the evidence bind the seal digest. Two failure rows were added. Done when and item 5 name the missing- and late-seal plants and the sealed control. Item 5 explicitly supersedes item 4's `[U]`, and item 1 keeps the over-cap plant, the guessed-budget plant and ≥ 3 runs. This matches §18.5 L3947. |
| M1 | **Fixed.** BD-354.04's Purpose and item 1 name `counterface`. Step 2 and Done when require the oracle to cover all six reservoirs and the bound network groups. A hand-built three-step control with a nonzero `CounterfaceTransfer` fails if the oracle omits it, and it has a failure row. The `1e-12` relative bound, exact element and charge closure, the reaction-free arm (item 2) and item 4's generator scope are kept. BD-354's cells still equal §56.5. |
| M2 | **Fixed.** FW-10.10 step 2 uses the recorded re-open trigger, or else a per-kill `[U]` default taken word for word from FW-35.06, FW-36.09 and FW-38.11 step 1. The step adds no wait. The property test asserts each exact default and the survival of a recorded trigger, and rejects a shelving without one. The failure row "A shelved module has no re-open trigger" was added, and Done when and item 10 require both. |
| M3 | **Fixed.** KILL-RUNG-150 follows §51.1 L12546: either arm failing fires it; absent data or a never-opened crate gives `UNMEASURED-KILLED`/`Unavailable`; both passing gives `Continue`. The tests split each single-gate failure, absent data, the unopened crate and both passing, on held-out w_sol, ν_e or swelling. The KILL-DUR-61 retention plant and the KILL-GYM-150 virtual-harness plant fail row 5. The honest fallbacks keep measured TASK-J-A-60-01 scoring and the `J0-touch` report. The ADR-015 row now names cards and the hand-off record. |
| M4 | **Fixed for the sibling hash.** BD-181.01's step 2, E2E check, failure row, Done when and items 1–2 use the recomputed §41.5 digest together with HEAD. A substituted Git tree hash fails, and so does a same-HEAD byte change. Item 4 now agrees. BD-181.07's step 1, sibling-custody test, failure row and Done when check HEAD and the recomputed digest against `upstream.lock`, and FrankenSim's lock-rev re-hash stays separate. BD-181.03's wrong-revision and resolution controls are unchanged. One "clone tree hash" log field remains in BD-181.02: see L2. |
| L1 | **Fixed.** FW-26.04's title, Purpose, Done when and items 1, 2 and 5 name the admitted row-26 engine (`fchem-rung-md` or the live BD-402-passing probe). The translation control runs both with row 1 open and probe-only. "Neither engine qualifies" now leaves the child open and gated (ADR-015), with a failure row. The gas-leg `Unavailable` and no-runner refusal are kept. FW-26's decomposition row carries the new title. No "SR3 engine" text is left in the tracker. |
| L2 | **Fixed.** In BD-176.08, step 2, a new fixture bullet, the firing failure row, a new `Continue` row, Done when, evidence and item 5 record `Stop` and keep the in-campaign check when the kill fires, and record `Continue` when it does not. This matches §54.0 rule 7 L13002–13006. The three thresholds and the three-field status are kept. No other bead gives KILL-GYM-07 a conflicting action. |
| L3 | **Fixed.** BD-163.04's step 4, Unit test, new failure row, Done when and evidence separate the local content read-back from the `check-contracts` heading check. Missing-arm and missing-test-name plants fail. Items 7 and 8, the BD-505 GateKind read-back, the 90/89 boundary and the gap-ladder-only outcome are kept. |

## The 29 findings cod_r1 marked closed

Times are the live `updated_at`, in UTC, of the issues read.

| cc_v7 | Result |
|---|---|
| H2 | **Closed.** BD-308.01, .02, .03 and .05 (05:23) each declare the five §45.5 properties. Each has a missing-row or missing-property unit test and a superseding item naming all five; .02 and .03 correct the operation names. |
| M2 | **Closed.** FW-35.06 items 2, 3 and 5, FW-36.09 items 2 and 4, and FW-38.11 items 1, 2, 4 and 5 are superseded to FW-10.10 (05:23). FW-10.10 keeps the no-`CAP-QUEUED` rule, the PROT-AGE-07 revocation and the unset-tolerance replay. |
| M5 | **Closed.** FW-10.10's Inputs, step 4, cap property test and its honest control cover never-opened and opened-but-incomplete arms. Item 12 extends item 9, and completed measured dispositions survive. |
| M6 | **Closed.** FW-47.04 item 8 (06:35) supersedes item 7 and item 4's `[U]` with `estimate_s / measured_wall_s`. Item 6's reserve scaling is kept, and FW-47.05 keeps its 0, 1–2 and ≥ 3 pathway cases. |
| M7 | **Closed.** FW-38, FW-36, FW-36.06, FW-38.04, .07, .10, .12 and FW-35.02/.03 name FW-10.10 as the decider. No live text has an M3 bead deciding a kill. BD-175.07's 06:58 change by R11 cc_p12 is line rejoins only. |
| M9 | **Closed.** BD-167 (06:52) has the `blocks` edge to BD-152. Its Done when, item 1 and BD-167.09's quote equal plan L14198. Children .02, .04 and .06 run the BD-152 cases, with their old holds superseded. R11 cc_p12 changed only wording. |
| M10 | **Closed for the named beads.** BD-302.08 (07:11), BD-302.10, BD-303.02 (07:10), BD-303.03 and BD-303.04 read entry content back locally and leave headings to `check-contracts`. The R11 cc_p12 edits only rejoin text. Unnamed siblings: see M1 and "Not graded". |
| M11 | **Closed.** In BD-163.04, item 7 supersedes item 2. Step 3, Unit and Done when read BD-505's GateKind, which §48.2 says BD-505 declares. cod_f4's L3 edit did not touch these. |
| L1 | **Closed.** App. K Total reads 1,586 (L15628). The plan has not changed since 08e4204, and its md5 is the same at ebea303 and live. |
| L2 | **Closed.** PD-637 points to §50.2 G-RUNG-51 (L17028). BD-353's cells equal §56.5, and BD-353.06 keeps the cross-term plant and the honest control. |
| L3 | **Closed.** RATE-DYNAMICS-UNDECLARED's meaning has twelve words (L17297). |
| L4 | **Closed.** §56.1 records the PRP rerun and the one BD-167 → BD-152 edge, matching the live edge. |
| L5 | **Closed.** The five blocks (P11–P15) are unchanged in the live plan. |
| L6 | **Closed.** L2835 reads "SO42- is S, O42, charge -1". |
| L7 | **Closed.** FH-NO-BRIDGE cites §16.7 (L17210) and PARTITION-UNMEASURED cites §23.3 (L17211). |
| L8 | **Closed.** A script over the live text of all 52 named children finds no over-width description prose and no paragraph split mid-sentence. |
| L9 | **Closed.** FW-30's three cells are byte-equal to §56.6 row 30. |
| L10 | **Closed.** FW-37.01's INV-RUNG-470 quote matches L3949, and the unequal-spec refusal is kept. |
| L11 | **Closed.** FW-33.08 dates KILL-GYM-494 at month 30, with the A05 exception for KILL-PORT-40. Item 6 supersedes item 4. |
| L13 | **Closed.** FW-28.08's failure row cites §20.4 KILL-RUNG-62. Only the statistic and the split stay `[U]`. |
| L14 | **Partial (L3 above).** All five producers apply the amended cap rule and test unfinished and completed arms. Four quote §54.10 exactly; FW-24.10's quote misplaces `(beads D1)`. |
| L16 | **Closed.** FW-25.05 calls G-CLM-40 the perception-study arm. "workbench" is gone. |
| L17 | **Closed.** FW-38.10 step 2 has FW-10.10 apply KILL-GYM-150's §51.1 fallback. The Pending-then-OperationallyBlocked tests are kept. |
| L19 | **Closed.** FW-37.10 item 7 and FW-10.10 item 8 keep a decision recorded before M4. The later-dated-record rejection is kept. |
| L21 | **Closed.** BD-174.06 item 5 and BD-171.07 item 6 (06:50) supersede both `[U]` clauses. Step 3 and the Unit test record `Stop` when fired and `Continue` otherwise. |
| L22 | **Closed.** BD-503.06's Done when reads its GateKind from BD-505, and item 5 supersedes item 4. |
| L23 | **Closed for the named beads.** BD-503.06, BD-159.08, BD-160.07 and BD-168.09 state §48.2's fixed entry. Unnamed siblings: see M1 and L4. |
| L25 | **Closed.** BD-139.05 keeps the cap-manifest clause, the files, the references, the §51.1 dated-kill oracle with all six kills, both plants and the owner-default path. |
| L26 | **Closed.** BD-141.01 has 254 canonical codes (80 + 174), 6 named and 32 numeric aliases, and no. 959, superseding the 253 items. In BD-100.07 (06:41), the refusal with no KILL-WEDGE-14 event holds in the step, the Unit test, the failure row, Done when and item 5. |
| Outside 1 | **Closed.** The App. K FCHEM heading reads 292 (L17048). |
| Outside 2 | **Closed.** §56.1 gives 7/27/41/50 as historic and 7/27/42/52 as current (L13725, L13803). The checker agrees. |
| Outside 3 | **Still open:** see L1. |

No superseded acceptance item is left live in conflict with its replacement in the nine fixed issues. Older items stay
only where a later item names them and supersedes them: FW-36.08 item 4's `[U]`, BD-163.04 items 2 and 6, and
FW-10.10 item 2's run-on. The subagents found three lines in FW-47.04, FW-47.05 and FW-37.10 left split by earlier
reflows. These are wording only.

## Read-only checks

- `check_beads_dag.py`: ALL OK.
- `check_plan_ids.py`: 1,883 defined, 1,812 referenced, 21 known undefined references, dup_in_K=0, cycles=0,
  topo_order_violations=0.
- The plan's md5 is the same at ebea303 and in the working tree (`f9c9b01f…`), so cod_f4 made no plan hunk.
- I did not run `import_beads.py verify` or `lint`, because `verify` rewrites generated files. cod_f4's log records
  VERIFY OK and lint 0. I wrote nothing to the plan or the tracker.

PASS PRP RECHECK2 cc_v8 DONE
