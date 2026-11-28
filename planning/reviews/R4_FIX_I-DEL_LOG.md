# R4 fix pass: I-DEL log

Scope: delivery plan. That covers ADR-063 shelving semantics, the D-003 freeze scope, the milestone table and kill
lists, and the DAG edges. Reconciliation rules 6, 7 and 8 of the brief are mine.

All plan edits were made with the Edit tool, after a content search that re-read each region. The check tool was
extended as described in section 3.

## 1. Findings

| Finding | Severity | Disposition | Plan sections changed | New IDs minted | Note |
|---|---|---|---|---|---|
| R4-cc_4-02 | High | Applied with correction (merged with R3XA-V4-01, rule 6) | §56.7 item 5; BD-400, BD-403, BD-404 (shelved forms); BD-169, BD-172, BD-303 (shelved-input forms); BD-180; §56.5; ADR-063 | — | Correction 2.1: early shelving writes `UNMEASURED-KILLED`/`OperationallyBlocked` and the kill keeps its M4 date. BD-303 became a third consumer (agy_1-05) and got its own shelved-input form. |
| R3XA-V4-01 | Medium | Applied with correction (rule 6) | §56.7 item 5 (Shelving paragraph with State, Scope, Branches and freezes, Checks, Beads minted later); BD-120 | — | V4-01's own tag "(R3XA-V4-08)" was replaced by "(R3X review, S14)", following the style rule. The record-edge and science-edge rules are mapped to the §54.16 `policy` and `science` kinds. A *Branches and freezes* bullet was added (correction 2.2). |
| R3XA-V4-02 | Medium | Applied with correction | §54.9 (All-lanes state definition; DESIGN paragraph and module table); G-WEDGE-04 row 5 (§37.5); §50.4 G-WEDGE-04; §54.6 kill row; §54.0 M4 kill column; §54.12 month 24; BD-175; §56.6 comfort row; ADR-063; §1.7 | — | Correction 2.3: row 5 and §50.4 are scoped to modules whose kill is due at that exit; a later-dated module is recorded as a design. |
| R3XA-V4-03 | Medium | Applied with correction | §51.1 (5 rows); §17.7, §18.5, §38.10 and §26.6 local rows; §50.2 On-fail cells of G-RUNG-66 and G-GYM-60…62; §51.0 ID lists and the Rungs Dates cell (IDs only); App K (5 rows) | KILL-RUNG-150, KILL-RUNG-151, KILL-GYM-150, KILL-GYM-151, KILL-GYM-152 (as proposed) | Correction 2.4: KILL-RUNG-150's trigger adds "`fchem-rung-md` never opened (KILL-RUNG-04)", which records `UNMEASURED-KILLED`/`Unavailable`. Count edits were not made (section 4). |
| R4-cc_4-03 | Medium | Applied with correction (merged with R3XA-V6-22, rule 7) | §56.5 (scoped default, then widest as an upper bound); BD-143, BD-176, BD-177; §37.5 freeze row; §34.2; BET-05; §40.3; §44.5; §54.4 freeze row and process row; §54.10; §54.11 (5 rows); ADR-016.12; §56.7 item 5 | — | Corrections 2.5–2.7: row 4 runs normally under the scoped default; BD-176/BD-177 freeze forms distinguish the two manifests; §44.5 wording. |
| R3XA-V6-22 | Medium | Applied (rule 7) | OPEN-DATA-11; NS-01; §15.4 "If killed"; BET-01; §40.3 month 6; F8; RISK-08; G-VV-101 (§50); BD-610; §54.0 rule 7 test sentence | — | §54.0 rule 7's G-VV-101 sentence was also given coating transport (residue sweep). After the edits, PCM crystallization (BD-148, BD-169, BD-400) and coating transport (BD-190, BD-353) are not gated by the scoped default; the tool checks this. |
| R3XA-V6-21 | Medium | Applied, completed across M3–M6 (merged with V7-13 on the §54.0 M2 row, rule 8) | §54.0 M2 to M6 kill columns; §54.0 rule 6 *Wiring* bullet; §54.4–§54.8 acceptance and kill rows; §54.12 new "Each product exit" row | — | The finding names M2 to M6 but diffs only M2. G-PORT-100/KILL-PORT-100 were added to every product exit. |
| R3XA-V7-13 | Medium | Applied with addition (rule 8) | §54.0 M2/M3/M4 kill columns; §54.12 months 18, 24, 30, 36 | — | The dependencies existed when applied: V7-02 arms (r)/(p) (I-PROC), BET-180 (I-AMB), G-GYM-43 (a)/(b) (I-AMB). Added from I-PROC: G-RUNG-140 at month 18 (KILL-RUNG-40's endpoint arm) and KILL-RUNG-40's transfer arm in the M5 column. KILL-RUNG-151 was added at month 36 / M6. |
| R3XA-V7-17 | Low | Applied | §2 BET-181 after BET-180; §28A A07 kill cell; §1.7 (one edit with V4-02); §51.2 bet-to-kill map; App K BET row | BET-181 (as proposed) | The BET-181 fallback adds "A07 is shelved through KILL-PORT-40". §51.2 names BET-180 and BET-181 and gives BET-181's Sev-0 arm. |
| R4-agy_1-05 | High | Applied with correction | BD-559 (+BD-057, BD-453; text names the crates); BD-126 and BD-453 moved directly above BD-559; BD-505 (+BD-075; e2e on an in-crate fixture); BD-402 (+BD-505); BD-303 (+BD-400, plus its shelved-input form); §55.1 WP-15 and WP-34 Draws-on (+WP-28); §56.5; §56.1 R4 FACT paragraph | — | Corrections 2.8–2.9. Five edges are mine; agy_1's count of seven includes I-SUB's BD-010 → BD-005 and I-PROC's BD-302 → BD-306. |

### Items relayed by the coordinator

| From | Item | Disposition |
|---|---|---|
| I-PROC | G-RUNG-140 in the §54.12 month-18 row | Applied. It is scored at the M3 exit in one frozen analysis with G-GYM-40 arm (r). It is also added to the §54.0 M3 kill column as KILL-RUNG-40's endpoint arm. |
| I-AMB | BET-181 right after BET-180 in §2 and App K; both in §51.2 | Applied. |
| I-SCI1 | §54.5 J-A-04 strain qualifier (V3-13) | Verified: §54.5 named neither G-PROT-50's high-strain arm nor a strain-scoped compression-set claim. Applied to §54.5 Acceptance (G-PROT-50 high-strain arm: a finite-strain provider admitted on ≥ 2 held-out compression levels, a protocol surrogate only at its own protocol strain) and to May-claim (physical compression set only inside `admitted_max_strain`; `FCHEM-PROT-STRAIN-DOMAIN` above it). |
| I-RT | No-runner M1 exit in §54.3 and BD-142 | Verified against I-RT's §46.1 text and BD-082's no-runner form. Applied: §54.3's kill row has a **No-runner exit** sentence (G-WK-01, G-WK-07 and the worker arms `Unavailable`; KILL-WK-03 `UNMEASURED-KILLED`; G-WEDGE-01 exits on the G-WK-01 miss branch that BD-082's no-runner form writes). BD-142 cites that form. |
| Lead | `check_beads_dag.py` modified in git | The edit is mine. See section 3. |
| Lead / I-DATA | Topological-order violation BD-559 / BD-453 in `check_plan_ids.py` | Cleared by the agy_1-05 row move: `topo_order_violations=0`. |

## 2. Corrections, with evidence

1. **Early shelving state (cc_4-02).** cc_4-02 left the shelving record as "`MEASURED-MISS`, or `UNMEASURED-KILLED`
   at the phase cut".
   - BD-400's shelved form fires on a synthetic-arm failure at the M2 cut. KILL-RUNG-61 is dated month 24 and names
     a held-out measured criterion (§51.1). §54.0 rule 7 says the statuses "never relabel one as the other".
   - Each shelved form (BD-400, BD-403, BD-404) therefore writes `UNMEASURED-KILLED` with status
     `OperationallyBlocked`, and the kill keeps its M4 date. §56.7 item 5's *State* bullet holds the rule.
   - The §54.9 All-lanes row also defines a never-entered module (host or data never eligible) as
     `UNMEASURED-KILLED`/`Unavailable`.
2. **Branches and freezes (V4-01 addition).** Under the widest D-003 manifest, BD-400, BD-403 and BD-404 are gated;
   the check confirms all three are in the computed closure of 23. A gated bead cannot also close on a shelved form.
   - The bullet states that only a live module is shelved, and that a gated one keeps its kill date.
   - It also states that a shelving record may be written under any freeze. This is cc_4-02's KILL-WEDGE-06 and
     KILL-VV-01 clause, kept.
3. **G-WEDGE-04 row 5 scope (V4-02).** KILL-RUNG-151 is dated "second phase review after host admission;
   ≤ month 36". So row 5 cannot require every ADR-063 module to be settled at month 24.
   - Row 5, §50.4 and §54.9's DESIGN paragraph now cover "every module whose kill is due at this exit".
   - A later module is recorded as a design with its opening condition, as BD-175 already says.
4. **KILL-RUNG-150 never-entered arm (V4-03).** `SpatialCure` lives in `fchem-rung-md`, which does not exist if
   KILL-RUNG-04 fires (§54.0 M3 row: "27 if KILL-RUNG-04 fired; rung-md then stays gated"). V4-03's trigger did not
   cover that case.
   - Added: "or `fchem-rung-md` never opened (KILL-RUNG-04), which records `UNMEASURED-KILLED` with status
     `Unavailable`".
5. **Row 4 under the scoped default (cc_4-03).** cc_4-03's table puts rows 4, 5 and 8 "unchanged".
   - Under the scoped manifest, BD-172 (row 4) is live: the computed closure is {BD-155, BD-171}. So row 4 runs
     normally.
   - Rows 5 and 8 are not unchanged. BD-176 → BD-171 and BD-177 → BD-171 are released edges, so they take freeze
     forms.
   - The §37.5 freeze row was rewritten:
     - scoped default: row 3 on tooling, row 7 on BD-193's record, rows 5 and 8 in freeze forms for the BD-171
       edge, rows 1, 2, 4 and 6 on their own data;
     - widest manifest, kept only as the upper bound: rows 1–2 on tooling, row 4 on the M0 refusal path, row 6
       deferred.
6. **BD-176 and BD-177 freeze forms (cc_4-03 residue).** Both read as if only the widest manifest existed.
   - BD-176 now says the BD-171 edge is released under the scoped default, and both edges at the widest.
   - BD-177's refusal list now separates the cases:
     - scoped: J-B-04 alone;
     - widest: also J-A-03 and J-A-02;
     - KILL-WK-03: J-A-02 `FCHEM-WK-NOT-ADMITTED`.
   - BD-177's MR47-on-M0-path clause now applies only "where BD-172 is gated".
7. **§44.5 wording (cc_4-03).** cc_4-03 proposed "leaves the series-dependent J-B rows without physics crates".
   Under the scoped default no crate is withheld: BD-153 and BD-155 are beads, and their crates are created by live
   beads.
   - Applied: "leaves the series-dependent rows (at the current bead text kinetic MC, K1 and J-B-04) without their
     physics".
   - One phrase is used throughout for the freeze: "only work whose scoped evidence depends on the series is frozen
     (§54.0 rule 7; BD-123)".
8. **BD-505 e2e (agy_1-05).** agy_1 proposed a "synthetic harmonic-oscillator / Bernoulli-stream sampler fixture".
   - Applied: a seeded Bernoulli stream at the registered false-failure rate as the honest arm, plus a planted
     inflated stream, judged by the OC-envelope driver.
   - A harmonic-oscillator sampler inside `fchem-vv` would duplicate the probe's code, which ADR-016.8 keeps
     off-graph. The CG2-61 sampler arms are judged by this driver in BD-402.
   - BD-402's text says the edge is a bead edge, not a crate dependency: nothing depends on a probe.
9. **BD-303 → BD-400 needs a shelved-input form (agy_1-05 × rule 6).** The new edge is a science edge into a
   shelvable module. Without a form, a BD-400 shelving would gate BD-303 and, through BD-305, part of J-A.
   - BD-303 gained a shelved-input form: the exposure is recorded on the as-made `RouteTrace` as a labelled prior no
     admitted kernel consumes, and every capsule-integrity claim refuses `FCHEM-PROT-CAPSULE-INTEGRITY`.
   - The tool's control "BD-400 shelved with BD-303 lacking its shelved-input form" is refused.
10. **BD-559 crate wording (agy_1-05).** §8.4's `MeasurementModel` is in `fchem-specimen` (BD-453's title), not
    `fchem-vv`. The row now reads "in `fchem-vv` (BD-057), beside the §8.4 `MeasurementModel` of `fchem-specimen`
    (BD-453)".
11. **Duplicate row during the move.** Moving BD-126 and BD-453 above BD-559 briefly left two byte-identical BD-453
    rows. The later copy was removed after a `diff` showed them identical. Net effect: a move, with no text change.

## 3. Projection-rule change: `planning/tools/check_beads_dag.py`

The file was edited with the Edit tool. Before my edit its SHA-256 started 172e6a7e. No existing check was removed.
One existing control was generalized, as follows.

1. **Generalized control: "WK0/WK1 without BD-180 → BD-400".**
   - *Before:* the control removed BD-180 → BD-400 and required BD-400 to be orphaned.
   - *Why it broke:* my BD-303 → BD-400 edge (agy_1-05) gives BD-400 a second route to the exit on the worker
     branches (BD-303 → BD-305 → … → BD-180). The coordinator attributed the edge to I-PROC; it is mine. With two
     routes, cutting one edge no longer orphans BD-400, so the control printed NOT REFUSED.
   - *Now:* the control removes every edge into BD-400 from a bead live on that branch (`cut` is computed from the
     graph) and must still be refused.
   - *On the pre-R4 graph* `cut` is exactly {BD-180}. I verified that the original control is reproduced on the
     scratch copy of the earlier plan: "WK0 without BD-180 -> BD-400 -> orphans ['BD-400'] -> refused".
   - *Today* it prints "WK0 without BD-180 -> BD-400, BD-303 -> BD-400 -> orphans ['BD-400'] -> refused", and the
     same for WK1.
   - A comment in the code records the reason.
2. **New block "R4 review: scoped D-003 default; ADR-063 shelving"**, inserted before the §55.1 section, with
   projection cases only:
   - **D3s (scoped D-003).** Seeds, closure and released and added edges are parsed from §56.5's sentence "the
     scoped manifest seeds … gates its downstream closure (…), releases each edge … (…) and adds no projected edge".
     The closure is recomputed and must equal the listed one. The scoped seeds must be a subset of the widest seeds,
     and BD-148, BD-169, BD-400, BD-190 and BD-353 must stay live (G-VV-101). The recorder is BD-143, with forms on
     BD-176, BD-177, BD-178 and BD-180.
   - **Shelving.** The shelvable beads are parsed from §56.7 item 5 ("whose bead lies on an exit path (today …)").
     - Per module, the bead must have "**Shelved form**".
     - An edge from an exit record (BD-016, BD-075, BD-142, BD-143, BD-180) is a record edge. It is not gated, and
       the record's Done when must name the module and "shelving record".
     - Any other dependent is a science edge. It stays live only if its Done when has "shelved-input form" and names
       the module; otherwise it is seeded as gated.
     - The module is its own recorder, and its forms are the module and its dependents that have forms.
   - **Cases (37, all OK).** D3s, D3s+WK0, D3s+WK1. Per module (S400, S403, S404): alone, +WK0, +WK1, +D3, +D3+WK0,
     +D3+WK1, +D3s, +D3s+WK0, +D3s+WK1. All three shelvings together (Sall): alone, +WK0, +WK1, +D3s, +D3s+WK0,
     +D3s+WK1, +D3+WK0. The shared `check()` is used unchanged.
   - **R4 negative controls (8, all refused).**
     - D3s without BD-180 → BD-155 released;
     - BD-400 with BD-169 lacking its form;
     - BD-400 with BD-303 lacking its form;
     - BD-403 with BD-172 lacking its form;
     - BD-404 with BD-172 lacking its form;
     - "shelved module blocks the exit" (the coordinator's request): S400, S400+WK0 and S400+WK1, with BD-180's
       record edge read as a science edge, which gates BD-180.
3. **Docstring.** The Checks list gained an `R4` entry.
4. **Result on the live plan:** `ALL OK`. Six base projections and 37 R4 cases are OK; 8 base controls and 8 R4
   controls are refused. `check_plan_ids.py` reports `cycles=0`, `topo_order_violations=0` and `unknown_deps=[]`.
5. **Simulation.** Before any plan edit, I ran the cases on a scratch copy of the plan with simulated edits. Scratch
   files are in `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/395f2f7d-bc20-42e3-902f-30854d7a1c3c/scratchpad/idel/`.
   On the unedited plan the new cases correctly fail, because the parsed text is absent.

## 4. Counts my edits affect (not edited; for the consolidation recount)

| Where | Now reads | Should read | Cause |
|---|---|---|---|
| §51.0 Rungs and portfolio, Count | 18 | 20 | KILL-RUNG-150, -151 (ID list and Dates cell updated) |
| §51.0 Gym, Count | 8 | 11 | KILL-GYM-150…152 (ID list updated) |
| §51.0 Total | 67 | 72 | as above |
| Part VIII register table, §51 `KILL-*` | 67 | 72 | as above; the §51.1 rows and App K KILL rows recount to 72 |
| App K `### KILL — Kill criteria (67)` | 67 | 72 | as above |
| App K `### BET — Bets (33)` | 33 | 35 | BET-180 (I-AMB) and BET-181 (mine); App K BET rows recount to 35 |
| App K "Total: 1,375 IDs" | 1,375 | +6 from me | 5 KILL rows and BET-181, plus other integrators' additions |
| Any §2 or Part 0 count of bets | — | +1 (BET-181) | if such a count exists |
| §56.1 "657 dependency edges" | 657 | 667 at the time of my last check | 5 mine (BD-303 → BD-400, BD-505 → BD-075, BD-402 → BD-505, BD-559 → BD-057, BD-559 → BD-453) plus I-SUB's BD-010 → BD-005, I-PROC's BD-302 → BD-306, and others |
| §56.1 chain table and §54.16 "longest chains 7/27/41/50" | BD-180 = 50 | 51 | Not mine. My five edges change no chain; I checked each removal. I-PROC's BD-302 → BD-306 makes BD-180's chain 51 (… 143 → 150 → 156 → 158 → 306 → 302 → 303 → 305 → 307 → 180). |
| §56.1 R3X FACT "D-003 freeze (29 gated, 17 released, 5 added)" | unchanged | unchanged | Widest manifest re-verified: 29/17/5, closure 23 |
| §50 gate totals | unchanged | unchanged | no gate minted |
| §29.6, §53 | unchanged | unchanged | no refusal code or OPEN minted |

## 5. Cross-integrator notes

- **I-SCI1 (V3-17).** G-WEDGE-02 row 2 already carries "(or, under BD-400's shelved form, the row cites its §54.9
  record and runs KILL-RUNG-61's fallback; §56.7 item 5)", so I made no edit. It matches BD-169's shelved-input
  form. The row's fallback column still names only KILL-WK-03. If a fallback-column entry is wanted for the shelving,
  it belongs to the row's owner. The shelving is also not a §37.5 fallback in rule 1's sense: it is a form of the
  module bead.
- **I-RT (§54.16).** §56.7 item 5 maps record edges to the `policy` kind and science edges to the `science` kind.
  §54.16 itself was not edited. The new edges should be classified as follows:
  - BD-559 → BD-057: `science` (crate);
  - BD-559 → BD-453: `science`;
  - BD-505 → BD-075: `policy` (phase order);
  - BD-402 → BD-505: `science` (driver);
  - BD-303 → BD-400: `science` (slot consumer).
  - BD-180 → BD-400 is a `policy` record edge.
- **I-PROC.** BD-303 now depends on BD-400 and has a shelved-input form. If BD-303's text is re-edited, keep the
  phrases "shelved-input form" and "BD-400": the tool parses them. G-RUNG-140 was added to §54.12 month 18 and to the
  §54.0 M3 kill column (KILL-RUNG-40's endpoint arm).
- **I-AMB.** BET-181 follows BET-180 in §2 and App K. §51.2 maps BET-180 and BET-181 through KILL-PORT-40. §54.12
  months 18 and 24 cite G-GYM-43 (a) and (b) and G-GYM-45 synthetic (BET-180), as V7-07 and V7-12 define them.
- **I-EV.** V6-22 restates KILL-RUNG-01's consequence with its tested scope in §15.4, BET-01, §40.3, F8 and RISK-08.
  §51.1's KILL-RUNG-01 row was not touched. If I-EV changes its scope wording, these five restatements should follow.
- **I-SCI2.** When the debond row (§56.6, S14) is minted, its build bead needs a **Shelved form** and each consumer
  a shelved-input form (§56.7 item 5, "Beads minted later"). If such a bead lands on an exit path, add it to "today
  BD-400, BD-403 and BD-404", which the tool parses.
- **I-SUB.** BD-010 → BD-005 is in agy_1's count of seven but is not mine. The §56.1 edge total is left for
  consolidation.
- **Tool coupling for future editors.** The tool parses these exact phrases:
  - §56.5: "the scoped manifest seeds … (ADR-016.3 …), gates its downstream closure (…), releases each edge from a
    live bead into it (…) and adds no projected edge";
  - §56.5: "Under the D-003 freeze branch, at its widest, BD-144…" (the existing regex tolerates the added words);
  - §56.7 item 5: "whose bead lies on an exit path (today …)";
  - BD-180: "shelving record" naming BD-400.
- **Formatting.** I did not reflow or wrap other integrators' text. Long single-line table rows are left as they
  were.
