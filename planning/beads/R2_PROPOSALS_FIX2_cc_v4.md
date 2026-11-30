# Round-2 Phase C re-check fixes by `cc_v4` (FIX2)

Source: [R2_PROPOSALS_RECHECK_cc_v4.md](R2_PROPOSALS_RECHECK_cc_v4.md). The lead applied the re-check's H1. This pass
applies M1, L1 and L2 as that file states them. For L2, the lead authorized rewriting each superseded item in place, in
exactly the named children.

Every `br` write re-read the issue first and passed its `updated_at` to `--if-unchanged`. Each write used
`RUST_LOG=error` and `--lock-timeout 60000`, never `--force`. A checklist went in whole through
`--acceptance-criteria` as one argument list. A body went through `--description-file`. Each write was read back and
compared with the text sent, and each touched issue got the notes line `beads R2 Phase C re-check fixes (cc_v4): <id>`.
The helper is `brfix.py` in the session scratchpad. Each child waited until its family had its own entry line under
`## Families` in its polisher's log. The plan edit and L1 went first, as the lead allowed. Nothing was committed,
closed or deleted.

## M1 · Plan §47.3

Exact-string replacement in `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (one line became three; the other lines of
the paragraph are unchanged).

Old

~~~text
authenticating an identity (§47.7 rule 4). Each record type retains its specified signer and reviewer requirements.
~~~

New

~~~text
authenticating an identity (§47.7 rule 4), so such a record is a recorded attribution, never an authenticated
signature, until OPEN-OWN-100's ruling names an external custodian. Each record type retains its specified signer and
reviewer requirements.
~~~

Clause survival: the cooperative-default scope, the author/reviewer/rationale refusal, the integrity sentence, the
per-type signer rule, the external-provenance sentence and the owner-channel sentence are all unchanged. The deleted
rule "a recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external
custodian" is restored, scoped to suite-produced records.

## M1 · BD-068.07 (`fc-bd-068-lyv.7`)

Released by `ROUND_5_agy_p1.md:233`. This change is also L2's for this child (the re-check: "BD-068.07 follows M1's
wording").

Body, old:

~~~text
identity (§47.7 rule 4). The independent external provenance rules of §7.2 A3 and §27.3 still apply. Out of scope: the
~~~

Body, new:

~~~text
identity (§47.7 rule 4). Nothing in it is accepted as an authenticated cryptographic signature. The independent
external provenance rules of §7.2 A3 and §27.3 still apply. Out of scope: the
~~~

Item 4, old lead-in (the rest of the item is unchanged):

~~~text
- [ ] Supersedes only the signing scope in item 1:
~~~

Item 4, new lead-in:

~~~text
- [ ] Clarifies item 1's signing scope, whose 'nothing accepted as an authenticated cryptographic signature' stands:
~~~

Clause survival: item 1, including its "OPEN-OWN-100: nothing accepted as an authenticated cryptographic signature", is
unchanged, and item 4 no longer overrides it. Item 4's author/reviewer/rationale refusal, integrity sentence,
no-signing-keys sentence and external-provenance sentence are verbatim. The body gets back the guard that cod_f1
deleted, and its other sentences are unchanged. Items 1–3, 5 and 6 are unchanged and in order (6 → 6 items).

## L1 · BD-501 container (`fc-bd-501-s1p3`), Decomposition table

Old

~~~text
| BD-501.05 | Run G-GYM-80 arms (a) and (d): run-order drift and chamber planted worlds under CGR-80 | "run-order drift FPR 0.456 confounded vs 0.050 blocked, chamber design 0.252 vs 0.048, under CGR-80 envelopes"; honest blocks hold nominal level | BD-501.03, BD-501.04, BD-505 |
~~~

New

~~~text
| BD-501.05 | Run G-GYM-80 arms (a) and (d): run-order drift and chamber planted worlds under CGR-80 | "run-order drift FPR 0.456 confounded vs 0.050 blocked, chamber design 0.252 vs 0.048, and the honest randomized complete-block design at nominal level over independent seeds, under CGR-80 envelopes" | BD-501.03, BD-501.04, BD-505 |
~~~

Clause survival: the quote is now a substring of the §56 row. "Honest blocks hold nominal level" now appears inside
the quote as "the honest randomized complete-block design at nominal level over independent seeds". The acceptance
checklist is unchanged.

## L2 · Superseded child items rewritten in place

### BD-157.06 (`fc-bd-157-zgfm.6`)

Released by `ROUND_4_cc_p6.md:26`. Item 1, old (only the end changes):

~~~text
…; (5) an exposed public benchmark requesting the blind-novelty label (`FCHEM-CLM-EXPOSED-BENCHMARK`); (6) a retrospective cohort lacking §9.6 design requesting DUR4
~~~

Item 1, new:

~~~text
…; (5) an exposed public benchmark requesting the blind-novelty label (`FCHEM-CLM-EXPOSED-BENCHMARK`); (6) a retrospective cohort lacking §9.6 enrollment and ascertainment design offered for DUR4 (`FCHEM-DUR-INSUFFICIENT-UNITS`, naming the missing §9.6 element; §27.3 and §50.2 G-GYM-09)
~~~

Item 5 is dropped:

~~~text
- [ ] Supersedes only the DUR4 arm wording in item 1: a retrospective cohort lacking §9.6 enrollment and ascertainment design offered for DUR4 refuses `FCHEM-DUR-INSUFFICIENT-UNITS`, naming the missing §9.6 element (§27.3 and §50.2 G-GYM-09). The other planted cases and their refusal checks remain required.
~~~

Clause survival: item 1's `[850]` lead-in and cases (1)–(5) are verbatim. Case (6) carries item 5's whole content:
§9.6 enrollment and ascertainment design, DUR4, the code, the missing-element detail and both section citations.
Item 5's "other planted cases remain required" holds because those cases stay in item 1. Items 2–4 are unchanged and
in order (5 → 4 items).

### BD-120.07 (`fc-bd-120-h2g.7`)

Released by `ROUND_4_cod_p1.md:51`. Item 1, old spans:

~~~text
MEASURED-MISS only for a run that happened and missed; UNMEASURED-KILLED with OperationallyBlocked (no sampler, or OPEN-RUNG-17 unconfirmed at month 6) and Unavailable (no host) cite their source records and reopening condition;
~~~

Item 1, new spans (the rest of item 1 is unchanged):

~~~text
MEASURED-MISS only for a run that happened and missed (a measured BET-09 miss); UNMEASURED-KILLED with `OperationallyBlocked` cites either BD-402's no-passing-sampler verdict or BD-072's recorded OPEN-RUNG-17 default and the absence of confirmation at G-RUNG-07's month-6 end (a passing sampler does not override absent confirmation), and the dated no-runner Unavailable form (no host) stays distinct; both cite their source records and reopening condition;
~~~

Item 4 is dropped:

~~~text
- [ ] Supersedes the OperationallyBlocked evidence wording in item 1 and archived parent item 6: record the `OperationallyBlocked` KILL-RUNG-04 record citing either BD-402's no-passing-sampler verdict or BD-072's recorded OPEN-RUNG-17 default and the absence of confirmation at G-RUNG-07's month-6 end. A passing sampler does not override absent confirmation. MEASURED-MISS requires a measured BET-09 miss, and the dated no-runner Unavailable form remains distinct.
~~~

Clause survival: item 1's one-record mapping, §51 form, three §54.0 rule 7 fields, MEASURED-MISS restriction, source
records, reopening condition, kill gating and rch/RULE 1.1 tests are all verbatim. The two `OperationallyBlocked` bases
replace their shorthand "(no sampler, or OPEN-RUNG-17 unconfirmed at month 6)". Item 4's other clauses (passing sampler
does not override, measured BET-09 miss, distinct no-runner form) are now in item 1. The live child now replaces the
archived parent item 6 that item 4 cited. Items 2–3 are unchanged and in order (4 → 3 items).

### BD-142.07 (`fc-bd-142-vjyv.7`)

Released by `ROUND_4_cod_p1.md:58`. cod_p1 appended item 5 at 23:45 before this edit. Items 1 and 2, old spans:

~~~text
G-CLM-100 (BD-608; OS arm deferred),
G-CLM-100's OS arm is deferred until OPEN-OWN-100 chooses strong separation, never PASS
~~~

Items 1 and 2, new spans (item 2 is the whole item):

~~~text
G-CLM-100 (BD-608; OS arm deferred under the cooperative default, BD-608's actual OS-arm result recorded only after OPEN-OWN-100 chooses strong separation),
G-CLM-100's OS arm is deferred under the cooperative default until OPEN-OWN-100 chooses strong separation, never PASS; after that choice the record cites BD-608's actual OS-arm result
~~~

Item 4 is dropped:

~~~text
- [ ] Supersedes only the OS-arm wording in items 1 and 2: defer the OS arm under the cooperative default and record BD-608's actual OS-arm result only after OPEN-OWN-100 chooses strong separation. Deferred is never PASS. These records stay outside the wedge rows.
~~~

Clause survival: item 1's ten gate records and owners, "never as a wedge row" (item 4's "outside the wedge rows") and
"the checks pass" are verbatim. Item 2 keeps "deferred until OPEN-OWN-100 chooses strong separation, never PASS" and
gains item 4's after-choice result. Item 3 is unchanged, and cod_p1's item 5 is unchanged and is now item 4
(5 → 4 items). That item still says "In addition to items 1–4", which now counts itself. Its text was kept unchanged as
instructed. After this edit, at 23:51, cod_p1 appended its own item 5 under its append-only rule (`ROUND_4_cod_p1.md:94`):
"Supersedes the item-number reference in acceptance item 4: … additional to items 1–3. All of item 4's substantive
checks still apply." I left that later item as written, because the re-check did not name it. If the lead wants no
superseding item left here, item 4's "items 1–4" can become "items 1–3" and item 5 can then be dropped.

### BD-125.12 (`fc-bd-125-6fz.12`)

Released by `ROUND_4_cod_p1.md:66`. Item 1, old span (the end of the item):

~~~text
the sealed item 4 fixture set, and cites no CG2-02 pass
~~~

Item 1, new span:

~~~text
the sealed item 4 oracle-fixture hashes (CGR-08), and cites no CG2-02 pass; BD-136 cites the later CG2-02 execution record
~~~

Item 4 is dropped:

~~~text
- [ ] Supersedes the close-reason clause in item 1 and archived parent item 8: close reason names the G-DATA-09 record (ledger entry ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025)), the seal hash, the attempt-policy record and the sealed item 4 oracle-fixture hashes (CGR-08). BD-136 cites the later CG2-02 execution record.
~~~

Clause survival: item 1's closing revision, rch/RULE 1.1, Done-when matching, G-DATA-09 record with its D1P-025 ledger
wording, seal hash, attempt-policy record and "cites no CG2-02 pass" are all verbatim. The fixture set is now named
by its oracle-fixture hashes (CGR-08), with item 4's BD-136 sentence. Item 4's G-DATA-09, seal and attempt-policy
objects were the same as item 1's. Items 2–3 are unchanged and in order (4 → 3 items).

### BD-172.06 (`fc-bd-172-ecl2.6`)

Released by `ROUND_4_cc_p6.md:270`. Item 1, old span (the end of the item):

~~~text
reruns inside the journey (§56.0 rule 3; beads R2)
~~~

Item 1, new span:

~~~text
reruns inside the ordinary journey and all three shelved-input forms (§56.0 rule 3; beads R2)
~~~

Item 4 is dropped:

~~~text
- [ ] Supersedes item 1's form wording: rerun BD-506's J-B-05 discrimination step inside the ordinary journey and all three shelved-input forms, checking its structural classes, confusion graph, incremental information and best next action (G-GYM-82, §56.0 rule 3).
~~~

Clause survival: item 1's four checked outputs, G-GYM-82 `ObservabilityReport`, §56.0 rule 3 and provenance are
verbatim. "Inside the journey" now names the ordinary journey and all three shelved-input forms, as item 4 required.
Items 2–3 are unchanged and in order (4 → 3 items).

### BD-188.07 (`fc-bd-188-4gc3.7`)

Released by `ROUND_4_cc_p6.md:303`. Item 2, old span (the end of the item):

~~~text
(or with declared constraints), the values BD-189's `g-rung-15.toml` freezes; this bead closes on its declared values and needs nothing from BD-189
~~~

Item 2, new span:

~~~text
(or with declared constraints); this bead closes on its local evidence and needs nothing from BD-189, which qualifies the frozen values with a prior pass covering those values or a passing frozen-value rerun before timing
~~~

Item 5 is dropped:

~~~text
- [ ] Supersedes item 2's final-value assumption: the NVE energy-drift control passes the previously declared drift bound at this child's declared timestep and constraint set, unconstrained or with declared constraints. This child closes on its local evidence. BD-189 qualifies the frozen values with a prior pass covering those values or a passing frozen-value rerun before timing.
~~~

Clause survival: item 2's NVE run, declared drift bound ([U]; default declared before the run), declared timestep and
constraint set, unconstrained or declared-constraint option, and "needs nothing from BD-189" are verbatim. Only the
superseded "the values BD-189's `g-rung-15.toml` freezes" leaves. "Closes on its declared values" becomes item 5's
"closes on its local evidence", and item 5's BD-189 qualification hand-off now ends the item. Items 1, 3 and 4 are
unchanged and in order (5 → 4 items).

### BD-189.01 (`fc-bd-189-ryba.1`)

Released by `ROUND_4_cc_p6.md:318`. Item 1, old span:

~~~text
the timestep with any constraint set, equal to those BD-188's energy-drift control passed at;
~~~

Item 1, new span:

~~~text
the timestep with any constraint set, covered by BD-188's passing energy-drift control or by a passing rerun at the frozen values before timing;
~~~

Item 4 is dropped:

~~~text
- [ ] Supersedes the timestep and constraint wording in item 1: the frozen values must be covered by BD-188's passing energy-drift control or a passing rerun at the frozen values before timing. Item 3's consistency checks and all other freeze elements remain required.
~~~

Clause survival: the commit-before-timing rule, the named system and its [U] default, the bonded and long-range terms,
the excluded setup and window, the compiled configuration and the BD-606 host in item 1 are all verbatim. The timestep
clause now carries item 4's condition. Item 4's "item 3's consistency checks … remain required" holds because item 3
is unchanged. Items 2–3 are unchanged and in order (4 → 3 items).

### BD-189.02 (`fc-bd-189-ryba.2`)

Released by `ROUND_4_cc_p6.md:318`. Item 2, old (whole item):

~~~text
The runner refuses a timed run whose frozen timestep or constraint set differs from the one BD-188's drift control last passed at, until that control reruns on the frozen case
~~~

Item 2, new (whole item):

~~~text
The runner refuses a timed run unless a passing control covers the exact frozen timestep and constraint set, from BD-188 or a passing frozen-value rerun; the original tuple passing while a distinct frozen tuple fails, or has no rerun, denies launch and yields no eligible timing receipt
~~~

Item 5 is dropped:

~~~text
- [ ] Supersedes item 2's rerun condition: the runner requires a passing control on the exact frozen timestep and constraint set, from BD-188 or a passing frozen-value rerun. The original tuple passing while a distinct frozen tuple fails, or has no rerun, denies launch and yields no eligible timing receipt. Item 1's file/hash checks and item 4's honest direction remain required.
~~~

Clause survival: the refusal of a timed run whose frozen tuple differs from BD-188's pass survives, tightened: only a
passing rerun on the exact frozen values lifts it (cod_v1 H4). The old-pass and new-fail negative case, the denied
launch and the absent eligible receipt are item 5's text. Item 5's closing sentence holds because items 1 and 4 are
unchanged. Items 1, 3 and 4 are unchanged and in order (5 → 4 items).

### BD-501.10 (`fc-bd-501-s1p3.10`)

Released by `ROUND_4_cc_p6.md` (its `- BD-501 (10 children)` entry). Item 1, old span (the end of the item):

~~~text
with the Shadow Lab replay and the `ingest.observation` wiring recorded as BD-180's (BD-151, BD-167), never waited for
~~~

Item 1, new span:

~~~text
with the Shadow Lab replay of run-order drift, chamber design and the honest randomized complete-block nominal-level control over independent seeds under CGR-80, and the swapped-run `ingest.observation` wiring, recorded as BD-180's hand-off (BD-151, BD-167), never waited for, and closure on BD-501's own evidence
~~~

Item 4 is dropped:

~~~text
- [ ] Supersedes the hand-off wording in item 1: at the closing revision the parent's verbatim Done-when holds on simulated `fchem-vv` fixtures. Cite the hand-off of run-order drift, chamber design, the honest randomized complete-block nominal-level control over independent seeds under CGR-80, and the swapped-run `ingest.observation` wiring to BD-180 (BD-151, BD-167), with closure on BD-501's own evidence.
~~~

Clause survival: item 1's verbatim parent Done-when, closing revision, simulated `fchem-vv` fixtures, BD-180 ownership
(BD-151, BD-167) and "never waited for" are verbatim. The hand-off now lists item 4's four cases and its "closure on
BD-501's own evidence". Items 2–3 are unchanged and in order (4 → 3 items).

### BD-180.05 (`fc-bd-180-i327.5`)

Released by `ROUND_4_cc_p6.md:433`. cc_p6 updated the issue at 00:14, but the checklist read before this edit was
unchanged. Item 2, old span:

~~~text
chamber design (0.252 against 0.048) under CGR-80 envelopes, and the swapped-run fixture (`AsAssignedPolicy`, `RealizedMaterialPrediction`, an unmeasured swap left unresolved)
~~~

Item 2, new span:

~~~text
chamber design (0.252 against 0.048) and the honest randomized complete-block nominal-level control (nominal 0.05 over independent seeds) under CGR-80 envelopes, and the swapped-run fixture (two sealed strategies: `AsAssignedPolicy` RMSE 1.0 with two immutable deviations, `RealizedMaterialPrediction` RMSE 0.0 with independently measured realized inputs, both deviations and full enrollment; an unmeasured swap left unresolved; post-hoc reassignment and cross-strategy scoring refuse `FCHEM-GYM-DEVIATION-STRATEGY`, PD-484)
~~~

Item 5 is dropped:

~~~text
- [ ] Supersedes item 2 and the replay scope of archived parent item 12: replay BD-501's run-order drift, chamber design, honest randomized complete-block nominal-level control over independent seeds under CGR-80, and swapped-run arms. Check BD-501.05's FPRs against CGR-80 and the separate nominal 0.05 control. The sealed swapped-run plan has two strategies: AsAssignedPolicy RMSE 1.0 with two immutable deviations; RealizedMaterialPrediction RMSE 0.0 with independently measured realized inputs, both deviations and full enrollment. An unmeasured swap stays unresolved; post-hoc reassignment and cross-strategy scoring refuse FCHEM-GYM-DEVIATION-STRATEGY (PD-484). Keep SHADOW tags, ER-V refusal and the existing JSON-lines and permitted deferral checks.
~~~

Clause survival: item 2's run-order drift and chamber FPRs, CGR-80 envelopes, the three swapped-run outcomes, the
`ingest.observation` wiring on Shadow Lab (BD-151), the `SHADOW` tags and the ER-V refusal (G-DATA-10) are all
verbatim. Item 5's nominal 0.05 control, both RMSEs with the deviations and enrollment, and both refusal directions
with PD-484 are now inside item 2. Item 5's JSON-lines and deferral checks are items 3 and 4, which are unchanged.
The live child now replaces the archived parent item 12 that item 5 cited. Items 1, 3 and 4 are unchanged and in
order (5 → 4 items).

## Final checks

Live read-back of all 11 named children found no superseding item left from the re-check. The one exception is
cod_p1's later BD-142.07 item 5 (above). Each child carries its notes line. BD-501's container table has the new
quote, and the plan has the restored §47.3 sentence once.

`python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, with the 21 known provenance
`UNDEF` lines left out:

~~~text
defined=1868 referenced=1805 undefined=21 dup_in_K=0
beads=258 edges=693 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []
~~~

`python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` ended with `ALL OK`. Its 693
edges (up from 689) and the new IDs come from concurrent D1 work in the working copy, not from this pass.

`python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` exited 0:

~~~text
issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
plan: 258 beads, 693 edges; br: 3052 issues, 693 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md
~~~

`python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` exited 0:

~~~text
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems
~~~

Nothing was committed, and no file or issue was deleted. Two untracked files that this pass did not write,
`BD-111.05` and `BD-119.02`, are at the repository root. They were left in place for the lead.

PASS R2P FIX2 cc_v4 DONE
