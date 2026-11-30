# FrankenChemistry forward beads — round 12 (cc_p15)

Partition `planning/beads/partitions/R12_cc_p15.txt`: the 49 forward-epic families FW-01–FW-49 (49 epics, 428
children).

## Method

- **Snapshot.** At the start of the round, all 477 FW issues were exported from `.beads/issues.jsonl`.
- **Epic cells.** Every epic's Phase, Work, Work packages, Opens-on and Closes-on cells were compared with its §56.6
  row after whitespace normalisation. All 49 match their rows. Rows 37–47 hold FW-47, FW-37, FW-38 … FW-46, in that
  order, and each epic's header cites the right row.
- **Round-11 and fix-pass edits.** Every child or epic whose notes carry an `R11 cod_p13`, `cc_v7`, `cod_f4` or
  `cc_v8` line was diffed against the `2a4a494` JSONL (50 issues). Each change was read against the plan rows it
  cites: §51.1 kill rows, §54.0 rules 2, 3, 5 and 7, §54.5, §54.9, §54.10, §50.2 gate rows, §18.5, §26.6 and the
  §56.4 BD-139 row. Only after that were the family's round-11 line and the fix logs read.
- **All families.** Every family was swept for:
  - each Decomposition table row against the live child titles and blocks edges;
  - lines over 118 characters, duplicated sentences, doubled words and stray punctuation;
  - residue: the pre-PRP §54.10 wording, `Pending` for a no-runner arm, `policy [U]`, a SHADOW colour, the old
    G-SUB-102 and OPEN-OWN-08 section cites, and own-row §56.6 cites against each parent's row;
  - every `FCHEM-*` code and every registered ID, checked against the plan text.

  Families with no round-11 or fix-pass edit were judged on these checks and on the §56.6 row. Their round-11 lines
  were not reopened.

## Family log

- FW-01 unchanged: no R11 or fix edit. Checked §56.6 row 1 and the sweep. The R10 crate-count text (at most 28 +
  `xtask`, M2's 27 carried forward) matches the §54.0 table and §54.5 Crates created.
- FW-02 unchanged: no R11 or fix edit. Checked §56.6 row 2 and the sweep. FW-02.04's fallback-as-policy matches
  §54.0 rule 7's portfolio-action clause.
- FW-03 wording only: the epic's Decomposition prose cited FW-38 as "§56.6 row 38" (FW-37's row). It now reads row 39.
  The row 3 cells match, and the no-runner forms follow the §56.6 DESIGN (host-dependent rows).
- FW-04 unchanged: R11's FW-04.04 wording agrees with §54.5 May claim ("Ordinal hydrolysis claims from measured
  rates (kinetics only if UA-07 is answered)"), §9.5 row 1 and §36.7 (KILL-WEDGE-05). The dropped phrase "Assert no
  rate and no lifetime" is still enforced by the `FCHEM-DUR-KINETICS-OWNER` and `FCHEM-DUR-SERVICE-LIFE` tests.
- FW-05 unchanged: R11's FW-05.01 "all listed checks pass" matches its four listed checks (§9.4–§9.5, §50.2).
- FW-06 substantive: FW-06.09's failure table put no set, no host and no probe slot in one row as "`Unavailable` or
  `OperationallyBlocked`", while its Done when says "per the failure table".
  - The table now maps no benchmark set and no qualified host to `Unavailable` (§54.0 rule 7: "no eligible data or
    host"), and no probe slot to `OperationallyBlocked`, the default its Inputs already state.
  - Added a month-14 unrun-branch property test: a planted `MEASURED-MISS`, `CriterionMet` or `PASS` on that branch
    fails. Item 8 was appended.
  - R11's branch itself is supported by §51.1 KILL-WEDGE-07 and §54.0 rules 3 and 7.
- FW-07 unchanged: no R11 or fix edit. Checked §56.6 row 7. FW-07.01 and FW-07.09 use `CAP-QUEUED` as §54.9 and
  §37.5 row 5 define it.
- FW-08 unchanged: no R11 or fix edit; §56.6 row 8 and the sweep are clean.
- FW-09 unchanged: no R11 or fix edit; §56.6 row 9 and the sweep are clean.
- FW-10 unchanged: FW-10.10's fix-pass content matches the plan.
  - Checked against the §51.1 rows for KILL-DUR-61, KILL-RUNG-150 and KILL-GYM-150…152 (and §26.6 after FIX3), §54.0
    rules 5–7, the §54.9 recorder rule and the §54.10 cap row.
  - The three re-open-trigger defaults match FW-35.06, FW-36.09 and FW-38.11.
  - Items 2, 5 and 6 have their superseding items.
  - A mid-sentence line break in step 2 is cosmetic and was left.
- FW-11 unchanged: no R11 or fix edit; §56.6 row 11 and the sweep are clean.
- FW-12 unchanged: R11's FW-12.03 makes BD-139.05 the cap-manifest producer and FW-10.10 its consumer. This matches
  §54.10 and §56.7 item 5, and a completed measured arm keeps its disposition.
- FW-13 unchanged: R11's FW-13.01 frozen-roster rule matches the §56.4 BD-139 row ("a planted roster entering after
  month 36 − H is refused (`FCHEM-DUR-OUT-OF-HORIZON`, excluded from the DUR4 denominator") and §9.6. The shorter-H
  check under the cap matches §54.10.
- FW-14 unchanged: no R11 or fix edit. Checked §56.6 row 14. Its §53.1 cites belong to OPEN-DUR-80, which §53.1
  registers. They are not mis-cites of OPEN-OWN-08 (§53.2).
- FW-15 unchanged: no R11 or fix edit. `SHADOW` stays a provenance tag and the colour stays `Estimated` (§6.2, §35.2).
- FW-16 unchanged: no R11 or fix edit. The control-verb count of 7 matches §43.6 ("The seven request kinds stay as
  the transport's control verbs").
- FW-17 unchanged: no R11 or fix edit; §56.6 row 17 and the sweep are clean.
- FW-18 unchanged: no R11 or fix edit; §56.6 row 18 and the sweep are clean.
- FW-19 unchanged: no R11 or fix edit. Checked §56.6 row 19. FW-19.01's unchanged control-verb count matches §43.6
  and INV-SUB-06.
- FW-20 unchanged: no R11 or fix edit; §56.6 row 20 and the sweep are clean.
- FW-21 unchanged: no R11 or fix edit; §56.6 row 21 and the sweep are clean.
- FW-22 unchanged: R11's no-eligible-endpoint branch in FW-22.04 and FW-22.06 matches §51.1 KILL-RUNG-40 ("no
  eligible route-varied set exists at the analysis date (`UNMEASURED-KILLED`") and §54.0 rules 2 and 7. PD-220 and
  PD-221 stay live in the gate fixtures.
- FW-23 unchanged: R11's dated no-run chain (FW-23.02–.05) matches §51.1 KILL-GYM-40. Per arm, "no family with
  actual evidence is eligible", and the fallback (engineering milestone only, AR19 re-scope, the lanes keep their
  gates) applies to both fired forms.
- FW-24 wording only: FW-24.05's missing-card paragraph had a 190-character line, and its condition read "If arm (c)
  is available". The paragraph is reflowed, and the condition is now stated as the not-shelved form that its Inputs
  define.
  - R11's branch in FW-24.05–.07 and FW-24.13 matches row 24's Opens-on: "measured cards from MVC-1 or MVC-2 (§56.6
    row 8; else flagship arms `Unavailable`)".
  - FIX3's FW-24.10 step 7 quote matches §54.10.
- FW-25 unchanged: cc_v7's FW-25.05 wording ("perception-study arm") and R11's FW-25.12 prerequisite match the plan.
  The prerequisite is `Pending` before M6 and `OperationallyBlocked` at the cut, never `CriterionNotMet` (§2
  BET-550; §54.0 rule 7).
- FW-26 unchanged:
  - cod_f4's FW-26.04 engine wording matches row 26's amended Opens-on (the row-1 engine or the live BD-402-passing
    probe).
  - The no-runner refusal matches KILL-SUB-03's fallback and §46.1.
  - R11's missing-leg branch in FW-26.05 matches App. I.4.
  - The epic table title is in sync.
- FW-27 unchanged: R11's FW-27.08 no-series branch and the seal-before-ingest flow match §27.3 (G-GYM-06,
  `FCHEM-GYM-PRESEAL-INGEST`) and §51.1 KILL-DUR-60. The decision stays with FW-27.09 and FW-10.10.
- FW-28 unchanged: no R11 or fix edit; §56.6 row 28 and the sweep are clean.
- FW-29 unchanged: no R11 or fix edit; §56.6 row 29 and the sweep are clean.
- FW-30 unchanged: cc_v7's Work cell equals amended §56.6 row 30 and §16.9's G-RUNG-62 text. R11's FW-30.11 verifies
  the transfer and discrimination dispositions separately, with no live score.
- FW-31 unchanged: R11's FW-31.07 deferred-arm close-out keeps the §50.2 G-RUNG-492 arms (Stefan with PD-429,
  drainage and modes with PD-627).
- FW-32 unchanged: R11's FW-32.11 keeps the §50.2 G-DUR-493 arms (PD-428, the cross-regime refusal with PD-628, and
  the buffered fixture).
- FW-33 unchanged: cc_v7's FW-33.08 assigns an earlier A05 tranche end to KILL-PORT-40, not this kill, and tests the
  cap both ways. Both match §51.1 and §54.10. R11's FW-33.09 non-entry branch keeps PD-630, PD-635 and PD-636 for
  entered arms.
- FW-34 unchanged: R11's FW-34.10 non-entry branch matches §54.9–§54.10. It lists no-runner arms `Unavailable` per the
  §56.6 DESIGN and §43.4.
- FW-35 unchanged: cc_v7's FW-35.06 hand-off moves the decision to FW-10.10 and keeps a re-open-trigger default.
  This matches §54.9's recorder rule, and the log carries all 15 §56.0 fields.
- FW-36 unchanged: cod_f4's FW-36.08 seal before evaluation matches §18.5 G-RUNG-64 (the ratio is "sealed per model
  family before evaluation", and the SR3 arm uses "the same declared ratio"). cc_v7's move of the decider in FW-36.06
  and FW-36.09 matches §54.9.
- FW-37 wording only: FW-37.02, .03 and .05–.08 cited their own row as "§56.6 row 37" (FW-47's row) in Parent and Plan
  references. They now cite row 38, as R10 did for .01, .04 and .09–.11. cc_v7's FW-37.10 (§53.2, OPEN-OWN-08) holds.
- FW-38 wording only: FW-38.01–.09 cited "§56.6 row 38" (FW-37's row) as their own row. They now cite row 39,
  matching FW-38.10–.12.
  - cc_v7's move of the decider to FW-10.10 (FW-38, .04, .07, .10 and .11) matches §54.9.
  - R11 proposal 1 (the M3/M4 split) stays with the proposals cycle.
- FW-39 unchanged: no R11 or fix edit; §56.6 row 40 and the sweep are clean.
- FW-40 unchanged: no R11 or fix edit; §56.6 row 41 and the sweep are clean.
- FW-41 unchanged: R11's no-eligible-regime branch in FW-41.03 and FW-41.07 matches §6.9, §54.0 rule 2 and §56.6
  row 42.
- FW-42 unchanged: no R11 or fix edit. Checked §56.6 row 43. The R10 hard-edge proposal stays with its cycle.
- FW-43 unchanged: no R11 or fix edit; §56.6 row 44 and the sweep are clean.
- FW-44 unchanged: no R11 or fix edit; §56.6 row 45 and the sweep are clean.
- FW-45 wording only: FW-45.11 said a flagship arm was "recorded unrun by FW-45.06 and FW-45.10". Each of those
  children is one gate's flagship arm (G-GYM-530 and G-GYM-531), so it now says "or". R11's branch otherwise matches
  §54.0 rules 2 and 7.
- FW-46 wording only: the same fix in FW-46.13 (FW-46.06 or FW-46.12, the G-GYM-532 and G-GYM-533 arms). R11's
  FW-46.07 partial-replay rule matches §43.4 and §46.1.
- FW-47 unchanged: R11's timing-receipt rule in FW-47.04 and FW-47.05 matches §18.5 G-RUNG-64 and §54.0 rule 7.
- FW-48 unchanged: R11's FW-48.08 split matches §46.1, §46.8, §50.1 and the §56.6 DESIGN: `NotApplicable` with no
  open lane, `Unavailable` with no qualified host.
- FW-49 unchanged: FW-49.05 item 4's old cap wording is superseded by item 7, which matches amended §54.10. R11
  proposal 3 stays with the proposals cycle.

Totals: 42 unchanged, 6 wording only (FW-03, FW-24, FW-37, FW-38, FW-45, FW-46), 1 substantive (FW-06). Twenty issues
were written: 19 children and the FW-03 epic. Each write appended one `R12 cc_p15` notes line, and one acceptance item
was appended (FW-06.09 item 8).

## Proposals

None new. The R10 and R11 proposals stay with the later proposals cycle.

## Questions for the lead

- §54.0 rule 7 defines `Unavailable` as "no eligible data or host" but does not say which status a missing probe
  slot takes. FW-06.09 records it as `OperationallyBlocked`, the default its Inputs already gave, which is the one
  unmeasured status that fits an operational prerequisite. KILL-WEDGE-07's fallback applies either way.

## Concurrent edits

After the last write, every FW issue was diffed against the start snapshot. Only the 20 issues above changed, each
with exactly one `R12 cc_p15` notes line. Titles, status, labels and dependencies are unchanged, and no other agent
edited a partition issue.

## Checks

The plan SHA-256 was `770f663a312ed513f0eb80b44ecd6e4bc1c143e344951b7c4856c6cef1a1b27b` before and after the round.
`docs/delivery/` is unchanged.

`python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`

```text
issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
plan: 258 beads, 694 edges; br: 3052 issues, 694 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md
```

`python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --decomposed`

```text
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems (--decomposed: every plan bead must be decomposed)
```

`br dep cycles --json`

```json
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}
```

`python3 -I planning/tools/bead_coverage.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --list`

```text
issues read: 3052
subsections: 359; named by a bead 358; exempt 1; uncovered 0
Appendix K IDs: 1584; uncovered 0 — by family:
uncovered subsections:
uncovered IDs:
```

PASS BEADS R12 cc_p15 DONE
