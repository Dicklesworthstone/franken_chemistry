# Beads round 2 (polishing): cc_p1

- **Agent:** cc_p1 (Claude), round 2, polishing, under `planning/beads/BEADS_BRIEF.md`.
- **Partition:** `planning/beads/partitions/R2_cc_p1.txt`, 48 beads, all M1, in table order: BD-076, BD-077, BD-078,
  BD-079, BD-080, BD-183, BD-606, BD-081, BD-082, BD-083, BD-084, BD-675, BD-085, BD-086, BD-087, BD-088, BD-089,
  BD-090, BD-091, BD-092, BD-093, BD-113, BD-115, BD-094, BD-095, BD-607, BD-609, BD-096, BD-097, BD-098, BD-502,
  BD-099, BD-100, BD-505, BD-101, BD-102, BD-103, BD-104, BD-105, BD-106, BD-107, BD-108, BD-109, BD-608, BD-110,
  BD-111, BD-112, BD-182.
- **Baseline at `e46bff4`:** `VERIFY OK` (258 beads, 685 edges); lint 258 pass, 0 problems; `br dep cycles` count 0.
  For all 48 beads the body's Done-when section and acceptance item 1 equal the current plan cell exactly, and the
  `blocks` edges equal the plan's Depends-on column.
- **Pending fixes (`R2_PENDING_FIXES.md`):** BD-093 N1 and N2 (cc_v2 re-check).

## Beads

- BD-076: OPEN-SUB-02 default restated as §53.1 has it (switch to `-07-06` only on an observed toolchain incompatibility; an unavailable runner is not a toolchain finding); OPEN-SUB-11 default corrected to §53.1's `fchem-wire` per-observable codecs (resolver, deadline); one long line rewrapped.
- BD-077: unit tests and gate rows now name the exact codes (`FCHEM-WK-FRAME-MALFORMED` for trailing bytes, bad hash and unknown kind; `FCHEM-WK-VERSION-MISMATCH` at `Hello`, with a later non-v1 frame marked [U]); the garbled schema-limit test rewritten (over-limit refuses, at-limit decodes); the e2e also logs `Refused` lines for three planted frames; OPEN-SUB-02 and -11 defaults restated as §53.1; long lines rewrapped; 2 acceptance items added.
- BD-078: OPEN-SUB-02 default restated as §53.1; the workspace-check log events now follow §56.0's non-journey rule (`"journey": null`, fixture named in `stage`, stage name marked [U]), and each planted-manifest arm logs an event too.
- BD-079: temperature-shift unit tests now assert what the Done-when says (a completed `ScientificResult` carrying `FCHEM-PROT-TTS-INVALID` or `-OUT-OF-BAND`, never a WK transport refusal); unit tests added for the request-level codes the design already emits (`-DETERMINISM-UNMET`, `-BUDGET`, `-UNSUPPORTED-ASSAY`); the e2e logs one seal-mismatch `Refused` line; failure table aligned; long line rewrapped; 2 acceptance items added.
- BD-080: stale CG4-03 claim fixed. The body said `fchem-fsim-client` does not own CG4-03, but §48.7 now names it an owner (worker-boundary partial suppression; beads R1). CG4-03 is added to the first-owned-gates table with PD-36 and PD-200. PD-36 was moved off G-WK-05, whose §50.1 defect is "Planted faults". The stale "Question Q1" 14-day line is replaced by the G-SUB-06 rule. 1 acceptance item added.
- BD-183: the host-availability record's list of beads whose forms change now matches §56.7 item 5. BD-089 and BD-300 were missing. BD-606's candidate-runner disposition sentence is added. Fixture-child log events follow §56.0's non-journey rule (`"journey": null`, fixture as `stage`, no hard cap claimed). Two long lines rewrapped. 1 acceptance item added.
- BD-606: the No-runner evidence now says, as the Done-when does, that the G-SUB-09 production legs still run on `macos-dev` and are not `Unavailable`. Added §56.7 item 5's candidate-runner disposition sentence and the `macos-dev` refusal log fields. 1 acceptance item added.
- BD-081: the stale round-1 "proposal P2" pointer is replaced by the Done-when's split (PD-36's ledger arm in BD-607, client-boundary arm here). The `Hello` version-mismatch test names `FCHEM-WK-VERSION-MISMATCH`. The e2e log now records the cancel, one terminal per item and a stale-result refusal. Long line rewrapped. 1 acceptance item added.
- BD-082: the Done-when clause on BD-088 and BD-110 was in no body section. They keep live-worker runs as receipts only while the worker is unadmitted, and close on worker-free forms under no-runner; that clause is added. The acceptance list of miss-form consumers lacked BD-300, which the Done-when names, so an item adds it. The fail-closed tests now log both directions in every form. 3 acceptance items added.
- BD-083: the stale "Question Q1" 14-day line is replaced by the G-SUB-06 rule. CG4-03's owner cell now matches §48.7, which adds `fchem-fsim-client`, and says PD-36's ledger arm runs in BD-607. The error model names both SUB codes that §29.6 assigns `fchem-ledger` (`-STORE-UNQUALIFIED`, `-STORE-RESTORE-INCOMPLETE`).
- BD-084: the benchmark-miss default is restated: a TARGET whose miss has no stated consequence [U]; fail-closed, the bead does not close on a miss; the "reported to the lead" chatter is gone. The e2e now logs a planted unlisted-store refusal, and the G-SUB-104 sweeps log one event per fixture. Long line rewrapped. 1 acceptance item added.
- BD-675: the stale "CLI verbs (P4)" OPEN line is marked resolved (BD-109 exposes the verbs; beads R1). The e2e logs a withheld-blob restore refusal (`FCHEM-SUB-STORE-RESTORE-INCOMPLETE`). Two long lines rewrapped. 1 acceptance item added.
- BD-085: CG3-05 moved from a trailing note into the first-owned-gates table with its §48.6 pass text and PD-07. CGX-08's refusal is named by its canonical code `FCHEM-PROT-RATE-EXTRAPOLATION`; §48.9 uses the numeric alias `FCHEM-REF-303` (see Proposals, P-1). The stale "round-log question Q1" 14-day line is replaced by the G-SUB-06 rule. 1 acceptance item added.
- BD-086: the `StateEffect` unit test and its gate row assert `FCHEM-PROT-STATE-EFFECT`. The OPEN block is split and now names the Done-when's `J0-touch` stage as the e2e, with J-B-02's PROT-TACK-01 card as an extra arm. Long lines rewrapped.
- BD-087: the Done-when's "refusing `FCHEM-PROT-NO-PHYSICS` when absent" clause had no test, only a failure-table row; a unit test over all four kernels and an e2e refusal line are added. Three long lines rewrapped. 1 acceptance item added.
- BD-088: the e2e also logs the worker-free arms on every branch (`protocol.check` on the `J0-touch` cards; A-3's `FCHEM-PROT-FIT-SCOPE` with no worker call). Under KILL-WK-03 or no-runner, where the GF-02b run is deferred, the log still shows both directions. Long line rewrapped. 1 acceptance item added.
- BD-089: CG3-05 listed only `fchem-rung-meso` and the worker as owners; §48.6 now also names `fchem-protocol` for the TTS card boundary (beads R1). The card-boundary arm is added to Design, the gate table and the KILL-WK-03/no-runner forms, where it runs because it evaluates no law. Deferred arms now carry owner, date and acquisition. Four long lines rewrapped. 1 acceptance item added.
- BD-090: G-GYM-03's pass text updated to the current §50.2 row. Only codes whose owning crate exists at the phase must fire; later crates' codes are listed deferred (beads R1); OC envelopes added. CGX-08 names the canonical `FCHEM-PROT-RATE-EXTRAPOLATION` with its alias. The stale "round-log question Q1" 14-day line is replaced.
- BD-091: checked against §25 and §50.2, content correct. The e2e now also logs two refusals on the journey's own task (`FCHEM-GYM-GRID-INFINITE`, `-THRESHOLD-UNSET`). Two long lines rewrapped. 1 acceptance item added.
- BD-092: the Five Explicits gate row now names `FCHEM-GYM-EXPLICIT-MISSING` as §29.3 does after Phase C (L3), and keeps `FCHEM-GYM-CAPABILITY` as §29.5's session code. The error model names the two GYM codes §29.6 assigns `fchem-ir`. The stale Q1 14-day line is replaced. Long lines rewrapped.
- BD-093: **pending fixes applied** (`R2_PENDING_FIXES.md`). N1: the missing-Explicits unit test now names `FCHEM-GYM-EXPLICIT-MISSING`, and the failure row reads "Session lacks the capability an op needs (§29.5)". N2: "M0/BD-092" now reads "0 at M0 and at BD-092's M1 row". Both use cc_v2's replacement text verbatim. Polish: the duplicated, garbled lowering paragraph is rewritten as one statement; the `detect` example is marked [U]; the e2e logs a missing-Explicit refusal on the journey's own study; the gate row names the code; long lines rewrapped. 3 acceptance items added. Acceptance item 6 still says "`FCHEM-GYM-CAPABILITY` for capabilities; the other codes per the round-log proposal", which contradicts item 1. The brief forbids replacing the list, so a superseding item is added (see Questions, Q-1).
  - BD-086 (addendum): acceptance item 9 still read "(code: round-log proposal)". A superseding item naming `FCHEM-PROT-STATE-EFFECT` is added (see Q-1).
- BD-113: the CG2-06 pass cell now carries §48.5's R5 clause: a source with no printed worked example needs an independently enumerated fixture under G-VV-CGO-03, else unmet. G-RUNG-14 carries §50.2's frozen paired-MAE loss, margin and decision rule (beads R1). The stale Q1 14-day line is replaced.
- BD-115: checked against §44.2 row 14, §48.3 and §50.2, content correct. Acceptance item 8 still read "FD-18 per the round-log question"; §44.2 row 14 now settles FD-18 as from M2 (BD-153), so a superseding item is added (Q-1). The `check-layers` row gains an FD-18-at-M1 planted edge. The stale Q1 14-day line is replaced. Long line rewrapped. 1 acceptance item added.
- BD-094: G-GYM-50's row now carries §50.2's separately recorded feasibility status (GF-82) and PD-454. G-GYM-101's row gains its accepted mixed-scope pair and the `FCHEM-GYM-PAIRING-DETERMINISM` [503] refusal. The stale Q1 14-day line is replaced. Dependencies and ancestors checked against §44.2 row 25.
- BD-095: the Design claimed the in-process store refuses a second writer. The plan says no such thing, so the sentence now gives §42's reserve/commit channel to one writer task, plus an [U] fail-closed default. The Done-when's "receipts committed through `ReceiptStore` in-process" clause had no test. A receipt-path unit test is added, read-back plus the `FCHEM-SUB-STORE-UNQUALIFIED` arm, with gate and failure rows. The e2e also logs `FCHEM-GYM-ESTIMATE-REQUIRED`. Three long lines rewrapped. 2 acceptance items added.
- BD-607: checked against §42.6, §42.8, §48.7 and §29.7. The Done-when's PD-36 and PD-200 arms had a gate row but no test, and the acceptance list named only PD-200. A CG4-03 unit test covering both arms is added. The e2e now logs an unregistered-salvage refusal on the reconciled study. No-runner form matches §56.7 item 5. Three long lines rewrapped. 2 acceptance items added.
- BD-609: checked against §45.1–§45.6, §50.2 G-GYM-101 and the §29.6 GYM row, content correct. The e2e now also logs `FCHEM-GYM-COUPLING-UNDECLARED` for the journey's arms without their contract. Two long lines rewrapped. 1 acceptance item added.
- BD-096: the Done-when says no other receipt field may differ, but nothing tested it. A planted arm is added: a receipt differing only in `contexts`, `invalidations` or `passport` must fail. The stale Q1 line is replaced; no crate is created here, so no new clock starts, and from the switch on the existing clocks read the gym receipts (§37.3). Two long lines rewrapped. 1 acceptance item added.
- BD-097: the Design names three unequal-source-state codes, but only seal and stack-lock had a test. A checkpoint-mismatch unit test for `FCHEM-ID-HISTORY-MISMATCH` is added; the plan does not say which hop raises it, so it carries an [U] default. Added §56.7 item 5's candidate-runner disposition sentence, since BD-097 is on that list. The e2e logs the supported control beside the refusals. Two long lines rewrapped. 2 acceptance items added.
- BD-098: `eval.census` was still out of scope, "raised in the round log", though the Done-when has had it since beads R1. It now has Scope, Design (per family and pooled, no utilities, threshold-only cells apart, tie-break [U]), a unit test, two metamorphic tests, a gate row and an e2e log line. The OPEN line is rewritten. Long lines rewrapped. 2 acceptance items added; the old list had no census item.
- BD-502: checked against §7.6, §7.7 and §50.2 G-CLM-06, content correct. The stale "see proposal P1" pointer is replaced: beads R1 resolved it, so M1 uses closed-form forward operators registered on the fixture. Two long lines rewrapped.
- BD-099: checked against §26.3 and §26.4, content correct; codes verified in §29.6. The e2e now also logs `FCHEM-GYM-ACHIEVED-STATE-EDIT` for a crosslink-density factor on the journey's recipe. Long line rewrapped. 1 acceptance item added.
- BD-100: the stale "(P1)" pointer is replaced by the beads-R1 rule (guarantee fields empty, fail-closed, until BD-451). Two Done-when clauses had no test, the empty-guarantee default and the G-ID-92 passport arm; unit tests and gate-table rows are added for both. Four long lines rewrapped. 1 acceptance item added.
- BD-505: checked against §48.2, §48.10 and §49.3 rule 7; the binomial figures match the plan. The stale "its round-1 proposal P4" note on BD-117 is replaced by R1P-083's resolution: BD-117 tests deterministic canonical realizations, so it needs no OC envelope. The e2e's `journey` = null [U] now follows §56.0's non-journey rule.
- BD-101: the G-GYM-03 OPEN line was a garbled splice of old and new text ("originally noted: created after M1 count (P1)"). It is rewritten to the Done-when's scope: codes whose owning crate exists at M1 fire; later codes are deferred with owner and phase. The gate row is aligned. Acceptance item 7 still read "(P1)" with "owner and date", so a superseding item is added (Q-1). Long line rewrapped.
- BD-102: chunking had a gate arm but no unit test; one is added for the default rule (fresh job refused, resume charged to the lineage). New [U] seam: G-GYM-13 at month 4 is evidenced by "planted campaigns", but §46.8 and G-SUB-102 refuse any `Campaign` before OPEN-OWN-02. Fail-closed default: the planted campaigns are batteries of `study.run` jobs on one campaign account (Q-2). The e2e log now follows §56.0's non-journey rule. 1 acceptance item added.
- BD-103: checked against §28.1, §28.2, §38.5 and §50.2; the GF-55 and GF-82 figures match. The stale "(P1)" on BD-554 is replaced by the beads-R1 §38.5 staging (monotone bounds certify here; composition stays `FeasibilityUnknown`). The BD-101 input now states the current G-GYM-03 scope. Long line rewrapped.
- BD-104: ids.py flagged `FCHEM-ADMIT-1`; it is the tail of the valid policy id `P-FCHEM-ADMIT-1` (13 plan hits), and `FCHEM-REF-850` is the plan's alias beside the canonical `FCHEM-GYM-PRESEAL-INGEST`, so neither needs a change. The fixture logs now follow §56.0's non-journey rule ([U] dropped) and log both G-GYM-09 directions. Overlong seal paragraph rewrapped.
- BD-105: checked against §26.4 and §48.9 CGX-03 and CGX-05; the WLF [U] in (vii) is the plan's own. The integration log now follows §56.0's non-journey rule. It logs both directions: the hole optimum flagged, with promotion refused `FCHEM-GYM-MODEL-CONDITIONAL`, and the in-support optimum unflagged. 1 acceptance item added.
- BD-106: the stale "(Q1)" pointer is replaced by the Done-when, which since beads R1 Phase C says an over-envelope red team becomes a `study.estimate` feasibility report and never runs. That clause had no test or acceptance item; an over-envelope arm and an item are added. The e2e logs the lineage charge. Long line rewrapped. This row uses the same reading as Q-2's default for BD-102. 1 acceptance item added.
- BD-107: checked against §44.2 row 27, §29's process table and §55.1 WP-29, content correct. The "all journeys" first-receipt line is rewrapped; no content change.
- BD-108: three stale "(P2)" pointers are gone; the Done-when settles the `journey run` harness (beads R1). The OPEN [U] list now holds only the two open items. Two Done-when clauses had no test: the provider-backed verbs (`eval.census`, `eval.detect`, `task.audit`) and the child-exec entry point for BD-183. Unit tests are added for both. Five long lines rewrapped. 1 acceptance item added.
- BD-109: the Done-when's `fchem store checkpoint` / `restore --verify` exposure had no test; a unit test is added for owner path, run-path refusal and fence. The CG4-03 owner list now matches §48.7, which adds `fchem-fsim-client`, and says PD-36's ledger arm is BD-607's. The cancel e2e log follows §56.0's non-journey rule ([U]: the plan names no study). Long line rewrapped. 1 acceptance item added.
- BD-608: checked against §47.7 and §50.2 G-CLM-100. The [U] OPEN line still cited "(P3)" for the MCP path and the ingest verb, which the Done-when resolved in beads R1; only the confirmation-record [U] remains. The e2e log follows §56.0's non-journey rule and also logs the run principal's `FCHEM-SUB-PRINCIPAL-DENIED`. Long line rewrapped. 1 acceptance item added.
- BD-110: checked against §43.4, §50.1 G-WK-06 and §56.7 item 5, which lists BD-110. Added the candidate-runner disposition sentence. Under the KILL-WK-03 and no-runner forms, the nightly log now carries the continuum `FCHEM-WK-NOT-ADMITTED` refusal and the deferred live arm. Long line rewrapped. 1 acceptance item added.
- BD-111: unchanged. Checked against its Done-when: each of the four findings (LOC at 80 %, stale receipts, pin drift, host envelope) has a planted fixture and an honest control. The CI run already follows §56.0's non-journey rule. No stale pointers or long lines.
- BD-112: checked against §37.3 and §56.4, content correct; tests cover each lint clause and the planted missing observable. The stale "BD-076 Q1 default" 14-day line is replaced by the §44.2 / §56.0 rule 3 clock; this bead creates no crate, and the clocks now read the ledger receipts.
- BD-182: the stale "(P4)" pointer is replaced by the beads-R1 e2e: PolyMetriX repeat units, with BD-114 and BD-133 rerunning on the wedge-1A coupon. Since the e2e is no longer a journey stage, its `journey` = coupon [U] becomes null under §56.0's non-journey rule. It now also logs a `FCHEM-IO-SMARTS-UNSUPPORTED` refusal. Long line rewrapped. 1 acceptance item added.

## Systemic findings

- **Stale round-1 pointers.** Twenty-three bodies still pointed at round-1 items that later passes resolved: "Question
  Q1" 14-day lines, "proposal P1–P4" and "round-log question". Each now states the current plan rule. For row beads
  that is the 14-day rule (§44.2, §56.0 rule 3; G-SUB-06; KILL-WEDGE-10). For BD-096 and BD-112, which create no
  crate, it is the clock rule.
- **Owner lists predating beads R1.** CG4-03 (§48.7 adds `fchem-fsim-client`; PD-36's ledger arm in BD-607) and
  CG3-05 (§48.6 adds `fchem-protocol` for the TTS card boundary) were corrected in BD-080, BD-083, BD-085, BD-089 and
  BD-109.
- **Done-when clauses without a test.** Each bead's Done-when was checked against its tests. Missing tests were added
  in BD-079, BD-087, BD-093, BD-095, BD-096, BD-097, BD-098 (`eval.census`), BD-100, BD-102, BD-106, BD-108, BD-109
  and BD-607.
- **One-direction e2e logs.** Where an e2e logged only the happy path, a typed refusal on the journey's own inputs
  was added, so the log shows both directions (§56.0; CGR-06).
- **§56.0 non-journey rule.** Fixture and gate-check logs that carried `journey` [U] or a guessed journey now set
  `"journey": null` and name their fixture in `stage` (beads R1).
- **§56.7 item 5.** Every bead in this partition that the host-availability record names now carries BD-606's
  candidate-runner disposition sentence: BD-183, BD-606, BD-081, BD-082, BD-088, BD-089, BD-097, BD-110, BD-607.
- **Out of scope.** No issue was created, closed or deleted, no edge changed and the plan was not edited. No
  `--force` was used and no file was deleted. No subagent was run.

## Proposals

### P-1 (Low, wording; BD-085, BD-089, BD-090): §48.9 CGX-08 names a numeric alias instead of the canonical code
- **Reason.** §29.6 and App. K make `FCHEM-PROT-RATE-EXTRAPOLATION` canonical and `FCHEM-REF-303` its numeric alias
  (App. K: "Numeric alias (B3 catalogue) of FCHEM-PROT-RATE-EXTRAPOLATION"). The §48.9 CGX-08 row names only the
  alias, so a bead copying the gate row emits the alias. The beads now name the canonical code with the alias in
  parentheses.
- **Plan text (§48.9, CGX-08 row).** Current: `needs a declared rate card inside a simple TTS window, else it refuses
  (FCHEM-REF-303)`. Replacement: `needs a declared rate card inside a simple TTS window, else it refuses
  (FCHEM-PROT-RATE-EXTRAPOLATION, alias FCHEM-REF-303)`.

### P-2 (Low, seam; BD-102): G-GYM-13's "planted campaigns" before OPEN-OWN-02
- **Reason.** G-GYM-13 (month 4, M1) is evidenced by "Planted campaigns". §46.8 and G-SUB-102 refuse any campaign
  before the OPEN-OWN-02 ruling (`FCHEM-SUB-CAMPAIGN-UNAPPROVED`). §56.4's BD-106 row already settles the same seam
  for the red team ("studies inside one lineage's RULE 1.1 envelope ..., not a §46.8 chained `Campaign`"; beads R1).
  BD-102 uses that reading as its fail-closed default (Q-2).
- **Plan text (§50.2, G-GYM-13 row, evidence cell).** Current: `Planted campaigns`. Replacement: `Planted campaigns
  (before OPEN-OWN-02 admits campaigns: batteries of study.run jobs on one campaign account and lineage, never an
  executed §46.8 Campaign; beads R2)`.

## Questions for the lead

### Q-1: stale acceptance items that the brief does not let a polisher replace
- **Finding.** Some acceptance items (2…n) carry round-1 text that later passes resolved, and some contradict
  acceptance item 1, the Done-when. The brief allows only `--add-acceptance` and forbids replacing the list. The
  cc_v2 re-check compared items 2…n with their earlier text, not with the current Done-when, so these survived:
  - BD-093 item 6: "(`FCHEM-GYM-CAPABILITY` for capabilities; the other codes per the round-log proposal)". The
    Done-when says every missing Explicit refuses `FCHEM-GYM-EXPLICIT-MISSING`.
  - BD-086 item 9: "(code: round-log proposal)". The code is `FCHEM-PROT-STATE-EFFECT`.
  - BD-115 item 8: "FD-18 per the round-log question". §44.2 row 14 now says from M2 (BD-153).
  - BD-101 item 7: "out-of-scope codes listed deferred with owner and date (P1)". The Done-when now says the owning
    crate exists at M1, and deferred codes carry owner and phase.
- **Default used (fail-closed).** Each bead gets an appended item that starts "Supersedes acceptance item N's ..."
  and states the current rule. The stale item stays in place. A closer treats the superseding item, with item 1, as
  controlling. A lead-run rewrite of those items (with `--force` or a re-import) would remove the contradiction; that
  is the lead's call.

### Q-2: G-GYM-13 "planted campaigns" before OPEN-OWN-02 (BD-102)
- **Finding.** G-GYM-13 (§50.2; month 4, M1) is evidenced by "planted campaigns" ("a planted chunked campaign is
  refused, a planted retry storm is charged in full"). §46.8 and G-SUB-102 refuse any campaign before the
  OPEN-OWN-02 ruling (`FCHEM-SUB-CAMPAIGN-UNAPPROVED`). The plan does not say what a G-GYM-13 "campaign" is before
  that ruling.
- **Default used (fail-closed).** The planted campaigns are batteries of `study.run` jobs charged to one campaign
  account and lineage; no `Campaign` object executes. A fixture that executes one is refused and is not G-GYM-13
  evidence. This extends §56.4's BD-106 reading (P-2).

## Check outputs (after the last update)

- `python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:
  `plan: 258 beads, 685 edges; br: 258 issues, 685 blocks edges between BD issues` /
  `VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id`.
- `python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:
  `lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems`.
- `br dep cycles --json`: `"cycles":[]`, `"count":0`.
- Fresh `br show --json` dumps of all 48 beads, compared with the plan table: every body's Done-when section and
  acceptance item 1 equal the plan cell exactly, and every `blocks` edge set equals the Depends-on column (48 OK).
  Bodies changed: 47 of 48 (BD-111 unchanged). Acceptance items added: 44. Every bead's original acceptance list is
  intact as a prefix. All twelve body headings are present and in order. All 48 issues are still `open`.

PASS BEADS R2 cc_p1 DONE
