# D1 proposals · Phase C re-check fixes · cod_f3

Source D1_PROPOSALS_RECHECK_cod_v3.md (five High, eight Medium, two Low). Plan edits use exact replacements. Issue writes use the full acceptance list for each acceptance change, compare-and-set, and readback. Family readiness is verified immediately before each issue write.

## H1 · §40.2 calendar

Plan text · old

~~~text
| Month 6 | KILL-WEDGE-06 (< 3 protocols green) and KILL-VV-01 (< half the wedge rows green) | Freeze new crates, new rows and all [F]/[M] lanes; work only wedge rows until the ratio holds (per §54.10; beads D1) |
~~~

Plan text · new

~~~text
| Month 6 | KILL-WEDGE-06 (< 3 protocols green) or KILL-VV-01 (< half the wedge rows green) | Freeze new crates, new rows and all [F]/[M] lanes; work only wedge rows until the ratio holds (per §54.10; beads D1) |
~~~

## H1 · §54.10 conditional path

Plan text · old

~~~text
| KILL-VV-01 or KILL-WEDGE-06 fires | Month 6 | Freeze new crates, new rows and all [M] lanes; work only wedge rows until the ratio holds |
~~~

Plan text · new

~~~text
| KILL-VV-01 or KILL-WEDGE-06 fires | Month 6 | Freeze new crates, new rows and all [F]/[M] lanes; work only wedge rows until the ratio holds |
~~~

## H5 · §54.0 rule 5, no-data outputs

Plan text · old

~~~text
   that KILL-VV-06 counts. The review is a gate record, not a status essay (§0.7).
~~~

Plan text · new

~~~text
   that KILL-VV-06 counts. The review is a gate record, not a status essay (§0.7).
   While the no-data branch under F3 or RISK-07 (§52.1–§52.2) governs an output, its producer binds the applicable
   branch record and states the Estimated ceiling. Each affected phase exit inventories its own candidate's outputs
   in that branch, including journey receipts, passports, CLI and API artefacts, alerts, gate records and logs.
   Omission of the ceiling on an affected output fails that exit. Independently authorised model-free statements,
   such as Verified exact arithmetic, stay under their own rules (beads D1).
~~~

## L2 · §54.5 M3 exit wording

Plan text · old

~~~text
| **Process, architecture and lanes** | SRP's 1-D path if OPEN-RUNG-40 adds the worker kind; the G-RUNG-42 equal-inventory architecture comparison (KILL-RUNG-41); G-RUNG-140, the route-to-product chain, recorded at the exit (KILL-RUNG-40 per endpoint), and G-GYM-40 arm (r), the retrospective coupled decision with its fixed-selection-policy ablation (§54.15; KILL-GYM-40), in one frozen analysis where the arms share held-out clusters; both are records outside the wedge rows; A01's graph schema and its synthetic arm (G-GYM-43 (a); PD-263, PD-315, PD-316) and its model compiler's consistency arm (G-GYM-43 (c); PD-410 as a planted drift; R6X review, X01), outside the lane cap; capped lanes entered only on their gates, at most three active, in §28A's order: A02 feasibility (G-GYM-41; PD-261, PD-262), A05 synthetic worlds (G-GYM-42; PD-260), A08 economics inputs (OPEN-OWN-43), then A07's workbench (G-IO-40; plain views, franken_manim only through OPEN-SUB-40 (b)). OPEN-OWN-41…43 answered or defaulted by month 18 |
~~~

Plan text · new

~~~text
| **Process, architecture and lanes** | SRP's 1-D path if OPEN-RUNG-40 adds the Describe-declared capability operation (§43.6; no new frame kind); the G-RUNG-42 equal-inventory architecture comparison (KILL-RUNG-41); G-RUNG-140, the route-to-product chain, recorded at the exit (KILL-RUNG-40 per endpoint), and G-GYM-40 arm (r), the retrospective coupled decision with its fixed-selection-policy ablation (§54.15; KILL-GYM-40), in one frozen analysis where the arms share held-out clusters; both are records outside the wedge rows; A01's graph schema and its synthetic arm (G-GYM-43 (a); PD-263, PD-315, PD-316) and its model compiler's consistency arm (G-GYM-43 (c); PD-410 as a planted drift; R6X review, X01), outside the lane cap; capped lanes entered only on their gates, at most three active, in §28A's order: A02 feasibility (G-GYM-41; PD-261, PD-262), A05 synthetic worlds (G-GYM-42; PD-260), A08 economics inputs (OPEN-OWN-43), then A07's workbench (G-IO-40; plain views, franken_manim only through OPEN-SUB-40 (b)). OPEN-OWN-41…43 answered or defaulted by month 18 |
~~~

### H4 · BD-136.11 (fc-bd-136-cez7.11)

Release verified in lane 2.

Body block 1 · old

~~~text
- **BD-077**: CGX-07 and PD-50.
~~~

Body block 1 · new

~~~text
- **BD-077.08**: CGX-07's PD-50 wire arm and honest response.
- **BD-053.02**: CGX-07's NL-08 pack-side proof.
- **BD-081.16**: real-worker trace re-import receipts or the recorded unavailable branch.
~~~

Body block 2 · old

~~~text
1. Re-execute CGX-06's arms (PD-49) and CGX-07's (PD-50) at HEAD through BD-136.01.
~~~

Body block 2 · new

~~~text
1. Re-execute CGX-06's PD-49 and honest arms and CGX-07's PD-50 wire and honest-response arms at HEAD through
   BD-136.01. For CGX-07 also bind BD-053.02's NL-08 pack-side proof and BD-081.16's real-worker trace re-import
   refusals for observation, holdout and positive endpoint, plus its measured-pack control. Require matching
   candidate and input digests. Under a recorded branch without the live worker path, retain the worker-free
   wire and pack results and list the real trace arm `Unavailable`/deferred with its owner and acquisition
   condition, never `PASS`.
~~~

Body block 3 · old

~~~text
  exists, is not `#[ignore]`d and fails; each honest control passes (CGR-06).
~~~

Body block 3 · new

~~~text
  exists, is not `#[ignore]`d and fails; each honest control passes (CGR-06).
- A wire-green CGX-07 record missing an applicable worker re-import digest, or naming a stale or mismatched one,
  leaves the gate ungated. A record with all three real trace refusals and the measured-pack control binds the
  actual trace and input digests; in the recorded unavailable branch a planted live re-import PASS fails.
~~~

Body block 4 · old

~~~text
Each gate this child covers has a candidate-bound `gate_evidence` record at HEAD with its planted arm failing and its
honest control passing, both re-executed through the activation run under RULE 1.1; the both-directions check passes.
~~~

Body block 4 · new

~~~text
Each gate this child covers has a candidate-bound `gate_evidence` record at HEAD with its planted arm failing and its
honest control passing, both re-executed through the activation run under RULE 1.1; the both-directions check passes.
CGX-07 also binds the NL-08 pack-side proof and the applicable candidate-bound real trace arms, or records their
named unavailability without passing them, as specified above.
~~~

Body block 5 · old

~~~text
BD-048, BD-077, BD-136.01.
~~~

Body block 5 · new

~~~text
BD-048, BD-053.02, BD-077.08, BD-081.16, BD-136.01.
~~~

Full acceptance list · old

~~~text
- [ ] Each gate this child covers has a candidate-bound gate_evidence record at HEAD, planted arm failing (PD-49 fails CGX-06; PD-50 fails CGX-07) and honest control passing, re-executed through the activation run under RULE 1.1; the both-directions check passes
- [ ] No planted test #[ignore]d; a stale or missing receipt leaves the row ungated
- [ ] Arm log lines with the §56.0 fields (journey null, bead BD-136.11); close reason specific to BD-136.11 (§56.0 rule 1; CGR-08)
~~~

Full acceptance list · new

~~~text
- [ ] Each gate this child covers has a candidate-bound gate_evidence record at HEAD, planted arm failing (PD-49 fails CGX-06; PD-50 fails CGX-07) and honest control passing, re-executed through the activation run under RULE 1.1; the both-directions check passes CGX-07 at HEAD binds BD-077.08's PD-50 wire and honest-response arms, BD-053.02's NL-08 pack-side proof, and BD-081.16's real-worker trace re-import refusals for observation, holdout and positive endpoint, plus its measured-pack control. Require matching candidate and input digests. An applicable missing or stale re-import record leaves CGX-07 ungated even with PD-50 green. When the recorded branch makes the live worker path unavailable, retain the worker-free wire and pack results and list the real trace arm Unavailable/deferred with its owner and acquisition condition; never PASS that arm.
- [ ] No planted test #[ignore]d; a stale or missing receipt leaves the row ungated
- [ ] Arm log lines with the §56.0 fields (journey null, bead BD-136.11); close reason specific to BD-136.11 (§56.0 rule 1; CGR-08)
~~~

Notes · old

~~~text

~~~

Notes · new

~~~text
D1P re-check fix cod_f3: H4
~~~

Done-when clause survival

| Old clause | Location or treatment after the fix |
|---|---|
| Each gate has its candidate-bound gate_evidence at HEAD | Original Done when retained verbatim. |
| Planted arm fails and honest control passes for each gate | Original directions, PD-49 and PD-50 tests retained. |
| Activation run reruns both through RULE 1.1 and the both-directions check passes | Original Done when retained. The real-trace arm is bound when applicable and unavailable only on the recorded branch. |

### M3 · BD-035.03 (fc-bd-035-vuc.3)

Release verified in ROUND_5_cc_p8 line 327.

Full acceptance list · old

~~~text
- [ ] At one closing revision check-schedule, check-contracts, check-layers, check-substrate, xtask loc and the --locked build are green through rch; each of rule 2 (a)-(e) is matched to its evidence; CONTRACT.md names J0-network stoichiometry and the crate-creation date is recorded; the close reason names the check logs and build log with digests
- [ ] Rule 2 (a)-(e) evidence summary written, one line per criterion
- [ ] check-substrate run if present at HEAD (BD-019); if BD-019 is not yet landed, recorded and enforced at BD-019 and CI/M0 exit per §56.0 rule 2 (D1P-012, overturning Q-1)
- [ ] BD-035's close reason is specific to it (CGR-08, PD-59)
- [ ] Supersedes item 1's check-substrate clause: at the closing revision check-substrate is green if BD-019 has landed it at HEAD, else logged unavailable at HEAD; it is enforced at BD-019 and the CI and M0 exits and never waited on here (§56.0 rule 2); the other five checks stay required green
- [ ] Each rule 2 summary line is a §56.0 JSON-lines event with bead = BD-035.03 (checked literally, never the parent), journey null and a stage naming its criterion; the command evidence fields and the conditional check-substrate clause are unchanged
~~~

Full acceptance list · new

~~~text
- [ ] At one closing revision check-schedule, check-contracts, check-layers, xtask loc and the --locked build are green through rch; check-substrate is green through rch if BD-019 has landed it at HEAD, or logged unavailable at the closing revision and enforced at BD-019 and CI/M0 exit (D1P-012, overturning Q-1, §56.0 rule 2); each of rule 2 (a)-(e) is matched to its evidence; CONTRACT.md names J0-network stoichiometry and the crate-creation date is recorded; the close reason names the check logs and build log with digests
- [ ] Rule 2 (a)-(e) evidence summary written, one line per criterion
- [ ] BD-035's close reason is specific to it (CGR-08, PD-59)
- [ ] Each rule 2 summary line is a §56.0 JSON-lines event with bead = BD-035.03 (checked literally, never the parent), journey null and a stage naming its criterion; the command evidence fields and the conditional check-substrate clause are unchanged
~~~

Notes · old

~~~text
R3 cc_p1: close-out relabelled kind:record -> kind:receipt (D1 lead rulings; DECOMPOSE_BRIEF.md)
beads D1 proposals: D1P-012
R4 cc_p6: step 1, Done when and evidence aligned to its own D1P-012 input: check-substrate run if present at HEAD, else logged unavailable (§56.0 rule 2), never waited on; split code span rejoined
D1P fix cc_f5: cod_v2 M5 (summary events carry bead = BD-035.03)
R5 cc_p8: D1 Phase C M5 fix checked: summary events' crate, outcome, refusal, colour, grants and policy values stated (policy null); Done when names the literal bead check
~~~

Notes · new

~~~text
R3 cc_p1: close-out relabelled kind:record -> kind:receipt (D1 lead rulings; DECOMPOSE_BRIEF.md)
beads D1 proposals: D1P-012
R4 cc_p6: step 1, Done when and evidence aligned to its own D1P-012 input: check-substrate run if present at HEAD, else logged unavailable (§56.0 rule 2), never waited on; split code span rejoined
D1P fix cc_f5: cod_v2 M5 (summary events carry bead = BD-035.03)
R5 cc_p8: D1 Phase C M5 fix checked: summary events' crate, outcome, refusal, colour, grants and policy values stated (policy null); Done when names the literal bead check
D1P re-check fix cod_f3: M3
~~~

## M2 · §41.5 canonical TOML byte contract

Plan text · old

~~~text
canonical TOML of its `[dependencies]` and `[features]`: inline, dotted and standard tables normalized to one standard
table form, keys sorted byte-wise at every level, arrays in their written order, strings as TOML basic strings, no
comments, and one fixed separator layout. The producer (BD-004) and every recomputing check (BD-020, BD-605) use this
one encoding; a test asserts the `a`/`bc` and `ab`/`c` inputs give different digests, and that both paths compute one
digest identically.
~~~

Plan text · new

~~~text
canonical TOML of its `[dependencies]` and `[features]`. The producer (BD-004) and every recomputing check (BD-020,
BD-605) use this encoding. Both paths compute one fixture digest identically, and the `a`/`bc` and `ab`/`c` inputs
produce different digests.

**Canonical TOML payload.** Parse first and retain all keys in the two selected tables. Inline, dotted and standard
table syntax all use the same decoded table. Write UTF-8 without a BOM or comments. Visit `dependencies` then
`features`; an absent root contributes no bytes, a present empty table contributes its header and LF. For each
table, write a header of basic-string-quoted decoded path components joined by `.` with no spaces and enclosed
in `[` and `]`. Then write its non-table assignments sorted by decoded key's UTF-8 bytes, followed recursively
by its child tables sorted the same way. Use `key = value` with exactly one space on each side of `=`.
Terminate every header and assignment with LF (including the final line), with no blank lines. If both roots
are absent the payload is empty.

Keys and strings use double quotes; escape quote as `\"` and backslash as `\\`, encode U+0000–U+001F and U+007F
as `\u` plus four uppercase hex digits, and emit all other Unicode scalars directly in UTF-8. Booleans are
`true` or `false`. Arrays keep their parsed order, use `[` and `]` with comma-space between values and no trailing
comma or other spaces. A table inside an array is inline, with `{` and `}` around UTF-8-key-sorted assignments
separated by comma-space, with the same recursive value rules and no spaces at the braces. These rules cover
Cargo dependency and feature values. A failed parse or unsupported value fails the integrity check, rather
than dropping a key or assigning it different bytes in the two paths.

Golden fixture: `[dependencies]` with `serde = { version = "1", default-features = false }` and `[features]`
with `default = ["z", "a"]` has exactly the bytes below, including the final LF. Reordered keys, equivalent dotted,
inline and standard tables and equivalent string escapes give the same bytes; reversing the array changes them.

```toml
["dependencies"]
["dependencies"."serde"]
"default-features" = false
"version" = "1"
["features"]
"default" = ["z", "a"]
```
~~~

### H5 · BD-142.13 (fc-bd-142-vjyv.13)

Release verified in lane 2.

Body block 1 · old

~~~text
   BD-124.05's checks of its own record, alert and log line stand.
~~~

Body block 1 · new

~~~text
   BD-124.05's checks of its own record, alert and log line stand.
   The §54.0 rule 5 output audit has no phase cutoff: each affected producer binds the applicable no-data
   branch record and states the ceiling while it governs. Every applicable later phase exit checks its own
   candidate inventory under the same rule. BD-142.13 audits the M1 candidate without waiting on later receipts.
~~~

Body block 2 · old

~~~text
  honest inventory passes.
~~~

Body block 2 · new

~~~text
  honest inventory passes.
- Later-exit fixture of the same §54.0 rule 5 audit: a later candidate still governed by the no-data branch has
  an otherwise valid affected API output without the ceiling. Its phase review fails; with the correct branch
  binding and ceiling it passes. The independently authorized model-free arithmetic control remains eligible.
~~~

Body block 3 · old

~~~text
§52.2 (RISK-23
~~~

Body block 3 · new

~~~text
§54.0 rule 5 (no-data output audit); §52.2 (RISK-23
~~~

Full acceptance list · old

~~~text
- [ ] The phase review states the M1 claim ceiling (no Validated) and lists every OPEN item still unanswered at closing (month-6 OPEN-OWN items, OPEN-OWN-100, OPEN-SUB-100/170, OPEN-RUNG-17, OPEN-WEDGE-08, OPEN-DATA-10, earlier OPEN-OWN items) with its default, regenerated from the register, each stated as a default; OPEN-OWN items past deadline listed (RISK-23); BD-123's D-003 ADR cited; checks pass
- [ ] No default is phrased as a decision (§53.0 rule 4)
- [ ] Review log lines (journey null, bead BD-142.13); close reason specific to BD-142.13 (§56.0 rule 1; CGR-08)
- [ ] Estimated ceiling in every output (§52.1 F3; §52.2 RISK-07): in the no-data branch, every M1 output (journey receipts, passports, --json CLI/API artefacts, alerts, gate records, logs) is inventoried and states the ceiling; a planted affected journey or API artefact missing it fails the exit; independently authorized model-free statements stay under their own rule
~~~

Full acceptance list · new

~~~text
- [ ] The phase review states the M1 claim ceiling (no Validated) and lists every OPEN item still unanswered at closing (month-6 OPEN-OWN items, OPEN-OWN-100, OPEN-SUB-100/170, OPEN-RUNG-17, OPEN-WEDGE-08, OPEN-DATA-10, earlier OPEN-OWN items) with its default, regenerated from the register, each stated as a default; OPEN-OWN items past deadline listed (RISK-23); BD-123's D-003 ADR cited; checks pass
- [ ] No default is phrased as a decision (§53.0 rule 4)
- [ ] Review log lines (journey null, bead BD-142.13); close reason specific to BD-142.13 (§56.0 rule 1; CGR-08)
- [ ] Estimated ceiling in every output (§52.1 F3; §52.2 RISK-07): in the no-data branch, every M1 output (journey receipts, passports, --json CLI/API artefacts, alerts, gate records, logs) is inventoried and states the ceiling; a planted affected journey or API artefact missing it fails the exit; independently authorized model-free statements stay under their own rule Producers bind the operative branch record while it governs. The same §54.0 rule 5 audit runs at each applicable later exit; a later candidate's affected API output without the ceiling fails the fixture without making M1 wait on a later receipt.
~~~

Notes · old

~~~text
R3 cc_p3: OPEN-OWN-13 (f) 'signed' read per §47.3 and §47.7 rule 4; e2e field set
R5 agy_p2: aligned stale pre-R2-Phase-C §47.3 wording in BD-142.13 with rewritten §47.3 (cooperative-default attribution until OPEN-OWN-100 names an external custodian).
D1P fix cc_f5: cod_v2b #23 (Estimated ceiling inventoried over every affected output)
~~~

Notes · new

~~~text
R3 cc_p3: OPEN-OWN-13 (f) 'signed' read per §47.3 and §47.7 rule 4; e2e field set
R5 agy_p2: aligned stale pre-R2-Phase-C §47.3 wording in BD-142.13 with rewritten §47.3 (cooperative-default attribution until OPEN-OWN-100 names an external custodian).
D1P fix cc_f5: cod_v2b #23 (Estimated ceiling inventoried over every affected output)
D1P re-check fix cod_f3: H5
~~~

### M6 · BD-116.04 (fc-bd-116-g1o.4)

Release verified in lane 2.

Body block 1 · old

~~~text
- The e2e (BD-116.11) reports ν_e, μ_e and both keys on `J0-network`; BD-116.08 plants PD-65 against this code.
~~~

Body block 1 · new

~~~text
- The e2e (BD-116.11) reports ν_e, μ_e and both existing keys on `J0-network`, plus `dangling_fraction` as
  `Estimated` with `PriorUse` only above gel or explicit no-network absence with no numerical value or grant
  below gel. BD-116.08 plants PD-65 against this code.
~~~

Notes · old

~~~text
R3 cc_p3: e2e field set
D1P fix cc_f5: cod_v2b #16 (dangling_fraction restored, Prior-only)
D1P fix cc_f5: reflow to 118 columns (no text change)
~~~

Notes · new

~~~text
R3 cc_p3: e2e field set
D1P fix cc_f5: cod_v2b #16 (dangling_fraction restored, Prior-only)
D1P fix cc_f5: reflow to 118 columns (no text change)
D1P re-check fix cod_f3: M6
~~~

### M6 · BD-116.11 (fc-bd-116-g1o.11)

Release verified in lane 2.

Body block 1 · old

~~~text
- **BD-116.06** and through it BD-116.01–BD-116.05.
~~~

Body block 1 · new

~~~text
- **BD-116.06** and through it BD-116.01–BD-116.05. BD-116.04 owns the `dangling_fraction` key, its checked
  enclosure and its no-network absence.
~~~

Body block 2 · old

~~~text
   the bracket (with the plateau premise), and writes one §56.0 JSON-lines object per event.
~~~

Body block 2 · new

~~~text
   the bracket (with the plateau premise), and writes one §56.0 JSON-lines object per event. On the above-gel
   fixture, the public output carries `dangling_fraction` in its checked enclosure, `Estimated` with `PriorUse`
   only. On a below-gel fixture the key has explicit no-network absence and no numeric value or grant. Log both.
~~~

Body block 3 · old

~~~text
- A schema check confirms every line carries every field.
~~~

Body block 3 · new

~~~text
- A schema check confirms every line carries every field and both dangling-fraction cases are logged. Plant an
  omitted key above gel and a zero substituted for below-gel absence; each fails.
~~~

Body block 4 · old

~~~text
The integration test reads `data/journeys/j-b-01-network/`, computes the gel point, sol inventory, ν_e, μ_e and the
premise-gated bracket, reruns the refused G_N → `e_inf` fill on the real bracket, emits quantities absent from its
inputs, and writes a complete §56.0 JSON-lines line per event with `grants` `PriorUse` only; through rch under RULE
1.1.
~~~

Body block 4 · new

~~~text
The integration test reads `data/journeys/j-b-01-network/`, computes the gel point, sol inventory, ν_e, μ_e and the
premise-gated bracket, reruns the refused G_N → `e_inf` fill on the real bracket, emits quantities absent from its
inputs, and writes a complete §56.0 JSON-lines line per event with `grants` `PriorUse` only; through rch under RULE
1.1.
The public dangling-fraction output and log pass the above-gel enclosure, Estimated/PriorUse and below-gel
no-network absence controls, including both omission/zero plants.
~~~

Full acceptance list · old

~~~text
- [ ] The e2e reads data/journeys/j-b-01-network/, computes gel point, sol inventory, ν_e, μ_e and the premise-gated bracket, reruns the refused G_N → e_inf fill on the real bracket, emits quantities absent from its inputs, and writes a complete §56.0 JSON-lines line per event with grants PriorUse only; through rch under RULE 1.1
- [ ] Schema check passes; the refused fill line is present
- [ ] Log digest recorded; close reason specific to this child (CGR-08)
~~~

Full acceptance list · new

~~~text
- [ ] The e2e reads data/journeys/j-b-01-network/, computes gel point, sol inventory, ν_e, μ_e and the premise-gated bracket, reruns the refused G_N → e_inf fill on the real bracket, emits quantities absent from its inputs, and writes a complete §56.0 JSON-lines line per event with grants PriorUse only; through rch under RULE 1.1 Above gel the public dangling_fraction is within its checked enclosure, Estimated with PriorUse only. Below gel its no-network absence has no numeric value or grant. Both cases are logged; omitted above-gel key and bogus below-gel zero fail.
- [ ] Schema check passes; the refused fill line is present
- [ ] Log digest recorded; close reason specific to this child (CGR-08)
~~~

Notes · old

~~~text

~~~

Notes · new

~~~text
D1P re-check fix cod_f3: M6
~~~

Done-when clause survival

| Old clause | Location or treatment after the fix |
|---|---|
| Journey path and gel point, sol inventory, ν_e, μ_e, premise-gated bracket | Original Done when and step 1 retained. |
| Rerun the refused G_N → e_inf fill on the real bracket | Original Done when and step 2 retained. |
| Emit quantities absent from inputs | Original Done when and step 3 retained. |
| Complete per-event §56.0 logs, PriorUse only, rch and RULE 1.1 | Original Done when retained; both output cases logged. |

### M2 · BD-004.04 (fc-bd-004-vhh.4)

Release verified in ROUND_5_cc_p8 line 310.

Body block 1 · old

~~~text
   then one TOML record (tag `0x11`) holding the canonical TOML of its `[dependencies]` and `[features]`: inline,
   dotted and standard tables normalized to one standard table form, keys sorted byte-wise at every level, arrays in
   their written order, strings as TOML basic strings, no comments, and one fixed separator layout." So the stream is
   the `fchem-normal-build-inputs-v1` domain record, then per crate its crate record, its file pairs and its one TOML
   record. The producer (BD-004) and every recomputing check (BD-020, BD-605) use this one encoding (§41.5).
~~~

Body block 1 · new

~~~text
   then one TOML record (tag `0x11`) holding the canonical TOML of its `[dependencies]` and `[features]`."
   Apply §41.5's normative canonical TOML byte grammar, including decoded key ordering, exact UTF-8 quoting and
   escapes, table/array syntax, and the LF and absent-table rules. The producer (BD-004) and both check paths
   (BD-020 and BD-605) use the same encoding and exact golden payload.
~~~

Body block 2 · old

~~~text
  of one `[features]` array changes it ("arrays in their written order").
~~~

Body block 2 · new

~~~text
  of one `[features]` array changes it ("arrays in their written order"). Assert exact bytes for §41.5's golden
  tag-`0x11` payload, including the final LF. Reordered keys, equivalent dotted, inline and standard tables
  and equivalent string escapes give those same bytes; reversed array order changes them.
~~~

Body block 3 · old

~~~text
`normal_build_inputs_blake3` is computed for exactly the fifteen consumed rows (FD-01…06, FD-08…12, FD-15, FD-16,
FD-18, FD-20) at their revs, over `src/`, `build.rs`, `[dependencies]` and `[features]`, by one recorded deterministic
command. Its determinism, sensitivity and insensitivity checks pass, and so do its §41.5 hash input encoding checks
(the `src/a`/`bc` versus `src/ab`/`c` fixtures differ; table spelling, key order and comments do not change the
digest; array order does).
~~~

Body block 3 · new

~~~text
`normal_build_inputs_blake3` is computed for exactly the fifteen consumed rows (FD-01…06, FD-08…12, FD-15, FD-16,
FD-18, FD-20) at their revs, over `src/`, `build.rs`, `[dependencies]` and `[features]`, by one recorded deterministic
command. Its determinism, sensitivity and insensitivity checks pass, and so do its §41.5 hash input encoding checks
(the `src/a`/`bc` versus `src/ab`/`c` fixtures differ; table spelling, key order and comments do not change the
digest; array order does).
The tag-`0x11` payload matches §41.5's golden bytes and its spelling, escape and array-order controls.
~~~

Full acceptance list · old

~~~text
- [ ] normal_build_inputs_blake3 computed for exactly the fifteen consumed rows (FD-01…06, FD-08…12, FD-15, FD-16, FD-18, FD-20) at their revs over src/, build.rs, [dependencies] and [features] by one recorded deterministic command; determinism, sensitivity and insensitivity checks pass
- [ ] Determinism: two runs byte-identical; sensitivity: a one-byte src/, build.rs, [dependencies] or [features] change in a scratch copy changes the row hash; insensitivity: README or [dev-dependencies] change does not
- [ ] Coverage: FD-07, FD-13 and FD-14 carry no value
- [ ] §56.0 JSON-lines line per row (journey null, stage inputs-hash-FD-NN); close reason specific to BD-004.04 (§56.0 rule 1; CGR-08)
- [ ] Encoding (§41.5 hash input encoding; cod_v2 M1): normal_build_inputs_blake3 hashes a fchem-normal-build-inputs-v1 domain record, then per crate a crate record, typed length-delimited path and bytes records in byte-wise path order and one canonical-TOML record; the src/a+bc versus src/ab+c fixtures differ and inline versus standard table spellings agree
- [ ] Canonical TOML (§41.5 hash input encoding): on scratch crates, a dotted-key spelling, reordered keys at any table level and an added or removed comment leave normal_build_inputs_blake3 unchanged; reordering one [features] array changes it
~~~

Full acceptance list · new

~~~text
- [ ] normal_build_inputs_blake3 computed for exactly the fifteen consumed rows (FD-01…06, FD-08…12, FD-15, FD-16, FD-18, FD-20) at their revs over src/, build.rs, [dependencies] and [features] by one recorded deterministic command; determinism, sensitivity and insensitivity checks pass
- [ ] Determinism: two runs byte-identical; sensitivity: a one-byte src/, build.rs, [dependencies] or [features] change in a scratch copy changes the row hash; insensitivity: README or [dev-dependencies] change does not
- [ ] Coverage: FD-07, FD-13 and FD-14 carry no value
- [ ] §56.0 JSON-lines line per row (journey null, stage inputs-hash-FD-NN); close reason specific to BD-004.04 (§56.0 rule 1; CGR-08)
- [ ] Encoding (§41.5 hash input encoding; cod_v2 M1): normal_build_inputs_blake3 hashes a fchem-normal-build-inputs-v1 domain record, then per crate a crate record, typed length-delimited path and bytes records in byte-wise path order and one canonical-TOML record; the src/a+bc versus src/ab+c fixtures differ and inline versus standard table spellings agree
- [ ] Canonical TOML (§41.5 hash input encoding): on scratch crates, a dotted-key spelling, reordered keys at any table level and an added or removed comment leave normal_build_inputs_blake3 unchanged; reordering one [features] array changes it The checker requires the exact golden payload bytes (including final LF); reordered keys, equivalent dotted, inline and standard tables, and equivalent string escapes produce identical bytes and reversed array order changes them.
~~~

Notes · old

~~~text
beads D1 proposals: D1P-014
R4 cc_p6: prose lines over 118 columns rewrapped, code spans kept whole (wording only)
D1P fix cc_f5: cod_v2 M1 (§41.5 hash input encoding: typed length-delimited records)
R5 cc_p8: D1 Phase C M1 check: §41.5 hash input encoding quoted in step 2 (tags 0x00/0x01/0x02/0x10/0x11, u64 LE length, canonical TOML rules); canonical-TOML property test (dotted spelling, key order, comments unchanged; array order changes); Done when and evidence aligned
~~~

Notes · new

~~~text
beads D1 proposals: D1P-014
R4 cc_p6: prose lines over 118 columns rewrapped, code spans kept whole (wording only)
D1P fix cc_f5: cod_v2 M1 (§41.5 hash input encoding: typed length-delimited records)
R5 cc_p8: D1 Phase C M1 check: §41.5 hash input encoding quoted in step 2 (tags 0x00/0x01/0x02/0x10/0x11, u64 LE length, canonical TOML rules); canonical-TOML property test (dotted spelling, key order, comments unchanged; array order changes); Done when and evidence aligned
D1P re-check fix cod_f3: M2
~~~

Done-when clause survival

| Old clause | Location or treatment after the fix |
|---|---|
| Fifteen consumed rows named exactly, keyed to their revs | Original Done when retained verbatim. |
| src/, build.rs, dependencies and features and one recorded deterministic command | Original Done when retained verbatim; only the canonical TOML payload is specified. |
| Determinism, sensitivity, insensitivity and a/bc versus ab/c | Original checks retained. |
| Table spelling, key order and comments invariant; array order sensitive | Original checks retained and exact bytes plus equivalent string escapes checked. |

### M2 · BD-020.04 (fc-bd-020-dio.4)

Release verified in ROUND_5_cc_p8 line 319.

Body block 1 · old

~~~text
   path in that order." The producer (BD-004) and every recomputing check (BD-020, BD-605) use this one encoding.
~~~

Body block 1 · new

~~~text
   path in that order." The producer (BD-004) and every recomputing check (BD-020, BD-605) use this one encoding.
   The clone digest has no TOML record. In fixture coverage, exercise the normal-build command against §41.5’s
   normative tag-`0x11` grammar and golden bytes; BD-605.01 still owns the live normal-build integrity arm.
~~~

Body block 2 · old

~~~text
  identically").
~~~

Body block 2 · new

~~~text
  identically").
- Normal-build encoding fixture: BD-004.04’s command produces the exact §41.5 golden tag-`0x11` payload;
  reordered keys, equivalent dotted, inline and standard tables and equivalent string escapes give the same
  bytes, and reversing the array changes them.
~~~

Full acceptance list · old

~~~text
- [ ] Each sibling clone equals its upstream.lock revision; .deps/frankensim tracked files re-hash to the recorded value with BD-004's command; drift or an unrestored tracked file fails; unit, sensitivity and E2E tests pass
- [ ] Unit: sibling one commit off fails naming it; unrestored re-resolved clone Cargo.lock fails; missing clone fails
- [ ] §56.0 JSON-lines line per sibling and for the re-hash; close reason specific to BD-020.04 (§56.0 rule 1; CGR-08)
- [ ] Encoding (§41.5 hash input encoding; cod_v2 M1): the re-hash xtask runs gives different digests for the a/bc and ab/c scratch clones, and on the real .deps/frankensim equals the deps_clone_blake3 BD-004's command wrote to FD-01

~~~

Full acceptance list · new

~~~text
- [ ] Each sibling clone equals its upstream.lock revision; .deps/frankensim tracked files re-hash to the recorded value with BD-004's command; drift or an unrestored tracked file fails; unit, sensitivity and E2E tests pass
- [ ] Unit: sibling one commit off fails naming it; unrestored re-resolved clone Cargo.lock fails; missing clone fails
- [ ] §56.0 JSON-lines line per sibling and for the re-hash; close reason specific to BD-020.04 (§56.0 rule 1; CGR-08)
- [ ] Encoding (§41.5 hash input encoding; cod_v2 M1): the re-hash xtask runs gives different digests for the a/bc and ab/c scratch clones, and on the real .deps/frankensim equals the deps_clone_blake3 BD-004's command wrote to FD-01; the fixture for the normal-build command requires the exact golden payload bytes (including final LF); reordered keys, equivalent dotted, inline and standard tables, and equivalent string escapes produce identical bytes and reversed array order changes them.

~~~

Notes · old

~~~text
R4 cc_p6: prose lines over 118 columns rewrapped (wording only)
R5 cc_p8: D1 Phase C M1 check: stale '[U] (D2P-01)' hash definition replaced by §41.5's deps_clone_blake3 text and the quoted hash input encoding; encoding unit test (a/bc versus ab/c, one digest on both paths)
~~~

Notes · new

~~~text
R4 cc_p6: prose lines over 118 columns rewrapped (wording only)
R5 cc_p8: D1 Phase C M1 check: stale '[U] (D2P-01)' hash definition replaced by §41.5's deps_clone_blake3 text and the quoted hash input encoding; encoding unit test (a/bc versus ab/c, one digest on both paths)
D1P re-check fix cod_f3: M2
~~~

### M4 and H5 · FW-10.10 (fc-fw-10-2oy7.10)

Release verified in ROUND_5_cc_p9 line 177.

Body block 1 · old

~~~text
  and KILL-GYM-40, G-GYM-43 (b), G-ID-40, G-RUNG-40's transfer arm, G-GYM-45 synthetic, G-GYM-46, G-GYM-510 and -511
~~~

Body block 1 · new

~~~text
  and KILL-GYM-40, G-GYM-43 (b), G-ID-40, G-GYM-45 synthetic, G-GYM-46, G-GYM-510 and -511
~~~

Body block 2 · old

~~~text
  unscored at the M4 exit; a scored arm keeps its measured disposition, and FW-24.13 hands the M4 interim
  disposition, never PASS).
~~~

Body block 2 · new

~~~text
  unscored at the capped M4 exit; a scored arm keeps its measured disposition).
~~~

Body block 3 · old

~~~text
  is kept (R4 Q16's default).
~~~

Body block 3 · new

~~~text
  is kept (R4 Q16's default).
- **G-RUNG-40 transfer interim proof (no completion edge):** read the candidate-bound M4 disposition directly
  from FW-24.10's interim producer when available. Neither FW-24.10's final arm nor FW-24.13 must close for this
  hand-off. The M5 record still decides final transfer; §54.10 governs the distinct capped M4 entry.
~~~

Body block 4 · old

~~~text
   its renderer path qualifies", every lane graduated or shelved, KILL-PORT-40).
~~~

Body block 4 · new

~~~text
   its renderer path qualifies", every lane graduated or shelved, KILL-PORT-40). For G-RUNG-40 transfer at M4,
   cite the current interim disposition and candidate-bound digest directly when available; otherwise record the
   arm pending or `Unavailable» with its reason, never `PASS». Use no wait on FW-24.10 or FW-24.13 completion.
   Keep the final M5 verdict and the separate §54.10 cap outcome, including any existing measured result.
   Where the no-data branch still governs (§54.0 rule 5), inventory this M4 candidate's affected outputs, each
   bound to the operative branch with the Estimated ceiling stated. Preserve independent model-free authority.
~~~

Body block 5 · old

~~~text
| Producer not closed | Listed "cited when FW-MM closes"; never PASS |
~~~

Body block 5 · new

~~~text
| Producer not closed (other than the M4 transfer interim disposition) | Listed "cited when FW-MM closes"; never PASS |
| M4 transfer evidence pending or unavailable | Record the actual reason with the interim disposition, never PASS or a wait on final closure |
~~~

Body block 6 · old

~~~text
### Unit
- The record schema check: every §54.6 field (Goal, Artifacts, Acceptance, Kill / freeze at exit, Crates created, Data
  and dates, Owner rulings due, May claim at exit, Process, architecture and lanes) is present.
### Property and metamorphic
- Planted defects (CGR-06), each failing: a row recorded PASS whose producer has not closed; a `PENDING` row counted
  as PASS; a kill with no disposition; a may-claim entry wider than §54.6's text; a refusal-engine exit recorded as a
  product exit (G-PORT-100).
- Cap and recorder rules (§54.10, §54.9), each failing: under a fixture 24-month cap, an exit record that omits any
  kill on the fixture branch manifest's applicable list (`KILL-DUR-02`, `KILL-RUNG-492`, `KILL-DUR-493`,
  `KILL-GYM-494`, `KILL-RUNG-495`, KILL-RUNG-40's transfer arm), records one as `MEASURED-MISS`, lacks one's §54.0
  rule 7 disposition, conclusion or action, overwrites a measured record, or lacks `OPEN-DUR-80`'s default beside
  them; a record carrying the original three but missing `KILL-GYM-494`; an entry that neither cites its producer's
  handed cap-state record (FW-12.03, FW-24.10, FW-31.06, FW-32.10, FW-33.08, FW-34.09) nor, for a row that never
  opened, is written from the manifest; a record whose module table lacks KILL-RUNG-151's decided state (FW-37.10) for
  a never-admitted rare-event host; a module built by an M2 or M3 bead with no month-24 entry in BD-175's table.
  Honest control: the capped fixture with every applicable kill `UNMEASURED-KILLED` (`Unavailable`, with its
  conclusion and action) beside the default, each citing its producer's record or written from the manifest, with
  KILL-RUNG-151's state recorded, passes.
- Honest control: a fixture exit with every producer closed and every row cited passes the record check.
- Metamorphic: regenerating the record from the same producer records gives a byte-identical record.
### End-to-end and logging
- E2E: the record generated from the producer records at the exit revision and checked by the phase evaluator.
- One JSON-lines object per row and kill, with the §56.0 fields: `ts`, `run`, `bead` = `"FW-10.10"`, `journey` =
  `null` (fixture named in `stage`), `stage`, `crate`, `git_rev`, `inputs` (producer record digests), `outcome`,
  `refusal`, `colour`, `grants`, `policy`, `budget`, `elapsed_ms`.
- A failing run prints the §54.6 field or row, its producer and producer-record digest, the recorded status, and the
  expected and actual check result; for a cap entry, the kill, its producer and whether the entry was handed or
  written from the manifest.
~~~

Body block 6 · new

~~~text
### Unit
- The record schema check: every §54.6 field (Goal, Artifacts, Acceptance, Kill / freeze at exit, Crates created, Data
  and dates, Owner rulings due, May claim at exit, Process, architecture and lanes) is present.
### Property and metamorphic
- Planted defects (CGR-06), each failing: a row recorded PASS whose producer has not closed; a `PENDING` row counted
  as PASS; a kill with no disposition; a may-claim entry wider than §54.6's text; a refusal-engine exit recorded as a
  product exit (G-PORT-100).
- Cap and recorder rules (§54.10, §54.9), each failing: under a fixture 24-month cap, an exit record that omits any
  kill on the fixture branch manifest's applicable list (`KILL-DUR-02`, `KILL-RUNG-492`, `KILL-DUR-493`,
  `KILL-GYM-494`, `KILL-RUNG-495`, KILL-RUNG-40's transfer arm), records one as `MEASURED-MISS`, lacks one's §54.0
  rule 7 disposition, conclusion or action, overwrites a measured record, or lacks `OPEN-DUR-80`'s default beside
  them; a record carrying the original three but missing `KILL-GYM-494`; an entry that neither cites its producer's
  handed cap-state record (FW-12.03, FW-24.10, FW-31.06, FW-32.10, FW-33.08, FW-34.09) nor, for a row that never
  opened, is written from the manifest; a record whose module table lacks KILL-RUNG-151's decided state (FW-37.10) for
  a never-admitted rare-event host; a module built by an M2 or M3 bead with no month-24 entry in BD-175's table.
  Honest control: the capped fixture with every applicable kill `UNMEASURED-KILLED` (`Unavailable`, with its
  conclusion and action) beside the default, each citing its producer's record or written from the manifest, with
  KILL-RUNG-151's state recorded, passes.
- Honest control: a fixture exit with every producer closed and every row cited passes the record check.
- Metamorphic: regenerating the record from the same producer records gives a byte-identical record.
### End-to-end and logging
- E2E: the record generated from the producer records at the exit revision and checked by the phase evaluator.
- One JSON-lines object per row and kill, with the §56.0 fields: `ts`, `run`, `bead` = `"FW-10.10"`, `journey` =
  `null` (fixture named in `stage`), `stage`, `crate`, `git_rev`, `inputs` (producer record digests), `outcome`,
  `refusal`, `colour`, `grants`, `policy`, `budget`, `elapsed_ms`.
- A failing run prints the §54.6 field or row, its producer and producer-record digest, the recorded status, and the
  expected and actual check result; for a cap entry, the kill, its producer and whether the entry was handed or
  written from the manifest.
- M4 hand-off: with FW-24.13 still open and eligible measurements arriving in M5, read the interim record's
  candidate-bound digest and record its non-PASS state. A planted generic wait placeholder, interim PASS or
  omission of the available digest fails. Check the pending/Unavailable reason when no interim record is available.
- No-data continuity: with the branch still active, an otherwise valid affected M4 API result missing its
  ceiling fails the exit; binding the branch and stating the ceiling passes. Verified arithmetic remains exempt.
~~~

Body block 7 · old

~~~text
The G-WEDGE-04 exit record cites §54.6 by number and carries its acceptance (rows 1–5, the G-CLM-05 worked cases at
p₀ = 0.8, G-PORT-100), its kill and freeze list with each disposition, its data, owner rulings and may-claim row,
and the §54.0 rule 5 lists, each item from its producer or marked "cited when FW-MM closes"; the planted defects fail.
It is the unified M4 exit record (§56.6 row 10): rows 7 and 11 and the §54.9 module verdicts assembled, each
M2- or M3-built module's month-24 entry in BD-175's table, and under a 24-month cap §54.10's dispositions recorded for
every kill the branch manifest lists, each citing its producer's record or written from the manifest, with
KILL-RUNG-151 recorded where it falls due at the M4 exit.
~~~

Body block 7 · new

~~~text
The G-WEDGE-04 exit record cites §54.6 by number and carries its acceptance (rows 1–5, the G-CLM-05 worked cases at
p₀ = 0.8, G-PORT-100), its kill and freeze list with each disposition, its data, owner rulings and may-claim row,
and the §54.0 rule 5 lists, each item from its producer or marked "cited when FW-MM closes"; the planted defects fail.
It is the unified M4 exit record (§56.6 row 10): rows 7 and 11 and the §54.9 module verdicts assembled, each
M2- or M3-built module's month-24 entry in BD-175's table, and under a 24-month cap §54.10's dispositions recorded for
every kill the branch manifest lists, each citing its producer's record or written from the manifest, with
KILL-RUNG-151 recorded where it falls due at the M4 exit.
G-RUNG-40 has its directly sourced interim disposition at M4 (available digest or a reasoned pending/unavailable
record, never PASS), independent of final closure. When the no-data branch governs, the M4 candidate passes
§54.0 rule 5's output inventory.
~~~

Full acceptance list · old

~~~text
- [ ] The G-WEDGE-04 exit record cites §54.6 by number and carries its acceptance (rows 1–5, the G-CLM-05 worked cases at p₀ = 0.8, G-PORT-100), its kill and freeze list with each disposition, its data, owner rulings (OPEN-OWN-08) and may-claim row verbatim, and the §54.0 rule 5 lists, each item from its producer or marked "cited when FW-MM closes"
- [ ] The five planted defects fail and the honest control passes (CGR-06); regeneration is byte-identical
- [ ] Logs with the §56.0 fields and bead = FW-10.10; close reason specific to FW-10.10 (CGR-08, PD-59)
- [ ] The exit record also carries §54.6's Goal, Artifacts, Crates created and Process, architecture and lanes fields, and the kill list includes KILL-GYM-40 (arm (p)) and KILL-PORT-40, each decided measured or UNMEASURED-KILLED (E036), with BET-14's no-kill wording; the schema check covers all nine §54.6 fields
- [ ] The record is the unified M4 exit record (§56.6 row 10): assembled from row 7 (FW-07.10), row 11 (FW-11, cited when it closes) and the §54.9 module verdicts, with each M2- or M3-built module's month-24 graduation/shelving entry in BD-175's table; under OPEN-OWN-08's 24-month cap it records that the plan ends at G-WEDGE-04, assembles any qualifying shorter-H DUR4 (§9.6), and records every applicable M5/M6 kill the branch manifest lists (among them KILL-DUR-02, KILL-RUNG-492, KILL-DUR-493, KILL-GYM-494, KILL-RUNG-495 and KILL-RUNG-40's transfer arm when their work never opens) as UNMEASURED-KILLED with status Unavailable and its §54.0 rule 7 conclusion and action, keeping any measured record, beside OPEN-DUR-80's governing default (§54.10); the cap and recorder planted checks fail, including a record missing an applicable kill outside the original three, and the honest control passes
- [ ] Under the 24-month cap each applicable kill's entry cites its producer's cap-state record (FW-12.03, FW-24.10, FW-31.06, FW-32.10, FW-33.08, FW-34.09) or, where that row never opened, is written from the branch manifest (§56.7 item 5) in the same form; KILL-RUNG-151 (FW-37.10) is recorded when its date falls at the M4 exit (§51.1; §37.5 row 5; §54.9); planted entries missing either fail and the honest control passes
~~~

Full acceptance list · new

~~~text
- [ ] The G-WEDGE-04 exit record cites §54.6 by number and carries its acceptance (rows 1–5, the G-CLM-05 worked cases at p₀ = 0.8, G-PORT-100), its kill and freeze list with each disposition, its data, owner rulings (OPEN-OWN-08) and may-claim row verbatim, and the §54.0 rule 5 lists, each item from its producer or marked "cited when FW-MM closes"; at M4 cite the current candidate-bound G-RUNG-40 interim digest directly or record pending/Unavailable with reason, never PASS and without waiting on FW-24.10 or FW-24.13 completion. Retain the §54.10 cap case and final M5 record. If the no-data branch still governs, each affected M4 output binds that record and states the Estimated ceiling under §54.0 rule 5.
- [ ] The five planted defects fail and the honest control passes (CGR-06); regeneration is byte-identical The delayed-transfer hand-off and persistent no-data controls also pass.
- [ ] Logs with the §56.0 fields and bead = FW-10.10; close reason specific to FW-10.10 (CGR-08, PD-59)
- [ ] The exit record also carries §54.6's Goal, Artifacts, Crates created and Process, architecture and lanes fields, and the kill list includes KILL-GYM-40 (arm (p)) and KILL-PORT-40, each decided measured or UNMEASURED-KILLED (E036), with BET-14's no-kill wording; the schema check covers all nine §54.6 fields
- [ ] The record is the unified M4 exit record (§56.6 row 10): assembled from row 7 (FW-07.10), row 11 (FW-11, cited when it closes) and the §54.9 module verdicts, with each M2- or M3-built module's month-24 graduation/shelving entry in BD-175's table; under OPEN-OWN-08's 24-month cap it records that the plan ends at G-WEDGE-04, assembles any qualifying shorter-H DUR4 (§9.6), and records every applicable M5/M6 kill the branch manifest lists (among them KILL-DUR-02, KILL-RUNG-492, KILL-DUR-493, KILL-GYM-494, KILL-RUNG-495 and KILL-RUNG-40's transfer arm when their work never opens) as UNMEASURED-KILLED with status Unavailable and its §54.0 rule 7 conclusion and action, keeping any measured record, beside OPEN-DUR-80's governing default (§54.10); the cap and recorder planted checks fail, including a record missing an applicable kill outside the original three, and the honest control passes
- [ ] Under the 24-month cap each applicable kill's entry cites its producer's cap-state record (FW-12.03, FW-24.10, FW-31.06, FW-32.10, FW-33.08, FW-34.09) or, where that row never opened, is written from the branch manifest (§56.7 item 5) in the same form; KILL-RUNG-151 (FW-37.10) is recorded when its date falls at the M4 exit (§51.1; §37.5 row 5; §54.9); planted entries missing either fail and the honest control passes
~~~

Notes · old

~~~text
R3 cc_p4: kill list adds KILL-GYM-40 (p) and KILL-PORT-40 with the E036 and BET-14 wording; step 6 and the schema check carry §54.6's Goal, Artifacts, Crates created and Process rows (§54.6); failing-run line
beads D1 proposals: D1P-007, D1P-039
R4 cc_p7: over-width paragraphs from the D1 integration reflowed to 118 characters (code spans kept whole, word sequence unchanged)
R4 cc_p7: delivers amended row 10's unified M4 exit record; step 4 quotes §56.6 row 10, §54.9's recorder rule and §54.10's cap row verbatim (D1P-007, D1P-039); Inputs add FW-31 (KILL-RUNG-492) and FW-32 (KILL-DUR-493); cap and recorder planted checks with an honest control; Done when extended; one acceptance item appended
D1P fix cc_f5: cod_v2 H2 (§54.10 kill list from the branch manifest)
R5 cc_p9: Inputs name each §54.10 cap producer child (FW-12.03, FW-24.10/.13, FW-31.06, FW-32.10, FW-33.08/.09, FW-34.09/.10) and FW-37.10 (KILL-RUNG-151, due at the M4 exit under the cap, §51.1); a never-opened row's entry is written here; step 1 splits row 5 with FW-07.10; step 2, step 4, the cap test, failing print, Done when and refs follow; one acceptance item appended
~~~

Notes · new

~~~text
R3 cc_p4: kill list adds KILL-GYM-40 (p) and KILL-PORT-40 with the E036 and BET-14 wording; step 6 and the schema check carry §54.6's Goal, Artifacts, Crates created and Process rows (§54.6); failing-run line
beads D1 proposals: D1P-007, D1P-039
R4 cc_p7: over-width paragraphs from the D1 integration reflowed to 118 characters (code spans kept whole, word sequence unchanged)
R4 cc_p7: delivers amended row 10's unified M4 exit record; step 4 quotes §56.6 row 10, §54.9's recorder rule and §54.10's cap row verbatim (D1P-007, D1P-039); Inputs add FW-31 (KILL-RUNG-492) and FW-32 (KILL-DUR-493); cap and recorder planted checks with an honest control; Done when extended; one acceptance item appended
D1P fix cc_f5: cod_v2 H2 (§54.10 kill list from the branch manifest)
R5 cc_p9: Inputs name each §54.10 cap producer child (FW-12.03, FW-24.10/.13, FW-31.06, FW-32.10, FW-33.08/.09, FW-34.09/.10) and FW-37.10 (KILL-RUNG-151, due at the M4 exit under the cap, §51.1); a never-opened row's entry is written here; step 1 splits row 5 with FW-07.10; step 2, step 4, the cap test, failing print, Done when and refs follow; one acceptance item appended
D1P re-check fix cod_f3: M4 and H5
~~~

Done-when clause survival

| Old clause | Location or treatment after the fix |
|---|---|
| §54.6 G-WEDGE-04 record: acceptance rows 1–5, G-CLM-05 p₀ and G-PORT-100, kills/freezes/dispositions, data/owner/may-claim and rule 5 lists | Original Done when retained; the M4 transfer interim is explicitly read without waiting. |
| Each list item cites its producer or later closure; planted defects fail | Retained for existing cases; the interim transfer has its own mandatory direct-or-reasoned record. |
| Unified M4 assembly from rows 7 and 11 and §54.9 verdicts, each month-24 BD-175 module entry | Original Done when retained. |
| 24-month cap dispositions from producer or branch manifest; due KILL-RUNG-151 | Original Done when retained; cap remains separate from interim and final transfer. |

M2 fixture check: the published §41.5 payload parses identically to three equivalent inline, standard and dotted inputs, including a basic-string escape. A reversed array parses differently and the fixture ends in LF. The checker comparison here is at the specification level.

### H2 · FW-14.01 (fc-fw-14-lbz3.1)

Release verified in ROUND_5_cc_p9 line 219.

Body block 1 · old

~~~text
  open. The amended cell asks for an attempt, not an admitted mapping [U: whether a pair whose KILL-DUR-02 fired may
  open; fail-closed default: it is not open, since its fallback leaves no DUR3 mapping for the package's DUR3
  evidence (FW-14.04)].
~~~

Body block 1 · new

~~~text
  open. When the amended opening conditions hold, a recorded attempt opens the roadmap for that pair.
  A fired KILL-DUR-02 bars its DUR3 mapping and every decision-grade use; the disposition and any
  admitted DUR2-only result are recorded separately. FW-14.04 still requires admitted DUR3 evidence.
~~~

Body block 2 · old

~~~text
   on "the reserved, method-matched use-near holdout" and its detector-power report (C142), or an attempt still
   pending its holdout. A pair with no attempt, a pair whose KILL-DUR-02 fired, or whose mapping "returns to DUR2
   with the reason", is not open.
~~~

Body block 2 · new

~~~text
   on the reserved, method-matched use-near holdout and its detector-power report (C142), or a recorded
   attempt with its current disposition. Once G-DUR-80 is green and the registered M5 series is under way,
   the attempt opens this roadmap for the pair without awaiting G-WEDGE-05. Record a fired KILL-DUR-02 or
   a failed §9.5 holdout separately: it bars the affected DUR3 mapping and decision-grade use; DUR2 only
   where admitted. Use requires FW-14.04's admitted DUR3 mapping and §9.5 proof and the approved amendment.
~~~

Body block 3 · old

~~~text
- A planted pair whose mapping is DUR2, or whose KILL-DUR-02 fired, is recorded not open.
~~~

Body block 3 · new

~~~text
- A planted pair with a recorded attempt and a fired KILL-DUR-02 opens the roadmap on the eligible branch.
  The mapping is barred, any admitted DUR2-only result remains separate and decision-grade use is blocked.
~~~

Body block 4 · old

~~~text
a pair with an attempt and no fired KILL-DUR-02 opens
~~~

Body block 4 · new

~~~text
a pair with a recorded attempt opens
~~~

Body block 5 · old

~~~text
- A planted pair whose §9.5 holdout interval crosses a material bound is not open: "A missing marker, an empty holdout
  or an interval crossing a bound leaves the claim at DUR2 with the reason".
~~~

Body block 5 · new

~~~text
- A planted recorded attempt whose §9.5 holdout crosses a material bound opens the roadmap when the opening
  conditions hold, with the affected claim kept at DUR2 only where admitted, with its reason. A missing marker
  or empty holdout also bars the DUR3 mapping and decision-grade use.
~~~

Body block 6 · old

~~~text
| KILL-DUR-02 fired for a pair | That pair not opened; "DUR2 only where admitted" |
~~~

Body block 6 · new

~~~text
| KILL-DUR-02 fired for a pair with a recorded attempt | Roadmap opens if otherwise eligible; no affected DUR3 mapping or decision-grade use; DUR2 only where admitted |
~~~

Body block 7 · old

~~~text
G-DUR-80 green and the M5 DUR2/DUR3 series under way (FW-12.04's sealed registrations under 36 months) are confirmed,
or their absence recorded (under the 24-month cap: row not opened, OPEN-DUR-80's default at the M4 exit, §54.10);
each endpoint and family is recorded open (its FW-12.03 admission attempt recorded and KILL-DUR-02 not fired, with
any admitted mapping's §9.5 holdout record and power report) or not open with its reason; OPEN-DUR-80's state is
recorded; the property checks pass.
~~~

Body block 7 · new

~~~text
G-DUR-80 green and the M5 DUR2/DUR3 series under way (FW-12.04's sealed registrations under 36 months) are confirmed,
or their absence recorded (under the 24-month cap: row not opened, OPEN-DUR-80's default at the M4 exit, §54.10);
each endpoint and family is recorded open on its FW-12.03 admission attempt (or not open with its reason);
any admitted mapping's §9.5 holdout record and power report are cited, and a fired KILL-DUR-02 or failed holdout bars
its DUR3 mapping and decision-grade use, with the DUR2-only disposition recorded separately; OPEN-DUR-80's state is
recorded; the property checks pass.
~~~

Full acceptance list · old

~~~text
- [ ] G-DUR-80 green (BD-504) and the M5 DUR2/DUR3 series under way (FW-12.01 at 36 months, FW-12.04's sealed registrations) are confirmed, or their absence recorded (under the 24-month cap: row not opened, OPEN-DUR-80's default at the M4 exit, §54.10), never awaiting G-WEDGE-05; each endpoint and family is recorded open (its FW-12.03 DUR3 admission attempt recorded and KILL-DUR-02 not fired, with any admitted mapping's §9.5 holdout record and power report) or not open with its reason; OPEN-DUR-80's state at opening is recorded; the property checks pass
- [ ] A DUR2 mapping, a fired KILL-DUR-02, a holdout interval crossing a material bound, or a G-DUR-80 arm not PASS leaves the pair or the row unopened
- [ ] Per-pair logs with the §56.0 fields and bead = FW-14.01; close reason specific to FW-14.01 (CGR-08)
- [ ] Per amended §56.6 row 14 the row opens on G-DUR-80 green and the M5 DUR2/DUR3 series under way (FW-12.01 at 36 months, FW-12.04's sealed registrations), never on G-WEDGE-05, and this child has no edge to FW-12.08: a planted fixture with the series under way while G-WEDGE-05 is still open opens the row; a pair opens when FW-12.03's DUR3 admission attempt is recorded and its KILL-DUR-02 has not fired, but supports no decision-grade use until FW-14.04 holds its admitted DUR3 mapping and §9.5 holdout record, with KILL-DUR-02 and the owner-approved amendment gate (FW-14.08) still applying; under the 24-month cap the row is not opened and OPEN-DUR-80's default is recorded at the M4 exit (§54.10); OPEN-DUR-80's state at opening is recorded
~~~

Full acceptance list · new

~~~text
- [ ] G-DUR-80 green (BD-504) and the M5 DUR2/DUR3 series under way (FW-12.01 at 36 months, FW-12.04's sealed registrations) are confirmed, or their absence recorded (under the 24-month cap: row not opened, OPEN-DUR-80's default at the M4 exit, §54.10), never awaiting G-WEDGE-05; each endpoint and family is recorded open (its FW-12.03 DUR3 admission attempt recorded, with any admitted mapping's §9.5 holdout record and power report; any KILL-DUR-02 disposition and the permitted DUR2-only result recorded separately) or not open with its reason; OPEN-DUR-80's state at opening is recorded; the property checks pass
- [ ] A missing attempt leaves the pair unopened, and a G-DUR-80 arm not PASS leaves the row unopened. A recorded attempt whose holdout crosses the material bound opens the roadmap as otherwise eligible, with the affected DUR3 mapping and decision-grade use barred and DUR2 only where admitted under KILL-DUR-02.
- [ ] Per-pair logs with the §56.0 fields and bead = FW-14.01; close reason specific to FW-14.01 (CGR-08)
- [ ] Per amended §56.6 row 14 the row opens on G-DUR-80 green and the M5 DUR2/DUR3 series under way (FW-12.01 at 36 months, FW-12.04's sealed registrations), never on G-WEDGE-05, and this child has no edge to FW-12.08: a planted fixture with the series under way while G-WEDGE-05 is still open opens the row; Once G-DUR-80 is green and the registered M5 checkpoint series is under way, record the roadmap open for the endpoint and family on FW-12.03's recorded DUR3 admission attempt, without awaiting G-WEDGE-05. Record any KILL-DUR-02 disposition and DUR2-only result separately. A fired KILL-DUR-02 or failed §9.5 holdout bars the affected DUR3 mapping and every decision-grade use. Only an admitted DUR3 mapping with its §9.5 evidence and the owner-approved amendment gate can support such use; under the 24-month cap the row is not opened and OPEN-DUR-80's default is recorded at the M4 exit (§54.10); OPEN-DUR-80's state at opening is recorded
~~~

Notes · old

~~~text
R3 cc_p4: edge to the FW-12 epic retargeted to FW-12.08 (close-out, G-WEDGE-05; DECOMPOSE_BRIEF polishing fix); Inputs and references say so
R3 cc_p4: Inputs name FW-12.03 (via FW-12.08) as the producer of the DUR3 admission and KILL-DUR-02 records, replacing a [U] that said no bead admits; failing-run line
beads D1 proposals: D1P-049, D1P-007
R4 cc_p7: over-width paragraphs from the D1 integration reflowed to 118 characters (code spans kept whole, word sequence unchanged)
R4 cc_p7: Inputs, design, tests, failure modes and Done when follow amended row 14's Opens-on (D1P-049): M5 series under way (FW-12.04, edge added) and a DUR3 admission attempted, no G-WEDGE-05 wait; under the cap the M4-exit default (§54.10); KILL-DUR-02-fired pairs stay closed as a [U] default; FW-12.08 edge kept (removal proposed); Parent's unclosed parenthesis closed; superseding acceptance item appended
D1P fix cc_f5: cod_v2 H3 (no G-WEDGE-05 wait; FW-12.08 edge removed; items 1 and 4 rewritten in place)
R5 cc_p9: Inputs named the pre-amendment three kills beside OPEN-DUR-80's M4-exit default; now every applicable M5/M6 kill FW-10.10's branch manifest lists (amended §54.10, §56.7)
~~~

Notes · new

~~~text
R3 cc_p4: edge to the FW-12 epic retargeted to FW-12.08 (close-out, G-WEDGE-05; DECOMPOSE_BRIEF polishing fix); Inputs and references say so
R3 cc_p4: Inputs name FW-12.03 (via FW-12.08) as the producer of the DUR3 admission and KILL-DUR-02 records, replacing a [U] that said no bead admits; failing-run line
beads D1 proposals: D1P-049, D1P-007
R4 cc_p7: over-width paragraphs from the D1 integration reflowed to 118 characters (code spans kept whole, word sequence unchanged)
R4 cc_p7: Inputs, design, tests, failure modes and Done when follow amended row 14's Opens-on (D1P-049): M5 series under way (FW-12.04, edge added) and a DUR3 admission attempted, no G-WEDGE-05 wait; under the cap the M4-exit default (§54.10); KILL-DUR-02-fired pairs stay closed as a [U] default; FW-12.08 edge kept (removal proposed); Parent's unclosed parenthesis closed; superseding acceptance item appended
D1P fix cc_f5: cod_v2 H3 (no G-WEDGE-05 wait; FW-12.08 edge removed; items 1 and 4 rewritten in place)
R5 cc_p9: Inputs named the pre-amendment three kills beside OPEN-DUR-80's M4-exit default; now every applicable M5/M6 kill FW-10.10's branch manifest lists (amended §54.10, §56.7)
D1P re-check fix cod_f3: H2
~~~

Done-when clause survival

| Old clause | Location or treatment after the fix |
|---|---|
| G-DUR-80 green, 36-month series under way; FW-12.01/.04 evidence; cap/default at M4 | Retained in the same Done when and acceptance item 1. |
| FW-12.03 attempt per endpoint and family; admitted mapping holdout and power report | All evidence retained. The attempt opens the roadmap; KILL-DUR-02 and §9.5 still restrict use. |
| Keep pair state and reason, OPEN-DUR-80 state, property checks | Retained; test opens on the attempted pair and refuses use on failed holdout. |

### M1 · FW-19.01 (fc-fw-19-c89x.1)

Release verified in ROUND_5_cc_p9 line 260.

Body block 1 · old

~~~text
| No admitted worker on a BD-606 runner | Opens; live measurements `Unavailable` (`FCHEM-SUB-HOST-UNQUALIFIED`) |
~~~

Body block 1 · new

~~~text
| No BD-606-qualified runner for the live measurement | ADR opens worker-free work; live measurement Unavailable; scheduling on the unqualified host refuses FCHEM-SUB-HOST-UNQUALIFIED |
| Runner qualified, worker unadmitted | ADR opens worker-free work; live measurement Unavailable; continuum evaluation refuses FCHEM-WK-NOT-ADMITTED |
~~~

Body block 2 · old

~~~text
  listing a live worker measurement PASS without a qualified runner fails.
~~~

Body block 2 · new

~~~text
  listing a live worker measurement PASS without a qualified runner fails. Scheduling on an unqualified host
  refuses `FCHEM-SUB-HOST-UNQUALIFIED`. With a qualified runner but no admitted worker, continuum evaluation
  refuses `FCHEM-WK-NOT-ADMITTED` and the live arm remains `Unavailable`, never PASS. With a qualified runner
  and an admitted worker, the live-path control is eligible; without the ADR the row remains unopened.
~~~

Full acceptance list · old

~~~text
- [ ] OPEN-RUNG-40's ADR (consumer, journey step, ratchet count ≤ 12, and registered strictly as a Describe capability operation under §43.6's seven control verbs, never a new frame kind (D1P-054)), the worker's admission, the runner's BD-606 qualification, BD-302/304/307's records and the untouched-cluster count are recorded; the row is recorded opened or not with its reason
- [ ] Without the ADR the row is recorded not opened and OPEN-RUNG-40's default stands; with the ADR and no admitted worker on a BD-606-qualified runner the row opens for capability declarations and non-runner self-checks and every live worker measurement is recorded Unavailable, never a worker pass; an ADR naming no consumer or a count above 12, or adding a new FCHEMWK frame kind, is not accepted
- [ ] Log with the §56.0 fields and bead = FW-19.01; close reason specific to FW-19.01 (CGR-08)
- [ ] Under amended §56.6 row 19 (D1P-054) the row opens on OPEN-RUNG-40's ADR, and without an admitted worker on a BD-606-qualified runner only the live worker measurements close Unavailable, the live worker qualification being recorded separately; an ADR that adds a new FCHEMWK frame kind is not accepted (§20A.5, §43.6)
~~~

Full acceptance list · new

~~~text
- [ ] OPEN-RUNG-40's ADR (consumer, journey step, ratchet count ≤ 12, and registered strictly as a Describe capability operation under §43.6's seven control verbs, never a new frame kind (D1P-054)), the worker's admission, the runner's BD-606 qualification, BD-302/304/307's records and the untouched-cluster count are recorded; the row is recorded opened or not with its reason
- [ ] Without the ADR the row is recorded not opened and OPEN-RUNG-40's default stands; with the ADR and no admitted worker on a BD-606-qualified runner the row opens for capability declarations and non-runner self-checks and every live worker measurement is recorded Unavailable, never a worker pass; an ADR naming no consumer or a count above 12, or adding a new FCHEMWK frame kind, is not accepted Distinguish a refusal for scheduling on an unqualified host (FCHEM-SUB-HOST-UNQUALIFIED) from continuum evaluation on a qualified runner with an unadmitted worker (FCHEM-WK-NOT-ADMITTED); both live arms are Unavailable, never PASS.
- [ ] Log with the §56.0 fields and bead = FW-19.01; close reason specific to FW-19.01 (CGR-08)
- [ ] Under amended §56.6 row 19 (D1P-054) the row opens on OPEN-RUNG-40's ADR, and without an admitted worker on a BD-606-qualified runner only the live worker measurements close Unavailable, the live worker qualification being recorded separately; an ADR that adds a new FCHEMWK frame kind is not accepted (§20A.5, §43.6)
~~~

Notes · old

~~~text
R3 cc_p4: E2E now says what a failing check prints (planted state, expected and recorded condition, digest)
beads D1 proposals: D1P-054
R4 cc_p7: over-width paragraphs from the D1 integration reflowed to 118 characters (code spans kept whole, word sequence unchanged)
R4 cc_p7: amended row 19 Opens-on (D1P-054): quoted; the property check, failure row and Done when no longer leave the row unopened without a runner (only live measurements close Unavailable); OPEN-RUNG-40 quote, ADR ratchet count and a new-frame-kind check restored; one superseding acceptance item
D1P fix cc_f5: cod_v2 H4 (Describe-declared operation only; no-runner opens with live arms Unavailable)
~~~

Notes · new

~~~text
R3 cc_p4: E2E now says what a failing check prints (planted state, expected and recorded condition, digest)
beads D1 proposals: D1P-054
R4 cc_p7: over-width paragraphs from the D1 integration reflowed to 118 characters (code spans kept whole, word sequence unchanged)
R4 cc_p7: amended row 19 Opens-on (D1P-054): quoted; the property check, failure row and Done when no longer leave the row unopened without a runner (only live measurements close Unavailable); OPEN-RUNG-40 quote, ADR ratchet count and a new-frame-kind check restored; one superseding acceptance item
D1P fix cc_f5: cod_v2 H4 (Describe-declared operation only; no-runner opens with live arms Unavailable)
D1P re-check fix cod_f3: M1
~~~

### M5 · FW-20.02 (fc-fw-20-d3hr.2)

Release verified in ROUND_5_cc_p9 line 273.

Body block 1 · old

~~~text
- **Opening precondition, checked first.** FW-20.01 recorded the row opened; otherwise this child records "not
  opened".
~~~

Body block 1 · new

~~~text
- **Opening precondition, checked first.** FW-20.01 recorded the row opened. On the unopened branch write `not opened`, dated and bound to FW-20.01's opening record, listing the deferred scientific arms. This
  is the deadline predecessor receipt; do not run the comparison or record `PASS`.
~~~

Body block 2 · old

~~~text
Every compared interface binds the card's measured value and interval as its own slot; folding into bulk k and
out-of-box points refuse; uncovered interfaces are listed; the tests pass.
~~~

Body block 2 · new

~~~text
On the opened branch, Every compared interface binds the card's measured value and interval as its own slot; folding into bulk k and
out-of-box points refuse; uncovered interfaces are listed; the tests pass.
On the unopened branch the dated `not opened` receipt cites FW-20.01 and lists the deferred
scientific arms; it satisfies the deadline predecessor without executing a comparison or claiming `PASS`.
~~~

Body block 3 · old

~~~text
Test names, the logs, and a close reason specific to FW-20.02 (§56.0 rule 1; CGR-08).
~~~

Body block 3 · new

~~~text
Test names, the logs, and a close reason specific to FW-20.02 (§56.0 rule 1; CGR-08).
For an unopened row, the dated `not opened` record and its §56.0 log and close reason are the evidence;
measured data, sealed scientific inputs and scoring evidence are required only for their applicable opened form.
~~~

Full acceptance list · old

~~~text
- [ ] Every compared interface binds the measured interface-resistance card's value and interval as its own slot, origin Measured; a law folding it into bulk k is refused, and a layer k slot never carries it
- [ ] A point outside the card's measured axes refuses FCHEM-PROT-OUT-OF-BOX with no extrapolation; an interface type the card does not cover leaves that design unevaluated and listed
- [ ] Logs with the §56.0 fields and bead = FW-20.02; close reason specific to FW-20.02 (CGR-08)
~~~

Full acceptance list · new

~~~text
- [ ] Opened scientific branch — Every compared interface binds the measured interface-resistance card's value and interval as its own slot, origin Measured; a law folding it into bulk k is refused, and a layer k slot never carries it. On an unopened row, emit the dated branch-specific not-open/not-run record, cite FW-20.01 and list the deferred scientific arms. This satisfies the deadline predecessor receipt with no comparison execution or PASS.
- [ ] Opened scientific branch — A point outside the card's measured axes refuses FCHEM-PROT-OUT-OF-BOX with no extrapolation; an interface type the card does not cover leaves that design unevaluated and listed
- [ ] Logs with the §56.0 fields and bead = FW-20.02; close reason specific to FW-20.02 (CGR-08)
~~~

Notes · old

~~~text
R3 cc_p4: E2E now says what a failing run prints (interface, axes vs card range, expected and actual)
R5 cc_p9: the out-of-axes unit test now names FCHEM-PROT-OUT-OF-BOX (the failure row's code; acceptance item 2 already states it)
~~~

Notes · new

~~~text
R3 cc_p4: E2E now says what a failing run prints (interface, axes vs card range, expected and actual)
R5 cc_p9: the out-of-axes unit test now names FCHEM-PROT-OUT-OF-BOX (the failure row's code; acceptance item 2 already states it)
D1P re-check fix cod_f3: M5
~~~

Done-when clause survival

| Old clause | Location or treatment after the fix |
|---|---|
| Measured interface value and interval in their own slot | Retained for the applicable opened form. Only the dated branch receipt substitutes when unopened. |
| Folding into bulk k and out-of-box points refuse | Retained for the applicable opened form. Only the dated branch receipt substitutes when unopened. |
| Uncovered interfaces listed and tests pass | Retained for the applicable opened form. Only the dated branch receipt substitutes when unopened. |

### M5 · FW-20.03 (fc-fw-20-d3hr.3)

Release verified in ROUND_5_cc_p9 line 273.

Body block 1 · old

~~~text
- **Opening precondition, checked first.** FW-20.01 recorded the row opened; otherwise this child records "not
  opened".
~~~

Body block 1 · new

~~~text
- **Opening precondition, checked first.** FW-20.01 recorded the row opened. On the unopened branch write `not opened`, dated and bound to FW-20.01's opening record, listing the deferred scientific arms. This
  is the deadline predecessor receipt; do not run the comparison or record `PASS`.
~~~

Body block 2 · old

~~~text
The constraint record, the uniform design and each layered or graded design meeting every constraint are recorded and
sealed by digest; constraint breakers are refused and unmakeable designs listed; the tests pass.
~~~

Body block 2 · new

~~~text
On the opened branch, The constraint record, the uniform design and each layered or graded design meeting every constraint are recorded and
sealed by digest; constraint breakers are refused and unmakeable designs listed; the tests pass.
On the unopened branch the dated `not opened` receipt cites FW-20.01 and lists the deferred
scientific arms; it satisfies the deadline predecessor without executing a comparison or claiming `PASS`.
~~~

Body block 3 · old

~~~text
The sealed design-set record, test names, the logs, and a close reason specific to FW-20.03 (§56.0 rule 1; CGR-08).
~~~

Body block 3 · new

~~~text
The sealed design-set record, test names, the logs, and a close reason specific to FW-20.03 (§56.0 rule 1; CGR-08).
For an unopened row, the dated `not opened` record and its §56.0 log and close reason are the evidence;
measured data, sealed scientific inputs and scoring evidence are required only for their applicable opened form.
~~~

Full acceptance list · old

~~~text
- [ ] The constraint record (mass, latent capacity, raw-material budget, one contact and load boundary) is fixed; the uniform design (equal to None) and each layered or graded design meeting every constraint are built and sealed by digest before any objective is computed
- [ ] A design breaking a constraint is refused before evaluation; a layer or interface no SRP domain or measured route card can make is excluded and listed; redistributing a fixed capsule inventory leaves mass, latent capacity and cost unchanged
- [ ] Logs with the §56.0 fields and bead = FW-20.03; close reason specific to FW-20.03 (CGR-08)
~~~

Full acceptance list · new

~~~text
- [ ] Opened scientific branch — The constraint record (mass, latent capacity, raw-material budget, one contact and load boundary) is fixed; the uniform design (equal to None) and each layered or graded design meeting every constraint are built and sealed by digest before any objective is computed. On an unopened row, emit the dated branch-specific not-open/not-run record, cite FW-20.01 and list the deferred scientific arms. This satisfies the deadline predecessor receipt with no comparison execution or PASS.
- [ ] Opened scientific branch — A design breaking a constraint is refused before evaluation; a layer or interface no SRP domain or measured route card can make is excluded and listed; redistributing a fixed capsule inventory leaves mass, latent capacity and cost unchanged
- [ ] Logs with the §56.0 fields and bead = FW-20.03; close reason specific to FW-20.03 (CGR-08)
~~~

Notes · old

~~~text
R3 cc_p4: E2E now says what a failing run prints (design digest, broken constraint and values, outcome)
~~~

Notes · new

~~~text
R3 cc_p4: E2E now says what a failing run prints (design digest, broken constraint and values, outcome)
D1P re-check fix cod_f3: M5
~~~

Done-when clause survival

| Old clause | Location or treatment after the fix |
|---|---|
| Constraint record; uniform, layered and graded designs meeting every constraint recorded and sealed by digest | Retained for the applicable opened form. Only the dated branch receipt substitutes when unopened. |
| Constraint breakers refused and unmakeable designs listed | Retained for the applicable opened form. Only the dated branch receipt substitutes when unopened. |
| Tests pass | Retained for the applicable opened form. Only the dated branch receipt substitutes when unopened. |

### M5 · FW-20.04 (fc-fw-20-d3hr.4)

Release verified in ROUND_5_cc_p9 line 273.

Body block 1 · old

~~~text
- **Opening precondition, checked first.** FW-20.01 recorded the row opened; otherwise this child records "not
  opened".
~~~

Body block 1 · new

~~~text
- **Opening precondition, checked first.** FW-20.01 recorded the row opened. On the unopened branch write `not opened`, dated and bound to FW-20.01's opening record, listing the deferred scientific arms. This
  is the deadline predecessor receipt; do not run the comparison or record `PASS`.
~~~

Body block 2 · old

~~~text
Each design's contact, recharge and compliance objectives are predicted under the declared load with their
uncertainty and per-interface resistance; GF-45 holds early and departs as expected; the property checks pass; the
e2e runs on a qualified runner or is listed `Unavailable`.
~~~

Body block 2 · new

~~~text
On the opened branch, Each design's contact, recharge and compliance objectives are predicted under the declared load with their
uncertainty and per-interface resistance; GF-45 holds early and departs as expected; the property checks pass; the
e2e runs on a qualified runner or is listed `Unavailable`.
On the unopened branch the dated `not opened` receipt cites FW-20.01 and lists the deferred
scientific arms; it satisfies the deadline predecessor without executing a comparison or claiming `PASS`.
~~~

Body block 3 · old

~~~text
Test names, the logs, and a close reason specific to FW-20.04 (§56.0 rule 1; CGR-08).
~~~

Body block 3 · new

~~~text
Test names, the logs, and a close reason specific to FW-20.04 (§56.0 rule 1; CGR-08).
For an unopened row, the dated `not opened` record and its §56.0 log and close reason are the evidence;
measured data, sealed scientific inputs and scoring evidence are required only for their applicable opened form.
~~~

Full acceptance list · old

~~~text
- [ ] Each design's contact (PROT-TOUCH-01/02 transient), recharge (§16.8) and compliance objectives are predicted under the declared contact load (never the unloaded coupon), with per-interface measured resistance and uncertainty; layered conduction matches GF-45 at early time and departs as t approaches d²/α_top
- [ ] A one-layer architecture equals None; zero interface resistance with identical layers equals the uniform body; co-rotated tensors leave every objective unchanged
- [ ] Runs through rch under RULE 1.1; worker-chain predictions are Unavailable under no-runner, never PASS; logs with the §56.0 fields and bead = FW-20.04; close reason specific to FW-20.04 (CGR-08)
- [ ] An architecture action no admitted law consumes for a declared objective refuses FCHEM-PROT-NO-ADMITTED-RUNG naming the rung gap, and that objective is not predicted (unit; the failure table's second row)
~~~

Full acceptance list · new

~~~text
- [ ] Opened scientific branch — Each design's contact (PROT-TOUCH-01/02 transient), recharge (§16.8) and compliance objectives are predicted under the declared contact load (never the unloaded coupon), with per-interface measured resistance and uncertainty; layered conduction matches GF-45 at early time and departs as t approaches d²/α_top. On an unopened row, emit the dated branch-specific not-open/not-run record, cite FW-20.01 and list the deferred scientific arms. This satisfies the deadline predecessor receipt with no comparison execution or PASS.
- [ ] Opened scientific branch — A one-layer architecture equals None; zero interface resistance with identical layers equals the uniform body; co-rotated tensors leave every objective unchanged
- [ ] Applicable runs go through rch under RULE 1.1; worker-chain predictions are Unavailable under no-runner, never PASS; logs with the §56.0 fields and bead = FW-20.04; close reason specific to FW-20.04 (CGR-08); the unopened branch logs its dated disposition and never a PASS
- [ ] An architecture action no admitted law consumes for a declared objective refuses FCHEM-PROT-NO-ADMITTED-RUNG naming the rung gap, and that objective is not predicted (unit; the failure table's second row)
~~~

Notes · old

~~~text
R3 cc_p4: E2E now says what a failing run prints (design, objective, load, GF-45 time, expected and actual)
R5 cc_p9: failure row FCHEM-PROT-NO-ADMITTED-RUNG had no test; unit test added (BD-308.05's rule, §26.5); one acceptance item
~~~

Notes · new

~~~text
R3 cc_p4: E2E now says what a failing run prints (design, objective, load, GF-45 time, expected and actual)
R5 cc_p9: failure row FCHEM-PROT-NO-ADMITTED-RUNG had no test; unit test added (BD-308.05's rule, §26.5); one acceptance item
D1P re-check fix cod_f3: M5
~~~

Done-when clause survival

| Old clause | Location or treatment after the fix |
|---|---|
| Contact, recharge and compliance under declared load, with uncertainty and per-interface resistance | Retained for the applicable opened form. Only the dated branch receipt substitutes when unopened. |
| GF-45 early agreement and departure; property checks pass | Retained for the applicable opened form. Only the dated branch receipt substitutes when unopened. |
| E2e runs on qualified runner or recorded Unavailable | Retained for the applicable opened form. Only the dated branch receipt substitutes when unopened. |

### M5 · FW-20.05 (fc-fw-20-d3hr.5)

Release verified in ROUND_5_cc_p9 line 273.

Body block 1 · old

~~~text
- **Opening precondition, checked first.** FW-20.01 recorded the row opened; otherwise this child records "G-RUNG-42
  not run" for FW-20.06.
~~~

Body block 1 · new

~~~text
- **Opening precondition, checked first.** FW-20.01 recorded the row opened. On the unopened branch write `G-RUNG-42 not run`, dated and bound to FW-20.01's opening record, listing the deferred scientific arms. This
  is the deadline predecessor receipt; do not run the comparison or record `PASS`.
~~~

Body block 2 · old

~~~text
The pre-analysis plan, with effect size, power and units, is sealed before any objective is read; each design's gain
with measured interface resistance, its interval, the decision, the vanishing check and the achieved power are
recorded; GF-45 passes; both PD-623 forms are refused; or the comparison is recorded not run or `Unavailable`; the
sealed record exists.
~~~

Body block 2 · new

~~~text
The pre-analysis plan, with effect size, power and units, is sealed before any objective is read; each design's gain
with measured interface resistance, its interval, the decision, the vanishing check and the achieved power are
recorded; GF-45 passes; both PD-623 forms are refused; and the sealed record exists. If the opened comparison is `Unavailable`, record that disposition.
On the unopened branch the dated `G-RUNG-42 not run` receipt cites FW-20.01 and lists the deferred
scientific arms; it satisfies the deadline predecessor without executing a comparison or claiming `PASS`.
~~~

Body block 3 · old

~~~text
The sealed record with its plan digest and run logs, and a close reason specific to FW-20.05 (§56.0 rule 1; CGR-08).
~~~

Body block 3 · new

~~~text
The sealed record with its plan digest and run logs, and a close reason specific to FW-20.05 (§56.0 rule 1; CGR-08).
For an unopened row, the dated `G-RUNG-42 not run` record and its §56.0 log and close reason are the evidence;
measured data, sealed scientific inputs and scoring evidence are required only for their applicable opened form.
~~~

Full acceptance list · old

~~~text
- [ ] The pre-analysis plan (objectives, family, minimum useful improvement, decision rule, α, power) is sealed before any objective is read; each layered or graded design is scored against the uniform one with measured interface resistance, the zero-resistance gain is reported beside it, and the mechanical trade-off is recorded
- [ ] GF-45 passes on the layered conduction path; a layered design with more latent capacity and a model folding interface resistance into bulk k are each refused; the sealed record exists, or the comparison is recorded not run or Unavailable
- [ ] Runs through rch under RULE 1.1; logs with the §56.0 fields and bead = FW-20.05; close reason specific to FW-20.05 (CGR-08)
- [ ] Supersedes item 2's two refusal checks as plain checks: they are PD-623's two forms ("over-inventory layered design or interface resistance folded into bulk k"; §50.2 G-RUNG-42, App. K; D1P-055), each required to fail; and item 1's sealed list adds the units: "effect size, power and units sealed before scoring", values [U] sealed in the plan of step 1
~~~

Full acceptance list · new

~~~text
- [ ] Opened scientific branch — The pre-analysis plan (objectives, family, minimum useful improvement, decision rule, α, effect size, power and units) is sealed before any objective is read; each layered or graded design is scored against the uniform one with measured interface resistance, the zero-resistance gain is reported beside it, and the mechanical trade-off is recorded. On an unopened row, emit the dated branch-specific not-open/not-run record, cite FW-20.01 and list the deferred scientific arms. This satisfies the deadline predecessor receipt with no comparison execution or PASS.
- [ ] Opened scientific branch — GF-45 passes on the layered conduction path; PD-623's over-inventory layered design and interface resistance folded into bulk k are each refused. Bind the sealed record; if an opened comparison is Unavailable under the recorded no-runner form, record that unavailability without a PASS.
- [ ] Applicable runs go through rch under RULE 1.1; logs with the §56.0 fields and bead = FW-20.05; close reason specific to FW-20.05 (CGR-08); the unopened branch logs its dated disposition and never a PASS
~~~

Notes · old

~~~text
R3 cc_p4: E2E now says what a failing run prints (design, objective, check, plan digest, expected and actual)
beads D1 proposals: D1P-055
R4 cc_p7: over-width paragraphs from the D1 integration reflowed to 118 characters (code spans kept whole, word sequence unchanged)
R4 cc_p7: Purpose quotes amended §50.2 G-RUNG-42 verbatim (D1P-055 paraphrase dropped); step 5, gate table, unit test, failure rows and Done when name PD-623 in both forms (the stale "refusal checks, not plan PDs" removed); the seal adds units and is refused without effect size, power or units; one superseding acceptance item
~~~

Notes · new

~~~text
R3 cc_p4: E2E now says what a failing run prints (design, objective, check, plan digest, expected and actual)
beads D1 proposals: D1P-055
R4 cc_p7: over-width paragraphs from the D1 integration reflowed to 118 characters (code spans kept whole, word sequence unchanged)
R4 cc_p7: Purpose quotes amended §50.2 G-RUNG-42 verbatim (D1P-055 paraphrase dropped); step 5, gate table, unit test, failure rows and Done when name PD-623 in both forms (the stale "refusal checks, not plan PDs" removed); the seal adds units and is refused without effect size, power or units; one superseding acceptance item
D1P re-check fix cod_f3: M5
~~~

Done-when clause survival

| Old clause | Location or treatment after the fix |
|---|---|
| Pre-analysis effect size, power and units sealed before any objective is read | Retained for the applicable opened form. Only the dated branch receipt substitutes when unopened. |
| Measured-interface gain, interval, decision, vanishing check and achieved power recorded | Retained for the applicable opened form. Only the dated branch receipt substitutes when unopened. |
| GF-45 green, both PD-623 forms refused, sealed record exists | Retained for the applicable opened form. Only the dated branch receipt substitutes when unopened. |
| Not-run or Unavailable recorded on its applicable branch | Retained for the applicable opened form. Only the dated branch receipt substitutes when unopened. |

### M5 · FW-20.06 (fc-fw-20-d3hr.6)

Release verified in ROUND_5_cc_p9 line 273.

Body block 1 · old

~~~text
- Unopened row: with no measured interface-resistance card and only FW-20.05's "not run" record, the month-18
  record is `UNMEASURED-KILLED` (`Unavailable`), conclusion `Inconclusive`, with the fallback action, and is written
  without the comparison having run.
~~~

Body block 1 · new

~~~text
- Unopened row: with no measured interface-resistance card, exercise FW-20.02–.05's actual acceptance lists.
  Each accepts its dated not-open/not-run receipt bound to FW-20.01, lists deferred scientific arms and records
  no comparison or PASS. The month-18 record uses FW-20.05's not-run receipt: `UNMEASURED-KILLED`
  (`Unavailable`), conclusion `Inconclusive` and the existing fallback action; no scientific arm was run.
~~~

Full acceptance list · old

~~~text
- [ ] At month 18 KILL-RUNG-41 is recorded with exactly one disposition (CriterionMet, MEASURED-MISS, or UNMEASURED-KILLED with exactly one of Underpowered, Unavailable, AwaitingAcquisition or OperationallyBlocked, never Pending, NotApplicable or Superseded), its scientific conclusion (Inconclusive by default) and its portfolio action; on a miss or unmeasured kill the fallback ships (architecture actions exploratory at NoClaim/Prior; the uniform coupon stays the scored design)
- [ ] A G-RUNG-42 record that never ran gives UNMEASURED-KILLED; a gain that vanishes with measured interface resistance gives MEASURED-MISS; relabelling one disposition as another fails
- [ ] Log with the §56.0 fields and bead = FW-20.06; close reason specific to FW-20.06 (CGR-08)
- [ ] The record is written at month 18 whether or not the row opened, exempt from the epic's opening rule: with the row unopened and only FW-20.05's "not run" record it is UNMEASURED-KILLED (Unavailable), conclusion Inconclusive, with the fallback action, without the comparison having run; the sealed comparison and the measured/unmeasured distinction are unchanged
~~~

Full acceptance list · new

~~~text
- [ ] At month 18 KILL-RUNG-41 is recorded with exactly one disposition (CriterionMet, MEASURED-MISS, or UNMEASURED-KILLED with exactly one of Underpowered, Unavailable, AwaitingAcquisition or OperationallyBlocked, never Pending, NotApplicable or Superseded), its scientific conclusion (Inconclusive by default) and its portfolio action; on a miss or unmeasured kill the fallback ships (architecture actions exploratory at NoClaim/Prior; the uniform coupon stays the scored design)
- [ ] A G-RUNG-42 record that never ran gives UNMEASURED-KILLED; a gain that vanishes with measured interface resistance gives MEASURED-MISS; relabelling one disposition as another fails
- [ ] Log with the §56.0 fields and bead = FW-20.06; close reason specific to FW-20.06 (CGR-08)
- [ ] The record is written at month 18 whether or not the row opened, exempt from the epic's opening rule: with the row unopened and only FW-20.05's "not run" record it is UNMEASURED-KILLED (Unavailable), conclusion Inconclusive, with the fallback action, without the comparison having run; the sealed comparison and the measured/unmeasured distinction are unchanged The unopened fixture runs the actual predecessor acceptance checks for FW-20.02–.05: only their dated not-open/not-run receipts are used, with no scientific PASS.
~~~

Notes · old

~~~text
R3 cc_p4: UNMEASURED-KILLED takes all four §54.0 rule 7 dispositions (OperationallyBlocked was missing); acceptance item appended; failing-run print added
D1P fix cc_f5: cod_v2 M8 (KILL-RUNG-41 deadline record exempt from the opening rule)
~~~

Notes · new

~~~text
R3 cc_p4: UNMEASURED-KILLED takes all four §54.0 rule 7 dispositions (OperationallyBlocked was missing); acceptance item appended; failing-run print added
D1P fix cc_f5: cod_v2 M8 (KILL-RUNG-41 deadline record exempt from the opening rule)
D1P re-check fix cod_f3: M5
~~~

### M5 follow-up · FW-20.04 (fc-fw-20-d3hr.4)

Release verified in ROUND_5_cc_p9 line 273.

Full acceptance list · old

~~~text
- [ ] Opened scientific branch — Each design's contact (PROT-TOUCH-01/02 transient), recharge (§16.8) and compliance objectives are predicted under the declared contact load (never the unloaded coupon), with per-interface measured resistance and uncertainty; layered conduction matches GF-45 at early time and departs as t approaches d²/α_top. On an unopened row, emit the dated branch-specific not-open/not-run record, cite FW-20.01 and list the deferred scientific arms. This satisfies the deadline predecessor receipt with no comparison execution or PASS.
- [ ] Opened scientific branch — A one-layer architecture equals None; zero interface resistance with identical layers equals the uniform body; co-rotated tensors leave every objective unchanged
- [ ] Applicable runs go through rch under RULE 1.1; worker-chain predictions are Unavailable under no-runner, never PASS; logs with the §56.0 fields and bead = FW-20.04; close reason specific to FW-20.04 (CGR-08); the unopened branch logs its dated disposition and never a PASS
- [ ] An architecture action no admitted law consumes for a declared objective refuses FCHEM-PROT-NO-ADMITTED-RUNG naming the rung gap, and that objective is not predicted (unit; the failure table's second row)
~~~

Full acceptance list · new

~~~text
- [ ] Opened scientific branch — Each design's contact (PROT-TOUCH-01/02 transient), recharge (§16.8) and compliance objectives are predicted under the declared contact load (never the unloaded coupon), with per-interface measured resistance and uncertainty; layered conduction matches GF-45 at early time and departs as t approaches d²/α_top. On an unopened row, emit the dated branch-specific not-open/not-run record, cite FW-20.01 and list the deferred scientific arms. This satisfies the deadline predecessor receipt with no comparison execution or PASS.
- [ ] Opened scientific branch — A one-layer architecture equals None; zero interface resistance with identical layers equals the uniform body; co-rotated tensors leave every objective unchanged
- [ ] Applicable runs go through rch under RULE 1.1; worker-chain predictions are Unavailable under no-runner, never PASS; logs with the §56.0 fields and bead = FW-20.04; close reason specific to FW-20.04 (CGR-08); the unopened branch logs its dated disposition and never a PASS
- [ ] Opened scientific branch — An architecture action no admitted law consumes for a declared objective refuses FCHEM-PROT-NO-ADMITTED-RUNG naming the rung gap, and that objective is not predicted (unit; the failure table's second row)
~~~

Notes · old

~~~text
R3 cc_p4: E2E now says what a failing run prints (design, objective, load, GF-45 time, expected and actual)
R5 cc_p9: failure row FCHEM-PROT-NO-ADMITTED-RUNG had no test; unit test added (BD-308.05's rule, §26.5); one acceptance item
D1P re-check fix cod_f3: M5
~~~

Notes · new

~~~text
R3 cc_p4: E2E now says what a failing run prints (design, objective, load, GF-45 time, expected and actual)
R5 cc_p9: failure row FCHEM-PROT-NO-ADMITTED-RUNG had no test; unit test added (BD-308.05's rule, §26.5); one acceptance item
D1P re-check fix cod_f3: M5
D1P re-check fix cod_f3: M5 follow-up
~~~

### M5 follow-up · FW-20.06 (fc-fw-20-d3hr.6)

Release verified in ROUND_5_cc_p9 line 273.

Full acceptance list · old

~~~text
- [ ] At month 18 KILL-RUNG-41 is recorded with exactly one disposition (CriterionMet, MEASURED-MISS, or UNMEASURED-KILLED with exactly one of Underpowered, Unavailable, AwaitingAcquisition or OperationallyBlocked, never Pending, NotApplicable or Superseded), its scientific conclusion (Inconclusive by default) and its portfolio action; on a miss or unmeasured kill the fallback ships (architecture actions exploratory at NoClaim/Prior; the uniform coupon stays the scored design)
- [ ] A G-RUNG-42 record that never ran gives UNMEASURED-KILLED; a gain that vanishes with measured interface resistance gives MEASURED-MISS; relabelling one disposition as another fails
- [ ] Log with the §56.0 fields and bead = FW-20.06; close reason specific to FW-20.06 (CGR-08)
- [ ] The record is written at month 18 whether or not the row opened, exempt from the epic's opening rule: with the row unopened and only FW-20.05's "not run" record it is UNMEASURED-KILLED (Unavailable), conclusion Inconclusive, with the fallback action, without the comparison having run; the sealed comparison and the measured/unmeasured distinction are unchanged The unopened fixture runs the actual predecessor acceptance checks for FW-20.02–.05: only their dated not-open/not-run receipts are used, with no scientific PASS.
~~~

Full acceptance list · new

~~~text
- [ ] At month 18 KILL-RUNG-41 is recorded with exactly one disposition (CriterionMet, MEASURED-MISS, or UNMEASURED-KILLED with exactly one of Underpowered, Unavailable, AwaitingAcquisition or OperationallyBlocked, never Pending, NotApplicable or Superseded), its scientific conclusion (Inconclusive by default) and its portfolio action; on a miss or unmeasured kill the fallback ships (architecture actions exploratory at NoClaim/Prior; the uniform coupon stays the scored design)
- [ ] A G-RUNG-42 record that never ran gives UNMEASURED-KILLED; a gain that vanishes with measured interface resistance gives MEASURED-MISS; relabelling one disposition as another fails
- [ ] Log with the §56.0 fields and bead = FW-20.06; close reason specific to FW-20.06 (CGR-08)
- [ ] The record is written at month 18 whether or not the row opened, exempt from the epic's opening rule: with the row unopened and only FW-20.05's "not run" record it is UNMEASURED-KILLED (Unavailable), conclusion Inconclusive, with the fallback action, without the comparison having run; the sealed comparison and the measured/unmeasured distinction are unchanged. The unopened fixture runs the actual predecessor acceptance checks for FW-20.02–.05: only their dated not-open/not-run receipts are used, with no scientific PASS.
~~~

Notes · old

~~~text
R3 cc_p4: UNMEASURED-KILLED takes all four §54.0 rule 7 dispositions (OperationallyBlocked was missing); acceptance item appended; failing-run print added
D1P fix cc_f5: cod_v2 M8 (KILL-RUNG-41 deadline record exempt from the opening rule)
D1P re-check fix cod_f3: M5
~~~

Notes · new

~~~text
R3 cc_p4: UNMEASURED-KILLED takes all four §54.0 rule 7 dispositions (OperationallyBlocked was missing); acceptance item appended; failing-run print added
D1P fix cc_f5: cod_v2 M8 (KILL-RUNG-41 deadline record exempt from the opening rule)
D1P re-check fix cod_f3: M5
D1P re-check fix cod_f3: M5 follow-up
~~~

H2 adjudication: ROUND_5_cc_p9 pointed to the R4 question that treated a fired KILL-DUR-02 as closing the pair. It is a [U] default in ROUND_4_cc_p7.md. §56.6 row 14 explicitly opens the roadmap on a DUR3 admission attempt, while §9.8 and §51.1 explicitly withhold the affected DUR3 mapping and permit DUR2 only where admitted. The change follows both clauses: the roadmap can open for the pair, and decision-grade use stays blocked. No plan cell or edge changed.

## Release waits observed

BD-605 has no entry in ROUND_6_agy_p3.md. The lane-1 polisher reported an individual quota stop. FW-30, FW-38 and FW-48 have no entries in ROUND_5_cc_p9.md, whose polisher is waiting for cod_f3’s PASS before logging its last nine families. These holds were checked explicitly and no held issue was edited.

Interim checks on the applied subset: verify OK (258 plan beads, 693 plan edges), decomposed lint zero problems, DAG ALL OK, plan IDs zero duplicates or topology violations (21 unchanged provenance flags), R3X traceability 99/99.

## Checkpoint outputs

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

~~~text
$ python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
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
~~~

~~~text
$ python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
defined=1877 referenced=1806 undefined=21 dup_in_K=0
  UNDEF AN-001             x1   lines [112]
  UNDEF BET-1              x2   lines [126, 3144]
  UNDEF BET-2              x1   lines [10368]
  UNDEF BET-7              x1   lines [12508]
  UNDEF G-FC-4             x2   lines [8433, 8435]
  UNDEF GF-1               x1   lines [107]
  UNDEF NL-1               x1   lines [90]
  UNDEF NL-4               x1   lines [1238]
  UNDEF NL-8               x1   lines [2078]
  UNDEF OPEN-GYM-1         x1   lines [4771]
  UNDEF OPEN-OWN-LAB       x4   lines [123, 7686, 12655, 12813]
  UNDEF OPEN-OWN-RIDER     x3   lines [124, 12655, 12820]
  UNDEF UA-1               x3   lines [15098, 15112, 15119]
  UNDEF UA-2               x3   lines [15099, 15102, 15110]
  UNDEF UA-3               x3   lines [15103, 15108, 15117]
  UNDEF UA-4               x2   lines [15106, 15110]
  UNDEF UA-5               x1   lines [15118]
  UNDEF UA-6               x1   lines [15107]
  UNDEF UA-7               x1   lines [15109]
  UNDEF UA-8               x1   lines [15111]
  UNDEF UA-9               x1   lines [15114]
beads=258 edges=693 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []
~~~

~~~text
$ python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews
entries=99 logs=['I-A', 'I-AR', 'I-D', 'I-EP1', 'I-EP2', 'I-S1', 'I-S2']
owner logs not yet written: []
no disposition in owner log (0): []
no R3X citation in plan (0): []
~~~

## Outstanding at the checkpoint

- M2 · BD-605.01 still needs the canonical TOML payload test on the recomputing path.
- H3 and L1 · FW-30.09, FW-30.10, FW-30.11 and the FW-30 child summary still need the scoped disposition and acceptance fixes.
- M7 · FW-38.10 and FW-38.11 still need the OperationallyBlocked closure and M4 hand-off fixes.
- M8 · FW-48.05 still needs the stale-capability refusal and nonce verification criteria.

The completion receipt is pending the four family releases and readback of those edits.

### M2 · BD-605.01 (fc-bd-605-yne.1)

Release verified in the owner’s explicit release of BD-605.

Body block 1 · old

~~~text
   byte-wise order; cod_v2 M1), the one encoding BD-004's producing command uses.
~~~

Body block 1 · new

~~~text
   byte-wise order; cod_v2 M1), the one encoding BD-004's producing command uses. Enforce §41.5's normative canonical TOML byte grammar and golden tag-0x11 payload
    on the recomputing path as on the producer.
~~~

Body block 2 · old

~~~text
- `normal_build_inputs_blake3`: reordering keys in `[dependencies]` or `[features]` produces an identical hash.
~~~

Body block 2 · new

~~~text
- `normal_build_inputs_blake3`: reordering keys in `[dependencies]` or `[features]` produces an identical hash.
  Check exact §41.5 golden payload bytes, including its final LF, on the recomputing path. Reordered keys,
  equivalent dotted, inline and standard tables and equivalent string escapes produce identical bytes;
  reversing a feature array changes them.
~~~

Full acceptance list · old

~~~text
- [ ] check-stack-lock gains the integrity arm (§41.6 rule 3 (a); ADR-109): on every run it hashes each consumed crate's normal-build inputs at the lock rev (src/, build.rs, [dependencies] and [features]; §41.5 normal_build_inputs_blake3, DR-X5-6, the same set BD-004 and BD-010 hash) and each .deps/ clone, compares them to franken-stack.lock, and fails on any difference, so a one-byte local change fails; this is what enforces NONGOAL-05 (no fork or edit of FrankenSim or any sibling); unit tests cover a matching and a one-byte-changed fixture
- [ ] Unit: matching hashes pass; a one-byte change fails with the file named
- [ ] Test log with digest; close reason specific to this child (CGR-08)
- [ ] Unit: deps_clone_blake3 rejects a dirty .deps/ working tree; normal_build_inputs_blake3 is invariant under [dependencies]/[features] TOML key reordering (§41.5; beads D1)
- [ ] Encoding (§41.5 hash input encoding; cod_v2 M1): both digests use the typed length-delimited records BD-004's command uses; the a/bc versus ab/c fixtures differ for both, and one clone's and one crate's recomputed digests equal BD-004's lock values
~~~

Full acceptance list · new

~~~text
- [ ] check-stack-lock gains the integrity arm (§41.6 rule 3 (a); ADR-109): on every run it hashes each consumed crate's normal-build inputs at the lock rev (src/, build.rs, [dependencies] and [features]; §41.5 normal_build_inputs_blake3, DR-X5-6, the same set BD-004 and BD-010 hash) and each .deps/ clone, compares them to franken-stack.lock, and fails on any difference, so a one-byte local change fails; this is what enforces NONGOAL-05 (no fork or edit of FrankenSim or any sibling); unit tests cover a matching and a one-byte-changed fixture
- [ ] Unit: matching hashes pass; a one-byte change fails with the file named
- [ ] Test log with digest; close reason specific to this child (CGR-08)
- [ ] Unit: deps_clone_blake3 rejects a dirty .deps/ working tree; normal_build_inputs_blake3 is invariant under [dependencies]/[features] TOML key reordering (§41.5; beads D1)
- [ ] Encoding (§41.5 hash input encoding; cod_v2 M1): both digests use the typed length-delimited records BD-004's command uses; the a/bc versus ab/c fixtures differ for both, and one clone's and one crate's recomputed digests equal BD-004's lock values; the checker requires the exact golden payload bytes (including final LF); reordered keys, equivalent dotted, inline and standard tables, and equivalent string escapes produce identical bytes and reversed array order changes them.
~~~

Notes · old

~~~text
R3 cc_p2: e2e section lists the full §56.0 field set
beads D1 proposals: D1P-013, D1P-014
R5 agy_p1: reflowed D1P-014 line to <= 118 chars; added unit tests for dirty .deps/ working tree and canonical TOML ordering
D1P fix cc_f5: cod_v2 M1 (§41.5 hash input encoding: typed length-delimited records)
~~~

Notes · new

~~~text
R3 cc_p2: e2e section lists the full §56.0 field set
beads D1 proposals: D1P-013, D1P-014
R5 agy_p1: reflowed D1P-014 line to <= 118 chars; added unit tests for dirty .deps/ working tree and canonical TOML ordering
D1P fix cc_f5: cod_v2 M1 (§41.5 hash input encoding: typed length-delimited records)
D1P re-check fix cod_f3: M2
~~~

### H3 · FW-30.09 (fc-fw-30-gswg.9)

Release verified in the owner’s explicit release of FW-30.

Title · old

~~~text
FW-30.09 G-RUNG-62 measured equal-G′ discrimination arm, recorded Underpowered (Inconclusive) when no eligible pair separates
~~~

Title · new

~~~text
FW-30.09 G-RUNG-62 measured equal-G′ discrimination and its scoped disposition
~~~

Body block 1 · old

~~~text
# FW-30.09 G-RUNG-62 measured equal-G′ discrimination arm, recorded Underpowered (Inconclusive) when no eligible pair separates
~~~

Body block 1 · new

~~~text
# FW-30.09 G-RUNG-62 measured equal-G′ discrimination and its scoped disposition
~~~

Body block 2 · old

~~~text
- **Opening precondition (check first):** FW-30.07's seal record exists (matching tolerance, contrast tolerance,
  combined-error threshold and modulus-only bound sealed before any holdout opened); the worker preconditions of
  FW-30.08 hold, else this arm is `Unavailable`.
~~~

Body block 2 · new

~~~text
- **Opening precondition (check first):** Before any holdout access require FW-30.07's sealed design: matching
  tolerance, contrast tolerance, combined-error threshold, modulus-only bound and preregistered adequacy rule.
  Missing registration blocks access and scoring: `Pending` before the cut, `OperationallyBlocked` at the cut.
  With a valid design, a missing eligible host or worker under FW-30.08 makes this arm `Unavailable`.
~~~

Body block 3 · old

~~~text
  `Underpowered` when the evidence fails the adequacy check sealed in FW-30.07 (none sealed → `Underpowered`), and
~~~

Body block 3 · new

~~~text
  `Underpowered` only when the evidence fails the adequacy check sealed in FW-30.07, and
~~~

Body block 4 · old

~~~text
  adequately powered completed comparison gives `CriterionNotMet` (§16.9, §50.2 as amended).
~~~

Body block 4 · new

~~~text
  adequately powered completed comparison gives `CriterionNotMet` (§16.9, §50.2 as amended).
- Missing adequacy registration blocks holdout access and scoring even if the other thresholds are sealed;
  the arm is `Pending` before the cut, `OperationallyBlocked` at it, never a pass or `Underpowered`.
~~~

Body block 5 · old

~~~text
| Thresholds not sealed before the holdout opened | The arm is void |
~~~

Body block 5 · new

~~~text
| Design or adequacy rule missing before access | Block access and scoring; Pending before the cut, OperationallyBlocked at it |
| Thresholds not sealed before the holdout opened | The arm is void |
~~~

Body block 6 · old

~~~text
Every eligible measured equal-G′ pair is checked for agreement within the sealed contrast tolerance and for sign above
the combined-error threshold, separation is decided against the sealed modulus-only bound plus the larger tolerance,
and the arm is recorded as meeting its criterion only if some pair separates and all agree; otherwise, with no
separating pair, `Unavailable`, `Underpowered` or `CriterionNotMet` as §16.9 and §50.2 now assign them (conclusion
`Inconclusive` unless a registered rule applies, never a pass), and `CriterionNotMet` for a step-2 miss; tests pass
through rch under RULE 1.1.
~~~

Body block 6 · new

~~~text
Every eligible measured equal-G′ pair is checked for agreement within the sealed contrast tolerance and for sign above
the combined-error threshold, separation is decided against the sealed modulus-only bound plus the larger tolerance,
and the arm is recorded as meeting its criterion only if some pair separates and all agree; otherwise, with no
separating pair, `Unavailable`, `Underpowered` or `CriterionNotMet` as §16.9 and §50.2 now assign them (conclusion
`Inconclusive` unless a registered rule applies, never a pass), and `CriterionNotMet` for a step-2 miss; tests pass
through rch under RULE 1.1.
Require the sealed FW-30.07 design and adequacy rule before access. Missing registration blocks access and
scoring: `Pending` before the cut, `OperationallyBlocked` at the cut. Keep the reason and never pass the arm.
~~~

Full acceptance list · old

~~~text
- [ ] Every eligible measured equal-G′ pair checked for agreement within the sealed contrast tolerance and sign above the combined-error threshold; separation decided against the sealed modulus-only bound plus the larger tolerance; criterion met only if a pair separates and all agree, else Underpowered (conclusion Inconclusive, never a pass; D1P-060) or CriterionNotMet; through rch under RULE 1.1
- [ ] Unit: separation threshold boundary; no separating pair gives Underpowered (conclusion Inconclusive; D1P-060)
- [ ] Tack-by-modulus null misses each separating pair by more than the contrast tolerance
- [ ] Arm record with pair table and log digest; close reason specific (CGR-08)
- [ ] Supersedes items 1 and 2 on the no-separation outcome: with no separating pair the arm records Unavailable (no eligible measured data), Underpowered (fails the adequacy check sealed in FW-30.07, or none sealed) or CriterionNotMet (eligible, adequately powered completed comparison), never a pass, conclusion Inconclusive unless a registered conclusion rule applies (§16.9, §50.2, §54.0 rule 7); unit controls for all three pass
~~~

Full acceptance list · new

~~~text
- [ ] Every eligible measured equal-G′ pair checked for agreement within the sealed contrast tolerance and sign above the combined-error threshold; separation decided against the sealed modulus-only bound plus the larger tolerance; criterion met only if a pair separates and all agree, with the step-2 measured miss recorded as CriterionNotMet; through rch under RULE 1.1. Before holdout access, require the sealed FW-30.07 design and adequacy rule. Missing registration blocks access and scoring: Pending before the cut, OperationallyBlocked at the cut. With a valid seal, no eligible data is Unavailable, failure of the preregistered adequacy check is Underpowered, and an eligible, adequately powered completed miss is CriterionNotMet. Preserve Inconclusive unless a registered conclusion rule applies. Never count any of these outcomes as a pass.
- [ ] Unit: separation threshold boundary, no eligible data, sealed adequacy failure, adequately powered completed miss, and missing pre-access registration each yield their own stated result. A late seal does not revive a holdout already opened.
- [ ] Tack-by-modulus null misses each separating pair by more than the contrast tolerance
- [ ] Arm record with pair table and log digest; close reason specific (CGR-08)
~~~

Notes · old

~~~text
R3 cc_p4: e2e log line lists the full §56.0 field set (`ts`, `run` added)
beads D1 proposals: D1P-060
R4 cc_p7: over-width paragraphs from the D1 integration reflowed to 118 characters (code spans kept whole, word sequence unchanged)
R4 cc_p7: no-separation outcome follows the plan's current §16.9/§50.2 three-way disposition (D1 Phase C fix of D1P-060): steps, unit controls, failure row, Done when; §16.9's row-level Indeterminate flagged as plan residue; title left (not editable here); one superseding acceptance item
~~~

Notes · new

~~~text
R3 cc_p4: e2e log line lists the full §56.0 field set (`ts`, `run` added)
beads D1 proposals: D1P-060
R4 cc_p7: over-width paragraphs from the D1 integration reflowed to 118 characters (code spans kept whole, word sequence unchanged)
R4 cc_p7: no-separation outcome follows the plan's current §16.9/§50.2 three-way disposition (D1 Phase C fix of D1P-060): steps, unit controls, failure row, Done when; §16.9's row-level Indeterminate flagged as plan residue; title left (not editable here); one superseding acceptance item
D1P re-check fix cod_f3: H3
~~~

Done-when clause survival

| Old clause | Location or treatment after the fix |
|---|---|
| Every eligible pair compared against sealed contrast tolerance and sign threshold | Original Done when retained. |
| Separation against modulus-only bound plus larger tolerance; some pair separates and all agree | Original Done when retained. |
| Unavailable, Underpowered and CriterionNotMet remain distinct; conclusion default Inconclusive; step-2 miss and rch | Original Done when retained. Missing pre-access registration now classified separately. |

### H3 · FW-30.11 (fc-fw-30-gswg.11)

Release verified in the owner’s explicit release of FW-30.

Body block 1 · old

~~~text
  `Unavailable`, `Underpowered` or `CriterionNotMet` as §16.9 and §50.2 now assign them (.09); UA-60 filed (.06).
~~~

Body block 1 · new

~~~text
  `Unavailable`, `Underpowered` or `CriterionNotMet` as §16.9 and §50.2 assign them (.09). Preserve the reason and
  scoped disposition. Missing pre-access registration stays `Pending` before the cut and `OperationallyBlocked`
  at the cut with no score and never `PASS`; none of these outcomes replaces the held-out transfer record.
  UA-60 filed (.06).
~~~

Full acceptance list · old

~~~text
- [ ] At one closing revision every FW-30 child test and all G-RUNG-62 arms run through rch under RULE 1.1; planted arms fail, honest controls pass, none #[ignore]d; each Work, Opens-on and Closes-on item matched to evidence; G-RUNG-62 gate record (deferred arms listed, never PASS) and KILL-RUNG-60 record with three-field status; defaults listed; close reason names tests, records and log digests
- [ ] G-RUNG-62 gate record in docs/delivery/ covering limits, energy, GF-74/PD-420, synthetic equal-G′, transfer and discrimination arms
- [ ] KILL-RUNG-60 record and module row cited for G-WEDGE-04 row 5; UA-60 ledger row cited
- [ ] Close reason specific to FW-30 (CGR-08)
~~~

Full acceptance list · new

~~~text
- [ ] At one closing revision every FW-30 child test and all G-RUNG-62 arms run through rch under RULE 1.1; planted arms fail, honest controls pass, none #[ignore]d; each Work, Opens-on and Closes-on item matched to evidence; G-RUNG-62 gate record (deferred arms listed, never PASS) and KILL-RUNG-60 record with three-field status; defaults listed; close reason names tests, records and log digests
- [ ] G-RUNG-62 gate record in docs/delivery/ covering limits, energy, GF-74/PD-420, synthetic equal-G′, transfer and discrimination arms The discrimination disposition and reason are carried from FW-30.09; missing registration stays Pending/OperationallyBlocked with no score, never PASS, and is separate from the held-out transfer decision.
- [ ] KILL-RUNG-60 record and module row cited for G-WEDGE-04 row 5; UA-60 ledger row cited
- [ ] Close reason specific to FW-30 (CGR-08)
~~~

Notes · old

~~~text
R3 cc_p4: e2e log line lists the full §56.0 field set (`ts`, `run` added)
beads D1 proposals: D1P-060
R4 cc_p7: over-width paragraphs from the D1 integration reflowed to 118 characters (code spans kept whole, word sequence unchanged)
R4 cc_p7: step 2 follows the three-way no-separation disposition; step 5's M4 exit record is FW-10.10's (D1P-039)
~~~

Notes · new

~~~text
R3 cc_p4: e2e log line lists the full §56.0 field set (`ts`, `run` added)
beads D1 proposals: D1P-060
R4 cc_p7: over-width paragraphs from the D1 integration reflowed to 118 characters (code spans kept whole, word sequence unchanged)
R4 cc_p7: step 2 follows the three-way no-separation disposition; step 5's M4 exit record is FW-10.10's (D1P-039)
D1P re-check fix cod_f3: H3
~~~

### H3 · FW-30 (fc-fw-30-gswg)

Release verified in the owner’s explicit release of FW-30.

Body block 1 · old

~~~text
| FW-30.09 | G-RUNG-62 measured equal-G′ discrimination arm, recorded Indeterminate when no eligible pair separates | "measured equal-G′ discrimination recorded `Indeterminate` if no eligible measured pair separates" | FW-30.07, FW-30.08 |
~~~

Body block 1 · new

~~~text
| FW-30.09 | G-RUNG-62 measured equal-G′ discrimination and its scoped disposition | "measured equal-G′ discrimination and scoped disposition" | FW-30.07, FW-30.08 |
~~~

Body block 2 · old

~~~text
- Work: "with the measured equal-G′ discrimination recorded `Indeterminate` if no eligible measured pair separates
  from the sealed modulus-only bound (§16.9; R5 review; R6 review)": FW-30.07 (seals), FW-30.09 (arm).
~~~

Body block 2 · new

~~~text
- Work: the measured equal-G′ discrimination and scoped disposition require FW-30.07’s seal and FW-30.09’s arm record.
~~~

Body block 3 · old

~~~text
- Work, as the plan now reads it (D1P-060 and its Phase C fix to §16.9, §50.2 and this row; the Work cell quoted above
  predates them):
~~~

Body block 3 · new

~~~text
- Work, as quoted in the plan cell above (D1P-060):
~~~

Notes · old

~~~text
decomposed (round D1f): 11 children
R3 cc_p4: Decomposition table: FW-30.05 depends also on FW-30.03 and FW-30.04 (edges added; its joint synthetic-arms record covers .02-.05)
R4 cc_p7: clause coverage adds the discrimination rule as the plan now reads it (three-way disposition) and names FW-10.10 for KILL-RUNG-60's M4 record; cells left as imported
D1P fix cc_f5: cod_v2 M2 (plan cells copied from §56.6 row 30)
~~~

Notes · new

~~~text
decomposed (round D1f): 11 children
R3 cc_p4: Decomposition table: FW-30.05 depends also on FW-30.03 and FW-30.04 (edges added; its joint synthetic-arms record covers .02-.05)
R4 cc_p7: clause coverage adds the discrimination rule as the plan now reads it (three-way disposition) and names FW-10.10 for KILL-RUNG-60's M4 record; cells left as imported
D1P fix cc_f5: cod_v2 M2 (plan cells copied from §56.6 row 30)
D1P re-check fix cod_f3: H3
~~~

### M7 · FW-38.10 (fc-fw-38-qjgm.10)

Release verified in the owner’s explicit release of FW-38.

Body block 1 · old

~~~text
G-GYM-60's virtual-arm record exists for M4: either virtual R_et and R_ct were compared with held-out measured foams
against a tolerance declared before access, on a qualified host with an admitted vapour path, or the arm is recorded
`Unavailable` with its date; all runs through rch under RULE 1.1.
~~~

Body block 1 · new

~~~text
G-GYM-60's virtual-arm record exists for M4: either virtual R_et and R_ct were compared with held-out measured foams
against a tolerance declared before access, on a qualified host with an admitted vapour path, or the arm is recorded
`Unavailable` with its date when eligible data, host or path is missing. With no preregistered tolerance, block
holdout access and scoring; record `Pending` before the cut and dated `OperationallyBlocked` at it, never a miss.
All runs go through rch under RULE 1.1.
~~~

Body block 2 · old

~~~text
The tolerance registration, the virtual-arm record or the dated `Unavailable` record, the log digest, and a close
reason specific to FW-38.10 (§56.0 rule 1; CGR-08).
~~~

Body block 2 · new

~~~text
The tolerance registration and virtual-arm record, or the dated `Unavailable` or `OperationallyBlocked`
record with the preceding `Pending` state if the tolerance was missing; the log digest and close reason
specific to FW-38.10 (§56.0 rule 1; CGR-08).
~~~

Body block 3 · old

~~~text
| Virtual misses held-out foams beyond tolerance | KILL-GYM-150 input (FW-38.11) |
~~~

Body block 3 · new

~~~text
| Preregistered tolerance missing | No holdout access or scoring; Pending before the cut, dated OperationallyBlocked at it |
| Virtual misses held-out foams beyond tolerance | KILL-GYM-150 input (FW-38.11) |
~~~

Full acceptance list · old

~~~text
- [ ] G-GYM-60 virtual-arm record for M4: virtual R_et and R_ct compared with held-out measured foams against a tolerance declared before access, on a qualified host with an admitted fs-porous vapour path; or the arm recorded `Unavailable` with its date; runs through rch under RULE 1.1
- [ ] Without the vapour path, worker-backed comfort claims refuse `FCHEM-WK-NOT-ADMITTED`
- [ ] JSON-lines log with bead = FW-38.10; close reason specific to FW-38.10
- [ ] An unset tolerance blocks scoring and is recorded unmeasured (Pending, then OperationallyBlocked at the cut), never a miss; with the tolerance registered an independently measured out-of-tolerance comparison is a measured miss; the M4 fallback acts on the applicable unmeasured trigger (KILL-GYM-150; FW-38.11)
~~~

Full acceptance list · new

~~~text
- [ ] G-GYM-60 virtual-arm record for M4: virtual R_et and R_ct compared with held-out measured foams against a tolerance declared before access, on a qualified host with an admitted fs-porous vapour path; or the arm is dated Unavailable (no eligible data, host or path) or OperationallyBlocked at the cut (missing preregistered tolerance, Pending before it, no access or scoring); runs through rch under RULE 1.1
- [ ] Without the vapour path, worker-backed comfort claims refuse `FCHEM-WK-NOT-ADMITTED`
- [ ] JSON-lines log with bead = FW-38.10; close reason specific to FW-38.10
- [ ] An unset tolerance blocks scoring and is recorded unmeasured (Pending, then OperationallyBlocked at the cut), never a miss; with the tolerance registered an independently measured out-of-tolerance comparison is a measured miss; the M4 fallback acts on the applicable unmeasured trigger (KILL-GYM-150; FW-38.11)
~~~

Notes · old

~~~text
R3 cc_p4: crate:fchem-gym (from its own crate log field and Files paths; §44.2)
R4 cc_p7: opening-precondition quote refreshed to amended row 38's Opens-on ("The `diffusion_cell` kernel row (§56.6 row 3, after BD-152; beads D1)", D1P-062); the FW-03.01 precondition is unchanged
D1P fix cc_f5: cod_v2b #40 (unset tolerance is unmeasured, never a miss)
~~~

Notes · new

~~~text
R3 cc_p4: crate:fchem-gym (from its own crate log field and Files paths; §44.2)
R4 cc_p7: opening-precondition quote refreshed to amended row 38's Opens-on ("The `diffusion_cell` kernel row (§56.6 row 3, after BD-152; beads D1)", D1P-062); the FW-03.01 precondition is unchanged
D1P fix cc_f5: cod_v2b #40 (unset tolerance is unmeasured, never a miss)
D1P re-check fix cod_f3: M7
~~~

Done-when clause survival

| Old clause | Location or treatment after the fix |
|---|---|
| M4 R_et and R_ct comparison against held-out foams and preregistered tolerance | Retained. |
| Qualified host and admitted vapour path; dated Unavailable route | Retained; a missing tolerance has its separate dated unmeasured route. |
| Runs through rch under RULE 1.1 | Retained. |

### M7 · FW-38.11 (fc-fw-38-qjgm.11)

Release verified in the owner’s explicit release of FW-38.

Body block 1 · old

~~~text
   measurement records `UNMEASURED-KILLED` with its status (E036).
~~~

Body block 1 · new

~~~text
   measurement records `UNMEASURED-KILLED` with its status (E036). An absent preregistered tolerance uses
   FW-38.10's dated `OperationallyBlocked` record at the M4 cut, unmeasured. Preserve the applicable M4 fallback;
   the missing registration is never evidence of a measured miss and invents no new §51.1 trigger.
~~~

Body block 2 · old

~~~text
- A planted shelving without a re-open trigger fails.
~~~

Body block 2 · new

~~~text
- A planted shelving without a re-open trigger fails.
- Cut-to-recorder test: an unset tolerance in FW-38.10 blocks scoring, arrives as `OperationallyBlocked` and
  carries the applicable unmeasured fallback through the M4 record. Relabelling it as `MEASURED-MISS` fails.
  An independently measured miss against a preregistered tolerance retains its measured disposition.
~~~

Full acceptance list · old

~~~text
- [ ] Three module M3 entries in BD-175's table (gate, kill date month 24, shelved form, re-open trigger); KILL-GYM-150, -151 and -152 decided at the M4 exit in the §51 form with §54.0 rule 7 status, `UNMEASURED-KILLED` where evidence is missing, never `MEASURED-MISS`; shelved forms applied where a kill fired
- [ ] Validator rejects a planted MEASURED-MISS without evidence and a shelving without re-open trigger
- [ ] JSON-lines log with bead = FW-38.11; close reason specific to FW-38.11
- [ ] Decision records and module states handed to FW-10.10, which records the three month-24 entries in BD-175's table (§54.9 recorder rule quoted; D1P-039); the M3 entries' recorder cell reads "The M3 bead from §56.6"
~~~

Full acceptance list · new

~~~text
- [ ] Three module M3 entries in BD-175's table (gate, kill date month 24, shelved form, re-open trigger); KILL-GYM-150, -151 and -152 decided at the M4 exit in the §51 form with §54.0 rule 7 status, `UNMEASURED-KILLED` where evidence is missing, never `MEASURED-MISS`; shelved forms applied where a kill fired FW-38.10's dated missing-tolerance record is an unmeasured OperationallyBlocked input, under the existing M4 fallback conditions, never a measured miss.
- [ ] Validator rejects a planted MEASURED-MISS without evidence and a shelving without re-open trigger
- [ ] JSON-lines log with bead = FW-38.11; close reason specific to FW-38.11
- [ ] Decision records and module states handed to FW-10.10, which records the three month-24 entries in BD-175's table (§54.9 recorder rule quoted; D1P-039); the M3 entries' recorder cell reads "The M3 bead from §56.6"
~~~

Notes · old

~~~text
beads D1 proposals: D1P-039
R3 cc_p4: crate:fchem-gym (from its own crate log field and Files paths; §44.2)
R4 cc_p7: step 4 claimed "M3 beads close without pinning open through M4" while step 2 decides the three kills at the M4 exit and handed to "FW-10"; now it quotes §54.9's recorder rule, hands the records to FW-10.10 and flags the M3-close conflict [U; P-E-2]; Inputs quote amended row 38's Opens-on (D1P-062); Done when and refs follow; one acceptance item appended
~~~

Notes · new

~~~text
beads D1 proposals: D1P-039
R3 cc_p4: crate:fchem-gym (from its own crate log field and Files paths; §44.2)
R4 cc_p7: step 4 claimed "M3 beads close without pinning open through M4" while step 2 decides the three kills at the M4 exit and handed to "FW-10"; now it quotes §54.9's recorder rule, hands the records to FW-10.10 and flags the M3-close conflict [U; P-E-2]; Inputs quote amended row 38's Opens-on (D1P-062); Done when and refs follow; one acceptance item appended
D1P re-check fix cod_f3: M7
~~~

### M8 · FW-48.05 (fc-fw-48-87c4l.5)

Release verified in the owner’s explicit release of FW-48.

Body block 1 · old

~~~text
   record). A missing, invalid or replayed authorization refuses `FCHEM-SUB-PRINCIPAL-DENIED` and no work starts; a
   caller-supplied attestation field is never accepted alone.
~~~

Body block 1 · new

~~~text
   record). Missing, unverified or wrong-principal authorization refuses `FCHEM-SUB-PRINCIPAL-DENIED`.
   An expired, replayed or widened capability refuses `FCHEM-SUB-CAPABILITY-STALE`. After verification, consume
   the bound nonce durably and once, before work or attempt effects. A caller-supplied attestation is insufficient.
~~~

Body block 2 · old

~~~text
- Dispatch authorization: an attempt with no authorization, one whose authorization is bound to another attempt or
  invocation, and one replaying a used nonce each refuse `FCHEM-SUB-PRINCIPAL-DENIED` before any work; a
  caller-written attestation field without the runner's authorization is refused; honest attempts dispatched through
  DSR and through rch each start.
~~~

Body block 2 · new

~~~text
- Dispatch authorization: missing proof, unverified proof, the wrong principal or an unrelated attempt/invocation
  refuses `FCHEM-SUB-PRINCIPAL-DENIED`; a caller-written attestation alone fails the same check. Reusing a consumed
  nonce and presenting an expired or widened capability each refuse `FCHEM-SUB-CAPABILITY-STALE`. Assert the
  refusal before any work or attempt effects. Honest attempts through DSR and through rch each start after one
  durable nonce consumption.
~~~

Body block 3 · old

~~~text
| Attempt over the RULE 1.1 envelope | Refused (BD-602's allocator) |
~~~

Body block 3 · new

~~~text
| Attempt over the RULE 1.1 envelope | Refused (BD-602's allocator) |
| Dispatch authorization missing, unverified or wrong principal | FCHEM-SUB-PRINCIPAL-DENIED before attempt effects |
| Expired, replayed or widened dispatch capability | FCHEM-SUB-CAPABILITY-STALE before attempt effects |
~~~

Body block 4 · old

~~~text
Test names and results, the JSON-lines log digest, and a close reason specific to FW-48.05 (CGR-08).
~~~

Body block 4 · new

~~~text
Test names and results, including distinct authorization refusals bound to the attempted dispatch and the
once-only durable nonce check, the JSON-lines log digest, and a close reason specific to FW-48.05 (CGR-08).
~~~

Full acceptance list · old

~~~text
- [ ] Campaigns start only on a valid unexpired approval; attempts run only through DSR and rch, each on a verified runner-produced dispatch authorization bound to campaign, attempt, invocation and runner (missing, invalid or replayed refused FCHEM-SUB-PRINCIPAL-DENIED; cooperative default stated); an exhausted budget refuses FCHEM-SUB-CAMPAIGN-BUDGET; expiry and the stopping criterion stop the campaign; every attempt keeps its RULE 1.1 preflight; tests pass through rch under RULE 1.1
- [ ] Unit tests for each refusal and stop
- [ ] JSON-lines log with the §56.0 fields and bead = FW-48.05; close reason specific to FW-48.05 (CGR-08)
~~~

Full acceptance list · new

~~~text
- [ ] Campaigns start only on a valid unexpired approval; attempts run only through DSR and rch, each on a verified runner-produced dispatch authorization bound to campaign, attempt, invocation and runner (missing, unverified or wrong principal refused FCHEM-SUB-PRINCIPAL-DENIED; expired, replayed or widened refused FCHEM-SUB-CAPABILITY-STALE, each before effects; bound nonce verified and durably consumed once; cooperative default stated); an exhausted budget refuses FCHEM-SUB-CAMPAIGN-BUDGET; expiry and the stopping criterion stop the campaign; every attempt keeps its RULE 1.1 preflight; tests pass through rch under RULE 1.1
- [ ] Unit tests for each refusal and stop
- [ ] JSON-lines log with the §56.0 fields and bead = FW-48.05; close reason specific to FW-48.05 (CGR-08)
~~~

Notes · old

~~~text
R3 cc_p4: crate:fchem-runtime (from its own crate log field and Files paths; §44.2)
D1P fix cc_f5: cod_v2b #42 (verified runner dispatch authorization)
~~~

Notes · new

~~~text
R3 cc_p4: crate:fchem-runtime (from its own crate log field and Files paths; §44.2)
D1P fix cc_f5: cod_v2b #42 (verified runner dispatch authorization)
D1P re-check fix cod_f3: M8
~~~

### L1 · FW-30.10 (fc-fw-30-gswg.10)

Release verified in the owner’s explicit release of FW-30.

Full acceptance list · old

~~~text
- [ ] KILL-RUNG-60 decided at the M4 exit from the transfer record in exactly one state with status, conclusion, action and re-open trigger; fallback shipped if fired (probe tack measured-only, FCHEM-PROT-NO-ADHESION-LAW, UA-60 filed); debond module row written and handed to the M4 exit record; tests through rch under RULE 1.1
- [ ] Decision table: MEASURED-MISS only on a measured transfer miss; UNMEASURED-KILLED with Unavailable or OperationallyBlocked otherwise; never CAP-QUEUED
- [ ] After firing, virtual probe-tack runs refuse FCHEM-PROT-NO-ADHESION-LAW
- [ ] Record digests and log digest; close reason specific (CGR-08)
- [ ] Supersedes item 1's 'debond module row written and handed to the M4 exit record': the module state record and KILL-RUNG-60 decision are handed to FW-10.10, which records the decision in the unified M4 exit record and the month-24 entry in BD-175's table (§54.9 recorder rule as amended, D1P-039)
~~~

Full acceptance list · new

~~~text
- [ ] KILL-RUNG-60 decided at the M4 exit from the transfer record in exactly one state with status, conclusion, action and re-open trigger; fallback shipped if fired (probe tack measured-only, FCHEM-PROT-NO-ADHESION-LAW, UA-60 filed); debond module state and KILL-RUNG-60 decision handed to FW-10.10, which records them in the unified M4 exit record and the month-24 entry in BD-175's table (§54.9, D1P-039); tests through rch under RULE 1.1
- [ ] Decision table: MEASURED-MISS only on a measured transfer miss; UNMEASURED-KILLED with Unavailable or OperationallyBlocked otherwise; never CAP-QUEUED
- [ ] After firing, virtual probe-tack runs refuse FCHEM-PROT-NO-ADHESION-LAW
- [ ] Record digests and log digest; close reason specific (CGR-08)
~~~

Notes · old

~~~text
R3 cc_p4: e2e log line lists the full §56.0 field set (`ts`, `run` added)
beads D1 proposals: D1P-060, D1P-039
R4 cc_p7: over-width paragraphs from the D1 integration reflowed to 118 characters (code spans kept whole, word sequence unchanged)
R4 cc_p7: FW-30.09 input bullet (integration text) was a run-on fragment; BD-175 [U: writer] resolved by §54.9's recorder rule; step 4 and Done when hand to FW-10.10 (D1P-039); one superseding acceptance item
~~~

Notes · new

~~~text
R3 cc_p4: e2e log line lists the full §56.0 field set (`ts`, `run` added)
beads D1 proposals: D1P-060, D1P-039
R4 cc_p7: over-width paragraphs from the D1 integration reflowed to 118 characters (code spans kept whole, word sequence unchanged)
R4 cc_p7: FW-30.09 input bullet (integration text) was a run-on fragment; BD-175 [U: writer] resolved by §54.9's recorder rule; step 4 and Done when hand to FW-10.10 (D1P-039); one superseding acceptance item
D1P re-check fix cod_f3: L1
~~~

## Lead release and completion

The lead released BD-605, FW-30, FW-38 and FW-48. BD-605.01 was applied and read back first, at 21:11:26 EST on November 29, 2026, before the requested 21:55 target. The exact updates to the other three families are recorded above.

All 15 findings are complete. In all, cod_f3 edited 23 issue records, including the FW-30 decomposition summary. None is in cc_v5’s nine-family set. No §56 BD row, plan edge or ID was changed. The 258 ordinary container Done-when clauses and first acceptance items therefore required no rewrite. Changes to child Done-when sections have their clause-survival tables above.

## Final checks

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

~~~text
$ python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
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
~~~

~~~text
$ python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
defined=1877 referenced=1806 undefined=21 dup_in_K=0
  UNDEF AN-001             x1   lines [112]
  UNDEF BET-1              x2   lines [126, 3144]
  UNDEF BET-2              x1   lines [10368]
  UNDEF BET-7              x1   lines [12508]
  UNDEF G-FC-4             x2   lines [8433, 8435]
  UNDEF GF-1               x1   lines [107]
  UNDEF NL-1               x1   lines [90]
  UNDEF NL-4               x1   lines [1238]
  UNDEF NL-8               x1   lines [2078]
  UNDEF OPEN-GYM-1         x1   lines [4771]
  UNDEF OPEN-OWN-LAB       x4   lines [123, 7686, 12655, 12813]
  UNDEF OPEN-OWN-RIDER     x3   lines [124, 12655, 12820]
  UNDEF UA-1               x3   lines [15098, 15112, 15119]
  UNDEF UA-2               x3   lines [15099, 15102, 15110]
  UNDEF UA-3               x3   lines [15103, 15108, 15117]
  UNDEF UA-4               x2   lines [15106, 15110]
  UNDEF UA-5               x1   lines [15118]
  UNDEF UA-6               x1   lines [15107]
  UNDEF UA-7               x1   lines [15109]
  UNDEF UA-8               x1   lines [15111]
  UNDEF UA-9               x1   lines [15114]
beads=258 edges=693 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []
~~~

~~~text
$ python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews
entries=99 logs=['I-A', 'I-AR', 'I-D', 'I-EP1', 'I-EP2', 'I-S1', 'I-S2']
owner logs not yet written: []
no disposition in owner log (0): []
no R3X citation in plan (0): []
~~~

PASS D1P FIX cod_f3 DONE
