# PRP cycle 1 Phase C recheck fixes · cod_f4

**Result.** All nine findings in `PRP_RECHECK_cod_r1.md` are fixed across nine live `br` issues. The fixes use the
existing plan rules. The plan hash matched before and after the pass, so there are zero plan hunks and no ID, register
or Appendix K changes.

**Lane 3 holds.** The 06:57:26 UTC check followed all seven unheld fixes. At the 07:02:26 UTC check,
`ROUND_11_cc_p12.md` had the BD-176 family line at L55 and the BD-354 family line at L56. The held writes followed
fresh reads after that check. BD-354.04 retains cc_p12's rejoined fixture-sizing paragraph and notes line.

**Write and read-back.** Each update used a fresh `br show --json` timestamp with `--if-unchanged`,
`RUST_LOG=error` and `--lock-timeout 60000`. Rewritten acceptance items used `--acceptance-criteria` with the full
list. All other items match their prior bytes and order. Each edited issue has one new `PRP fix2 cod_f4` notes line
naming the finding. The final live fields match the JSONL export for all nine issues. Status, labels and dependency
edges match the pre-write records.

## Findings

| Finding | Status | Live bead edits | Plan hunks |
|---|---|---|---|
| H1 | Fixed | **FW-10.10** step 2 uses both planted-world predicates in §51.1. KILL-GYM-151 requires a qualifying J-A or J-B campaign citation. KILL-GYM-152 requires a physical measurement chosen by `study.identify` and accepts either ordering of measurement and gate pass by the M4 cut. The tests cover a missing gate pass, missing citation, virtual-only receipt and an honest physical receipt that precedes the gate pass. The failure table, Done when, evidence and items 10 and 13 carry the predicates and the scoped fallbacks. | None. §51.1 supplies both predicates. |
| H2 | Fixed | **FW-36.08** seals the model-family ratio before evaluation. An absent or late seal leaves the bracket unscored and never PASS. The honest control uses the timely default seal unless an ADR tightens it. The arm record and timing evidence bind the seal digest. Unit cases, logging, failure rows, Done when, evidence and item 5 agree. The over-cap plant, guessed-budget plant and ≥ 3 measured runs remain required. | None. §18.5 supplies the prerequisite, ratio direction and bounds. |
| M1 | Fixed | **BD-354.04** includes counterface in Purpose, step 2, Done when and item 1. The six-reservoir oracle includes bound network groups and keeps the relative limit, exact element and charge closure and the reaction-free arm. The deterministic three-step control includes a nonzero `CounterfaceTransfer` and fails if the oracle omits it. | None. §9.8, §39.2 and the amended §56.5 BD-354 row supply the closure domain. |
| M2 | Fixed | **FW-10.10** uses a recorded re-open trigger when available and specifies each M3 producer's `[U]` default locally for shelving without one. The missing-receipt controls assert each exact trigger. A shelving without a trigger fails validation. Step 2, Done when, evidence and item 10 carry the requirement while the M4 decision can proceed with an unfinished producer. | None. The three defaults come from FW-35.06, FW-36.09 and FW-38.11 under §54.9 and §56.7 item 5. |
| M3 | Fixed | **FW-10.10** now tests the two single-gate SpatialCure failures, absent eligible data, unopened crate and honest passing pair. The fixture uses held-out measured w_sol, ν_e or swelling for G-RUNG-06. Retention plants cover KILL-DUR-61's named artifacts and the virtual comfort harness. The honest KILL-GYM-150 fallback keeps measured-only comfort and TASK-J-A-60-01 scoring, plus the `J0-touch` report. Step 2, failure table, Done when and item 10 require the controls. | None. §51.1 and ADR-015 supply the predicates and retention. |
| M4 | Fixed | **BD-181.01** items 1–2, steps, tests, evidence and Done when agree on HEAD and the recomputed §41.5 digest. The Git tree-hash substitution and changed tracked bytes at unchanged HEAD fail. **BD-181.07** checks sibling revisions and recomputed digests against `upstream.lock`, with a failure row and an explicit closure check. It preserves the separate FrankenSim lock-restoration check, the original revision and resolution controls, and the external compile evidence. | None. §32.5 and §41.5 supply the digest and custody rule. |
| L1 | Fixed | **FW-26.04** uses the admitted row-26 engine in its title, body and Done when. Items 1, 2 and 5 cover both an open row-1 engine and a qualified live probe with the crate closed. With neither engine eligible the child stays gated. The gas-leg `Unavailable` branch and no-runner refusal remain. **FW-26** uses the new child title in the decomposition table. | None. §56.6 row 26 already admits both engines. |
| L2 | Fixed | **BD-176.08** step 2, unit tests, failure table, Done when, evidence and item 5 require `Stop` on firing with the in-campaign winning-candidate check retained, and `Continue` on the honest unfired arm, under the default policy. The three thresholds and the three-field disposition stay in force. | None. §51.1 and §54.0 rule 7 govern the actions. |
| L3 | Fixed | **BD-163.04** step 4, Unit, failure table, Done when and evidence separate the local arm, plant and test-name read-back from the heading check. Missing arm and test-name plants fail locally. The separate BD-505 GateKind read-back, 90/89 boundary, gap-ladder fallback and existing item 8 remain. | None. §44.5 and §48.2 assign the checks. |

## Final checks

All commands ran against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` after the final bead write at 07:03:37 UTC.

| Command | Result |
|---|---|
| `python3 -I docs/delivery/import_beads.py verify <plan>` | Exit 0, `VERIFY OK`. 258 plan beads, 694 plan edges and 694 live BD `blocks` edges across 3,052 issues. The hierarchy checks pass. |
| `python3 -I docs/delivery/import_beads.py lint <plan> --decomposed` | Exit 0. 258/258 plan beads pass, zero skeletons, zero problems. Hierarchy checks pass over 2,704 children. |
| `python3 -I planning/tools/check_beads_dag.py <plan>` | Exit 0, `ALL OK`. Chains 7/27/42/52, 75/75 branch projections and every negative control refused. |
| `python3 -I planning/tools/check_plan_ids.py <plan>` | Exit 0. 1,883 defined, 1,812 referenced, 21 known undefined references, zero Appendix K duplicates, zero cycles and zero topological-order violations. |
| `python3 -I planning/tools/bead_coverage.py <plan>` | Exit 0. 358 of 359 subsections named, one exempt and zero uncovered. All 1,584 App. K entries matched by the checker are covered. |

The final read-back also checks the parent/child title match for FW-26.04 and the preserved acceptance positions:
FW-10.10 items 10 and 13, FW-36.08 item 5, BD-181.01 items 1 and 2, FW-26.04 items 1, 2 and 5, BD-354.04 item 1 and
BD-176.08 item 5. These results verify the plan and tracker contracts. The fixture cases are written as future
implementation checks in the beads.

PASS PRP FIX2 cod_f4 DONE
