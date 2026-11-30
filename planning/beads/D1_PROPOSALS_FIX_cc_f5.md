# D1 proposals · Phase C fixes · cc_f5

Sources: the 22 findings of [D1_PROPOSALS_VERIFY_cod_v2.md](D1_PROPOSALS_VERIFY_cod_v2.md) (10 High, 8 Medium,
4 Low), and the 26 findings of [D1_PROPOSALS_VERIFY_cod_v2b.md](D1_PROPOSALS_VERIFY_cod_v2b.md) that cod_f2 handed
to this pass in the "Handed to cc_f5" section of [D1_PROPOSALS_FIX_cod_f2.md](D1_PROPOSALS_FIX_cod_f2.md). Under the
lead's note, cod_f2 fixed the other cod_v2b findings; this pass applied the handed findings only after cod_f2's file
ended with its PASS line.

## Method

- **Plan.** Every plan change is a targeted exact-string replacement with the Edit tool. No plan ID was minted or
  renumbered unless a section below says so. Provenance in the plan is "(beads D1)".
- **br.** Every write re-read the issue and passed its `updated_at` to `--if-unchanged`. Each used `RUST_LOG=error`
  and `--lock-timeout 60000`, never `--force`. A body went through `--description-file`. An acceptance list went in
  whole as one `--acceptance-criteria` argument, with each stale item rewritten in place and the other items kept in
  order; a new requirement with no stale item to carry it was appended. Each write was read back and compared with
  the text sent. Each touched issue has a notes line `D1P fix cc_f5: <finding> (...)`. The helper is `brfix.py` in
  the session scratchpad. The br sections below are generated from the edit scripts' exact old and new strings and
  from the acceptance lists saved before and after each write.
- **Families.** A family was edited only once it was free under the lead's rule: lane 1 (`R5_agy_p1.txt`) at once;
  lane 2 once in `ROUND_5_agy_p2.md` (all of it, as agy_p2 ended with its PASS line during this pass); lane 3 and the
  pilots once in `ROUND_4_cc_p6.md` (cc_p8, the R5 lane-3 polisher, holds the families named in cod_v2/cod_v2b until
  this file's PASS line); a forward epic once in `ROUND_4_cc_p7.md`.
- **Already applied.** Where cc_p7 had already applied a finding while polishing the released family (it read this
  pass's plan edits in the working tree), the section says so and gives the live text checked. Nothing was changed
  twice.
- Nothing was committed, closed, deleted or reopened. No file was deleted. No plan-to-plan edge changed; one
  forward-child edge was removed (H3).

## cod_v2 findings

### H1 · D1P-033 · The combined month-6 freeze restores frontier coverage

Applied as the Fix says. §51.1's standalone KILL-WEDGE-06 action ("Freeze new crates and all [M] lanes until the
wedge gates pass with fresh receipts") is unchanged, and so is BD-135.11, which carries that standalone action. No
bead quotes the calendar row (a JSONL search for `[F]/[M]` and `new rows and all [M]` found only BD-310.02, which
quotes §51.1's month-12 arm).

Plan §40.2, month-6 row. Old:

~~~text
| Freeze new crates, new rows and all [M] lanes (per §54.10; beads D1) |
~~~

New:

~~~text
| Freeze new crates, new rows and all [F]/[M] lanes; work only wedge rows until the ratio holds (per §54.10; beads D1) |
~~~

| Clause (pre-D1 and D1 text) | Survives as |
|---|---|
| "Freeze new crates" | unchanged |
| "all [F]/[M] lanes" (pre-D1; dropped by D1) | restored: "all [F]/[M] lanes" |
| "new rows" (added by D1 from §54.10) | kept |
| §54.10's "work only wedge rows until the ratio holds" (cited, not stated) | now stated |
| "(per §54.10; beads D1)" | kept |

### H2 · D1P-007 · The M4 cap record takes every applicable kill from the branch manifest

Applied as the Fix says. The three names become examples; the record must carry each applicable M5/M6 kill with its
§54.0 rule 7 disposition, conclusion and action. Shorter-H DUR4 and OPEN-DUR-80 stay unchanged, and an existing
measured record is kept.

Plan §54.10, OPEN-OWN-08 row. Old:

~~~text
every M5/M6 kill whose forward row does not open (`KILL-DUR-02`, `KILL-RUNG-492`, `KILL-DUR-493`) is recorded at the M4 exit as `UNMEASURED-KILLED` with status `Unavailable`, with `OPEN-DUR-80`'s governing default recorded beside them (beads D1) |
~~~

New:

~~~text
every M5/M6 kill whose forward row does not open (among them `KILL-DUR-02`, `KILL-RUNG-492`, `KILL-DUR-493`, `KILL-GYM-494`, `KILL-RUNG-495` and KILL-RUNG-40's transfer arm; the branch manifest, §56.7, lists each applicable one) is recorded at the M4 exit as `UNMEASURED-KILLED` with status `Unavailable` and its §54.0 rule 7 conclusion and action, with `OPEN-DUR-80`'s governing default recorded beside them (beads D1) |
~~~

| Clause | Survives as |
|---|---|
| "The plan ends at G-WEDGE-04; no 36-month DUR4" | unchanged (outside the replaced span) |
| "a shorter fully ascertained H may qualify and is assembled in the M4 exit record, §9.6" | unchanged |
| "M5 and M6 are removed" | unchanged |
| the three named kills | kept, now "among them", with KILL-GYM-494, KILL-RUNG-495 and KILL-RUNG-40's transfer arm added (the §54.7 M5 exit and §56.6 row 24) |
| "recorded at the M4 exit as `UNMEASURED-KILLED` with status `Unavailable`" | kept, plus "its §54.0 rule 7 conclusion and action" |
| "`OPEN-DUR-80`'s governing default recorded beside them" | kept |

FW-10.10 step 4 quotes the new row. Its cap test now fails a record missing any manifest-listed kill, including one
that keeps the original three but drops KILL-GYM-494. Item 5 is rewritten in place. Inputs name FW-33, FW-34 and
FW-24 as the producers (cited when each closes, no edge).

#### FW-10.10 (`fc-fw-10-2oy7.10`)

Body, old (1):

~~~text
  (KILL-DUR-493), each under a 24-month cap (§54.10); FW-35 (KILL-DUR-61); FW-36 (KILL-RUNG-150); FW-38
~~~

Body, new (1):

~~~text
  (KILL-DUR-493), each under a 24-month cap (§54.10); FW-33 (KILL-GYM-494), FW-34 (KILL-RUNG-495) and FW-24
  (KILL-RUNG-40's transfer arm), also on the §54.10 list under the cap when their work never opens; FW-35
  (KILL-DUR-61); FW-36 (KILL-RUNG-150); FW-38
~~~

Body, old (2):

~~~text
   and is assembled in the M4 exit record, §9.6); M5 and M6 are removed, and every M5/M6 kill whose forward row does
   not open (`KILL-DUR-02`, `KILL-RUNG-492`, `KILL-DUR-493`) is recorded at the M4 exit as `UNMEASURED-KILLED` with
   status `Unavailable`, with `OPEN-DUR-80`'s governing default recorded beside them".
~~~

Body, new (2):

~~~text
   and is assembled in the M4 exit record, §9.6); M5 and M6 are removed, and every M5/M6 kill whose forward row does
   not open (among them `KILL-DUR-02`, `KILL-RUNG-492`, `KILL-DUR-493`, `KILL-GYM-494`, `KILL-RUNG-495` and
   KILL-RUNG-40's transfer arm; the branch manifest, §56.7, lists each applicable one) is recorded at the M4 exit as
   `UNMEASURED-KILLED` with status `Unavailable` and its §54.0 rule 7 conclusion and action, with `OPEN-DUR-80`'s
   governing default recorded beside them" (beads D1, cc_f5). The record takes the applicable kill list from the
   branch manifest, never from the three examples alone; a kill already decided by a measured record keeps that
   record.
~~~

Body, old (3):

~~~text
- Cap and recorder rules (§54.10, §54.9), each failing: under a fixture 24-month cap, an exit record that omits
  `KILL-DUR-02`, `KILL-RUNG-492` or `KILL-DUR-493`, records one as `MEASURED-MISS`, or lacks `OPEN-DUR-80`'s default
  beside them; a module built by an M2 or M3 bead with no month-24 entry in BD-175's table. Honest control: the
  capped fixture with all three `UNMEASURED-KILLED` (`Unavailable`) beside the default passes.
~~~

Body, new (3):

~~~text
- Cap and recorder rules (§54.10, §54.9), each failing: under a fixture 24-month cap, an exit record that omits any
  kill on the fixture branch manifest's applicable list (`KILL-DUR-02`, `KILL-RUNG-492`, `KILL-DUR-493`,
  `KILL-GYM-494`, `KILL-RUNG-495`, KILL-RUNG-40's transfer arm), records one as `MEASURED-MISS`, lacks one's §54.0
  rule 7 disposition, conclusion or action, overwrites a measured record, or lacks `OPEN-DUR-80`'s default beside
  them; a record carrying the original three but missing `KILL-GYM-494`; a module built by an M2 or M3 bead with no
  month-24 entry in BD-175's table. Honest control: the capped fixture with every applicable kill `UNMEASURED-KILLED`
  (`Unavailable`, with its conclusion and action) beside the default passes.
~~~

Acceptance: 5 items before, 5 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 5, old:

~~~text
The record is the unified M4 exit record (§56.6 row 10): assembled from row 7 (FW-07.10), row 11 (FW-11, cited when it closes) and the §54.9 module verdicts, with each M2- or M3-built module's month-24 graduation/shelving entry in BD-175's table; under OPEN-OWN-08's 24-month cap it records that the plan ends at G-WEDGE-04, assembles any qualifying shorter-H DUR4 (§9.6), and records KILL-DUR-02, KILL-RUNG-492 and KILL-DUR-493 as UNMEASURED-KILLED with status Unavailable beside OPEN-DUR-80's governing default (§54.10); the cap and recorder planted checks fail and the honest control passes
~~~

Item 5, new (in place):

~~~text
The record is the unified M4 exit record (§56.6 row 10): assembled from row 7 (FW-07.10), row 11 (FW-11, cited when it closes) and the §54.9 module verdicts, with each M2- or M3-built module's month-24 graduation/shelving entry in BD-175's table; under OPEN-OWN-08's 24-month cap it records that the plan ends at G-WEDGE-04, assembles any qualifying shorter-H DUR4 (§9.6), and records every applicable M5/M6 kill the branch manifest lists (among them KILL-DUR-02, KILL-RUNG-492, KILL-DUR-493, KILL-GYM-494, KILL-RUNG-495 and KILL-RUNG-40's transfer arm when their work never opens) as UNMEASURED-KILLED with status Unavailable and its §54.0 rule 7 conclusion and action, keeping any measured record, beside OPEN-DUR-80's governing default (§54.10); the cap and recorder planted checks fail, including a record missing an applicable kill outside the original three, and the honest control passes
~~~

Notes line: `D1P fix cc_f5: cod_v2 H2 (§54.10 kill list from the branch manifest)`.


### H3 · D1P-049 · FW-14 opens on the amended row 14, with no G-WEDGE-05 wait

Applied as the Fix says. The FW-14 epic's Opens-on and Closes-on sections now equal §56.6 row 14 byte for byte. In
FW-14.01, cc_p7 had already rewritten the Inputs, design, tests, failure modes and Done when to the amended row, and
had added a superseding item 4. This pass:

- removed the obsolete edge FW-14.01 → FW-12.08 (`br dep remove fc-fw-14-lbz3.1 fc-fw-12-aloe.8`). The remaining
  edge FW-14.01 → FW-12.04 reaches FW-12.03 and FW-12.02 → FW-12.01 (live `br show`: FW-12.04 depends on FW-12.03 and
  FW-12.02; FW-12.03 and FW-12.02 depend on FW-12.01), so the horizon, the sealed registrations and the attempted
  DUR3 admission all stay ancestors;
- retitled FW-14.01 (old: "FW-14.01 Record the opening check per endpoint and family: G-DUR-80 green, G-WEDGE-05 and
  an admitted DUR3 mapping"; new: "FW-14.01 Record the opening check per endpoint and family: G-DUR-80 green, the M5
  series under way, a DUR3 attempt"), with its heading and the epic's Decomposition row in step;
- rewrote items 1 and 4 in place. Item 4 carries the planted series-under-way-while-G-WEDGE-05-open fixture, and
  "Use stays gated" keeps actual DUR3 admission, the §9.5 evidence, KILL-DUR-02 and the owner-approved amendment gate
  as prerequisites to any decision-grade use.

FW-14.10's cap condition already read OPEN-OWN-08 (cc_p7's R4 note: "the D1P-007 sentence named OPEN-OWN-06 for the
horizon cap; it is OPEN-OWN-08"). It was left unchanged.

| FW-14.01 item 1 clause (old) | Survives as |
|---|---|
| "G-DUR-80 green (BD-504)" | kept |
| "the G-WEDGE-05 exit record are confirmed" | replaced per row 14 by "the M5 DUR2/DUR3 series under way (FW-12.01 at 36 months, FW-12.04's sealed registrations)", "never awaiting G-WEDGE-05" |
| "or their absence recorded" | kept, with the 24-month-cap branch (row not opened, default at the M4 exit, §54.10) |
| "each endpoint and family is recorded open (admitted DUR3 AccelerationMapping, §9.5 holdout record, power report) or not open with its reason" | kept, opening on "its FW-12.03 DUR3 admission attempt recorded and KILL-DUR-02 not fired" (row 14), "with any admitted mapping's §9.5 holdout record and power report"; the admitted mapping stays required for use (item 4; FW-14.04) |
| "OPEN-DUR-80's state at the G-WEDGE-05 review is recorded" | "OPEN-DUR-80's state at opening is recorded"; the G-WEDGE-05 review stays in FW-14.09/FW-14.10 (Closes on) |
| "the property checks pass" | kept |

| FW-14 epic cell (old) | Survives as |
|---|---|
| Opens on "G-DUR-80 green (BD-504)" | kept |
| "G-WEDGE-05" | removed by D1P-049 (row 14); recorded at the close (Closes on) |
| "at least one DUR3 `AccelerationMapping` admitted for the endpoint and family" | "DUR3 `AccelerationMapping` admission attempted in §56.6 row 12" (row 14); admission is required for use in FW-14.04 |
| Closes on "An owner-approved policy amendment with its own admission gate, or OPEN-DUR-80's default recorded at the G-WEDGE-05 exit" | kept, with row 14's "(explicitly reconciling NONGOAL-01/INV-DUR-01)" |

#### FW-14 (`fc-fw-14-lbz3`)

Body, old (1):

~~~text
## Opens on
G-DUR-80 green (BD-504); G-WEDGE-05; at least one DUR3 `AccelerationMapping` admitted for the endpoint and family

## Closes on
An owner-approved policy amendment with its own admission gate, or OPEN-DUR-80's default recorded at the G-WEDGE-05 exit

~~~

Body, new (1):

~~~text
## Opens on
G-DUR-80 green (BD-504); M5 DUR2/DUR3 checkpoint series under way (OPEN-OWN-08 sets 36 months; DUR3 `AccelerationMapping` admission attempted in §56.6 row 12; under the 24-month cap, OPEN-DUR-80's default is recorded at the M4 exit, §54.10; beads D1)

## Closes on
An owner-approved policy amendment with its own admission gate (explicitly reconciling NONGOAL-01/INV-DUR-01), or OPEN-DUR-80's default recorded at the G-WEDGE-05 exit

~~~

Body, old (2):

~~~text
amended row 14 (D1P-049) and depends on FW-12.04, which starts the M5 series; its older edge to FW-12.08, FW-12's
close-out on G-WEDGE-05, stays until the lead rules (P-B-2). Every later child works only on the pairs it records
~~~

Body, new (2):

~~~text
amended row 14 (D1P-049) and depends on FW-12.04, which starts the M5 series and reaches FW-12.01 and FW-12.03; its
older edge to FW-12.08, FW-12's close-out on G-WEDGE-05, is removed (cod_v2 H3). Every later child works only on the
pairs it records
~~~

Body, old (3):

~~~text
| FW-14.01 | Record the opening check per endpoint and family: G-DUR-80 green, G-WEDGE-05 and an admitted DUR3 mapping | Opens-on cell (amended) | FW-12.04, FW-12.08 |
~~~

Body, new (3):

~~~text
| FW-14.01 | Record the opening check per endpoint and family: G-DUR-80 green, the M5 series under way, a DUR3 attempt | Opens-on cell (amended) | FW-12.04 |
~~~

Body, old (4):

~~~text
8. Opens on, as amended (D1P-049; the cells above are the pre-amendment text): "M5 DUR2/DUR3 checkpoint series
~~~

Body, new (4):

~~~text
8. Opens on, as amended (D1P-049; the cells above carry the amended text): "M5 DUR2/DUR3 checkpoint series
~~~

Notes line: `D1P fix cc_f5: cod_v2 H3 (Opens/Closes cells copied from §56.6 row 14; FW-12.08 edge removed)`.

#### FW-14.01 (`fc-fw-14-lbz3.1`)

Body, old (1):

~~~text
# FW-14.01 Record the opening check per endpoint and family: G-DUR-80 green, G-WEDGE-05 and an admitted DUR3 mapping
~~~

Body, new (1):

~~~text
# FW-14.01 Record the opening check per endpoint and family: G-DUR-80 green, the M5 series under way, a DUR3 attempt
~~~

Body, old (2):

~~~text
- **Edges.** FW-12.04 carries the amended condition. The older edge to FW-12.08 (G-WEDGE-05's close-out, from the
  pre-amendment cell) stands until the lead rules on its removal, so in br this child still waits for FW-12.08.
~~~

Body, new (2):

~~~text
- **Edges.** FW-12.04 carries the amended condition, and through it FW-12.01's horizon record and FW-12.03's
  admission attempts and KILL-DUR-02 records. The older edge to FW-12.08 (G-WEDGE-05's close-out, from the
  pre-amendment cell) is removed (cod_v2 H3), so this child never waits for G-WEDGE-05.
- **Use stays gated.** A pair opened on an attempt supports no decision-grade use: FW-14.04's DUR3 evidence needs the
  admitted mapping with its §9.5 holdout record, and KILL-DUR-02 and the owner-approved amendment gate (FW-14.08,
  FW-14.09) still apply.
~~~

Body, old (3):

~~~text
rule 2; §54.7; §54.10; §56.6 rows 12 and 14. Beads: BD-180, BD-504; FW-12 (FW-12.01, FW-12.03, FW-12.04; FW-12.08 by
the older edge).
~~~

Body, new (3):

~~~text
rule 2; §54.7; §54.10; §56.6 rows 12 and 14. Beads: BD-180, BD-504; FW-12 (FW-12.01, FW-12.03, FW-12.04).
~~~

Acceptance: 4 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
G-DUR-80 green (BD-504) and the G-WEDGE-05 exit record are confirmed or their absence recorded; each endpoint and family is recorded open (admitted DUR3 AccelerationMapping, §9.5 holdout record, power report) or not open with its reason; OPEN-DUR-80's state at the G-WEDGE-05 review is recorded; the property checks pass
~~~

Item 1, new (in place):

~~~text
G-DUR-80 green (BD-504) and the M5 DUR2/DUR3 series under way (FW-12.01 at 36 months, FW-12.04's sealed registrations) are confirmed, or their absence recorded (under the 24-month cap: row not opened, OPEN-DUR-80's default at the M4 exit, §54.10), never awaiting G-WEDGE-05; each endpoint and family is recorded open (its FW-12.03 DUR3 admission attempt recorded and KILL-DUR-02 not fired, with any admitted mapping's §9.5 holdout record and power report) or not open with its reason; OPEN-DUR-80's state at opening is recorded; the property checks pass
~~~

Item 4, old:

~~~text
Supersedes item 1 ("the G-WEDGE-05 exit record ... confirmed"; "each endpoint and family ... open (admitted DUR3 AccelerationMapping ...)"; "OPEN-DUR-80's state at the G-WEDGE-05 review"): per amended §56.6 row 14, the row opens on G-DUR-80 green and the M5 DUR2/DUR3 series under way (FW-12.01 at 36 months, FW-12.04's sealed registrations), never on G-WEDGE-05; a pair opens when FW-12.03's DUR3 admission attempt is recorded and its KILL-DUR-02 has not fired; under the 24-month cap the row is not opened and OPEN-DUR-80's default is recorded at the M4 exit (§54.10); OPEN-DUR-80's state at opening is recorded
~~~

Item 4, new (in place):

~~~text
Per amended §56.6 row 14 the row opens on G-DUR-80 green and the M5 DUR2/DUR3 series under way (FW-12.01 at 36 months, FW-12.04's sealed registrations), never on G-WEDGE-05, and this child has no edge to FW-12.08: a planted fixture with the series under way while G-WEDGE-05 is still open opens the row; a pair opens when FW-12.03's DUR3 admission attempt is recorded and its KILL-DUR-02 has not fired, but supports no decision-grade use until FW-14.04 holds its admitted DUR3 mapping and §9.5 holdout record, with KILL-DUR-02 and the owner-approved amendment gate (FW-14.08) still applying; under the 24-month cap the row is not opened and OPEN-DUR-80's default is recorded at the M4 exit (§54.10); OPEN-DUR-80's state at opening is recorded
~~~

Notes line: `D1P fix cc_f5: cod_v2 H3 (no G-WEDGE-05 wait; FW-12.08 edge removed; items 1 and 4 rewritten in place)`.


### H4 · D1P-054 · FW-19 uses only the Describe-declared operation; no runner leaves only live arms Unavailable

Applied. Before this pass, cc_p7 had already corrected FW-19.01's property check, its failure row ("No admitted
worker on a BD-606 runner | Opens; live measurements `Unavailable`") and its Done when, with a superseding item. This
pass:

- copied row 19's Work and Opens-on cells into the FW-19 epic;
- in FW-19.01, added "never a worker pass" and a separately recorded live worker qualification. Item 2 is rewritten
  in place and item 4 loses its "Supersedes" lead-in, keeping its content. A planted record that lists a live worker
  measurement as PASS without a qualified runner now fails;
- in FW-19.02, rewrote item 1 in place to the Fix's form, keeping every request field. Item 2's "a kind added
  without the ratchet edit fails" is now "a planted 8th FCHEMWK frame kind fails". Item 4 loses its lead-in.

The qualified-worker path, the exact refusals and the other close-out arms are unchanged.

| FW-19.02 item 1 clause (old) | Survives as |
|---|---|
| "exists in the form FW-19.01 recorded (a new FCHEMWK kind ... or a capability-manifest operation with no count change)" | "exists as one Describe-declared capability operation under §43.6, with no new frame kind or control verb and no change to the frame count" (§20A.5, row 19) |
| request fields "grid, kinematic form, boundaries, initial profiles, DiffusionSpecs, the source adapter id, seed, determinism and budget by hash" | kept verbatim |

| FW-19.01 item 2 clause (old) | Survives as |
|---|---|
| "Without the ADR ... the row is recorded not opened and OPEN-RUNG-40's default stands" | kept |
| "or without an admitted worker on a qualified runner, the row is recorded not opened" | replaced per row 19: the row opens for declarations and non-runner self-checks, and every live worker measurement is `Unavailable`, never a worker pass |
| "an ADR naming no consumer or a count above 12 is not accepted" | kept, plus a new frame kind not accepted |

#### FW-19 (`fc-fw-19-c89x`)

Body, old (1):

~~~text
## Work (plan text)
SRP's 1-D through-thickness path: one worker request kind over fs-thermal scalar diffusion with a `fchem-laws` reaction-source adapter, the per-balance reduction refusals narrowed accordingly, MMS rows for the coupled source declared as data (R3X review, S01); `UniformTSpatialSpecies` (0-D temperature with species and conversion profiles on a declared kinematic form) and G-RUNG-491's M3 arm (R6X review, S11)

~~~

Body, new (1):

~~~text
## Work (plan text)
SRP's 1-D through-thickness path: one new `Describe`-declared worker capability operation (§43.6; never a new control verb) over fs-thermal scalar diffusion with a `fchem-laws` reaction-source adapter, the per-balance reduction refusals narrowed accordingly, MMS rows for the coupled source declared as data (R3X review, S01; beads D1); `UniformTSpatialSpecies` (0-D temperature with species and conversion profiles on a declared kinematic form) and G-RUNG-491's M3 arm (R6X review, S11)

~~~

Body, old (2):

~~~text
## Opens on
OPEN-RUNG-40 adds the kind (ADR naming consumer and journey step), and an admitted worker is available on a BD-606-qualified runner (§46.1)

~~~

Body, new (2):

~~~text
## Opens on
OPEN-RUNG-40 adds the capability operation (ADR naming consumer and journey step); live worker measurements require an admitted worker on a BD-606-qualified runner (§46.1), else close `Unavailable`

~~~

Notes line: `D1P fix cc_f5: cod_v2 M2/H4 (Work and Opens-on cells copied from §56.6 row 19)`.

#### FW-19.01 (`fc-fw-19-c89x.1`)

Body, old (1):

~~~text
   on a BD-606-qualified runner, the row opens for capability declarations and non-runner self-checks while live
   worker measurements close `Unavailable` (§46.1).
~~~

Body, new (1):

~~~text
   on a BD-606-qualified runner, the row opens for capability declarations and non-runner self-checks while live
   worker measurements close `Unavailable` (§46.1), never a worker pass; the live worker qualification is recorded
   separately when a qualified runner appears (cod_v2 H4).
~~~

Body, old (2):

~~~text
  and non-runner self-checks, with every live worker measurement listed `Unavailable` (amended row 19).
~~~

Body, new (2):

~~~text
  and non-runner self-checks, with every live worker measurement listed `Unavailable` (amended row 19); a record
  listing a live worker measurement PASS without a qualified runner fails.
~~~

Acceptance: 4 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 2, old:

~~~text
Without the ADR, or without an admitted worker on a qualified runner, the row is recorded not opened and OPEN-RUNG-40's default stands; an ADR naming no consumer or a count above 12 is not accepted
~~~

Item 2, new (in place):

~~~text
Without the ADR the row is recorded not opened and OPEN-RUNG-40's default stands; with the ADR and no admitted worker on a BD-606-qualified runner the row opens for capability declarations and non-runner self-checks and every live worker measurement is recorded Unavailable, never a worker pass; an ADR naming no consumer or a count above 12, or adding a new FCHEMWK frame kind, is not accepted
~~~

Item 4, old:

~~~text
Supersedes item 2's "or without an admitted worker on a qualified runner, the row is recorded not opened": under amended §56.6 row 19 (D1P-054) the row opens on OPEN-RUNG-40's ADR, and without an admitted worker on a BD-606-qualified runner only the live worker measurements close Unavailable; an ADR that adds a new FCHEMWK frame kind is not accepted (§20A.5, §43.6)
~~~

Item 4, new (in place):

~~~text
Under amended §56.6 row 19 (D1P-054) the row opens on OPEN-RUNG-40's ADR, and without an admitted worker on a BD-606-qualified runner only the live worker measurements close Unavailable, the live worker qualification being recorded separately; an ADR that adds a new FCHEMWK frame kind is not accepted (§20A.5, §43.6)
~~~

Notes line: `D1P fix cc_f5: cod_v2 H4 (Describe-declared operation only; no-runner opens with live arms Unavailable)`.

#### FW-19.02 (`fc-fw-19-c89x.2`)

Acceptance: 4 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
The scalar-diffusion operation exists in the form FW-19.01 recorded (a new FCHEMWK kind with the ratchet's current raised and the ADR cited, or a capability-manifest operation with no count change); requests carry grid, kinematic form, boundaries, initial profiles, DiffusionSpecs, the source adapter id, seed, determinism and budget by hash
~~~

Item 1, new (in place):

~~~text
The scalar-diffusion operation exists as one Describe-declared capability operation under §43.6, with no new frame kind or control verb and no change to the frame count (§20A.5, §56.6 row 19; D1P-054); requests carry grid, kinematic form, boundaries, initial profiles, DiffusionSpecs, the source adapter id, seed, determinism and budget by hash
~~~

Item 2, old:

~~~text
Unknown or out-of-domain operations refuse before evaluation; a kind added without the ratchet edit fails BD-025's check; lab replay is bit-identical
~~~

Item 2, new (in place):

~~~text
Unknown or out-of-domain operations refuse before evaluation; a planted 8th FCHEMWK frame kind fails BD-025's check; lab replay is bit-identical
~~~

Item 4, old:

~~~text
Supersedes item 1's two forms ("a new FCHEMWK kind with the ratchet's current raised and the ADR cited, or a capability-manifest operation"): the operation is only a Describe-declared capability operation under §43.6's seven control verbs, never a new frame kind, with the control-verb count at 7 (§20A.5, §56.6 row 19; D1P-054); item 2's ratchet test is a planted 8th kind failing BD-025's check
~~~

Item 4, new (in place):

~~~text
The operation is only a Describe-declared capability operation under §43.6's seven control verbs, never a new frame kind, with the control-verb count at 7 (§20A.5, §56.6 row 19; D1P-054); the ratchet test is a planted 8th kind failing BD-025's check
~~~

Notes line: `D1P fix cc_f5: cod_v2 H4 (Describe-declared operation only; no-runner opens with live arms Unavailable)`.


### H5 · D1P-056 · G-GYM-511 needs a verified continuous-set underbound

Applied to both gate rows as the Fix says. The required zero-assay decision, the A/B/C containment, the 4,000 s and
20,000 s arms, PD-436 and PD-482 are outside the replaced spans and unchanged.

Plan §26.6 gate table, G-GYM-511. Old:

~~~text
propagation to `t = 10` s certifies decision invariance (A, B and C at `1.50009`, `1.49959` and `1.49919` MPa; set minimum `1.49907`) and requests zero extra assays;
~~~

New:

~~~text
propagation to `t = 10` s certifies decision invariance (A, B and C at `1.50009`, `1.49959` and `1.49919` MPa; grid-restricted witness value `1.49907`) only from a verified underbound of at least `1.25` MPa over the continuous set, by the τ-interval outer relaxation above or a certified dual bound, while a point-grid-only result with no off-grid certificate is `Sampled`, never a pass (beads D1), and requests zero extra assays;
~~~

Plan §50.2, G-GYM-511†. Old:

~~~text
short-time `t = 10` s (set minimum `1.49907` MPa) certifies decision invariance with zero extra assays,
~~~

New:

~~~text
short-time `t = 10` s (grid-restricted witness value `1.49907` MPa; a verified continuous-set underbound ≥ `1.25` MPa by the §26.6 τ-interval outer relaxation or a certified dual bound, a point-grid-only result with no off-grid certificate being `Sampled`, never a pass; beads D1) certifies decision invariance with zero extra assays,
~~~

| Gate clause (old) | Survives as |
|---|---|
| "certifies decision invariance" at `t = 10` s | kept, now only from the continuous-set underbound ≥ 1.25 MPa |
| A, B, C values `1.50009`, `1.49959`, `1.49919` | kept |
| "set minimum `1.49907`" | "grid-restricted witness value `1.49907`" (the §26.6 derivation's own term) |
| "requests zero extra assays" / "with zero extra assays" | kept |
| — | added: a point-grid-only result is `Sampled`, never a pass (§26.6's `SetEnclosure::Sampled`, PD-482) |

The beads were already correct, with no change from this pass. FW-21.16 (released by cc_p7) quotes the new gate text,
and its item 4 requires the underbound and the `Sampled` result. Item 1 no longer says "set minimum", so it is not
stale. cc_p7's R4 note on FW-24.07 records the same correction there. FW-21.10's "every conflict set minimal" is
unrelated (A02's conflict sets).

### H6 · D1P-059 · GF-75 admission separates world (i) from both (ii) and (iii)

Applied as the Fix says. Plan §16.8, GF-75 derivation. Old:

~~~text
retained core and crystallized fraction as well: integrity is unobservable by DSC there, and only an orthogonal observation model admitted by separating GF-75's worlds (i) and (ii) on BD-400's planted fixture with `weighting`, `method` and `sampled_volume` recorded (beads D1)—only that orthogonal
observation separates them.
~~~

New:

~~~text
retained core and crystallized fraction as well: integrity is unobservable by DSC there, and only an orthogonal observation model admitted by separating GF-75's world (i) from both (ii) and (iii) on BD-400's planted fixture with `weighting`, `method`, `capsule_state` and `sampled_volume` recorded (a retained-core-only reading, which separates (i) from (ii) but not from (iii), fails admission; beads D1)—only that orthogonal
observation separates them. The fixture qualifies only the separating behaviour: a live integrity claim still needs
independently eligible measured orthogonal evidence.
~~~

| Clause (old) | Survives as |
|---|---|
| "integrity is unobservable by DSC there" | unchanged |
| "admitted by separating GF-75's worlds (i) and (ii)" | widened: "(i) from both (ii) and (iii)"; a retained-core-only reading fails |
| "on BD-400's planted fixture" | unchanged |
| "`weighting`, `method` and `sampled_volume` recorded" | kept, plus `capsule_state` (§30.5's fourth axis, already in FW-29.09 step 1) |
| "only that orthogonal observation separates them" | unchanged |
| — | added: the fixture qualifies only the behaviour; a live claim needs eligible measured evidence |

FW-29.09 (released by cc_p7) already carried the amended rule in step 1, its unit tests and a superseding item 6.
This pass rewrote the stale item 5 in place to the amended rule. Item 6 now carries the equal-DSC and
no-observation controls and the live-evidence clause, in place of its "Supersedes" lead-in.

#### FW-29.09 (`fc-fw-29-02be.9`)

Acceptance: 6 items before, 6 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 5, old:

~~~text
Unit: an observation model that does not separate GF-75's worlds (i) and (ii) on BD-400's planted fixture, or lacks weighting, method or sampled_volume, is not admitted and integrity stays the IdentifiedSet (§16.8 as amended, D1P-059)
~~~

Item 5, new (in place):

~~~text
Unit: an observation model that does not separate GF-75's world (i) from both (ii) and (iii) on BD-400's planted fixture, or lacks weighting, method, capsule_state or sampled_volume, is not admitted and integrity stays the IdentifiedSet; a retained-core-only reading separates (i) from (ii) but not from (iii) and fails admission (§16.8 as amended, D1P-059; cod_v2 H6)
~~~

Item 6, old:

~~~text
Supersedes this round's earlier unit item: admission needs GF-75's world (i) separated from both (ii) and (iii) with weighting, method, capsule_state and sampled_volume recorded; a retained-core-only reading fails admission (§16.8 as now amended)
~~~

Item 6, new (in place):

~~~text
The equal-DSC and no-orthogonal-observation controls still give the IdentifiedSet [0, 1]; the planted fixture qualifies only the separating behaviour, and a live integrity claim needs independently eligible measured orthogonal evidence (§16.8)
~~~

Notes line: `D1P fix cc_f5: cod_v2 H6 (items 5 and 6 rewritten in place to the amended §16.8 rule)`.


### H7 · D1P-060 · A completed, adequately powered miss is `CriterionNotMet`

Applied to §16.9 and §50.2 as the Fix says. The same rule replaces the D1 residue in §56.6 row 30 and the pre-D1
`Indeterminate` in §16.9's own G-RUNG-62 gate row. `Indeterminate` is not a §54.0 rule 7 disposition, and both cells
state the no-separation outcome that the Fix corrects. KILL-RUNG-60's held-out transfer trigger is unchanged in every
location.

Plan §16.9, Gates bullet. Old:

~~~text
sealed synthetic pair, and on measured pairs under sealed tolerances, `Underpowered` (conclusion `Inconclusive`, per §54.0 rule 7; beads D1) when none separates; held-out
~~~

New:

~~~text
sealed synthetic pair, and on measured pairs under sealed tolerances, when none separates, `Unavailable` without eligible measured data, `Underpowered` when the evidence fails the preregistered adequacy check and `CriterionNotMet` for an eligible, adequately powered completed comparison, with conclusion `Inconclusive` unless a registered conclusion rule applies (per §54.0 rule 7; beads D1); held-out
~~~

Plan §50.2, G-RUNG-62†. Old:

~~~text
sealed before the holdout opens (§16.9), `Underpowered` (conclusion `Inconclusive`, never a pass; §54.0 rule 7; beads D1) when no eligible measured pair separates from the tack-by-modulus null (R5 review; R6 review);
~~~

New:

~~~text
sealed before the holdout opens (§16.9); when no measured pair separates from the tack-by-modulus null, the disposition is `Unavailable` without eligible data, `Underpowered` when the evidence fails the preregistered adequacy check and `CriterionNotMet` for an eligible, adequately powered completed comparison, never a pass, with conclusion `Inconclusive` unless a registered conclusion rule applies (§54.0 rule 7; beads D1) (R5 review; R6 review);
~~~

Plan §16.9 gate table, G-RUNG-62 (pre-D1 text). Old:

~~~text
(R6 review); if no eligible pair separates, the arm is `Indeterminate`, never a pass, and the lane claims no measured equal-G′ surface-state discrimination
~~~

New:

~~~text
(R6 review); if no pair separates, the arm is `Unavailable` without eligible data, `Underpowered` when the evidence fails the preregistered adequacy check, or `CriterionNotMet` for an eligible, adequately powered completed comparison (§54.0 rule 7; beads D1), never a pass, and the lane claims no measured equal-G′ surface-state discrimination
~~~

Plan §56.6 row 30 (Work cell). The H8 restoration is in the same span. Old:

~~~text
`fchem-rung-meso::debond` with the Kendall and JKR limits, the full-history energy balance and GF-74's passive interior work maximum with PD-420 failing (R6X review, S03), and the sealed synthetic equal-G′ contrast pair (M3), PROT-TACK-60 panel data and held-out transfer (M4), with the measured equal-G′ discrimination recorded `Indeterminate` if no eligible measured pair separates from the sealed modulus-only bound (§16.9; R5 review; R6 review);
~~~

New:

~~~text
`fchem-rung-meso::debond` with the Kendall and JKR limits, energy balance and nonnegative constitutive dissipation over each complete loading–dwell–detachment history and GF-74's passive interior work maximum with PD-420 failing (R6X review, S03), and the sealed synthetic equal-G′ contrast pair (M3), PROT-TACK-60 panel data and held-out transfer (M4), with the measured equal-G′ discrimination, if no measured pair separates from the sealed modulus-only bound, recorded `Unavailable` without eligible data, `Underpowered` when the evidence fails the preregistered adequacy check or `CriterionNotMet` for an eligible, adequately powered completed comparison (§16.9; §54.0 rule 7; beads D1; R5 review; R6 review);
~~~

| Clause (old, any of the four cells) | Survives as |
|---|---|
| "never a pass" | kept in §50.2 and §16.9's gate row; implied by the dispositions in the bullet and row 30 |
| `Underpowered` | kept, now only "when the evidence fails the preregistered adequacy check" |
| — (eligible data missing) | `Unavailable` (§54.0 rule 7: "no eligible data or host") |
| — (adequately powered completed miss) | `CriterionNotMet` (§54.0 rule 7's measured failure) |
| conclusion `Inconclusive` | kept as the default, "unless a registered conclusion rule applies" |
| "and the lane claims no measured equal-G′ surface-state discrimination" | unchanged |
| "sealed before the holdout opens (§16.9)", "held-out ... transfer", planted tack-by-modulus | unchanged |

The beads were already correct, with no change from this pass. cc_p7 read the working-tree plan and its R4 FW-30
entry records the new rule in FW-30.09 (step 4, three unit controls, the failure row, Done when, and a superseding
item), in FW-30.07 (the sealed adequacy check) and in FW-30.10/.11. The FW-30 epic's Work cell now carries row 30;
see M2.

### H8 · D1P-060 · G-RUNG-62 restores the per-history constitutive energy scope

Applied as the Fix says, with the same restoration in the §16.9 Gates bullet and in row 30 (above).

Plan §50.2, G-RUNG-62†. Old:

~~~text
| Kendall and JKR limits and full-history energy balance/nonnegative dissipation (PD-626 geometry-swapped pull-off or omitted-dwell/negative-dissipation mutant fails; beads D1);
~~~

New:

~~~text
| Kendall and JKR limits; energy balance and nonnegative constitutive dissipation over each complete loading–dwell–detachment history, each history checked on its own (PD-626 geometry-swapped pull-off or omitted-dwell/negative-dissipation mutant fails; beads D1);
~~~

Plan §16.9, Gates bullet. Old:

~~~text
- **Gates.** G-RUNG-62 (known limits, energy balance and nonnegative dissipation over the full history, monotonicity
~~~

New:

~~~text
- **Gates.** G-RUNG-62 (known limits, energy balance and nonnegative constitutive dissipation over each complete
  loading–dwell–detachment history, monotonicity
~~~

| Clause | Survives as |
|---|---|
| "Kendall and JKR limits" | unchanged |
| pre-D1 "energy balance and nonnegative constitutive dissipation over each complete loading–dwell–detachment history" | restored verbatim, plus "each history checked on its own" (no pooling) |
| PD-626 and both mutants | unchanged |
| monotonicity, GF-74, PD-420, v → 0 limit, synthetic pair, measured arm, held-out arms | unchanged (outside the span) |

The beads were already correct, with no change from this pass. cc_p7's R4 FW-30 entry records FW-30.03's
pooling-guard property ("each complete history checked alone, §50.2 as restored"), beside its separate omission and
negative-dissipation witnesses.

### H9 · cc_e1 Q#6 · The formulation-concept id comes from immutable root identity

Applied in BD-552.03 (lane 1) as the Fix says. The id is a domain-separated digest of the founding `FormulationId`.
Each re-encoding is an append-only lineage record with its own digest. A new unit test appends a second and a third
re-encoding and checks that nothing earlier changes, and a new item covers it. Exact recipe identities and refusal
paths are unchanged. §30.2 needs no edit: it already asks for a "stable `FormulationConceptId`".

#### BD-552.03 (`fc-bd-552-dak.3`)

Body, old (1):

~~~text
1. `FormulationConceptId`: a content-addressed id for the logical formulation, linking `FormulationId` versions [U:
   its hashed content beyond "links versions without rewriting history"; default: the first `FormulationId` of the
   lineage plus the chain of `EquivalenceMapping` records that re-encoded it].
~~~

Body, new (1):

~~~text
1. `FormulationConceptId`: a content-addressed id for the logical formulation, linking `FormulationId` versions [U:
   its hashed content beyond "links versions without rewriting history"; default: a domain-separated BLAKE3 digest of
   the lineage's founding `FormulationId` alone (domain tag `fchem-formulation-concept-v1`), fixed when the lineage is
   founded, so §30.2's "stable `FormulationConceptId`" never changes as re-encodings are appended (cod_v2 H9)].
   Each re-encoding is an append-only lineage record holding the concept id, the prior and new `FormulationId`s and
   the signed `EquivalenceMapping` that re-encoded it, with its own digest; appending a record never rewrites an
   earlier one or the concept id. Exact recipe identities and the refusal paths are unchanged.
~~~

Body, old (2):

~~~text
- A historical receipt verifies against its original `FormulationId` bytes after the link.
### Property and metamorphic
~~~

Body, new (2):

~~~text
- A historical receipt verifies against its original `FormulationId` bytes after the link.
- Appending a second and then a third legitimate re-encoding leaves the `FormulationConceptId`, every earlier lineage
  record's digest and every earlier receipt hash unchanged; a concept id computed over the mapping chain (the
  superseded default) changes on the append and fails this test.
### Property and metamorphic
~~~

Acceptance: 4 items before, 5 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 5, new (appended):

~~~text
Unit: FormulationConceptId is a domain-separated digest of the lineage's founding FormulationId alone; each re-encoding is an append-only lineage record with its own digest citing its signed EquivalenceMapping; appending a second and a third legitimate re-encoding leaves the concept id and every earlier lineage-record and receipt hash unchanged
~~~

Notes line: `D1P fix cc_f5: cod_v2 H9 (concept id from immutable root identity; append-only lineage)`.


### H10 · cc_e2 Q#58 · The refusal-emitter scan covers every production emit site

Applied in BD-141.06 (lane 2) as the Fix says. The scan covers every production emit site in every active workspace,
plus transcripts. The parser reads emit sites only, so registry definitions and alias-parser fixtures stay legal. A
new unit test plants an alias and an unknown code outside the claim path, and a new item covers it. The plants in
BD-141.07 and BD-141.08 are unchanged.

#### BD-141.06 (`fc-bd-141-r7lw.6`)

Body, old (1):

~~~text
1. Scan emitters (responses, receipts, logs) for `FCHEM-*` codes. Scan scope [U]: the plan says only "emitters".
   Default: every string literal and recorded transcript carrying an `FCHEM-*` token in the workspace's claim-path
   crates and in the checked-in transcripts.
~~~

Body, new (1):

~~~text
1. Scan emitters (responses, receipts, logs) for `FCHEM-*` codes. Scan scope [U]: the plan says only "emitters".
   Default (cod_v2 H10): every production refusal emit site in every active workspace (main, worker, MCP), claim path
   or not, including worker, transport and storage diagnostics, and every emitted or checked-in transcript, since
   §29.6 says "Responses, receipts and logs carry only the canonical code". The parser matches emit sites only (a
   refusal constructor, a response, receipt or log write, a transcript line), so the §29.6 registry definitions and
   the alias-parser fixtures stay legal.
~~~

Body, old (2):

~~~text
- **Honest:** an emitter writing a registered canonical code passes. The planted emitters are BD-141.07 and BD-141.08.
~~~

Body, new (2):

~~~text
- **Honest:** an emitter writing a registered canonical code passes. The planted emitters are BD-141.07 and BD-141.08.
- **Outside the claim path:** a planted worker, transport or storage diagnostic emitting an alias, and one emitting a
  code absent from both tables, each fail; the registry's own alias definitions and an alias-parser fixture pass.
~~~

Acceptance: 3 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 4, new (appended):

~~~text
The scan covers every production refusal emit site in every active workspace, claim path or not (worker, transport and storage diagnostics included), and every emitted transcript, matching emit sites only; a planted alias and a planted unknown code in an emitter outside the claim path each fail, while registry definitions and alias-parser fixtures pass (§29.6; cod_v2 H10)
~~~

Notes line: `D1P fix cc_f5: cod_v2 H10 (emitter scan covers every production emit site)`.


### M1 · D1P-013/014 · One typed, length-delimited byte encoding for both input hashes

Applied as the Fix says. §41.5 defines the encoding once, and the producing children (BD-004.02, BD-004.04) and the
recomputing child (BD-605.01) cite it. Each child gains the `a`/`bc` versus `ab`/`c` negative case. BD-605.01 also
cross-checks one clone digest and one crate digest against BD-004's lock values, so both paths compute one digest.
Path sets, file bytes, clean-clone checks, the `[dev-dependencies]` insensitivity and the source rules are unchanged.
BD-004's §56 row names the field and not its byte format, so its Done-when is unchanged.

Plan §41.5, the two lock-format comment lines. Old:

~~~text
deps_clone_blake3 = "<hex>"                 # BLAKE3 over sorted `git ls-files` relative paths + raw bytes of the `.deps/` clone (beads D1)
normal_build_inputs_blake3 = "<hex>"        # BLAKE3 over crates sorted by name: sorted `src/**` + `build.rs` paths/bytes and canonical TOML of `[dependencies]`/`[features]` (DR-X5-6; beads D1)
~~~

New:

~~~text
deps_clone_blake3 = "<hex>"                 # BLAKE3 over sorted `git ls-files` relative paths + raw bytes of the `.deps/` clone, in the hash input encoding below (beads D1)
normal_build_inputs_blake3 = "<hex>"        # BLAKE3 over crates sorted by name: sorted `src/**` + `build.rs` paths/bytes and canonical TOML of `[dependencies]`/`[features]`, in the hash input encoding below (DR-X5-6; beads D1)
~~~

Plan §41.5, after the lock-format block. Old:

~~~text
```

`fs-exec@main` bars fs-exec from the main graph only. `xtask check-stack-lock` checks every active workspace's
~~~

New:

~~~text
```

**Hash input encoding (DESIGN; beads D1).** `deps_clone_blake3` and `normal_build_inputs_blake3` each hash one byte
stream of typed, length-delimited records. A record is a one-byte type tag, the payload length as an unsigned 64-bit
little-endian integer, then the payload, so no two distinct inputs share a stream: path `a` with bytes `bc` and path
`ab` with bytes `c` serialize differently. The stream opens with a domain record (tag `0x00`, payload
`fchem-deps-clone-v1` or `fchem-normal-build-inputs-v1`). A file is a path record (tag `0x01`, the UTF-8 path relative
to the clone or crate root, `/`-separated) followed by a bytes record (tag `0x02`, the raw file bytes). Ordering is
byte-wise ascending on the UTF-8 encoding. `deps_clone_blake3` holds one file pair per `git ls-files` path in that
order. `normal_build_inputs_blake3` holds, per crate in package-name order, a crate record (tag `0x10`, the package
name), the file pairs of its `src/**` and `build.rs` paths in path order, then one TOML record (tag `0x11`) holding the
canonical TOML of its `[dependencies]` and `[features]`: inline, dotted and standard tables normalized to one standard
table form, keys sorted byte-wise at every level, arrays in their written order, strings as TOML basic strings, no
comments, and one fixed separator layout. The producer (BD-004) and every recomputing check (BD-020, BD-605) use this
one encoding; a test asserts the `a`/`bc` and `ab`/`c` inputs give different digests, and that both paths compute one
digest identically.

`fs-exec@main` bars fs-exec from the main graph only. `xtask check-stack-lock` checks every active workspace's
~~~

The encoding is deliberately the stricter choice: arrays stay in written order and nothing is merged, so any input
that could change a build changes the digest. Key order alone does not change it, which matches BD-605.01's existing
key-reordering test. After the write, one line of BD-004.04 was reflowed from 119 to 118 columns (the final text is
shown below).

#### BD-004.02 (`fc-bd-004-vhh.2`)

Body, old (1):

~~~text
   recorded command that BD-020 and BD-605 reuse. A clone that does not re-hash to its recorded `deps_clone_blake3`
   fails.
~~~

Body, new (1):

~~~text
   recorded command that BD-020 and BD-605 reuse. A clone that does not re-hash to its recorded `deps_clone_blake3`
   fails. The hashed byte stream is §41.5's hash input encoding (cod_v2 M1): a domain record
   (`fchem-deps-clone-v1`), then per `git ls-files` path in byte-wise ascending order a typed, length-delimited path
   record and bytes record, so path `a` with bytes `bc` and path `ab` with bytes `c` never share a stream.
~~~

Body, old (2):

~~~text
  real `.deps/` clone is never edited; BD-004.07 runs the planted version against the lock.
### End-to-end and logging
~~~

Body, new (2):

~~~text
  real `.deps/` clone is never edited; BD-004.07 runs the planted version against the lock.
- Encoding (§41.5): a scratch fixture holding one file `a` with bytes `bc`, and another holding one file `ab` with
  bytes `c`, hash to different digests under the recorded command.
### End-to-end and logging
~~~

Acceptance: 5 items before, 6 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 6, new (appended):

~~~text
Encoding (§41.5 hash input encoding; cod_v2 M1): deps_clone_blake3 hashes a fchem-deps-clone-v1 domain record, then typed length-delimited path and bytes records in byte-wise path order; the scratch a/bc versus ab/c fixtures give different digests
~~~

Notes line: `D1P fix cc_f5: cod_v2 M1 (§41.5 hash input encoding: typed length-delimited records)`.

#### BD-004.04 (`fc-bd-004-vhh.4`)

Body, old (1):

~~~text
   bytes and canonical TOML of `[dependencies]` and `[features]`. Commit the deterministic command with the evidence
   so BD-020 and BD-605 recompute the exact same digest.
~~~

Body, new (1):

~~~text
   bytes and canonical TOML of `[dependencies]` and `[features]`. Commit the deterministic command with the evidence
   so BD-020 and BD-605 recompute the exact same digest. The byte stream is §41.5's hash input encoding (cod_v2 M1):
   a domain record (`fchem-normal-build-inputs-v1`); per crate in package-name order a crate record, the typed,
   length-delimited path and bytes records of its `src/**` and `build.rs` files in byte-wise path order, then one
   canonical-TOML record (standard table form, keys sorted byte-wise, arrays in written order, no comments).
~~~

Body, old (2):

~~~text
- Coverage: exactly the fifteen consumed rows carry a value. FD-07, FD-13 and FD-14 carry none.
### End-to-end and logging
~~~

Body, new (2):

~~~text
- Coverage: exactly the fifteen consumed rows carry a value. FD-07, FD-13 and FD-14 carry none.
- Encoding (§41.5): in scratch crates, a `src/a` file with bytes `bc` and a `src/ab` file with bytes `c` give different
  digests; an inline-table and a standard-table spelling of the same `[dependencies]` entry give one digest.
### End-to-end and logging
~~~

Acceptance: 4 items before, 5 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 5, new (appended):

~~~text
Encoding (§41.5 hash input encoding; cod_v2 M1): normal_build_inputs_blake3 hashes a fchem-normal-build-inputs-v1 domain record, then per crate a crate record, typed length-delimited path and bytes records in byte-wise path order and one canonical-TOML record; the src/a+bc versus src/ab+c fixtures differ and inline versus standard table spellings agree
~~~

Notes line: `D1P fix cc_f5: cod_v2 M1 (§41.5 hash input encoding: typed length-delimited records)`.

#### BD-605.01 (`fc-bd-605-yne.1`)

Body, old (1):

~~~text
   `build.rs` paths/bytes and canonical TOML of `[dependencies]`/`[features]`, matching BD-004.04).
~~~

Body, new (1):

~~~text
   `build.rs` paths/bytes and canonical TOML of `[dependencies]`/`[features]`, matching BD-004.04). Both digests are
   computed in §41.5's hash input encoding (typed, length-delimited domain, crate, path, bytes and TOML records in
   byte-wise order; cod_v2 M1), the one encoding BD-004's producing command uses.
~~~

Body, old (2):

~~~text
- `normal_build_inputs_blake3`: reordering keys in `[dependencies]` or `[features]` produces an identical hash.
### Property and metamorphic
~~~

Body, new (2):

~~~text
- `normal_build_inputs_blake3`: reordering keys in `[dependencies]` or `[features]` produces an identical hash.
- Encoding (§41.5): a fixture with path `a` and bytes `bc` and one with path `ab` and bytes `c` give different
  digests, for both digests.
- Cross-check: one `.deps/` clone's `deps_clone_blake3` and one crate's `normal_build_inputs_blake3`, recomputed
  here, equal the values BD-004's recorded command wrote to `franken-stack.lock`.
### Property and metamorphic
~~~

Acceptance: 4 items before, 5 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 5, new (appended):

~~~text
Encoding (§41.5 hash input encoding; cod_v2 M1): both digests use the typed length-delimited records BD-004's command uses; the a/bc versus ab/c fixtures differ for both, and one clone's and one crate's recomputed digests equal BD-004's lock values
~~~

Notes line: `D1P fix cc_f5: cod_v2 M1 (§41.5 hash input encoding: typed length-delimited records)`.


### M2 · Forward-epic plan cells now equal their §56.6 rows

Applied by copying each differing cell from the live plan verbatim. A script compared every FW epic's `## Phase`,
`## Work (plan text)`, `## Work packages`, `## Opens on` and `## Closes on` with its §56.6 row (row k for FW-k, except
row 37 for FW-47 and rows 38–47 for FW-37–FW-46). FW-38's Opens-on cell was copied last, after cc_p7 logged FW-38
in `ROUND_4_cc_p7.md`. A final rerun of the comparison over all 49 epics finds no differing cell. The FW-25 heading
now matches its br title. The finding's extra conditions
for FW-01, FW-02, FW-04, FW-08, FW-10, FW-12, FW-16, FW-24, FW-25 and FW-26 are clauses of the copied rows, so the
epics now carry them verbatim. In FW-12's Decomposition, cc_p7 had already distinguished the M3 J-A-05 child from
the M5 forecast children (it now reads "FW-12.04–.07 check it first ..., while FW-12.02 (M3 J-A-05 ...) and FW-12.03
(KILL-DUR-02) run on either branch"). FW-14 and FW-19 are under H3 and H4, and FW-30's Work cell carries this pass's
H7/H8 row-30 edit.

Every copied Closes-on cell is the plan's amended cell, whose clause survival cod_v2 checked per D1P entry (its
"Register coverage" table). This pass adds no clause and drops none. The table below lists each epic's cells, old and
new.

#### FW-01 · Work (plan text)

Old:

~~~text
`fchem-rung-md` at united-atom scope (all-atom only if K2 granted entry), the G-RUNG-05 battery, the MD parts of CG3-09, CG4-02, CG5-05 and CGX-03 (CG3-09 and CG5-05 under their CGR-80 operating-characteristic envelopes with dispersed starting states; R3X review, EP-20); the probe folded in or frozen
~~~

New (§56.6 row, verbatim):

~~~text
`fchem-rung-md` at united-atom scope (all-atom only if K2 granted entry; FD-19 `fsci-fft` admitted before SPME builds), the core G-RUNG-05 battery (OpenMM parity planted defect PD-169, §17.1), the MD parts of CG3-09, CG4-02, CG5-05 and CGX-03 (CG3-09 and CG5-05 under their CGR-80 operating-characteristic envelopes with dispersed starting states; R3X review, EP-20); the probe folded in or frozen (row 36 adds CG2-60/61, CG3-60/61 and `SpatialCure`, and the 74-gate census closes jointly with row 36; beads D1)
~~~

#### FW-01 · Opens on

Old:

~~~text
BD-120 (BET-09 passed) opens the row; BD-174 sets its scope; if KILL-RUNG-04 fired, the row stays gated until a passing G-RUNG-07 re-run
~~~

New (§56.6 row, verbatim):

~~~text
BD-120 (BET-09 passed) opens the row; BD-174 sets its scope; if KILL-RUNG-04 fired, the row stays gated until a passing G-RUNG-07 re-run owned by WP-15
~~~

| Clause (old) | Survives as |
|---|---|
| BD-120 (BET-09 passed) opens the row | kept verbatim |
| BD-174 sets its scope | kept verbatim |
| if KILL-RUNG-04 fired, the row stays gated until a passing G-RUNG-07 re-run | kept verbatim within "if KILL-RUNG-04 fired, the row stays gated until a passing G-RUNG-07 re-run owned by WP-15" |

#### FW-01 · Closes on

Old:

~~~text
G-RUNG-05; all 74 tier gates live
~~~

New (§56.6 row, verbatim):

~~~text
Core G-RUNG-05; 74 tier gates live jointly with row 36
~~~

| Clause (old) | Survives as |
|---|---|
| G-RUNG-05 | kept verbatim within "Core G-RUNG-05" |
| all 74 tier gates live | kept, amended as "74 tier gates live jointly with row 36" |

#### FW-02 · Work (plan text)

Old:

~~~text
SR3 per-slot admission: W3 first, then W1; W2 a ≤ 2-pair advisory pilot
~~~

New (§56.6 row, verbatim):

~~~text
SR3 per-slot admission: W3 first, then W1; W2 a ≤ 2-pair advisory pilot (network-cell W2 opens only after row 36's graph-first builder passes; beads D1)
~~~

#### FW-02 · Opens on

Old:

~~~text
G-RUNG-05
~~~

New (§56.6 row, verbatim):

~~~text
G-RUNG-05 (and row 36's builder for network W2)
~~~

| Clause (old) | Survives as |
|---|---|
| G-RUNG-05 | kept verbatim within "G-RUNG-05 (and row 36's builder for network W2)" |

#### FW-04 · Work (plan text)

Old:

~~~text
Compression-set and coating mechanism discrimination journeys (J-A-04, J-B-05): the discrimination step only, since J-A-04's physical stage is M1 (BD-186) and its physical scoring or typed refusal M2 (BD-187)
~~~

New (§56.6 row, verbatim):

~~~text
Compression-set and coating mechanism discrimination journeys (J-A-04, J-B-05; ordinal hydrolysis claims from measured rates, §40.2, §54.5; row-4 refusal code `FCHEM-DUR-CHEMICAL-SET`; beads D1): the discrimination step only, since J-A-04's physical stage is M1 (BD-186) and its physical scoring or typed refusal M2 (BD-187)
~~~

#### FW-04 · Opens on

Old:

~~~text
Dry and humid aging data; exposure markers
~~~

New (§56.6 row, verbatim):

~~~text
Dry and humid aging data; exposure markers (minimum cohort and hypothesis signatures sealed before opening)
~~~

| Clause (old) | Survives as |
|---|---|
| Dry and humid aging data | kept verbatim |
| exposure markers | kept verbatim within "exposure markers (minimum cohort and hypothesis signatures sealed before opening)" |

#### FW-08 · Work (plan text)

Old:

~~~text
MVC-2 if OPEN-OWN-06 funds it; the lab round-trip kit on real coupons (a pilot: its 6–10 coupons cannot pass G-CLM-05, §34.3)
~~~

New (§56.6 row, verbatim):

~~~text
MVC-2 if OPEN-OWN-06 funds it (and G-WEDGE-03 row 3's L4 assimilation attempt on MVC-2); the lab round-trip kit on real coupons (a pilot: its 6–10 coupons cannot pass G-CLM-05, §34.3; ER-V or rate requests on MVC-2 coupons alone refuse `FCHEM-CLM-INSUFFICIENT-CLUSTERS`)
~~~

#### FW-08 · Closes on

Old:

~~~text
MVC-2 sealed by month 24
~~~

New (§56.6 row, verbatim):

~~~text
MVC-2 sealed by month 24, or unfunded `NoClaim`/`Unavailable` disposition recorded when OPEN-OWN-06's default governs (beads D1)
~~~

| Clause (old) | Survives as |
|---|---|
| MVC-2 sealed by month 24 | kept verbatim within "MVC-2 sealed by month 24, or unfunded `NoClaim`/`Unavailable` disposition recorded when OPEN-OWN-06's default governs (beads D1)" |

#### FW-10 · Work (plan text)

Old:

~~~text
The ER-V design registration (frame, blocks, success predicate, p₁, power; §10.5) sealed before any outcome access; eligible registered attempts run after acquisition or authorised archive release; K-PROMO after G-CLM-05, with the per-query claim binding (`ClaimAdmissionHandle` and claim digest, BD-050) and its L12 arm; the verification bundle, completed independently of ER-V
~~~

New (§56.6 row, verbatim):

~~~text
The ER-V design registration (frame, blocks, success predicate, p₁, power; §10.5) sealed before any outcome access; eligible registered attempts run after acquisition or authorised archive release; K-PROMO admission after G-CLM-05 (coordinated with §56.6 row 41 for live endpoint confirmation), with the per-query claim binding (`ClaimAdmissionHandle` and claim digest, BD-050) and its L12 arm; the verification bundle (exported via row 44's replay capsules when available), completed independently of ER-V; assembles the unified M4 exit record from rows 7, 11 and the §54.9 module verdicts (beads D1)
~~~

#### FW-10 · Closes on

Old:

~~~text
G-WEDGE-04 rows 1–4, row 4's no-ER-V fallback where needed
~~~

New (§56.6 row, verbatim):

~~~text
G-WEDGE-04 rows 1–4, row 4's no-ER-V fallback where needed; unified M4 exit record
~~~

| Clause (old) | Survives as |
|---|---|
| G-WEDGE-04 rows 1–4, row 4's no-ER-V fallback where needed | kept verbatim |
| — | added by the plan row: "unified M4 exit record" |

#### FW-12 · Phase

Old:

~~~text
M5
~~~

New (§56.6 row, verbatim):

~~~text
M5 (J-A-05 DUR1 measured at M3; KILL-DUR-02 by M4 exit under 24-month cap)
~~~

#### FW-12 · Work (plan text)

Old:

~~~text
Registered DUR2/DUR3 checkpoint forecasts, sealed before each checkpoint
~~~

New (§56.6 row, verbatim):

~~~text
J-A-05 cycling retention (`TASK-J-A-05-01`, measured DUR1 on fixed original composite mass at M3); registered DUR2/DUR3 checkpoint forecasts sealed before each checkpoint (M5); KILL-DUR-02 qualification attempt (beads D1)
~~~

#### FW-12 · Opens on

Old:

~~~text
BD-147 and cycling data for M3 DUR1 (`FW-12.02`); OPEN-OWN-08 sets 36 months for M5 forecasts (`FW-12.01/.04–.08`); KILL-DUR-02 recorded at the M4 exit if capped at 24 months (§56.6 row 12; beads D1 / D1P-006)
~~~

New (§56.6 row, verbatim):

~~~text
M3 measured J-A-05 opens on BD-147 and cycling data; M5 forecasts open when OPEN-OWN-08 sets 36 months (under the 24-month cap, KILL-DUR-02 is recorded `UNMEASURED-KILLED` at the M4 exit, §54.10)
~~~

| Clause (old) | Survives as |
|---|---|
| BD-147 and cycling data for M3 DUR1 (`FW-12.02`) | reworded by row 12: "M3 measured J-A-05 opens on BD-147 and cycling data" (FW-12.02 stays the M3 child in the Decomposition) |
| OPEN-OWN-08 sets 36 months for M5 forecasts (`FW-12.01/.04–.08`) | reworded by row 12: "M5 forecasts open when OPEN-OWN-08 sets 36 months" |
| KILL-DUR-02 recorded at the M4 exit if capped at 24 months (§56.6 row 12; beads D1 / D1P-006) | kept and made exact by row 12: "under the 24-month cap, KILL-DUR-02 is recorded `UNMEASURED-KILLED` at the M4 exit, §54.10" |

#### FW-12 · Closes on

Old:

~~~text
G-WEDGE-05 (OPEN-WEDGE-09 default)
~~~

New (§56.6 row, verbatim):

~~~text
G-WEDGE-05 (OPEN-WEDGE-09 default), or M4-exit cap disposition
~~~

| Clause (old) | Survives as |
|---|---|
| G-WEDGE-05 (OPEN-WEDGE-09 default) | kept verbatim within "G-WEDGE-05 (OPEN-WEDGE-09 default), or M4-exit cap disposition" |

#### FW-16 · Opens on

Old:

~~~text
BD-352; OPEN-RUNG-50 ruling
~~~

New (§56.6 row, verbatim):

~~~text
BD-352; OPEN-RUNG-50 ruling (upstream UA-50 route also requires an admitted worker on a BD-606-qualified host; 1-D local fallback stays worker-free; beads D1)
~~~

| Clause (old) | Survives as |
|---|---|
| BD-352 | kept verbatim |
| OPEN-RUNG-50 ruling | kept verbatim within "OPEN-RUNG-50 ruling (upstream UA-50 route also requires an admitted worker on a BD-606-qualified host" |
| — | added by the plan row: "1-D local fallback stays worker-free" |
| — | added by the plan row: "beads D1)" |

#### FW-16 · Closes on

Old:

~~~text
G-RUNG-50 coupled-transport arm; G-RUNG-51 moving-domain arm (PD-417 fails)
~~~

New (§56.6 row, verbatim):

~~~text
G-RUNG-50 coupled-transport arm; G-RUNG-51 moving-domain arm (PD-417 fails; moving-boundary mass balance closes to 1e-12 relative on computed fixtures)
~~~

| Clause (old) | Survives as |
|---|---|
| G-RUNG-50 coupled-transport arm | kept verbatim |
| G-RUNG-51 moving-domain arm (PD-417 fails) | kept, amended as "G-RUNG-51 moving-domain arm (PD-417 fails" |
| — | added by the plan row: "moving-boundary mass balance closes to 1e-12 relative on computed fixtures)" |

#### FW-25 · Closes on

Old:

~~~text
G-GYM-42 (M5 physical), G-CLM-40 (M5–M6), G-GYM-44 (M5), G-GYM-45 (M5–M6 physical; longitudinal arm M5 synthetic, M6 physical, BET-550); KILL-PORT-40
~~~

New (§56.6 row, verbatim):

~~~text
G-GYM-42 (M5 physical), G-CLM-40 (M5–M6), G-GYM-44 (M5), G-GYM-510 multi-task arm (X02/A09; beads D1), G-GYM-45 (M5–M6 physical; longitudinal arm M5 synthetic, M6 physical, BET-550); KILL-PORT-40
~~~

| Clause (old) | Survives as |
|---|---|
| G-GYM-42 (M5 physical), G-CLM-40 (M5–M6), G-GYM-44 (M5), G-GYM-45 (M5–M6 physical | kept, amended as "G-GYM-42 (M5 physical), G-CLM-40 (M5–M6), G-GYM-44 (M5), G-GYM-510 multi-task arm (X02/A09" |
| longitudinal arm M5 synthetic, M6 physical, BET-550) | kept verbatim |
| KILL-PORT-40 | kept verbatim |
| — | added by the plan row: "beads D1), G-GYM-45 (M5–M6 physical" |

#### FW-25 · heading

Old:

~~~text
# FW-25 M4–M6: A05 blinded physical challenges
~~~

New (§56.6 row, verbatim):

~~~text
# FW-25 M4–M6: A05/A06/A09/A10 physical & longitudinal challenges, franken_threed views, lane closure
~~~

#### FW-26 · Opens on

Old:

~~~text
BD-553; the SR3 row open (BD-120)
~~~

New (§56.6 row, verbatim):

~~~text
BD-553; `fchem-rung-md` (§56.6 row 1) or the live BD-402-passing probe engine (BD-120; gas-phase leg `Unavailable` if it exceeds RULE 1.1; beads D1)
~~~

| Clause (old) | Survives as |
|---|---|
| BD-553 | kept verbatim |
| the SR3 row open (BD-120) | reworded by row 26: "`fchem-rung-md` (§56.6 row 1) or the live BD-402-passing probe engine (BD-120; gas-phase leg `Unavailable` if it exceeds RULE 1.1; beads D1)"; BD-120 stays the opener of the probe-engine branch |

#### FW-24 · Opens on

Old:

~~~text
BD-309; the relevant lane entries
~~~

New (§56.6 row, verbatim):

~~~text
BD-309; the relevant lane entries; measured cards from MVC-1 or MVC-2 (§56.6 row 8; else flagship arms `Unavailable`)
~~~

| Clause (old) | Survives as |
|---|---|
| BD-309 | kept verbatim |
| the relevant lane entries | kept verbatim |
| — | added by the plan row: "measured cards from MVC-1 or MVC-2 (§56.6 row 8" |
| — | added by the plan row: "else flagship arms `Unavailable`)" |

#### FW-24 · Closes on

Old:

~~~text
G-GYM-40 (p) (KILL-GYM-40); G-GYM-43 (b); G-GYM-510 (KILL-GYM-510); G-GYM-511 (KILL-GYM-511); G-ID-40; G-RUNG-40 transfer arm; G-GYM-46; G-GYM-45 (synthetic; BET-180)
~~~

New (§56.6 row, verbatim):

~~~text
G-GYM-40 (p) (KILL-GYM-40); G-GYM-43 (b); G-GYM-510 (KILL-GYM-510); G-GYM-511 (KILL-GYM-511); G-ID-40; G-RUNG-40 transfer arm (scored by the M5 exit; KILL-RUNG-40's transfer arm decided there; beads D1); G-GYM-46; G-GYM-45 (synthetic; BET-180)
~~~

| Clause (old) | Survives as |
|---|---|
| G-GYM-40 (p) (KILL-GYM-40) | kept verbatim |
| G-GYM-43 (b) | kept verbatim |
| G-GYM-510 (KILL-GYM-510) | kept verbatim |
| G-GYM-511 (KILL-GYM-511) | kept verbatim |
| G-ID-40 | kept verbatim |
| G-RUNG-40 transfer arm | kept verbatim within "G-RUNG-40 transfer arm (scored by the M5 exit" |
| G-GYM-46 | kept verbatim |
| G-GYM-45 (synthetic | kept verbatim |
| BET-180) | kept verbatim |
| — | added by the plan row: "KILL-RUNG-40's transfer arm decided there" |
| — | added by the plan row: "beads D1)" |

#### FW-30 · Work (plan text)

Old:

~~~text
Normal-adhesion and debonding lane (R3X review, S14): `fchem-rung-meso::debond` with the Kendall and JKR limits, the full-history energy balance and GF-74's passive interior work maximum with PD-420 failing (R6X review, S03), and the sealed synthetic equal-G′ contrast pair (M3), PROT-TACK-60 panel data and held-out transfer (M4), with the measured equal-G′ discrimination recorded `Indeterminate` if no eligible measured pair separates from the sealed modulus-only bound (§16.9; R5 review; R6 review); UA-60 filed
~~~

New (§56.6 row, verbatim):

~~~text
Normal-adhesion and debonding lane (R3X review, S14): `fchem-rung-meso::debond` with the Kendall and JKR limits, energy balance and nonnegative constitutive dissipation over each complete loading–dwell–detachment history and GF-74's passive interior work maximum with PD-420 failing (R6X review, S03), and the sealed synthetic equal-G′ contrast pair (M3), PROT-TACK-60 panel data and held-out transfer (M4), with the measured equal-G′ discrimination, if no measured pair separates from the sealed modulus-only bound, recorded `Unavailable` without eligible data, `Underpowered` when the evidence fails the preregistered adequacy check or `CriterionNotMet` for an eligible, adequately powered completed comparison (§16.9; §54.0 rule 7; beads D1; R5 review; R6 review); UA-60 filed
~~~

#### FW-38 · Opens on

Old:

~~~text
The `diffusion_cell` row (BD-152); BD-175's §54.9 module table for the module record
~~~

New (§56.6 row, verbatim):

~~~text
The `diffusion_cell` kernel row (§56.6 row 3, after BD-152; beads D1); BD-175's §54.9 module table for the module record
~~~

| Clause (old) | Survives as |
|---|---|
| The `diffusion_cell` row (BD-152) | kept, amended as "The `diffusion_cell` kernel row (§56.6 row 3, after BD-152" |
| BD-175's §54.9 module table for the module record | kept verbatim |
| — | added by the plan row: "beads D1)" |


### M3 · D1P-046 · MVC-2's unfunded close records `NoClaim`/`Unavailable`

Applied. FW-08.08 step 3 already read `NoClaim`/`Unavailable` (cc_p7), and items 5 and 6 superseded items 1 and 2.
This pass rewrote items 1 and 2 in place. Item 1 now also requires zero wet-lab spend. Items 5 and 6 now carry the
Fix's two remaining clauses: the per-arm `NotApplicable` label stays distinct from the overall `Unavailable` corpus
disposition, and the funded seal, digest, expiry and gate controls survive. Step 3 states the per-arm distinction.

| Item 1 clause (old) | Survives as |
|---|---|
| "MVC-2 is sealed by month 24 with its digest verified and the G-DATA-96 and no-ER-V reruns green in both directions" | kept verbatim |
| "or the default branch is recorded with MVC-2 NotApplicable" | "§56.6 row 8's unfunded NoClaim/Unavailable disposition for MVC-2" (row 8) |
| "the Estimated ceiling and "no L4"" | kept, plus "zero wet-lab spend" (step 3) |
| "the M4 exit rows fed are recorded" | kept |

#### FW-08.08 (`fc-fw-08-av2u.8`)

Body, old (1):

~~~text
   spend zero and the Estimated ceiling (§34.6), and G-WEDGE-03 row 3's "no L4" (FW-08.06).
~~~

Body, new (1):

~~~text
   spend zero and the Estimated ceiling (§34.6), and G-WEDGE-03 row 3's "no L4" (FW-08.06). A per-arm `NotApplicable`
   label for an arm outside the selected branch stays distinct from this overall `Unavailable` corpus disposition
   (§54.0 rule 7; cod_v2 M3).
~~~

Acceptance: 6 items before, 6 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
MVC-2 is sealed by month 24 with its digest verified and the G-DATA-96 and no-ER-V reruns green in both directions, or the default branch is recorded with MVC-2 NotApplicable, the Estimated ceiling and "no L4"; the M4 exit rows fed are recorded
~~~

Item 1, new (in place):

~~~text
MVC-2 is sealed by month 24 with its digest verified and the G-DATA-96 and no-ER-V reruns green in both directions, or the default branch is recorded with §56.6 row 8's unfunded NoClaim/Unavailable disposition for MVC-2, zero wet-lab spend, the Estimated ceiling and "no L4"; the M4 exit rows fed are recorded (beads D1, D1P-046)
~~~

Item 2, old:

~~~text
Branch consistency: a sealed-corpus claim on the default branch, or CriterionMet for a NotApplicable MVC-2, fails
~~~

Item 2, new (in place):

~~~text
Branch consistency: a sealed-corpus claim on the default branch, or CriterionMet for an unfunded NoClaim/Unavailable MVC-2, fails
~~~

Item 5, old:

~~~text
Supersedes item 1 ("…or the default branch is recorded with MVC-2 NotApplicable…"): MVC-2 is sealed by month 24 with its digest verified and the G-DATA-96 and no-ER-V reruns green in both directions, or the default branch is recorded with §56.6 row 8's unfunded NoClaim/Unavailable disposition for MVC-2, the Estimated ceiling and "no L4"; the M4 exit rows fed are recorded (beads D1, D1P-046)
~~~

Item 5, new (in place):

~~~text
On the default branch a per-arm NotApplicable label for an arm outside the selected branch is kept distinct from the overall Unavailable MVC-2 corpus disposition, and nonzero wet-lab spend fails (§54.0 rule 7; §56.6 row 8)
~~~

Item 6, old:

~~~text
Supersedes item 2 ("…or CriterionMet for a NotApplicable MVC-2, fails"): a sealed-corpus claim on the default branch, or CriterionMet for an unfunded NoClaim/Unavailable MVC-2, fails
~~~

Item 6, new (in place):

~~~text
On the funded branch the seal, its digest, its expiry and the G-DATA-96 and no-ER-V gate controls are unchanged: each planted defect fails and each honest control passes (CGR-06)
~~~

Notes line: `D1P fix cc_f5: cod_v2 M3 (unfunded NoClaim/Unavailable; items 1, 2, 5, 6 rewritten in place)`.


### M4 · D1P-027 · The M1 kill collector cites BD-135.11 for KILL-WEDGE-11

Applied in BD-142.06 with the Fix's wording, plus one appended item. BD-135 is an ancestor (BD-142.06 Inputs). The
measured and unmeasured branches and the no-score diagnostic rule are unchanged.

#### BD-142.06 (`fc-bd-142-vjyv.6`)

Body, old (1):

~~~text
   - month 4: KILL-DATA-03 and KILL-WEDGE-09 (BD-124); months 4–6: KILL-WEDGE-11 (BD-130);
~~~

Body, new (1):

~~~text
   - month 4: KILL-DATA-03 and KILL-WEDGE-09 (BD-124); months 4–6: KILL-WEDGE-11, cite BD-135.11's scored or
     unscored F-E2 disposition by hash (BD-130 supplies the J-A-01 chain; §37.5 row 6, §56.4 BD-135; cod_v2 M4);
~~~

Acceptance: 3 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 4, new (appended):

~~~text
KILL-WEDGE-11 is recorded from BD-135.11's scored or unscored F-E2 disposition, cited by hash (BD-130 supplies the J-A-01 chain; §37.5 row 6); measured and unmeasured branches stay distinct
~~~

Notes line: `D1P fix cc_f5: cod_v2 M4 (KILL-WEDGE-11 cites BD-135.11, not BD-130)`.


### M5 · cc_d1 Q#11 · BD-035.03's summary events carry its own `bead`

Applied as the Fix says. The command evidence fields and D1P-012's conditional check-substrate clause (items 3 and 5)
are unchanged.

#### BD-035.03 (`fc-bd-035-vuc.3`)

Body, old (1):

~~~text
- One log per command: invocation, rch worker, closing revision (40-hex), exit code, wall time and output, plus a
  summary line per rule 2 criterion with the evidence that satisfies it and a pass or fail.
~~~

Body, new (1):

~~~text
- One log per command: invocation, rch worker, closing revision (40-hex), exit code, wall time and output, plus a
  summary line per rule 2 criterion with the evidence that satisfies it and a pass or fail.
- Each summary line is a §56.0 JSON-lines event with every field: `ts`, `run`, `bead` = `"BD-035.03"`, `journey` =
  `null`, `stage` = `"rule2/<criterion>"` naming the rule 2 criterion (a)–(e), `crate`, `git_rev`, `inputs` (the
  check-log digests), `outcome`, `refusal`, `colour`, `grants`, `policy`, `budget` and `elapsed_ms`. A check reads the
  summary log and fails unless every event's `bead` is literally `BD-035.03`, never the parent (cod_v2 M5).
~~~

Acceptance: 5 items before, 6 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 6, new (appended):

~~~text
Each rule 2 summary line is a §56.0 JSON-lines event with bead = BD-035.03 (checked literally, never the parent), journey null and a stage naming its criterion; the command evidence fields and the conditional check-substrate clause are unchanged
~~~

Notes line: `D1P fix cc_f5: cod_v2 M5 (summary events carry bead = BD-035.03)`.


### M6 · D1P-059 · PROT-DSC-60's minima reach §16.8 and the acquisition child

Applied. The stale quote in FW-29.01 was §16.8's own Data sentence, which D1P-059 left at "at least two size
fractions". The plan edit carries §23.3's minima into §16.8, so both plan locations agree and FW-29.01 can quote
§16.8 as it stands.

Plan §16.8, Data sentence. Old:

~~~text
series and the PROT-DSC-60 panel (several hold temperatures × at least two size fractions × repeated cycles; key
`recharge_latent_fraction`).
~~~

New:

~~~text
series and the PROT-DSC-60 panel (≥ 3 hold temperatures × ≥ 3 capsule size fractions, ≥ 2 fitted after holding one
out, × ≥ 5 cycles at a fixed remelt, with one size fraction and one hold protocol held out, §23.3; beads D1; key
`recharge_latent_fraction`).
~~~

| Clause (old) | Survives as |
|---|---|
| "several hold temperatures" | "≥ 3 hold temperatures" (§23.3) |
| "at least two size fractions" | "≥ 3 capsule size fractions, ≥ 2 fitted after holding one out" (§23.3) |
| "repeated cycles" | "≥ 5 cycles at a fixed remelt" (§23.3) |
| key `recharge_latent_fraction` | unchanged |
| — | "one size fraction and one hold protocol held out" (§23.3) |

In FW-29.01, item 1 is rewritten in place with the explicit minima and the non-conforming record. Item 5 (formerly
"Supersedes item 1's panel shape") now carries the planted two-fraction panel, which stays ineligible with one fitted
fraction, and the sealed holdouts. A new unit test covers the same case. The two-specimen-mass sub-panel, the
induction-time distributions and the other axis checks are unchanged.

#### FW-29.01 (`fc-fw-29-02be.1`)

Body, old (1):

~~~text
series and the PROT-DSC-60 panel (several hold temperatures × at least two size fractions × repeated cycles; key
`recharge_latent_fraction`)." §38.6
~~~

Body, new (1):

~~~text
series and the PROT-DSC-60 panel (≥ 3 hold temperatures × ≥ 3 capsule size fractions, ≥ 2 fitted after holding one
out, × ≥ 5 cycles at a fixed remelt, with one size fraction and one hold protocol held out, §23.3; beads D1; key
`recharge_latent_fraction`)." §38.6
~~~

Body, old (2):

~~~text
protocol held out". §16.8's "at least two size fractions" above predates that edit; the §23.3 counts govern here
(fail-closed; proposed for §16.8).
~~~

Body, new (2):

~~~text
protocol held out". §16.8 now carries the same counts (cod_v2 M6).
~~~

Body, old (3):

~~~text
- A record whose `recharge_latent_fraction` lies outside [0, 1] is refused at ingest.
### Property and metamorphic
~~~

Body, new (3):

~~~text
- A record whose `recharge_latent_fraction` lies outside [0, 1] is refused at ingest.
- A planted panel with only two size fractions is ingested non-conforming, naming the missed count, and stays
  ineligible for FW-29.04 with one fitted fraction; a conforming three-fraction panel is eligible (honest control).
### Property and metamorphic
~~~

Acceptance: 5 items before, 5 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
PROT-DSC-60 panel (hold temperatures × declared size fractions × repeated cycles, induction-time distributions, N-cycle series) and the two-specimen-mass sub-panel ingested with every axis; held-out size fraction and hold protocol sealed before any fit; or dated absence record; one JSON line per record; through rch under RULE 1.1
~~~

Item 1, new (in place):

~~~text
PROT-DSC-60 panel (≥ 3 hold temperatures × ≥ 3 capsule size fractions, ≥ 2 fitted after holding one out, × ≥ 5 cycles at a fixed remelt, §23.3, or its non-conforming record naming the count it misses; induction-time distributions, N-cycle series) and the two-specimen-mass sub-panel ingested with every axis; held-out size fraction and hold protocol sealed before any fit; or dated absence record; one JSON line per record; through rch under RULE 1.1
~~~

Item 5, old:

~~~text
Supersedes item 1's panel shape: the panel meets §23.3's PROT-DSC-60 counts (≥ 3 hold temperatures × ≥ 3 capsule size fractions, ≥ 2 fitted after holding one out, × ≥ 5 cycles at a fixed remelt; D1P-059), or is ingested and recorded non-conforming with the count it misses
~~~

Item 5, new (in place):

~~~text
A planted two-size-fraction panel is ingested non-conforming and stays ineligible for FW-29.04 with one fitted fraction; the held-out size fraction and hold protocol are sealed before any fit (§23.3 PROT-DSC-60; D1P-059)
~~~

Notes line: `D1P fix cc_f5: cod_v2 M6 (§23.3 PROT-DSC-60 minima quoted; items 1 and 5 rewritten in place)`.


### M7 · D1P-058 · FW-24's M4 hand-off does not wait on the M5 transfer record

Already applied by cc_p7 before FW-24 was released. Its R4 entry splits FW-24.13's D1P-058 bullet into a transfer
bullet (the amended Closes-on quote and the cap record) and a flagship-arm bullet. It also adds close-out property
checks, a Done when, and "a superseding +1 item for interim vs final (cod_v2 M7: M4 hand-off no longer waits on the
M5 record)". FW-24.10 carries "an M4 interim never-PASS disposition plus the M5 final". This pass changed only the
FW-24 epic's Opens-on and Closes-on cells (M2).

### M8 · cc_f1 Q#42 · The KILL-RUNG-41 deadline record is exempt from the opening rule

Applied with the Fix's second form: FW-20 stays the producer, and FW-20.06 is exempt from the epic's opening rule,
together with the minimal "not opened" and "G-RUNG-42 not run" records along its chain. In br the epic waits only
for BD-180 and BD-308, which close by the M2 exit, so the graph puts no extra wait on the month-18 record; the wait
was the textual opening rule alone. A new test and a rewritten item 4 cover the unopened row without the comparison.
Item 1 is rewritten in place to the four §54.0 rule 7 unmeasured dispositions, which item 4 had superseded. The
sealed comparison and the measured/unmeasured distinction are unchanged.

| Item 1 clause (old) | Survives as |
|---|---|
| "At month 18 KILL-RUNG-41 is recorded with exactly one disposition (CriterionMet, MEASURED-MISS, or UNMEASURED-KILLED with Unavailable, AwaitingAcquisition or Underpowered)" | kept; the unmeasured list is the full four (OperationallyBlocked added), "never Pending, NotApplicable or Superseded" (the old item 4) |
| scientific conclusion, portfolio action, fallback | unchanged |

#### FW-20 (`fc-fw-20-d3hr`)

Body, old (1):

~~~text
included; FW-20.05 runs G-RUNG-42's sealed comparison; FW-20.06 records KILL-RUNG-41 at month 18 whether or not the
row opened; FW-20.07 closes out. The children inherit BD-180 and BD-308 through the epic.
~~~

Body, new (1):

~~~text
included; FW-20.05 runs G-RUNG-42's sealed comparison; FW-20.06 records KILL-RUNG-41 at month 18 whether or not the
row opened; FW-20.07 closes out. The children inherit BD-180 and BD-308 through the epic. FW-20.06 is exempt from the
opening rule above, as are the minimal "not opened" and "G-RUNG-42 not run" records FW-20.01–FW-20.05 write when the
row never opens: the deadline record never waits for the comparison itself (§51.0; cod_v2 M8).
~~~

Notes line: `D1P fix cc_f5: cod_v2 M8 (KILL-RUNG-41 deadline record exempt from the opening rule)`.

#### FW-20.06 (`fc-fw-20-d3hr.6`)

Body, old (1):

~~~text
- No opening precondition: this record is written at month 18 whether or not the row opened (§51.0).
~~~

Body, new (1):

~~~text
- No opening precondition: this record is written at month 18 whether or not the row opened (§51.0). It is exempt
  from the epic's opening rule, and when the row never opened it consumes only FW-20.05's minimal "G-RUNG-42 not run"
  or `Unavailable` record, never the comparison (cod_v2 M8).
~~~

Body, old (2):

~~~text
- A planted index that relabels `UNMEASURED-KILLED` as `MEASURED-MISS` fails.
### End-to-end and logging
~~~

Body, new (2):

~~~text
- A planted index that relabels `UNMEASURED-KILLED` as `MEASURED-MISS` fails.
- Unopened row: with no measured interface-resistance card and only FW-20.05's "not run" record, the month-18
  record is `UNMEASURED-KILLED` (`Unavailable`), conclusion `Inconclusive`, with the fallback action, and is written
  without the comparison having run.
### End-to-end and logging
~~~

Acceptance: 4 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
At month 18 KILL-RUNG-41 is recorded with exactly one disposition (CriterionMet, MEASURED-MISS, or UNMEASURED-KILLED with Unavailable, AwaitingAcquisition or Underpowered), its scientific conclusion (Inconclusive by default) and its portfolio action; on a miss or unmeasured kill the fallback ships (architecture actions exploratory at NoClaim/Prior; the uniform coupon stays the scored design)
~~~

Item 1, new (in place):

~~~text
At month 18 KILL-RUNG-41 is recorded with exactly one disposition (CriterionMet, MEASURED-MISS, or UNMEASURED-KILLED with exactly one of Underpowered, Unavailable, AwaitingAcquisition or OperationallyBlocked, never Pending, NotApplicable or Superseded), its scientific conclusion (Inconclusive by default) and its portfolio action; on a miss or unmeasured kill the fallback ships (architecture actions exploratory at NoClaim/Prior; the uniform coupon stays the scored design)
~~~

Item 4, old:

~~~text
Supersedes item 1's list of unmeasured dispositions: UNMEASURED-KILLED records exactly one of the four §54.0 rule 7 dispositions Underpowered, Unavailable, AwaitingAcquisition or OperationallyBlocked, never Pending, NotApplicable or Superseded
~~~

Item 4, new (in place):

~~~text
The record is written at month 18 whether or not the row opened, exempt from the epic's opening rule: with the row unopened and only FW-20.05's "not run" record it is UNMEASURED-KILLED (Unavailable), conclusion Inconclusive, with the fallback action, without the comparison having run; the sealed comparison and the measured/unmeasured distinction are unchanged
~~~

Notes line: `D1P fix cc_f5: cod_v2 M8 (KILL-RUNG-41 deadline record exempt from the opening rule)`.


### L1 · D1P-025/064 · Bead titles match the operative text

Applied as the Fix says. All 14 children are in lane 2 (agy_p2 PASS). Each br title changed with `br update --title`
(guarded by `--if-unchanged`). In each parent container, the Decomposition table row carrying the title changed
with it: exact old row prefix `| <ref> | <old title> |`, new `| <ref> | <new title> |`. The container's Done-when
and acceptance are untouched. Each child body's own `# ` heading already differed from its br title and does not
carry the old suffix, so it was left unchanged. Issue refs and operative acceptance items are unchanged.

| Child | Old title (after the ref) | New title (after the ref) |
|---|---|---|
| BD-121.07 | Write the G-DATA-14 fixture-set record: 100 % caught, honest controls clean, ledger when BD-084 closes | Write the G-DATA-14 fixture-set record: 100 % caught, honest controls clean, BD-142 ledger ingestion |
| BD-122.08 | Write the G-DATA-03 audit record and KILL-DATA-01 status, the ledger entry when BD-084 closes | Write the G-DATA-03 audit record and KILL-DATA-01 status, BD-142 ledger ingestion |
| BD-125.11 | Write the G-DATA-09 gate_evidence record with the manifest hash and seal, ledger when BD-084 closes | Write the G-DATA-09 gate_evidence record with the manifest hash and seal, BD-142 ledger ingestion |
| BD-126.08 | Write the gate_evidence records for G-ID-03, G-DATA-13 and G-ID-04's lint arm, ledger when BD-084 closes | Write the gate_evidence records for G-ID-03, G-DATA-13 and G-ID-04's lint arm, BD-142 ledger ingestion |
| BD-127.10 | Write the G-DATA-16 and G-DATA-05 gate_evidence records, ledger when BD-084 closes | Write the G-DATA-16 and G-DATA-05 gate_evidence records, BD-142 ledger ingestion |
| BD-128.10 | Write the G-DATA-12 gate_evidence record: fixtures (i)–(iv) and arms (b)–(d), ledger when BD-084 closes | Write the G-DATA-12 gate_evidence record: fixtures (i)–(iv) and arms (b)–(d), BD-142 ledger ingestion |
| BD-141.01 | Read the §29.6 tables into the `xtask` generator: 243 canonical codes, 6 named and 32 numeric aliases | Read the §29.6 tables into the `xtask` generator: 244 canonical codes, 6 named and 32 numeric aliases |
| BD-452.11 | Write the G-CLM-73 gate record: every arm in both directions, ADR-073 cited, ledger when BD-084 closes | Write the G-CLM-73 gate record: every arm in both directions, ADR-073 cited, BD-142 ledger ingestion |
| BD-453.07 | Write the G-ID-04 gate_evidence record: the scope arms with BD-126's lint arm, ledger when BD-084 closes | Write the G-ID-04 gate_evidence record: the scope arms with BD-126's lint arm, BD-142 ledger ingestion |
| BD-454.09 | Write the G-ID-70 gate_evidence record: every arm both ways, ledger when BD-084 closes | Write the G-ID-70 gate_evidence record: every arm both ways, BD-142 ledger ingestion |
| BD-556.08 | Write the G-DATA-92 gate_evidence record: every arm both ways, ledger when BD-084 closes | Write the G-DATA-92 gate_evidence record: every arm both ways, BD-142 ledger ingestion |
| BD-557.09 | Write the G-DATA-02 amended-arm and G-DATA-97 gate_evidence records, ledger when BD-084 closes | Write the G-DATA-02 amended-arm and G-DATA-97 gate_evidence records, BD-142 ledger ingestion |
| BD-559.08 | Write the G-DATA-98 gate_evidence record: arms (a)–(c) both ways, ledger when BD-084 closes | Write the G-DATA-98 gate_evidence record: arms (a)–(c) both ways, BD-142 ledger ingestion |
| BD-560.09 | Write the G-DATA-99 gate_evidence record: all four arms both ways, ledger when BD-084 closes | Write the G-DATA-99 gate_evidence record: all four arms both ways, BD-142 ledger ingestion |


### L2 · D1P-004 · The two ID refusal children cite §29.6's raising conditions

Applied as the Fix says, in BD-454.04 and BD-454.05 (lane 2). Their design steps already implement those
conditions, and their typed refusal and no-pooling tests are unchanged.

#### BD-454.04 (`fc-bd-454-fmvl.4`)

Body, old (1):

~~~text
The plan catalogues `FCHEM-ID-SOURCE-AMBIGUOUS` (§7.6 L1495, §29.6 L6414, App. K) and names no operation that raises
it. The raising point below is the lead's fail-closed choice in the COVERAGE_CLOSURE row, not a plan rule, and this
child adds no other. The D1 proposal on codes catalogued but never raised (`planning/beads/D1_LEAD_RULINGS.md`)
stands; if the plan later names a raising point, that point governs.
~~~

Body, new (1):

~~~text
The plan catalogues `FCHEM-ID-SOURCE-AMBIGUOUS` (§7.6 L1495, §29.6, App. K), and §29.6 names its raising condition
(beads D1, D1P-004): "`fchem-registry`: multiple eligible cards match a query with no registered disambiguating
selector, §8.1; BD-454". The raising point below implements that condition and this child adds no other.
~~~

Notes line: `D1P fix cc_f5: cod_v2 L2 (Purpose cites §29.6 raising condition)`.

#### BD-454.05 (`fc-bd-454-fmvl.5`)

Body, old (1):

~~~text
The plan catalogues `FCHEM-ID-JOINT-SUPPORT` (§7.6 L1495, §29.6 L6414, App. K) and names no operation that raises it.
The raising point below is the lead's fail-closed choice in the COVERAGE_CLOSURE row, not a plan rule, and this child
adds no other. The D1 proposal on codes catalogued but never raised (`planning/beads/D1_LEAD_RULINGS.md`) stands; if
the plan later names a raising point, that point governs.
~~~

Body, new (1):

~~~text
The plan catalogues `FCHEM-ID-JOINT-SUPPORT` (§7.6 L1495, §29.6, App. K), and §29.6 names its raising condition
(beads D1, D1P-004): "`fchem-registry`: a comparison or model call requiring joint axis support where only disjoint
marginal supports exist, §8.1; BD-454". The raising point below implements that condition and this child adds no
other.
~~~

Notes line: `D1P fix cc_f5: cod_v2 L2 (Purpose cites §29.6 raising condition)`.


### L3 · Integration log §5 · Summary entries labelled as summaries

Applied in the fail-closed form this pass can make. Only the plan, br and this log may be edited here, so
`D1_PROPOSALS_INTEGRATION_agy_i1.md` itself is unchanged. The label is recorded in this log:

- In `D1_PROPOSALS_INTEGRATION_agy_i1.md` §5 ("Exact Old and New `br` Issue Changes (All 191 Operations)"), BR Op 014
  and every block marked `description+acceptance` with a single paraphrased new block are **summaries**, not exact
  edits. Two examples: BR Op 014's new block (`§41.5 deps_clone_blake3 = BLAKE3 over sorted git ls-files relative paths +
  raw bytes (D1P-013)`) is not BD-004.02's literal text, which starts "Per §41.5 (beads D1, D1P-013), the lock field
  is `deps_clone_blake3` and is defined as the"; and the §50.0 blocks show one paraphrase for two fields.
- The literal old and new field text for every operation can be recovered from git. cc_p7's R4 log records that the
  integration's forward-child edits were already in br at the round-3 commit `19b4b02`, and its plan edits are in
  commit `0cda2d5`. So a field's literal old text is `.beads/issues.jsonl` at the commit before the one that first
  shows the change, and its new text is the JSONL at that commit, read by issue id and field.
- cod_v2's own replay used live `br show --json` and tracked JSONL in the same way, and found the operative clauses
  correct (cod_v2, Verdict).

### L4 · D1P-052 · FW-17.03 quotes §23.5's finite-strain-owner condition

Already applied by cc_p7 before FW-17 was released. FW-17.03's Purpose now quotes §23.5's row ("GF-57 (the
finite-strain owner recovers GF-03 as strain → 0; PD-624 finite-strain provider failing the small-strain GF-03 limit
fails; beads D1) runs when a finite-strain owner (UA-51) exists (a protocol surrogate serves only its own fixed
strain and never runs GF-57; §56.6)") and §50.2's "protocol surrogates never run GF-57". The obsolete "runs when UA-51
or a surrogate exists" is gone (JSONL search: no match). The surrogate holdout PD-223 and PD-624 remain. No change
from this pass.

## cod_v2b findings handed to this pass

cod_f2's file ended with `PASS D1P FIX cod_f2 DONE` before any of these were applied. Its "Handed to cc_f5" section
lists 26 findings (numbered as in cod_v2b): 1, 2, 3, 4, 5, 6, 8, 10, 11, 12, 15, 16, 18, 21, 23, 25, 26, 27, 28, 33,
34, 35, 36, 37, 40 and 42. All 26 are applied below. No fix was found wrong against the plan. Each family was held
for this pass: lane 1 by agy_p3 (`ROUND_6_agy_p3.md`) and lane 2 by cod_p3 (`ROUND_6_cod_p3.md`), each taking the
families named by cod_v2 or cod_v2b only after this file's PASS line, lane 3 and the pilots by cc_p8 on the same
terms, and the forward epics after cc_p7 logged them (all 49 are in `ROUND_4_cc_p7.md`, committed as `3f46a99`).

Three residue fixes apply a handed finding's correction to the same defect in a sibling the finding did not name,
in the fail-closed direction:

- #11 → BD-066.08 and BD-067.09. Both use BD-065.07's landing-merge wording, and §37.5 row 7 names J-B-02 (BD-066)
  itself.
- #37 → FW-34.03 and FW-34.07. Both read "unset = miss".

A sweep of the live JSONL for each replaced default found no other occurrence; the matches it did find were checked
and left unchanged:

- "unreadable record selects …" in BD-132.02, BD-186.02, BD-403.09 and BD-404.09 picks a refusing or shelved form,
  and counts nothing toward an exit, so it is not #18's defect.
- BD-122.01's late-edit audit-input refusal is the internal audit check, for which cod_v2b #21 says a non-zero
  status suffices.

### #1 · BD-130.07 · The recharge test asserts the exact typed refusal

The test now asserts `Refused(FCHEM-PROT-SUPERCOOL-UNMODELLED)` exactly on every admitted and unadmitted fixture.
A planted different typed refusal fails it, and so does `Evaluated`. The lead's Q-08 default (refuse in every form)
is unchanged.

#### BD-130.07 (`fc-bd-130-zkt7.7`)

Body, old (1):

~~~text
   the worker. The test accepts no other outcome than a refusal, and never `Evaluated`. The lead accepted this
   default (`planning/beads/D1_LEAD_RULINGS.md`, cc_d2 Q-08), and it governs.
~~~

Body, new (1):

~~~text
   the worker. The test asserts exactly `Refused(FCHEM-PROT-SUPERCOOL-UNMODELLED)` on every admitted and unadmitted
   fixture: any other typed refusal fails it, and so does `Evaluated` (cod_v2b #1). The lead accepted this default
   (`planning/beads/D1_LEAD_RULINGS.md`, cc_d2 Q-08), and it governs.
~~~

Body, old (2):

~~~text
  a recharge score before J-A-02.
### End-to-end and logging
~~~

Body, new (2):

~~~text
  a recharge score before J-A-02.
- Exact code: a planted stage that returns a different typed refusal (for example `FCHEM-WK-NOT-ADMITTED`) in place
  of `FCHEM-PROT-SUPERCOOL-UNMODELLED` fails the test, in the admitted and in every unadmitted form.
### End-to-end and logging
~~~

Acceptance: 3 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 4, new (appended):

~~~text
Exact code: the test asserts Refused(FCHEM-PROT-SUPERCOOL-UNMODELLED) on every admitted and unadmitted fixture, refusal before any law and no worker call; a planted different typed refusal fails it, as does Evaluated (§38.8 stage 8)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #1 (exact refusal code asserted in every form)`.


### #2 · BD-048.05 · Rung-output discovery is exhaustive at the output boundary

Discovery enumerates every type a rung crate returns from a public output or slot-registration entry point, without
relying on the marker. An unmarked boundary type is planted, and it fails. The every-merge blocker and the
empty-workspace control stay.

#### BD-048.05 (`fc-bd-048-cl2.5`)

Body, old (1):

~~~text
   stated [U; default: types implementing the rung-output marker the first rung bead defines; before any rung exists
   the set is empty and the honest run passes trivially, so the planted arm supplies one].
~~~

Body, new (1):

~~~text
   stated [U; default (cod_v2b #2): discovery starts at the exhaustive rung output boundary, every type a rung crate
   returns from a public output or slot-registration entry point, enumerated independently of the rung-output marker
   the first rung bead defines; a boundary type without the marker fails, and every marked or boundary type must map
   to a `SlotSpec`. Before any rung exists the set is empty and the honest run passes trivially, so the planted arms
   supply the cases].
~~~

Body, old (2):

~~~text
2. Planted (must fail): a planted orphan rung output type with no `SlotSpec`; a consumer id that does not resolve.
~~~

Body, new (2):

~~~text
2. Planted (must fail): a planted orphan rung output type with no `SlotSpec`; a consumer id that does not resolve;
   an unmarked rung output type returned from a rung entry point (it escapes a marker-only scan).
~~~

Acceptance: 4 items before, 5 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 5, new (appended):

~~~text
Discovery is exhaustive at the rung output boundary (every type returned from a rung output or slot-registration entry point, enumerated independently of the marker): a planted unmarked output type fails beside the orphan type and the unresolved consumer; the every-merge blocker and the empty-workspace control stay (G-RUNG-09, §12.7)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #2 (exhaustive rung output boundary; unmarked output planted)`.


### #3 · BD-054.09 and BD-052.04 · The seal command itself requires a bound green licence check

The `fchem-pack seal` entry point refuses to write a seal unless a green `check-corpus-licenses` receipt is bound to
the identical input digests, or the check runs first on those inputs. The CI wrapper stays. BD-052.04, which owns the
command, cites the guard. Its descendant BD-054.09 implements it, and no edge changed.

#### BD-054.09 (`fc-bd-054-d78.9`)

Body, old (1):

~~~text
1. CI jobs: on any change under `data/`; on every merge; and as the step before every `fchem-pack seal` [U: how the
   seal is gated; default the seal is run only from an `xtask` CI step that runs the check first and refuses to seal
   on a non-zero exit].
~~~

Body, new (1):

~~~text
1. CI jobs: on any change under `data/`; on every merge; and as the step before every `fchem-pack seal` [U: how the
   seal is gated; default (cod_v2b #3): the `fchem-pack seal` command itself (BD-052.04's entry point) refuses to
   write any seal unless a green `check-corpus-licenses` receipt is bound to the identical input digests it is about
   to seal, which it verifies at the entry point, or it runs the check on those inputs first; the `xtask` CI step
   that runs the check before sealing stays as the wrapper]. §33.6 requires the check "before every `fchem-pack
   seal`", so a seal written outside the wrapper is guarded too. On its first run this child re-verifies any seal
   already committed against a bound green receipt.
~~~

Body, old (2):

~~~text
- Finding-to-kill mapping: each of checks (2), (3), (4) maps to KILL-WEDGE-04; the detector to KILL-DATA-05.
### Property and metamorphic
~~~

Body, new (2):

~~~text
- Finding-to-kill mapping: each of checks (2), (3), (4) maps to KILL-WEDGE-04; the detector to KILL-DATA-05.
- Seal guard: a direct `fchem-pack seal` run outside the CI wrapper with no valid check receipt, and a run whose corpus
  changed after a green check (receipt digests no longer match the inputs), each refuse and write no seal; a run with
  a green receipt bound to the identical inputs seals (honest control).
### Property and metamorphic
~~~

Acceptance: 4 items before, 5 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 5, new (appended):

~~~text
The fchem-pack seal entry point itself enforces the check: it seals only with a green check-corpus-licenses receipt bound to the identical input digests (or after running the check on them); a direct invocation outside the wrapper without a valid check and a corpus changed after a green check each write no seal; the merge and data-path triggers stay (§33.6)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #3 (the seal entry point itself requires a bound green check)`.

#### BD-052.04 (`fc-bd-052-68v.4`)

Body, old (1):

~~~text
- A one-byte tamper in any pack and a re-tier each change the seal (Done-when); a covariance-only change changes the
  composite digest and the seal. Untouched corpus reproduces its seal.
~~~

Body, new (1):

~~~text
- A one-byte tamper in any pack and a re-tier each change the seal (Done-when); a covariance-only change changes the
  composite digest and the seal. Untouched corpus reproduces its seal.
- Entry-point guard (§33.6 "before every `fchem-pack seal`"): BD-054.09, a descendant, makes this command refuse to
  seal without a green licence check bound to the identical inputs; this child's tests seal fixture corpora.
~~~

Notes line: `D1P fix cc_f5: cod_v2b #3 (the seal entry point itself requires a bound green check)`.


### #4, #5, #6 · BD-550.03, BD-550.04, BD-550.08 · Rights joins, share-alike tier, deny-all freeze

- #4: scope predicates are conjoined per purpose, with `AnyUse` the identity, and no total order is assumed. A test
  joins `InternalOnly` with `NonCommercialOnly`: a commercial internal request refuses, and a noncommercial internal
  request is admitted. An unrepresentable conjunction is denied.
- #5: T-SHAREALIKE needs an active, release-specific `RedistributeRaw` grant covering the purpose. A stale
  share-alike condition alone computes T-QUARANTINE.
- #6: a breach latches deny-all at once for the source and every purpose, prior and provisional grants included. A
  persisted superseding record carries both curator attributions, and only counsel re-signing clears the latch.

#### BD-550.03 (`fc-bd-550-i6r.3`)

Body, old (1):

~~~text
1. Define the per-purpose meet over `Grant` (allowed ∧, scope narrowest, conditions union) [U: scope order; default
   `AnyUse` ⊃ `NonCommercialOnly` ⊃ `InternalOnly`, with `Named(..)` meeting only an equal name or `AnyUse`, else
   denied].
~~~

Body, new (1):

~~~text
1. Define the per-purpose meet over `Grant` (allowed ∧, scopes conjoined, conditions union) [U: scope meet; default
   (cod_v2b #4): the meet keeps every input's scope predicate for the purpose as a conjunction, with `AnyUse` the
   identity, and a request is eligible only when it satisfies every predicate. No total order is assumed, because
   internal use can be commercial: `InternalOnly` ∧ `NonCommercialOnly` admits only internal noncommercial use.
   `Named(a)` meets only an equal name or `AnyUse`. A conjunction the stored grant cannot represent denies the
   purpose].
~~~

Body, old (2):

~~~text
- A counsel-signed `FactsOnly` fact keeps its grants outside its container; without the basis it inherits.
### Property and metamorphic
~~~

Body, new (2):

~~~text
- A counsel-signed `FactsOnly` fact keeps its grants outside its container; without the basis it inherits.
- Scope meet: a derived record joining an `InternalOnly` grant and a `NonCommercialOnly` grant refuses a commercial
  internal request (`FCHEM-DATA-RIGHTS-PURPOSE`) and admits an otherwise granted noncommercial internal request; a
  conjunction the stored grant cannot represent denies the purpose; the counsel-signed `FactsOnly`/`Statute`
  exception still applies.
### Property and metamorphic
~~~

Acceptance: 4 items before, 5 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 5, new (appended):

~~~text
Scope meet: both inputs' scope predicates are applied per purpose (AnyUse the identity, no total order); a derived InternalOnly x NonCommercialOnly record refuses a commercial internal request and admits a granted noncommercial internal one; an unrepresentable conjunction is denied; the recorded FactsOnly/Statute exception is kept (§33.7 Joins, NC terms)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #4 (scope predicates conjoined per purpose; no total order)`.

#### BD-550.04 (`fc-bd-550-i6r.4`)

Body, old (1):

~~~text
1. `tier_of(&RightsRecord) -> LicenseTier` from grants and basis [U: mapping; default `RedistributeRaw` granted
   `AnyUse` with no share-alike → T-OPEN; share-alike condition → T-SHAREALIKE; `FactsOnly` basis → T-FACTS; anything
   else → T-QUARANTINE].
~~~

Body, new (1):

~~~text
1. `tier_of(&RightsRecord) -> LicenseTier` from grants and basis [U: mapping; default `RedistributeRaw` granted
   `AnyUse` with no share-alike → T-OPEN; an active, release-specific `RedistributeRaw` grant covering the sharing
   purpose and carrying its share-alike obligations → T-SHAREALIKE; a documented distributable-facts basis
   (`FactsOnly{counsel_ref}`) → T-FACTS; anything else → T-QUARANTINE]. A share-alike condition alone conveys no
   grant (cod_v2b #5; §33.7: a purpose absent from grants is denied), so a denied, missing or expired raw grant beside
   a stale share-alike condition computes T-QUARANTINE.
~~~

Body, old (2):

~~~text
- Tier computation from the record matches `licence-map.toml` for the BD-013 register; tier never authorizes.
### Property and metamorphic
~~~

Body, new (2):

~~~text
- Tier computation from the record matches `licence-map.toml` for the BD-013 register; tier never authorizes.
- Share-alike: a record whose `RedistributeRaw` grant is denied, absent or expired but which keeps a share-alike
  condition computes T-QUARANTINE, never T-SHAREALIKE; an honest active matching grant with its share-alike
  condition computes T-SHAREALIKE.
### Property and metamorphic
~~~

Acceptance: 4 items before, 5 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 5, new (appended):

~~~text
T-SHAREALIKE needs an active, release-specific RedistributeRaw grant covering the sharing purpose and its share-alike obligations, and T-FACTS a documented FactsOnly basis; a denied, missing or expired raw grant with a stale share-alike condition computes T-QUARANTINE, and the honest matching grant computes T-SHAREALIKE (§33.2, §33.7)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #5 (share-alike tier needs the active raw grant)`.

#### BD-550.08 (`fc-bd-550-i6r.8`)

Body, old (1):

~~~text
4. Map any breach to KILL-DATA-90 with its §51.1 response text; the grant freeze is a curator-signed superseding
   record with empty grants [U: freeze mechanism].
~~~

Body, new (1):

~~~text
4. Map any breach to KILL-DATA-90 with its §51.1 response text. The grant freeze latches deny-all at once for the
   source and every purpose, prior and provisional grants included, before any record is written [U: freeze
   mechanism; default (cod_v2b #6): a freeze latch keyed by source that every grant lookup reads first. When the
   freeze is persisted as a superseding `RightsRecord` with empty grants, that record carries both curator
   attributions (`signed_by: [CuratorId; 2]`, as BD-550.01 enforces) and the latch holds while it is recorded, so a
   rejected or one-signature record leaves the source frozen and never reopens an old grant]. Only counsel re-signing
   the source's basis clears the latch (§51.1: "the source's grants freeze to deny-all until counsel re-signs").
~~~

Body, old (2):

~~~text
- A breach maps to KILL-DATA-90.
### Property and metamorphic
~~~

Body, new (2):

~~~text
- A breach maps to KILL-DATA-90.
- Freeze: after a planted breach, a cached prior grant and an unexpired `ProvisionalGrant` for the source each refuse
  (`FCHEM-DATA-RIGHTS-PURPOSE`); a superseding record missing its second curator attribution is rejected and the
  source stays frozen; a non-counsel superseding record with fresh grants does not clear the freeze; counsel
  re-signing clears it (honest control).
### Property and metamorphic
~~~

Acceptance: 4 items before, 5 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 5, new (appended):

~~~text
Freeze: a KILL-DATA-90 breach latches deny-all at once for the source and every purpose, prior and provisional grants included; a persisted superseding record carries both curator attributions while the latch holds; a missing attribution, a cached prior grant and a non-counsel supersession each leave the source denied; only counsel re-signing clears it (§51.1)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #6 (deny-all latch; two attributions; counsel clears)`.


### #8, #10, #11 · BD-059.03, BD-064.08, BD-065.07 (and the #11 residue in BD-066.08 and BD-067.09)

- #8: proxy classification is computed by the check from the cited target and the evidence provenance, never from
  the row's own tag. Untagged, mislabelled and unresolvable proxies are planted, and each fails.
- #10: the first form of the Fix. The fixture is test-only under `xtask/tests/fixtures/journeys/` and is staged into
  the runner's `data/journeys/` layout on a scratch root, so the maintained tree and `INDEX.toml` stay byte-identical.
  Item 1 is rewritten in place, and its stale `bead = BD-064` becomes `BD-064.08`. Item 4 loses its "Supersedes"
  lead-in.
- #11: the child-landing receipts stay as build evidence. The every-merge clause needs a receipt bound to each merge
  commit in the gate window, from the merge that landed the bead's merge-check step to the candidate. Until BD-068
  wires CI, the earlier path is that merge-check step. A missed unrelated merge and a stale receipt are planted.

#### BD-059.03 (`fc-bd-059-14t.3`)

Body, old (1):

~~~text
   literal in `notes` must appear verbatim in a field of the same row]. **Proxy rows:** [U: how a proxy row is marked
   is not stated; default a row whose `notes` tag it `proxy` must carry non-empty `journeys` and a `subject_family`
   naming what was tested].
~~~

Body, new (1):

~~~text
   literal in `notes` must appear verbatim in a field of the same row]. **Proxy rows:** [U: how a proxy row is marked
   is not stated; default (cod_v2b #8): classification is obligatory and computed by the check, never taken from the
   row's own tag. The check resolves the row's cited target and the subject its cited evidence actually tested (the
   provenance of its journeys and gate records); a row whose evidence tested another subject is a proxy, must be
   tagged `proxy` in `notes`, and must carry non-empty `journeys` and a `subject_family` naming what was tested. An
   untagged proxy, a tagged row whose `subject_family` disagrees with the evidence provenance, and a row whose
   provenance cannot be resolved each fail].
~~~

Body, old (2):

~~~text
- §49.5: a notes number absent from the fields fails; a proxy row without `journeys` or `subject_family` fails.
~~~

Body, new (2):

~~~text
- §49.5: a notes number absent from the fields fails; a proxy row without `journeys` or `subject_family` fails.
- Proxy classification: an untagged proxy (its evidence tested another subject, no `proxy` tag) fails; a mislabelled
  proxy (`subject_family` not the subject the evidence tested) fails; a row with unresolvable evidence provenance
  fails; an honest, tagged and correctly scoped proxy passes.
~~~

Acceptance: 5 items before, 6 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 6, new (appended):

~~~text
Proxy classification is obligatory and checked against the cited target and the evidence provenance, never the row's own tag: an untagged proxy, a mislabelled subject_family and unresolvable provenance each fail; an honest tagged proxy with journeys and subject_family naming what was tested passes (§49.5, PM-6)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #8 (proxy classification computed from provenance)`.

#### BD-064.08 (`fc-bd-064-qy5.8`)

Body, old (1):

~~~text
1. A fixture journey under `data/journeys/` [U: id; default a fixture id outside `INDEX.toml`'s journey list] with one
   `Evaluated`, one `Refused` and one `Absent` stage.
~~~

Body, new (1):

~~~text
1. A test-only fixture journey with one `Evaluated`, one `Refused` and one `Absent` stage [U: id and location;
   default (cod_v2b #10): checked in under `xtask/tests/fixtures/journeys/`, never under the maintained
   `data/journeys/` and never listed in its `INDEX.toml`. The test copies it into the runner's `data/journeys/`
   layout under a scratch test root and runs there, so the runner reads the same layout as the published journeys
   (§37.2) and the maintained index and tree never see the fixture].
~~~

Body, old (2):

~~~text
- `data/journeys/` fixture; `crates/fchem-vv/tests/` or `xtask/tests/` integration test [U: name; default
  `xtask/tests/journey_e2e.rs`].
~~~

Body, new (2):

~~~text
- `xtask/tests/fixtures/journeys/` test-only fixture (staged into a scratch `data/journeys/` root by the test);
  `xtask/tests/` integration test [U: name; default `xtask/tests/journey_e2e.rs`].
~~~

Acceptance: 4 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
An integration test runs xtask journey on a fixture journey under data/journeys/ with one Evaluated, one Refused and one Absent stage, writes a receipt under ledger/journeys/ and JSON-lines log events with the §56.0 fields (names fixed by BD-018: ts, run, bead = BD-064, journey, stage, crate, git_rev, inputs, outcome, refusal, colour, grants, policy, budget, elapsed_ms), and checks crates_exercised; the real journeys are composed by BD-065, BD-066 and BD-067, which rerun the check; runs through rch under RULE 1.1
~~~

Item 1, new (in place):

~~~text
An integration test runs xtask journey on a test-only fixture journey (checked in under xtask/tests/fixtures/journeys/, staged into the runner's data/journeys/ layout under a scratch test root, never in the maintained data/journeys/ or its INDEX.toml) with one Evaluated, one Refused and one Absent stage, writes a receipt under ledger/journeys/ and JSON-lines log events with the §56.0 fields (names fixed by BD-018: ts, run, bead = BD-064.08, journey, stage, crate, git_rev, inputs, outcome, refusal, colour, grants, policy, budget, elapsed_ms), and checks crates_exercised; the real journeys are composed by BD-065, BD-066 and BD-067, which rerun the check; runs through rch under RULE 1.1
~~~

Item 4, old:

~~~text
Supersedes item 1's 'bead = BD-064': the JSON-lines bead field is this child's own ref, BD-064.08 (§56.0 log rule); every other part of item 1 stands
~~~

Item 4, new (in place):

~~~text
The fixture stays test-only: after the run the maintained data/journeys/ tree and INDEX.toml are byte-identical to their pre-test state, and the JSON-lines bead field is this child's own ref, BD-064.08 (§56.0 log rule)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #10 (test-only fixture staged on a scratch root)`.

#### BD-065.07 (`fc-bd-065-5t6.7`)

Body, old (1):

~~~text
2. Collect the receipts written on the merges that landed this bead's children [U: the every-merge CI wiring is
   BD-068's, a descendant; default these merge-time receipts are the CI evidence, and BD-068 enforces the cadence
   thereafter], each with a matching `spec_hash`.
~~~

Body, new (1):

~~~text
2. Collect the receipts written on the merges that landed this bead's children, each with a matching `spec_hash`,
   as build evidence. The cadence clause needs more (cod_v2b #11; §37.5 row 7: "J-B-01's stoichiometry stage and J-B-02
   run on every merge with fresh receipts", fallback none): commit-bound evidence for every merge in the gate window,
   from the merge that landed BD-065.06's merge-check step to the candidate revision, unrelated merges included [U: the
   every-merge CI wiring is BD-068's, a descendant; default until BD-068 supplies it, the earlier CI path is BD-065.06's
   merge-check step, and each merge in the window needs a receipt whose `git_rev` is that merge commit]. A merge in the
   window with no receipt, or with only a receipt bound to an earlier commit, leaves the clause pending and BD-065 open;
   BD-068 enforces the cadence thereafter.
~~~

Acceptance: 3 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
The parent's verbatim Done-when holds at the candidate revision: diol + triol + diisocyanate at a stated index give exact equivalents as Verified; network stages Absent; the checked-in transcript with JSON-lines logs; a fresh receipt on every merge, shown by the receipts the merges landing BD-065's children wrote (each with a matching spec_hash), BD-068 enforcing the cadence thereafter; all runs through rch under RULE 1.1
~~~

Item 1, new (in place):

~~~text
The parent's verbatim Done-when holds at the candidate revision: diol + triol + diisocyanate at a stated index give exact equivalents as Verified; network stages Absent; the checked-in transcript with JSON-lines logs; a fresh receipt on every merge, shown by a receipt bound to each merge commit in the gate window (from the merge that landed BD-065.06's merge-check step to the candidate revision, unrelated merges included, each with a matching spec_hash), with the child-landing receipts kept as build evidence and the clause pending while any merge in the window lacks one, BD-068 enforcing the cadence thereafter; all runs through rch under RULE 1.1
~~~

Item 4, new (appended):

~~~text
Planted: a window with an unrelated merge that wrote no receipt, and a merge whose only receipt is bound to an earlier commit (stale), each leave the every-merge clause unmet; the honest window with one commit-bound receipt per merge meets it (§37.5 row 7)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #11 (commit-bound receipt for every merge in the window)`.


#### BD-066.08 (`fc-bd-066-0dn.8`)

Body, old (1):

~~~text
2. Collect the receipts written on the merges that landed this bead's children [U: the every-merge CI wiring is
   BD-068's, a descendant; default these merge-time receipts are the CI evidence, and BD-068 enforces the cadence
   thereafter], each with a matching `spec_hash`.
~~~

Body, new (1):

~~~text
2. Collect the receipts written on the merges that landed this bead's children, each with a matching `spec_hash`,
   as build evidence. The cadence clause needs more (cod_v2b #11; §37.5 row 7: "J-B-01's stoichiometry stage and J-B-02
   run on every merge with fresh receipts", fallback none): commit-bound evidence for every merge in the gate window,
   from the merge that landed BD-066.06's merge-check step to the candidate revision, unrelated merges included [U: the
   every-merge CI wiring is BD-068's, a descendant; default until BD-068 supplies it, the earlier CI path is BD-066.06's
   merge-check step, and each merge in the window needs a receipt whose `git_rev` is that merge commit]. A merge in the
   window with no receipt, or with only a receipt bound to an earlier commit, leaves the clause pending and BD-066 open;
   BD-068 enforces the cadence thereafter.
~~~

Acceptance: 3 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
The parent's verbatim Done-when holds at the candidate revision: "Won't turn sticky over time" returns FCHEM-DUR-SERVICE-LIFE [402] and a measurement plan citing PROT-TACK-01, PROT-AGE-01, -03, -06 (with its dark control), -07 and PROT-SURF-01 by id; the §39.11 planted variant is also refused; the fix is resolvable; JSON-lines journey log; a fresh receipt on every merge, shown by the receipts the merges landing BD-066's children wrote (each with a matching spec_hash), BD-068 enforcing the cadence thereafter; all runs through rch under RULE 1.1
~~~

Item 1, new (in place):

~~~text
The parent's verbatim Done-when holds at the candidate revision: "Won't turn sticky over time" returns FCHEM-DUR-SERVICE-LIFE [402] and a measurement plan citing PROT-TACK-01, PROT-AGE-01, -03, -06 (with its dark control), -07 and PROT-SURF-01 by id; the §39.11 planted variant is also refused; the fix is resolvable; JSON-lines journey log; a fresh receipt on every merge, shown by a receipt bound to each merge commit in the gate window (from the merge that landed BD-066.06's merge-check step to the candidate revision, unrelated merges included, each with a matching spec_hash), with the child-landing receipts kept as build evidence and the clause pending while any merge in the window lacks one, BD-068 enforcing the cadence thereafter; all runs through rch under RULE 1.1
~~~

Item 4, new (appended):

~~~text
Planted: a window with an unrelated merge that wrote no receipt, and a merge whose only receipt is bound to an earlier commit (stale), each leave the every-merge clause unmet; the honest window with one commit-bound receipt per merge meets it (§37.5 row 7)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #11 residue (same landing-merge wording as BD-065.07)`.


### #12 · BD-067.09 and §40.1 · `Absent` and `Refused` are kept apart

The plan clarifies §40.1's month 0–1 row in §37.3's terms; the claim ceiling (no worker claim) is unchanged. In
BD-067.09, step 3 asserts the exact declared worker stage set as `Absent`, and BD-130.02 keeps asserting the typed
pre-admission refusal on its own path. BD-130.02 already did so ("Before G-WK-01 the stage returns
`Refused(FCHEM-WK-NOT-ADMITTED)` and the journey is green"), so it is unchanged. BD-067.09 also carries the #11
residue (one write).

Plan §40.1, row 0–1. Old:

~~~text
| 0–1 | `Verified` recipe arithmetic; latent budget as Prior; worker stage refused | G-SUB-01/-02 (week 1); G-WK-00 probe |
~~~

New:

~~~text
| 0–1 | `Verified` recipe arithmetic; latent budget as Prior; no worker claim: the worker stages are `Absent` while their owner crate does not exist (§37.3; BD-067), then `Refused(FCHEM-WK-NOT-ADMITTED)` from BD-130 until G-WK-01 (beads D1) | G-SUB-01/-02 (week 1); G-WK-00 probe |
~~~

| Clause (old) | Survives as |
|---|---|
| `Verified` recipe arithmetic; latent budget as Prior | unchanged |
| "worker stage refused" | "no worker claim" (the ceiling it expressed), with the outcome named per §37.3: `Absent` before the owner crate exists, then BD-130's `Refused(FCHEM-WK-NOT-ADMITTED)` until G-WK-01 |
| gate, data and kill columns | unchanged |

#### BD-067.09 (`fc-bd-067-d4f.9`)

Body, old (1):

~~~text
2. Collect the receipts written on the merges that landed this bead's children, both profiles [U: the every-merge CI
   wiring is BD-068's, a descendant; default these merge-time receipts are the CI evidence, and BD-068 enforces the
   cadence thereafter], each with a matching `spec_hash`.
~~~

Body, new (1):

~~~text
2. Collect the receipts written on the merges that landed this bead's children, both profiles, each with a matching
   `spec_hash`, as build evidence. The cadence clause needs more (cod_v2b #11, the same rule as BD-065.07): commit-bound
   evidence for every merge in the gate window, from the merge that landed BD-067.08's merge-check run to the candidate
   revision, unrelated merges included [U: the every-merge CI wiring is BD-068's, a descendant; default until BD-068
   supplies it, the earlier CI path is BD-067.08's merge-check run, and each merge in the window needs a receipt for
   both profiles whose `git_rev` is that merge commit]. A merge in the window with no receipt, or with only a receipt
   bound to an earlier commit, leaves the clause pending and BD-067 open; BD-068 enforces the cadence thereafter.
~~~

Body, old (2):

~~~text
3. Check the journey's highest claim against §40.1's month 0–1 and month 2 rows: nothing above `Verified` recipe
   arithmetic and a Prior latent budget, and no worker claim (the worker stages are `Absent` at M0; BD-130 returns
   the refusal from M1).
~~~

Body, new (2):

~~~text
3. Check the journey's highest claim against §40.1's month 0–1 and month 2 rows: nothing above `Verified` recipe
   arithmetic and a Prior latent budget, and no worker claim. §37.3 keeps the two outcomes apart (cod_v2b #12):
   `Absent` is a stage whose owner crate does not exist yet, neither green nor red; `Refused` is a typed refusal with
   a measurement plan. At M0 the receipt must show exactly the worker stage set `journey.toml` declares (BD-067.01;
   stages 5–11 in BD-067.08's run) as `Absent`, each naming its owner crate. A worker stage reported `Refused`,
   `Evaluated` or `Failed`, a missing declared stage and an undeclared extra stage each fail. BD-130.02 asserts the
   typed pre-admission `Refused(FCHEM-WK-NOT-ADMITTED)` separately on its implemented path from M1 (§40.1 as
   clarified, beads D1); this check never counts an `Absent` stage as that refusal.
~~~

Acceptance: 3 items before, 5 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
The parent's verbatim Done-when holds at the candidate revision: two IngredientRefs resolved under the corpus seal; w_pcm = 3/10 exact and Verified, minted by K-VER; latent budget Prior with EstimatedDeclaration; an unstated input makes it NoClaim; worker stages Absent; a fresh receipt on every merge, shown by the receipts the merges landing BD-067's children wrote for both profiles (each with a matching spec_hash), BD-068 enforcing the cadence thereafter; the journey's highest claim is checked against §40.1's month 0–1 and month 2 rows (Verified recipe arithmetic, latent budget as Prior, no worker claim); all runs through rch under RULE 1.1
~~~

Item 1, new (in place):

~~~text
The parent's verbatim Done-when holds at the candidate revision: two IngredientRefs resolved under the corpus seal; w_pcm = 3/10 exact and Verified, minted by K-VER; latent budget Prior with EstimatedDeclaration; an unstated input makes it NoClaim; worker stages Absent; a fresh receipt on every merge, shown by a receipt for both profiles bound to each merge commit in the gate window (from the merge that landed BD-067.08's merge-check run to the candidate revision, unrelated merges included, each with a matching spec_hash), with the child-landing receipts kept as build evidence and the clause pending while any merge in the window lacks one, BD-068 enforcing the cadence thereafter; the journey's highest claim is checked against §40.1's month 0–1 and month 2 rows (Verified recipe arithmetic, latent budget as Prior, no worker claim); all runs through rch under RULE 1.1
~~~

Item 4, new (appended):

~~~text
Planted: a window with an unrelated merge that wrote no receipt, and a merge whose only receipt is bound to an earlier commit (stale), each leave the every-merge clause unmet; the honest window meets it
~~~

Item 5, new (appended):

~~~text
Absent is not Refused (§37.3): at M0 the receipt shows exactly the declared worker stage set as Absent with its owner crates; a worker stage reported Refused, Evaluated or Failed, a missing declared stage and an undeclared extra stage each fail; the typed pre-admission refusal is BD-130.02's, asserted on its own path (§40.1)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #12 (Absent and Refused kept apart) and the #11 residue`.


### #15 · BD-077.08, BD-053.02, BD-081.16 · The CGX-07 re-import arm has an owner

BD-077.08's [U] now names the owners. BD-053.02 holds the pack-side proof. BD-081.16, the worker-client integration
child, runs the actual re-import of a real `ProtocolTrace` from its `J0-touch` batch, as an observation, as a holdout
row and as a positive endpoint, with candidate-bound evidence. BD-136's CGX-07 record cites all three. BD-081
reaches BD-053 and BD-077 in br, and BD-136 depends on BD-081, so no edge is needed. BD-077's response-wire no-pack
test (PD-50) and the observation, holdout and positive-endpoint prohibitions stay.

#### BD-077.08 (`fc-bd-077-92g.8`)

Body, old (1):

~~~text
(CGX-07's NL-08 clause, at ingest) is the packs and client side (`fchem-packs`; BD-081) [U which bead; default: not
this child, recorded as a lead question].
~~~

Body, new (1):

~~~text
(CGX-07's NL-08 clause, at ingest) is the packs and client side, never this child (cod_v2b #15): BD-053.02 holds the
pack-side proof (the `fchem.sidecar.v1` check and the planted worker trace re-imported as a holdout row), and
BD-081.16, the worker-client integration child, runs the actual re-import of a real worker `ProtocolTrace` from its
`J0-touch` batch with candidate-bound evidence. BD-136's CGX-07 record cites this child's response-wire arm, BD-053.02
and BD-081.16.
~~~

Notes line: `D1P fix cc_f5: cod_v2b #15 (CGX-07 re-import arm owned by BD-081.16, bound to BD-053.02)`.

#### BD-053.02 (`fc-bd-053-3k8.2`)

Body, old (1):

~~~text
Every model output stays `Estimated`; the lint assigns no colour. The worker re-import check for NL-08 on the worker
side (`fchem-wire`/worker, §43) is out of scope; this child holds the pack-side sidecar check only.
~~~

Body, new (1):

~~~text
Every model output stays `Estimated`; the lint assigns no colour. The worker re-import check for NL-08 on the worker
side (`fchem-wire`/worker, §43) is out of scope; this child holds the pack-side sidecar check only, which CGX-07's
close-out cites as its pack-side proof. BD-081.16, a descendant, runs the actual re-import of a real worker trace
through this check (cod_v2b #15).
~~~

Notes line: `D1P fix cc_f5: cod_v2b #15 (CGX-07 re-import arm owned by BD-081.16, bound to BD-053.02)`.

#### BD-081.16 (`fc-bd-081-xgi.16`)

Body, old (1):

~~~text
- **BD-081.08** (cancel), **BD-081.09** (spawn), **BD-081.10** (faults); `data/journeys/j-a-01-touch/`.
~~~

Body, new (1):

~~~text
- **BD-081.08** (cancel), **BD-081.09** (spawn), **BD-081.10** (faults); `data/journeys/j-a-01-touch/`.
- **BD-053.02** (ancestor through BD-077 and BD-052): the NL-08 pack-side check the re-import arm runs through.
~~~

Body, old (2):

~~~text
4. `crates_exercised` counts fsim-client only through consumed public-operation outputs (§37.1).
~~~

Body, new (2):

~~~text
4. `crates_exercised` counts fsim-client only through consumed public-operation outputs (§37.1).
5. CGX-07 re-import arm (NL-08; cod_v2b #15): take a `ProtocolTrace` from a completed item of this batch, the real
   worker trace path, and submit it to `fchem-packs` ingest as an observation, as a holdout row and as a positive
   endpoint. Each is refused by BD-053.02's NL-08 check, and no observation, holdout or endpoint row is written. The
   `gate_evidence` record binds the candidate revision, the trace digest and each refusal; BD-136 records CGX-07
   with it. BD-077's response-wire no-pack test (PD-50) stays the wire arm.
~~~

Body, old (3):

~~~text
- As in Design. A failing run prints the stage, the first missing field or failing assertion, and the item outcomes.
~~~

Body, new (3):

~~~text
- As in Design. A failing run prints the stage, the first missing field or failing assertion, and the item outcomes.
- Re-import arm: the real batch trace re-imported as an observation, a holdout row and a positive endpoint is refused
  three times with nothing written; a measured pack with an ingest-capability origin is accepted (honest control).
~~~

Acceptance: 3 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 4, new (appended):

~~~text
CGX-07 re-import arm: a ProtocolTrace from this batch (the real worker trace path) re-imported through fchem-packs ingest as an observation, a holdout row and a positive endpoint is refused by BD-053.02's NL-08 check each time, nothing written; candidate-bound gate_evidence with the trace digest for BD-136's CGX-07 record; in the No-runner form the arm is Unavailable, never PASS (§48.9 CGX-07; NL-08)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #15 (CGX-07 re-import arm owned by BD-081.16, bound to BD-053.02)`.


### #16 · BD-116.04 and §15 · The dangling fraction is restored

§15's outputs row lists "dangling fraction" for SR1b. The plan now gives it a key and a definition in the same row:
the weight fraction of units with exactly one path to the infinite network, from the P(F^out) recursion. That is the
standard path-count reading of the ideal recursion, so the plan did not need a separate open question. BD-116.04
emits it as `Estimated`, Prior-only, mapped to a `SlotSpec` and absent below gel. Its new test plants the perfect
full-conversion network (dangling fraction 0) and a bounds property. M_c and the other outputs are unchanged. After
the write, one paragraph was reflowed to 118 columns with no text change.

Plan §15 table, Outputs row, keys column. Old:

~~~text
`crosslink_density_effective` (= ν_e, R1 §4.2) (R3X review, S04, S08) |
~~~

New:

~~~text
`crosslink_density_effective` (= ν_e, R1 §4.2) (R3X review, S04, S08), `dangling_fraction` (the weight fraction of units with exactly one path to the infinite network, from the same P(F^out) recursion as w_sol; absent below gel; beads D1) |
~~~

#### BD-116.04 (`fc-bd-116-g1o.4`)

Body, old (1):

~~~text
5. The dangling fraction listed in §15's outputs table is not in this bead's Done-when [U: default not emitted at M1;
   reported to the lead].
~~~

Body, new (1):

~~~text
5. **Dangling fraction** (§15 outputs row; cod_v2b #16): key `dangling_fraction`, the weight fraction of units with
   exactly one path to the infinite network, from the same P(F^out) recursion as w_sol (§15, beads D1). For a unit
   of functionality f whose arms are independently finite with probability P(F^out), that is
   f·(1 − P(F^out))·P(F^out)^(f−1), mass-weighted over units and enclosed with fs-ivl. It carries the §15 applicability
   of the other ideal-recursion outputs, and below gel it is absent with the reason "no network", as M_c is. Its
   scope is Prior-only (`PriorUse`, never a `RankGrant` of its own), `Estimated`, and it maps to a `SlotSpec`.
~~~

Body, old (2):

~~~text
- `sol_fraction` equals BD-116.03's w_sol; `crosslink_density_effective` equals ν_e; `extractables_fraction` is never
  written.
~~~

Body, new (2):

~~~text
- `sol_fraction` equals BD-116.03's w_sol; `crosslink_density_effective` equals ν_e; `extractables_fraction` is never
  written.
- `dangling_fraction`: 0 on the perfect stoichiometric f = 3 network at full conversion; absent below gel with the
  reason "no network"; on a hand-computed A₃ + B₂ fixture above gel it matches the closed form inside its enclosure.
~~~

Body, old (3):

~~~text
- **Bounds.** Over seeded random functionality distributions: ν_e ≥ 0; 0 ≤ μ_e ≤ (2/3)ν_e. Seed and case count
  logged.
~~~

Body, new (3):

~~~text
- **Bounds.** Over seeded random functionality distributions: ν_e ≥ 0; 0 ≤ μ_e ≤ (2/3)ν_e;
  0 ≤ `dangling_fraction` ≤ 1 − w_sol. Seed and case count logged.
~~~

Acceptance: 3 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 4, new (appended):

~~~text
dangling_fraction (§15 outputs row) emitted from the P(F^out) recursion as the weight fraction of units with exactly one path to the infinite network: Estimated, Prior-only, mapped to a SlotSpec, absent below gel ("no network"), 0 on the perfect full-conversion f = 3 network, and 0 ≤ dangling_fraction ≤ 1 − w_sol over random recipes; M_c and the other outputs unchanged
~~~

Notes line: `D1P fix cc_f5: cod_v2b #16 (dangling_fraction restored, Prior-only)`.


#### BD-116.04 (`fc-bd-116-g1o.4`)

Body, old (1):

~~~text
   of functionality f whose arms are independently finite with probability P(F^out), that is
   f·(1 − P(F^out))·P(F^out)^(f−1), mass-weighted over units and enclosed with fs-ivl. It carries the §15 applicability
   of the other ideal-recursion outputs, and below gel it is absent with the reason "no network", as M_c is. Its
   scope is Prior-only (`PriorUse`, never a `RankGrant` of its own), `Estimated`, and it maps to a `SlotSpec`.
~~~

Body, new (1):

~~~text
   of functionality f whose arms are independently finite with probability P(F^out), that is
   f·(1 − P(F^out))·P(F^out)^(f−1), mass-weighted over units and enclosed with fs-ivl. It carries the §15
   applicability of the other ideal-recursion outputs, and below gel it is absent with the reason "no network", as
   M_c is. Its scope is Prior-only (`PriorUse`, never a `RankGrant` of its own), `Estimated`, and it maps to a
   `SlotSpec`.
~~~

Notes line: `D1P fix cc_f5: reflow to 118 columns (no text change)`.


### #18 · BD-135.04 · Unreadable branch evidence is `Pending`, never a branch

Refusing continuum is now separate from qualifying a fallback branch. When branch evidence is unreadable, missing,
stale or mismatched, the authority is recorded `Pending` and the census gate is blocked. Tooling receipts count only
under a verified KILL-WK-03 or host-availability record. A corrupted record and an absent record are planted, each
with three countable receipts.

#### BD-135.04 (`fc-bd-135-qdmm.4`)

Body, old (1):

~~~text
1. Read the form from BD-082's record (or BD-183's): ordinary, KILL-WK-03, or no-runner; an unreadable record selects
   KILL-WK-03 counting (fail-closed) [U: default, recorded].
2. Under KILL-WK-03 or no-runner, count tooling receipts of distinct cards run through `fchem-protocol` and the gym
   harness on analytic and synthetic-oracle traces, each labelled tooling-only.
~~~

Body, new (1):

~~~text
1. Read the form from BD-082's record (or BD-183's): ordinary, KILL-WK-03, or no-runner. Refusing continuum and
   qualifying a fallback branch are separate (cod_v2b #18): an unreadable, missing, stale or mismatched record refuses
   continuum and selects no branch. The census records the branch authority `Pending` (unresolved) and blocks the
   census gate, and no tooling receipt counts toward an exit form until a verified KILL-WK-03 record (BD-082) or
   host-availability record (BD-183; §56.7 item 5) applies [U: default, recorded].
2. Under a verified KILL-WK-03 or no-runner record, count tooling receipts of distinct cards run through
   `fchem-protocol` and the gym harness on analytic and synthetic-oracle traces, each labelled tooling-only.
~~~

Body, old (2):

~~~text
- **KILL-WK-03 form:** three tooling receipts on analytic and synthetic-oracle traces count, each labelled
  tooling-only; a tooling receipt marked as a continuum PASS is rejected.
~~~

Body, new (2):

~~~text
- **KILL-WK-03 form:** three tooling receipts on analytic and synthetic-oracle traces count, each labelled
  tooling-only; a tooling receipt marked as a continuum PASS is rejected.
- **Unresolved authority:** with a corrupted record, and again with an absent record, three otherwise countable tooling
  receipts are not counted, the branch authority is recorded `Pending` and the census gate stays blocked; with a
  verified KILL-WK-03 record the same three count.
~~~

Acceptance: 3 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 4, new (appended):

~~~text
Unreadable, missing, stale or mismatched branch evidence refuses continuum, selects no branch, records the authority Pending and blocks the census gate; tooling receipts count only under a verified KILL-WK-03 or host-availability record; a corrupted and an absent record each leave three countable tooling receipts uncounted (§37.5 row 8; §56.7 item 5)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #18 (unresolved branch evidence is Pending, never a branch)`.


### Refusal catalogue changes for findings 21, 25, 27 and 28

No existing code covers these predicates. `FCHEM-ID-POOLED-METHOD` covers pooling across method keys, not
cross-source pooling without a hierarchical model. `FCHEM-PROT-FH-NO-BRIDGE` covers a Flory–Huggins fit without the
bridge, not an unmeasured partition coefficient. No IO or DATA code covers emission family limits or grammar. Five
codes were therefore minted, as refusal numbers 954–958. They continue cod_f2's 950–953 in the 950–999 block, and no
aliases were added. The grep before the edit exited 1:

```sh
rg -n '\b(FCHEM-(DATA-LINEAGE-AUDIT-MISSING|DATA-POOLING-UNREGISTERED|PROT-PARTITION-UNMEASURED|DATA-EMIT-FAMILY-LIMIT|DATA-EMIT-GRAMMAR|REF-95[4-8])|refusal no\. 95[4-8])\b|\[95[4-8]\]' COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md .beads/issues.jsonl
```

Plan §29.6, count line. Old: `register 168: 248 canonical codes, with 6 named aliases and 32 numeric ones.` New:
`register 173: 253 canonical codes, with 6 named aliases and 32 numeric ones.`

Plan §29.6 register, DATA row, crates and sections columns. Old:

~~~text
`fchem-vv` (-SPLIT-CUTS-GROUP, -SPREAD-AS-UNCERTAINTY, -CIRCULAR-TARGET) | §36.6 (G-DATA-13); §31.8, §32.7, §32.11, §33.5, §33.7, §34.7, §35.2 (R3X review
~~~

New:

~~~text
`fchem-vv` (-SPLIT-CUTS-GROUP, -SPREAD-AS-UNCERTAINTY, -CIRCULAR-TARGET, -POOLING-UNREGISTERED) | §36.6 (G-DATA-13); §31.8, §32.7, §32.11, §33.5, §33.6, §33.7, §34.7, §35.2 (R3X review
~~~

Plan §29.6 register, DATA row, end of the code column. Old:

~~~text
name and supply the missing field before ingest; INV-DATA-11, §35.2; beads D1, refusal no. 952) |
~~~

New:

~~~text
name and supply the missing field before ingest; INV-DATA-11, §35.2; beads D1, refusal no. 952) · -LINEAGE-AUDIT-MISSING (a corpus offered as ER-E1 evidence whose lineage audit and de-duplication record is missing, fails verification against the corpus digest, or postdates the evidence draw; cite the corpus digest, and repair by running the registered G-DATA-03 audit and citing its record; INV-DATA-10, §33.6; beads D1, refusal no. 954) · -POOLING-UNREGISTERED (a pooled uncertainty requested across sources without a registered hierarchical measurement model naming `DependenceGroupId` and `TransferCondition`; repair: register the model with the claim; pooling across method keys stays `FCHEM-ID-POOLED-METHOD`; §34.7; beads D1, refusal no. 955) · -EMIT-FAMILY-LIMIT (an emission request outside its pack family's manifest limits, xtask's manifest rules replicated, C022; name the rule, and repair with the family or manifest version that carries the content; §32.7 item 1; beads D1, refusal no. 956) · -EMIT-GRAMMAR (emitted TSV that violates FrankenSim's grammar at the chosen manifest version; name the rule and the field or row to correct; §32.7 items 1–2; beads D1, refusal no. 957) |
~~~

Plan §29.6 register, PROT row, crates and sections columns. Old: ``| PROT | `fchem-protocol` | §24.3, §36.4, §38.1,
§38.7, §48.6 | FCHEM-PROT-STRAIN-DOMAIN``. New: ``| PROT | `fchem-protocol`; `fchem-thermo-bridge`
(-PARTITION-UNMEASURED) | §19.3, §24.3, §36.4, §38.1, §38.7, §48.6 | FCHEM-PROT-STRAIN-DOMAIN``.

Plan §29.6 register, PROT row, end of the code column. Old:

~~~text
declaring `NonPerturbing` without justification, §24.3, G-PROT-03; beads R1). Every other PROT code is in the table above |
~~~

New:

~~~text
declaring `NonPerturbing` without justification, §24.3, G-PROT-03; beads R1) · -PARTITION-UNMEASURED (a partition coefficient requested with no measurement under OPEN-RUNG-07's default; repair: supply the measured coefficient; distinct from -FH-NO-BRIDGE, §19.3; beads D1, refusal no. 958). Every other PROT code is in the table above |
~~~

App. K, after `FCHEM-DATA-LAB-PROVENANCE-INCOMPLETE` (added):

~~~text
| FCHEM-DATA-LINEAGE-AUDIT-MISSING | Corpus offered as ER-E1 evidence with its lineage audit missing, unverified or late (D1 refusal no. 954) | §29.6 (also §33.6; BD-122) |
| FCHEM-DATA-POOLING-UNREGISTERED | Cross-source pooling without a registered hierarchical measurement model (D1 refusal no. 955) | §29.6 (also §34.7; BD-559) |
| FCHEM-DATA-EMIT-FAMILY-LIMIT | Emission request outside its pack family's manifest limits (D1 refusal no. 956) | §29.6 (also §32.7; BD-127) |
| FCHEM-DATA-EMIT-GRAMMAR | Emitted TSV violates FrankenSim's grammar at its manifest version (D1 refusal no. 957) | §29.6 (also §32.7; BD-127) |
~~~

App. K, after `FCHEM-PROT-FH-NO-BRIDGE` (added):

~~~text
| FCHEM-PROT-PARTITION-UNMEASURED | Partition coefficient requested with no measurement under OPEN-RUNG-07's default (D1 refusal no. 958) | §29.6 (also §19.3; BD-144) |
~~~

`check_plan_ids.py` defines 9 more IDs than at HEAD: these five and cod_f2's four. Its 21 undefined references are
the same as at HEAD (scripted comparison with line numbers stripped). BD-141.01 reconciles the generator count:
244 → 253 in its title, body and items 1 and 4, and in BD-141's Decomposition row. Item 4's "Supersedes" lead-in is
replaced by the list of the nine D1 codes.

### #21, #23, #25, #26, #27, #28 and the BD-141.01 count

- #21 (BD-122.04): the internal audit command's non-zero exit is a separate case. At the ER-E1 consumer, a missing,
  unverified or late audit refuses `FCHEM-DATA-LINEAGE-AUDIT-MISSING`, with the corpus digest and the audit repair.
- #23 (BD-124.05, BD-142.13): the local checks stay. BD-142.13 (the M1 exit, which cites BD-124's record)
  inventories every output in the no-data branch and fails the exit on a planted affected journey or API artefact
  missing the Estimated ceiling. Independently authorized model-free statements stay under their own rule.
- #25 (BD-559.03): `FCHEM-DATA-POOLING-UNREGISTERED`, asserted in the outcome and the emitted log. No pooled value is
  written.
- #26 (BD-144.05): CG0-06 (d) is proved. BD-128.02's Prony test (an ancestor) is rerun, with PD-16 refused
  `FCHEM-PROT-PRONY-NEGATIVE`. Open and nonisothermal fixtures close the full balance with their declared flux terms.
  A missing flux and a closed-score substitution are each refused. Labels and σ signs stay.
- #27 (BD-144.08): `FCHEM-PROT-PARTITION-UNMEASURED` through the public entry point, beside the independent
  `local-fh-fit` NO-BRIDGE control. The entry point, the fixture placement and the seed are unchanged.
- #28 (BD-127.01): the internal `EmitRefusal` variants stay, and each maps to an outward code:
  `FCHEM-DATA-EMIT-FAMILY-LIMIT` and `FCHEM-DATA-EMIT-GRAMMAR`. Both are asserted through `emit` and its log. The
  AXES-MISSING arm is unchanged.

#### BD-122.04 (`fc-bd-122-qdp.4`)

Body, old (1):

~~~text
4. **INV-DATA-10.** No corpus is evidence before its lineage audit and de-duplication; a corpus used for ER-E1 before
   the audit is refused (G-DATA-03) [U: the refusal code is not named].
~~~

Body, new (1):

~~~text
4. **INV-DATA-10.** No corpus is evidence before its lineage audit and de-duplication (G-DATA-03). Two cases stay
   separate (cod_v2b #21). The internal audit command's own failure is a non-zero exit with `outcome` = `refused` and
   its reason. At the ER-E1 evidence boundary, the `fchem-packs` admission call every ER-E1 consumer makes before
   reading a corpus refuses a corpus whose audit record is missing, fails verification against the corpus digest, or
   postdates the evidence draw, with `FCHEM-DATA-LINEAGE-AUDIT-MISSING` (§29.6, beads D1). The refusal cites the
   corpus and its digest, and its repair is "run the registered G-DATA-03 audit and cite its record".
~~~

Body, old (2):

~~~text
- A corpus without a passing audit record is refused as ER-E1 evidence.
~~~

Body, new (2):

~~~text
- A corpus without a passing audit record is refused as ER-E1 evidence: through a fixture ER-E1 consumer, a missing
  record, a record failing digest verification and a record dated after the evidence draw each give
  `FCHEM-DATA-LINEAGE-AUDIT-MISSING` with the corpus digest and the audit repair; a corpus with a verified, timely
  record is admitted. The audit command's own failure is a non-zero exit with its reason, asserted separately.
~~~

Acceptance: 3 items before, 3 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
The audit record prints rows, events, occurrences, independent clusters and the lineage split per regime; 13 clusters fire KILL-DATA-01 with its fallback recorded (no promotion target; ER-E1 labels print the count; acquisition moves to MVC-2) and 14 do not; a corpus without its audit is refused as ER-E1 evidence; MD-derived labels counted apart; tests pass through rch under RULE 1.1
~~~

Item 1, new (in place):

~~~text
The audit record prints rows, events, occurrences, independent clusters and the lineage split per regime; 13 clusters fire KILL-DATA-01 with its fallback recorded (no promotion target; ER-E1 labels print the count; acquisition moves to MVC-2) and 14 do not; a corpus whose audit is missing, unverified against its digest or dated after the evidence draw is refused as ER-E1 evidence with FCHEM-DATA-LINEAGE-AUDIT-MISSING at the consumer (corpus digest and audit repair named), the audit command's own non-zero exit kept separate; MD-derived labels counted apart; tests pass through rch under RULE 1.1
~~~

Notes line: `D1P fix cc_f5: cod_v2b #21 (outward FCHEM-DATA-LINEAGE-AUDIT-MISSING at the ER-E1 consumer)`.

#### BD-124.05 (`fc-bd-124-5pv.5`)

Body, old (1):

~~~text
   Estimated ceiling in the record, and confirm it is stated in every output this bead writes (the record, the alert,
   the JSON-lines line) [U: no check over other beads' outputs is named].
~~~

Body, new (1):

~~~text
   Estimated ceiling in the record, and confirm it is stated in every output this bead writes (the record, the alert,
   the JSON-lines line). The every-output proof over other beads' outputs (§52.1 F3: "the Estimated ceiling stated in
   every output"; §52.2 RISK-07) is BD-142.13's at the M1 exit, a descendant that cites this record (cod_v2b #23).
~~~

Notes line: `D1P fix cc_f5: cod_v2b #23 (every-output proof assigned to BD-142.13)`.

#### BD-142.13 (`fc-bd-142-vjyv.13`)

Body, old (1):

~~~text
4. Cite BD-123's D-003 ADR (also in BD-142.04).
~~~

Body, new (1):

~~~text
4. Cite BD-123's D-003 ADR (also in BD-142.04).
5. **Estimated ceiling in every output (§52.1 F3; §52.2 RISK-07; cod_v2b #23).** Where the no-data branch holds
   (BD-124's G-DATA-18 record shows RISK-07 or the F3 trigger, or OPEN-OWN-06's default governs), inventory every
   output the M1 candidate produces in that branch: journey receipts and passports, `--json` CLI and API artefacts,
   alerts, gate records and JSON-lines logs. Each must state the Estimated ceiling, and one that does not fails the
   exit. Statements authorized independently under their own rule (`Verified` exact arithmetic, §54.3) stay under it.
   BD-124.05's checks of its own record, alert and log line stand.
~~~

Body, old (2):

~~~text
### Unit
None, because this is a record.
### Property and metamorphic
~~~

Body, new (2):

~~~text
### Unit
- Every-output ceiling (step 5): a planted, otherwise valid affected journey receipt, and a planted `--json` API
  artefact, each missing the Estimated ceiling, fail the inventory; a `Verified` arithmetic output is exempt; the
  honest inventory passes.
### Property and metamorphic
~~~

Acceptance: 3 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 4, new (appended):

~~~text
Estimated ceiling in every output (§52.1 F3; §52.2 RISK-07): in the no-data branch, every M1 output (journey receipts, passports, --json CLI/API artefacts, alerts, gate records, logs) is inventoried and states the ceiling; a planted affected journey or API artefact missing it fails the exit; independently authorized model-free statements stay under their own rule
~~~

Notes line: `D1P fix cc_f5: cod_v2b #23 (Estimated ceiling inventoried over every affected output)`.

#### BD-559.03 (`fc-bd-559-r1j.3`)

Body, old (1):

~~~text
   `TransferCondition`, registered with the claim. A pooling request without a registered model refuses; no pooled
   uncertainty is emitted [U: the plan names no refusal code; default a typed `refused` outcome naming the missing
   registration, with no new FCHEM code minted].
~~~

Body, new (1):

~~~text
   `TransferCondition`, registered with the claim. A pooling request without a registered model refuses
   `FCHEM-DATA-POOLING-UNREGISTERED` (§29.6, beads D1; cod_v2b #25), naming the missing registration with the repair
   "register the hierarchical model with the claim"; no pooled uncertainty is emitted.
~~~

Body, old (2):

~~~text
- A pooling request without a registered hierarchical model (no `DependenceGroupId`, no `TransferCondition`) refuses.
~~~

Body, new (2):

~~~text
- A pooling request without a registered hierarchical model (no `DependenceGroupId`, no `TransferCondition`) refuses
  `FCHEM-DATA-POOLING-UNREGISTERED`, naming the missing registration, in the returned outcome and in the emitted
  JSON-lines `refusal` field; no pooled value is written.
~~~

Body, old (3):

~~~text
| Pooling without a registered hierarchical model | Refused; no pooled uncertainty |
~~~

Body, new (3):

~~~text
| Pooling without a registered hierarchical model | `FCHEM-DATA-POOLING-UNREGISTERED`; no pooled uncertainty; repair: register the model |
~~~

Acceptance: 3 items before, 3 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
Pooling runs only from a registered hierarchical model naming DependenceGroupId and TransferCondition; requests without one refused; copies pool to one event with an undefined spread; protocol differences need a registered transfer model; a between-lab component needs an identifying design; duplicating any source never shrinks a pooled uncertainty; tests pass through rch under RULE 1.1
~~~

Item 1, new (in place):

~~~text
Pooling runs only from a registered hierarchical model naming DependenceGroupId and TransferCondition; requests without one refused FCHEM-DATA-POOLING-UNREGISTERED naming the missing registration, asserted in the outcome and the emitted log, with no pooled value; copies pool to one event with an undefined spread; protocol differences need a registered transfer model; a between-lab component needs an identifying design; duplicating any source never shrinks a pooled uncertainty; tests pass through rch under RULE 1.1
~~~

Notes line: `D1P fix cc_f5: cod_v2b #25 (FCHEM-DATA-POOLING-UNREGISTERED asserted)`.

#### BD-144.05 (`fc-bd-144-h1oh.5`)

Body, old (1):

~~~text
3. **(d)** Label Prony and open-system cases as such, never scored as closed-system second-law passes [U: the plan
   names (d) without a test].
~~~

Body, new (1):

~~~text
3. **(d)** (cod_v2b #26) Each CG0-06 (d) obligation is proved, not only labelled:
   - Prony `E_i ≥ 0`, `τ_i > 0`: cite and rerun BD-128.02's Prony fit owner test (an ancestor) at this candidate,
     with PD-16, the negative Prony weight, refused `FCHEM-PROT-PRONY-NEGATIVE`.
   - Irreversible channels labelled, and their σ sign reported per channel.
   - Nonisothermal or open systems: the full energy and entropy balance with boundary fluxes, chemostats and heat
     exchange declared, never the closed isothermal criteria (a) to (c). A case missing a declared flux, chemostat or
     heat-exchange term is refused, and so is one scored by a closed-system criterion.
~~~

Body, old (2):

~~~text
### Property and metamorphic
- **Random Gibbs-derived closed networks (CG0-06):**
~~~

Body, new (2):

~~~text
**CG0-06 (d):**
- BD-128.02's Prony test rerun green at this candidate; PD-16 (a negative weight) refused `FCHEM-PROT-PRONY-NEGATIVE`.
- An open, nonisothermal fixture with its boundary fluxes, chemostats and heat exchange declared closes its full
  energy and entropy balance; the same fixture with one flux undeclared is refused, and scoring it with the closed
  isothermal criterion is refused. Irreversible channels carry labels and a reported σ sign.
### Property and metamorphic
- **Random Gibbs-derived closed networks (CG0-06):**
~~~

Acceptance: 3 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 4, new (appended):

~~~text
CG0-06 (d): BD-128.02's Prony positivity test rerun green and PD-16 refused FCHEM-PROT-PRONY-NEGATIVE; open or nonisothermal cases close the full energy and entropy balance with declared boundary fluxes, chemostats and heat exchange; a missing flux and a closed-system score substitution are each refused; irreversible channels labelled with their σ sign reported
~~~

Notes line: `D1P fix cc_f5: cod_v2b #26 (CG0-06 (d) proved: Prony rerun, open-system balances)`.

#### BD-144.08 (`fc-bd-144-h1oh.8`)

Body, old (1):

~~~text
   Partition coefficients are measured or refused [U: the plan names no refusal code for an unmeasured partition
   coefficient; default: a typed refusal naming the missing measurement, with no new FCHEM code minted].
~~~

Body, new (1):

~~~text
   Partition coefficients are measured or refused: an unmeasured one refuses `FCHEM-PROT-PARTITION-UNMEASURED`
   (§29.6, beads D1; cod_v2b #27), naming the missing measurement as its repair, distinct from
   `FCHEM-PROT-FH-NO-BRIDGE`.
~~~

Body, old (2):

~~~text
- **Honest control:** a χ-from-δ screen returns a Rank-only result.
~~~

Body, new (2):

~~~text
- **Honest control:** a χ-from-δ screen returns a Rank-only result.
- **Unmeasured partition coefficient:** a public partition request with no measured coefficient returns
  `Refused(FCHEM-PROT-PARTITION-UNMEASURED)` naming the missing measurement; the independent `local-fh-fit` control
  still returns `FCHEM-PROT-FH-NO-BRIDGE`, so neither code stands in for the other; a measured coefficient passes.
~~~

Body, old (3):

~~~text
| A Flory–Huggins fit with chain length requested while UA-08 is unanswered | `Refused(FCHEM-PROT-FH-NO-BRIDGE)`; repair: the bridge (UA-08) |
~~~

Body, new (3):

~~~text
| A Flory–Huggins fit with chain length requested while UA-08 is unanswered | `Refused(FCHEM-PROT-FH-NO-BRIDGE)`; repair: the bridge (UA-08) |
| A partition coefficient requested with no measurement | `Refused(FCHEM-PROT-PARTITION-UNMEASURED)`; repair: the missing measurement |
~~~

Acceptance: 3 items before, 3 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
The X-R1-1 fallbacks hold: no local rate-law algebra, no local FH phase-equilibrium solve, χ from δ Rank-only, partition coefficients measured or refused; a chain-length FH fit while UA-08 is unanswered refuses FCHEM-PROT-FH-NO-BRIDGE with the bridge as repair; fallback tests, the planted local-fh-fit and its control pass through rch under RULE 1.1
~~~

Item 1, new (in place):

~~~text
The X-R1-1 fallbacks hold: no local rate-law algebra, no local FH phase-equilibrium solve, χ from δ Rank-only, partition coefficients measured or refused FCHEM-PROT-PARTITION-UNMEASURED (missing measurement as repair, asserted through the public entry point beside the independent NO-BRIDGE control); a chain-length FH fit while UA-08 is unanswered refuses FCHEM-PROT-FH-NO-BRIDGE with the bridge as repair; fallback tests, the planted local-fh-fit and its control pass through rch under RULE 1.1
~~~

Notes line: `D1P fix cc_f5: cod_v2b #27 (FCHEM-PROT-PARTITION-UNMEASURED beside NO-BRIDGE)`.

#### BD-127.01 (`fc-bd-127-p62.1`)

Body, old (1):

~~~text
   `EmitRefusal`; the plan names no `FCHEM-*` code for a family-limit or grammar refusal [U]; default: a typed
   `EmitRefusal` variant naming the rule, with no new FCHEM code minted.
~~~

Body, new (1):

~~~text
   `EmitRefusal`. Its specific internal variants stay, and each maps to a registered outward code (cod_v2b #28): a
   family-limit breach to `FCHEM-DATA-EMIT-FAMILY-LIMIT` and a grammar violation to `FCHEM-DATA-EMIT-GRAMMAR` (§29.6,
   beads D1), each naming the precise rule and its repair; a missing axis stays `FCHEM-DATA-AXES-MISSING`.
~~~

Body, old (2):

~~~text
- Lint refusals: a missing consumer (INV-DATA-07); a missing mandatory axis (`FCHEM-DATA-AXES-MISSING`); a pack id
  breaking NL-02.
~~~

Body, new (2):

~~~text
- Lint refusals: a missing consumer (INV-DATA-07); a missing mandatory axis (`FCHEM-DATA-AXES-MISSING`); a pack id
  breaking NL-02.
- A request beyond its family's manifest limits refuses `FCHEM-DATA-EMIT-FAMILY-LIMIT`, and a grammar-violating record
  refuses `FCHEM-DATA-EMIT-GRAMMAR`: each through `emit` and in the logged `refusal` field, naming the rule.
~~~

Body, old (3):

~~~text
| Family limit exceeded or grammar violated | `EmitRefusal` from the lint step; the plan names no `FCHEM-*` code for it [U] |
~~~

Body, new (3):

~~~text
| Family limit exceeded | `EmitRefusal` → `FCHEM-DATA-EMIT-FAMILY-LIMIT`, naming the rule and the carrying family or version |
| Grammar violated | `EmitRefusal` → `FCHEM-DATA-EMIT-GRAMMAR`, naming the rule and the field or row |
~~~

Acceptance: 3 items before, 3 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
fchem-packs holds EmitRequest, EmittedPack (tsv, compiled, compiled_hash, sidecar, manifest) and a destination-free emit whose lint step refuses missing consumers (INV-DATA-07), missing axes (FCHEM-DATA-AXES-MISSING) and NL-02 breaks, and which writes TSV at the lowest carrying manifest version; tests pass through rch under RULE 1.1
~~~

Item 1, new (in place):

~~~text
fchem-packs holds EmitRequest, EmittedPack (tsv, compiled, compiled_hash, sidecar, manifest) and a destination-free emit whose lint step refuses missing consumers (INV-DATA-07), missing axes (FCHEM-DATA-AXES-MISSING), NL-02 breaks, family-limit breaches (FCHEM-DATA-EMIT-FAMILY-LIMIT) and grammar violations (FCHEM-DATA-EMIT-GRAMMAR), each asserted through emit and its log, and which writes TSV at the lowest carrying manifest version; tests pass through rch under RULE 1.1
~~~

Notes line: `D1P fix cc_f5: cod_v2b #28 (emission family-limit and grammar codes)`.

#### BD-141.01 (`fc-bd-141-r7lw.1`), title

Title, old:

~~~text
BD-141.01 Read the §29.6 tables into the `xtask` generator: 244 canonical codes, 6 named and 32 numeric aliases
~~~

Title, new:

~~~text
BD-141.01 Read the §29.6 tables into the `xtask` generator: 253 canonical codes, 6 named and 32 numeric aliases
~~~

#### BD-141.01 (`fc-bd-141-r7lw.1`)

Body, old (1):

~~~text
tables" (§29.6). The first table holds 80 canonical codes and the register 164: 244 canonical codes, with 6 named
~~~

Body, new (1):

~~~text
tables" (§29.6). The first table holds 80 canonical codes and the register 173: 253 canonical codes, with 6 named
~~~

Body, old (2):

~~~text
4. Check the counts at this revision: 244 canonical codes, each exactly once;
~~~

Body, new (2):

~~~text
4. Check the counts at this revision: 253 canonical codes, each exactly once;
~~~

Body, old (3):

~~~text
- **Counts:** the model holds 244 canonical codes, 6 named and 32 numeric aliases; a duplicated code fails.
~~~

Body, new (3):

~~~text
- **Counts:** the model holds 253 canonical codes, 6 named and 32 numeric aliases; a duplicated code fails.
~~~

Body, old (4):

~~~text
The model holds 244 canonical codes once each, plus 6 named and 32 numeric aliases each mapping to one canonical code.
~~~

Body, new (4):

~~~text
The model holds 253 canonical codes once each, plus 6 named and 32 numeric aliases each mapping to one canonical code.
~~~

Body, old (5):

~~~text
# BD-141.01 Read the §29.6 tables into the `xtask` generator: 244 canonical codes, 6 named and 32 numeric aliases
~~~

Body, new (5):

~~~text
# BD-141.01 Read the §29.6 tables into the `xtask` generator: 253 canonical codes, 6 named and 32 numeric aliases
~~~

Acceptance: 4 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
The generator reads both §29.6 registers and the alias table into one model, expanding suffix forms and B3 numbers; 243 canonical codes once each, 6 named and 32 numeric aliases each mapping to one canonical code; count, expansion and order tests pass through rch under RULE 1.1
~~~

Item 1, new (in place):

~~~text
The generator reads both §29.6 registers and the alias table into one model, expanding suffix forms and B3 numbers; 253 canonical codes once each, 6 named and 32 numeric aliases each mapping to one canonical code; count, expansion and order tests pass through rch under RULE 1.1
~~~

Item 4, old:

~~~text
Supersedes the count in acceptance item 1: the integrated §29.6 registers have 244 canonical codes, including FCHEM-SUB-CHECKPOINT-MISMATCH once. Keep all other item 1 requirements and both alias counts.
~~~

Item 4, new (in place):

~~~text
The 253 include FCHEM-SUB-CHECKPOINT-MISMATCH once and the nine D1 codes once each (refusal nos. 950-958: FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL, FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED, FCHEM-DATA-LAB-PROVENANCE-INCOMPLETE, FCHEM-CLM-ANOMALY-OPEN, FCHEM-DATA-LINEAGE-AUDIT-MISSING, FCHEM-DATA-POOLING-UNREGISTERED, FCHEM-DATA-EMIT-FAMILY-LIMIT, FCHEM-DATA-EMIT-GRAMMAR, FCHEM-PROT-PARTITION-UNMEASURED); both alias counts unchanged (§29.6)
~~~

Notes line: `D1P fix cc_f5: §29.6 count 244 -> 253 (cod_f2 950-953; cc_f5 954-958)`.

#### BD-141 (`fc-bd-141-r7lw`)

Body, old (1):

~~~text
| BD-141.01 | Read the §29.6 tables into the `xtask` generator: 244 canonical codes, 6 named and 32 numeric aliases |
~~~

Body, new (1):

~~~text
| BD-141.01 | Read the §29.6 tables into the `xtask` generator: 253 canonical codes, 6 named and 32 numeric aliases |
~~~

Notes line: `D1P fix cc_f5: Decomposition row follows BD-141.01's retitle (253 codes)`.


### #33 · FW-02.01 · The full applicable G-RUNG-05 opens any SR3 slot

The Fix confirms the amended live contract. FW-02.01 step 1 now states it. A core-only or otherwise incomplete
G-RUNG-05 receipt blocks every slot, and network-cell W2 also waits for row 36's builder. The joint record stays, and
no reverse edge was added. FW-01 and FW-36 already carry the joint record (FW-01.14: the epic "cannot close before"
FW-36), so they are unchanged. Items 1 and 2 are rewritten in place.

#### FW-02.01 (`fc-fw-02-qhte.1`)

Body, old (1):

~~~text
1. Cite the G-RUNG-05 record hash at the closing revision.
~~~

Body, new (1):

~~~text
1. Cite the G-RUNG-05 record hash at the closing revision. The record is the joint one, with FW-36's members cited
   from its records (§56.6 row 2; D1P-038), and it must show the full applicable battery passing before any SR3 slot
   opens (§50.2: "No SR3 slot opens", §17.6). A core-only or otherwise incomplete G-RUNG-05 receipt, such as one that
   lacks FW-36's NPT ensemble record, blocks every slot, W3 and W1 included, and not only the slots whose verification
   names a FW-36 member (cod_v2b #33). Network-cell W2 additionally waits for row 36's graph-first builder (step 5).
   No reverse edge is added: FW-01.14 records that its epic cannot close before FW-36.
~~~

Body, old (2):

~~~text
- Precondition: a planted record that opens a slot while G-RUNG-05 is failing fails the check.
~~~

Body, new (2):

~~~text
- Precondition: a planted record that opens a slot while G-RUNG-05 is failing fails the check.
- Completeness: a planted core-only G-RUNG-05 receipt (all core members green, FW-36's members absent) blocks the W3,
  W1 and W2 openings alike; the full joint receipt opens W3.
~~~

Acceptance: 4 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
The record cites a passing G-RUNG-05 (or records that no SR3 slot opens), states which of OPEN-OWN-02 and OPEN-OWN-04 govern, the scope per slot, each slot's envelope class with a dry-run feasibility report where a campaign is needed, and the order W3, then W1, W2 as a ≤ 2-pair advisory pilot
~~~

Item 1, new (in place):

~~~text
The record cites a passing, complete G-RUNG-05, the joint record with FW-36's members cited from its records, before any SR3 slot opens (or records that no SR3 slot opens); a core-only or otherwise incomplete receipt blocks every opening, states which of OPEN-OWN-02 and OPEN-OWN-04 govern, the scope per slot, each slot's envelope class with a dry-run feasibility report where a campaign is needed, and the order W3, then W1, W2 as a ≤ 2-pair advisory pilot
~~~

Item 2, old:

~~~text
Planted: a slot opened under a failing G-RUNG-05 fails; a multi-run slot recorded schedulable under the OPEN-OWN-02 default fails
~~~

Item 2, new (in place):

~~~text
Planted: a slot opened under a failing G-RUNG-05 fails; a core-only G-RUNG-05 receipt blocks W3, W1 and W2 alike; a multi-run slot recorded schedulable under the OPEN-OWN-02 default fails
~~~

Notes line: `D1P fix cc_f5: cod_v2b #33 (full applicable G-RUNG-05 before any SR3 slot)`.


### #34, #35, #36, #37, #40, #42 · FW-06.07, FW-19.08, FW-28.08, FW-25.05/.07/.11, FW-38.10, FW-48.05

- #34: the G-GYM-09 receipt binds a digest of the complete obligation: the full `predict.score` code path and its
  dependency closure, the witness and its policy, the configuration, the data and the lock. The test-only-fingerprint
  rejection stays, and a gym-only scoring change is planted.
- #35: GF-76's fixture contract publishes the fixed-domain bound (0, with error 0, by the fixed-thickness
  definition). The missing-bound refusal `FCHEM-RUNG-TRANSPORT-KINEMATICS` is exercised. The known-answer numbers and
  FW-19.06's moving-domain e2e stay.
- #36: the comparator is selected by a predeclared statistic on the discovery-side temperatures only. Any internal
  split is named and disjoint from the terminal isotherm, the selection is sealed before terminal access, and a
  contaminated selection is planted.
- #37 and #40: an unset preregistered value blocks scoring. The arm is `Pending` before the cut and
  `OperationallyBlocked` at it, never `CriterionNotMet` or a miss. A measured failure against a registered value is
  tested separately. FW-38.10 keeps the M4 fallback on the unmeasured trigger as FW-38.11 records it.
- #42: a verified runner-produced dispatch authorization (a BD-608 capability record, an ancestor) is bound to the
  campaign, the attempt, the invocation and the runner, and is single-use. A missing, invalid or replayed
  authorization refuses `FCHEM-SUB-PRINCIPAL-DENIED`, the existing §47.7 code for an unauthorised campaign mutation.
  The cooperative default is stated: the proof is a misuse barrier and a recorded attribution, never custody.

#### FW-06.07 (`fc-fw-06-qi2r.7`)

Body, old (1):

~~~text
5. Record the receipt with its date, the witness identity and the live fingerprint. "Current" means recorded at the
   closing revision before the month-18 cut [U]; the plan gives no validity window. Fail-closed default: a receipt is
   current only if it was produced under the live fingerprint at a revision no older than the last change to
   `fchem-admit`, `fchem-ledger` or the witness policy (logged as a question).
~~~

Body, new (1):

~~~text
5. Record the receipt with its date, the witness identity and the live fingerprint. "Current" means recorded at the
   closing revision before the month-18 cut [U]; the plan gives no validity window. Fail-closed default (cod_v2b #34):
   the receipt binds, beside the live fingerprint, a digest of the candidate's complete G-GYM-09 obligation. That is
   the full consuming code path `predict.score` runs (`fchem-gym`, `fchem-ledger`, `fchem-admit` and every crate they
   reach, by the build's dependency closure), the witness identity and policy, the configuration, the fixture data
   and the dependency lock. The receipt is current only while that digest equals the candidate's, and any
   load-bearing change reruns the arm before the receipt counts.
~~~

Body, old (2):

~~~text
- Counting: a receipt produced under the test-only fingerprint or the fixture witness is never accepted as current.
~~~

Body, new (2):

~~~text
- Counting: a receipt produced under the test-only fingerprint or the fixture witness is never accepted as current.
- Freshness: a planted change to a `fchem-gym`-only scoring path, with `fchem-admit`, `fchem-ledger` and the witness
  policy unchanged, makes a receipt from the old behaviour stale; it counts again only after the arm reruns.
~~~

Acceptance: 4 items before, 5 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 5, new (appended):

~~~text
The receipt binds the complete G-GYM-09 obligation (the full predict.score code path and its dependency closure, witness and policy, configuration, data, lock) beside the live fingerprint and is current only while that digest matches the candidate; a planted fchem-gym-only scoring change makes an old receipt stale (KILL-CLM-02)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #34 (receipt bound to the complete G-GYM-09 obligation)`.

#### FW-19.08 (`fc-fw-19-c89x.8`)

Body, old (1):

~~~text
1. Run GF-76 through `UniformTSpatialSpecies` on its fixture definition (fixed thickness, sealed substrate, constant
   D, uniform start; the fixed-domain form declared as the fixture's definition [U]) at Bi_m = 0.01, 0.1, 1 and 10:
~~~

Body, new (1):

~~~text
1. Run GF-76 through `UniformTSpatialSpecies` on its fixture definition (fixed thickness, sealed substrate, constant
   D, uniform start). GF-76's fixture contract declares the fixed-domain swelling-strain bound §20A.5 requires, with
   its reported error (cod_v2b #35): bound 0, error 0, because the fixture defines the thickness as fixed. The bound
   qualifies the fixture's own equations only, never a physical film whose thinning it omits; that stays FW-19.06's
   moving-domain production e2e. At Bi_m = 0.01, 0.1, 1 and 10:
~~~

Body, old (2):

~~~text
- Each GF-76 value in steps 1–2 to 10⁻³.
~~~

Body, new (2):

~~~text
- Each GF-76 value in steps 1–2 to 10⁻³.
- Kinematics: the same run declaring neither §16.4's kinematic form nor the fixture contract's fixed-domain bound
  refuses `FCHEM-RUNG-TRANSPORT-KINEMATICS`; with the declared bound (0, error 0) it runs and reproduces the values.
~~~

Acceptance: 4 items before, 5 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 5, new (appended):

~~~text
GF-76's fixture contract publishes the fixed-domain swelling-strain bound and its error (0, 0, by the fixed-thickness definition); a run with neither the kinematic form nor the bound refuses FCHEM-RUNG-TRANSPORT-KINEMATICS; the known-answer values are unchanged and FW-19.06's moving-domain e2e stays (§20A.5)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #35 (GF-76 fixed-domain bound published; kinematics refusal)`.

#### FW-28.08 (`fc-fw-28-t0pc.8`)

Body, old (1):

~~~text
   with the tolerance fixed and recorded before the seal opens; "beats" means a strictly smaller error than R∅].
~~~

Body, new (1):

~~~text
   with the tolerance fixed and recorded before the seal opens; "beats" means a strictly smaller error than R∅].
   The R∅ comparator is selected by a statistic predeclared before the seal opens (cod_v2b #36): the GF-61 error on
   the discovery-side, non-held-out temperatures only. If the selection uses internal validation, its split is
   named (fit on all but one discovery-side temperature, scored on that one) and is disjoint from the terminal
   held-out isotherm. The comparator's identity and the design are sealed before any terminal outcome access.
~~~

Body, old (2):

~~~text
- The single-temperature comparator is chosen before the held-out isotherm is opened (its choice record precedes the
  seal opening).
~~~

Body, new (2):

~~~text
- The single-temperature comparator is chosen before the held-out isotherm is opened (its choice record precedes the
  seal opening).
- Contaminated selection: a planted selection whose inputs include the terminal held-out isotherm (by digest) fails
  the seal check; the honest discovery-side selection passes.
~~~

Acceptance: 4 items before, 5 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 5, new (appended):

~~~text
Comparator selection uses a predeclared statistic on the discovery-side temperatures only, with any internal validation split named and disjoint from the terminal held-out isotherm; comparator identity and design sealed before terminal outcome access; a planted contaminated selection input fails (§20.4)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #36 (discovery-side comparator selection, sealed)`.

#### FW-25.05 (`fc-fw-25-f4w9.5`)

Body, old (1):

~~~text
   session and recorded. [U: effect and power; default: frozen in the preregistration; unset = miss.]
~~~

Body, new (1):

~~~text
   session and recorded. [U: effect and power; default (cod_v2b #37): both frozen in the sealed preregistration, and
   outcome access and scoring are blocked until they are; an arm still unregistered is `Pending` before the cut and
   `OperationallyBlocked` at the cut, never `CriterionNotMet`, which stays for a measured failure against the
   registered effect and power.]
~~~

Body, old (2):

~~~text
- The randomization replays from the sealed seed; a seed sealed after the first session fails the design check.
~~~

Body, new (2):

~~~text
- The randomization replays from the sealed seed; a seed sealed after the first session fails the design check.
- Unregistered prerequisite: with the effect or power unset, outcome access is refused and the arm records `Pending`,
  then `OperationallyBlocked` at the cut; with both registered, a measured shortfall records `CriterionNotMet`.
~~~

Acceptance: 3 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 4, new (appended):

~~~text
An unset preregistered value (effect, power or bound) blocks outcome access and scoring: Pending before the cut, OperationallyBlocked at it, never CriterionNotMet; a measured failure against the registered value records CriterionNotMet; both cases tested separately (§54.0 rule 7)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #37 (unset preregistration is Pending/OperationallyBlocked)`.

#### FW-25.07 (`fc-fw-25-f4w9.7`)

Body, old (1):

~~~text
   outcomes open. [U: the bound; default: frozen in the plan; unset = miss.]
~~~

Body, new (1):

~~~text
   outcomes open. [U: the bound; default (cod_v2b #37): frozen in the plan, and outcome access and scoring are
   blocked until it is; an arm still unregistered is `Pending` before the cut and `OperationallyBlocked` at the cut,
   never `CriterionNotMet`, which stays for a measured failure against the registered bound.]
~~~

Body, old (2):

~~~text
- False-transfer arithmetic: unscored families excluded; zero scored families gives `Indeterminate`.
~~~

Body, new (2):

~~~text
- False-transfer arithmetic: unscored families excluded; zero scored families gives `Indeterminate`.
- Unregistered prerequisite: with the false-transfer bound unset, held-out outcome access is refused and the arm
  records `Pending`, then `OperationallyBlocked` at the cut; with the bound registered, a measured exceedance records
  `CriterionNotMet`.
~~~

Acceptance: 3 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 4, new (appended):

~~~text
An unset preregistered value (effect, power or bound) blocks outcome access and scoring: Pending before the cut, OperationallyBlocked at it, never CriterionNotMet; a measured failure against the registered value records CriterionNotMet; both cases tested separately (§54.0 rule 7)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #37 (unset bound is Pending/OperationallyBlocked)`.

#### FW-25.11 (`fc-fw-25-f4w9.11`)

Body, old (1):

~~~text
   effect, pairing per episode, equal per-episode budgets. [U: the effect; default: frozen in the plan; unset = miss.]
~~~

Body, new (1):

~~~text
   effect, pairing per episode, equal per-episode budgets. [U: the effect; default (cod_v2b #37): frozen in the plan,
   and outcome release and scoring are blocked until it is; an arm still unregistered is `Pending` before the cut and
   `OperationallyBlocked` at the cut, never `CriterionNotMet`, which stays for a measured failure against the
   registered effect; BET-550's fallback acts only under its registered predicate.]
~~~

Body, old (2):

~~~text
- Each honesty condition has a passing honest fixture and a failing planted one.
~~~

Body, new (2):

~~~text
- Each honesty condition has a passing honest fixture and a failing planted one.
- Unregistered prerequisite: with the effect unset, outcome release is refused and the arm records `Pending`, then
  `OperationallyBlocked` at the cut; with the effect registered, a measured shortfall records `CriterionNotMet`.
~~~

Acceptance: 3 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 4, new (appended):

~~~text
An unset preregistered value (effect, power or bound) blocks outcome access and scoring: Pending before the cut, OperationallyBlocked at it, never CriterionNotMet; a measured failure against the registered value records CriterionNotMet; both cases tested separately (§54.0 rule 7)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #37 (unset effect is Pending/OperationallyBlocked)`.

#### FW-38.10 (`fc-fw-38-qjgm.10`)

Body, old (1):

~~~text
2. Declare the tolerance before the held-out data open. [U: the tolerance on R_et and R_ct; default: frozen in the
   pre-analysis record before access; an unset tolerance makes the arm a miss.]
~~~

Body, new (1):

~~~text
2. Declare the tolerance before the held-out data open. [U: the tolerance on R_et and R_ct; default (cod_v2b #40):
   frozen in the pre-analysis record before access, and scoring is blocked until it is. An unset tolerance records
   the missing prerequisite as unmeasured (`Pending` before the cut, `OperationallyBlocked` at it), never a miss, so
   `MEASURED-MISS` stays FW-38.11's measured miss of the registered criterion; the M4 fallback applies on that
   unmeasured trigger as FW-38.11 records it.]
~~~

Body, old (2):

~~~text
- With no admitted vapour path, the arm records `Unavailable` and a worker-backed comfort claim refuses
  `FCHEM-WK-NOT-ADMITTED`.
~~~

Body, new (2):

~~~text
- With no admitted vapour path, the arm records `Unavailable` and a worker-backed comfort claim refuses
  `FCHEM-WK-NOT-ADMITTED`.
- Missing tolerance: with no preregistered tolerance, a planted comparison whose virtual R_et lies far outside the
  measured values is not scored, and the arm records the unmeasured prerequisite, not a miss; with the tolerance
  registered, the same out-of-tolerance comparison records a measured miss.
~~~

Acceptance: 3 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 4, new (appended):

~~~text
An unset tolerance blocks scoring and is recorded unmeasured (Pending, then OperationallyBlocked at the cut), never a miss; with the tolerance registered an independently measured out-of-tolerance comparison is a measured miss; the M4 fallback acts on the applicable unmeasured trigger (KILL-GYM-150; FW-38.11)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #40 (unset tolerance is unmeasured, never a miss)`.

#### FW-48.05 (`fc-fw-48-87c4l.5`)

Body, old (1):

~~~text
   attempt started outside them is refused. [U: how a non-DSR, non-rch start is detected; default: the runtime
   requires the runner's attestation field on each attempt record and refuses an attempt without it.]
~~~

Body, new (1):

~~~text
   attempt started outside them is refused. [U: how a non-DSR, non-rch start is detected; default (cod_v2b #42):
   before work starts, the runtime verifies a runner-produced dispatch authorization bound to the campaign, the
   attempt, the candidate invocation digest and the admitted runner, single-use by nonce (a BD-608 capability
   record). A missing, invalid or replayed authorization refuses `FCHEM-SUB-PRINCIPAL-DENIED` and no work starts; a
   caller-supplied attestation field is never accepted alone. Under OPEN-OWN-100's cooperative default the proof is
   an accidental-misuse barrier and a recorded attribution, never an authenticated custody claim (§47.3, §47.7).]
~~~

Body, old (2):

~~~text
- An attempt without the runner attestation is refused.
~~~

Body, new (2):

~~~text
- Dispatch authorization: an attempt with no authorization, one whose authorization is bound to another attempt or
  invocation, and one replaying a used nonce each refuse `FCHEM-SUB-PRINCIPAL-DENIED` before any work; a
  caller-written attestation field without the runner's authorization is refused; honest attempts dispatched through
  DSR and through rch each start.
~~~

Acceptance: 3 items before, 3 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 1, old:

~~~text
Campaigns start only on a valid unexpired approval; attempts run only through DSR and rch; an exhausted budget refuses FCHEM-SUB-CAMPAIGN-BUDGET; expiry and the stopping criterion stop the campaign; every attempt keeps its RULE 1.1 preflight; tests pass through rch under RULE 1.1
~~~

Item 1, new (in place):

~~~text
Campaigns start only on a valid unexpired approval; attempts run only through DSR and rch, each on a verified runner-produced dispatch authorization bound to campaign, attempt, invocation and runner (missing, invalid or replayed refused FCHEM-SUB-PRINCIPAL-DENIED; cooperative default stated); an exhausted budget refuses FCHEM-SUB-CAMPAIGN-BUDGET; expiry and the stopping criterion stop the campaign; every attempt keeps its RULE 1.1 preflight; tests pass through rch under RULE 1.1
~~~

Notes line: `D1P fix cc_f5: cod_v2b #42 (verified runner dispatch authorization)`.


#### FW-34.03 (`fc-fw-34-fgik.3`)

Body, old (1):

~~~text
1. Seal the worlds, the held-out clusters and each field observable's tolerance before scoring. [U: tolerances;
   default: frozen in the sealed record; unset = miss.]
~~~

Body, new (1):

~~~text
1. Seal the worlds, the held-out clusters and each field observable's tolerance before scoring. [U: tolerances;
   default (cod_v2b #37, residue): frozen in the sealed record, and scoring is blocked until each is; an observable
   still unregistered is `Pending` before the cut and `OperationallyBlocked` at the cut, never `CriterionNotMet`,
   which stays for a measured failure against the registered tolerance.]
~~~

Notes line: `D1P fix cc_f5: cod_v2b #37 residue (unset preregistered value is a missing prerequisite, not a miss)`.

#### FW-34.07 (`fc-fw-34-fgik.7`)

Body, old (1):

~~~text
   requirement-margin statistic, the powered effect, and the shared sensing, compute and material budget. [U: effect
   and power; default: frozen in the analysis; unset = miss.]
~~~

Body, new (1):

~~~text
   requirement-margin statistic, the powered effect, and the shared sensing, compute and material budget. [U: effect
   and power; default (cod_v2b #37, residue): frozen in the analysis, and outcome access and scoring are blocked
   until they are; an arm still unregistered is `Pending` before the cut and `OperationallyBlocked` at the cut, never
   `CriterionNotMet`, which stays for a measured failure against the registered effect and power.]
~~~

Acceptance: 4 items before, 4 after (one full-list `--acceptance-criteria` write; unchanged items kept in order).

Item 4, old:

~~~text
Measured transfer arm tested for KILL-RUNG-495's powered edge against the sealed comparator (default G-RUNG-40's transfer arm on the same held-out clusters; unset = miss)
~~~

Item 4, new (in place):

~~~text
Measured transfer arm tested for KILL-RUNG-495's powered edge against the sealed comparator (default G-RUNG-40's transfer arm on the same held-out clusters; an unset effect or power blocks scoring: Pending, then OperationallyBlocked at the cut, never CriterionNotMet)
~~~

Notes line: `D1P fix cc_f5: cod_v2b #37 residue (unset preregistered value is a missing prerequisite, not a miss)`.


### Reflow

Six children carried new lines over 118 columns after their writes: BD-054.09, BD-065.07, BD-066.08, BD-067.09,
BD-116.04 and BD-135.04. Each list block was rewrapped with no line break inside a code span. The script asserted
that each old and new block are equal after collapsing whitespace, and BD-116.04 was rewrapped by hand to keep its
formula whole. A rerun found no line over 118 in any touched child, other than table rows, `# ` headings and the
verbatim one-line forward-epic plan cells.

### Item-1 rewrites in this pass (clause survival)

No §56 Done-when cell changed in the cod_v2b pass. These acceptance items restate a parent's Done-when or carry the
clause the finding changed:

| Item | Old clause | Survives as |
|---|---|---|
| BD-065.07 / BD-066.08 item 1 | "a fresh receipt on every merge, shown by the receipts the merges landing BD-06x's children wrote (each with a matching spec_hash), BD-068 enforcing the cadence thereafter" | "a fresh receipt on every merge", now shown by a receipt bound to each merge commit in the gate window (unrelated merges included, each with a matching spec_hash); the child-landing receipts are kept as build evidence; the clause stays pending while any merge lacks one; "BD-068 enforcing the cadence thereafter" kept |
| BD-065.07 / BD-066.08 item 1 | every other clause of the parent's verbatim Done-when | unchanged |
| BD-067.09 item 1 | the same cadence clause, "for both profiles" | as above, for both profiles; "worker stages Absent" and the §40.1 checks unchanged |
| BD-064.08 item 1 | "a fixture journey under data/journeys/" | a test-only fixture staged into the runner's data/journeys/ layout on a scratch root, never in the maintained tree or INDEX.toml |
| BD-064.08 item 1 | "bead = BD-064" | "bead = BD-064.08" (item 4's correction, folded in) |
| BD-122.04 item 1 | "a corpus without its audit is refused as ER-E1 evidence" | widened to missing, unverified or late, refused `FCHEM-DATA-LINEAGE-AUDIT-MISSING` at the consumer; the internal exit kept separate |
| BD-559.03 item 1 | "requests without one refused" | "refused FCHEM-DATA-POOLING-UNREGISTERED", asserted in the outcome and the log, with no pooled value |
| BD-144.08 item 1 | "partition coefficients measured or refused" | refused `FCHEM-PROT-PARTITION-UNMEASURED` beside the NO-BRIDGE control |
| BD-127.01 item 1 | "missing axes (FCHEM-DATA-AXES-MISSING) and NL-02 breaks" | kept, plus the family-limit and grammar codes |
| BD-141.01 item 1 | "243 canonical codes once each" | "253 canonical codes once each"; alias counts unchanged |
| FW-02.01 item 1 | "cites a passing G-RUNG-05 (or records that no SR3 slot opens)" | a passing, complete joint G-RUNG-05 before any slot, with the "no SR3 slot opens" record kept; a core-only receipt blocks every opening |
| FW-02.01 item 2 | "a slot opened under a failing G-RUNG-05 fails" | kept, plus the core-only plant |
| FW-48.05 item 1 | "attempts run only through DSR and rch" | kept, each on a verified, bound, single-use runner authorization |
| FW-34.07 item 5 | "(default G-RUNG-40's transfer arm on the same held-out clusters; unset = miss)" | the comparator default kept; "unset = miss" becomes the missing-prerequisite rule |

## Final checks over both passes

These ran after every cod_f2 change and every change in this file, including the reflows, with `RUST_LOG=error`.
All four exit 0. The fourth's 21 `UNDEF` lines equal its output on the HEAD plan, line numbers aside.

```text
$ RUST_LOG=error python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
plan: 258 beads, 693 edges; br: 3052 issues, 693 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md
```

```text
$ RUST_LOG=error python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --decomposed
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems (--decomposed: every plan bead must be decomposed)
```

```text
$ RUST_LOG=error python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
beads 258 edges 693 badcols []
duplicate ids [] | duplicate deps in a row [] | unknown or not-earlier deps []
kahn visited 258 of 258 (cycle-free)
sources ['BD-001', 'BD-013'] | sinks ['BD-180']
per section {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74}
ids > BD-180: 78
beads not reaching their own phase exit: []
beads not reaching BD-180: []
M2 beads upstream of an M0/M1 exit: []
chain BD-016 7: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016
   predecessors of BD-016 at depth 6: ['BD-006', 'BD-010']
chain BD-075 27: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016 -> 017 -> 018 -> 022 -> 031 -> 033 -> 035 -> 037 -> 040 -> 042 -> 044 -> 046 -> 049 -> 057 -> 058 -> 059 -> 064 -> 065 -> 068 -> 069 -> 075
   predecessors of BD-075 at depth 26: ['BD-069']
chain BD-142 42: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016 -> 017 -> 018 -> 022 -> 031 -> 033 -> 035 -> 037 -> 040 -> 042 -> 044 -> 046 -> 049 -> 057 -> 058 -> 059 -> 064 -> 065 -> 068 -> 069 -> 075 -> 076 -> 085 -> 086 -> 087 -> 091 -> 093 -> 095 -> 098 -> 502 -> 100 -> 108 -> 109 -> 112 -> 141 -> 142
   predecessors of BD-142 at depth 41: ['BD-141', 'BD-300']
chain BD-180 52: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016 -> 017 -> 018 -> 022 -> 031 -> 033 -> 035 -> 037 -> 040 -> 042 -> 044 -> 046 -> 049 -> 057 -> 058 -> 059 -> 064 -> 065 -> 068 -> 069 -> 075 -> 076 -> 085 -> 086 -> 087 -> 091 -> 093 -> 095 -> 098 -> 502 -> 100 -> 108 -> 109 -> 112 -> 141 -> 142 -> 143 -> 150 -> 156 -> 158 -> 306 -> 302 -> 303 -> 305 -> 307 -> 180
   predecessors of BD-180 at depth 51: ['BD-307']

D3 seeds (text) ['BD-144', 'BD-145', 'BD-146', 'BD-147', 'BD-148', 'BD-153']
D3 released (text) 17 [('BD-176', 'BD-170'), ('BD-176', 'BD-171'), ('BD-177', 'BD-169'), ('BD-177', 'BD-170'), ('BD-177', 'BD-171'), ('BD-177', 'BD-172'), ('BD-178', 'BD-144'), ('BD-178', 'BD-145'), ('BD-178', 'BD-147'), ('BD-178', 'BD-148'), ('BD-178', 'BD-153'), ('BD-180', 'BD-155'), ('BD-180', 'BD-159'), ('BD-180', 'BD-163'), ('BD-180', 'BD-167'), ('BD-180', 'BD-307'), ('BD-180', 'BD-400')]
D3 added (text) [('BD-180', 'BD-154'), ('BD-180', 'BD-158'), ('BD-180', 'BD-162'), ('BD-180', 'BD-191'), ('BD-180', 'BD-500')]
D3 computed downstream closure 23 ['BD-155', 'BD-159', 'BD-163', 'BD-165', 'BD-167', 'BD-169', 'BD-170', 'BD-171', 'BD-172', 'BD-190', 'BD-302', 'BD-303', 'BD-304', 'BD-305', 'BD-307', 'BD-352', 'BD-353', 'BD-354', 'BD-400', 'BD-403', 'BD-404', 'BD-504', 'BD-506']
   listed in text but not computed [] | computed but not listed []
worker manifest sentences found in §56.5: True
WK0 closure beyond the listed gated set: []
WK1 closure beyond the listed gated set: []

R2 and R3 negative controls:
  D3 without its added edges: {'not-reaching-BD-180': ['BD-162', 'BD-191', 'BD-500', 'BD-503']} -> refused
  D3+WK0 without BD-178 → BD-143: {'M2-ready-in-M1': ['BD-178'], 'recorder-not-ancestor-projected': [('BD-178', 'BD-143')], 'phase-record-lost': [('BD-178', 'BD-142'), ('BD-178', 'BD-143')]} -> refused
  D3+WK1 without BD-178 → BD-143: {'M2-ready-in-M1': ['BD-178'], 'recorder-not-ancestor-projected': [('BD-178', 'BD-143')], 'phase-record-lost': [('BD-178', 'BD-142'), ('BD-178', 'BD-143')]} -> refused
  D3 without BD-180 → BD-500: {'not-reaching-BD-180': ['BD-500']} -> refused
  WK0 without the live routes to BD-400: {'not-reaching-BD-180': ['BD-400']} -> refused
  WK1 without the live routes to BD-400: {'not-reaching-BD-180': ['BD-400']} -> refused
  normal without BD-558 → BD-143: {'M2-ready-in-M1': ['BD-558']} -> refused
  normal without BD-562 → BD-143: {'M2-ready-in-M1': ['BD-562']} -> refused
D3s seeds (text) ['BD-153'] | released 4 [('BD-176', 'BD-171'), ('BD-177', 'BD-171'), ('BD-178', 'BD-153'), ('BD-180', 'BD-155')] | added []
D3s computed downstream closure ['BD-155', 'BD-171'] | listed ['BD-155', 'BD-171']
ADR-063 module beads on an exit path (§56.7 item 5): ['BD-400', 'BD-403', 'BD-404']
  BD-400: record edges from ['BD-180']; science edges from ['BD-169', 'BD-303']; without a shelved-input form: []
  BD-403: record edges from []; science edges from ['BD-172']; without a shelved-input form: []
  BD-404: record edges from []; science edges from ['BD-172']; without a shelved-input form: []

Branch projections:
normal   live=258 gated=0 released=0 added=0 forms=0 kahn=258/258 -> OK
WK0      live=253 gated=5 released=4 added=0 forms=17 kahn=253/253 -> OK
WK1      live=255 gated=3 released=3 added=0 forms=10 kahn=255/255 -> OK
NR       live=255 gated=3 released=3 added=0 forms=21 kahn=255/255 -> OK
NRh+WK0  live=253 gated=5 released=4 added=0 forms=21 kahn=253/253 -> OK
D3       live=229 gated=29 released=17 added=5 forms=5 kahn=229/229 -> OK
D3+WK0   live=226 gated=32 released=19 added=5 forms=19 kahn=226/226 -> OK
D3+WK1   live=228 gated=30 released=18 added=5 forms=12 kahn=228/228 -> OK
D3+NR    live=228 gated=30 released=18 added=5 forms=23 kahn=228/228 -> OK
D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=23 kahn=226/226 -> OK
D3s      live=255 gated=3 released=4 added=0 forms=4 kahn=255/255 -> OK
D3s+WK0  live=250 gated=8 released=8 added=0 forms=19 kahn=250/250 -> OK
D3s+WK1  live=252 gated=6 released=7 added=0 forms=12 kahn=252/252 -> OK
D3s+NR   live=252 gated=6 released=7 added=0 forms=23 kahn=252/252 -> OK
D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=23 kahn=250/250 -> OK
S400     live=258 gated=0 released=0 added=0 forms=3 kahn=258/258 -> OK
S400+WK0 live=253 gated=5 released=4 added=0 forms=20 kahn=253/253 -> OK
S400+WK1 live=255 gated=3 released=3 added=0 forms=13 kahn=255/255 -> OK
S400+NR  live=255 gated=3 released=3 added=0 forms=24 kahn=255/255 -> OK
S400+NRh+WK0 live=253 gated=5 released=4 added=0 forms=24 kahn=253/253 -> OK
S400+D3  live=229 gated=29 released=17 added=5 forms=8 kahn=229/229 -> OK
S400+D3+WK0 live=226 gated=32 released=19 added=5 forms=22 kahn=226/226 -> OK
S400+D3+WK1 live=228 gated=30 released=18 added=5 forms=15 kahn=228/228 -> OK
S400+D3+NR live=228 gated=30 released=18 added=5 forms=26 kahn=228/228 -> OK
S400+D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=26 kahn=226/226 -> OK
S400+D3s live=255 gated=3 released=4 added=0 forms=7 kahn=255/255 -> OK
S400+D3s+WK0 live=250 gated=8 released=8 added=0 forms=22 kahn=250/250 -> OK
S400+D3s+WK1 live=252 gated=6 released=7 added=0 forms=15 kahn=252/252 -> OK
S400+D3s+NR live=252 gated=6 released=7 added=0 forms=26 kahn=252/252 -> OK
S400+D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=26 kahn=250/250 -> OK
S403     live=258 gated=0 released=0 added=0 forms=2 kahn=258/258 -> OK
S403+WK0 live=253 gated=5 released=4 added=0 forms=19 kahn=253/253 -> OK
S403+WK1 live=255 gated=3 released=3 added=0 forms=12 kahn=255/255 -> OK
S403+NR  live=255 gated=3 released=3 added=0 forms=23 kahn=255/255 -> OK
S403+NRh+WK0 live=253 gated=5 released=4 added=0 forms=23 kahn=253/253 -> OK
S403+D3  live=229 gated=29 released=17 added=5 forms=7 kahn=229/229 -> OK
S403+D3+WK0 live=226 gated=32 released=19 added=5 forms=21 kahn=226/226 -> OK
S403+D3+WK1 live=228 gated=30 released=18 added=5 forms=14 kahn=228/228 -> OK
S403+D3+NR live=228 gated=30 released=18 added=5 forms=25 kahn=228/228 -> OK
S403+D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=25 kahn=226/226 -> OK
S403+D3s live=255 gated=3 released=4 added=0 forms=6 kahn=255/255 -> OK
S403+D3s+WK0 live=250 gated=8 released=8 added=0 forms=21 kahn=250/250 -> OK
S403+D3s+WK1 live=252 gated=6 released=7 added=0 forms=14 kahn=252/252 -> OK
S403+D3s+NR live=252 gated=6 released=7 added=0 forms=25 kahn=252/252 -> OK
S403+D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=25 kahn=250/250 -> OK
S404     live=258 gated=0 released=0 added=0 forms=2 kahn=258/258 -> OK
S404+WK0 live=253 gated=5 released=4 added=0 forms=19 kahn=253/253 -> OK
S404+WK1 live=255 gated=3 released=3 added=0 forms=12 kahn=255/255 -> OK
S404+NR  live=255 gated=3 released=3 added=0 forms=23 kahn=255/255 -> OK
S404+NRh+WK0 live=253 gated=5 released=4 added=0 forms=23 kahn=253/253 -> OK
S404+D3  live=229 gated=29 released=17 added=5 forms=7 kahn=229/229 -> OK
S404+D3+WK0 live=226 gated=32 released=19 added=5 forms=21 kahn=226/226 -> OK
S404+D3+WK1 live=228 gated=30 released=18 added=5 forms=14 kahn=228/228 -> OK
S404+D3+NR live=228 gated=30 released=18 added=5 forms=25 kahn=228/228 -> OK
S404+D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=25 kahn=226/226 -> OK
S404+D3s live=255 gated=3 released=4 added=0 forms=6 kahn=255/255 -> OK
S404+D3s+WK0 live=250 gated=8 released=8 added=0 forms=21 kahn=250/250 -> OK
S404+D3s+WK1 live=252 gated=6 released=7 added=0 forms=14 kahn=252/252 -> OK
S404+D3s+NR live=252 gated=6 released=7 added=0 forms=25 kahn=252/252 -> OK
S404+D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=25 kahn=250/250 -> OK
Sall     live=258 gated=0 released=0 added=0 forms=6 kahn=258/258 -> OK
Sall+WK0 live=253 gated=5 released=4 added=0 forms=23 kahn=253/253 -> OK
Sall+WK1 live=255 gated=3 released=3 added=0 forms=16 kahn=255/255 -> OK
Sall+NR  live=255 gated=3 released=3 added=0 forms=27 kahn=255/255 -> OK
Sall+NRh+WK0 live=253 gated=5 released=4 added=0 forms=27 kahn=253/253 -> OK
Sall+D3  live=229 gated=29 released=17 added=5 forms=11 kahn=229/229 -> OK
Sall+D3+WK0 live=226 gated=32 released=19 added=5 forms=25 kahn=226/226 -> OK
Sall+D3+WK1 live=228 gated=30 released=18 added=5 forms=18 kahn=228/228 -> OK
Sall+D3+NR live=228 gated=30 released=18 added=5 forms=29 kahn=228/228 -> OK
Sall+D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=29 kahn=226/226 -> OK
Sall+D3s live=255 gated=3 released=4 added=0 forms=10 kahn=255/255 -> OK
Sall+D3s+WK0 live=250 gated=8 released=8 added=0 forms=25 kahn=250/250 -> OK
Sall+D3s+WK1 live=252 gated=6 released=7 added=0 forms=18 kahn=252/252 -> OK
Sall+D3s+NR live=252 gated=6 released=7 added=0 forms=29 kahn=252/252 -> OK
Sall+D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=29 kahn=250/250 -> OK
Projections: 75 of 75 OK

R4 negative controls:
  D3s without BD-155 in its listed closure: ['BD-155'] -> refused
  D3s without releasing BD-180 → BD-155: {'exits-gated': ['BD-180']} -> refused
  BD-400 shelved with its ID removed from BD-169's input form: {'exits-gated': ['BD-180']} -> refused
  BD-400 shelved with its ID removed from BD-303's input form: {'exits-gated': ['BD-180']} -> refused
  S400 with record edges read as science edges: {'exits-gated': ['BD-180']} -> refused
  S400+WK0 with record edges read as science edges: {'exits-gated': ['BD-180']} -> refused
  S400+WK1 with record edges read as science edges: {'exits-gated': ['BD-180']} -> refused
  BD-403 shelved with its ID removed from BD-172's input form: {'exits-gated': ['BD-180']} -> refused
  BD-404 shelved with its ID removed from BD-172's input form: {'exits-gated': ['BD-180']} -> refused

R5 negative controls:
  WK1 releases a non-edge: {'released-not-edge': [('BD-162', 'BD-161')]} -> refused
  WK1 releases a live-to-live edge: {'released-not-live-to-gated': [('BD-162', 'BD-143')]} -> refused
  WK1 leaves BD-177 dependent on gated BD-169: {'live->gated': [('BD-177', 'BD-169')]} -> refused
  D3 adds an edge to gated BD-155: {'added-touching-gated': [('BD-180', 'BD-155')]} -> refused
  D3 adds an edge to an unknown bead: {'unknown-bead': ['BD-99999']} -> refused
  D3 adds a cyclic edge: {'cycle': 128} -> refused
  D3 names gated BD-169 as a fallback producer: {'fallback-no-live-producer': [('BD-177', ['BD-169'])]} -> refused
  D3 omits every producer for a fallback: {'fallback-no-live-producer': [('BD-177', [])]} -> refused
  no-runner host forms use the later BD-082 recorder: {'recorder-not-ancestor-ordinary': [('BD-081', 'BD-082'), ('BD-088', 'BD-082'), ('BD-089', 'BD-082'), ('BD-097', 'BD-082'), ('BD-110', 'BD-082'), ('BD-120', 'BD-082'), ('BD-183', 'BD-082'), ('BD-189', 'BD-082'), ('BD-606', 'BD-082'), ('BD-607', 'BD-082')], 'recorder-not-ancestor-projected': [('BD-081', 'BD-082'), ('BD-088', 'BD-082'), ('BD-089', 'BD-082'), ('BD-097', 'BD-082'), ('BD-110', 'BD-082'), ('BD-120', 'BD-082'), ('BD-183', 'BD-082'), ('BD-189', 'BD-082'), ('BD-606', 'BD-082'), ('BD-607', 'BD-082')]} -> refused
  no-runner host forms omit their recorder: {'missing-recorder': ['BD-081', 'BD-082', 'BD-088', 'BD-089', 'BD-097', 'BD-110', 'BD-120', 'BD-130', 'BD-132', 'BD-136', 'BD-183', 'BD-186', 'BD-187', 'BD-189', 'BD-300', 'BD-606', 'BD-607']} -> refused
  BD-110 reaches BD-180 but cannot reach its own exit: {'not-reaching-own-exit': ['BD-110']} -> refused
  BD-400 removed from BD-180's shelving-record clause -> refused

R7 negative controls:
  BD-003 build-path disposition clause removed: ['BD-003'] -> refused
  BD-016 build-path disposition clause removed: ['BD-016'] -> refused
  a Depends-on cell emptied (a new source, one edge fewer): ['sources/sinks', 'totals'] -> refused
  a dropped edge: ['totals'] -> refused

§55.1 WPs 41 | draws-on mismatches (wp, listed-only, derived-only):
WPs without beads [] | bead WPs unknown []
BD ids cited in Part IX but missing []
largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']

ALL OK
```

```text
$ RUST_LOG=error python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
defined=1877 referenced=1806 undefined=21 dup_in_K=0
  UNDEF AN-001             x1   lines [112]
  UNDEF BET-1              x2   lines [126, 3144]
  UNDEF BET-2              x1   lines [10340]
  UNDEF BET-7              x1   lines [12480]
  UNDEF G-FC-4             x2   lines [8433, 8435]
  UNDEF GF-1               x1   lines [107]
  UNDEF NL-1               x1   lines [90]
  UNDEF NL-4               x1   lines [1238]
  UNDEF NL-8               x1   lines [2078]
  UNDEF OPEN-GYM-1         x1   lines [4771]
  UNDEF OPEN-OWN-LAB       x4   lines [123, 7686, 12627, 12785]
  UNDEF OPEN-OWN-RIDER     x3   lines [124, 12627, 12792]
  UNDEF UA-1               x3   lines [15065, 15079, 15086]
  UNDEF UA-2               x3   lines [15066, 15069, 15077]
  UNDEF UA-3               x3   lines [15070, 15075, 15084]
  UNDEF UA-4               x2   lines [15073, 15077]
  UNDEF UA-5               x1   lines [15085]
  UNDEF UA-6               x1   lines [15074]
  UNDEF UA-7               x1   lines [15076]
  UNDEF UA-8               x1   lines [15078]
  UNDEF UA-9               x1   lines [15081]
beads=258 edges=693 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []
```

## Hand-off

- Plan edits (both cod_v2 and cod_v2b): §15 (Outputs row), §16.8 (GF-75 derivation; Data sentence), §16.9 (Gates
  bullet; G-RUNG-62 row), §26.6 (G-GYM-511), §29.6 (count line; DATA and PROT register rows), §40.1 (row 0–1),
  §40.2 (month-6 row), §41.5 (lock comments; hash input encoding), §50.2 (G-GYM-511†, G-RUNG-62†), §54.10
  (OPEN-OWN-08), §56.6 row 30, App. K (five rows).
- New IDs: refusal numbers 954–958 (five canonical codes). No other ID was minted or renumbered.
- Families named by cod_v2 or cod_v2b are released to the polishers with the line below: agy_p3 (lane 1), cod_p3
  (lane 2) and cc_p8 (lane 3 and the pilots).
- Nothing was committed, closed, deleted or reopened, and no file was deleted.

PASS D1P FIX cc_f5 DONE
