# Round-2 Bead Proposals Register (`R2_PROPOSALS.md`)

**Phase:** A. Consolidation and verification of the round-2 bead proposals. Read-only on the plan and on `br`.
**Consolidator:** cc_r2a (Claude), the only consolidator, because Gemini is out of quota. Every entry carries its family:
- `family: claude-only`: every source is a Claude log (cc_p1, cc_p2, cc_p3);
- `family: gemini-only`: every source is agy_p1;
- `family: both`: otherwise.

A Gemini or Codex verifier re-checks the `claude-only` entries later.
**Plan baseline:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` at `e46bff4` (17,215 lines; the working tree equals
HEAD for the plan). It has 258 beads and 685 edges, and `check_beads_dag.py` reports `ALL OK`. Every line number below
(`L…`) is a line of that file.
**Sources:**
- `ROUND_2_agy_p1.md` (Gemini): P1–P3, Q1–Q2;
- `ROUND_2_cc_p1.md` (Claude): P-1, P-2, Q-1, Q-2;
- `ROUND_2_cc_p2.md` (Claude): P-A-1, P-C-1, P-C-2, Q-A-1…3, Q-B-1…7, Q-C-1…2;
- `ROUND_2_cc_p3.md` (Claude): pending; the lead sends it when it is final.

**Rules applied:**
- `R2_PROPOSALS_BRIEF.md` and `R1_PROPOSALS_BRIEF.md` (Phase A, the order of fix preference, the rules for every phase).
- Earlier decisions bind: `R1_PROPOSALS.md`, `R1_PROPOSALS_FIX_agy_f1.md` and the re-check sections of
  `R1_PROPOSALS_VERIFY_cc_v{1,2,3}.md`.
- Bead ids are resolved through `docs/delivery/bead_map.tsv`. Ancestry is computed with `planning/tools/plan_beads_parse.py`
  over the live plan.
- Every proposed edge was projected in memory: the edit was applied to a scratch copy and `check_beads_dag.py` was run
  on it. The live plan and `br` were never touched.

**New IDs.** Block 900–949 in every family and PD-580…619, provenance "(beads R2)". Each number below was checked with a
grep at the time of writing; Phase B re-greps before minting.

## Categories (per `R1_PROPOSALS_BRIEF.md`)
1. an `e2e:` stage or input provider that is not an ancestor of the bead;
2. another missing dependency;
3. a refusal the plan names with no §29.6 code;
4. a gate with no planted defect (§56.0 rule 4);
5. a code bead with no `e2e:` stage (§56.0 rule 3);
6. an owner or register mismatch;
7. wording (including phase-timing seams, ambiguities, contradictions, stale acceptance items).

## Integrator rule carried from round 1 (R2 brief)
Every Done-when change below lists its old clauses and where each one goes. Phase B must show that each clause survives,
and must confirm every "reruns", "checks" or "uses" bead with `check_beads_dag.py` or `beads_graph.json`.

---

## Register entries

### R2P-001: §53.2 OPEN-OWN-13's Deadline cell omits (f); so does §54.2's "Owner rulings due"
- **Sources:** agy_p1, BD-001, P1.
- **Family:** gemini-only.
- **Category:** 6 (owner or register mismatch).
- **Verification.**
  - §53.2 OPEN-OWN-13 (L12754) has six sub-questions. (f) is "Which purposes ... do the NIST SRD releases, the ThermoML
    archive and the two CC BY-NC-ND 4.0 packs grant (OPEN-DATA-90; ...)", and the Default cell carries "(f) deny every
    purpose lacking a release-specific recorded basis ...".
  - The Deadline cell (last cell, L12754) reads: `(c), (d), (e) month 1 (MVC-0 freeze; (d) added, R1 review); (b) month
    6, before any external sharing; (a) before the W7 parameters leave dev-only, and recorded at the month-12 K2
    decision in any case`. (f) has no deadline.
  - Three other places give (f) month 1:
    - §53.1 OPEN-DATA-90 (L12632), Deadline: `Month 1; blocks any ungranted use of these sources`;
    - §54.12 calendar (L13182): `| Month 1 | OPEN-OWN-13 (c), (d), (e), (f) (OPEN-DATA-90); ...`;
    - §54.13 (L13218): `| OPEN-OWN-13 | (c), (d), (e), (f) month 1; (b) month 6; (a) ...`, with recorder `BD-550 ((f))`.
  - BD-550's Done-when (L13825) records "OPEN-OWN-13 (f) (OPEN-DATA-90) ruled by ADR or its default recorded as
    governing (§53.0 rule 4; §54.13; beads R1)" (R1P-029).
  - **Residue the log missed.** §54.2 M0 (L12975), "Owner rulings due", lists `OPEN-OWN-13 (c), (d) and (e) (month 1;
    default: ...)` and also omits (f). (f) is due at month 1, inside M0 (months 0–2), and BD-550 is an M0 bead (§56.3).
  - Earlier decisions: R1P-029 (BD-550 owns (f)) stands; this entry only aligns the two cells with it. BD-001's body
    already reads "13 (c)(d)(e)(f) month 1" (description line 52).
- **Disposition:** Accept with correction. The log's §53.2 fix is applied, and the same alignment is extended to §54.2
  L12975, which the log did not name.
- **Exact edit (plan):**
  - §53.2 OPEN-OWN-13, Deadline cell (L12754):
    - Current: `| (c), (d), (e) month 1 (MVC-0 freeze; (d) added, R1 review); (b) month 6, before any external sharing;`
    - Replacement: `| (c), (d), (e), (f) month 1 (MVC-0 freeze; (d) added, R1 review; (f) per OPEN-DATA-90, beads R2); (b) month 6, before any external sharing;`
  - §54.2 "Owner rulings due" (L12975):
    - Current: `OPEN-OWN-13 (c), (d) and (e) (month 1; default: T-FACTS tables quarantined; PI1070 for ρ, c_p and k only; PolyMetriX at dataset-level T-OPEN with the lineage audit; (d) restored, R2 review).`
    - Replacement: `OPEN-OWN-13 (c), (d), (e) and (f) (month 1; default: T-FACTS tables quarantined; PI1070 for ρ, c_p and k only; PolyMetriX at dataset-level T-OPEN with the lineage audit; (f) every purpose without a release-specific recorded basis or an explicit expiring \`ProvisionalGrant\` denied (OPEN-DATA-90); (d) restored, R2 review; (f) added, beads R2).`
  - No new ID. No count changes.
- **`br` changes:** none required.
  - No Done-when changes.
  - BD-001's deadline line already includes (f).
  - BD-550's OPEN section and acceptance item already say "by month 1".
  - BD-071 rightly covers only (c), (d), (e).
  - Phase B appends the note `beads R2 proposals: R2P-001` to BD-001 and BD-550 only if it edits their bodies; no body
    edit is needed.

---

### R2P-002: BD-553 writes §56.0 JSON-lines logs without BD-018 as an ancestor (edge); BD-605 and BD-192 need none
- **Sources:**
  - agy_p1, BD-553, P2 (the edge);
  - agy_p1, Q1 (BD-553, BD-605, BD-192; the same question, merged here).
- **Family:** gemini-only.
- **Category:** 2 (another missing dependency).
- **Verification.**
  - BD-553 (§56.3 L13763; WP-39; depends on `BD-003, BD-017`) ends: `e2e: a clean-clone CI job without the author's
    home directory reruns the four G-DATA-94 cases with a JSON-lines log per case (G-DATA-94)`.
  - §56.0 (L13569–L13570) reads: "**DESIGN. The e2e log line** (one JSON object per event; field names fixed by BD-018,
    values illustrative; non-journey plan, probe or gate checks set `"journey": null` and name their fixture in
    `"stage"`; beads R1)".
  - BD-018 (L13761; WP-31; depends on `BD-017`) ends: "the §56.0 log schema validates a sample line".
  - Ancestry over the live plan:
    - BD-018 is not an ancestor of BD-553, and BD-553 is not an ancestor of BD-018;
    - BD-018 sits two rows above BD-553 (L13761 < L13763), so the edge keeps table order;
    - BD-018's only dependency is BD-017, which BD-553 already depends on, so the edge creates no cycle.
  - §55.1 WP-39 (L13505), Draws on: `WP-23, WP-27, WP-29, WP-30, WP-31`. WP-31 is already declared, so the §55.1
    draws-on check stays green.
  - **Precedent.** R1P-006 added `BD-600 → BD-018` for the same defect: "`BD-600` writes §56.0 JSON-lines logs without
    `BD-018` as an ancestor". It is listed in §56.1 (L13587). The log calls this precedent "R1P-077"; the correct
    reference is R1P-006. R1P-077 is the WEDGE-1A coupon directory.
  - **Projection.** The edge plus the §56.1 count and edge-list update was applied to a scratch copy. `check_beads_dag.py`:
    - `beads 258 edges 686`;
    - chain lengths unchanged (BD-016 7, BD-075 27, BD-142 42, BD-180 52);
    - draws-on mismatches none;
    - the SCC sentence unchanged (35 outside WP-04, -15, -16, -21, -39, -41);
    - `ALL OK`.

    Without the §56.1 count update, the checker fails "bead/edge totals differ from §56.1", and the "dropped edge"
    negative control stops firing. So the count edit is required.
  - **BD-605 (optional in P2): no edge.** BD-605 (L13771) is WP-23. §55.1 WP-23 (L13489) draws only on `WP-27, WP-37`,
    so `BD-605 → BD-018` adds an undeclared WP-23 → WP-31 draw and trips the draws-on check. Its Done-when also asks
    only that the audit be "logged (G-SUB-105)", not that it write a §56.0 JSON-lines log, and it is a gate bead
    (`kind:gate`), not a §56.0 rule-3 code bead. No defect, no edge.
  - **BD-192 (Q1): no edge.** BD-192 (L13859) is WP-37, whose Draws on (L13503) is `WP-23, WP-27, WP-34`, so
    `BD-192 → BD-018` also trips the draws-on check. Its Done-when asks for a "JSON-lines check log". The §56.0 sample
    line (L13572–L13576) prints every field name, so the record is checkable from the plan text alone. Its descendant
    BD-075 (the M0 exit, which has BD-018 as an ancestor) reads it at G-WEDGE-00. Round 1's cc_b1 recorded this
    non-ancestor without a proposal (`ROUND_1_cc_b1.md` L102).
- **Disposition:** Accept with correction: the edge for BD-553 only; no edge for BD-605 or BD-192.
- **Exact edit (plan):**
  - §56.3 BD-553 row (L13763):
    - Current: `| BD-553 | Portable evidence bundle v1 and \`xtask bundle-check\` (§0.6; R3X review, D05) | WP-39 | BD-003, BD-017 |`
    - Replacement: `| BD-553 | Portable evidence bundle v1 and \`xtask bundle-check\` (§0.6; R3X review, D05) | WP-39 | BD-003, BD-017, BD-018 |`
  - §56.1 (L13584):
    - Current: `M2 outline: 74) and 685 dependency edges. The`
    - Replacement: `M2 outline: 74) and 686 dependency edges. The`
  - §56.1 (L13588):
    - Current: `and Phase C added BD-108 → BD-103 (beads R1, Phase C). At R3 it`
    - Replacement: `and Phase C added BD-108 → BD-103 (beads R1, Phase C); beads R2 added BD-553 → BD-018 (beads R2). At R3 it`
  - §56.1 FACT header (L13580–L13581): add "and after beads R2 proposals" to the list of reruns.
  - These counts assume this is the only edge. With the other accepted edges (R2P-009), the totals are recomputed in
    the combined projection below.
- **`br` changes:**
  - `br dep add fc-bd-553-bmg fc-bd-018-wo7` (ids from `bead_map.tsv`).
  - BD-553: the body's Inputs gain BD-018 (the §56.0 log schema, `xtask journey --check-schema`). The e2e paragraph
    drops agy_p1's "BD-018 is not an ancestor" caveat and validates each case's log line against BD-018's schema.
  - Notes `beads R2 proposals: R2P-002` on BD-553.
  - BD-605 and BD-192 keep agy_p1's default: the §56.0 field list verbatim, with `"journey": null`.
  - No Done-when change.

---

### R2P-003: "signed" records in §37.2 INV-WEDGE-03 and BD-068 (and some 20 other sites) lack the §47.3 / OPEN-OWN-100 reading
- **Sources:** agy_p1, BD-068, P3.
- **Family:** gemini-only.
- **Category:** 7 (wording: contradiction with §47.3).
- **Verification.**
  - §47.3 (L11147): "The system holds no long-lived secrets: no credentials, signing keys or passwords."
  - §37.2 INV-WEDGE-03 (L8304): "A **registered invalidation event**, a signed and versioned revocation, supersession,
    source-defect or scope-change record or a checked scope delta, ...".
  - §56.3 BD-068 (L13852): "a registered revocation of that K-VER receipt (a signed, versioned record naming the
    superseded ingredient card) makes the stage refuse `FCHEM-CLM-NO-ADMISSION` naming the event".
  - **Settled point.** R1P-023, as corrected by Phase C (cc_v1 H3; applied by agy_f1), gave §30.8 (L6794–L6798) the
    reading: "attributed and review-attested: an immutable content-addressed `equivmap` record carrying author,
    reviewer and rationale, and a mapping without them is refused; the system holds no signing keys (§47.3) and a
    content address gives integrity, not identity (§47.7 rule 4), so under OPEN-OWN-100's cooperative default the
    attestation is a recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an
    external custodian". The R2 brief says this settled point defers to OPEN-OWN-100. P3 does not reopen it. It reports
    the same unread "signed" at further sites, with new plan evidence: the round-1 BD-068 body invented a fixture
    signing-key scheme (agy_p1 log L88).
  - **Extent (python3 word search).** "signed" in the attribution sense appears at about 20 sites besides §30.8, none
    with that reading:
    - L6482, L6614, L6757, L6759 (§30);
    - L7529 (T-QUARANTINE until signed, INV-DATA-09);
    - L8304 (INV-WEDGE-03);
    - L11658, L16764 ("a check signed by the transcriber");
    - L12171, L12178, L12292, L12632 (§50, §53.1);
    - L13218 (§54.13: "signed expiring `ProvisionalGrant`");
    - L13804, L13825 (BD-550: "a signed expiry date"), L13852 (BD-068);
    - L15487, L15489, L15736 (App. J and K).

    L11328 (§47.7, the strong-separation row: "one signed by an external custodian such as an OS keychain or DSR
    signing") is the one site that means a real signature, and only after OPEN-OWN-100 chooses strong separation.
  - A parenthetical at two of about 20 sites (P3's fix) would leave the rest open to the same misreading.
- **Disposition:** Accept with correction. Instead of a parenthetical at §37.2 only, one plan-wide sentence goes in
  §47.3, the section that bars signing keys. It gives every "signed" record the §30.8 reading and keeps the
  strong-separation exception. This is one edit, no Done-when changes and no loosening: it restates §47.3, §47.7 rule 4
  and OPEN-OWN-100.
- **Exact edit (plan):**
  - §47.3, first paragraph (L11147):
    - Current: `The system holds no long-lived secrets: no credentials, signing keys or passwords. Session capabilities (§29.3) are`
    - Replacement: `The system holds no long-lived secrets: no credentials, signing keys or passwords. Wherever this plan calls a record signed (a signed mapping, revocation, supersession, expiry, \`RightsRecord\` or check), it means attributed and review-attested: an immutable content-addressed record carrying author, reviewer and rationale, refused without them; a content address gives integrity, not identity (§47.7 rule 4), so under OPEN-OWN-100's cooperative default it is a recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external custodian (§30.8; beads R2). Session capabilities (§29.3) are`
    - Phase B rewraps the paragraph at about 118 characters by reflowing it, keeping the word sequence.
  - No new ID. No count change.
- **`br` changes:**
  - BD-068 (`fc-bd-068-lyv`): agy_p1 already replaced the invented signing-key default (description line 67). Phase B
    removes the leftover "The signing scheme is not given [U];" lead-in and cites §47.3 for the reading.
  - Acceptance item 6 ("a signed, versioned revocation ...") stays. It is correct under the new §47.3 sentence.
  - Phase B sweeps the beads that quote one of the listed sites with "signed" (BD-550, BD-552, BD-068, the §50 gate
    beads). Any body that still marks the signing scheme `[U]`, or implies a held key, cites §47.3 instead.
  - Notes `beads R2 proposals: R2P-003` on each bead touched. No Done-when change, no edge.

---
### R2P-004: stale pre-R1 acceptance items in agy_p1's partition; two superseding items name the wrong item
- **Sources:** agy_p1, Q2 (BD-016, BD-024, BD-025, BD-043, BD-055, BD-450, BD-066, BD-601).
- **Family:** gemini-only.
- **Category:** 7 (wording: stale acceptance items against acceptance item 1).
- **Verification.** Each list was read from `.beads/issues.jsonl` and, for BD-450 and BD-601, again from `br show --json`.
  Item numbers are 1-based, and item 1 is the Done-when.

  | Bead (br id) | Stale item | Stale text (short) | Current rule (plan) | Appended item | Finding |
  |---|---|---|---|---|---|
  | BD-016 (`fc-bd-016-i6s`) | 5 | "15 beads run KILL-WK-03 forms" | Done-when L13752 lists 17 beads that "run their KILL-WK-03 forms" (python3: 17 cells carry `**KILL-WK-03 form**`, the same 17) | 9 | Stale. Item 9 is correct. |
  | BD-024 (`fc-bd-024-5ew`) | none | — | §44.1 tree L10421–L10422 puts `capability-maturity.json` under `registries/` | 6 (path) | No stale item. Item 6 adds a correct path. |
  | BD-025 (`fc-bd-025-m34`) | none | — | same tree, `fchem-enumeration-ratchet.json`; opcode `current` per Done-when L13769 | 6 (path, Phase C L2) | No stale item. Item 6 is additive and correct. |
  | BD-043 (`fc-bd-043-nzq`) | 7 | "e2e: J0-touch/identity ... from data/journeys/j-a-01-touch" | Done-when: "`J0-network`/identity (and `J0-touch`/identity) ingredient refs (beads R1)" (R1P-022) | 9 | Stale (one journey, not two). Item 9 is correct. |
  | BD-055 (`fc-bd-055-74o`) | 4, 9 | "(fail-closed default pending P61-2)"; "Integration test over the four seed-v1 packs" | Done-when: "e2e: `J0-touch`/identity resolves the five re-keyed `seed-v1` rows under the corpus seal" (R1P-030, R1P-031) | 11 | Stale. Item 11 is correct. |
  | BD-450 (`fc-bd-450-bes`) | **13** | "e2e: J0-network/network ... (provider availability per P61-5)" | Done-when (fixture e2e; K-VER fixture checked at BD-075; R1P-033, R1P-034, Phase C H2) | 15 | **Item 15 says "Superseding pre-R1 item 12".** Item 12 is "check-chem-claims rule 8 refuses an ordered permitted_uses list and an AbsoluteThreshold X-Est row without an endpoint receipt", which is not stale. Read literally, item 15 retires the rule-8 check. |
  | BD-066 (`fc-bd-066-0dn`) | 6 | "... or promising one deciding measurement fails" | Done-when: "the fix is resolvable: every cited `PROT-*` id is registered and the plan is a well-formed `EvidenceActionPlan::Actions` (full G-CLM-06 runs from M1 in BD-502; beads R1)"; PD-187 is BD-502's (R1P-038, Phase C M6) | 9 | Stale. Item 9 is correct. |
  | BD-601 (`fc-bd-601-bsd`) | **7, 8** | "Runner slots reconcile with ... BD-602 allocator grants; recorded PENDING ... until BD-602 closes"; "Predicted lead times compared with actuals" | Done-when: slots reconcile with the declared `HostCapacity` and `ResourceContract` schema; live reconciliation at BD-075 (R1P-040, Phase C H1) | 11 | **Item 11 says "Superseding pre-R1 items 6 and 7".** Item 6 is the review-queue and ruling/wait control, which is not stale. Read literally, item 11 retires that control. |

  - In BD-450 and BD-601 the superseding item names its stale items by number, and the number is one too low. Each time
    the wrongly named item is a live test (a check-chem-claims rule-8 refusal; a §54.16 review-queue control). A closer
    who follows the number drops a test. That is the narrowing the R2 brief calls a High. The content of each
    superseding item (P61-5; R1P-040 runner slots) identifies the right items, so the intent is clear.
  - The brief bars `--acceptance-criteria` for polishers, so agy_p1 could only append. R1's Phase B rule lets an
    integrator write the whole list with `--acceptance-criteria` (never `--force`).
- **Disposition:** Accept with correction (High for BD-450 and BD-601; Low for the rest).
- **Exact edit (plan):** none.
- **`br` changes** (Phase B, whole-list `br update <id> --acceptance-criteria "$(cat <file>)"`; item 1 unchanged):
  - **BD-450:** replace item 13 in place with item 15's text, its "Superseding pre-R1 item 12 (...) and adding" lead-in
    removed. Then drop item 15, whose whole text has moved into item 13. Item 12 (rule 8) stays verbatim.
  - **BD-601:** replace item 7 with item 11's runner-slot clause and item 8 with its lead-time clause ("compared with
    available M0 actuals at G-WEDGE-00 with calibration from M1 (§54.16 item 1)"). Then drop item 11. Item 6 (the
    review-queue and ruling/wait controls) stays verbatim.
  - **BD-016, BD-043, BD-055, BD-066:** replace each stale item in place with its superseding item's operative text,
    then drop the superseding item. For BD-016 item 5, "15 beads" becomes the 17-bead list of item 9.
  - **BD-024, BD-025:** no change.
  - For each rewrite, the integration log shows, clause by clause, that every clause of the old stale item and of the
    superseding item survives in the new item (R2 brief).
  - The appended note on each bead reads `beads R2 proposals: R2P-004`.
  - No Done-when change, no edge.
  - The same policy applies to the Claude partitions (R2P-007).

---
### R2P-005: §48.9 CGX-08 names the numeric alias `FCHEM-REF-303`, not the canonical code; §53.1 OPEN-GYM-01 does the same
- **Sources:** cc_p1, BD-085 / BD-089 / BD-090, P-1.
- **Family:** claude-only.
- **Category:** 6 (register mismatch: a gate row against §29.6 and App. K).
- **Verification.**
  - §48.9 CGX-08 (L11629): `... needs a declared rate card inside a simple TTS window, else it refuses (FCHEM-REF-303) |
    PD-51 MD-rate Tg against DSC Tg with no rate card | M1 |`.
  - App. K (L17121): `| FCHEM-REF-303 | Numeric alias (B3 catalogue) of FCHEM-PROT-RATE-EXTRAPOLATION | §5 (also §29.6,
    §48.9) |`.
  - App. K (L17097): `| FCHEM-PROT-RATE-EXTRAPOLATION | Rate extrapolated beyond the declared shift law; alias
    FCHEM-REF-303 | ...`.
  - §29.6 (L6380): `FCHEM-PROT-RATE-EXTRAPOLATION [303]`.
  - The other §48/§50 rows that cite an alias put it beside the canonical code: L10719 `FCHEM-GYM-PAIRING-DETERMINISM
    (B3 alias FCHEM-REF-503)`, L12207 `FCHEM-GYM-PRESEAL-INGEST (alias FCHEM-REF-850)`. The standing rule is to emit
    canonical `FCHEM-<AREA>-<CODE>` names, never retired B3 numeric aliases (ee rule `mem_01M8J5BV`).
  - **Residue the log missed (python3 grep `FCHEM-REF-\d{3}\)` for a bare alias).** §53.1 OPEN-GYM-01 (L12649):
    `nothing says "conformant" (FCHEM-REF-104)`. App. K (L17112) maps FCHEM-REF-104 to the canonical
    `FCHEM-PROT-CONFORMANCE-UNPINNED`. No other bare alias remains.
- **Disposition:** Accept with correction: the log's CGX-08 fix, plus the same fix at OPEN-GYM-01.
- **Exact edit (plan):**
  - §48.9 CGX-08 (L11629):
    - Current: `needs a declared rate card inside a simple TTS window, else it refuses (FCHEM-REF-303) |`
    - Replacement: `needs a declared rate card inside a simple TTS window, else it refuses (FCHEM-PROT-RATE-EXTRAPOLATION, alias FCHEM-REF-303) |`
  - §53.1 OPEN-GYM-01 (L12649):
    - Current: `nothing says "conformant" (FCHEM-REF-104) |`
    - Replacement: `nothing says "conformant" (FCHEM-PROT-CONFORMANCE-UNPINNED, alias FCHEM-REF-104) |`
  - App. K: the "(also §29.6, §48.9)" location of FCHEM-REF-303 stays true. Add §48.9 to FCHEM-PROT-RATE-EXTRAPOLATION's
    location list (L17097) and §53.1 to FCHEM-PROT-CONFORMANCE-UNPINNED's (L17078), if the K generator does not
    recompute them.
  - No new ID.
- **`br` changes:**
  - BD-085, BD-089 and BD-090 already name the canonical code with the alias (cc_p1). No Done-when change.
  - Phase B checks that the bead owning OPEN-GYM-01's protocol-conformance refusal names the canonical code: grep the
    bodies for `FCHEM-REF-104`.
  - Notes `beads R2 proposals: R2P-005` on any bead edited.

---

### R2P-006: G-GYM-13's "planted campaigns" before OPEN-OWN-02 admits campaigns
- **Sources:**
  - cc_p1, BD-102, P-2;
  - cc_p1, Q-2 (merged here; the same seam);
  - the BD-106 reading cc_p1 cites.
- **Family:** claude-only.
- **Category:** 7 (phase-timing seam). It also touches category 4: with the wrong reading, the chunking arm is refused
  for the wrong reason, so its planted defect is not live.
- **Verification.**
  - §50.2 G-GYM-13 (L12246): `| G-GYM-13† | Chunking and retry charging (§28.4) | \`fchem-gym\` | Month 4 (M1) | A
    planted chunked campaign is refused, a planted retry storm is charged in full, and the scorecard's
    envelope-exceeded count matches the ledger | Planted campaigns | Gate stays red (§28.4) |`. §28.4 (L6158–L6161)
    gives the same text and the chunking code: "Splitting a job into compliant slices is refused
    (FCHEM-GYM-CHUNKING)".
  - §50.1 G-SUB-102 (L12147), owner `fchem-runtime`, `fchem-gym`: "Every CI run from M0 (BD-602); the campaign arm only
    after OPEN-OWN-02 admits campaigns | Before the ruling: any campaign refuses `FCHEM-SUB-CAMPAIGN-UNAPPROVED`".
  - §53.2 OPEN-OWN-02's default (§54.2 L12975): "campaigns designed but refused (§46.8)".
  - So at month 4, under the default, a planted chunked campaign that executes as a §46.8 `Campaign` refuses
    `FCHEM-SUB-CAMPAIGN-UNAPPROVED` before any chunking detector runs. The arm would show "refused" with or without a
    working `FCHEM-GYM-CHUNKING` detector. That breaks §56.0 rule 4 ("A gate that cannot fail on a defective
    implementation is not done").
  - §56.4 BD-106 (L13918) settles the same seam for the red team: "run as studies inside one lineage's RULE 1.1
    envelope (≤ 3600 s, ≤ 8 cores, ≤ 16 GiB, charged cumulatively under INV-GYM-18, not a §46.8 chained `Campaign`;
    beads R1)".
  - BD-102 (L13914) says only "a planted chunked campaign refuses". Its body (description lines 80–82) carries
    cc_p1's default.
  - **Correction to the log's text.** "campaign account" is not a plan term (python3: 0 hits). INV-GYM-18 charges usage
    to the lineage and the campaign (§28.4), and BD-106's settled wording uses "one lineage".
  - The clarification belongs in the Pass cell, where the refusal is decided, not in the Evidence cell.
- **Disposition:** Accept with correction:
  - Pass cell instead of Evidence cell;
  - "one lineage" instead of "campaign account";
  - the expected code is stated, so the arm is live.
- **Exact edit (plan):**
  - §50.2 G-GYM-13 (L12246):
    - Current: `| A planted chunked campaign is refused, a planted retry storm is charged in full, and the scorecard's envelope-exceeded count matches the ledger | Planted campaigns |`
    - Replacement: `| A planted chunked campaign is refused, a planted retry storm is charged in full, and the scorecard's envelope-exceeded count matches the ledger; until OPEN-OWN-02 admits §46.8 campaigns, the planted campaigns are batteries of \`study.run\` jobs charged to one lineage (INV-GYM-18), never an executed \`Campaign\`, so the chunked one is refused \`FCHEM-GYM-CHUNKING\`, not \`FCHEM-SUB-CAMPAIGN-UNAPPROVED\` (as BD-106; beads R2) | Planted campaigns |`
  - §28.4 (L6160–L6161) keeps its summary sentence. Its "month 4 (M1)" gate is the §50.2 row.
  - No new ID.
- **`br` changes:**
  - BD-102 (`fc-bd-102-x36`): in the OPEN section (description lines 80–82), the `[U]` seam becomes a citation of the
    new §50.2 text, and "campaign account" becomes "lineage".
  - The chunking planted arm (description line 112) also asserts "not `FCHEM-SUB-CAMPAIGN-UNAPPROVED`".
  - Acceptance item 3 already names `FCHEM-GYM-CHUNKING`. No Done-when change, no edge.
  - Notes `beads R2 proposals: R2P-006`.

---
### R2P-007: stale acceptance items in the Claude partitions (cc_p1, cc_p2)
- **Sources:**
  - cc_p1, Q-1 (BD-093, BD-086, BD-115, BD-101);
  - cc_p2, Q-A-2 (BD-118), Q-A-3 (BD-554), Q-B-1 (BD-123), Q-B-2 (BD-126), Q-B-4 (BD-125), Q-B-5 (BD-454),
    Q-B-6 (BD-132), Q-C-1 (BD-186), Q-C-2 (BD-137).
- **Family:** claude-only. The beads differ from R2P-004's, and the remedy is the same.
- **Category:** 7 (wording: stale acceptance items against acceptance item 1 or the current plan).
- **Verification.** Each list was read from `.beads/issues.jsonl`. Item numbers are 1-based. Every appended item names
  the right stale item (none has R2P-004's off-by-one), except where the Appended column says otherwise.

  | Bead (br id) | Stale item: short text | Current plan text | Appended item | Finding |
  |---|---|---|---|---|
  | BD-093 (`fc-bd-093-jlb`) | 6: "`FCHEM-GYM-CAPABILITY` for capabilities; the other codes per the round-log proposal" | Done-when L13894: every missing Explicit refuses "`FCHEM-GYM-EXPLICIT-MISSING` naming the missing one" (Phase C L3) | 12 | Stale and contradicts item 1. |
  | BD-086 (`fc-bd-086-vkw`) | 9: "(code: round-log proposal)" | §24.3 L5044 and App. K L17209: `FCHEM-PROT-STATE-EFFECT` (beads R1) | 16 | Stale. |
  | BD-115 (`fc-bd-115-n70`) | 8: "FD-18 per the round-log question" | §44.2 row 14 (L10472): FD dependencies "01, 02, 18 (from M2, BD-153; beads R1)" | 10 | Stale. |
  | BD-101 (`fc-bd-101-250`) | 7: "out-of-scope codes listed deferred with owner and date (P1)" | Done-when L13913: "... owning crate exists at M1 ..., listing post-M1 crates' codes deferred with owner and phase (CGX-01)" | 12 | Stale. |
  | BD-118 (`fc-bd-118-bam`) | 4: "with BD-082's complete G-WK-07 receipt the cost is published" | §50.2 G-RUNG-10 (L12235): needs G-WK-07 (BD-082), G-WK-05/100 (BD-081) and G-WK-06 (BD-110); PD-544 (R1P-084) | 7 | Stale. Read alone, item 4 would publish on one receipt of four (a loosening). |
  | BD-554 (`fc-bd-554-afx`) | 11: "e2e: J-A-03/foam-body composition from the §31.6 recipe" | Done-when L13954: "e2e: integration test over `data/journeys/recipes/illustrative-visco-pcm-b.toml` ... (composed into J-A-03 at M2 by BD-170 ...)" | 13 | Stale. |
  | BD-123 (`fc-bd-123-9lu`) | 5: "K1 recorded UNMEASURED-KILLED, never MEASURED-MISS, under no series and no lab" | Done-when L13958 names no K1 record. §34.2 L7697: "K1 is `UNMEASURED-KILLED` at month 6 (KILL-DATA-04)". BD-193 (L13996, month 6) writes it | 9 | Ambiguous, not wrong: it echoes §34.2's consequence, but reads as BD-123 writing the record at month 3. Item 9 is right. |
  | BD-126 (`fc-bd-126-7ww`) | 4: "without a complete MeasurementModel budget" | Done-when L13960: the lint reads "the §8.4 declared uncertainty-component fields" (`FCHEM-DATA-AXES-MISSING`; ER-V use `FCHEM-CLM-UNSTATED-UNCERTAINTY`); `MeasurementModel` is BD-453's (R1P-096) | 8 | Stale: it names a type the bead cannot use. |
  | BD-125 (`fc-bd-125-6fz`) | 7: "G-VV-CG2-02 synthetic oracles pass ..." | Done-when L13964 (R1P-100): fixtures curated and sealed here; CG2-02 executed by BD-136 | 9 | Stale: it asks for a pass this bead cannot record. |
  | BD-454 (`fc-bd-454-fmvl`) | 2: "hashed into keys and ProtocolCards" | Done-when L13969: "exporting the canonical estimand digest for `ProtocolCard`s to carry (verified on cards at BD-142; beads R1)" | 9 | Stale. |
  | BD-132 (`fc-bd-132-v9pc`) | 2: "evaluates a measured master curve" | Done-when L13978: "from a committed single-Tg seed/synthetic master-curve card fixture at M1 (MVC-1 measured coating master curves enter in M2 per §37.4 ...)" | 12 | Stale. |
  | BD-186 (`fc-bd-186-o145`) | 6: "P1 conflict with §37.4's FCHEM-DUR-CHEMICAL-SET logged" | §37.4 J-A-04 row (L8355), fixed by R1P-113: M1 `FCHEM-PROT-NO-ADMITTED-RUNG`, `FCHEM-DUR-CHEMICAL-SET` from M2 (BD-187) | 12 | Stale clause. The operative code is right. |
  | BD-137 (`fc-bd-137-stzf`) | 2: "tool, scope and equivalence reasons recorded" | §51.1 KILL-VV-04 (L12412): "a mutant counts as non-equivalent unless the independent auditor records a written equivalence proof; the audit runs as independent ≤ 1-hour RULE 1.1 jobs; beads R1" | 10 (does not name item 2) | Stale and weaker than the plan ("reasons", not "proof"). Item 10 is right. |

- **Disposition:** Accept (the same remedy as R2P-004).
- **Exact edit (plan):** none.
- **`br` changes** (Phase B, a whole-list `--acceptance-criteria` write per bead; item 1 unchanged):
  - Replace each stale item in place with the appended item's operative text, without its "Supersedes / Clarifies
    item N" lead-in. Then drop the appended item.
  - BD-137: item 2 becomes "... with tool, scope and, for each excluded mutant, the independent auditor's written
    equivalence proof recorded". Item 10 is kept, because its planted arm and ≤ 1-hour rule are extra clauses.
  - BD-123: item 5 keeps "slipped rows stay open (gated, not dropped, ADR-015) for re-dating by owner ruling". The ADR
    states K1's §34.2 consequence, and the K1 record itself is BD-193's (item 9's text).
  - Clause-by-clause survival is shown in the integration log (R2 brief).
  - Notes `beads R2 proposals: R2P-007` on each bead.
  - No Done-when change, no edge.

---
### R2P-008: BD-120 has no closing form when OPEN-RUNG-17 stays unconfirmed
- **Sources:** cc_p2, BD-120, P-A-1.
- **Family:** claude-only.
- **Category:** 7 (a missing closing form: a Done-when that cannot close under a default in force).
- **Verification.**
  - §53.1 OPEN-RUNG-17 (L12645), default: "until the operator confirms, only the timing half runs ...; probe engine code
    and unit/liveness tests (BD-119, BD-402) may land inside `probes/w7-md-pilot/`, while production NVT/NPT density
    runs (BD-120) and any W7 descriptor are withheld until confirmation (beads R1)". Deadline: Month 2.
  - BD-072 (L13856) closes on "ADR confirming the W7 probe home and the journey order, or defaults recorded (only the
    pilot's timing half runs until confirmed)". §53.0 rule 4: past the deadline the default stays in force, and
    nothing is decided by silence.
  - BD-120 (L13945) closing forms:
    - a run;
    - "`UNMEASURED-KILLED` with status `OperationallyBlocked` if no pilot sampler passed BD-402";
    - the no-runner form (G-RUNG-07 `Unavailable`).

    None covers "the operator never confirmed". BD-120 then stays open forever and blocks its descendants BD-142 and
    BD-174.
  - Ancestry: BD-072 is an ancestor of BD-120 through BD-119 (`BD-119` deps `BD-072, BD-030, BD-009`), so BD-120 can
    read BD-072's record.
  - §54.0 rule 7 (L12903–L12907) lists `OperationallyBlocked` among the four unmeasured dispositions that
    `UNMEASURED-KILLED` records. KILL-RUNG-04's consequence (L12443), "SR3 stays a gated campaign lane with no slot
    admitted", is the fail-closed outcome. So the new form loosens nothing.
  - G-RUNG-07 (L12196) runs "Months 2–6". The log's "at G-RUNG-07's date" is replaced by its month-6 end.
- **Disposition:** Accept with correction: the date is stated as G-RUNG-07's month-6 end.
- **Exact edit (plan):**
  - §56.4 BD-120 (L13945):
    - Current: `KILL-RUNG-04 status recorded, as \`UNMEASURED-KILLED\` with status \`OperationallyBlocked\` if no pilot sampler passed BD-402, never as BET-09's measured miss (§56.7 item 5; R4 review).`
    - Replacement: `KILL-RUNG-04 status recorded, as \`UNMEASURED-KILLED\` with status \`OperationallyBlocked\` if no pilot sampler passed BD-402, or if BD-072 recorded the OPEN-RUNG-17 default (production runs withheld) and no confirmation exists by G-RUNG-07's month-6 end, never as BET-09's measured miss (§56.7 item 5; R4 review; beads R2).`
  - §53.1 OPEN-RUNG-17, Default cell (L12645):
    - Current: `while production NVT/NPT density runs (BD-120) and any W7 descriptor are withheld until confirmation (beads R1) |`
    - Replacement: `while production NVT/NPT density runs (BD-120) and any W7 descriptor are withheld until confirmation (beads R1); an item still unconfirmed at G-RUNG-07's month-6 end records KILL-RUNG-04 \`UNMEASURED-KILLED\`, status \`OperationallyBlocked\` (BD-120; beads R2) |`
  - No new ID, no edge.
- **Done-when clause check (for Phase B):**
  - Old clauses:
    1. density only from samplers that passed BD-402;
    2. one RULE 1.1 run on a BD-606 host, retries charged;
    3. density inside the band declared before the run;
    4. timing receipt;
    5. KILL-RUNG-04 status recorded;
    6. `UNMEASURED-KILLED`/`OperationallyBlocked` if no sampler passed BD-402;
    7. never as BET-09's measured miss;
    8. the no-runner form.
  - All eight stay verbatim. One arm is added to clause 6.
- **`br` changes:**
  - BD-120 (`fc-bd-120-h2g`): Done-when section and acceptance item 1 replaced with the new text. The body's step 0 and
    OPEN section (description lines 47, 79–81, 96) drop the "P-A-1" pointer and state the new closing form. Acceptance
    item 10 stays.
  - Notes `beads R2 proposals: R2P-008`.

---

### R2P-009: BD-185 counts rate refusals that BD-089 implements, without BD-089 as an ancestor (edge)
- **Sources:** cc_p2, BD-185, P-C-1.
- **Family:** claude-only.
- **Category:** 2 (another missing dependency).
- **Verification.**
  - BD-185 (L13995; WP-18; deps `BD-088, BD-125`) records "the rate-refusal count on real traffic".
  - §51.1 KILL-GYM-04 (L12426): "PASS if either a flagship observable gains agreement ... OR a rate refusal fires on
    real traffic; `UNMEASURED-KILLED` if MVC-0 holds no ≥ 2-scan-rate raw DSC traces and no rate refusal has fired on
    real traffic by the date".
  - The rate refusal is BD-089's (L13890; WP-18; deps `BD-088`): "G-VV-CGX-08: a cross-rate comparison without a rate
    card refuses `FCHEM-PROT-RATE-EXTRAPOLATION` [303] and PD-51 fails (NS-04's refusal)".
  - Ancestry: BD-089 is not an ancestor of BD-185, and BD-185 is not an ancestor of BD-089. BD-089's row (L13890) is
    above BD-185's (L13995). Both beads are WP-18, so §55.1 is untouched.
  - Without the edge, a zero count can be read before the refusal exists, and KILL-GYM-04's "no rate refusal fires"
    arm then has no live producer.
  - **Projection** (edge plus the §56.1 count): `beads 258 edges 686`, chains unchanged (BD-142 42, BD-180 52), no
    draws-on mismatch, SCC unchanged, `ALL OK`.
- **Disposition:** Accept.
- **Exact edit (plan):**
  - §56.4 BD-185 row (L13995):
    - Current: `| BD-185 | BET-20 realistic-instrument test (KILL-GYM-04) | WP-18 | BD-088, BD-125 |`
    - Replacement: `| BD-185 | BET-20 realistic-instrument test (KILL-GYM-04) | WP-18 | BD-088, BD-125, BD-089 |`
  - §56.1: the edge count and the beads-R2 edge list (combined with R2P-002 and R2P-013; see "Combined projection").
- **`br` changes:**
  - `br dep add fc-bd-185-kj94 fc-bd-089-ysp`.
  - BD-185's body: BD-089 moves from "non-ancestor" to Inputs (its `FCHEM-PROT-RATE-EXTRAPOLATION` refusal and
    PD-51). The "zero count while BD-089 is open read as unmeasured" default is dropped, because the count is read
    only after BD-089 closes.
  - Notes `beads R2 proposals: R2P-009`. No Done-when change.

---

### R2P-010: BD-142's list of "M1 gates outside the wedge rows" omits the gates of its own blockers BD-607, BD-608, BD-609 (and G-SUB-104)
- **Sources:** cc_p2, BD-142, P-C-2.
- **Family:** claude-only.
- **Category:** 6 (register mismatch: an exit recorder against the §50 gate registers).
- **Verification.**
  - BD-142's Done-when (L13998) enumerates "the M1 gates outside the wedge rows recorded from their owning beads,
    without becoming wedge rows":
    - G-CLM-71's M1 arm (BD-451);
    - G-CLM-73 (BD-452, through BD-453 and BD-454);
    - G-ID-04's scope arms (BD-453);
    - G-ID-70 (BD-454);
    - G-DATA-90 (BD-554);
    - G-DATA-92 (BD-556);
    - the worked trace (BD-300);
    - G-ID-90 (b).
  - These M1 gates, owned by its own ancestors, are missing:
    - §50.2 G-GYM-100 (L12249): "Every CI run from M1 (BD-607)";
    - G-GYM-101 (L12250): "Every CI run from M1 (BD-609)";
    - G-CLM-100 (L12253): "M1 (BD-608); the OS arm only after OPEN-OWN-100 chooses strong separation";
    - §50.1 G-SUB-104 (L12149): "M1: write/recovery qualification (BD-084) and nightly reruns per filesystem; restore
      qualification on that path (BD-675, extended by BD-607 and BD-608; R7 review)".
  - §54.3's Acceptance cell (L12984) names none of the four either. It names G-SUB-09's BD-607 legs, and it says
    "BD-675 records store recovery or its deferred disposition (§29.7), outside wedge acceptance".
  - Ancestry: BD-607, BD-608, BD-609, BD-084 and BD-675 are all ancestors of BD-142 (python3). The log names only BD-607
    and BD-608 for G-SUB-104, but its M1 owners also include BD-084 and BD-675.
- **Disposition:** Accept with correction:
  - G-SUB-104 names all four M1 owners, with BD-675's deferred disposition allowed as §54.3 says;
  - §54.3's Acceptance cell gets the same four gates, so the phase register and the exit recorder agree.
- **Exact edit (plan):**
  - §56.4 BD-142 (L13998):
    - Current: `G-DATA-90 (BD-554), G-DATA-92 (BD-556), the worked trace (BD-300; G-GYM-15, §54.15)`
    - Replacement: `G-DATA-90 (BD-554), G-DATA-92 (BD-556), G-GYM-100 (BD-607), G-GYM-101 (BD-609), G-CLM-100 (BD-608; its OS arm deferred until OPEN-OWN-100 chooses strong separation), G-SUB-104's M1 arms (BD-084; restore on BD-675, extended by BD-607 and BD-608, or BD-675's recorded deferral; beads R2), the worked trace (BD-300; G-GYM-15, §54.15)`
  - §54.3 Acceptance cell (L12984):
    - Current: `G-SUB-100 per host class (BD-606, PD-250).`
    - Replacement: `G-SUB-100 per host class (BD-606, PD-250). Runs, coupling, authority and durability: G-GYM-100 (BD-607), G-GYM-101 (BD-609), G-CLM-100 (BD-608; OS arm after OPEN-OWN-100), G-SUB-104's M1 arms (BD-084, BD-675, BD-607, BD-608; beads R2).`
  - No new ID, no edge. `check_beads_dag.py` passes in the combined projection.
- **Done-when clause check:** every old clause stays verbatim. Four gate records are added. Nothing moves.
- **`br` changes:**
  - BD-142 (`fc-bd-142-vjyv`): Done-when section and acceptance item 1 replaced. The blocker table and evidence list
    already cite these records (cc_p2); their "not required by the Done-when" note is dropped. One acceptance item is
    appended for the four gate records.
  - Notes `beads R2 proposals: R2P-010`.

---

### R2P-011: G-RUNG-06's per-slot validity record sealed after outcome access has no typed refusal (BD-117)
- **Sources:** cc_p2, BD-117, Q-A-1.
- **Family:** claude-only.
- **Category:** 3 (a refusal the plan implies with no §29.6 code).
- **Verification.**
  - §12.5 item 2 (L2725–L2727): the permission is earned by meeting the use's registered risk contract "on identical
    eligible specimens, sealed before outcome access: cohort, loss, material effect, ties, censoring, dependence blocks
    and power".
  - BD-117 (L13941) says "a slot without a passing validity record stays Prior" and names `FCHEM-GYM-DESIGN-INELIGIBLE`
    only for "a planted underpowered test".
  - §29.6 GYM (L6416) defines `-DESIGN-INELIGIBLE` as "a pre-analysis or admission design refused before running
    because it is underpowered ... or its outcomes cannot arrive before the registered cut". A late seal is neither.
  - App. K L16959: `FCHEM-CLM-SEAL-AFTER-ACQUISITION` means "Seal postdates acquisition or first blinded-archive access
    (A1)". Outcome access is that first access. The §29.6 CLM authority owners are `fchem-admit` and `fchem-claim`
    (L6411), and G-RUNG-06's owner is "`fchem-claim` + the rung crate" (L12194). BD-050 (`fchem-admit`) is an ancestor
    of BD-117.
  - `FCHEM-GYM-NO-PREANALYSIS` (App. K L17016, "Fixed-n study without a pre-analysis") does not fit: here the record
    exists, but it is sealed too late.
- **Disposition:** Accept with correction. Instead of a new code, map the case to the existing
  `FCHEM-CLM-SEAL-AFTER-ACQUISITION`, whose meaning already covers it (fix preference 2). The slot stays `Prior`.
- **Exact edit (plan):**
  - §12.5 item 2 (L2726):
    - Current: `G-CLM-01's arms) on identical eligible specimens, sealed before outcome access: cohort, loss, material effect,`
    - Replacement: `G-CLM-01's arms) on identical eligible specimens, sealed before outcome access (a record sealed after it refuses \`FCHEM-CLM-SEAL-AFTER-ACQUISITION\` and the slot stays \`Prior\`; beads R2): cohort, loss, material effect,`
    - Phase B reflows the item at about 118 characters.
  - App. K L16959: the location list adds §12.5.
  - No new ID.
- **`br` changes:**
  - BD-117 (`fc-bd-117-r78`): the `[U]` code becomes `FCHEM-CLM-SEAL-AFTER-ACQUISITION` in the unit test, the
    failure table and the OPEN section. One acceptance item is appended: "a validity record sealed after outcome access
    refuses `FCHEM-CLM-SEAL-AFTER-ACQUISITION` and the slot stays Prior (§12.5)".
  - Notes `beads R2 proposals: R2P-011`. No Done-when change.

---

### R2P-012: BD-560's M1 refusal of `FittedParameter` / `LatentStateInference` targets names no code; G-DATA-99 is not staged
- **Sources:** cc_p2, BD-560, Q-B-3.
- **Family:** claude-only.
- **Category:** 3 (a refusal the plan names with no §29.6 code). It also has a category-7 staging seam in §50.1.
- **Verification.**
  - BD-560 (L13963; WP-34; `fchem-vv`): "`FittedParameter` / `LatentStateInference` targets are refused as
    observations at M1 until BD-456's §10.2 `ScoringTarget` lands in M2 (beads R1)". No code is named.
  - §50.1 G-DATA-99 (L12177), owner `fchem-vv`, "Month 2 audit; M1 code (BD-560)", still reads unstaged:
    "`FittedParameter` / `LatentStateInference` scoring follows §10.2 `ScoringTarget`".
  - §29.6 (L6384) and App. K (L17202): `FCHEM-GYM-SCORING-TARGET` is "a latent-property forecast scored directly
    against noisy observations without applying the registered measurement operator or error-corrected rule". At M1 no
    `ScoringTarget` operator is registered, so scoring a latent target as an observation is exactly that failure.
  - BD-456 (L14088), the M2 owner of `ScoringTarget`, is "`fchem-vv`, `fchem-gym` registry". But §29.6's GYM owner list
    (L6416) does not name `fchem-vv` for `-SCORING-TARGET`, so BD-560 (`fchem-vv`) needs that ownership stated.
- **Disposition:** Accept with correction. Use the existing `FCHEM-GYM-SCORING-TARGET` (fix preference 2) rather than
  mint a code, add `fchem-vv` as its co-owner, and stage the G-DATA-99 sentence.
- **Exact edit (plan):**
  - §50.1 G-DATA-99 (L12177):
    - Current: `` `FittedParameter` / `LatentStateInference` scoring follows §10.2 `ScoringTarget` | ``
    - Replacement: `` `FittedParameter` / `LatentStateInference` scoring follows §10.2 `ScoringTarget` from M2 (BD-456); at M1 such targets are refused as observations (`FCHEM-GYM-SCORING-TARGET`; BD-560; beads R2) | ``
  - §56.4 BD-560 (L13963):
    - Current: `targets are refused as observations at M1 until BD-456's §10.2 \`ScoringTarget\` lands in M2 (beads R1)`
    - Replacement: `targets are refused as observations at M1 (\`FCHEM-GYM-SCORING-TARGET\`; beads R2) until BD-456's §10.2 \`ScoringTarget\` lands in M2 (beads R1)`
  - §29.6 GYM owner cell (L6416):
    - Current: `` `fchem-vv` with `fchem-gym` (-COUPLING-UNDECLARED, -SALVAGE-UNREGISTERED, -EXTENSION-GAP, -REPLAY-INCOMPLETE) ``
    - Replacement: `` `fchem-vv` with `fchem-gym` (-COUPLING-UNDECLARED, -SALVAGE-UNREGISTERED, -EXTENSION-GAP, -REPLAY-INCOMPLETE, -SCORING-TARGET; beads R2) ``
  - App. K L17202: the location list adds §34.7 and §50.1.
  - No new ID.
- **Done-when clause check:** BD-560's clauses all stay. The named code is added to the existing refusal clause.
- **`br` changes:**
  - BD-560 (`fc-bd-560-821`): Done-when section and acceptance item 1 replaced. The `[U]` code in the unit test,
    failure row (description line 129) and OPEN line (description line 86) becomes `FCHEM-GYM-SCORING-TARGET`.
  - Notes `beads R2 proposals: R2P-012`.

---

### R2P-013: BD-132's two-Tg refusal needs BD-128's detector, which is not an ancestor (edge; §55.1 WP-33 draws on WP-36)
- **Sources:** cc_p2, BD-132, Q-B-7. The log also offers the edge as an option in its Proposals section.
- **Family:** claude-only.
- **Category:** 2 (another missing dependency).
- **Verification.**
  - BD-132 (L13978; WP-33; deps `BD-089, BD-096, BD-082`): "... from a committed single-Tg seed/synthetic master-curve
    card fixture at M1 (...; two-Tg curves refuse `FCHEM-PROT-TWO-TG`; beads R1)".
  - The two-Tg data check is BD-128's (L13968; WP-36; `fchem-protocol`): "plus negative Prony weight and two-Tg data
    refused" under G-DATA-12 (§36). §29.6 (L6394) lists `-TWO-TG` among the §36 "Analysis-workflow failures".
  - BD-089 (an ancestor) lists `-THROUGH-TG`, `-OUT-OF-BOX`, `-SUPERCOOL-UNMODELLED` and `-TTS-INVALID`, not `-TWO-TG`.
  - Ancestry: BD-128 is not an ancestor of BD-132, and BD-132 is not an ancestor of BD-128. BD-128's row (L13968) is
    above BD-132's (L13978).
  - **Why not reword.** cc_p2's default refuses only a card that declares two Tg events. That narrows "two-Tg curves
    refuse" to declared ones: an undeclared two-Tg curve would pass. The R2 brief treats narrowing as a High.
    Duplicating BD-128's detector inside BD-132 would add a second owner of one check.
  - **Projections:**
    - the edge alone fails "draws-on drift": §55.1 WP-33 (L13499) draws on WP-02, -06, -12, -13, -17, -18, -19, -20,
      -26, -31, -35, not WP-36;
    - with WP-36 added to WP-33's Draws-on cell: `beads 258 edges 686`, chains unchanged, SCC sentence unchanged
      (35 outside WP-04, -15, -16, -21, -39, -41), `ALL OK`.
- **Disposition:** Accept with correction: the edge, plus the §55.1 Draws-on change that the log did not name.
- **Exact edit (plan):**
  - §56.4 BD-132 row (L13978):
    - Current: `| BD-132 | J-B-03 coating DMA stage | WP-33 | BD-089, BD-096, BD-082 |`
    - Replacement: `| BD-132 | J-B-03 coating DMA stage | WP-33 | BD-089, BD-096, BD-082, BD-128 |`
  - §55.1 WP-33, Draws-on cell (L13499):
    - Current: `| WP-02, WP-06, WP-12, WP-13, WP-17, WP-18, WP-19, WP-20, WP-26, WP-31, WP-35 |`
    - Replacement: `| WP-02, WP-06, WP-12, WP-13, WP-17, WP-18, WP-19, WP-20, WP-26, WP-31, WP-35, WP-36 |`
  - §56.1: the count and edge list (combined projection).
- **`br` changes:**
  - `br dep add fc-bd-132-v9pc fc-bd-128-22d`.
  - BD-132's body: BD-128 joins its Inputs (two-Tg detection, G-DATA-12). The two-Tg arm runs a planted two-Tg curve
    through BD-128's check. The declared-only `[U]` default is removed.
  - Notes `beads R2 proposals: R2P-013`. No Done-when change.

---
### R2P-014: BD-501's e2e names a "J-A-03 aging comparison", a stage that does not exist and that no descendant composes
- **Sources:** cc_p3 (parent slice), BD-501, P-BD501-1.
- **Family:** claude-only.
- **Category:** 1 (an `e2e:` stage that is not a stage of any journey composed downstream).
- **Verification.**
  - BD-501 (L14079; WP-19; deps `BD-154, BD-143, BD-505`) ends: `e2e: a J-A-03 aging comparison sealed and replayed with
    JSON-lines allocation and deviation-strategy logs`.
  - §37.4 J-A-03 (L8353) is "Foam body | Cellular scaling, composite k bounds, foam-layer effusivity, Prony comfort at
    skin temperature", and its process stage (L8354) is `J0-rise`. There is no aging stage.
  - J-A-03's composer BD-170 is not a descendant of BD-501 (python3). The aging journeys BD-172 (J-B-05) and BD-187
    (J-A-04) are not descendants either.
  - BD-164 (L14096; deps include BD-501), the G-GYM-10 month-12 battery, already takes "clusters and error terms ...
    from the sealed `ExperimentalUnitHierarchy` (BD-501 ...)". It is the descendant that consumes BD-501's sealed
    output.
- **Disposition:** Accept with correction, by rewording (fix preference 1). The e2e becomes a bead-owned chamber-aging
  fixture (§56.0 rule 3), and the consuming descendant BD-164 is named. Neither an edge nor a new journey stage is
  invented. cc_p3's default already uses this reading.
- **Exact edit (plan):**
  - §56.5 BD-501 (L14079):
    - Current: `e2e: a J-A-03 aging comparison sealed and replayed with JSON-lines allocation and deviation-strategy logs |`
    - Replacement: `e2e: a bead-owned chamber-aging allocation fixture (foam-body coupons under a chamber factor; §56.0 rule 3) sealed and replayed with JSON-lines allocation and deviation-strategy logs, its sealed \`ExperimentalUnitHierarchy\` consumed by BD-164's G-GYM-10 battery (beads R2) |`
- **Done-when clause check:** "sealed", "replayed", "JSON-lines allocation and deviation-strategy logs" all stay. The
  stage changes from a non-existent one to a bead-owned fixture.
- **`br` changes:**
  - BD-501 (`fc-bd-501-s1p3`): Done-when section and acceptance item 1 replaced. The e2e body section drops the J-A-03
    caveat.
  - Notes `beads R2 proposals: R2P-014`. No edge.
  - See R2P-015 for BD-501's Shadow-replay clause.

---

### R2P-015: Shadow Lab replays without an owner: BD-501's planted-world arms "once BD-167 lands", and BD-167's seal ends without BD-156
- **Sources:**
  - cc_p3 (fork A), BD-167 / BD-501, A-P3;
  - the cc_p3 parent's BD-501 cross-reference (merged here).
- **Family:** claude-only.
- **Category:** 2 (another missing dependency: a named replay with no bead that has both inputs).
- **Verification.**
  - BD-501 (L14079) says its planted-world arms are "simulated `fchem-vv` fixtures, replayed on Shadow Lab once BD-167
    lands" and "wired through `ingest.observation` on Shadow Lab once BD-151 and BD-167 land".
  - BD-501 is not an ancestor of BD-167, and BD-167 is not an ancestor of BD-501. No bead's Done-when names this replay.
  - BD-167 (L14100; WP-35; deps `BD-151, BD-165`) runs G-DATA-10 and G-DATA-11 "in fixture mode". §50.1 G-DATA-10
    (L12161) asks "Full Shadow round trip: the kit runs", and the kit's seal and score ends (`predict.seal/list/score`)
    are BD-156's (L14082).
  - BD-156 is not an ancestor of BD-167. BD-104 (M1 fixture-local `PredictionSeal` records) is.
  - BD-180, the M2 exit, has BD-501, BD-167 and BD-156 all as ancestors (python3).
  - **The log's option a** (edges BD-167 → BD-156 and BD-167 → BD-501) needs §55.1 WP-35's Draws on (`WP-03, WP-06,
    WP-18, WP-34, WP-36`) to gain WP-22 and WP-19. Each edge is cross-WP, so routing through the existing common
    descendant is the preferred fix.
- **Disposition:** Accept with correction: the log's option b, applied as follows.
  - BD-167 states its fixture-mode seal ends (BD-104's records).
  - BD-180, the existing descendant of all three, reruns both replays on live inputs.
  - No edge.
- **Exact edit (plan):**
  - §56.5 BD-501 (L14079), two edits:
    - Current: `replayed on Shadow Lab once BD-167 lands)`; Replacement: `replayed on BD-167's Shadow Lab at BD-180; beads R2)`
    - Current: `wired through \`ingest.observation\` on Shadow Lab once BD-151 and BD-167 land;`; Replacement: `wired through \`ingest.observation\` on Shadow Lab at BD-180 (BD-151, BD-167; beads R2);`
  - §56.5 BD-167 (L14100):
    - Current: `G-DATA-10 (every artefact \`SHADOW\`; the verifier refuses ER-V) and G-DATA-11 in fixture mode`
    - Replacement: `G-DATA-10 (every artefact \`SHADOW\`; the verifier refuses ER-V) and G-DATA-11 in fixture mode (seal and score ends on BD-104's fixture-local \`PredictionSeal\` records; rerun on BD-156's live seal chain at BD-180; beads R2)`
  - §56.5 BD-180 (L14136, the end of its Done-when cell):
    - Current: `the §54.4 kill checks recorded; the M3 bead round minted from §56.6 |`
    - Replacement: `the §54.4 kill checks recorded; BD-167's Shadow round trip rerun on BD-156's live seal chain, with BD-501's planted-world arms (run-order drift, chamber design, swapped run) replayed through it (beads R2); the M3 bead round minted from §56.6 |`
- **Done-when clause check:**
  - BD-501: every planted-world arm, figure and code stays. Only the replay's owner moves, to BD-180, quoted above.
  - BD-167: every clause stays.
  - BD-180: one clause is added, and the rest stays verbatim.
  - The descendant check (python3): BD-180 has BD-501, BD-167, BD-156 and BD-151 as ancestors.
- **`br` changes:**
  - BD-501 (`fc-bd-501-s1p3`), BD-167 (`fc-bd-167-w62m`) and BD-180 (`fc-bd-180-i327`): Done-when sections and acceptance items 1
    replaced.
  - BD-180 gets one appended acceptance item for the replay.
  - Notes `beads R2 proposals: R2P-015`.

---

### R2P-016: BD-506's e2e is "the J-B-05 discrimination step", but the J-B-05 journey bead BD-172 does not descend from it (edge)
- **Sources:** cc_p3 (fork A), BD-506, A-P1.
- **Family:** claude-only.
- **Category:** 1 (an `e2e:` stage whose composing journey bead is not a descendant).
- **Verification.**
  - BD-506 (L14094; WP-20; deps `BD-147, BD-502, BD-503`) ends: `e2e: the J-B-05 discrimination step logs structural
    classes, confusion graph, incremental information and best next action in JSON-lines`.
  - §37.4 J-B-05 (L8359): "Three state variables; MechanismDiscrimination; durability forecast objects | M2–M5".
  - BD-172 (L14113; WP-33; deps `BD-147, BD-131, BD-190, BD-191, BD-352, BD-354, BD-504, BD-403, BD-404`) composes
    J-B-05, with "... PROT-AGE-60 plan rerunning their J-B-05 e2e checks inside the stage (§56.0 rule 3)". It does not
    name the discrimination step, and BD-506 is not its ancestor (python3).
  - §56.0 rule 3: "The journey bead that composes the stage reruns the same check inside the journey".
  - §55.1 WP-33 already draws on WP-20 (L13499). BD-506's row (L14094) is above BD-172's (L14113).
  - **Projection** (edge plus count): `beads 258 edges 686`, chains unchanged, no draws-on mismatch, SCC unchanged,
    `ALL OK`.
  - The log's option b (rerun after M2) would leave an M2 e2e with no composer in any minted phase. Option a meets
    rule 3 inside M2.
- **Disposition:** Accept (the log's option a).
- **Exact edit (plan):**
  - §56.5 BD-172 row, Depends-on cell (L14113):
    - Current: `| BD-147, BD-131, BD-190, BD-191, BD-352, BD-354, BD-504, BD-403, BD-404 |`
    - Replacement: `| BD-147, BD-131, BD-190, BD-191, BD-352, BD-354, BD-504, BD-403, BD-404, BD-506 |`
  - BD-172 Done-when (L14113):
    - Current: `PROT-AGE-60 plan rerunning their J-B-05 e2e checks inside the stage (§56.0 rule 3)`
    - Replacement: `PROT-AGE-60 plan rerunning their J-B-05 e2e checks inside the stage (§56.0 rule 3), and BD-506's J-B-05 discrimination step rerun inside it (beads R2)`
  - §56.1: the count and edge list (combined projection).
- **Done-when clause check:** BD-172 keeps every clause, including its shelved-input forms. One rerun clause is added,
  and its bead (BD-506) becomes an ancestor through the new edge.
- **`br` changes:**
  - `br dep add fc-bd-172-ecl2 fc-bd-506-g88i` (ids from `bead_map.tsv`).
  - BD-172: Done-when section and acceptance item 1 replaced. The e2e section gains the rerun.
  - BD-506: the body's "BD-172 not a descendant" flag is removed.
  - Notes `beads R2 proposals: R2P-016`.

---

### R2P-017: §56.5's open check "whether BD-165 needs BD-145": it does (keep the edge)
- **Sources:** cc_p3 (fork A), BD-165, A-P2.
- **Family:** claude-only.
- **Category:** 7 (an open plan sentence that a polishing round must resolve; §56.5).
- **Verification.**
  - §56.5 (L14034–L14035): "The polishing round checks whether BD-165 needs BD-145 and, if not, drops that edge so
    WLF/TTS (NS-03) survives the widest freeze too."
  - BD-165 (L14098; WP-36; deps `BD-128, BD-145`) includes "CG3-05 relations".
  - §48.6 CG3-05 (L11568) owners: "`fchem-protocol` (TTS card boundary, M1); worker over `TemperatureShift` (M1);
    `fchem-rung-meso` (M2; beads R1)". BD-165 is M2, so its CG3-05 clause includes the `fchem-rung-meso` arm, and
    `fchem-rung-meso` is BD-145's crate (L14065).
  - **Projection of the log's option a** (drop BD-165 → BD-145; count 684): `FAIL D-003 closure listed in §56.5 differs
    from the computed closure`, every one of the 75 branch projections fails, and draws-on drifts (WP-36 loses WP-13).
    Option a would also need the §56.5 D-003 closure list, every branch form and §55.1 rewritten, and the meso arm
    moved into BD-145's Done-when. That is a much larger change than the question warrants.
- **Disposition:** Accept with correction (the log's option b): keep the edge and close the open sentence.
- **Exact edit (plan):**
  - §56.5 (L14034–L14035):
    - Current: `The polishing round checks whether BD-165 needs BD-145 and, if not,` / `drops that edge so WLF/TTS (NS-03) survives the widest freeze too.`
    - Replacement: `BD-165 keeps its edge to BD-145 for CG3-05's \`fchem-rung-meso\` arm (§48.6), so under the widest freeze WLF/TTS (NS-03) waits with \`fchem-rung-meso\` (checked, beads R2).`
    - Phase B edits it as one exact-string replacement across the line break.
  - No edge change.
- **`br` changes:**
  - BD-165 (`fc-bd-165-gulq`): the body states the single reason it depends on BD-145 (CG3-05's meso arm), and drops the
    "polishing round checks" open item.
  - Notes `beads R2 proposals: R2P-017`. No Done-when change.

---

### R2P-018: BD-188's drift control runs "at the frozen timestep" that only its descendant BD-189 freezes
- **Sources:** cc_p3 (fork B), BD-188, P-B1.
- **Family:** claude-only.
- **Category:** 1 (an input provider, `g-rung-15.toml`, that is not an ancestor: BD-189 depends on BD-188).
- **Verification.**
  - BD-188 (L14115; WP-15; deps `BD-119`): "PD-28 (a planted Newton's-third-law violation) fails and the energy-drift
    control passes at the frozen timestep without bond constraints (or with declared constraints if added to
    `g-rung-15.toml`; beads R1)".
  - BD-189 (L14116; deps `BD-188, BD-606`): "Before any timed run, `probes/w7-md-pilot/g-rung-15.toml` freezes the
    §17.7 workload: a named ~30,000-atom all-atom system, timestep, bonded and long-range terms, ...".
  - So BD-188 cannot close on evidence that cites a file its descendant freezes.
- **Disposition:** Accept with correction. BD-188 tests at the timestep declared in the probe configuration, and
  BD-189's freeze is bound to that tested value. A different frozen value reruns the drift control first. No edge is
  added, and nothing is loosened: the drift control still gates every timed run.
- **Exact edit (plan):**
  - §56.5 BD-188 (L14115):
    - Current: `the energy-drift control passes at the frozen timestep without bond constraints (or with declared constraints if added to \`g-rung-15.toml\`; beads R1)`
    - Replacement: `the energy-drift control passes at the timestep declared in the probe configuration without bond constraints (or with declared constraints; beads R1), the values BD-189's \`g-rung-15.toml\` freezes (beads R2)`
  - §56.5 BD-189 (L14116):
    - Current: `freezes the §17.7 workload: a named ~30,000-atom all-atom system, timestep, bonded and long-range terms,`
    - Replacement: `freezes the §17.7 workload: a named ~30,000-atom all-atom system, timestep (with any constraint set; equal to those BD-188's energy-drift control passed at, else that control reruns at the frozen values before any timed run; beads R2), bonded and long-range terms,`
- **Done-when clause check:**
  - BD-188: PD-28; the drift control; "without bond constraints"; the declared-constraint option. All four stay.
  - BD-189: every clause stays, and one binding clause is added. BD-189 descends from BD-188, so "BD-188's control" is
    an ancestor's output.
- **`br` changes:**
  - BD-188 and BD-189: Done-when sections and acceptance items 1 replaced. The `[U]` reading in both bodies becomes
    the plan text.
  - Notes `beads R2 proposals: R2P-018`. No edge.

---

### R2P-019: G-GYM-09's DUR4 refusal of retrospective cohorts lacking §9.6 design names no code (BD-157)
- **Sources:** cc_p3 (parent slice), BD-157, Q-P3.
- **Family:** claude-only.
- **Category:** 3 (a refusal the plan names with no §29.6 code).
- **Verification.**
  - §50.2 G-GYM-09 (L12214) and §27.3 (L5822): "retrospective cohorts lacking §9.6 design refuse DUR4". No code is
    named.
  - §9.6 DUR4 design (L1905–L1908): before acquisition the packet freezes "the enrollment roster ...", and "Every
    enrolled unit stays in the denominator". A cohort with no §9.6 enrollment and ascertainment design has no enrolled
    unit that counts.
  - App. K L16978: `FCHEM-DUR-INSUFFICIENT-UNITS`, "Too few units for the durability rung claimed" (§7.6, §29.6). Its
    §29.6 owners are `fchem-claim` and `fchem-durability` (L6414).
- **Disposition:** Accept with correction: name the existing `FCHEM-DUR-INSUFFICIENT-UNITS` (fix preference 2), with
  the missing §9.6 element named in the refusal, as cc_p3's default does.
- **Exact edit (plan):**
  - §50.2 G-GYM-09 (L12214):
    - Current: `and retrospective cohorts lacking §9.6 design refuse DUR4.`
    - Replacement: `and retrospective cohorts lacking §9.6 design refuse DUR4 (\`FCHEM-DUR-INSUFFICIENT-UNITS\`, naming the missing §9.6 element: no unit outside a §9.6 enrollment roster counts; beads R2).`
  - App. K L16978: the location list adds §50.2.
  - No new ID.
- **`br` changes:**
  - BD-157 (`fc-bd-157-zgfm`): the default becomes the plan text (`[U]` removed).
  - Notes `beads R2 proposals: R2P-019`. No Done-when change.

---

### R2P-020: NULL-R's "registered cost" has no owner or OPEN item (BD-154, BD-155)
- **Sources:** cc_p3 (parent slice), BD-154 / BD-155, Q-P4.
- **Family:** claude-only.
- **Category:** 6 (owner mismatch, as raised).
- **Verification.** §25.5 (L5225) already gives the form for the case where no cost is registered: "comparison with
  NULL-R uses the registered cost, and without one NULL-R's deferrals are reported descriptively". §37.4 J-B-04
  (L8358), BD-154 (L14078) and §54.4 (L13241) compare NULL-R "only under §25.5's registered costs". With no cost
  registered, the plan claims no decision-loss win, and G-GYM-12 (L12245) tests only the exclusion rule. So the plan
  is complete and fail-closed without an owner. A production cost, if wanted, is a new design input, not a defect.
- **Disposition:** Reject. There is no plan defect: §25.5 L5225 states the no-cost form, and cc_p3's default matches
  it.
- **Exact edit (plan):** none.
- **`br` changes:** none. BD-154 and BD-155 keep their default, which is the plan's text, and drop any `[U]` on it.

---

### R2P-021: OPEN-OWN-10's polyol-family default reads three ways across the plan
- **Sources:** cc_p3 (fork A), BD-166, A-Q1.
- **Family:** claude-only.
- **Category:** 6 (register mismatch).
- **Verification** (python3 grep across the plan):
  - §39.13 OPEN items for J-B (L9302): "Ester, ether and polycarbonate as separate families";
  - §26.5 (L5587): "polyol backbone class (ester, ether, carbonate as separate families; OPEN-OWN-10 default)";
  - §53.2 OPEN-OWN-10 (L12751): "Ester and ether as separate families; all PCM chains carried";
  - §54.3 (L12988): "-10 (ester and ether as separate families; all PCM chains carried)";
  - §54.13 (L13215): "Ester and ether as separate families; all PCM chains";
  - the §11.2 table (L2424): "ester and ether as separate families".

  §28A A09 (L6197) allows "polyol families only once OPEN-OWN-10 rules cross-family pooling admissible". The
  fail-closed default is therefore that no polyol family pools with another, so carbonate (polycarbonate) is a separate
  family too. The two-family wording would leave a polycarbonate polyol's pooling unstated.
- **Disposition:** Accept with correction. The owner-packet default and its three restatements take §39's three-family
  wording. This is not a new ruling: it makes the A09 "no cross-family pooling" default explicit.
- **Exact edit (plan):**
  - §53.2 (L12751): `Ester and ether as separate families; all PCM chains carried` → `Ester, ether and polycarbonate as separate families (no cross-family pooling, §28A A09; beads R2); all PCM chains carried`.
  - §54.3 (L12988): `-10 (ester and ether as separate families; all PCM chains carried)` → `-10 (ester, ether and polycarbonate as separate families; all PCM chains carried)`.
  - §54.13 (L13215): `Ester and ether as separate families; all PCM chains` → `Ester, ether and polycarbonate as separate families; all PCM chains`.
  - §11.2 (L2424): `ester and ether as separate families` → `ester, ether and polycarbonate as separate families`.
  - App. K's OPEN-OWN-10 row (L16345) is unchanged.
- **`br` changes:**
  - BD-139 (the OPEN-OWN-10 recorder) and BD-166: check that the stated default lists all three families.
  - Notes `beads R2 proposals: R2P-021` where edited. No Done-when change.

---

### R2P-022: stale acceptance items in cc_p3's partition (BD-149, BD-151, BD-175, BD-310)
- **Sources:** cc_p3, Q-P1 (BD-149), Q-P2 (BD-151), Q-B1 (BD-175), Q-B2 (BD-310).
- **Family:** claude-only.
- **Category:** 7 (stale acceptance items).
- **Verification.** Lists were read from `.beads/issues.jsonl`; BD-175 and BD-310 were also read with `br show --json`.

  | Bead (br id) | Stale item | Current plan text | Appended item | Finding |
  |---|---|---|---|---|
  | BD-149 (`fc-bd-149-jn56`) | 6: M0 `FCHEM-IO-*` codes "migrate from molgraph and polymer unchanged" | Done-when L14070: they stay in "molgraph and polymer unchanged and are re-exported by `fchem-io` (acyclic, §44.2; beads R1, Phase C)" | 9 | Stale and contradicts item 1. |
  | BD-151 (`fc-bd-151-s309`) | 3: A3–A8 forgeries incl. "synthetic/Shadow/RunReceipt/LatentStateInference chain" | §7.2 A8 (R4 review): refuses chains rooted in a RunReceipt, virtual specimen or Shadow world, or carrying a ConstitutiveFit/LatentStateInference/ForwardPrediction step; an authenticated-root chain with an extraction receipt is not refused | 7 | Loose (it reads broader than A8). Item 7 is exact. |
  | BD-175 (`fc-bd-175-zoev`) | 4: "every unentered lane recorded CAP-QUEUED" | Done-when L14118: `CAP-QUEUED` only when held back by the cap; entry-gate-blocked or unfunded lanes are `design (unfunded/gated)` (G-PORT-101; beads R1) | **9** (the log says 11; the list has 10 items, and item 9 is the superseding one) | Stale. Item 9 is right, and it names item 4 correctly. |
  | BD-310 (`fc-bd-310-v5sh`) | 5: "Every capped lane not entered recorded `CAP-QUEUED`" | its Done-when, the same split (G-PORT-101; beads R1) | 9 | Stale. |

- **Disposition:** Accept: the same remedy as R2P-004 and R2P-007.
- **Exact edit (plan):** none.
- **`br` changes:**
  - Phase B writes the whole list for each bead: the stale item is replaced in place with the appended item's operative
    text, and the appended item is dropped.
  - BD-151: item 3's list keeps its other forgeries (missing raw digest, vvreg cap, missing uncertainty, policy
    mismatch); only the A8 element takes item 7's exact rule.
  - The clause survival check is logged.
  - Notes `beads R2 proposals: R2P-022`.

---
## Combined projection (all accepted plan edits together)

All 35 exact plan edits of the accepted entries were applied in register order to one scratch copy
(`combined.py`, scratchpad; the live plan was not touched). Every "Current" string occurs exactly once in the live
plan. The four edges are counted once in §56.1. This text supersedes the single-edge count in R2P-002:
- `M2 outline: 74) and 685 dependency edges. The` becomes `M2 outline: 74) and 689 dependency edges. The`;
- `and Phase C added BD-108 → BD-103 (beads R1, Phase C). At R3 it` becomes `and Phase C added BD-108 → BD-103 (beads
  R1, Phase C); beads R2 added four edges (BD-132 → BD-128, BD-172 → BD-506, BD-185 → BD-089, BD-553 → BD-018; beads
  R2). At R3 it`;
- the §56.1 FACT header (L13580–L13581) adds "and after beads R2 proposals".

Results on the projected copy:
- `check_beads_dag.py`:
  - `beads 258 edges 689`;
  - no duplicate or not-earlier dependencies;
  - every bead reaches its phase exit and BD-180;
  - chain lengths unchanged (BD-016 7, BD-075 27, BD-142 42, BD-180 52), so the §56.1 chain sentence stands;
  - no draws-on mismatch, given R2P-013's WP-33 change;
  - SCC sentence unchanged (35 outside WP-04, -15, -16, -21, -39, -41);
  - all 75 branch projections and every negative control pass;
  - `ALL OK`, exit 0.
- `check_plan_ids.py`:
  - `cycles=0`, `topo_order_violations=0`;
  - the same 21 known provenance findings as the baseline (none new, none gone).

**`br` edges for Phase B** (ids from `docs/delivery/bead_map.tsv`):
- `br dep add fc-bd-553-bmg fc-bd-018-wo7` (R2P-002);
- `br dep add fc-bd-185-kj94 fc-bd-089-ysp` (R2P-009);
- `br dep add fc-bd-132-v9pc fc-bd-128-22d` (R2P-013);
- `br dep add fc-bd-172-ecl2 fc-bd-506-g88i` (R2P-016).

`import_beads.py verify` must then report 689 edges.

**New IDs minted:** none. Every fix reuses an existing code, gate, planted defect or OPEN item:
- `FCHEM-CLM-SEAL-AFTER-ACQUISITION`, `FCHEM-GYM-SCORING-TARGET`, `FCHEM-DUR-INSUFFICIENT-UNITS`;
- the canonical codes behind `FCHEM-REF-303` and `-104`.

Block 900–949 and PD-580…619 stay unused.

## Merges and items not registered
- **Merged inline** (listed in each entry's Sources):
  - agy_p1 Q1 into R2P-002;
  - cc_p1 Q-2 into R2P-006;
  - cc_p2's optional BD-132 → BD-128 edge (Proposals section) into R2P-013, its Q-B-7;
  - cc_p3's parent-slice BD-501 cross-reference into R2P-015.
- **Split by family on purpose.** The stale-acceptance-item question was raised by both families (agy_p1 Q2; cc_p1
  Q-1, cc_p2 and cc_p3). Each entry covers different beads, so each is filed by its own source family: R2P-004
  (gemini-only), R2P-007 and R2P-022 (claude-only). Every row therefore gets a cross-family check.
- **Log errors corrected in the entries:**
  - agy_p1 cites R1P-077 as the BD-600 → BD-018 precedent; it is R1P-006 (R2P-002);
  - agy_p1's appended items in BD-450 and BD-601 name the wrong stale items (R2P-004, High);
  - cc_p1's "campaign account" is not a plan term (R2P-006);
  - cc_p3 calls BD-175's superseding item "11"; it is item 9 (R2P-022).
- **Not registered.** Per the brief, only the Proposals and Questions sections are sources. Bead-log lines that left a
  local `[U]` with a fail-closed default and raised no proposal or question are out of scope here. Examples: the
  cc_p1 BD-077, BD-095, BD-097 and BD-098 lines, and the cc_p2 BD-139 and BD-141 lines. The next polishing round sees
  them in the bead bodies.

## Summary table (by category and disposition)

| Category | Accept | Accept with correction | Merge into R2P-xxx | Reject | OPEN | Total |
|---|---:|---:|---:|---:|---:|---:|
| **1** (`e2e:` stage or input provider not an ancestor) | 1 | 2 | 0 | 0 | 0 | **3** |
| **2** (another missing dependency) | 1 | 3 | 0 | 0 | 0 | **4** |
| **3** (refusal with no §29.6 code) | 0 | 3 | 0 | 0 | 0 | **3** |
| **4** (gate with no planted defect) | 0 | 0 | 0 | 0 | 0 | **0** |
| **5** (code bead with no `e2e:` stage) | 0 | 0 | 0 | 0 | 0 | **0** |
| **6** (owner or register mismatch) | 0 | 4 | 0 | 1 | 0 | **5** |
| **7** (wording, seams, stale acceptance items) | 2 | 5 | 0 | 0 | 0 | **7** |
| **Total** | **4** | **17** | **0** | **1** | **0** | **22** |

Duplicates were merged inline (above), not given stub IDs, so the Merge column is 0. The one rejection is R2P-020
(NULL-R's registered cost): §25.5 L5225 already states the no-cost form.

| Entry | Family | Category | Disposition |
|---|---|---:|---|
| R2P-001 | gemini-only | 6 | Accept with correction |
| R2P-002 | gemini-only | 2 | Accept with correction |
| R2P-003 | gemini-only | 7 | Accept with correction |
| R2P-004 | gemini-only | 7 | Accept with correction (High in BD-450, BD-601) |
| R2P-005 | claude-only | 6 | Accept with correction |
| R2P-006 | claude-only | 7 | Accept with correction |
| R2P-007 | claude-only | 7 | Accept |
| R2P-008 | claude-only | 7 | Accept with correction |
| R2P-009 | claude-only | 2 | Accept |
| R2P-010 | claude-only | 6 | Accept with correction |
| R2P-011 | claude-only | 3 | Accept with correction |
| R2P-012 | claude-only | 3 | Accept with correction |
| R2P-013 | claude-only | 2 | Accept with correction |
| R2P-014 | claude-only | 1 | Accept with correction |
| R2P-015 | claude-only | 2 | Accept with correction |
| R2P-016 | claude-only | 1 | Accept |
| R2P-017 | claude-only | 7 | Accept with correction |
| R2P-018 | claude-only | 1 | Accept with correction |
| R2P-019 | claude-only | 3 | Accept with correction |
| R2P-020 | claude-only | 6 | Reject |
| R2P-021 | claude-only | 6 | Accept with correction |
| R2P-022 | claude-only | 7 | Accept |

### By family
| Family | Count | Entries | Cross-family status |
|---|---:|---|---|
| `gemini-only` | 4 | R2P-001…R2P-004 | Verified here by Claude (cc_r2a): cross-family done |
| `claude-only` | 18 | R2P-005…R2P-022 | Queued for a Gemini or Codex verifier |
| `both` | 0 | — | — |
| **Total** | **22** | | |

PASS R2P REGISTER DONE
