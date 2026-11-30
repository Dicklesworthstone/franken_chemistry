# D1 Phase C fix re-check · cc_v6

**Verdict.** One High finding. Fourteen of cod_v3's 15 findings are fixed in the plan and in live `br`. The fifteenth,
H5, is fixed for M1, M3, M4, M5 and M6 but not for the M2 exit.

**Scope.** I checked the 15 findings in `D1_PROPOSALS_RECHECK_cod_v3.md` against the fix log
`D1_PROPOSALS_FIX_cod_f3.md` and the plan hunks in 83f6da9. I also checked the live text of the 23 issues that the log
names, from the working-tree JSONL, which matches `br show`. Every "new" block in the log was compared with the live
text. Where R5 cc_p9 later rewrote one of these issues (FW-10.10, FW-30, FW-30.09–.11, FW-38.11), I judged its current
text.

## High

### H1 · H5 is still open at the M2 exit: BD-180 has no no-data output inventory

H5 asked that every applicable later exit check its own candidate's outputs against the Estimated ceiling while the
F3/RISK-07 no-data branch governs. §54.0 rule 5 now requires this of each affected exit. cod_f3 and R5 cc_p9 placed the
check in three beads:
- BD-142.13 covers M1, with a "later-exit" fixture;
- FW-10.10 covers M4;
- FW-49.05 covers "each exit after M2 (G-WEDGE-03 to G-WEDGE-06)".

No child of BD-180, the G-WEDGE-02 gate record (M2 exit), carries the check. BD-180.08 writes the M2 phase review under
§54.0 rule 5, but its steps, tests, failure table, Done when and acceptance have no inventory, no ceiling check and no
planted omission. M2 is the exit the branch is most likely to govern. The month-3 D-003 record (BD-123) and the month-4
tripwire (BD-124) are M1 ancestors of BD-180.08, and M2 runs months 6–12. So an M2 candidate's affected journey receipt
or `--json`/API artefact can omit the ceiling and the exit still closes. BD-142.13's fixture runs only on an M1
fixture; it does not check the M2 candidate. Leaving out one exit narrows the scope of the rule, which the R2 brief
grades High.

Exact current text

~~~text
Plan §54.0 rule 5: Each affected phase exit inventories its own candidate's outputs
   in that branch, including journey receipts, passports, CLI and API artefacts, alerts, gate records and logs.
   Omission of the ceiling on an affected output fails that exit.
BD-142.13 body: Every applicable later phase exit checks its own candidate inventory under the same rule.
FW-49.05 step 1: At each exit after M2 (G-WEDGE-03 to G-WEDGE-06), write the phase review as a gate record with every item of §54.0
BD-180.08 Done when: Every kill is recorded with three fields, the moved and continuous kills are noted, every OPEN default in force is
listed, and the capacity schedule is recalibrated.
BD-180.08 failure table: | A kill check or OPEN default in force missing | Phase review incomplete; exit blocked |
~~~

**Fix.** In BD-180.08:
- **Inputs.** Add BD-123 (the D-003 month-3 branch record) and BD-124 (the G-DATA-18 month-4 tripwire record). Both
  are ancestors. They show whether the F3 or RISK-07 branch governs at M2.
- **Steps.** Add a step that quotes §54.0 rule 5's no-data paragraph verbatim. While the branch governs, the M2 phase
  review inventories the M2 candidate's affected outputs: journey receipts, passports, `--json` CLI and API artefacts,
  alerts, gate records and logs. Each output binds the applicable branch record and states the Estimated ceiling.
- **Unit test.** Under a fixture branch record, a planted affected M2 journey receipt or API artefact without the
  ceiling fails the exit, and the honest inventory passes. A Verified exact-arithmetic statement is not flagged.
- **Failure row.** "An affected M2 output in the no-data branch omits the Estimated ceiling → the M2 exit fails (§54.0
  rule 5)."
- **Done when and acceptance.** Add the matching clause to Done when and one acceptance item. Keep every existing item
  unchanged and in order.

In BD-180.11, add the inventory to the evidence it assembles. BD-180's own §56 Done-when cell does not change.

## Checks of the other 14 findings

| cod_v3 | Result |
|---|---|
| H1 | §40.2 now reads "or". §54.10 now freezes "all [F]/[M] lanes". §51.1 and §54.4's standalone KILL-WEDGE-06 action ("new crates and all [M] lanes", fresh receipts) are unchanged, as the finding required. No bead still quotes the old "and" or the old `[M]`-only §54.10 action. |
| H2 | FW-14.01's Inputs, step 3, property tests, failure table, Done when and items 1, 2 and 4 open the roadmap on a recorded FW-12.03 attempt. A fired KILL-DUR-02 or failed §9.5 holdout bars the DUR3 mapping and decision-grade use, with DUR2 only where admitted. The missing-attempt, G-DUR-80-not-PASS and 24-month-cap controls are kept. The holdout-crossing plant now opens the roadmap. No veto is left in the FW-14 family. Codex gave a reason for this fix (row 14 versus the R4 [U] default). It is sound: row 14 opens on "admission attempted", and §51.1's KILL-DUR-02 consequence only withholds the mapping. |
| H3 | FW-30.09's title, heading, opening precondition, step 4, failure rows, Done when and items 1–2 are rewritten in place. The "none sealed → Underpowered" alias and the old superseding item 5 are gone. Missing registration gives Pending, then OperationallyBlocked. The three no-separation classes and the late-seal case are tested. FW-30.10 keeps transfer as KILL-RUNG-60's only trigger. FW-30.11 carries the disposition and reason. The FW-30 container's five cells match §56.6 row 30 verbatim. A forward container has no Done-when section or item 1. |
| H4 | BD-136.11 binds BD-077.08's PD-50 wire and honest arms, BD-053.02's NL-08 pack proof and BD-081.16's three real-trace re-import refusals plus the measured-pack control. It requires matching digests. A wire-green record with a missing or stale re-import digest is planted and fails, and the unavailable branch is never PASS. CGX-06 and both CGX-07 directions are kept. BD-053, BD-077 and BD-081 are ancestors in `beads_graph.json`. |
| H5 | Fixed for M1 (BD-142.13), M4 (FW-10.10) and M3/M5/M6 (FW-49.05, R5 cc_p9). The §54.0 rule 5 paragraph keeps the model-free exemption. M2 is not covered: see H1 above. |
| M1 | FW-19.01 splits the two causes in its step, property test, failure table, Done when and item 2: no qualified runner refuses HOST-UNQUALIFIED; a qualified runner with an unadmitted worker refuses WK-NOT-ADMITTED. Both live arms are Unavailable, never PASS. The no-ADR and frame-kind checks are kept. |
| M2 | §41.5 now gives a byte grammar (no BOM, LF, quoted header paths, decoded-key byte order, fixed escapes, array and inline-table syntax, absent-table and empty-payload rules), a golden fixture and a fail-closed rule for parse failures and unsupported values. BD-004.04 (producer), BD-020.04 (fixture) and BD-605.01 (recomputing path) each assert the golden bytes and the equivalence and array-order controls. The file sets, framing, a/bc collision test and clean-clone checks are kept. |
| M3 | BD-035.03's item 1 is rewritten in place: five checks green, plus check-substrate green if landed, or else logged unavailable and enforced at BD-019 and CI/M0. Items 3 and 5 are folded in. The literal-bead summary item is kept. |
| M4 | FW-10.10 reads the G-RUNG-40 interim digest directly, or records pending/Unavailable with its reason, never PASS. It has no edge to or wait on FW-24.10 or FW-24.13, and its live deps confirm this. The hand-off test runs with FW-24.13 open. The final M5 verdict and the §54.10 cap entry stay separate. |
| M5 | FW-20.02–.05 each gate their science items as "Opened scientific branch" and accept a dated not-open/not-run receipt bound to FW-20.01. FW-20.05 keeps PD-623's two forms and the effect-size, power and units seal test. FW-20.06 keeps the deadline, its three fields and the fallback, and runs the predecessor lists in the unopened control. |
| M6 | BD-116.04's e2e pointer and BD-116.11's step, log check, Done when and item 1 now assert the above-gel enclosure with Estimated and PriorUse only, below-gel explicit absence, and both plants: an omitted key and a zero in place of absence. ν_e, μ_e, the sol inventory, the plateau premise and the refused G_N → e_inf fill are kept. |
| M7 | FW-38.10's Done when, evidence, failure row and item 1 add Pending, then dated OperationallyBlocked, for a missing tolerance, alongside the Unavailable branch. FW-38.11 takes it as an unmeasured input, with a cut-to-recorder test; R5 cc_p9 then decided it as UNMEASURED-KILLED/OperationallyBlocked under a [U] default. |
| M8 | FW-48.05's step, tests, failure rows, evidence and item 1 split PRINCIPAL-DENIED (missing, unverified or wrong principal) from CAPABILITY-STALE (expired, replayed or widened; registered in §29.6). Both refuse before any effect, and the nonce is consumed once and durably. The DSR and rch controls, budget, expiry and cooperative default are kept. |
| L1 | FW-30.10's item 5 is folded into item 1 with the finding's wording, and the old item 5 is removed. The transfer trigger, three fields, re-open trigger and fallback are kept. |
| L2 | §54.5 now reads "the Describe-declared capability operation (§43.6; no new frame kind)". No bead quotes the old phrase. |

The only §56 container cod_f3 changed is FW-30, and its cells are verbatim. No BD row or plan edge changed. I found no
superseded acceptance item left live that conflicts with its replacement. The "Supersedes … run-on" items that R5 cc_p9
appended to FW-10.10 and FW-30.11 only repeat their originals with the punctuation fixed. Some style residue remains,
such as missing full stops in BD-136.11 item 1 and BD-142.13 item 4. It does not change what any item requires.

## Read-only checks

- `check_beads_dag.py`: ALL OK.
- `check_plan_ids.py`: 1,878 defined, 1,806 referenced, 21 known provenance references, dup_in_K=0, cycles=0,
  topo_order_violations=0.
- I did not run `import_beads.py verify` or `lint`. `verify` rewrites `docs/delivery/beads_graph.json` and its map, so
  it would break the read-only scope. cod_f3's log records VERIFY OK and lint 0.

PASS D1P RECHECK cc_v6 DONE
