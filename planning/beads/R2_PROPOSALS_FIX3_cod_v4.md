# Round-2 Phase C fixes from the cod_v4 re-check

Source: [R2_PROPOSALS_RECHECK_cod_v4.md](R2_PROPOSALS_RECHECK_cod_v4.md). Applied both Low fixes.
Each write used `RUST_LOG=error`, `--lock-timeout 60000`, `--if-unchanged` and the full-list
`--acceptance-criteria` argument. Read-back verified each complete checklist and the preserved issue fields.

## BD-157.06 item 1

Old

~~~text
- [ ] Planted pre-seal measurements all refuse `[850]`: (1) a valid-checksum measurement acquired before the seal and ingested after it (the A-1 canonical attack, BD-104's fixture replayed against the live chain); (2) a nonce reused from an earlier pre-seal sheet; (3) a `BlindedArchive` with a pre-seal release or access timestamp; (4) a `BlindedArchive` with an altered cohort member or one-byte-mutated raw digest; (5) an exposed public benchmark requesting the blind-novelty label (`FCHEM-CLM-EXPOSED-BENCHMARK`); (6) a retrospective cohort lacking §9.6 enrollment and ascertainment design offered for DUR4 (`FCHEM-DUR-INSUFFICIENT-UNITS`, naming the missing §9.6 element; §27.3 and §50.2 G-GYM-09)
~~~

New

~~~text
- [ ] Planted cases (1)–(4) refuse top-level `FCHEM-GYM-PRESEAL-INGEST` [850] with the K-OBS clause code in cause metadata. Cases (5) and (6) refuse with their own codes below (§27.3, §50.2 G-GYM-09; BD-157.04): (1) a valid-checksum measurement acquired before the seal and ingested after it (the A-1 canonical attack, BD-104's fixture replayed against the live chain); (2) a nonce reused from an earlier pre-seal sheet; (3) a `BlindedArchive` with a pre-seal release or access timestamp; (4) a `BlindedArchive` with an altered cohort member or one-byte-mutated raw digest; (5) an exposed public benchmark requesting the blind-novelty label (`FCHEM-CLM-EXPOSED-BENCHMARK`); (6) a retrospective cohort lacking §9.6 enrollment and ascertainment design offered for DUR4 (`FCHEM-DUR-INSUFFICIENT-UNITS`, naming the missing §9.6 element; §27.3 and §50.2 G-GYM-09)
~~~

Superseding item incorporated into the replacement

~~~text
- [ ] R5: of item 1's planted cases, (1)-(4) refuse top-level FCHEM-GYM-PRESEAL-INGEST [850] with the K-OBS clause code in cause metadata, while (5) and (6) refuse with their own codes (FCHEM-CLM-EXPOSED-BENCHMARK; FCHEM-DUR-INSUFFICIENT-UNITS naming the missing §9.6 element), not [850] (§27.3, §50.2 G-GYM-09; BD-157.04's mapping); this supersedes only item 1's lead-in 'all refuse [850]'
~~~

Read back at 21:51:12 EST. The other 3 items were preserved verbatim and in order.

## BD-189.01 item 3

Old

~~~text
- [ ] The compiled configuration carries BD-188.05's declared C1 decomposition and C2 worker partition; every value copied from BD-188 (timestep, constraint set, electrostatics scheme, C1 decomposition) equals its source in BD-188.02/.05/.07, or BD-188.07's drift control is rerun at the frozen values and its pass recorded before any timed run (unit-tested); every JSON line carries the full §56.0 field set (`bead` = `BD-189.01`)
~~~

New

~~~text
- [ ] The compiled configuration carries BD-188.05's declared C1 decomposition and C2 worker partition. The frozen timestep and constraint set are covered by BD-188.07's passing energy-drift control or by a recorded passing rerun at the frozen values before timing. The electrostatics scheme and C1 decomposition still equal their source in BD-188.02/.05 or such a rerun exists. A unit test passes a covered frozen tuple with no rerun and fails an uncovered tuple with no rerun. Every JSON line carries the full §56.0 field set (`bead` = `BD-189.01`).
~~~

Superseding item incorporated into the replacement

~~~text
- [ ] Supersedes item 3's timestep and constraint-set equality only, to match item 1: the frozen timestep and constraint set are covered by BD-188.07's passing energy-drift control or by a recorded passing rerun at the frozen values before timing; the electrostatics scheme and C1 decomposition still equal their source or such a rerun exists; a unit test passes a covered tuple with no rerun and fails a distinct tuple with none
~~~

Read back at 21:51:13 EST. The other 2 items were preserved verbatim and in order.

## BD-189.02 item 2

Old

~~~text
- [ ] The runner refuses a timed run unless a passing control covers the exact frozen timestep and constraint set, from BD-188 or a passing frozen-value rerun; the original tuple passing while a distinct frozen tuple fails, or has no rerun, denies launch and yields no eligible timing receipt
~~~

New

~~~text
- [ ] The runner refuses a timed run unless a passing control covers the exact frozen timestep and constraint set, from BD-188 or a passing frozen-value rerun; the original tuple passing while a distinct frozen tuple outside that passing control's coverage has a failed or missing rerun, denies launch and yields no eligible timing receipt
~~~

Read back at 21:51:14 EST. The other 3 items were preserved verbatim and in order.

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

PASS R2P FIX3 cod_v4 DONE
