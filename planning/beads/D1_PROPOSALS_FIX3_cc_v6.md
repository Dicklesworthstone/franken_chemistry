# D1 proposals · Phase C re-check fix 3 · cc_v6

Source: `D1_PROPOSALS_RECHECK_cc_v6.md`, finding H1 (High). §54.0 rule 5 says each affected phase exit inventories its own
candidate's outputs while the F3 or RISK-07 no-data branch governs. No BD-180 child did this for the M2 exit. This pass applies
the fix as that file states it, to BD-180.08 and BD-180.11. No plan text, §56 row, edge or ID changed. Every `br` write used
`RUST_LOG=error` and `--lock-timeout 60000`, never `--force`. Each issue's `updated_at` was checked unchanged right before its write
(BD-180.08 2026-11-29T23:23:55Z, BD-180.11 2026-11-30T00:14:35Z). Both were read back from `br` and the JSONL and matched
the intended text. The writes finished at 21:51 EST, before lane 3 starts.

## BD-180.08 (fc-bd-180-i327.8)

Inputs · old

~~~text
- **BD-173** (`KILL-WK-02` streak), **BD-174** (`KILL-RUNG-02`), **BD-178** (`KILL-VV-06`); the other kill owners
  through containment; BD-601 in the ancestry.
~~~

Inputs · new

~~~text
- **BD-173** (`KILL-WK-02` streak), **BD-174** (`KILL-RUNG-02`), **BD-178** (`KILL-VV-06`); the other kill owners
  through containment; BD-601 in the ancestry.
- **BD-123** (the month-3 D-003 branch record) and **BD-124** (the G-DATA-18 month-4 tripwire record), both in the
  ancestry: they show whether the no-data branch under F3 or RISK-07 (§52.1–§52.2) governs at M2.
~~~

Design and steps (step 4) · old

~~~text
3. List every OPEN default in force; recalibrate the capacity schedule.
~~~

Design and steps (step 4) · new

~~~text
3. List every OPEN default in force; recalibrate the capacity schedule.
4. No-data inventory, §54.0 rule 5 verbatim: "While the no-data branch under F3 or RISK-07 (§52.1–§52.2) governs an
   output, its producer binds the applicable branch record and states the Estimated ceiling. Each affected phase exit
   inventories its own candidate's outputs in that branch, including journey receipts, passports, CLI and API
   artefacts, alerts, gate records and logs. Omission of the ceiling on an affected output fails that exit.
   Independently authorised model-free statements, such as Verified exact arithmetic, stay under their own rules
   (beads D1)." While the branch governs, the M2 phase review inventories the M2 candidate's affected outputs
   (journey receipts, passports, `--json` CLI and API artefacts, alerts, gate records and logs), each bound to the
   applicable branch record with the Estimated ceiling stated.
~~~

Unit test · old

~~~text
- A kill recorded with a merged single status field is rejected.
~~~

Unit test · new

~~~text
- A kill recorded with a merged single status field is rejected.
- The no-data inventory check (§54.0 rule 5): under a fixture F3 or RISK-07 branch record, a planted affected M2
  journey receipt or API artefact without the Estimated ceiling fails the exit, and the honest inventory passes; a
  Verified exact-arithmetic statement is not flagged.
~~~

Failure modes and refusals · old

~~~text
| A kill check or OPEN default in force missing | Phase review incomplete; exit blocked |
~~~

Failure modes and refusals · new

~~~text
| A kill check or OPEN default in force missing | Phase review incomplete; exit blocked |
| An affected M2 output in the no-data branch omits the Estimated ceiling | The M2 exit fails (§54.0 rule 5) |
~~~

Done when · old

~~~text
Every kill is recorded with three fields, the moved and continuous kills are noted, every OPEN default in force is
listed, and the capacity schedule is recalibrated.
~~~

Done when · new

~~~text
Every kill is recorded with three fields, the moved and continuous kills are noted, every OPEN default in force is
listed, and the capacity schedule is recalibrated. While the F3 or RISK-07 no-data branch governs, the phase review
carries the M2 candidate's affected-output inventory, every affected output bound to the branch record with the
Estimated ceiling stated (§54.0 rule 5).
~~~

Plan references · old

~~~text
§51; §53.0–§53.3; §54.0 rules 5, 7; §54.4; §54.5; §54.16; `ADR-010`, `ADR-018`, `ADR-040`. Beads: BD-145, BD-149,
BD-155, BD-162, BD-166, BD-171, BD-173, BD-174, BD-175, BD-176, BD-177, BD-178, BD-193, BD-301, BD-306, BD-307,
BD-310, BD-311, BD-601, BD-606.
~~~

Plan references · new

~~~text
§51; §52.1–§52.2; §53.0–§53.3; §54.0 rules 5, 7; §54.4; §54.5; §54.16; `ADR-010`, `ADR-018`, `ADR-040`. Beads:
BD-123, BD-124, BD-145, BD-149, BD-155, BD-162, BD-166, BD-171, BD-173, BD-174, BD-175, BD-176, BD-177, BD-178,
BD-193, BD-301, BD-306, BD-307, BD-310, BD-311, BD-601, BD-606.
~~~

Full acceptance list · old

~~~text
- [ ] Every §54.4 kill check is recorded by name with its §54.0 rule 7 three-field status: month 9 `KILL-RUNG-01` (BD-155, or BD-193 if fired at month 6); month 12 `KILL-RUNG-02` (BD-174), `KILL-WEDGE-06` (month-12 WIP ≤ 3 arm; BD-175, BD-310), `KILL-WEDGE-08` and `KILL-GYM-07` (BD-176), `KILL-WEDGE-12` (BD-171 or moved under D-003), `KILL-GYM-06` (BD-177), `KILL-DUR-01` (BD-166), `KILL-RUNG-40` per observable (BD-307, or deferred under widest D-003); months 9–12 `KILL-GYM-02` per `CampaignObjective` (BD-162); M2 / data-dependent `KILL-RUNG-06` (BD-145) and the `KILL-RUNG-08` status; phase review `KILL-PORT-03` (BD-149), `KILL-VV-06` (BD-178 and root-cause beads), `KILL-PORT-100` (BD-311)
- [ ] The record notes that `KILL-GYM-01` moves to the month-18 census (BD-177's 4 frozen manifests) and `KILL-WEDGE-07` (months 12–14) to §54.5, and confirms the continuous kills and BD-173's `KILL-WK-02` quarterly RECONV streak; the phase review lists gates green, red and pending and recalibrates the §54.16 capacity schedule (BD-601, `G-PORT-102`)
- [ ] The phase review lists every OPEN default actually in force at M2 closing (§53.0 rule 4, §56.7 rule 4), including every M2-due and standing default named in this child's body; JSON-lines lines (`bead` = `"BD-180.08"`); close reason specific to BD-180.08
- [ ] JSON lines carry the fifteen §56.0 fields (ts, run, bead = BD-180.08, journey null, stage, crate, git_rev, inputs, outcome, refusal, colour, grants [], policy null, budget, elapsed_ms), each kill line logging its three fields
~~~


Full acceptance list · new (items 1–4 unchanged and in order; item 5 appended)

~~~text
- [ ] Every §54.4 kill check is recorded by name with its §54.0 rule 7 three-field status: month 9 `KILL-RUNG-01` (BD-155, or BD-193 if fired at month 6); month 12 `KILL-RUNG-02` (BD-174), `KILL-WEDGE-06` (month-12 WIP ≤ 3 arm; BD-175, BD-310), `KILL-WEDGE-08` and `KILL-GYM-07` (BD-176), `KILL-WEDGE-12` (BD-171 or moved under D-003), `KILL-GYM-06` (BD-177), `KILL-DUR-01` (BD-166), `KILL-RUNG-40` per observable (BD-307, or deferred under widest D-003); months 9–12 `KILL-GYM-02` per `CampaignObjective` (BD-162); M2 / data-dependent `KILL-RUNG-06` (BD-145) and the `KILL-RUNG-08` status; phase review `KILL-PORT-03` (BD-149), `KILL-VV-06` (BD-178 and root-cause beads), `KILL-PORT-100` (BD-311)
- [ ] The record notes that `KILL-GYM-01` moves to the month-18 census (BD-177's 4 frozen manifests) and `KILL-WEDGE-07` (months 12–14) to §54.5, and confirms the continuous kills and BD-173's `KILL-WK-02` quarterly RECONV streak; the phase review lists gates green, red and pending and recalibrates the §54.16 capacity schedule (BD-601, `G-PORT-102`)
- [ ] The phase review lists every OPEN default actually in force at M2 closing (§53.0 rule 4, §56.7 rule 4), including every M2-due and standing default named in this child's body; JSON-lines lines (`bead` = `"BD-180.08"`); close reason specific to BD-180.08
- [ ] JSON lines carry the fifteen §56.0 fields (ts, run, bead = BD-180.08, journey null, stage, crate, git_rev, inputs, outcome, refusal, colour, grants [], policy null, budget, elapsed_ms), each kill line logging its three fields
- [ ] While the F3 or RISK-07 no-data branch governs at M2 (BD-123, BD-124), the phase review inventories the M2 candidate's affected outputs (journey receipts, passports, --json CLI and API artefacts, alerts, gate records and logs), each bound to the branch record with the Estimated ceiling stated; a planted affected journey receipt or API artefact without the ceiling fails the exit, the honest inventory passes, and a Verified exact-arithmetic statement is not flagged (§54.0 rule 5)
~~~


Notes · appended

~~~text
D1P FIX3 cc_v6: H1 (§54.0 rule 5 no-data output inventory at the M2 exit): Inputs BD-123/BD-124; step 4 quotes rule 5's no-data paragraph verbatim; unit test, failure row, Done when, refs; one acceptance item
~~~


Done-when clause survival

| Old clause | After the fix |
|---|---|
| Every kill recorded with three fields | Unchanged |
| Moved and continuous kills noted | Unchanged |
| Every OPEN default in force listed | Unchanged |
| Capacity schedule recalibrated | Unchanged |
| (new) No-data affected-output inventory with the Estimated ceiling while the branch governs | Added; tested by the new unit test and item 5 |

BD-123 and BD-124 are ancestors of BD-180.08 (`beads_graph.json`, checked in the re-check). They are M1 beads (§56.4) on the
BD-142 → BD-180 path, so no edge is needed.


## BD-180.11 (fc-bd-180-i327.11)

Evidence required to close · old

~~~text
   (BD-180.05 log digest and G-DATA-10 record), or its deferral where the selected D-003 manifest gates BD-167 (beads
   R2).

Confirmation that
~~~

Evidence required to close · new

~~~text
   (BD-180.05 log digest and G-DATA-10 record), or its deferral where the selected D-003 manifest gates BD-167 (beads
   R2).

While the F3 or RISK-07 no-data branch governs (§54.0 rule 5), the M2 phase review also carries BD-180.08's
affected-output inventory, every affected output bound to the branch record with the Estimated ceiling stated.

Confirmation that
~~~


The inventory is added as a sentence after the eight-item list, not as a ninth item. The Done when and item 2 count "the
eight evidence items of the parent's Evidence required to close", and that count stays true. The acceptance list and Done when
are unchanged.


Notes · appended

~~~text
D1P FIX3 cc_v6: H1 (Evidence carries BD-180.08's §54.0 rule 5 no-data output inventory while the branch governs)
~~~


## Checks

~~~text
$ RUST_LOG=error python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
plan: 258 beads, 693 edges; br: 3052 issues, 693 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md
~~~

~~~text
$ RUST_LOG=error python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --decomposed
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems (--decomposed: every plan bead must be decomposed)
~~~

PASS D1P FIX3 cc_v6 DONE
