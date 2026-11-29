# Round-1 Bead Proposals Register (`R1_PROPOSALS.md`)

**Phase:** A — Consolidation and verification of round-1 bead proposals (read-only on the plan and `br`).  
**Consolidator:** Gemini (cross-family verifier for all Claude-found proposals; entries whose only sources are Gemini logs are marked `family: gemini-only` for Phase C Claude verification).  
**Plan baseline:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (frozen PLAN_R7, v0.9, 17,114 lines, 258 beads, 674 edges).  
**Sources:** `ROUND_1_cc_b1.md`, `ROUND_1_cc_b2.md`, `ROUND_1_cc_b3.md`, `ROUND_1_cc_b2t.md` (partial; bead bodies read via `br show`), `ROUND_1_cc_b3t.md` (partial; bead bodies read via `br show`) [Claude]; `ROUND_1_agy_b1.md`, `ROUND_1_agy_b2.md` [Gemini].  
**ID blocks reserved for Phase B (provenance `(beads R1)`):** `750–799` (OPEN/other IDs) and `PD-540…579` (planted defects).

## Categories (per `R1_PROPOSALS_BRIEF.md`)
1. `e2e:` stage or input provider that is not an ancestor of the bead
2. Another missing dependency
3. Refusal named by the plan with no §29.6 code
4. Gate with no planted defect (§56.0 rule 4 "both directions live")
5. Code bead with no `e2e:` stage (§56.0 rule 3)
6. Owner or register mismatch
7. Wording (including phase-timing seams, ambiguities, contradictions and unstated fixtures/paths)

---

## Register entries

### R1P-001 — `BD-003` import script already committed before `BD-003` starts
- **Sources:** `cc_b1`, `BD-003`, `QUESTION BD-003`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording)
- **Verification:** `BD-003` (§56.2 L13664) reads: `"the §56.7 import script and exported graph in the first commit, the script runs the §56.1 branch-projection check before import (§56.7 item 5)"`, and §56.7 item 1 (L14135) reads: `"its script and the exported graph are committed in BD-003's first commit."` Checking `git log -n 5 --oneline -- docs/delivery/` confirms commit `398636f` (`Import PLAN_R7's §56 beads into br: 258 issues, 674 blocks edges, verified`) and `238be28` already committed `docs/delivery/import_beads.py`, `bead_map.tsv` and `beads_graph.json` prior to `BD-003` execution.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.2 `BD-003` (L13664):
    - Current: `the §56.7 import script and exported graph in the first commit, the script runs the §56.1 branch-projection check before import (§56.7 item 5).`
    - Replacement: `the §56.7 import script and exported graph present from the first commit (verified at their committed hashes if already on \`main\`, e.g. \`398636f\`, and re-verified with \`import_beads.py verify\`), the script runs the §56.1 branch-projection check before import (§56.7 item 5; beads R1).`
  - §56.7 item 1 (L14135):
    - Current: `its script and the exported graph are committed in BD-003's first commit.`
    - Replacement: `its script and the exported graph are committed in (or already present on \`main\` and verified at their hashes by) BD-003's first commit (beads R1).`
- **`br` changes:** `BD-003` (`fc-bd-003-1sz`): update `## Done when (plan text, verbatim)`, acceptance item 1, and the import-script item in `## Design` / `## Evidence required to close`. No edge change.

---

### R1P-002 — Appendix F omits `Priority`, `Needed`, and `Fallback` table cells for `UA-26`, `UA-27`, `UA-28`
- **Sources:** `cc_b1`, `BD-012`, `QUESTION BD-012`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner or register mismatch)
- **Verification:** `BD-012` (§56.2 L13673) requires `"File every ask Appendix F needs by M2 or at RECONV, plus UA-16: UA-01…06, -09…17, -19, -22…24, -26…28 (UA-07 and UA-08 in BD-011) | ... | UA ledger rows with priority, needed-by, fallback and filing date per Appendix F"`. In Appendix F, however, L14949–L14982 ends at `UA-100`, while `UA-26`…`UA-28` appear only as a prose note at L14984–L14986: `"§32 adds three provisional rows: **UA-26** a machine-readable licence field in pack manifests (fallback \`licence-map.toml\`), **UA-27** coordination of flexible-foam acquisition with frankensim-7sga6.4.11 (C027, C028; MOR R012), **UA-28** acceptance of \`fchem-\`-prefixed packs in a namespaced directory (OPEN-DATA-06)."` None carries `Owner repo`, `Priority`, or `Needed`, and `UA-27` carries no `Fallback`. Cross-check with §32.6–§32.10 (L7278, L7339–L7341) and §53.1 (L12576 `OPEN-DATA-91`, L12627 `OPEN-DATA-06`) confirms all three target `frankensim` / `fs-matdb` with local fallbacks active by M1 (`UA-26`, `UA-28`) or M2 (`UA-27`, MVC-1 foam acquisition).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - Appendix F table (insert directly after `UA-25` at L14974, and remove the duplicate prose sentence at L14984–L14986):
    - Current (L14974):
      `| UA-25 | frankensim | A resolvable committed \`Cargo.lock\` | B1 UA-11 | low | — | Moot for git-rev consumers (C005, C057) |`
    - Replacement:
      `| UA-25 | frankensim | A resolvable committed \`Cargo.lock\` | B1 UA-11 | low | — | Moot for git-rev consumers (C005, C057) |`
      `| UA-26 | fs-matdb | Machine-readable SPDX or \`LicenseRef-*\` id and tier field in pack manifests (§32.6; OPEN-DATA-91; beads R1) | §32.6 | P2 | M1 | \`licence-map.toml\` (§33.3); mandatory \`RightsRecord\` extension (§33.7) |`
      `| UA-27 | frankensim | Coordinate flexible-PU-foam acquisition with \`frankensim-7sga6.4.11\` to avoid duplication (§32.7; C027, C028; MOR R012; beads R1) | §32.7 | P2 | M2 | Local MVC-1 flexible-foam acquisition cross-checked against \`frankensim-7sga6.4.11\` |`
      `| UA-28 | frankensim | Accept \`fchem-\`-prefixed packs in a namespaced \`fchem-v1/\` directory (§32.7, §32.10; OPEN-DATA-06; beads R1) | §32.7 | P2 | M1 | Local sealed chemdb only; no upstream staging PRs, eligibility computed only |`
    - Current (L14984–L14986):
      `§32 adds three provisional rows: **UA-26** a machine-readable licence field in pack manifests (fallback`
      `` `licence-map.toml`), **UA-27** coordination of flexible-foam acquisition with frankensim-7sga6.4.11 (C027, C028; MOR ``
      `` R012), **UA-28** acceptance of `fchem-`-prefixed packs in a namespaced directory (OPEN-DATA-06). ``
    - Replacement: `(removed — promoted into the Appendix F table above; beads R1)`
- **`br` changes:** `BD-012` (`fc-bd-012-k8t`): update `## Design` / `## OPEN items and defaults in force` to cite the now-explicit Appendix F rows for `UA-26`…`UA-28` (no Done-when change; no edge change).

---

### R1P-003 — §37.2 `INV-WEDGE-04` names `xtask check-maturity` as enforcer, but `BD-024` checks notation only
- **Sources:** `cc_b1`, `BD-024`, `P-cc-1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner or register mismatch)
- **Verification:** §37.2 (L8263) reads: `| INV-WEDGE-04 | An exit cites fresh receipts only, each with a matching \`spec_hash\`. A receipt is fresh when it binds the exact candidate revision, or carries a complete execution-input digest that matches the candidate's under §49.3 rule 2; committing or publishing the receipt itself does not stale it (R2 review). | xtask \`check-maturity\` |`. Meanwhile `BD-024` (§56.3 L13694) reads: `` `capability-maturity.json` uses L1–L5 verbatim; "L3-RANK", "L4-COUPON" and an M-phase written as a month fail (DR-X2-10; ADR-017) ``, and §47.5 (L11125) reads: `` | `check-maturity` | `capability-maturity.json` L1–L5, verbatim levels | DR-X2-10 | ``. Receipt freshness is enforced at the exit records (`BD-075`, `BD-142`, `BD-180`) and by `fchem doctor` (`BD-111`), not by `BD-024` (which precedes receipt schemas in `BD-018` and `BD-064`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §37.2 `INV-WEDGE-04` row (L8263):
    - Current: `| xtask \`check-maturity\` |`
    - Replacement: `| Exit-record checks (BD-075, BD-142, BD-180) and \`fchem doctor\` (BD-111); \`xtask check-maturity\` (BD-024) checks L1–L5 and M-phase notation (beads R1) |`
- **`br` changes:** `BD-024` (`fc-bd-024-5ew`): remove `[U]`/proposal caveat in `## Design` noting the mismatch. No Done-when change; no edge change.

---

### R1P-004 — `G-SUB-11` allows `xtask/oracle-*`, which exists nowhere else and conflicts with `BD-026`
- **Sources:** `cc_b1`, `BD-026`, `P-cc-2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner or register mismatch)
- **Verification:** §50.1 `G-SUB-11` (L12064) reads: `"Zero runtime or build-script FFI or process links to external chemistry or ML tools outside \`tests/oracles/\` and \`xtask/oracle-*\` (INV-VV-03)"`. `BD-026` (§56.3 L13696) reads: `"an FFI or process link to an external chemistry tool outside \`tests/oracles/\` fails, and so does a planted process call to a tool the registry does not declare (G-SUB-10, G-SUB-11)"`. Grep across all 17,114 lines confirms `xtask/oracle` appears solely on L12064, and `INV-VV-03` (L11426) bars linking an oracle into any runtime path. Dropping `and \`xtask/oracle-*\`` is the fail-closed, smallest fix.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §50.1 `G-SUB-11` row (L12064):
    - Current: `` Zero runtime or build-script FFI or process links to external chemistry or ML tools outside `tests/oracles/` and `xtask/oracle-*` (INV-VV-03) ``
    - Replacement: `` Zero runtime or build-script FFI or process links to external chemistry or ML tools outside `tests/oracles/` (INV-VV-03; beads R1) ``
- **`br` changes:** `BD-026` (`fc-bd-026-aly`): remove mismatch note in `## OPEN items and defaults in force`. No Done-when change; no edge change.

---

### R1P-005 — `BD-600` e2e asks for the M0 exit record, produced by descendant `BD-075`
- **Sources:** `cc_b1`, `BD-600`, `P31-1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 1 (`e2e:` stage or input provider not an ancestor)
- **Verification:** `BD-600` (§56.3 L13699) reads: `"e2e: the M0 exit record rendered from the spec, logged."` The M0 exit record (`G-WEDGE-00`) is produced by `BD-075` (L13788), which is a descendant (`BD-600 → BD-601 → BD-075`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.3 `BD-600` (L13699):
    - Current: `e2e: the M0 exit record rendered from the spec, logged.`
    - Replacement: `e2e: the M0 exit record form rendered from the spec with the dispositions recorded at the closing revision (gates without a record \`Pending\`), logged (beads R1).`
- **`br` changes:** `BD-600` (`fc-bd-600-898`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-006 — `BD-600` writes §56.0 JSON-lines logs without `BD-018` as an ancestor
- **Sources:** `cc_b1`, `BD-600`, `P31-2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency)
- **Verification:** `BD-600` (§56.3 L13699) has `WP-27`, `Depends on: BD-017, BD-016`. Python ancestor check confirms `BD-018` (`data/journeys/` layout and §56.0 JSON-lines log schema, L13504) is NOT an ancestor of `BD-600` (while it IS an ancestor of every other M0 code bead). `BD-018` (L13688, WP-31) sits above `BD-600` (L13699, WP-27); WP-27 already draws on WP-31 in §55.1 (L13429: `WP-23, WP-31`), so adding `BD-600 → BD-018` creates no cycle, causes zero §55.1 draws-on drift, and does not change any longest chain length (depth of `BD-600` moves from 9 to 10; `BD-075` chain stays 27). `BD-027` is rightly kept out because `BD-600`'s tests use fixture ISA manifests.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.3 `BD-600` (L13699):
    - Current: `| BD-600 | The typed plan specification, \`xtask plan check\` and \`xtask plan render\` (§56.7 item 6; ADR-113, ADR-117; R3X review, AR17, AR22) | WP-27 | BD-017, BD-016 |`
    - Replacement: `| BD-600 | The typed plan specification, \`xtask plan check\` and \`xtask plan render\` (§56.7 item 6; ADR-113, ADR-117; R3X review, AR17, AR22) | WP-27 | BD-017, BD-016, BD-018 |`
  - §56.1 (L13517): update total edge count (batched with all accepted edges in Phase B).
- **`br` changes:** `br dep add fc-bd-600-898 fc-bd-018-wo7`; update `## Inputs from dependencies` in `BD-600` (`fc-bd-600-898`).

---

### R1P-007 — `RuntimeProfile` ambient-default, inline-fallback, and effective-config refusals have no §29.6 code
- **Sources:** `cc_b1`, `BD-029`, `P31-3`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 3 (refusal named with no §29.6 code)
- **Verification:** `BD-029` (§56.3 L13707) requires `"Versioned RuntimeProfile and effective-config/refusal tests (§42.2), including the ambient-default and inline-fallback refusals"`; §42.2 (L9781) requires `"Application entry and worker adapters reject ambient defaults"`; §42.6 (L9885) requires `"inject an ambient-default or inline-fallback profile and require admission refusal"`. §29.6 SUB row (L6401) registers only `-HOST-UNQUALIFIED`, `-CAMPAIGN-UNAPPROVED`, `-CAMPAIGN-BUDGET`, `-STORE-UNQUALIFIED`, `-STORE-RESTORE-INCOMPLETE`, `-PRINCIPAL-DENIED`, `-CAPABILITY-STALE` — none covers `RuntimeProfile` admission/effective-config refusal.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §29.6 SUB row (L6401): append ` · -RUNTIME-PROFILE (ambient-default, inline-fallback or effective-config mismatch on a RuntimeProfile at admission, §42.2; beads R1)` to the Codes cell. (Recount §29.6 totals at L6387 and add `FCHEM-SUB-RUNTIME-PROFILE` row in Appendix K in Phase B.)
  - §42.2 (L9781):
    - Current: `Application entry and worker adapters reject ambient defaults.`
    - Replacement: `Application entry and worker adapters reject ambient defaults, inline-fallback pools and effective-config mismatches with \`FCHEM-SUB-RUNTIME-PROFILE\` (beads R1).`
  - §56.3 `BD-029` (L13707):
    - Current: `including the ambient-default and inline-fallback refusals;`
    - Replacement: `including the ambient-default and inline-fallback refusals (\`FCHEM-SUB-RUNTIME-PROFILE\`; beads R1);`
- **`br` changes:** `BD-029` (`fc-bd-029-pwv`): update `## Done when (plan text, verbatim)`, acceptance item 1, `## Epistemic and safety rules that apply`, and `## Failure modes and refusals` to cite `FCHEM-SUB-RUNTIME-PROFILE`. Also update `BD-606` (`fc-bd-606-rph`) failure modes note to cite `FCHEM-SUB-RUNTIME-PROFILE`. No edge change.

---

### R1P-008 — `BD-029`, `BD-602`, `BD-030` e2e clauses name a `J0-network` stage whose crates and runner are descendants
- **Sources:** `cc_b1`, `BD-029`, `BD-602`, `BD-030`, `P31-4`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 1 (`e2e:` stage or input provider not an ancestor)
- **Verification:** `BD-029` (L13707: `"e2e: a \`J0-network\` stage runs under the cap with grants logged"`), `BD-602` (L13708: `"e2e: a \`J0-network\` stage's contract and charges logged"`), and `BD-030` (L13709: `"e2e: a \`J0-network\` stage charged to its lineage with grants logged"`) are all L0 `fchem-runtime` beads. `fchem-formulation` (`BD-041`), the journey runner (`BD-064`) and `J0-network` (`BD-065`) are all descendants; `BD-018` (`data/journeys/` layout and JSON-lines schema) IS already an ancestor of all three.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.3 `BD-029` (L13707):
    - Current: `e2e: a \`J0-network\` stage runs under the cap with grants logged;`
    - Replacement: `e2e: a fixture closure over \`data/journeys/j-b-01-network/\` inputs runs under the cap via \`enter\`/\`run_bounded\` with envelope and core grants logged (BD-065 reruns the real stage; beads R1);`
  - §56.3 `BD-602` (L13708):
    - Current: `e2e: a \`J0-network\` stage's contract and charges logged (G-SUB-101; G-SUB-102's pre-ruling arm)`
    - Replacement: `e2e: a fixture closure over \`data/journeys/j-b-01-network/\` inputs logs its \`ResourceContract\` and currency charges (BD-065 reruns the real stage; G-SUB-101; G-SUB-102's pre-ruling arm; beads R1)`
  - §56.3 `BD-030` (L13709):
    - Current: `e2e: a \`J0-network\` stage charged to its lineage with grants logged.`
    - Replacement: `e2e: a fixture closure over \`data/journeys/j-b-01-network/\` inputs charged to its lineage with grants logged (BD-065 reruns the real stage; beads R1).`
- **`br` changes:** `BD-029` (`fc-bd-029-pwv`), `BD-602` (`fc-bd-602-zfo`), `BD-030` (`fc-bd-030-fve`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-009 — §46.8 and §50.1 date `G-SUB-102` differently
- **Sources:** `cc_b1`, `BD-602`, `P31-5`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — phase contradiction)
- **Verification:** §46.8 (L11027) reads: `"**G-SUB-102.** Live from M1 on a scaled-down campaign: three 60 s attempts against a 120 s aggregate budget..."`. By contrast, §50.1 (L12090) reads: `"Every CI run from M0 (BD-602); the campaign arm only after OPEN-OWN-02 admits campaigns"`, and §56.6 (L14127) assigns `"G-SUB-102's campaign arm"` to the post-`OPEN-OWN-02` row `"After OPEN-OWN-02 admits campaigns | Budgeted campaigns"`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §46.8 (L11027):
    - Current: `**G-SUB-102.** Live from M1 on a scaled-down campaign: three 60 s attempts against a 120 s aggregate budget, where the`
    - Replacement: `**G-SUB-102.** The pre-ruling refusal arm is live from M0 (BD-602); the scaled-down campaign arm is live only after OPEN-OWN-02 admits campaigns (§56.6): three 60 s attempts against a 120 s aggregate budget, where the (beads R1)`
- **`br` changes:** `BD-602` (`fc-bd-602-zfo`): remove the §46.8 contradiction note in `## OPEN items and defaults in force`. No Done-when change; no edge change.

---

### R1P-010 — `CG3-04` owner column omits `fchem-elements` and no M0 `fchem-packs` bead names `PD-29`
- **Sources:** `cc_b1`, `BD-032`, `P31-6` (owner & e2e part); `cc_b1`, `BD-063`, `P61-9` (merged duplicate)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner or register mismatch)
- **Verification:** §48.6 `CG3-04` (L11510) reads: `| CG3-04 | Unit-system invariance through data paths | \`fchem-packs\`, \`fchem-rung-md\` | kcal/mol·Å, kJ/mol·nm and SI inputs agree within 4 ulp per conversion, through runtime paths (compile-time \`Qty\` cannot cover data files) | PD-29 kcal read as kJ | M0 |`. Meanwhile §48.12 (L11643) makes `CG3-04` mandatory for `interval-source-fact` (`fchem-elements` standard atomic weights), `BD-032` (`fchem-elements`, L13716) is the only M0 bead naming `CG3-04` (`"CG3-04 fixture"`), and neither `BD-052` (L13748) nor `BD-053` (L13749) in `fchem-packs` mentions `CG3-04` or `PD-29`. Also `BD-032`'s e2e (`"e2e: \`J0-network\`/stoichiometry molar masses logged"`) precedes `BD-034` (`fchem-formula` parser), so `BD-032` drives element-count vectors directly.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §48.6 `CG3-04` row (L11510):
    - Current: `| CG3-04 | Unit-system invariance through data paths | \`fchem-packs\`, \`fchem-rung-md\` |`
    - Replacement: `| CG3-04 | Unit-system invariance through data paths | \`fchem-elements\`, \`fchem-packs\`, \`fchem-rung-md\` |`
  - §56.3 `BD-032` (L13716):
    - Current: `CG3-04 fixture; e2e: \`J0-network\`/stoichiometry molar masses logged`
    - Replacement: `CG3-04 fixture (g/mol vs kg/mol unit-conversion invariance); e2e: \`J0-network\`/stoichiometry molar masses logged over element-count vectors (BD-034 parses formulas; BD-065 reruns the real stage; beads R1)`
  - §56.3 `BD-052` (L13748):
    - Current: `a \`material-tsv-v1\` emit and \`NormalizedPack\` round trip (§44.2 row 11; R2 review);`
    - Replacement: `a \`material-tsv-v1\` emit and \`NormalizedPack\` round trip (§44.2 row 11; R2 review); G-VV-CG3-04 fails PD-29 (kcal read as kJ) through the pack data path (beads R1);`
- **`br` changes:** `BD-032` (`fc-bd-032-2k9`) and `BD-052` (`fc-bd-052-68v`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### Gate arms, planted defects and honest controls` / `### End-to-end journey check`. `BD-063` (`fc-bd-063-msb`): update 29-gate table CG3-04 producer to cite `BD-032` and `BD-052`. No edge change.

---

### R1P-011 — `fchem-elements` refusal "element or isotope not in pack" has no §29.6 code
- **Sources:** `cc_b1`, `BD-032`, `P31-6` (refusal code part)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 3 (refusal named with no §29.6 code)
- **Verification:** §13 table (L2785) reads: `| Periodic table, atomic-weight intervals, isotopes | \`fchem-elements\` (1, M0) | sourced reference pack | reference data | element or isotope not in pack |`. §29.6 ID row (L6393) lists `fchem-elements` only for `-ISOTOPE-CONVENTION` (L2813: enriched/anomalous material outside applicability predicate without isotope data), with no code for an element or isotope absent from the pinned pack.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §29.6 ID row (L6393):
    - Current: `` `fchem-elements` with `fchem-admit` (-ISOTOPE-CONVENTION) ``
    - Replacement: `` `fchem-elements` (-UNKNOWN-ELEMENT; with `fchem-admit` for -ISOTOPE-CONVENTION) ``
    - Append to Codes cell: ` · -UNKNOWN-ELEMENT (an element symbol or isotope absent from the pinned atomic-weight pack, §13.1; beads R1)` (add Appendix K row and update §29.6 counts in Phase B).
  - §13 table (L2785):
    - Current: `| element or isotope not in pack |`
    - Replacement: `| element or isotope not in pack (\`FCHEM-ID-UNKNOWN-ELEMENT\`; beads R1) |`
- **`br` changes:** `BD-032` (`fc-bd-032-2k9`): update `## Failure modes and refusals` and `## Epistemic and safety rules that apply` to cite `FCHEM-ID-UNKNOWN-ELEMENT`. No Done-when change; no edge change.

---

### R1P-012 — `fchem-formula` grammar refusals ("non-integer count; unbalanced brackets") have no §29.6 code
- **Sources:** `cc_b1`, `BD-034`, `P31-7` (refusal code part)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 3 (refusal named with no §29.6 code)
- **Verification:** §13 table (L2786) reads: `| Formula grammar → \`ElementalMatrix\` rows | \`fchem-formula\` (2, M0) | exact element counts, charge | exact (C0) | non-integer count; unbalanced brackets |`, and §13.2 (L2824) reads `// decimals refused: non-stoichiometric phases are not formulas`. §29.6 ID row (L6393, where `fchem-formula` is already an owner) has `-COMPOSITION-UNCLOSED` for element balance failures, but no code for formula-grammar syntax failures.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §29.6 ID row (L6393): append ` · -FORMULA-SYNTAX (\`fchem-formula\`: non-integer count, unbalanced brackets or invalid formula grammar, §13.2; beads R1)` to the Codes cell (add Appendix K row and update §29.6 counts in Phase B).
  - §13 table (L2786):
    - Current: `| non-integer count; unbalanced brackets |`
    - Replacement: `| non-integer count; unbalanced brackets (\`FCHEM-ID-FORMULA-SYNTAX\`; beads R1) |`
- **`br` changes:** `BD-034` (`fc-bd-034-00x`): update `## Failure modes and refusals` and `## Epistemic and safety rules that apply` to cite `FCHEM-ID-FORMULA-SYNTAX`. No Done-when change; no edge change.

---

### R1P-013 — `CG3-01` owner column omits `fchem-formula` and lacks a formula-level planted defect
- **Sources:** `cc_b1`, `BD-034`, `P31-7` (CG3-01 owner & PD part)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner or register mismatch)
- **Verification:** `BD-034` (§56.3 L13718) requires `"CG3-01 permutation test"`, yet §48.6 `CG3-01` (L11507) reads: `| CG3-01 | Permutation and relabelling | \`fchem-molgraph\`, \`fchem-formulation\`, \`fchem-rung-gc\`, \`fchem-rung-md\` | Hash bitwise-invariant over 1,000 permutations; SR0/SR1 properties bitwise via sorted-id reductions, else a declared tolerance | PD-09 / PD-11 | M0 |`. `fchem-formula` is absent from the owner column, and `PD-09`/`PD-11` (L16635, L16637) belong to `fchem-formulation`'s mass-fraction simplex. Minting `PD-540` gives `fchem-formula` a live planted defect under `CG3-01`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §48.6 `CG3-01` row (L11507):
    - Current: `` | CG3-01 | Permutation and relabelling | `fchem-molgraph`, `fchem-formulation`, `fchem-rung-gc`, `fchem-rung-md` | Hash bitwise-invariant over 1,000 permutations; SR0/SR1 properties bitwise via sorted-id reductions, else a declared tolerance | PD-09 / PD-11 | M0 | ``
    - Replacement: `` | CG3-01 | Permutation and relabelling | `fchem-formula`, `fchem-molgraph`, `fchem-formulation`, `fchem-rung-gc`, `fchem-rung-md` | Hash bitwise-invariant over 1,000 permutations; SR0/SR1 properties bitwise via sorted-id reductions, else a declared tolerance | PD-09 / PD-11; PD-540 (order-dependent `ElementalMatrix` or `SpeciesId` under formula-term permutation; beads R1) | M0 | ``
  - Appendix K (PD table): add `| PD-540 | order-dependent \`ElementalMatrix\` or \`SpeciesId\` under formula-term permutation | §48.6 (CG3-01; BD-034; beads R1) |` (recount PD total in Phase B).
- **`br` changes:** `BD-034` (`fc-bd-034-00x`) and `BD-033` (`fc-bd-033-09t`): cite `PD-540` in `### Gate arms, planted defects and honest controls` / first owned gates. No Done-when change; no edge change.

---

### R1P-014 — `BD-036` "typed refusal above the size cap" has no §29.6 code and leaves the cap unfixed
- **Sources:** `cc_b1`, `BD-036`, `P31-8` (reference P1)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 3 (refusal named with no §29.6 code)
- **Verification:** `BD-036` (§56.3 L13720) requires `"typed refusal above the size cap"`, and §46.4 (L10853) reads: `| Canonical molecule identity (≤ 200 heavy atoms) | molgraph | ≤ 1 ms p50; typed refusal above a size cap | none measured |`. Neither §29.6 IO row (L6398, where `fchem-molgraph` is already an owner) nor §13.3 registers a refusal code for the size cap or explicitly fixes the default heavy-atom cap outside the §46.4 benchmark label.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §29.6 IO row (L6398): append ` · -GRAPH-SIZE-CAP (\`fchem-molgraph\`: molecule exceeding the canonicalization heavy-atom size cap, default 200 heavy atoms, §13.3, §46.4; beads R1)` to the Codes cell (add Appendix K row and update §29.6 counts in Phase B).
  - §46.4 (L10853):
    - Current: `| Canonical molecule identity (≤ 200 heavy atoms) | molgraph | ≤ 1 ms p50; typed refusal above a size cap | none measured |`
    - Replacement: `| Canonical molecule identity (≤ 200 heavy atoms) | molgraph | ≤ 1 ms p50; \`FCHEM-IO-GRAPH-SIZE-CAP\` above the default 200-heavy-atom cap (beads R1) | none measured |`
  - §56.3 `BD-036` (L13720):
    - Current: `typed refusal above the size cap;`
    - Replacement: `\`FCHEM-IO-GRAPH-SIZE-CAP\` above the 200-heavy-atom size cap (beads R1);`
- **`br` changes:** `BD-036` (`fc-bd-036-om8`): update `## Done when (plan text, verbatim)`, acceptance item 1, `## Design`, and `## Failure modes and refusals` to cite `FCHEM-IO-GRAPH-SIZE-CAP` and the 200-heavy-atom cap. No edge change.

---

### R1P-015 — `CG3-11` and `CGX-04` owner columns omit `fchem-molgraph`, which `BD-036` requires
- **Sources:** `cc_b1`, `BD-036`, `P31-9` (reference P2)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner or register mismatch)
- **Verification:** `BD-036` (§56.3 L13720) requires `"property tests: identity invariant under random atom permutation (CG3-01), complete canonicalisation (CG3-02), path independence (CG3-11); CGX-04 fails PD-47"`. Yet §48.6 `CG3-11` (L11517) lists only `` `fchem-formulation`, `fchem-polymer` `` with `PD-33 dropped end groups`, and §48.9 `CGX-04` (L11568) lists only `` `fchem-registry`, `fchem-gym` `` with `PD-47† a short-prefix alias`. Meanwhile §13.3 (L2836) explicitly enforces 32-byte `MoleculeId` hashes and isomorphism checks on insert in `fchem-molgraph`. Adding `fchem-molgraph` to both rows (and minting `PD-541` for `fchem-molgraph`'s `CG3-11` arm) aligns §48 with `BD-036` without dropping any test.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §48.6 `CG3-11` row (L11517):
    - Current: `` | CG3-11 | Representation-path independence | `fchem-formulation`, `fchem-polymer` | Every admissible conversion path agrees within the composed bound | PD-33 dropped end groups | M0 | ``
    - Replacement: `` | CG3-11 | Representation-path independence | `fchem-molgraph`, `fchem-formulation`, `fchem-polymer` | Every admissible conversion path agrees within the composed bound | PD-33 dropped end groups; PD-541 (aromatic vs Kekulé SMILES path giving distinct `MoleculeId`; beads R1) | M0 | ``
  - §48.9 `CGX-04` row (L11568):
    - Current: `` | CGX-04 | Identity and cache poisoning | `fchem-registry`, `fchem-gym` | ``
    - Replacement: `` | CGX-04 | Identity and cache poisoning | `fchem-molgraph`, `fchem-registry`, `fchem-gym` | ``
  - Appendix K (PD table): add `| PD-541 | aromatic vs Kekulé SMILES path giving distinct \`MoleculeId\` | §48.6 (CG3-11; BD-036; beads R1) |`.
- **`br` changes:** `BD-035` (`fc-bd-035-vuc`) and `BD-036` (`fc-bd-036-om8`): cite `PD-541` for `CG3-11` and remove mismatch caveat. No Done-when change; no edge change.

---

### R1P-016 — §13.3 requires `EquivalencePurpose` (§30.8) from descendant `BD-552`
- **Sources:** `cc_b1`, `BD-036`, `P31-10` (reference P3)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency)
- **Verification:** §13.3 (L2845–L2846) reads: `"Any generalized normalization (aromaticity perception, H convention, tautomer policy, salt stripping) declares its \`EquivalencePurpose\` (§30.8): retrieval normalizations never merge physical evidence..."`. `EquivalencePurpose` is minted by `BD-552` (L13730, `fchem-registry`), which sits downstream of `BD-036` (`BD-036 → BD-038 → BD-041 → BD-043 → BD-552`). An edge `BD-036 → BD-552` would form a cycle; `BD-036` only performs canonical graph identity (`CanonicalGraphIdentity`), not generalized retrieval normalizations.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §13.3 (L2845–L2846):
    - Current: `Any generalized normalization (aromaticity perception, H convention, tautomer policy, salt stripping) declares its \`EquivalencePurpose\` (§30.8):`
    - Replacement: `Any generalized normalization (aromaticity perception, H convention, tautomer policy, salt stripping) declares its \`EquivalencePurpose\` (§30.8; \`BD-036\`'s M0 slice carries canonical graph identity only, and \`BD-552\` attaches the full \`EquivalencePurpose\` enum and retrieval policies; beads R1):`
- **`br` changes:** `BD-036` (`fc-bd-036-om8`) and `BD-552` (`fc-bd-552-dak`): note this M0 staging in `## Design` / `## Scope`. No Done-when change; no edge change.

---

### R1P-017 — `e2e:` tags `J0-network/identity` and `J0-network/stoichiometry` absent from §39.11 stage table
- **Sources:** `cc_b1`, `BD-036`, `BD-038`, `BD-552`, `P31-11` (reference P4)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording)
- **Verification:** `BD-036` (L13720), `BD-038` (L13722) and `BD-552` (L13730) tag their e2e stage as `` `J0-network`/identity `` (and `BD-032`, `BD-034`, `BD-041`, `BD-050`, `BD-551` tag `` `J0-network`/stoichiometry ``). In §39.11 (L9230–L9235), the J-B-01 (`J0-network`) stage table names stage 1 `Ingredients` and stage 2 `Equivalents`, with neither `identity` nor `stoichiometry` listed as the `e2e:` stage tag.
- **Disposition:** `Accept with correction` (also map stage 2 `Equivalents` to `stoichiometry` so every `J0-network/*` e2e tag resolves cleanly)
- **Exact edit (plan):**
  - §39.11 (L9230–L9231):
    - Current:
      `| 1 | Ingredients | Diol, triol and diisocyanate as catalogue cards with OH number, NCO % and equivalent weights (IW-05). An opaque grade carries its spec revision. | \`FormulationId\` |`
      `| 2 | Equivalents | Exact equivalent balance on the exact simplex | Index r, \`Verified\` (model-free arithmetic) |`
    - Replacement:
      `| 1 | Ingredients (\`e2e\` stage tag: \`identity\`; beads R1) | Diol, triol and diisocyanate as catalogue cards with OH number, NCO % and equivalent weights (IW-05). An opaque grade carries its spec revision. | \`FormulationId\` |`
      `| 2 | Equivalents (\`e2e\` stage tag: \`stoichiometry\`; beads R1) | Exact equivalent balance on the exact simplex | Index r, \`Verified\` (model-free arithmetic) |`
- **`br` changes:** `BD-036` (`fc-bd-036-om8`), `BD-038` (`fc-bd-038-qd8`), `BD-552` (`fc-bd-552-dak`): remove stage-name mismatch caveats in `### End-to-end journey check`. No Done-when change; no edge change.

---

### R1P-018 — `CG0-01` owner column omits `fchem-polymer` (`PD-14`) and invalid MWD has no §29.6 code
- **Sources:** `cc_b1`, `BD-038`, `P31-12`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner or register mismatch; also mints one §29.6 IO code for invalid MWD)
- **Verification:** `BD-038` (§56.3 L13722) requires `"G-VV-CG0-01 fails PD-14 (Mn as an integer, refused by type) and G-VV-CG0-12 fails PD-21 (R2 review)"`. §48.3 `CG0-01` (L11451) lists `PD-14 Mn as an integer, refused by type` in its Planted defect column, yet its Owner column reads `` `fchem-formula` (construction); every crate that builds a stoichiometric matrix (`fchem-rung-network`, `fchem-thermo-bridge`, `fchem-durability`) ``, omitting `fchem-polymer`. Furthermore, §13.4 (L2861: `Mw >= Mn > 0 and Đ >= 1 (G-VV-CG0-12)`) names no §29.6 code for an invalid MWD (`fchem-polymer` is already an IO owner at L6398).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §48.3 `CG0-01` row (L11451):
    - Current: `` `fchem-formula` (construction); every crate that builds a stoichiometric matrix (`fchem-rung-network`, `fchem-thermo-bridge`, `fchem-durability`) ``
    - Replacement: `` `fchem-formula` (construction); `fchem-polymer` (PD-14); every crate that builds a stoichiometric matrix (`fchem-rung-network`, `fchem-thermo-bridge`, `fchem-durability`) (beads R1) ``
  - §29.6 IO row (L6398): append ` · -MWD-INVALID (\`fchem-polymer\`: invalid MWD — Mn ≤ 0, Mw < Mn, Đ < 1 or missing basis, §13.4, CG0-12; beads R1)` to the Codes cell (add Appendix K row and update §29.6 counts in Phase B).
- **`br` changes:** `BD-038` (`fc-bd-038-qd8`): cite `FCHEM-IO-MWD-INVALID` in `## Failure modes and refusals` and remove owner mismatch note. No Done-when change; no edge change.

---

### R1P-019 — `BD-039` title names "a PubChem test subset" with no Done-when clause or selection rule
- **Sources:** `cc_b1`, `BD-039`, `QUESTION BD-039` (`Q31-1`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording)
- **Verification:** `BD-039` (§56.3 L13723) has Title `"PolyMetriX parse and a PubChem test subset"`, while its Done-when reads solely `"Record 15210035 pinned by md5 (OPEN-DATA-05); 7,367 PSMILES parsed deterministically over two runs with zero panics; each non-parse a typed FCHEM-IO-*-family refusal counted against the 100 % TARGET; per-record log (G-WEDGE-00 row 4)"`. Grep confirms the only other PubChem mention in the plan is §33.2 (L7485): `"PubChem NIH-origin fields | T-OPEN (B5, B7). PubChem depositor fields follow the depositor [U]."`
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.3 `BD-039` (L13723):
    - Current: `per-record log (G-WEDGE-00 row 4)`
    - Replacement: `per-record log (G-WEDGE-00 row 4); the PubChem test subset is a committed NIH-origin-only (\`T-OPEN\`, depositor fields excluded per §33.2) reader smoke fixture with its tier recorded, excluded from the G-WEDGE-00 row 4 PolyMetriX count (beads R1)`
- **`br` changes:** `BD-039` (`fc-bd-039-mxu`): update `## Done when (plan text, verbatim)`, acceptance item 1, and remove `[U]` caveat on the PubChem subset. No edge change.

---

### R1P-020 — §31.5/§31.6 recipe paths (`J-A/`, `J-B/`) conflict with §37.2 `data/journeys/` layout
- **Sources:** `cc_b1`, `BD-041`, `P31-13` (path inconsistency part); `cc_b3`, `BD-554`, `BD-554 P1` (recipe-path part — see also `R1P-085` for `J-A-03` M2 stage)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — path inconsistency)
- **Verification:** §31.5 (L6963) reads `# data/journeys/J-B/recipes/illustrative-2k-pu-a.toml — ALL VALUES ILLUSTRATIVE, NOT A REAL PRODUCT` and §31.6 (L7000) reads `# data/journeys/J-A/recipes/illustrative-visco-pcm-b.toml — ALL VALUES ILLUSTRATIVE`. By contrast, §37.2 (L8213–L8227) lays out `data/journeys/` strictly as `j-a-01-touch/`, `j-b-01-network/`, `j-b-02-coating-refusal/` with no uppercase `J-A/` or `J-B/` directories. Putting the two reference recipe fixtures under a declared `data/journeys/recipes/` directory in §37.2 (and updating L6963 and L7000) eliminates the undeclared uppercase directories while keeping `G-DATA-15`'s illustrative recipes separate from per-journey `recipe.toml` files.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §31.5 (L6963):
    - Current: `# data/journeys/J-B/recipes/illustrative-2k-pu-a.toml — ALL VALUES ILLUSTRATIVE, NOT A REAL PRODUCT`
    - Replacement: `# data/journeys/recipes/illustrative-2k-pu-a.toml — ALL VALUES ILLUSTRATIVE, NOT A REAL PRODUCT (beads R1)`
  - §31.6 (L7000):
    - Current: `# data/journeys/J-A/recipes/illustrative-visco-pcm-b.toml — ALL VALUES ILLUSTRATIVE`
    - Replacement: `# data/journeys/recipes/illustrative-visco-pcm-b.toml — ALL VALUES ILLUSTRATIVE (beads R1)`
  - §37.2 (L8214, inside the `data/journeys/` layout tree): add `├── recipes/                       # G-DATA-15 illustrative fixtures (§31.5, §31.6; beads R1)` right under `INDEX.toml`.
- **`br` changes:** `BD-041` (`fc-bd-041-dxy`), `BD-554` (`fc-bd-554-afx`), `BD-018` (`fc-bd-018-wo7`), `BD-302` (`fc-bd-302-yntd`): update recipe fixture path citations in `## Design`. No Done-when change; no edge change.

---

### R1P-021 — `CG0-03` has no formulation-level planted defect ID for `fchem-formulation` (`BD-041`)
- **Sources:** `cc_b1`, `BD-041`, `P31-13` (CG0-03 PD part)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 4 (gate with no planted defect for an owning bead)
- **Verification:** `BD-041` (§56.3 L13725) requires `"CG0-03 positivity"`. §48.3 `CG0-03` (L11453) lists `As CG0-02, plus fchem-formulation` as owners (live M0), yet its Planted defect column lists only `PD-02 (BDF rtol 1e-3, min −3.5e-7)` — an ODE integrator defect (M2), leaving `fchem-formulation` with no named PD ID at M0.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §48.3 `CG0-03` row (L11453):
    - Current: `| PD-02 (BDF rtol 1e-3, min −3.5e-7) | BDF rtol 1e-8 | M0 |`
    - Replacement: `| PD-02 (BDF rtol 1e-3, min −3.5e-7); PD-542 (negative ingredient amount or silent clipping to zero in \`FormulationSpec\`; beads R1) | BDF rtol 1e-8; positive rational simplex | M0 |`
  - Appendix K (PD table): add `| PD-542 | negative ingredient amount or silent clipping to zero in \`FormulationSpec\` | §48.3 (CG0-03; BD-041; beads R1) |`.
- **`br` changes:** `BD-040` (`fc-bd-040-dwm`) and `BD-041` (`fc-bd-041-dxy`): cite `PD-542` in `### Gate arms, planted defects and honest controls` / first owned gates. No Done-when change; no edge change.

---

### R1P-022 — M0 code beads (`BD-041`, `BD-043`, `BD-045`, `BD-047`) name downstream journey stages, and `BD-043` e2e differs from §44.2 row 7
- **Sources:** `cc_b1`, `BD-041`, `BD-043`, `BD-045`, `BD-047`, `P31-16`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 1 (`e2e:` stage or input provider not an ancestor) & 6 (owner/register mismatch on `BD-043`)
- **Verification:** `BD-041` (L13725), `BD-043` (L13727), `BD-045` (L13729), and `BD-047` (L13737) each name an `e2e:` stage whose composing journey bead (`BD-065`, `BD-066`, `BD-067`) is a descendant. §56.0 rule 3 (L13488–L13491) already distinguishes a code bead's integration test from the composing journey bead's rerun, but says `(read from data/journeys/<id>/)` without stating that when the journey bead creates those files later, the code bead drives its own public API on fixture inputs in that directory's schema. Also, §44.2 row 7 (L10412) lists `fchem-registry`'s `First receipt` as `J0-network`, whereas `BD-043` (L13727) reads `e2e: J0-touch/identity ingredient refs`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.0 rule 3 (L13489–L13491):
    - Current: `an integration test drives the public API on the inputs of the journey stage the crate serves (read from \`data/journeys/<id>/\`) and writes JSON-lines logs with the fields below. The journey bead that composes the stage reruns the same check inside the journey;`
    - Replacement: `an integration test drives the public API on the inputs of the journey stage the crate serves (read from \`data/journeys/<id>/\`, or from a bead-owned fixture in that directory's schema when the composing journey bead lands downstream; beads R1) and writes JSON-lines logs with the fields below. The journey bead that composes the stage reruns the same check inside the journey;`
  - §56.3 `BD-043` (L13727):
    - Current: `e2e: \`J0-touch\`/identity ingredient refs`
    - Replacement: `e2e: \`J0-network\`/identity (and \`J0-touch\`/identity) ingredient refs (beads R1)`
- **`br` changes:** `BD-043` (`fc-bd-043-nzq`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. `BD-041`, `BD-045`, `BD-047`: note the §56.0 rule 3 fixture clarification (no Done-when change required for those three). No edge change.

---

### R1P-023 — "signed `EquivalenceMapping`" conflicts with §47.3 ("no signing keys")
- **Sources:** `cc_b1`, `BD-552`, `P31-14`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — contradiction)
- **Verification:** §30.2 (L6593), §30.7 (L6736, L6738), §30.8 (L6773), §50.1 (L12121), `BD-552` (L13730) and `ADR-095` (L15415) all require a `"signed EquivalenceMapping"`, while §47.3 (L11091) reads: `"The system holds no long-lived secrets: no credentials, signing keys or passwords."`
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §30.8 (L6773):
    - Current: `hashed content changes, and records a signed \`EquivalenceMapping\` between old and new representations supporting`
    - Replacement: `hashed content changes, and records a signed \`EquivalenceMapping\` (attributed and review-attested: an immutable content-addressed \`equivmap\` record carrying author, reviewer and rationale metadata; no in-process cryptographic signing key, §47.3; beads R1) between old and new representations supporting`
- **`br` changes:** `BD-552` (`fc-bd-552-dak`): remove `[U]` caveat on "signed" in `## Design` and `## OPEN items and defaults in force`. No Done-when change; no edge change.

---

### R1P-024 — `BD-552` (`G-ID-90` (b)) references class-level authority (`BD-047`/`BD-050`) and `PhysicalMeasurementEventId` (`BD-555`), none ancestors
- **Sources:** `cc_b1`, `BD-552`, `P31-15`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency)
- **Verification:** `BD-552` (M0, L13730, deps `BD-043, BD-045`) requires `"Split never carries pre-split authority silently"`, and §30.7 `G-ID-90` (b) (L6738) requires `"keeps physical specimen and PhysicalMeasurementEventId counts unchanged"`. `fchem-claim` (`BD-047`), `fchem-admit` (`BD-050`) and `PhysicalMeasurementEventId` (`BD-555`, M1) all sit downstream of `BD-552` (so edges would invert table order / cross phases).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §30.7 `G-ID-90` row (L6738):
    - Current: `and keeps physical specimen and \`PhysicalMeasurementEventId\` counts unchanged; a bug-fix normalizer upgrade emits \`EquivalenceMapping::Split\` separating falsely merged structures without transferring old class-level authority across the split`
    - Replacement: `and keeps physical specimen and evidence-unit counts unchanged (\`ObservationRef\` at M0 in BD-552; \`PhysicalMeasurementEventId\` checked across \`EquivalenceMapping\` migrations at BD-142 once BD-555 has landed; beads R1); a bug-fix normalizer upgrade emits \`EquivalenceMapping::Split\` separating falsely merged structures without transferring old class-level authority across the split (tested with opaque authority handles in BD-552 and re-checked with \`fchem-claim\`/\`fchem-admit\` admissions in BD-050/BD-065; beads R1)`
- **`br` changes:** `BD-552` (`fc-bd-552-dak`): align `## Design` / `### Tests` with the M0 opaque-handle and `ObservationRef` wording (note Python ancestry check shows `BD-552` is not an ancestor of `BD-555`, whereas `BD-142` has both `BD-552` and `BD-555` as ancestors). No Done-when change; no edge change.

---

### R1P-025 — `BD-048` (M0) cites M1 gate `CGX-06` (`PD-49`) whose second arm needs `BD-450`
- **Sources:** `cc_b1`, `BD-048`, `P31-17`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency — also §56.7 rule 3 phase mismatch)
- **Verification:** `BD-048` (M0, L13738, dep `BD-047`) ends `"CGX-06 fails PD-49"`. In §48.9 (L11570) and §48.14 (L11758), `CGX-06` is an **M1** gate (counted in the 18 M1 additions bringing 29 → 47 live, not in M0's 29!), and `PD-49` has two arms: `"PD-49† a state-sensitive slot with a None subject; a grant no input supports"`. The second arm (`NL-07`, plus `AdmissionVerdict::Admitted` carrying `OperationGrant`) requires `GrantSet`/`grant()` from `BD-450` (L13763, below `BD-048`, not an ancestor). Moving `CGX-06` to M0 would break §48.14's 29/47 counts; splitting the two arms across `BD-048` (subject arm, `FCHEM-ID-STATE-REQUIRED`) and `BD-450` (grant arm, `NL-07`) while keeping `CGX-06`'s formal gate activation at M1 (`BD-136`) preserves 29/47/64/74 and keeps both arms live without dropping anything.
- **Disposition:** `Accept with correction` (preserve §48.14's 29/47 count by keeping `CGX-06` formally activated at M1 while testing PD-49 arm 1 in `BD-048` and arm 2 in `BD-450` at M0)
- **Exact edit (plan):**
  - §56.3 `BD-048` (L13738):
    - Current: `CGX-06 fails PD-49`
    - Replacement: `planted: a state-sensitive slot with a \`None\` subject refuses \`FCHEM-ID-STATE-REQUIRED\` (PD-49 arm 1; PD-49 arm 2's unsupported-grant check lands with \`GrantSet\` in BD-450, and CGX-06 activates over rung crates at M1 in BD-136; beads R1)`
  - §48.9 `CGX-06` row (L11570):
    - Current: `| PD-49† a state-sensitive slot with a \`None\` subject; a grant no input supports | M1 |`
    - Replacement: `| PD-49† a state-sensitive slot with a \`None\` subject (unit arm in BD-048); a grant no input supports (unit arm in BD-450; full handoff live M1; beads R1) | M1 |`
- **`br` changes:** `BD-048` (`fc-bd-048-cl2`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### Gate arms, planted defects and honest controls`. `BD-450` (`fc-bd-450-bes`): note `PD-49` arm 2 beside its existing NL-07 grant-intersection tests. No edge change.

---

### R1P-026 — `BD-050` / `G-WEDGE-00` row 6 date `G-GYM-09` A-1 refusal fixture to M0, while §27.3/§50.2 date `G-GYM-09` to M1
- **Sources:** `cc_b1`, `BD-050`, `P31-18`; `cc_b1`, `BD-050`, `QUESTION BD-050` (`Q31-2` — L2–L7 code mapping)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — phase conflict and unmapped L2–L7 refusal codes)
- **Verification:** `BD-050` (M0, L13740) requires `"A-1 (the G-GYM-09 refusal fixture)"` and `G-WEDGE-00` row 6 (L8347) requires `"Tests A-1 (the refusal fixture, G-GYM-09's refusal arm; the witness positive arm is separate, §27.3), A-2 and A-9 pass"` at M0. Yet §27.3 (L5807) and §50.2 (L12157) date `G-GYM-09` `"M1 refusal fixture; month 9 (M2) both arms on fixtures"` with owners `fchem-gym`, `fchem-ledger`, `fchem-admit` (neither `fchem-gym` nor `fchem-ledger` exists at M0). Separately (`Q31-2`), §7.7 `G-CLM-04` (L1504, L12160) requires `"forgeries L2–L7 each refused with the right code"`, while §7.2 (L1435–L1440) describes L2–L7 without listing the canonical §29.6 code for each forgery. All six canonical codes already exist in §29.6 (L6391–L6393).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §27.3 `G-GYM-09` row (L5807) and §50.2 `G-GYM-09` row (L12157):
    - Current: `M1 refusal fixture; month 9 (M2) both arms on fixtures; live enrolled-witness receipt before the month-18`
    - Replacement: `M0 \`fchem-admit\` refusal fixture (BD-050, A-1); M1 ledger-order refusal fixture (BD-104); month 9 (M2) both arms on fixtures (BD-157); live enrolled-witness receipt before the month-18 (beads R1)`
  - §7.7 `G-CLM-04` row (L1504):
    - Current: `Admission liveness: forgeries L2–L7 each refused with the right code;`
    - Replacement: `Admission liveness: forgeries L2–L7 each refused with its canonical §29.6 code (L2 \`FCHEM-CLM-RUN-DERIVED-ANCHOR\`; L3 \`FCHEM-CLM-SEAL-AFTER-ACQUISITION\` / \`-NONCE-PRESEAL\` / \`-NO-ACQUISITION-COMMITMENT\`; L4 \`FCHEM-CLM-VVREG-CAP\`; L5 \`FCHEM-ID-POOLED-METHOD\`; L6 \`FCHEM-CLM-RAW-COLOR\`; L7 \`FCHEM-CLM-SYNTHETIC-PROVENANCE\` or \`FCHEM-CLM-NO-ADMISSION\`; beads R1);`
- **`br` changes:** `BD-050` (`fc-bd-050-96l`): remove `[U]` caveat on G-GYM-09 M0 staging and L2–L7 code assignment in `## OPEN items and defaults in force`. No Done-when change; no edge change.

---

### R1P-027 — `BD-551` (`G-ID-92`) planted arm needs M1 `fchem.passport.v1` (`BD-100`) and §13.1 omits isotope-mass source
- **Sources:** `cc_b1`, `BD-551`, `P31-19`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 1 (`e2e:` / planted-arm provider not an ancestor) & 7 (wording)
- **Verification:** `BD-551` (M0, L13741, deps `BD-032, BD-050`) and §50.1 `G-ID-92` (L12123) require planted `"a passport printing a K-VER index as a verified batch value fails"`, yet `fchem.passport.v1` is built in M1 by `BD-100` (L13850, WP-20), not an ancestor. Also §13.1 (L2811–L2812) says isotope-labelled formulas are `"computed from its isotope-specific masses"` without naming the sourced nuclide-mass table.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.3 `BD-551` (L13741):
    - Current: `and a passport printing a K-VER index as a verified batch value fails;`
    - Replacement: `and any rendering of a K-VER index (receipt, JSON-lines event or journey output) labelled as a verified batch value fails (the \`fchem.passport.v1\` rendering arm is re-checked in BD-100; beads R1);`
  - §50.1 `G-ID-92` row (L12123):
    - Current: `Planted: a K-VER index printed as a verified batch value`
    - Replacement: `Planted: a K-VER index rendered (receipt/log at M0, BD-551; passport from M1, BD-100) as a verified batch value (beads R1)`
  - §13.1 (L2812):
    - Current: `computed from its isotope-specific masses, so the ordinary and the enriched version of one formula carry distinct mass`
    - Replacement: `computed from a pinned sourced nuclide-mass table (e.g. AME2020 / CIAAW isotopic masses, tier recorded under OPEN-DATA-13; any unlisted isotope refuses \`FCHEM-ID-UNKNOWN-ELEMENT\`; beads R1), so the ordinary and the enriched version of one formula carry distinct mass`
  - §56.4 `BD-100` (L13850): append `; G-ID-92 passport arm: a passport printing a K-VER index as a verified batch value fails (beads R1)` (note `BD-551` reaches `BD-075` → `BD-100` transitively — verified below).
- **`br` changes:** `BD-551` (`fc-bd-551-h69`) and `BD-100` (`fc-bd-100-hqw`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### Gate arms, planted defects and honest controls`. No edge change.

---

### R1P-028 — `BD-052` tier source before `BD-550` `RightsRecord`, `CG0-09` M0 home, and MVC-0 manifest schema
- **Sources:** `cc_b1`, `BD-052`, `P31-20`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (missing dependency — `RightsRecord` in `BD-550`) & 7 (wording)
- **Verification:** Three claims checked against the plan:
  1. §33.2 (L7467) reads `"they are computed from the source's RightsRecord (§33.7), never assigned beside it"`, yet `BD-550` (`RightsRecord`, L13751) depends on `BD-052` (L13748) — **borne out**. At M0 `BD-052` computes placement-only tiers from `licence-map.toml` (granting no purpose), and `BD-550` re-bases tier display on `RightsRecord`.
  2. `cc_b1` claimed `"§44.2 row 11 places 'the card lint (CG0-09)' in the M0 slice, while BD-052 Done-when names no CG0-09 arm"` — **refuted by `BD-053` (L13749)**, which directly depends on `BD-052` in `fchem-packs` and explicitly closes `"G-VV-CG0-09 card lint fails PD-18"`!
  3. §34.5 (L7700–L7710) and `BD-052` (L13748) name `"MVC manifests"` / `"MVC-0 manifest"` with no minimal schema fields — **borne out**.
- **Disposition:** `Accept with correction` (reject the `CG0-09` sub-claim because `BD-053` L13749 already owns it; accept the `RightsRecord` M0 staging note and the minimal MVC manifest field list)
- **Exact edit (plan):**
  - §33.2 (L7467):
    - Current: `they are computed from the source's \`RightsRecord\` (§33.7), never assigned beside it, and they decide no purpose on`
    - Replacement: `they are computed from the source's \`RightsRecord\` (§33.7; at M0 \`BD-052\` computes placement-only tiers from \`licence-map.toml\` granting no purpose, and \`BD-550\` re-bases them on \`RightsRecord\`; beads R1), never assigned beside it, and they decide no purpose on`
  - §34.5 (insert one sentence after L7700 heading):
    - Current: `### 34.5 Gates, kills and open items`
    - Replacement: `### 34.5 Gates, kills and open items\n\n**DESIGN (MVC manifest minimal fields; beads R1).** Each MVC manifest row carries \`pack_id\`, \`claim_id\`, \`tier\`, \`typed_root\` (INV-DATA-160), \`uncertainty_status\`, \`event_id\` (from M1, BD-555), \`target_class\` (§34.7) and \`seal_digest\`.`
- **`br` changes:** `BD-052` (`fc-bd-052-68v`): remove `[U]` caveats on `RightsRecord` staging and MVC manifest schema, and point `CG0-09` to `BD-053`. No Done-when change; no edge change.

---

### R1P-029 — `BD-550` omits closing ruling/default clause for `OPEN-OWN-13 (f)` (`OPEN-DATA-90`)
- **Sources:** `cc_b1`, `BD-550`, `P61-1` (with `cc_b1` correction note citing §54.13)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner or register mismatch)
- **Verification:** §54.13 (L13158) assigns `OPEN-OWN-13 (f)` (`OPEN-DATA-90`, due month 1) to `BD-550`: `"BD-071 ((c), (d), (e)), BD-139 ((b)), BD-174 ((a)), BD-550 ((f))"`. Yet `BD-550`'s Done-when (L13751) mentions `(OPEN-DATA-90)` only as the clearance rule without a §53.0 rule 4 clause recording the ADR ruling or default-governs statement.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.3 `BD-550` (L13751):
    - Current: `e2e: a CI validation over an internal-only fixture dataset publishes only the verdict, JSON-lines log`
    - Replacement: `OPEN-OWN-13 (f) (OPEN-DATA-90) ruled by ADR or its default recorded as governing (§53.0 rule 4; §54.13; beads R1); e2e: a CI validation over an internal-only fixture dataset publishes only the verdict, JSON-lines log`
- **`br` changes:** `BD-550` (`fc-bd-550-i6r`): update `## Done when (plan text, verbatim)` and acceptance item 1 (the body already carries the ruling clause). No edge change.

---

### R1P-030 — §8.5 and §30.6 re-key tables disagree on added axis names for `seed-v1` rows 2–5
- **Sources:** `cc_b1`, `BD-055`, `P61-2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — table discrepancy)
- **Verification:** §8.5 (L1683–L1686) specifies: row 2 (`henkel-loctite-ea9466`) `test_method_dma [1,1]` + `dma_convention_known [0,0]`; rows 3–4 (`rosin-glass-transition`) `test_method_dsc [1,1]`, `tg_convention_known [0,0]`, `heating_rate_known [0,0]`, plus a source-label axis; row 5 (`rosin-violin`) as above plus `value_qualifier_approximate [1,1]`. By contrast, §30.6 (L6713–L6716) specifies: row 2 `method_family = dma`, `dma_convention_known [0,0]`; rows 3–4 `method_family = dsc`, `heating_rate_known [0,0]`, `dsc_convention_known [0,0]`; row 5 `method_family = calorimetry`, `heating_rate_known [0,0]`, `caveat source_rounded`. The two tables give conflicting axis spellings (`dsc_convention_known` vs `tg_convention_known`; `method_family = ...` vs `test_method_* [1,1]`; `source_rounded` vs `value_qualifier_approximate [1,1]`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §30.6 table (L6714–L6716) made the single canonical `rekey.v1` table:
    - Current (L6715–L6716):
      `| 3, 4 | Legacy key, \`method_family = dsc\`; both names alias to it | \`heating_rate_known [0,0]\`, \`dsc_convention_known [0,0]\` | No. Midpoint or onset not stated. |`
      `| 5 | Legacy key, \`method_family = calorimetry\` | \`heating_rate_known [0,0]\`, caveat \`source_rounded\` | No. |`
    - Replacement:
      `| 3, 4 | Legacy key, \`method_family = dsc\`; both names alias to it (source-label axis preserves original key name) | \`heating_rate_known [0,0]\`, \`dsc_convention_known [0,0]\` | No. Midpoint or onset not stated. |`
      `| 5 | Legacy key, \`method_family = calorimetry\` (source-label axis preserves original key name) | \`heating_rate_known [0,0]\`, \`dsc_convention_known [0,0]\`, \`value_qualifier_approximate [1,1]\` (caveat \`source_rounded\`; beads R1) | No. |`
  - §8.5 table (L1683–L1686): align "Re-key target" cells to cite §30.6's canonical `rekey.v1` `method_family` and axis spellings (`dma_convention_known [0,0]`, `dsc_convention_known [0,0]`, `heating_rate_known [0,0]`, `value_qualifier_approximate [1,1]`, source-label axis; `beads R1`).
- **`br` changes:** `BD-055` (`fc-bd-055-74o`): align `## Design` axis names with the canonical §30.6 table and remove the table-mismatch `[U]` caveat. No Done-when change; no edge change.

---

### R1P-031 — `BD-055` is a code bead with no `e2e:` stage
- **Sources:** `cc_b1`, `BD-055`, `P61-3`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 5 (code bead with no `e2e:` stage)
- **Verification:** `BD-055` (§56.3 L13753, `kind:code`, `fchem-packs`/`fchem-registry`) reads: `"All five rows re-key; the inverse is byte-identical and reproduces each upstream claim id; zero anchors created; the planted re-key that drops \`*_known\` axes fails (G-ID-02; KILL-ID-01)"` — no `e2e:` tag (§56.0 rule 3, L13491).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.3 `BD-055` (L13753):
    - Current: `the planted re-key that drops \`*_known\` axes fails (G-ID-02; KILL-ID-01)`
    - Replacement: `the planted re-key that drops \`*_known\` axes fails (G-ID-02; KILL-ID-01); e2e: \`J0-touch\`/identity resolves the five re-keyed \`seed-v1\` rows under the corpus seal, JSON-lines log (beads R1)`
- **`br` changes:** `BD-055` (`fc-bd-055-74o`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-032 — `CG1-02` "last three local orders agree within 0.2" contradicts its own `PD-04` ladder
- **Sources:** `cc_b1`, `BD-058`, `P61-4`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — numerical inconsistency)
- **Verification:** §48.4 `CG1-02` (L11473) reads: `"The slope gate applies only when the last three local orders agree within 0.2; dropped pre-asymptotic levels are recorded in the case record | PD-04 T-ladder: the global fit 1.81 must be rejected / local orders 2.00, 2.00 qualify"`. `PD-04` (§48.1 L11361) gives `"T local orders 0.66, 1.22, 2.71, 2.00, 2.00; global fit 1.81"`. Recomputed with `python3`: `max([2.71, 2.00, 2.00]) - min([2.71, 2.00, 2.00]) = 0.71 > 0.2`, whereas the last two local orders (derived from the last three refinement levels) `[2.00, 2.00]` have spread `0.0 <= 0.2`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §48.4 `CG1-02` row (L11473):
    - Current: `The slope gate applies only when the last three local orders agree within 0.2;`
    - Replacement: `The slope gate applies only when the local orders of the last three refinement levels (the last two consecutive local orders) agree within 0.2 (beads R1);`
- **`br` changes:** `BD-058` (`fc-bd-058-f90`): remove the §48.4 mismatch note in `## OPEN items and defaults in force`. No Done-when change; no edge change.

---

### R1P-033 — `BD-450` (M0) e2e requires M1 plateau bracket (`BD-116`) and `G-RUNG-06` (`BD-117`)
- **Sources:** `cc_b1`, `BD-450`, `P61-5`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 1 (`e2e:` stage or input provider not an ancestor — §56.7 rule 3)
- **Verification:** `BD-450` (M0, L13763) ends: `"e2e: \`J0-network\`/network writes the plateau bracket's \`GrantSet\` (one \`RankGrant\`, no contrast or threshold grant) and its policy fingerprint in JSON-lines"`. The plateau bracket is an M1 output of `fchem-rung-network` (`BD-115`/`BD-116`, ADR-016.3), `BD-065` keeps network stages `Absent` at M0 (§37.4), and `GR-2` requires a passed rank-agreement record (`G-RUNG-06`, `BD-117`, M1).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.3 `BD-450` (L13763):
    - Current: `e2e: \`J0-network\`/network writes the plateau bracket's \`GrantSet\` (one \`RankGrant\`, no contrast or threshold grant) and its policy fingerprint in JSON-lines`
    - Replacement: `e2e: an integration test over a fixture \`J0-network\`/network \`SlotClaim\` with a test-only policy fingerprint and fixture rank-agreement record writes its \`GrantSet\` (one \`RankGrant\`, no contrast or threshold grant) and policy fingerprint in JSON-lines (BD-116/BD-117 rerun on the live M1 plateau bracket; beads R1)`
- **`br` changes:** `BD-450` (`fc-bd-450-bes`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. Note the M1 rerun in `BD-116` (`fc-bd-116-g1o`) / `BD-117` (`fc-bd-117-r78`) bodies. No edge change.

---

### R1P-034 — `BD-450` tests `IR-2` / `GR-7` `Verified` enclosures without `BD-050` (`fchem-admit`) as an ancestor
- **Sources:** `cc_b1`, `BD-450`, `P61-6` (with `cc_b1` note correcting `BD-050` to WP-06)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency)
- **Verification:** `BD-450` (L13763, WP-05, `fchem-claim`, deps `BD-047, BD-059`) tests `"IR-2 orders a pair only when simultaneous intervals at z = 2.2414, or two Verified enclosures under one convention, are disjoint"`. `BD-050` (`fchem-admit`, WP-06) is not an ancestor of `BD-450` (and adding `BD-450 → BD-050` would add WP-06 to WP-05's §55.1 draws-on AND would invert the crate layering in §44.2 row 10 where `fchem-admit` depends on `fchem-claim`!). Because `fchem-claim` owns the `ClaimAdmissionHandle` / verified-enclosure proof type (constructed only by `fchem-admit` in production), `BD-450` tests IR-2 and GR-7 using a crate-internal test-only verified-enclosure fixture, and `BD-075` (which has both `BD-050` and `BD-450` as ancestors) exercises live `fchem-admit`-issued handles.
- **Disposition:** `Accept with correction` (reword rather than adding cross-WP/inverted-layer edge `BD-450 → BD-050`)
- **Exact edit (plan):**
  - §56.3 `BD-450` (L13763):
    - Current: `or two \`Verified\` enclosures under one convention, are disjoint;`
    - Replacement: `or two \`Verified\` enclosures under one convention — tested with a crate-internal test fixture here since \`fchem-admit\` depends on \`fchem-claim\` (§44.2) and checked against live K-VER handles at BD-075 — are disjoint (beads R1);`
- **`br` changes:** `BD-450` (`fc-bd-450-bes`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### Unit` / `## Inputs from dependencies`. `BD-075` (`fc-bd-075-p0b`): note the live K-VER handle / `BD-450` interop check. No edge change.

---

### R1P-035 — `BD-060` (M0) requires a recomputed OC record before M1 `CGR-80` (`BD-505`) exists
- **Sources:** `cc_b1`, `BD-060`, `P61-7`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency)
- **Verification:** `BD-060` (M0, L13764, dep `BD-059`) requires `"passes a tightening that keeps a decade above the enclosure and a statistical change with its recomputed OC record (§48.13; R6X review, R04)"`. `BD-505` (CGR-80 OC-envelope driver) sits in M1 (§56.4 L13851), below `BD-060` in table order (so an edge `BD-060 → BD-505` would be backward and cross M0→M1). Recomputing §48.13's exact binomial fixture (`n = 500`, `p_0 = 0.01`, `p_1 = 0.03`, `K ≤ 11` → `0.0052080443` / `0.8193`; `K ≤ 5` → `0.3840378682`; `K ≤ 12` → `0.7362`; `n = 1000`, `K ≤ 18` → `0.0069` / `0.9881`) directly inside `BD-060`'s CGR-05 test satisfies M0 without waiting on `BD-505`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.3 `BD-060` (L13764):
    - Current: `and a statistical change with its recomputed OC record (§48.13; R6X review, R04);`
    - Replacement: `and a statistical change with its recomputed OC record (exact-binomial recomputation inside the CGR-05 test at M0 per §48.13, generalized to BD-505's CGR-80 driver at M1; R6X review, R04; beads R1);`
- **`br` changes:** `BD-060` (`fc-bd-060-qlc`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design`. No edge change.

---

### R1P-036 — `CGO-03` owner column omits `fchem-vv` (`BD-061`), which makes `CGO-03` live at M0
- **Sources:** `cc_b1`, `BD-061`, `P61-8`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner or register mismatch)
- **Verification:** `BD-061` (`fchem-vv`, M0, L13765, deps `BD-058, BD-026`) requires `"CGO-01…04 fail PD-60…63"`. Yet §48.11 `CGO-03` (L11601) lists owners `` `fchem-packs`, `fchem-rung-md` `` only (neither is an ancestor of `BD-061`; `fchem-rung-md` is M3). Adding `` `fchem-vv` (check driver) `` clarifies that `BD-061` builds and proves the driver on its `PD-62` fixture while `fchem-packs` and `fchem-rung-md` supply parameter records when their parameter files land.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §48.11 `CGO-03` row (L11601):
    - Current: `` | CGO-03 | Parameter transcription | `fchem-packs`, `fchem-rung-md` | ``
    - Replacement: `` | CGO-03 | Parameter transcription | `fchem-vv` (driver, M0 fixture), `fchem-packs`, `fchem-rung-md` (beads R1) | ``
- **`br` changes:** `BD-061` (`fc-bd-061-qny`): remove owner mismatch caveat in `## Scope`. No Done-when change; no edge change.

---

### R1P-037 — §5 `NS-02` dates `J-B-02` refusal journey to M1 instead of M0
- **Sources:** `cc_b1`, `BD-066`, `P61-10`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — stale phase date)
- **Verification:** §5 `NS-02` (L793) reads `"M1 refusal journey; M2 screen on the D-003 data branch..."`, contradicting `G-WEDGE-00` row 7 (§37.5 L8348: `"J-B-01's stoichiometry stage and J-B-02 run on every merge with fresh receipts"`) and `BD-066` (M0, L13776: `"Coating refusal journey (J-B-02)"`). At M1 `BD-131` moves `J-B-02` onto the gym harness.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §5 `NS-02` row (L793):
    - Current: `M1 refusal journey; M2 screen on the D-003 data branch`
    - Replacement: `M0 refusal journey (BD-066; on the gym harness from M1, BD-131); M2 screen on the D-003 data branch (beads R1)`
- **`br` changes:** `BD-066` (`fc-bd-066-0dn`): remove the §5 `NS-02` discrepancy note. No Done-when change; no edge change.

---

### R1P-038 — `BD-066` (M0) cites M1 gate `G-CLM-06`
- **Sources:** `cc_b1`, `BD-066`, `P61-11`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency — §56.7 rule 3 M0→M1 gate reference)
- **Verification:** `BD-066` (M0, L13776) requires `"the fix is resolvable (G-CLM-06 fixture)"`. In §7.7 (L1505) and §50.2 (L12162), `G-CLM-06` is an **M1** gate (`BD-502`) requiring `ObservabilityReport` discrimination checks and `PD-187`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.3 `BD-066` (L13776):
    - Current: `the fix is resolvable (G-CLM-06 fixture);`
    - Replacement: `the fix is resolvable: every cited \`PROT-*\` id is registered and the plan is a well-formed \`EvidenceActionPlan::Actions\` (full G-CLM-06 runs from M1 in BD-502; beads R1);`
- **`br` changes:** `BD-066` (`fc-bd-066-0dn`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### Gate arms, planted defects and honest controls`. No edge change.

---

### R1P-039 — `OPEN-RUNG-17` default ("only the timing half runs") vs `BD-119`/`BD-402`/`BD-120` build and test scope
- **Sources:** `cc_b1`, `BD-072`, `QUESTION BD-072`; `cc_b3`, `BD-119`, `Question BD-119` (merged duplicate)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — default boundary ambiguity)
- **Verification:** §53.1 `OPEN-RUNG-17` (L12588) default reads: `"ADR-016.8 (§44.3): the off-graph probe \`probes/w7-md-pilot/\`, which nothing depends on and which expires at the month-12 K2 decision; until the operator confirms, only the timing half runs (the X-B2-1 kernel receipt)"`, and `BD-072` (L13782) repeats `"(only the pilot's timing half runs until confirmed)"`. Because `BD-119`, `BD-402` and `BD-120` descend from `BD-072` and §56.0 rule 6 states an owner-ruling bead never blocks a build bead that the default allows, the text leaves ambiguous whether `BD-119`/`BD-402` code and unit/liveness tests may land under the default, or only `BD-120`'s production density run is held.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §53.1 `OPEN-RUNG-17` row (L12588):
    - Current: `until the operator confirms, only the timing half runs (the X-B2-1 kernel receipt)`
    - Replacement: `until the operator confirms, only the timing half runs (the X-B2-1 kernel receipt): probe engine code and unit/liveness tests (BD-119, BD-402) may land inside \`probes/w7-md-pilot/\`, while production NVT/NPT density runs (BD-120) and any W7 descriptor are withheld until confirmation (beads R1)`
- **`br` changes:** `BD-072` (`fc-bd-072-1iv`), `BD-119` (`fc-bd-119-cnj`), `BD-402` (`fc-bd-402-oqq`), `BD-120` (`fc-bd-120-h2g`): remove ambiguity `[U]` notes in `## OPEN items and defaults in force`. No Done-when change; no edge change.

---

### R1P-040 — `BD-601` requires allocator-grant matching (`BD-602` not an ancestor) and M0 lead-time actuals comparison
- **Sources:** `cc_b1`, `BD-601`, `P61-12` & `QUESTION BD-601`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency) & 7 (wording — M0 vs M1 timing)
- **Verification:** `BD-601` (M0, L13786, WP-37, deps `BD-600, BD-070`) reads `"runner slots match allocator grants, and lead-time forecasts are compared with actuals at phase review"`. First, the allocator is `BD-602` (L13708, WP-24), which is not an ancestor of `BD-601`, and an edge `BD-601 → BD-602` would add `WP-24` to `WP-37`'s §55.1 draws-on; meanwhile `BD-075` has both `BD-601` and `BD-602` (via `BD-030 → BD-063 → BD-075`) as ancestors. Second, §54.16 item 1 (L13285) says `"calibrate from observed operation durations and compare predicted vs. observed lead times at each phase review from M1"`, creating an M0-vs-M1 wording seam with `BD-601`.
- **Disposition:** `Accept with correction` (reword `BD-601` to reconcile against declared `HostCapacity`/`ResourceContract` schemas and defer live `BD-602` allocator reconciliation to `BD-075`, avoiding a cross-WP edge)
- **Exact edit (plan):**
  - §56.3 `BD-601` (L13786):
    - Current: `runner slots match allocator grants, and lead-time forecasts are compared with actuals at phase review;`
    - Replacement: `runner slots reconcile with the declared \`HostCapacity\` and \`ResourceContract\` schema (reconciled against BD-602's live allocator at BD-075), and lead-time forecasts are compared with available M0 actuals at G-WEDGE-00 with calibration from M1 (§54.16 item 1; beads R1);`
- **`br` changes:** `BD-601` (`fc-bd-601-bsd`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## OPEN items and defaults in force`. `BD-075` (`fc-bd-075-p0b`): add live `BD-601`/`BD-602` runner-slot reconciliation check in `## Evidence required to close`. No edge change.

---

### R1P-041 — `BD-075` Done-when says "Rows 1–9 of §37.5 PASS", stricter than §37.5's named fallbacks for rows 4 and 5
- **Sources:** `cc_b1`, `BD-075`, `P61-13`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — contradiction with §37.5)
- **Verification:** `BD-075` (§56.3 L13787) begins: `"Rows 1–9 of §37.5 PASS with fresh receipts;"`. By contrast, §37.5 (L8327) states: `"An exit holds only when **every** row for its gate holds with fresh receipts (INV-WEDGE-04). A row with a named fallback may exit on that fallback, stated in the gate record"`, and G-WEDGE-00 rows 4 and 5 (L8345–L8346) carry named fallbacks (`"target miss recorded"` and `"KILL-WEDGE-01 fires above 90 s"`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.3 `BD-075` (L13787):
    - Current: `Rows 1–9 of §37.5 PASS with fresh receipts;`
    - Replacement: `Rows 1–9 of §37.5 hold with fresh receipts (rows with fallback \`none\` PASS; rows 4 and 5 PASS or exit on their named fallback, stated in the gate record and never written as PASS; §37.5; beads R1);`
- **`br` changes:** `BD-075` (`fc-bd-075-p0b`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Evidence required to close`. No edge change.

---

### R1P-042 — 14-day `G-SUB-06` first-receipt clock (§44.2 vs §56.0 rule 3) and `"all"` in row 27 (`BD-107`)
- **Sources:** `cc_b2`, `BD-076`, `Q01` (`Q1`); `cc_b2`, `BD-107`, `Q15` (`Q2`) (merged)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — ambiguity)
- **Verification:** §44.2 (L10399–L10400) reads: `"First receipt" names the journey that must list the crate within 14 days of creation.` Meanwhile §56.0 rule 3 (L13490–L13491) reads: `The journey bead that composes the stage reruns the same check inside the journey; the crate must then appear in crates_exercised within 14 days (G-SUB-06).` Also §44.2 row 27 (`fchem-cli`, L10433) and `BD-107` (L13850) list `First receipt: all` without specifying which journeys count at M1.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §44.2 (L10399–L10400):
    - Current: `"First receipt" names the journey that must list the crate within 14 days of creation.`
    - Replacement: `"First receipt" names the journey that must list the crate in \`crates_exercised\` within 14 days of crate creation (G-SUB-06; KILL-WEDGE-10); "all" means every journey present in \`data/journeys/\` at that phase (at M1: \`J0-touch\`, \`J0-network\`, \`j-b-02-coating-refusal\`; beads R1).`
  - §56.0 rule 3 (L13490–L13491):
    - Current: `The journey bead that composes the stage reruns the same check inside the journey; the crate must then appear in \`crates_exercised\` within 14 days (G-SUB-06).`
    - Replacement: `The journey bead that composes the stage reruns the same check inside the journey so the crate appears in \`crates_exercised\` within 14 days of crate creation (§44.2; G-SUB-06; beads R1).`
- **`br` changes:** `BD-076` (`fc-bd-076-o20`) and `BD-107` (`fc-bd-107-pzd`): remove ambiguity notes in `## OPEN items and defaults in force`. No Done-when change; no edge change.

---

### R1P-043 — `BD-077` frame-decode and `Hello` version-mismatch refusals have no §29.6 codes, and WK row omits `fchem-wire`
- **Sources:** `cc_b2`, `BD-077`, `P01` (`P1`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 3 (refusal named with no §29.6 code) & 6 (owner mismatch)
- **Verification:** `BD-077` (§56.4 L13796) requires `"trailing bytes, a bad hash and an unknown kind refused"` and `"FCHEM-WK-FRAME-LIMIT"`, and §43.6 rule 6 (L10305) requires `"A version mismatch is refused at Hello"`. Yet §29.6 WK row (L6399) lists only `-NOT-ADMITTED`, `-STACK-MISMATCH`, `-SEAL-MISMATCH`, `-UNSUPPORTED-ASSAY`, `-DETERMINISM-UNMET`, `-BUDGET`, `-CRASH-REPEAT`, `-SESSION-STALE`, `-FRAME-LIMIT`, `-ATTESTATION`, omitting codes for malformed frames (trailing bytes, bad hash, unknown kind) and `Hello` version mismatch, AND its owner cell (`fchem-fsim-client`, `fchem-fsim-worker`; `fchem-claim` and `fchem-gym`...) omits `fchem-wire`!
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §29.6 WK row (L6399):
    - Current owners: `` `fchem-fsim-client`, `fchem-fsim-worker`; `fchem-claim` and `fchem-gym` raise `-NOT-ADMITTED` for continuum-backed claims and verdicts ``
    - Replacement owners: `` `fchem-wire` (-FRAME-LIMIT, -FRAME-MALFORMED, -VERSION-MISMATCH), `fchem-fsim-client`, `fchem-fsim-worker`; `fchem-claim` and `fchem-gym` raise `-NOT-ADMITTED` for continuum-backed claims and verdicts (beads R1) ``
    - Append to Codes cell: ` · -FRAME-MALFORMED (trailing bytes, bad frame hash or unknown request kind, §43.6; beads R1) · -VERSION-MISMATCH (FCHEMWK protocol or schema version mismatch at Hello, §43.6 rule 6; beads R1)` (add Appendix K rows and recount §29.6 totals in Phase B).
  - §43.6 rule 6 (L10305):
    - Current: `6. **Version mismatch.** A version mismatch is refused at \`Hello\`.`
    - Replacement: `6. **Version mismatch.** A version mismatch is refused at \`Hello\` with \`FCHEM-WK-VERSION-MISMATCH\` (beads R1).`
  - §56.4 `BD-077` (L13796):
    - Current: `trailing bytes, a bad hash and an unknown kind refused;`
    - Replacement: `trailing bytes, a bad hash and an unknown kind refused (\`FCHEM-WK-FRAME-MALFORMED\`, and \`Hello\` version mismatch refused \`FCHEM-WK-VERSION-MISMATCH\`; beads R1);`
- **`br` changes:** `BD-077` (`fc-bd-077-92g`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Failure modes and refusals`. No edge change.

---

### R1P-044 — `BD-079` says "every refusal carries an `FCHEM-WK-*` code" alongside `FCHEM-PROT-OUT-OF-BAND`
- **Sources:** `cc_b2`, `BD-079`, `Q02` (`Q2`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — apparent contradiction & mapping to existing `PROT` codes)
- **Verification:** `BD-079` (§56.4 L13798) states both `"its ViscoError::OutOfBand (:80) mapped to FCHEM-PROT-OUT-OF-BAND"` and `"every refusal carries an FCHEM-WK-* code"`, and notes `TemperatureShift::evaluate` (refusing outside calibration band) and `shift_lowered` (refusing `< 2` verification points) without specifying their codes. Under §43.2, protocol/transport refusals carry `FCHEM-WK-*` while completed scientific domain refusals inside `ScientificResult` carry their `FCHEM-PROT-*` code; existing §29.6 codes `-OUT-OF-BAND` and `-TTS-INVALID` cover both `TemperatureShift` cases cleanly without minting new codes.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-079` (L13798):
    - Current: `every refusal carries an \`FCHEM-WK-*\` code.`
    - Replacement: `every transport or request-level refusal carries an \`FCHEM-WK-*\` code, while domain-refused scientific outcomes return a completed \`ScientificResult\` with their \`FCHEM-PROT-*\` code (\`TemperatureShift::evaluate\` out of calibration band → \`FCHEM-PROT-OUT-OF-BAND\`; \`shift_lowered\` with < 2 verification points → \`FCHEM-PROT-TTS-INVALID\`; beads R1).`
- **`br` changes:** `BD-079` (`fc-bd-079-qei`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Failure modes and refusals`. No edge change.

---

### R1P-045 — `BD-183` names `fchem` internal exec mode before `fchem-cli` (`BD-107`/`BD-108`) exists
- **Sources:** `cc_b2`, `BD-183`, `Q03` (`Q3`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency)
- **Verification:** `BD-183` (§56.4 L13800, WP-24, deps `BD-075, BD-030`) begins: `"Every kernel that is not bounded by construction runs in a child (fchem internal exec mode, or the worker), whatever its estimate (§46.6 rule 5)"`. `fchem` (`fchem-cli`, `BD-107`/`BD-108`, L13850–L13851) sits downstream of `BD-183`, so `BD-183` cannot invoke `fchem` directly.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-183` (L13800):
    - Current: `Every kernel that is not bounded by construction runs in a child (\`fchem\` internal exec mode, or the worker), whatever its estimate (§46.6 rule 5);`
    - Replacement: `Every kernel that is not bounded by construction runs in a child (\`fchem\` internal exec mode once BD-108 lands, or the worker; tested here with fixture child binaries in \`fchem-runtime\`), whatever its estimate (§46.6 rule 5; beads R1);`
  - §56.4 `BD-108` (L13851): note `fchem`'s internal child-exec mode entry point wired to `BD-183`'s launcher (combined with `R1P-073`).
- **`br` changes:** `BD-183` (`fc-bd-183-yhd`) and `BD-108` (`fc-bd-108-lhk`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design`. No edge change.

---

### R1P-046 — `BD-081` cites `CG4-03` (`PD-36`), whose §48.7 owners (`fchem-gym`, `fchem-ledger`) are not ancestors
- **Sources:** `cc_b2`, `BD-081`, `P02` (`P2`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner or register mismatch) & 2 (missing dependency)
- **Verification:** `BD-081` (§56.4 L13802, WP-26, `fchem-fsim-client`/`worker`) cites `"PD-36 fails; G-VV-CG4-03 and CG4-04"`. Yet §48.7 `CG4-03` (L11532) lists owners `` `fchem-gym`, `fchem-ledger` `` (`BD-094`/`BD-095` and `BD-083`/`BD-084`/`BD-607`, none ancestors of `BD-081`), and `PD-36` is `"a cancelled run that emits a SlotClaim"` (emitted by `fchem-gym`, with tombstones written by `fchem-ledger`). Meanwhile `BD-607` (L13825, `fchem-gym` + `fchem-ledger`, with `BD-081` and `BD-084` as ancestors) already owns `PD-200` under `CG4-03`! Adding `fchem-fsim-client` to `CG4-03` for the client boundary (unfinished worker items carry no scientific output, `INV-WK-11`) and assigning `PD-36`'s `SlotClaim` / ledger-tombstone arm to `BD-607` fixes both ownership and ancestry with zero cross-WP edges.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §48.7 `CG4-03` row (L11532):
    - Current: `` | CG4-03 | Cancelled partials are NoClaim | `fchem-gym`, `fchem-ledger` | ``
    - Replacement: `` | CG4-03 | Cancelled partials are NoClaim | `fchem-fsim-client` (worker-boundary partial suppression), `fchem-gym`, `fchem-ledger` (beads R1) | ``
  - §56.4 `BD-081` (L13802):
    - Current: `PD-36 fails; G-VV-CG4-03 and CG4-04;`
    - Replacement: `G-VV-CG4-03 (client-boundary arm: unfinished items emit no scientific result, INV-WK-11; PD-36's \`SlotClaim\` and ledger-tombstone arm runs in BD-607) and CG4-04 (beads R1);`
  - §56.4 `BD-607` (L13825):
    - Current: `planted: PD-200, an ensemble reporting its completed half as the full estimate, fails;`
    - Replacement: `planted: PD-36 (a cancelled run emitting a \`SlotClaim\` instead of a ledger tombstone; CG4-03) and PD-200 (an ensemble reporting its completed half as the full estimate) fail (beads R1);`
- **`br` changes:** `BD-081` (`fc-bd-081-xgi`) and `BD-607` (`fc-bd-607-n0p`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### Gate arms, planted defects and honest controls`. No edge change.

---

### R1P-047 — §29.6 SUB row omits `-STORE-UNQUALIFIED` from `fchem-ledger`'s owned codes (`BD-084`)
- **Sources:** `cc_b2`, `BD-084`, `P03` (`P3`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner or register mismatch)
- **Verification:** `BD-084` (§56.4 L13810, `fchem-ledger`) states: `"the writer refuses FCHEM-SUB-STORE-UNQUALIFIED on a store the registry does not list"`. Yet §29.6 SUB row (L6401) reads: `` `fchem-runtime`; `fchem-cli` and its daemon `fchemd`; `fchem-ledger` (-STORE-RESTORE-INCOMPLETE) ``, naming `fchem-ledger` only for `-STORE-RESTORE-INCOMPLETE` (and `fchemd` `BD-109` does not exist yet at `BD-084`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §29.6 SUB row (L6401):
    - Current: `` `fchem-ledger` (-STORE-RESTORE-INCOMPLETE) ``
    - Replacement: `` `fchem-ledger` (-STORE-UNQUALIFIED, -STORE-RESTORE-INCOMPLETE; beads R1) ``
- **`br` changes:** `BD-084` (`fc-bd-084-d2e`): remove owner-column mismatch caveat. No Done-when change; no edge change.

---

### R1P-048 — §29.7 assigns `fchem store checkpoint` / `restore --verify` CLI verbs to `BD-675` before `fchem-cli` exists
- **Sources:** `cc_b2`, `BD-675`, `P04` (`P4`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency)
- **Verification:** §29.7 (L6486) reads: `"BD-675 adds \`fchem store checkpoint\` and \`fchem store restore --verify\` in M1 using the §42.8 qualified store and writer"`, and `BD-607` (L13825) references `"BD-675's \`fchem store restore --verify\`"`. Yet `BD-675` (L13811, `fchem-ledger`, dep `BD-084`) sits above `fchem-cli` (`BD-107`/`BD-108`/`BD-109`), and Python ancestry verification shows `BD-675` is NOT an ancestor of `BD-108` (`False`) whereas `BD-675` IS a direct dependency of `BD-109` (`Depends on: BD-108, BD-084, BD-675`, `True`!). Therefore `BD-675` adds the `fchem-ledger` checkpoint/restore APIs, and `BD-109` (not `BD-108`, correcting `cc_b2`'s proposed verb home!) exposes `fchem store checkpoint` and `fchem store restore --verify` on the CLI/daemon!
- **Disposition:** `Accept with correction` (wire the CLI verbs in `BD-109`, which depends directly on `BD-675`, rather than `BD-108`, where `BD-675` is not an ancestor; also align `BD-607` L13825)
- **Exact edit (plan):**
  - §29.7 (L6486):
    - Current: `**DESIGN. Program recovery (R6X review, E20).** BD-675 adds \`fchem store checkpoint\` and`
    - Replacement: `**DESIGN. Program recovery (R6X review, E20).** BD-675 adds the checkpoint and verified-restore operations to \`fchem-ledger\`, and BD-109 exposes them as \`fchem store checkpoint\` and (beads R1)` (keeping `\`fchem store restore --verify\` in M1 using the §42.8 qualified store and writer` directly following on L6487).
  - §56.4 `BD-607` (L13825):
    - Current: `restore through BD-675's \`fchem store restore --verify\` and reconcile it`
    - Replacement: `restore through BD-675's verified restore (exposed as \`fchem store restore --verify\` in BD-109; beads R1) and reconcile it`
  - §56.4 `BD-109` (L13852):
    - Current: `admin verbs owner-CLI only;`
    - Replacement: `admin verbs owner-CLI only, exposing BD-675's \`fchem store checkpoint\` and \`fchem store restore --verify\` (beads R1);`
- **`br` changes:** `BD-675` (`fc-bd-675-7cf`), `BD-607` (`fc-bd-607-n0p`), `BD-109` (`fc-bd-109-2qt`): update `## Done when (plan text, verbatim)` (for `BD-607`, `BD-109`), acceptance item 1, and `## Scope` / `## Design`. No edge change.

---

### R1P-049 — WP-18 (`fchem-protocol`) cites `CG3-05`, whose §48.6 owners omit `fchem-protocol`
- **Sources:** `cc_b2`, `BD-085`, `P05`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner or register mismatch)
- **Verification:** WP-18 (§55.1 L13420) lists `"G-VV-CG2-01, CG3-05, -10"` in Exit gates, and `BD-089` (WP-18, L13816) tests `"CG3-05 and CG3-10 relations pass"`. Yet §48.6 `CG3-05` (L11511) lists owners `` `fchem-rung-meso`; worker over `TemperatureShift` `` only, omitting `fchem-protocol`. Adding `fchem-protocol` (TTS card/refusal boundary) harmonizes §55.1, §48.6 and `BD-089` (and supports `R1P-108` / `BD-136 P2`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §48.6 `CG3-05` row (L11511):
    - Current: `` | CG3-05 | Time–temperature superposition | `fchem-rung-meso`; worker over `TemperatureShift` | ``
    - Replacement: `` | CG3-05 | Time–temperature superposition | `fchem-protocol` (TTS card boundary, M1); worker over `TemperatureShift` (M1); `fchem-rung-meso` (M2; beads R1) | ``
- **`br` changes:** `BD-085` (`fc-bd-085-hxz`): list `CG3-05` as owned for the card boundary. No Done-when change; no edge change.

---

### R1P-050 — `BD-086` `protocol.check` refusal for missing `StateEffect` or unjustified `NonPerturbing` has no §29.6 code
- **Sources:** `cc_b2`, `BD-086`, `P06`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 3 (refusal named with no §29.6 code)
- **Verification:** `BD-086` (§56.4 L13813) requires `"every card carries §24.3's full StateEffect schema, and protocol.check refuses a card without one or a NonPerturbing flow without its justification (R6X review, ED-23; R7 review)"`, and §24.3 (L5017, L5032) requires `NonPerturbing` to carry its justification. Neither §29.6 PROT tables (L6357–L6361, L6397) nor §24.3 assigns a code (`-SPECIMEN-FIELD [201]` is for missing specimen representation fields, not `ProtocolCard.state_effect`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §29.6 PROT row (L6397): append ` · -STATE-EFFECT (a \`ProtocolCard\` missing §24.3's \`StateEffect\` schema or declaring \`NonPerturbing\` without justification, §24.3, G-PROT-03; beads R1)` to the Codes cell (add Appendix K row and update §29.6 counts in Phase B).
  - §24.3 (L5032): cite `(\`FCHEM-PROT-STATE-EFFECT\`; beads R1)` beside `NonPerturbing carries its justification`.
  - §56.4 `BD-086` (L13813):
    - Current: `and \`protocol.check\` refuses a card without one or a \`NonPerturbing\` flow without its justification (R6X review, ED-23; R7 review);`
    - Replacement: `and \`protocol.check\` refuses a card without one or a \`NonPerturbing\` flow without its justification (\`FCHEM-PROT-STATE-EFFECT\`; R6X review, ED-23; R7 review; beads R1);`
- **`br` changes:** `BD-086` (`fc-bd-086-vkw`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Failure modes and refusals`. No edge change.

---

### R1P-051 — `BD-086` is a code bead with no `e2e:` stage
- **Sources:** `cc_b2`, `BD-086`, `P07`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 5 (code bead with no `e2e:` stage)
- **Verification:** `BD-086` (§56.4 L13813, `kind:code`, `fchem-protocol`) ends `"a mutated card refuses"` with no `e2e:` tag (§56.0 rule 3, L13491).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-086` (L13813):
    - Current: `a mutated card refuses`
    - Replacement: `a mutated card refuses (\`FCHEM-PROT-MUTATED\` [105]); e2e: \`J0-touch\`/protocol cards (\`protocol.check\` over \`data/journeys/j-a-01-touch/protocols.toml\`), JSON-lines log (beads R1)`
- **`br` changes:** `BD-086` (`fc-bd-086-vkw`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-052 — `BD-087` omits provider-trait injection design (`INV-PROT-01`) and `e2e:` stage
- **Sources:** `cc_b2`, `BD-087`, `Q04`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 5 (code bead with no `e2e:` stage) & 7 (wording)
- **Verification:** `BD-087` (§56.4 L13814, `kind:code`, `fchem-protocol`) reads: `` `oscillatory_sweep`, `thermal_scan`, `contact_transient`, `load_unload`, with no constitutive law inside (INV-PROT-01); G-PROT-02 fails a planted eighth kernel and a `PROT-*` name in source ``. §44.2 row 18 (L10424) prevents `fchem-protocol` from depending on `fchem-fsim-client`, so kernels must take injected provider traits supplied by the composition root (`fchem-gym`, `BD-095`), refusing `FCHEM-PROT-NO-PHYSICS` when absent; additionally, `BD-087` has no `e2e:` tag (§56.0 rule 3).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-087` (L13814):
    - Current: `G-PROT-02 fails a planted eighth kernel and a \`PROT-*\` name in source`
    - Replacement: `kernels take injected provider traits supplied by the composition root (\`fchem-gym\`, BD-095), refusing \`FCHEM-PROT-NO-PHYSICS\` when absent; G-PROT-02 fails a planted eighth kernel and a \`PROT-*\` name in source; e2e: \`J0-touch\`/initial-touch kernel fixture over an injected provider, JSON-lines log (beads R1)`
- **`br` changes:** `BD-087` (`fc-bd-087-s99`): update `## Done when (plan text, verbatim)`, acceptance item 1, `## Design`, and `### End-to-end journey check`. No edge change.

---

### R1P-053 — `BD-089` e2e names "the `J0-touch` DSC stage", absent from §38.8's `J0-touch` stage table
- **Sources:** `cc_b2`, `BD-089`, `P08`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — stage mismatch)
- **Verification:** `BD-089` (§56.4 L13816) ends: `"e2e: the J0-touch DSC stage logs window, tail bound and gain term in JSON-lines"`. §38.8's `J0-touch` stage table (L8788–L8800, stages 1–11: Load, Identity, Recipe, Latent budget, Worker request, Worker evaluation, Initial touch, Sustained absorption, Null arms, Verdicts, Passport and receipt) has no stage named `DSC`; the GF-02a synthetic PCM card is introduced in stage 2 (`Identity`, L8791) and evaluated under `PROT-DSC-01`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-089` (L13816):
    - Current: `e2e: the J0-touch DSC stage logs window, tail bound and gain term in JSON-lines`
    - Replacement: `e2e: the \`J0-touch\`/identity GF-02a synthetic PCM card run through \`PROT-DSC-01\` logs window, tail bound and gain term in JSON-lines (beads R1)`
- **`br` changes:** `BD-089` (`fc-bd-089-ysp`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-054 — `BD-089` exercises worker-backed `CG3-05` / through-Tg arms with no `KILL-WK-03` or `No-runner` form
- **Sources:** `cc_b2`, `BD-089`, `P09`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — missing fallback branch forms)
- **Verification:** `BD-089` (§56.4 L13816, dep `BD-088`) runs `CG3-05` (`TemperatureShift` in worker; `fchem-rung-meso` is M2) and through-Tg DMA sweeps (`thermovisco`), yet unlike its predecessor `BD-088` (L13815) it omits `**KILL-WK-03 form**` and `**No-runner form**`. Ancestry check: `BD-016` and `BD-183` are ancestors of `BD-089` (via `BD-088 → BD-081`), while `BD-082` is NOT an ancestor of `BD-089`. Per `check_beads_dag.py` (L233–L264), adding `**KILL-WK-03 form**` and `**No-runner form**` to `BD-089` requires simultaneously adding `BD-089` to `BD-016`'s KILL-WK-03 list (L13678), `§56.1` form count (L13586: 15 → 16 forms; combined with any other form additions in Phase B), and `§56.7 item 5`'s no-runner list (L14152–L14153), and NOT to `BD-082`'s miss list.
- **Disposition:** `Accept with correction` (include the mandatory synchronized updates to `BD-016`, `§56.7 item 5`, and `§56.1` form count so `check_beads_dag.py` stays green)
- **Exact edit (plan):**
  - §56.4 `BD-089` (L13816): append `. **KILL-WK-03 form** (G-WK-00 failure branch, BD-016) and **No-runner form** (BD-183's host-availability record): card-boundary refusals, closed-form CG3-10/PD-181 and CGX-08/PD-51 arms run and pass; worker-backed arms (through-Tg \`thermovisco\` sweep and worker CG3-05) are deferred with BD-079 on G-WK-00 failure and recorded \`Unavailable\` and deferred under no-runner (beads R1)`
  - §56.2 `BD-016` (L13678): insert `BD-089, ` between `BD-088, ` and `BD-097, ` in the KILL-WK-03 forms list.
  - §56.7 item 5 (L14152–L14153): insert `BD-089, ` between `BD-088, ` and `BD-097, ` in the no-runner forms list.
  - §56.1 (L13586): update G-WK-00 failure branch form count (verified by `check_beads_dag.py` in Phase B).
- **`br` changes:** `BD-089` (`fc-bd-089-ysp`) and `BD-016` (`fc-bd-016-i6s`): update `## Done when (plan text, verbatim)`, acceptance item 1, and branch-form sections. No edge change.

---

### R1P-055 — `BD-091` (`NULL-0`) replays through protocol kernels (`BD-087`), which is not an ancestor
- **Sources:** `cc_b2`, `BD-091`, `P10`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency)
- **Verification:** §25.5 (L5177) defines `NULL-0` as `Backend::Virtual{rung: Lookup} through the kernel; replay of the card at the protocol conditions`. Yet `BD-091` (§56.4 L13818, WP-19) has `Depends on: BD-090, BD-086`, omitting `BD-087` (L13814, WP-18, the four M1 kernels). Python graph check confirms: `BD-087` sits above `BD-091` in table order, WP-19 already draws on WP-18 in §55.1 (L13421), adding `BD-091 → BD-087` creates no cycle, causes zero §55.1 drift, leaves all branch projections green, and leaves all longest chain lengths unchanged (`BD-087` has depth much shorter than `BD-081` on the M1 chain).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-091` (L13818):
    - Current: `| BD-091 | Minimal arena: tasks, requirements, tri-state verdicts, NULL-0/1 | WP-19 | BD-090, BD-086 |`
    - Replacement: `| BD-091 | Minimal arena: tasks, requirements, tri-state verdicts, NULL-0/1 | WP-19 | BD-090, BD-086, BD-087 |`
  - §56.1 (L13517): update total edge count (batched in Phase B).
- **`br` changes:** `br dep add fc-bd-091-3eg fc-bd-087-s99`; update `## Inputs from dependencies` and remove the `NULL-0` missing-kernel default caveat in `BD-091` (`fc-bd-091-3eg`).

---

### R1P-056 — `BD-025` sets `fchem-ir` opcode ratchet `current` in row bead `BD-092` instead of code bead `BD-093`
- **Sources:** `cc_b2`, `BD-092`, `Q05`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner or register mismatch)
- **Verification:** `BD-025` (§56.3 L13695) reads: `` `fchem-ir` opcodes ceiling 8 (TARGET, §26.2; current set by BD-092) `` AND `` `current` changes only in the bead that adds the variant ``. `BD-092` (L13819) is a row bead carrying no logic (§56.0 rule 2), whereas `BD-093` (L13820) adds the v1 opcodes.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.3 `BD-025` (L13695):
    - Current: `` `fchem-ir` opcodes ceiling 8 (TARGET, §26.2; current set by BD-092) ``
    - Replacement: `` `fchem-ir` opcodes ceiling 8 (TARGET, §26.2; current 0 at M0/BD-092, raised to the v1 opcode count by BD-093; beads R1) ``
- **`br` changes:** `BD-025` (`fc-bd-025-m34`): update `## Done when (plan text, verbatim)` and acceptance item 1. `BD-092` (`fc-bd-092-qzy`) and `BD-093` (`fc-bd-093-jlb`): align ratchet note in `## Design`. No edge change.

---

### R1P-057 — Missing Five Explicits (`units`, `seeds`, `budgets`, `versions`) have no §29.6 code
- **Sources:** `cc_b2`, `BD-093`, `P11`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 3 (refusal named with no §29.6 code)
- **Verification:** `BD-093` (§56.4 L13820) requires `"an op missing units, seeds, budgets, versions or capabilities refuses"` and §29.3 (L6290) says `"fchem-ir admission refuses an op that lacks any of them"`. §29.6 (L6372) has `FCHEM-GYM-CAPABILITY` for missing capabilities only, with no code for missing units, seeds, budgets or versions (and §29.6 GYM row owners at L6396 omit `fchem-ir`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §29.6 GYM row (L6396):
    - Current owners: `` `fchem-gym`, `fchem-arena`; `fchem-vv` with `fchem-gym` (-COUPLING-UNDECLARED, -SALVAGE-UNREGISTERED, -EXTENSION-GAP, -REPLAY-INCOMPLETE); `fchem-claim` with `fchem-gym` (-TACK-BY-FRICTION) ``
    - Replacement owners: `` `fchem-gym`, `fchem-arena`, `fchem-ir` (-EXPLICIT-MISSING, -OPCODE-UNKNOWN, -CAPABILITY); `fchem-vv` with `fchem-gym` (-COUPLING-UNDECLARED, -SALVAGE-UNREGISTERED, -EXTENSION-GAP, -REPLAY-INCOMPLETE); `fchem-claim` with `fchem-gym` (-TACK-BY-FRICTION) (beads R1) ``
    - Append to Codes cell: ` · -EXPLICIT-MISSING (\`fchem-ir\`: an op missing one of the mandatory Five Explicits — \`units\`, \`seeds\`, \`budgets\` or \`versions\`, naming the missing Explicit; missing \`capabilities\` keeps \`FCHEM-GYM-CAPABILITY\`, §29.3; beads R1)` (add Appendix K row and recount §29.6 totals in Phase B).
  - §29.3 (L6290):
    - Current: `**DESIGN.** \`fchem-ir\` admission refuses an op that lacks any of them.`
    - Replacement: `**DESIGN.** \`fchem-ir\` admission refuses an op that lacks any of them (\`FCHEM-GYM-EXPLICIT-MISSING\` for units, seeds, budgets or versions; \`FCHEM-GYM-CAPABILITY\` for capabilities; beads R1).`
  - §56.4 `BD-093` (L13820): cite `FCHEM-GYM-EXPLICIT-MISSING` / `FCHEM-GYM-CAPABILITY` (combined with `R1P-058`).
- **`br` changes:** `BD-093` (`fc-bd-093-jlb`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Failure modes and refusals`. No edge change.

---

### R1P-058 — `BD-093` has no `e2e:` stage and leaves M1 v1 opcode set status unstated
- **Sources:** `cc_b2`, `BD-093`, `P12` & `Q06`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 5 (code bead with no `e2e:` stage) & 7 (wording)
- **Verification:** `BD-093` (§56.4 L13820, `kind:code`, `fchem-ir`) ends `"an op missing units, seeds, budgets, versions or capabilities refuses"` with no `e2e:` tag (§56.0 rule 3). Additionally, §26.2 (L5435–L5442) lists 8 opcodes including `exposure.apply` (M2 kernel `BD-152`) and `detect` (`BD-101`, downstream of `BD-093`) without stating how lowering behaves for ops whose target does not yet exist at `BD-093`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-093` (L13820):
    - Current: `lowering only to v1 opcodes under the ratchet; an op missing units, seeds, budgets, versions or capabilities refuses`
    - Replacement: `lowering only to the eight §26.2 v1 opcodes under the ratchet (an op whose target crate or kernel is absent in the current phase is admitted by schema and refused at lowering with its owner's typed refusal); an op missing units, seeds, budgets or versions refuses \`FCHEM-GYM-EXPLICIT-MISSING\` and missing capabilities refuses \`FCHEM-GYM-CAPABILITY\`; e2e: the \`J0-touch\` §26.2 study admitted, \`StudyId\` derived and lowered, JSON-lines log (beads R1)`
- **`br` changes:** `BD-093` (`fc-bd-093-jlb`): update `## Done when (plan text, verbatim)`, acceptance item 1, `## Design`, and `### End-to-end journey check`. No edge change.

---

### R1P-059 — §44.2 row 14 lists `FD-18` (`fs-rand`) on `fchem-rung-network` without marking it M2-only
- **Sources:** `cc_b2`, `BD-115`, `Q07`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording)
- **Verification:** §44.2 row 14 (L10419) lists `FD = 01, 02, 18` for `fchem-rung-network` (`Row = M1`), whereas ADR-016.3 confines M1 (`BD-115`/`BD-116`) to closed forms and defers kinetic MC (`fs-rand`, FD-18) to M2 (`BD-153`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §44.2 row 14 (L10419):
    - Current: `| 01, 02, 18 |`
    - Replacement: `| 01, 02, 18 (from M2, BD-153; beads R1) |`
- **`br` changes:** `BD-115` (`fc-bd-115-n70`): remove `[U]` caveat on `fs-rand`. No Done-when change; no edge change.

---

### R1P-060 — `G-GYM-15` (passport coverage) has no planted defect ID in §50.2
- **Sources:** `cc_b2`, `BD-094`, `P13`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 4 (gate with no planted defect)
- **Verification:** §50.2 `G-GYM-15` (L12191, `fchem-gym`, Month 6 (M1)) lists `Evidence = Journey receipts` and names NO planted defect ID, leaving `BD-094` (§56.0 rule 2(e)) and `BD-100` (§56.0 rule 4 / `CGR-06`) with no named PD to fail.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §50.2 `G-GYM-15` row (L12191):
    - Current: `| Journey receipts | Gate stays red (§29.6) |`
    - Replacement: `| Journey receipts; planted PD-543 (a journey-receipt number, ranking or verdict emitted without a \`fchem.passport.v1\` passport, or with > 3 promotion steps; beads R1) | Gate stays red (§29.6) |`
  - Appendix K (PD table): add `| PD-543 | a journey-receipt number, ranking or verdict emitted without a \`fchem.passport.v1\` passport, or with > 3 promotion steps | §50.2 (G-GYM-15; BD-100; beads R1) |`.
- **`br` changes:** `BD-094` (`fc-bd-094-99e`) and `BD-100` (`fc-bd-100-hqw`): cite `PD-543` in `## Design` / `### Gate arms, planted defects and honest controls`. No Done-when change; no edge change.

---

### R1P-061 — `BD-095` leaves "under the cap" unnamed and §26.2 routes `emit` via downstream `fchemd` (`BD-109`)
- **Sources:** `cc_b2`, `BD-095`, `Q08` & `Q09`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (missing dependency — `fchemd` in `BD-109`) & 7 (wording)
- **Verification:** `BD-095` (§56.4 L13824, deps `BD-094, BD-093, BD-081`) reads `"runs in regions under the cap; ... receipts to the ledger"`. §26.2 (L5442) routes `emit` `"single writer, via fchemd"`, yet `fchemd` (`BD-109`, L13852) sits downstream of `BD-095`. At `BD-095`, `fchem-gym` commits receipts through `fchem-ledger`'s single-writer `ReceiptStore` in-process (refusing a second writer), and `BD-109` moves the single writer behind `fchemd`; the cap is the RULE 1.1 envelope at the §42.3 run region (budget meet per §42.4).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-095` (L13824):
    - Current: `runs in regions under the cap; every run in exactly one \`RunOutcome\` column (INV-GYM-04); receipts to the ledger;`
    - Replacement: `runs in §42.3 regions under the RULE 1.1 cap (budget meet per §42.4); every run in exactly one \`RunOutcome\` column (INV-GYM-04); receipts committed through \`fchem-ledger\`'s single-writer \`ReceiptStore\` in-process (moved behind \`fchemd\` in BD-109; beads R1);`
- **`br` changes:** `BD-095` (`fc-bd-095-ln5`): update `## Done when (plan text, verbatim)`, acceptance item 1, and remove `[U]` notes. No edge change.

---

### R1P-062 — `BD-607` deadline registry and `BD-609` `CouplingId` derivation / `G-GYM-101` sampling interval unstated
- **Sources:** `cc_b2`, `BD-607`, `Q10`; `cc_b2`, `BD-609`, `Q11`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — unstated registration rules)
- **Verification:** `BD-607` (L13825) cites `"within their declared deadlines"` (`G-SUB-09`, `G-GYM-100`) without naming where deadlines are registered. `BD-609` (L13826) and §45.6 (L10716, L10733) define `CouplingId` as `"A versioned coupling contract"` without fixing its hash derivation, and state `G-GYM-101`'s variance ratio `Var(X - Y) = 2(1 - 0.9) = 0.2` vs `2` (`ratio = 0.2 / 2 = 0.1000`, recomputed with `python3`: exact) is `"checked within its sampling interval"` without naming sample size or `CGR-05` OC registration.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §42.6 (L9885): append `Handoff deadlines are declared per \`RuntimeProfile\` and registered in \`fchem-gate-tolerances.toml\` under CGR-05 before the arm runs (beads R1).`
  - §45.6 (L10716):
    - Current: `| \`CouplingId\` | A versioned coupling contract: which latent variables and events of each arm are homologous, and which draws are shared and which independent | Yes |`
    - Replacement: `| \`CouplingId\` | Content hash (BLAKE3) of a versioned canonical coupling contract: which latent variables and events of each arm are homologous, and which draws are shared and which independent (beads R1) | Yes |`
  - §45.6 (L10733):
    - Current: `a ratio of 0.1, checked within its sampling interval.`
    - Replacement: `a ratio of 0.1, checked within a sampling interval registered as a \`StochasticOperatingCharacteristic\` entry in \`fchem-gate-tolerances.toml\` under CGR-05 before the arm runs (beads R1).`
- **`br` changes:** `BD-607` (`fc-bd-607-n0p`) and `BD-609` (`fc-bd-609-rj7`): remove `[U]` caveats on deadline registration, `CouplingId` derivation and OC entry. No Done-when change; no edge change.

---

### R1P-063 — `BD-096` "writes the same receipts" leaves allowed execution-metadata differences unstated
- **Sources:** `cc_b2`, `BD-096`, `Q12`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording)
- **Verification:** `BD-096` (§56.4 L13827) reads: `"The gym harness writes the same receipts; the fchem-vv target becomes the replay check; M0 receipts' scientific digests replay identically at their replay scope (ADR-106)"`. Execution-record metadata (`budget_used`, `crates_linked`, and the harness's own `crates_exercised` entry) necessarily differ between `fchem-vv` and `fchem-gym`, while scientific fields match identically.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-096` (L13827):
    - Current: `The gym harness writes the same receipts;`
    - Replacement: `The gym harness writes the same \`JourneyReceipt\` scientific fields (journey, \`spec_hash\`, stage outcomes, verdicts, null margins, properties, integrity, coverage and scientific digests; execution-record fields, \`crates_linked\` and the harness's own \`crates_exercised\` entry may differ; beads R1);`
- **`br` changes:** `BD-096` (`fc-bd-096-hef`): update `## Done when (plan text, verbatim)` and acceptance item 1. No edge change.

---

### R1P-064 — `G-WK-03` (`BD-097`) "unequal source state" is undefined and names no refusal code
- **Sources:** `cc_b2`, `BD-097`, `Q13`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — undefined term mapped to existing §29.6 codes)
- **Verification:** §26.2 (L5448), §50.1 `G-WK-03` (L12068), and `BD-097` (L13828) require refusing `"an unequal source state"`, without defining it or naming a refusal code. Existing §29.6 codes (`FCHEM-WK-SEAL-MISMATCH`, `FCHEM-WK-STACK-MISMATCH` under `INV-WK-05`; `FCHEM-ID-HISTORY-MISMATCH` for a readout bound to a mismatched specimen checkpoint) cover the condition without minting a new code.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §50.1 `G-WK-03` row (L12068):
    - Current: `An unsupported assay or an unequal source state, traced request → worker → reply, refuses without labelling a model trace as an observation`
    - Replacement: `An unsupported assay (\`FCHEM-WK-UNSUPPORTED-ASSAY\`) or an unequal source state (corpus seal or stack lock mismatch under INV-WK-05: \`FCHEM-WK-SEAL-MISMATCH\` / \`-STACK-MISMATCH\`, or a readout bound to a mismatched specimen checkpoint: \`FCHEM-ID-HISTORY-MISMATCH\`; beads R1), traced request → worker → reply, refuses without labelling a model trace as an observation`
- **`br` changes:** `BD-097` (`fc-bd-097-tzg`): align `## Failure modes and refusals` and remove `[U]` caveat. No Done-when change; no edge change.

---

### R1P-065 — `BD-098` has no `e2e:` stage, and §27.4's `eval.census` has no owning bead or CLI verb
- **Sources:** `cc_b2`, `BD-098`, `P14`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 5 (code bead with no `e2e:` stage) & 6 (unowned operation)
- **Verification:** `BD-098` (§56.4 L13829, `kind:code`, `fchem-gym`) reads `"The gap ladder is the campaign default (DR-X4-6); eval.voi refuses FCHEM-GYM-VOI-GATED; GF-10 passes"` — no `e2e:` tag (§56.0 rule 3). Additionally, `eval.census` (§27.4 L5835: `"aggregates flipping unknowns over a battery and ranks them by verdicts flipped"`, and §29.4 L6343 in `next_actions`) is named in NO §56.4 Done-when cell and omitted from `BD-108`'s verb list (L13851).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-098` (L13829):
    - Current: `GF-10 passes`
    - Replacement: `GF-10 passes; \`eval.census\` aggregates flipping unknowns across a battery ranked by verdicts flipped (§27.4); e2e: \`J0-touch\`/verdicts gap-ladder steps and \`eval.census\` output, JSON-lines log (beads R1)`
  - §56.4 `BD-108` (L13851): include `eval.census` beside `eval.verdict/scorecard` (combined with `R1P-073`).
- **`br` changes:** `BD-098` (`fc-bd-098-i7f`) and `BD-108` (`fc-bd-108-lhk`): update `## Done when (plan text, verbatim)`, acceptance item 1, `## Scope`, and `### End-to-end journey check`. No edge change.

---

### R1P-066 — `BD-502` (M1) cites `ObservabilityReport` / `StructuralEquivalenceClass` / `ConfusionGraph` from M2 `BD-506`
- **Sources:** `cc_b2`, `BD-502`, `P15` (`P1`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency — M1→M2 criterion)
- **Verification:** §7.6 (L1470–L1471) states `DiscriminationEstimate` is `"from the ObservabilityReport (§27.4), never asserted"`, while `ObservabilityReport`, `StructuralEquivalenceClass` and `ConfusionGraph` are minted in M2 by `BD-506` (L14020, which depends on `BD-502`, not the reverse). `BD-502` (L13830) already runs its M1 property tests over `"closed-form forward operators"`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §7.6 (L1471):
    - Current: `// from the ObservabilityReport (§27.4), never asserted`
    - Replacement: `// from registered closed-form forward operators at M1 (BD-502) and ObservabilityReport (§27.4) from M2 (BD-506), never asserted (beads R1)`
  - §56.4 `BD-502` (L13830):
    - Current: `\`EvidenceActionPlan\` and \`NoKnownIdentifyingAction\` in \`fchem-claim\` (§7.6), built by the gap ladder;`
    - Replacement: `\`EvidenceActionPlan\` and \`NoKnownIdentifyingAction\` in \`fchem-claim\` (§7.6), built by the gap ladder from closed-form forward operators registered on the fixture (replaced by BD-506's \`ObservabilityReport\`, \`StructuralEquivalenceClass\` and \`ConfusionGraph\` at M2; beads R1);`
- **`br` changes:** `BD-502` (`fc-bd-502-vy7`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design`. No edge change.

---

### R1P-067 — `BD-099` is a code bead with no `e2e:` stage
- **Sources:** `cc_b2`, `BD-099`, `P16` (`P1`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 5 (code bead with no `e2e:` stage)
- **Verification:** `BD-099` (§56.4 L13831, `kind:code`, `fchem-gym`) reads `"Designs over exact rationals; property test: every design point is an exact simplex; no fs-bo edge in the M1 graph"` with no `e2e:` tag (§56.0 rule 3).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-099` (L13831):
    - Current: `no fs-bo edge in the M1 graph`
    - Replacement: `no fs-bo edge in the M1 graph; e2e: a simplex design over \`data/journeys/j-b-01-network/recipe.toml\` submitted through \`study.estimate\`, one JSON-lines event per design point (beads R1)`
- **`br` changes:** `BD-099` (`fc-bd-099-zb2`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-068 — `BD-100` (Claim Passport) requires printing `PredictiveGuarantee` / `SelectionPolicy` from downstream `BD-451`
- **Sources:** `cc_b2`, `BD-100`, `P17` (`P1`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency)
- **Verification:** §29.4 (L6307) requires the passport to print `"the GrantSet with each grant's scope, the PredictiveGuarantee's scope and covered selection policies"`. Yet `PredictiveGuarantee` and `SelectionPolicy` are minted by `BD-451` (L13872), which sits **below** `BD-100` (L13832) in §56.4! Python topological check confirms an edge `BD-100 → BD-451` would be **backward** (violating topological table order; rows are never reordered). Rewording `BD-100` to print the guarantee/selection field in its fail-closed empty form (`"exploratory: selection not covered"`) until `BD-451` populates it is the smallest sufficient fix.
- **Disposition:** `Accept with correction` (reject the proposed edge `BD-100 → BD-451` because `BD-451` sits below `BD-100` in table order; adopt the rewording option)
- **Exact edit (plan):**
  - §56.4 `BD-100` (L13832):
    - Current: `G-GYM-15 audit over journey receipts`
    - Replacement: `guarantee and selection-policy fields default fail-closed to empty ("exploratory: selection not covered") until populated by BD-451; G-GYM-15 audit over journey receipts (PD-543 fails; beads R1); G-ID-92 passport arm: a passport printing a K-VER index as a verified batch value fails (beads R1)`
  - §29.4 (L6307): note `"prints \"exploratory: selection not covered\" when no \`PredictiveGuarantee\` covers the query's selection policy (BD-100 default before BD-451; beads R1)"`.
- **`br` changes:** `BD-100` (`fc-bd-100-hqw`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design` (incorporating `R1P-027` and `R1P-060`). No edge change.

---

### R1P-069 — `BD-101` (`G-GYM-03`) leaves post-M1 refusal codes unscoped and omits an `e2e:` stage
- **Sources:** `cc_b2`, `BD-101`, `P18` (`P1`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 5 (code bead with no `e2e:` stage) & 7 (wording)
- **Verification:** `BD-101` (§56.4 L13839, `kind:code`, `fchem-arena`/`fchem-gym`) ends `"the G-GYM-03 battery fires every refusal code on its planted input (CGX-01)"` with no `e2e:` tag (§56.0 rule 3). Neither `BD-101` nor §50.2 `G-GYM-03` (L12147, Month 6) states that at M1 the battery fires every refusal code owned by crates that exist at M1 while listing post-M1 crates' codes (`fchem-durability`, `fchem-rung-meso`, `fchem-rung-md`, `fchem-process`, `fchem-io`, `fchem-thermo-bridge`, `fchem-laws`, `fchem-mcp`) as deferred with owner and phase (matching §56.0 rule 4).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §50.2 `G-GYM-03` row (L12147):
    - Current: `Every refusal code fires on its planted input;`
    - Replacement: `Every refusal code whose owning crate exists at the phase fires on its planted input (post-phase crates' codes listed deferred with owner and phase, never PASS; beads R1);`
  - §56.4 `BD-101` (L13839):
    - Current: `the G-GYM-03 battery fires every refusal code on its planted input (CGX-01)`
    - Replacement: `the G-GYM-03 battery fires every refusal code whose owning crate exists at M1 on its planted input, listing post-M1 crates' codes deferred with owner and phase (CGX-01); e2e: a \`J0-touch\` run with a planted DSC closure violation logs its detector flag in JSON-lines (beads R1)`
- **`br` changes:** `BD-101` (`fc-bd-101-250`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-070 — `BD-103` (`GF-82`) cites §31.8 `ExpressionClassCertificate` / `G-DATA-90` from downstream `BD-554`
- **Sources:** `cc_b2`, `BD-103`, `P19` (`P1`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency)
- **Verification:** §38.5 (L8699–L8700) defines `InfeasibilityCertified` via `"the expression-class certificate and sound nonlinear composition enclosure of §31.8 and G-DATA-90 wherever composition enters"`. `BD-103` (L13841, WP-22) must certify `GF-82` (`Q = m_A·(w·L + c̄_p·ΔT) ≤ 60 kJ/m²`, L8729–L8731), whereas `BD-554` (`ExpressionClassCertificate` / `G-DATA-90`, WP-02, L13875) sits **below** `BD-103` in table order AND outside WP-22's §55.1 draws-on list! Recomputed in `python3`: `Q(m_A, w, L, c_p) = m_A·(w·L + c_p·10)` is nonnegative and monotone increasing in every variable on `[0, 0.5] × [0, 0.4] × [0, 250] × [0, 2.0]`, giving upper vertex `0.5*(0.4*250 + 2.0*10) = 60.0 kJ/m²` (and `PD-454`'s inadmissible `w = 0.7` gives `0.5*(0.7*250 + 20) = 97.5 kJ/m²`). That monotone box bound requires only elementary `fs-ivl` monotonicity (`Proof`/`VerifiedInterval`), NOT §31.8's rational `AffineOverPositiveAffine` machinery!
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §38.5 (L8699–L8701):
    - Current: `with the expression-class certificate and sound nonlinear composition enclosure of §31.8 and G-DATA-90 wherever composition enters)`
    - Replacement: `with the expression-class certificate and sound nonlinear composition enclosure of §31.8 and G-DATA-90 wherever nonlinear/rational composition enters — monotone box upper-vertex bounds such as GF-82 certify directly via \`fs-ivl\` monotonicity in BD-103, while nonlinear/rational composition tasks stay \`FeasibilityUnknown\` until BD-554 lands; beads R1)`
- **`br` changes:** `BD-103` (`fc-bd-103-v2k`): update `## Design` and `## OPEN items and defaults in force` so `GF-82` certifies directly at `BD-103` while nonlinear composition tasks wait on `BD-554`. No Done-when change; no edge change.

---

### R1P-071 — `BD-104` (M1) fixtures reference `PredictionSeal` (`BD-156`, M2) and virtual qualification (`BD-160`, M2)
- **Sources:** `cc_b2`, `BD-104`, `P20` (`P1`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency — M1→M2 types)
- **Verification:** `BD-104` (M1, L13842, deps `BD-095, BD-084`) tests `"G-GYM-09 fixture: a pre-seal-acquired, post-seal-ingested measurement refuses FCHEM-GYM-PRESEAL-INGEST [850]; G-GYM-10 fixture fails an always-refuse model..."`, while `predict.seal` (`BD-156`, L14008) and virtual confirmation with α spending (`BD-160`, L14015) are M2 beads (downstream, not ancestors).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-104` (L13842):
    - Current: `(full runs in M2)`
    - Replacement: `(M1 uses fixture-local \`PredictionSeal\`, \`AcquisitionCommitment\` and virtual-qualification records carrying the §27.3/§27.2 fields; live chains and full runs land in M2 at BD-156, BD-157, BD-160 and BD-164; beads R1)`
- **`br` changes:** `BD-104` (`fc-bd-104-sy7`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design`. No edge change.

---

### R1P-072 — `BD-106` ("Month-6 red-team campaign") vs `OPEN-OWN-02`'s default refusing §46.8 `Campaign`s
- **Sources:** `cc_b2`, `BD-106`, `Q14` (`Q1`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — terminology collision with §46.8 `Campaign`)
- **Verification:** `BD-106` (L13844) is titled `"Month-6 red-team campaign"`, while `OPEN-OWN-02`'s fail-closed default (§46.8, `BD-602` L13708) refuses executing any §46.8 multi-attempt chained `Campaign` (`FCHEM-SUB-CAMPAIGN-UNAPPROVED`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-106` (L13844):
    - Current: `An adversarial agent's top gym scores audited;`
    - Replacement: `Under OPEN-OWN-02's default, run as studies inside one lineage's RULE 1.1 envelope (≤ 3600 s, ≤ 8 cores, ≤ 16 GiB, charged cumulatively under INV-GYM-18, not a §46.8 chained \`Campaign\`; beads R1): an adversarial agent's top gym scores audited;`
- **`br` changes:** `BD-106` (`fc-bd-106-st4`): update `## Done when (plan text, verbatim)` and acceptance item 1. No edge change.

---

### R1P-073 — `BD-108` lists verbs (`eval.detect`, `task.audit`, `journey run`, daemon job handles) whose providers are not ancestors
- **Sources:** `cc_b2`, `BD-108`, `P21` (`P2`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency) & 6 (verb ownership overlap with `BD-112`)
- **Verification:** `BD-108` (§56.4 L13851, WP-29, deps `BD-107, BD-100`) lists `eval.verdict/scorecard/detect`, `task.*`, `study.*`, `journey run`. Checking ancestors in Python confirms: `BD-101` (`eval.detect`, WP-22), `BD-103` (`task.audit`, WP-22), `BD-096` (gym journey harness, WP-31), `BD-109` (`fchemd` daemon job handles, downstream of `BD-108`), and `BD-112` (`fchem journey run <id> --json replaces xtask journey`, downstream of `BD-108`) are none of them ancestors of `BD-108` (and WP-29 does not draw on WP-22 or WP-31). Also note `BD-101` and `BD-103` are NOT ancestors of `BD-141` either (Python check: `False`), whereas `BD-142` (M1 exit) has all of `BD-101`, `BD-103`, `BD-108`, `BD-109`, `BD-112` as ancestors!
- **Disposition:** `Accept with correction` (wire `eval.detect` and `task.audit` when `BD-101`/`BD-103` close and verify full CLI registry coverage at `BD-142` rather than `BD-141`; include `eval.census` from `R1P-065` and the `fchem` internal exec mode from `R1P-045`)
- **Exact edit (plan):**
  - §56.4 `BD-108` (L13851):
    - Current: `` `catalog.*`, `protocol.*`, `specimen.*`, `task.*`, `study.*`, `eval.verdict/scorecard/detect`, `lab.sheet`, `explain --promote`, `journey run`; `--json` with typed refusals and `next_actions`; idempotency conflicts refused; checked-in transcripts executed in CI ``
    - Replacement: `` `catalog.*`, `protocol.*`, `specimen.*`, `task.*` (`task.audit` wired when BD-103 closes), `study.*` (in-process sole store writer until BD-109 adds `fchemd` job handles), `eval.verdict/scorecard/census` (`eval.detect` wired when BD-101 closes; full M1 verb set verified at BD-142, never stubbed), `lab.sheet`, `explain --promote`, `journey run` (over the harness present at close; canonicalized on `fchem-ledger` via `fchemd` in BD-112), plus the internal child-exec entry point for BD-183; `--json` with typed refusals and `next_actions`; idempotency conflicts refused; checked-in transcripts executed in CI (beads R1) ``
- **`br` changes:** `BD-108` (`fc-bd-108-lhk`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Scope` / `## Design`. `BD-142` (`fc-bd-142-vjyv`): note verification of the full M1 CLI verb set (`eval.detect`, `task.audit`) in `## Evidence required to close`. No edge change.

---

### R1P-074 — `BD-608` (M1) three-path ingest test and confirmation custody cite M2 `BD-168` (MCP), `BD-151` (`ingest.observation`) and `BD-156`/`BD-160`
- **Sources:** `cc_b2`, `BD-608`, `P22` (`P3`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency — M1→M2 providers)
- **Verification:** `BD-608` (M1, L13853, dep `BD-109`) requires `"One policy check at fchemd serves MCP, the CLI and the raw socket. Confirmation records are labelled custody: cooperative... planted: the same unauthorised ingest through all three paths is denied identically (FCHEM-SUB-PRINCIPAL-DENIED)"`. Yet `fchem-mcp` is `BD-168` (M2, L14027), `ingest.observation` is `BD-151` (M2, L14000), and confirmation records come from `BD-156`/`BD-160` (M2, L14008/L14015) — none is an ancestor of `BD-608`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-608` (L13853):
    - Current: `planted: the same unauthorised ingest through all three paths is denied identically (\`FCHEM-SUB-PRINCIPAL-DENIED\`), and an expired capability is refused (\`FCHEM-SUB-CAPABILITY-STALE\`);`
    - Replacement: `planted: the same unauthorised \`ingest:admin\`-class request through CLI, raw socket and an M1 fixture client sending the MCP request shape is denied identically (\`FCHEM-SUB-PRINCIPAL-DENIED\`; re-run on live \`ingest.observation\` in BD-151 and live \`fchem-mcp\` in BD-168, and \`custody: cooperative\` verified on fixture confirmation records here and live records in BD-156/BD-160; beads R1), and an expired capability is refused (\`FCHEM-SUB-CAPABILITY-STALE\`);`
- **`br` changes:** `BD-608` (`fc-bd-608-der`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### Gate arms, planted defects and honest controls`. Note live re-run in `BD-151` (`fc-bd-151-s309`) and `BD-168` (`fc-bd-168-ypcv`). No edge change.

---

### R1P-075 — `BD-182` e2e names `wedge-1A coupon group matching`, whose coupon (`BD-133`), GC patterns (`BD-114`) and MVC-0 split (`BD-125`) are descendants
- **Sources:** `cc_b2`, `BD-182`, `P23` (`P4`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 1 (`e2e:` stage or input provider not an ancestor)
- **Verification:** `BD-182` (§56.4 L13862, WP-01, deps `BD-075, BD-036`) ends `"e2e: wedge-1A coupon group matching with matches logged (R1 review)"`. `BD-114` (GC patterns) depends directly on `BD-182`, `BD-133` (the wedge-1A coupon) depends on `BD-114` and `BD-125`, and `BD-125` (MVC-0 split) is downstream — none is an ancestor, while `BD-039` (PolyMetriX PSMILES parse) IS an ancestor via `BD-075`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-182` (L13862):
    - Current: `e2e: wedge-1A coupon group matching with matches logged (R1 review)`
    - Replacement: `e2e: SMARTS-subset pattern matching over BD-039's PolyMetriX repeat units (structures only, no Tg label read, test-written patterns reproducing no printed table under OPEN-RUNG-11) with matches logged (BD-114 and BD-133 rerun on the wedge-1A coupon; R1 review; beads R1)`
- **`br` changes:** `BD-182` (`fc-bd-182-xnk`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-076 — `BD-401` (GC descriptor algebra) requires `BD-182`'s SMARTS subset and matcher, which is not an ancestor
- **Sources:** `cc_b3`, `BD-401`, `BD-401 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency)
- **Verification:** `BD-401` (§56.4 L13863, WP-11, `Depends on: BD-113`) evaluates SMARTS descriptor patterns and correction terms (§14.1), whose subset grammar and matcher are built by `BD-182` (L13862, WP-01, directly above `BD-401`), not an ancestor of `BD-401`. Python graph check confirms: `BD-182` sits above `BD-401`, WP-11 already draws on WP-01 in §55.1 (L13413), adding `BD-401 → BD-182` creates zero cycle and zero §55.1 drift.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-401` (L13863):
    - Current: `| BD-401 | GC descriptor algebra (\`fchem-rung-gc\`; §14.1; R3X review, S16) | WP-11 | BD-113 |`
    - Replacement: `| BD-401 | GC descriptor algebra (\`fchem-rung-gc\`; §14.1; R3X review, S16) | WP-11 | BD-113, BD-182 |`
  - §56.1 (L13517): update total edge count (batched in Phase B).
- **`br` changes:** `br dep add fc-bd-401-tly fc-bd-182-xnk`; update `## Inputs from dependencies` in `BD-401` (`fc-bd-401-tly`).

---

### R1P-077 — The wedge-1A Tg coupon has no journey ID in §37.4 and no `data/journeys/` directory in §37.2
- **Sources:** `cc_b3`, `BD-401`, `BD-401 P2`; `cc_b3`, `BD-114`; `cc_b3`, `BD-133`, `BD-133 P3` (merged across three beads)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — unnamed journey directory/ID)
- **Verification:** `BD-401` (L13863: `"e2e: the wedge-1A coupon screen"`), `BD-114` (L13864: `"e2e: wedge-1A coupon screen"`), §44.2 row 13 (L10418: `"wedge-1A Tg coupon"`), and `BD-133` (L13905) all cite the wedge-1A coupon, yet §37.2 (L8213–L8227) has no directory for it and §37.4 (L8305–L8318) has no row for it.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §37.2 (L8227, inside the `data/journeys/` tree): add `├── wedge-1a-tg-coupon/            # WEDGE-1A, the wedge-1A Tg/PCM coupon screen (BD-133; beads R1)` (together with `j-a-04/`, `j-a-rise/`, `j-b-03-coating-dma/`, `trace-0/` in `R1P-109`).
  - §37.4 (append after L8318): `| WEDGE-1A (wedge-1A Tg coupon; beads R1) | Sealed MVC-0 scaffold holdout → \`fchem-rung-gc\` Tg and Joback T_m/ΔH_f screens beside NULL-0 → terminal look under BD-125's attempt policy | M1 (\`fchem-rung-gc\`; BD-133) | Correctness gate metrics + separate KILL-WEDGE-02 value record | G-WEDGE-01 (row 7) |`
- **`br` changes:** `BD-401` (`fc-bd-401-tly`), `BD-114` (`fc-bd-114-45p`), `BD-133` (`fc-bd-133-7mtl`), `BD-018` (`fc-bd-018-wo7`): cite `WEDGE-1A` and `data/journeys/wedge-1a-tg-coupon/` in `### End-to-end journey check`. No Done-when change; no edge change.

---

### R1P-078 — §14.4 homopolymer-on-network refusal code and `BD-114` `≤ 10 µs` TARGET status
- **Sources:** `cc_b3`, `BD-114`, `BD-114 P1` & `Question BD-114`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — map to existing §29.6 code and label TARGET)
- **Verification:** §14.4 (L3011) lists `"a homopolymer result quoted for a crosslinked network"` as a failure mode without mapping it to a refusal code; existing code `FCHEM-RUNG-OUT-OF-DOMAIN [301]` (already tested in `BD-114` L13864) covers a card's domain excluding crosslinked networks cleanly. Also `BD-114` (L13864) lists `≤ 10 µs per candidate` without noting it is a §46.4 TARGET benchmark (like `BD-084`'s `commit ≤ 5 ms p50 batched (a TARGET)`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §14.4 (L3011):
    - Current: `a homopolymer result quoted for a crosslinked network;`
    - Replacement: `a homopolymer result quoted for a crosslinked network (each homopolymer GC card's domain excludes crosslinked networks, refusing \`FCHEM-RUNG-OUT-OF-DOMAIN\` [301]; beads R1);`
  - §56.4 `BD-114` (L13864):
    - Current: `≤ 10 µs per candidate;`
    - Replacement: `≤ 10 µs per candidate (TARGET, benchmark recorded; miss recorded with follow-up bead, never silently dropped; beads R1);`
- **`br` changes:** `BD-114` (`fc-bd-114-45p`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Failure modes and refusals`. No edge change.

---

### R1P-079 — `BD-350` e2e names `J0-network`/network plateau bracket, whose provider `BD-116` depends on `BD-350`
- **Sources:** `cc_b3`, `BD-350`, `BD-350 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 1 (`e2e:` stage or input provider not an ancestor)
- **Verification:** `BD-350` (§56.4 L13865, WP-10, dep `BD-048`) ends `"e2e: \`J0-network\`/network logs the plateau bracket's semantics and a refused G_N → \`e_inf\` fill in JSON-lines"`. The plateau bracket is produced by `fchem-rung-network` (`BD-116`, L13866), which depends directly on `BD-350` (so an edge `BD-350 → BD-116` would form a cycle).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-350` (L13865):
    - Current: `e2e: \`J0-network\`/network logs the plateau bracket's semantics and a refused G_N → \`e_inf\` fill in JSON-lines`
    - Replacement: `e2e: a fixture \`J0-network\`/network \`SlotClaim\` with plateau semantics logs its semantics and a refused G_N → \`e_inf\` fill in JSON-lines (BD-116 reruns on the real plateau bracket; beads R1)`
- **`br` changes:** `BD-350` (`fc-bd-350-uth`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-080 — `BD-116` omits `INV-RUNG-11`'s `FCHEM-RUNG-PLATEAU-PREMISE` check, and `CG0-11` leaves its rational gel-point fixture unstated
- **Sources:** `cc_b3`, `BD-116`, `BD-116 P1` & `BD-116 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — omitted Done-when check and unstated rational fixture)
- **Verification:** §15.3 (L3111–L3113) requires: `"SR1b emits a G_N bracket only when a method-keyed measured Tg band for the family lies below the use-temperature band by a declared margin; otherwise it refuses with FCHEM-RUNG-PLATEAU-PREMISE"`, yet `BD-116` (§56.4 L13866) omits this check and code. Also §48.3 `CG0-11` (L11462) requires `"rational and irrational gel-point fixtures each carrying its root enclosure"`, stating only the irrational case (`r = 1/2, f_w = g_w = 3 → p_c² = 1/2, p_c = 1/√2 = 0.707107`). Recomputed with `python3`: for the symmetric stoichiometric trifunctional case `r = 1, f_w = g_w = 3`, `p_c² = 1 / (1 · (3 − 1) · (3 − 1)) = 1/4`, giving exact rational gel point `p_c = 1/2 = 0.500000`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-116` (L13866):
    - Current: `GF-05; the G-RUNG-03 gate record`
    - Replacement: `the plateau premise checked against a method-keyed measured Tg band below T_use by the card/query's declared margin, else refusing \`FCHEM-RUNG-PLATEAU-PREMISE\` (undeclared margin refuses; INV-RUNG-11; beads R1); GF-05; the G-RUNG-03 gate record`
  - §48.3 `CG0-11` row (L11462):
    - Current: `r = 1/2, f_w = g_w = 3 gives p_c = 1/√2)`
    - Replacement: `r = 1/2, f_w = g_w = 3 gives irrational p_c = 1/√2; r = 1, f_w = g_w = 3 gives exact rational p_c² = 1/4, p_c = 1/2; beads R1)`
- **`br` changes:** `BD-116` (`fc-bd-116-g1o`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### Gate arms, planted defects and honest controls`. No edge change.

---

### R1P-081 — `BD-117` e2e names `J0-network` Rank-slot provider (`BD-116`), which is not an ancestor
- **Sources:** `cc_b3`, `BD-117`, `BD-117 P1` (from `EXAMPLE_BODIES.md` P1)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 1 (`e2e:` stage or input provider not an ancestor)
- **Verification:** `BD-117` (§56.4 L13867, WP-10, deps `BD-048, BD-091`) ends `"e2e: \`J0-network\` logs validity and utility records separately in JSON-lines"`. `fchem-rung-network` (`BD-116`, WP-12) is not an ancestor (and WP-10's §55.1 draws-on omits WP-12).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-117` (L13867):
    - Current: `e2e: \`J0-network\` logs validity and utility records separately in JSON-lines`
    - Replacement: `e2e: a fixture Rank-slot provider on \`J0-network\` inputs logs validity and utility records separately in JSON-lines (BD-129 reruns with \`fchem-rung-network\`, BD-116; beads R1)`
- **`br` changes:** `BD-117` (`fc-bd-117-r78`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-082 — `BD-117` and `BD-193` refuse underpowered or late-arriving admission designs with no §29.6 code
- **Sources:** `cc_b3`, `BD-117`, `BD-117 P2`; `cc_b3`, `BD-193`, `BD-193 P1` (merged duplicate)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 3 (refusal named with no §29.6 code)
- **Verification:** `BD-117` (§56.4 L13867) requires `"a planted underpowered test is refused"`, and `BD-193` (§56.4 L13922) requires `"an all-pairs design on 8 shared specimens collapses to one unit and is refused as underpowered, and a design whose outcomes arrive after month 9 is refused"`. §29.6 has `FCHEM-GYM-NO-PREANALYSIS [502]` for a missing pre-analysis, but no code for a pre-analysis design rejected as underpowered or past its delivery cut (while §12.5 item 4 L2736 gives record states `Pending` / `UnmeasuredKilled`). Recomputed with `python3`: `BD-117` exact binomial (`n = 37, k ≥ 34, p₀ = 0.80` → `α = 0.044986`, power at `p₁ = 0.95` = `0.888109`; `n = 41, k ≥ 38` → `α = 0.024358`, power `0.852595`) and `BD-193` exact sign-test tail (`4/4` → `0.5^4 = 0.0625`), all verified!
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §29.6 GYM row (L6396): append ` · -DESIGN-INELIGIBLE (a pre-analysis or admission design refused before running because it is underpowered for its registered contract or its outcomes cannot arrive before the registered cut; resolves to §12.5 \`Pending\` / \`UnmeasuredKilled\`, §12.5, §15.4; beads R1)` to the Codes cell (add Appendix K row and recount §29.6 totals in Phase B).
  - §12.5 item 4 (L2737): cite `(\`FCHEM-GYM-DESIGN-INELIGIBLE\` at design admission; beads R1)`.
  - §56.4 `BD-117` (L13867) and `BD-193` (L13922): cite `FCHEM-GYM-DESIGN-INELIGIBLE` on the underpowered / post-month-9 refusal clauses.
- **`br` changes:** `BD-117` (`fc-bd-117-r78`) and `BD-193` (`fc-bd-193-wn2t`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Failure modes and refusals`. No edge change.

---

### R1P-083 — `BD-117` (`G-RUNG-06`) references M2 nulls (`NULL-2`, `NULL-R`) and stochastic arms without `BD-505`
- **Sources:** `cc_b3`, `BD-117`, `BD-117 P3` & `BD-117 P4`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — M1/M2 null staging and exact fixture law) & 2 (missing dependency on `BD-505` avoided by deterministic fixture realization)
- **Verification:**
  1. §12.5 item 2b (L2728) lists `R∅, NULL-0/1/2, NULL-R` in `UtilityComparison`, whereas ADR-016.4 puts `NULL-2` and `NULL-R` in M2 (`BD-154`).
  2. §12.7 `G-RUNG-06` (L2765) states fixture arms `(a)` (`p = 0.95`, `n = 37`, `k ≥ 34`, power `0.888`) and `(b)` (`p_A = 0.70` vs `p_B = 0.30` on `n = 37`, one-sided exact McNemar wins in `95%` of runs, meets contract in `0.1%`). Recomputed with `python3` under independent per-unit errors (`p10 = 0.49`, `p01 = 0.09`, `ptie = 0.42`, one-sided exact McNemar at `α = 0.05`): win probability = `0.952608` (`95.26%`), contract pass probability (`≥ 34/37` at `p = 0.70`) = `0.001394` (`0.14%`), matching §12.7 and `EXAMPLE_BODIES.md`! Because `BD-505` (WP-28) is not in WP-10's §55.1 draws-on, fixing deterministic fixture realizations for `BD-117`'s unit liveness tests (while recording the exact independent-error joint law in §12.7) avoids adding a cross-WP edge.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §12.5 item 2b (L2728):
    - Current: `(R∅, NULL-0/1/2, NULL-R, every cheaper admitted provider)`
    - Replacement: `(R∅, NULL-0/1/2, NULL-R, every cheaper admitted provider; at M1, NULL-2 and NULL-R are recorded \`Absent (M2, BD-154)\`; beads R1)`
  - §12.7 `G-RUNG-06` row (L2765):
    - Current: `in 95% of runs (one-sided exact McNemar on the same 37 units) yet meets the contract in 0.1% and is not admitted`
    - Replacement: `in 95% of runs (0.9526 under independent per-unit errors, one-sided exact McNemar at α = 0.05 on the same 37 units) yet meets the contract in 0.1% (0.0014) and is not admitted (BD-117 tests deterministic canonical realizations of arms (a)–(c) for unit liveness, e.g. both equal-validity providers sharing one passing 35/37 vector in (a) and a 26/37 vs 11/37 discordant vector in (b); beads R1)`
- **`br` changes:** `BD-117` (`fc-bd-117-r78`): remove `[U]` caveats on M1 null arms, joint law and `BD-505` in `## OPEN items and defaults in force` and `### Gate arms, planted defects and honest controls`. No Done-when change; no edge change.

---

### R1P-084 — `G-RUNG-10` (`BD-118`) omits cancel/replay timing receipt owners and has no planted defect ID
- **Sources:** `cc_b3`, `BD-118`, `BD-118 P1` & `BD-118 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 4 (gate with no planted defect) & 7 (wording)
- **Verification:** §50.2 `G-RUNG-10` (L12178) requires `"a measured, batched worker round trip (cold, warm, cancel, replay) exists"`, with `Evidence = Timing receipt` and NO planted defect ID, while `BD-082`'s `G-WK-07` receipt (L13803) measures only `"cold and warm start, per-item round trip ... and overhead"`, not cancel or replay! Cancel timings come from `BD-081` (`G-WK-05`/`G-WK-100`) and replay timings from `BD-110` (`G-WK-06`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §50.2 `G-RUNG-10` row (L12178):
    - Current: `| Timing receipt | Cost withheld (§12.7) |`
    - Replacement: `| Timing receipts: G-WK-07 (cold, warm, batched round trip; BD-082), G-WK-05/100 (cancel; BD-081) and G-WK-06 (replay; BD-110); planted PD-544 (per-candidate worker slot cost published before all four measured receipts exist; beads R1) | Cost withheld (explicit \`Withheld(missing_receipts)\`, never a numeric placeholder; §12.7) |`
  - Appendix K (PD table): add `| PD-544 | per-candidate worker slot cost published before cold, warm, cancel and replay receipts exist | §50.2 (G-RUNG-10; BD-118; beads R1) |`.
- **`br` changes:** `BD-118` (`fc-bd-118-bam`): cite `PD-544` and the three receipt sources (`G-WK-07`, `G-WK-05/100`, `G-WK-06`) in `## Design` and `### Gate arms, planted defects and honest controls`. No Done-when change; no edge change.

---

### R1P-085 — §17.1 requires M3 `CG3-60` for W7 pilot samplers (`BD-402`), and `CG2-61` omits kinetic-energy formulas and a detailed-balance PD
- **Sources:** `cc_b3`, `BD-402`, `BD-402 P1` & `BD-402 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — M1/M3 scope conflict) & 4 (missing PD for detailed balance)
- **Verification:** §17.1 (L3636) reads `"An NVT or NPT result is admissible only from a sampler that passed G-VV-CG2-61 and G-VV-CG3-60 at its convention vector"`, yet `CG3-60` is M3 (`fchem-rung-md`, §48.14 L11760), while §17.3 (L3685) and `BD-120` (L13871) license the M1 W7 pilot density on `BD-402`'s `CG2-61` pilot arms alone. Also §48.5 `CG2-61` (L11497) names `"kinetic-energy mean and variance ... Monte Carlo detailed balance"` without stating the canonical formulas `(N_f/2) k_B T` and `(N_f/2) (k_B T)²` or a planted defect ID for detailed balance.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §17.1 (L3636):
    - Current: `An NVT or NPT result is admissible only from a sampler that passed G-VV-CG2-61 and G-VV-CG3-60 at its convention vector; otherwise \`FCHEM-RUNG-ENSEMBLE-UNVERIFIED\``
    - Replacement: `In production \`fchem-rung-md\` (M3), an NVT or NPT result is admissible only from a sampler that passed G-VV-CG2-61 and G-VV-CG3-60 at its convention vector (the M1 W7 pilot density, BD-120, is licensed on BD-402's G-VV-CG2-61 pilot arms alone, §17.3; beads R1); otherwise \`FCHEM-RUNG-ENSEMBLE-UNVERIFIED\``
  - §48.5 `CG2-61` row (L11497):
    - Current: `kinetic-energy mean and variance, configurational distribution, NPT volume law p(V) ∝ Vᴺe^{−βPV}, Monte Carlo detailed balance;`
    - Replacement: `kinetic-energy mean (N_f/2)k_BT and variance (N_f/2)(k_BT)², configurational distribution, NPT volume law p(V) ∝ Vᴺe^{−βPV}, Monte Carlo detailed balance;`
    - Append to Planted clause: `; PD-545 asymmetric Monte Carlo proposal violating detailed balance without its Hastings ratio (beads R1)`.
  - Appendix K (PD table): add `| PD-545 | asymmetric Monte Carlo proposal violating detailed balance without its Hastings ratio | §48.5 (CG2-61; BD-402; beads R1) |`.
- **`br` changes:** `BD-402` (`fc-bd-402-oqq`): cite `PD-545` and remove `[U]`/"deduced" caveats on kinetic-energy formulas and `CG3-60`. No Done-when change; no edge change.

---

### R1P-086 — `G-RUNG-07` (`BD-120`) has no planted defect ID and leaves its reference liquid unnamed
- **Sources:** `cc_b3`, `BD-120`, `BD-120 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 4 (gate with no planted defect) & 7 (wording)
- **Verification:** §50.2 `G-RUNG-07` (L12139) lists `Evidence = Run receipt` with NO planted defect ID, and neither §17.3 nor `BD-120` (L13871) fixes the reference liquid's freeze artifact before the pilot run.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §50.2 `G-RUNG-07` row (L12139):
    - Current: `| Run receipt |`
    - Replacement: `| Run receipt against a pre-run frozen reference liquid (\`probes/w7-md-pilot/w7-reference.toml\`, an MVC-0 item-1 pure n-alkane with curated density and stated uncertainty); planted PD-546 (a pilot density run from a sampler that failed BD-402 or on an unqualified host without an unavailability record; beads R1) |`
  - Appendix K (PD table): add `| PD-546 | W7 pilot density run from a sampler failing BD-402 or on an unqualified host without an unavailability record | §50.2 (G-RUNG-07; BD-120; beads R1) |`.
- **`br` changes:** `BD-120` (`fc-bd-120-h2g`): cite `PD-546` and `probes/w7-md-pilot/w7-reference.toml` in `## Design` and `### Gate arms, planted defects and honest controls`. No Done-when change; no edge change.

---

### R1P-087 — `BD-451` e2e names `J0-network`/network shortlist, whose provider `BD-116` is not an ancestor
- **Sources:** `cc_b3`, `BD-451`, `BD-451 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 1 (`e2e:` stage or input provider not an ancestor)
- **Verification:** `BD-451` (§56.4 L13872, WP-05, deps `BD-450, BD-505`) ends `"e2e: \`J0-network\`/network ranks a shortlist picked by a fixture optimizer and logs \"exploratory: selection not covered\" with the policy and episode digest in JSON-lines"`. `fchem-rung-network` (`BD-116`, WP-12) is not an ancestor (and WP-05's §55.1 draws-on omits WP-12).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-451` (L13872):
    - Current: `e2e: \`J0-network\`/network ranks a shortlist picked by a fixture optimizer and logs "exploratory: selection not covered" with the policy and episode digest in JSON-lines`
    - Replacement: `e2e: a fixture scoring model on \`J0-network\`/network inputs ranks a shortlist picked by a fixture optimizer and logs "exploratory: selection not covered" with the policy and episode digest in JSON-lines (BD-129 reruns on the live network stage; beads R1)`
- **`br` changes:** `BD-451` (`fc-bd-451-gpa`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-088 — `BD-452` e2e names `J0-touch`/latent budget (`BD-067` not an ancestor), and `G-CLM-73` unit/sensitivity refusal has no §29.6 code
- **Sources:** `cc_b3`, `BD-452`, `BD-452 P1` & `BD-452 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 1 (`e2e:` stage not an ancestor) & 3 (refusal named with no §29.6 code)
- **Verification:**
  1. `BD-452` (§56.4 L13873, WP-05, dep `BD-450`) ends `"e2e: \`J0-touch\`/latent budget writes its named sources and their contributions in JSON-lines"`, yet `BD-067` (WP-32, M0 `J0-touch`) is not an ancestor of `BD-452` (and `BD-130` is the M1 `J0-touch` journey bead downstream of `BD-452`).
  2. §6.9 `G-CLM-73` (L1313) and §50.2 (L12168) state `"unit or sensitivity mis-scaling refuses"` / `"mis-scaled sensitivities refuse"`, with NO §29.6 code in the CLM use row (L6392).
- **Disposition:** `Accept with correction` (the live M1 `J0-touch` rerun is `BD-130`, not M0 `BD-067`)
- **Exact edit (plan):**
  - §29.6 CLM use row (L6392): append ` · -UNIT-SENSITIVITY (\`fchem-claim::budget\`: unit or sensitivity mis-scaling in a joint uncertainty budget, §6.7, §6.9, G-CLM-73; beads R1)` to the Codes cell (add Appendix K row and recount §29.6 totals in Phase B).
  - §6.9 `G-CLM-73` (L1313) and §50.2 `G-CLM-73` (L12168): cite `(\`FCHEM-CLM-UNIT-SENSITIVITY\`; beads R1)`.
  - §56.4 `BD-452` (L13873):
    - Current: `e2e: \`J0-touch\`/latent budget writes its named sources and their contributions in JSON-lines`
    - Replacement: `e2e: \`fchem-claim::budget\` driven directly on \`data/journeys/j-a-01-touch/\` ingredient inputs writes its named sources and contributions in JSON-lines (rerun inside \`J0-touch\` by BD-130; beads R1)`
- **`br` changes:** `BD-452` (`fc-bd-452-bqw`): update `## Done when (plan text, verbatim)`, acceptance item 1, `### End-to-end journey check`, and `## Failure modes and refusals`. No edge change.

---

### R1P-089 — `KILL-DATA-02` cites `OPEN-OWN-11` for a two-key disagreement threshold that `OPEN-OWN-11` does not cover, and `BD-121` tool home / fixture size are unnamed
- **Sources:** `cc_b3`, `BD-121`, `BD-121 P1` & `BD-121 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner or register mismatch) & 7 (wording)
- **Verification:** `KILL-DATA-02` (§34.5 L7706, §51.1 L12381) drops `"a source whose resolved two-key disagreement exceeds the OPEN-OWN-11 threshold"`. Yet `OPEN-OWN-11` (§53.2 L12694) covers strictly `"Thresholds and duty distributions for tack, cooling, compression set, lot tails and retention (IW-21)"` — it has NO two-key curation disagreement threshold! Minting `OPEN-DATA-750` (data lead, block `750–799`, fail-closed default: any source with an unresolved two-key disagreement or a disagreement exceeding the quantity's stated measurement uncertainty is dropped until per-property thresholds are registered in `registries/curation-thresholds.toml`) fixes the register mismatch without inventing numeric thresholds. Also `BD-121` (L13879, dep `BD-052`) leaves the diff tool's binary home (`fchem-pack diff`, since `BD-052` builds `fchem-pack`) and `G-DATA-14`'s fixture coverage unnamed.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §34.5 `KILL-DATA-02` (L7706), §51.1 `KILL-DATA-02` (L12381) and Appendix K (L16037): replace `the OPEN-OWN-11 threshold` with `the OPEN-DATA-750 curation-disagreement threshold (beads R1)`.
  - §53.1 (append OPEN row) and Appendix K (OPEN table): add `| OPEN-DATA-750† | What per-property two-key curation disagreement threshold triggers KILL-DATA-02? (§34.5; beads R1) | data lead | Any source with an unresolved two-key disagreement, or a resolved disagreement exceeding the quantity's stated measurement uncertainty, is dropped from evidence until registered in \`registries/curation-thresholds.toml\` | Registered threshold table | Month 6 (before MVC-0 seal) |` (recount OPEN total in Phase B).
  - §56.4 `BD-121` (L13879):
    - Current: `Deterministic diff over values, units, conditions, axes and uncertainty; \`DigitizationBound\`; G-DATA-14 catches 100 % of planted unit, decimal-shift and swapped-axis errors`
    - Replacement: `\`fchem-pack diff\` deterministic diff over values, units, conditions, axes and uncertainty; \`DigitizationBound\`; G-DATA-14 fixture set (covering unit swap, decimal shift, swapped axes, missing uncertainty and an honest agreeing pair) catches 100 % of planted errors (OPEN-DATA-750; beads R1)`
- **`br` changes:** `BD-121` (`fc-bd-121-j4i`): update `## Done when (plan text, verbatim)`, acceptance item 1, add `crate:fchem-packs` label, and cite `OPEN-DATA-750`. No edge change.

---

### R1P-090 — `BD-554` (M1) e2e names M2 stage `J-A-03`/foam-body and cites `BD-452`'s covariance graph (not an ancestor)
- **Sources:** `cc_b3`, `BD-554`, `BD-554 P1` (stage part; recipe path merged in `R1P-020`) & `BD-554 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 1 (`e2e:` stage in later phase) & 2 (missing dependency)
- **Verification:** `BD-554` (M1, L13880, WP-02, deps `BD-041, BD-045`) ends `"e2e: J-A-03/foam-body composition from the §31.6 recipe, JSON-lines log (G-DATA-90)"`, yet `J-A-03` is an M2 journey (§37.4 L8311, `BD-170`) with no directory in §37.2; and `"shared balance calibration as covariance"` refers to `BD-452`'s joint source graph (WP-05, not an ancestor; WP-02 does not draw on WP-05).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-554` (L13880):
    - Current: `shared balance calibration as covariance;`
    - Replacement: `shared balance calibration carried locally as covariance in \`JointLaw\` (adopted into \`fchem-claim::budget\`'s source graph by BD-452/BD-142; beads R1);`
    - Current: `e2e: J-A-03/foam-body composition from the §31.6 recipe, JSON-lines log (G-DATA-90)`
    - Replacement: `e2e: integration test over \`data/journeys/recipes/illustrative-visco-pcm-b.toml\` (§31.6) logs \`RealizedComposition\` and \`EnclosureReceipt\`s in JSON-lines (composed into J-A-03 at M2 by BD-170; G-DATA-90; beads R1)`
- **`br` changes:** `BD-554` (`fc-bd-554-afx`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-091 — `BD-555` and `BD-122` consume `BD-039`'s PolyMetriX parse (not an ancestor), and `BD-555` e2e runs before `BD-125` seals MVC-0
- **Sources:** `cc_b3`, `BD-555`, `BD-555 P1` & `BD-555 P2`; `cc_b3`, `BD-122`, `BD-122 P1` (merged duplicate — covered transitively by `BD-555 → BD-039`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency) & 1 (`e2e:` input provider not an ancestor)
- **Verification:**
  1. Both `BD-555` (L13881, WP-34, deps `BD-052, BD-045`) and `BD-122` (L13882, WP-34, deps `BD-052, BD-555`) process the PolyMetriX Tg slice parsed by `BD-039` (L13723, WP-02), which is not an ancestor of either. Python check confirms: `BD-039` sits above `BD-555`, WP-34 ALREADY draws on WP-02 (§55.1 L13436), adding `BD-555 → BD-039` covers `BD-122` transitively with zero cycle and zero §55.1 drift.
  2. `BD-555` (L13881) ends `"e2e: the MVC-0 Tg slice census, JSON-lines log (G-DATA-91)"`, while MVC-0 is sealed downstream by `BD-125` (L13890).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-555` (L13881):
    - Current: `| BD-555 | Measurement identities and event de-duplication (§30.9; R3X review, D02) | WP-34 | BD-052, BD-045 |`
    - Replacement: `| BD-555 | Measurement identities and event de-duplication (§30.9; R3X review, D02) | WP-34 | BD-052, BD-045, BD-039 |`
    - Current Done-when ending: `e2e: the MVC-0 Tg slice census, JSON-lines log (G-DATA-91)`
    - Replacement: `e2e: fixture manifest in the MVC-0 Tg slice shape over BD-039's PolyMetriX parse logs the census in JSON-lines (rerun on the sealed MVC-0 manifest by BD-125; G-DATA-91; beads R1)`
  - §56.1 (L13517): update total edge count (batched in Phase B).
- **`br` changes:** `br dep add fc-bd-555-r02 fc-bd-039-mxu`; update `BD-555` (`fc-bd-555-r02`) `## Inputs from dependencies`, `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`; note transitive `BD-039` ancestry in `BD-122` (`fc-bd-122-qdp`).

---

### R1P-092 — `G-DATA-03` (`BD-122`) has no planted defect ID and leaves its sample draw rule unstated
- **Sources:** `cc_b3`, `BD-122`, `BD-122 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 4 (gate with no planted defect) & 7 (wording)
- **Verification:** §10.6 (L2371) and §50.1 `G-DATA-03` (L12097) list `Evidence = Audit record` with NO planted defect ID, and neither states the sample draw rule or `KILL-DATA-01`'s declared regime.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §50.1 `G-DATA-03` row (L12097):
    - Current: `| Audit record |`
    - Replacement: `| Audit record (deterministic seeded sample registered before the audit over each polymer-family regime entering ER-E1); planted PD-547 (duplicate reprints or datasets sharing an upstream physical event counted as independent clusters; beads R1) |`
  - Appendix K (PD table): add `| PD-547 | duplicate reprints or datasets sharing an upstream physical event counted as independent clusters | §50.1 (G-DATA-03; BD-122; beads R1) |`.
- **`br` changes:** `BD-122` (`fc-bd-122-qdp`): cite `PD-547` and the pre-audit deterministic draw rule in `## Design` and `### Gate arms, planted defects and honest controls`. No Done-when change; no edge change.

---

### R1P-093 — `G-VV-101` (`BD-610`) lists `fchem-vv` (not an ancestor), leaves M1 evidence-edge kinds unstated, and omits non-journey log fields
- **Sources:** `cc_b3`, `BD-610`, `BD-610 P1`, `P2`, `P3` & `Question BD-610`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner mismatch) & 7 (wording)
- **Verification:**
  1. §50.3 `G-VV-101` (L12256) lists owners `` `xtask plan check`; `fchem-vv` ``, yet `BD-610` (L13883, WP-37, deps `BD-600, BD-073`) does not have `fchem-vv` (`BD-057`, WP-28) as an ancestor, and `fchem-vv`'s runtime evidence graph is M3/M4 (§29.7).
  2. §54.0 rule 7 cites the §29.7 graph without specifying that at M1 `xtask plan check --consequences` walks `plan/spec/` `science` edges and dataset→record links, never `policy` or `resource` edges (§54.16 item 2, L13286–L13289).
  3. `BD-610`'s e2e (`"the month-3 scenarios evaluated and logged"`) is a non-journey plan check (no `journey` id; `journey: null`, `stage: "month-3-scenarios"`), and its one-law requalification fixture may use any named law record in `plan/spec/` with ≥ 1 dependent claim.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §50.3 `G-VV-101` row (L12256):
    - Current: `` | `xtask plan check`; `fchem-vv` | ``
    - Replacement: `` | `xtask plan check` (M1, BD-610); `fchem-vv` (runtime evidence graph from M3, §29.7; beads R1) | ``
  - §56.4 `BD-610` (L13883):
    - Current: `\`xtask plan check --consequences <event>\` propagates an event only along evidence dependencies.`
    - Replacement: `\`xtask plan check --consequences <event>\` propagates an event only along evidence dependencies (\`science\` edges and dataset→record links in \`plan/spec/\`, never \`policy\` or \`resource\` edges; §54.16 item 2; beads R1).`
  - §56.0 (L13504, log-line note): add `(non-journey plan, probe or gate checks set \`"journey": null\` and name their fixture in \`"stage"\`; beads R1)`.
- **`br` changes:** `BD-610` (`fc-bd-610-wug`): update `## Done when (plan text, verbatim)`, acceptance item 1, and remove `[U]` caveats. No edge change.

---

### R1P-094 — `BD-123` kind label choice (`kind:owner-ruling` vs `kind:exit`)
- **Sources:** `cc_b3`, `BD-123`, `Question BD-123`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — non-defect confirmation question)
- **Verification:** `BD-123` (§56.4 L13884: `"Month-3 branch record (D-003; OPEN-OWN-06) | WP-37 | ... | ADR records one of the three §34.2 branches..."`) closes on an owner-ruling ADR (`§56.0 rule 6`, L13501), whereas `kind:exit` in `BEADS_BRIEF.md` (L138) is reserved for phase exit records (`BD-016`, `BD-075`, `BD-142`, `BD-180`). No plan defect exists.
- **Disposition:** `Reject` (no plan defect; `kind:owner-ruling` already applied in `br` matches §56.0 rule 6 and `BEADS_BRIEF.md`)
- **Exact edit:** None.
- **`br` changes:** None.

---

### R1P-095 — `G-DATA-18` (`BD-124`) has no planted defect ID and leaves "matched formulation-level evidence item" undefined
- **Sources:** `cc_b3`, `BD-124`, `BD-124 P1` & `BD-124 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 4 (gate with no planted defect) & 7 (wording)
- **Verification:** §50.1 `G-DATA-18` (L12073) reads `≥ 5 PCM coupon benchmarks admitted to MVC-0, and at least one matched formulation-level evidence item | MVC-0 manifest`, with NO planted defect ID and no definition of `"matched formulation-level evidence item"`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §50.1 `G-DATA-18` row (L12073):
    - Current: `≥ 5 PCM coupon benchmarks admitted to MVC-0, and at least one matched formulation-level evidence item | MVC-0 manifest`
    - Replacement: `≥ 5 PCM coupon benchmarks admitted to MVC-0, and at least one matched formulation-level evidence item (two admitted measured formulations in one polymer family measured under one protocol key with stated measurement uncertainty) | MVC-0 manifest; planted PD-548 (a duplicate reprint or quarantined/unadmitted benchmark counted toward the ≥ 5 or matched-pair totals; beads R1)`
  - Appendix K (PD table): add `| PD-548 | duplicate reprint or quarantined/unadmitted benchmark counted toward G-DATA-18 totals | §50.1 (G-DATA-18; BD-124; beads R1) |`.
- **`br` changes:** `BD-124` (`fc-bd-124-5pv`): cite `PD-548` and the matched-pair definition in `## Design` and `### Gate arms, planted defects and honest controls`. No Done-when change; no edge change.

---

### R1P-096 — `BD-126` cites descendant `BD-453`'s `MeasurementModel`, `G-ID-03`/`G-ID-04` lint arms name no §29.6 code, and `G-DATA-13` has no PD ID
- **Sources:** `cc_b3`, `BD-126`, `BD-126 P1`, `P2`, `P3`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (missing dependency — `MeasurementModel` in `BD-453`), 3 (refusal code) & 4 (missing PD ID)
- **Verification:**
  1. `BD-126` (§56.4 L13886) requires `"G-ID-04's lint arm refuses ER-V for a reference without a complete MeasurementModel budget"`, yet `MeasurementModel` is minted by `BD-453` (L13887), which depends on `BD-126`. Rewording `BD-126` to lint the pack card's declared §8.4 uncertainty-component fields resolves the ordering cleanly.
  2. §8.7 `G-ID-03` (L1710, L12125) and `G-ID-04`'s lint arm (L1711, L12126) name no §29.6 code; existing codes fit without minting: `FCHEM-DATA-AXES-MISSING` for `G-ID-03` (`fchem-packs`, same as `G-DATA-13`) and `FCHEM-DATA-AXES-MISSING` (pack-level missing budget components) / `FCHEM-CLM-UNSTATED-UNCERTAINTY` (ER-V refusal) for `G-ID-04`.
  3. §50.1 `G-DATA-13` (L12107) has NO planted defect ID (`Evidence = Lint`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-126` (L13886):
    - Current: `G-ID-03 refuses a card missing \`recovery_time\`; G-DATA-13 refuses a card missing its mandatory endpoint axes; G-ID-04's lint arm refuses ER-V for a reference without a complete \`MeasurementModel\` budget (its scope arms are BD-453's)`
    - Replacement: `G-ID-03 refuses a card missing \`recovery_time\` (\`FCHEM-DATA-AXES-MISSING\`); G-DATA-13 refuses a card missing its mandatory endpoint axes (\`FCHEM-DATA-AXES-MISSING\`; PD-549 fails); G-ID-04's pack-level lint arm refuses ER-V for a reference card missing the §8.4 declared uncertainty-component fields (\`FCHEM-DATA-AXES-MISSING\` / \`FCHEM-CLM-UNSTATED-UNCERTAINTY\`; typed \`MeasurementModel\` and scope arms are BD-453's; beads R1)`
  - §50.1 `G-DATA-13` row (L12107): append `; planted PD-549 (an endpoint card missing one of its §30.5 mandatory axes admitted by \`fchem-packs lint\`; beads R1)` to Evidence cell.
  - §8.7 `G-ID-03` (L1710) and §50.1 `G-ID-03` (L12125): cite `FCHEM-DATA-AXES-MISSING`.
  - Appendix K (PD table): add `| PD-549 | endpoint card missing a §30.5 mandatory axis admitted by \`fchem-packs lint\` | §50.1 (G-DATA-13; BD-126; beads R1) |`.
- **`br` changes:** `BD-126` (`fc-bd-126-7ww`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### Gate arms, planted defects and honest controls`. No edge change.

---

### R1P-097 — `G-ID-04`'s ER-E1-with-bracket arm has no bead Done-when clause, and `BD-453` e2e leaves DSC reference unnamed
- **Sources:** `cc_b3`, `BD-453`, `BD-453 P1` & `Question BD-453`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (unassigned gate arm) & 7 (wording)
- **Verification:** §8.7 (L1711) and §50.1 `G-ID-04` (L12126) require `"an incomplete budget is refused for ER-V and admitted for ER-E1 with a declared bracket"`, yet `BD-126` (L13886) covers only the ER-V refusal and `BD-453` (L13887) names only the same-lab/cross-lab scope arms, leaving the ER-E1-with-bracket arm unowned in §56. Also `BD-453`'s e2e (`"logs a DSC reference's components and scope"`) does not name a specific card (`any admitted DSC reference card under data/journeys/j-a-01-touch/`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-453` (L13887):
    - Current: `G-ID-04's scope arms (a complete same-lab budget admits a same-lab reference and refuses an arbitrary-lab transfer claim, \`FCHEM-ID-REFERENCE-SCOPE\`); e2e: \`J0-touch\`/identity logs a DSC reference's components and scope in JSON-lines`
    - Replacement: `G-ID-04's scope and bracket arms (a complete same-lab budget admits a same-lab reference and refuses an arbitrary-lab transfer claim, \`FCHEM-ID-REFERENCE-SCOPE\`, and an incomplete budget is refused for ER-V and admitted for ER-E1 with a declared bracket); e2e: \`J0-touch\`/identity logs an admitted DSC reference card's (e.g. GF-02a or MVC-0 n-octadecane under \`data/journeys/j-a-01-touch/\`) components and scope in JSON-lines (beads R1)`
- **`br` changes:** `BD-453` (`fc-bd-453-piz`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-098 — `BD-559` requires `DependenceGroupId` and `PhysicalMeasurementEventId` from `BD-555`, which is not an ancestor
- **Sources:** `cc_b3`, `BD-559`, `BD-559 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency)
- **Verification:** `BD-559` (§56.4 L13888, WP-34, `Depends on: BD-121, BD-045, BD-057, BD-453`) requires `"pooling only through a registered hierarchical model with dependence groups"` and `G-DATA-98 (a)` (`"ten copies of one biased table give one event"`), yet `DependenceGroupId` and `PhysicalMeasurementEventId` are minted by `BD-555` (L13881, WP-34), which is not an ancestor of `BD-559`. Python graph check confirms: `BD-555` sits above `BD-559`, both are in WP-34 (zero §55.1 drift), zero cycle.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-559` (L13888):
    - Current: `| BD-559 | Separate uncertainty fields and the hierarchical pooling model (§34.7; R3X review, D13) | WP-34 | BD-121, BD-045, BD-057, BD-453 |`
    - Replacement: `| BD-559 | Separate uncertainty fields and the hierarchical pooling model (§34.7; R3X review, D13) | WP-34 | BD-121, BD-045, BD-057, BD-453, BD-555 |`
  - §56.1 (L13517): update total edge count (batched in Phase B).
- **`br` changes:** `br dep add fc-bd-559-r1j fc-bd-555-r02`; update `## Inputs from dependencies` in `BD-559` (`fc-bd-559-r1j`).

---

### R1P-099 — `BD-560` (M1) cites M2 `ScoringTarget` (`BD-456`) and has ambiguous "four classes" wording
- **Sources:** `cc_b3`, `BD-560`, `BD-560 P1` & `BD-560 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (missing dependency — M1→M2 criterion, §56.7 rule 3) & 7 (wording)
- **Verification:** `BD-560` (M1, L13889) reads `"\`TargetAudit\` directed dependency graph and four classes in \`fchem-vv\` ... \`FittedParameter\` / \`LatentStateInference\` scoring follows §10.2 \`ScoringTarget\`"`. Yet `ScoringTarget` is minted in **M2** by `BD-456` (§56.5 L14013), violating §56.7 rule 3. Also §34.7 (L7764–L7774) defines both four shared-node kinds (`Tautology`, `TrainTestLeakage`, `CommonMeasurementError`, `SharedExogenousCondition`) and four target classes (`IndependentEndpoint`, `IndirectUnderModel`, `FittedParameter`, `SecondaryCompilation`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-560` (L13889):
    - Current: `\`TargetAudit\` directed dependency graph and four classes in \`fchem-vv\`;`
    - Replacement: `\`TargetAudit\` directed dependency graph, four shared-node kinds and four target classes in \`fchem-vv\`;`
    - Current: `\`FittedParameter\` / \`LatentStateInference\` scoring follows §10.2 \`ScoringTarget\`;`
    - Replacement: `\`FittedParameter\` / \`LatentStateInference\` targets are refused as observations at M1 until BD-456's §10.2 \`ScoringTarget\` lands in M2 (beads R1);`
- **`br` changes:** `BD-560` (`fc-bd-560-821`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design`. No edge change.

---

### R1P-100 — `BD-125` requires `G-VV-CG2-02` synthetic oracles to pass, whose runner (`BD-088`/gym/worker) is not an ancestor
- **Sources:** `cc_b3`, `BD-125`, `BD-125 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency)
- **Verification:** `BD-125` (§56.4 L13890, WP-34, deps `BD-124, BD-056, BD-039, BD-559, BD-560`) ends `"G-VV-CG2-02 synthetic oracles pass"`. §48.5 `CG2-02` (L11489) lists owner `Journeys harness in fchem-gym + data/journeys/; worker`, executed by `BD-088` (WP-18, L13815) and `BD-130`, none of which is an ancestor of `BD-125` (and WP-34 does not draw on WP-18).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-125` (L13890):
    - Current: `G-VV-CG2-02 synthetic oracles pass`
    - Replacement: `MVC-0 item 4's planted-truth oracle fixtures curated and sealed with their closed-form references (executed under G-VV-CG2-02 by BD-088 and BD-130; beads R1)`
- **`br` changes:** `BD-125` (`fc-bd-125-6fz`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### Gate arms, planted defects and honest controls`. No edge change.

---

### R1P-101 — `BD-557` requires `MeasurementModel` (`BD-453`), which is not an ancestor
- **Sources:** `cc_b3`, `BD-557`, `BD-557 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency)
- **Verification:** `BD-557` (§56.4 L13891, WP-08, `Depends on: BD-053, BD-045, BD-555`) builds `ProvenanceStep.model: Option<MeasurementModelRef>` and `ChainRoot::EvaluatedReference { evaluation: MeasurementModelRef, ... }` (§36.8, §32.7 item 4), which depend on `MeasurementModel` minted by `BD-453` (L13887, WP-03). Python graph check confirms: `BD-453` sits above `BD-557`, WP-08 ALREADY draws on WP-03 (§55.1 L13410), adding `BD-557 → BD-453` creates zero cycle and zero §55.1 drift.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-557` (L13891):
    - Current: `| BD-557 | Transformation roles and role-based destinations (§36.8, §32.7 item 4; R3X review, D11) | WP-08 | BD-053, BD-045, BD-555 |`
    - Replacement: `| BD-557 | Transformation roles and role-based destinations (§36.8, §32.7 item 4; R3X review, D11) | WP-08 | BD-053, BD-045, BD-555, BD-453 |`
  - §56.1 (L13517): update total edge count (batched in Phase B).
- **`br` changes:** `br dep add fc-bd-557-413 fc-bd-453-piz`; update `## Inputs from dependencies` in `BD-557` (`fc-bd-557-413`).

---

### R1P-102 — `BD-127` is a code bead with no `e2e:` stage
- **Sources:** `cc_b3`, `BD-127`, `BD-127 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 5 (code bead with no `e2e:` stage)
- **Verification:** `BD-127` (§56.4 L13892, `kind:code`, `fchem-packs`) implements the `interface-tsv-v1` and `constitutive-v1` emitters with NO `e2e:` tag (§56.0 rule 3).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-127` (L13892):
    - Current: `or the OPEN-DATA-10 default with packs flagged \`parity-unverified\`)`
    - Replacement: `or the OPEN-DATA-10 default with packs flagged \`parity-unverified\`); e2e: emit and round-trip \`J0-touch\`'s PCM/matrix cards across all five \`Destination\` variants, JSON-lines log (beads R1)`
- **`br` changes:** `BD-127` (`fc-bd-127-p62`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-103 — `BD-556` e2e requires passport (`BD-100`) printing `Downgraded`, while `BD-100` is not an ancestor
- **Sources:** `cc_b3`, `BD-556`, `BD-556 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 1 (`e2e:` stage or input provider not an ancestor)
- **Verification:** `BD-556` (§56.4 L13893, WP-09, deps `BD-127, BD-052, BD-557`) ends `"e2e: emit, strip and re-read a Prony card with covariance, the passport printing \`Downgraded\`, JSON-lines log (G-DATA-92)"`. `fchem.passport.v1` is built by `BD-100` (WP-20), not an ancestor (and WP-09 does not draw on WP-20).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-556` (L13893):
    - Current: `the passport printing \`Downgraded\`, JSON-lines log (G-DATA-92)`
    - Replacement: `the downgraded view record carrying \`Downgraded\` and its \`LossReport\`, JSON-lines log (passport rendering checked under G-GYM-15 at BD-100/BD-142; G-DATA-92; beads R1)`
- **`br` changes:** `BD-556` (`fc-bd-556-dha`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-104 — `BD-128` omits `e2e:` stage, crate home (`fchem-protocol` vs `fchem-packs`), and `G-DATA-12 (c)` DSC ΔH recovery tolerance
- **Sources:** `cc_b3`, `BD-128`, `BD-128 P1`, `P2` & `Question BD-128`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 5 (code bead with no `e2e:` stage) & 7 (wording)
- **Verification:** `BD-128` (§56.4 L13894, `kind:code`, WP-36) ends `"each fit emits a FitReceipt"` with NO `e2e:` tag (§56.0 rule 3); WP-36 lists both `fchem-protocol` and `fchem-packs` without naming `fchem-protocol` as the workflow host (with `IdentifiedResult` in `fchem-claim`); and `G-DATA-12 (c)` (L8074 `"synthetic DSC with known ΔH is recovered"`) states no recovery tolerance (`GF-02a` at L8353 gives `≤ 1e-9` relative on analytic traces).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §36.6 `G-DATA-12` (L8074):
    - Current: `(c) synthetic DSC with known ΔH is recovered;`
    - Replacement: `(c) synthetic DSC with known ΔH is recovered within its CGR-05 registered tolerance (≤ 1e-9 relative on GF-02a's analytic trace; beads R1);`
  - §56.4 `BD-128` (L13894):
    - Current: `Prony fit with positivity and DSC extraction;`
    - Replacement: `Prony fit with positivity and DSC extraction in \`fchem-protocol\`;`
    - Current ending: `each fit emits a \`FitReceipt\``
    - Replacement: `each fit emits a \`FitReceipt\`; e2e: \`J-B-03\`/DMA fixture Prony recovery and \`J0-touch\`/GF-02a synthetic DSC extraction with \`FitReceipt\` logged in JSON-lines (beads R1)`
- **`br` changes:** `BD-128` (`fc-bd-128-22d`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-105 — `BD-454` requires hashing into `ProtocolCard`s, while `BD-086` (`fchem-protocol`, L4) is not an ancestor of `fchem-registry` (L1)
- **Sources:** `cc_b3`, `BD-454`, `BD-454 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency — also crate layering L1 vs L4)
- **Verification:** `BD-454` (§56.4 L13895, WP-09, `fchem-registry`, deps `BD-055, BD-452`) begins `"\`Estimand\` and \`ProtocolTransfer\` records hashed into keys and \`ProtocolCard\`s"`. `ProtocolCard` lives in `fchem-protocol` (L4, `BD-086`, WP-18), which is NOT an ancestor of `BD-454` (WP-09 does not draw on WP-18, and §44.2 bars L1 `fchem-registry` from depending on L4 `fchem-protocol`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-454` (L13895):
    - Current: `\`Estimand\` and \`ProtocolTransfer\` records hashed into keys and \`ProtocolCard\`s;`
    - Replacement: `\`Estimand\` and \`ProtocolTransfer\` records hashed into \`fchem-registry\` keys, exporting the canonical estimand digest for \`ProtocolCard\`s to carry (verified on cards at BD-142; beads R1);`
- **`br` changes:** `BD-454` (`fc-bd-454-fmvl`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design`. No edge change.

---

### R1P-106 — `BD-129` allows "at most one family-scoped `RankGrant`" without `BD-117` as an ancestor
- **Sources:** `cc_b3`, `BD-129`, `Question BD-129`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — non-defect confirmation question)
- **Verification:** `BD-129` (§56.4 L13901) reads `Rank-only (PriorUse plus at most one family-scoped RankGrant) with the R∅ margin on the receipt`. Zero `RankGrant`s (`PriorUse` / `SeedPrior` only, matching §40.2 month 6) satisfies `"at most one"` when `G-RUNG-06` (`BD-117`) has not granted a `RankGrant`. No plan defect exists.
- **Disposition:** `Reject` (no plan defect: `"at most one"` already admits zero `RankGrant`s under the `PriorUse` default)
- **Exact edit:** None.
- **`br` changes:** None.

---

### R1P-107 — `BD-130` cites `G-WK-06` (`BD-110` not an ancestor) and leaves §38.1 four-ledger closure tolerance unregistered
- **Sources:** `cc_b3`, `BD-130`, `BD-130 P1` & `BD-130 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency) & 7 (wording)
- **Verification:**
  1. `BD-130` (§56.4 L13902, WP-32, deps `BD-067, BD-082, BD-088, BD-096, BD-100`) cites `"same-ISA replay of scientific digests (G-WK-06; ADR-106)"`. `G-WK-06` (`fchem replay`) is owned by `BD-110` (WP-29), not an ancestor (WP-32 does not draw on WP-29), whereas `BD-096` (`fchem-vv` replay check, ADR-106) IS a direct dependency!
  2. `BD-130` (L13902) and §38.6 `PROT-TOUCH-02` (L8746) require `"the four ledgers of §38.1 closing"`, without naming where the closure tolerance is registered (`fchem-gate-tolerances.toml` under `CGR-05`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-130` (L13902):
    - Current: `with the four ledgers of §38.1 closing (R3X review, S06);`
    - Replacement: `with the four ledgers of §38.1 closing within their CGR-05 registered tolerance in \`fchem-gate-tolerances.toml\` (R3X review, S06; beads R1);`
    - Current: `same-ISA replay of scientific digests (G-WK-06; ADR-106);`
    - Replacement: `same-ISA replay of scientific digests through BD-096's \`fchem-vv\` replay check (ADR-106; the CLI G-WK-06 gate record is BD-110's; beads R1);`
- **`br` changes:** `BD-130` (`fc-bd-130-zkt7`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design`. No edge change.

---

### R1P-108 — `BD-131` requires `J0-touch`'s M1 receipt schema (`fchem.passport.v1`) without `BD-100` as an ancestor, and leaves "contract" undefined
- **Sources:** `cc_b3`, `BD-131`, `BD-131 P1` & `Question BD-131`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency) & 7 (wording)
- **Verification:** `BD-131` (§56.4 L13903, WP-33, `Depends on: BD-066, BD-096`) reads `"J-B-02 runs from the gym harness under the same contract and receipt schema as J0-touch"`. From M1 `J0-touch` (`BD-130`) carries `BD-100`'s `fchem.passport.v1`, yet `BD-100` (L13832, WP-20) is not an ancestor of `BD-131`. Python graph check confirms: `BD-100` sits above `BD-131`, WP-33 ALREADY draws on WP-20 (§55.1 L13435), adding `BD-131 → BD-100` creates zero cycle and zero §55.1 drift.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-131` (L13903):
    - Current: `| BD-131 | The coating refusal journey on the \`J0-touch\` contract | WP-33 | BD-066, BD-096 | J-B-02 runs from the gym harness under the same contract and receipt schema as \`J0-touch\` |`
    - Replacement: `| BD-131 | The coating refusal journey on the \`J0-touch\` contract | WP-33 | BD-066, BD-096, BD-100 | J-B-02 runs from the gym harness under the same contract (\`journey.toml\` schema, §37.1 rules, §37.3 RULE 1.1 envelope) and \`fchem.passport.v1\` receipt schema (BD-100) as \`J0-touch\` (beads R1) |`
  - §56.1 (L13517): update total edge count (batched in Phase B).
- **`br` changes:** `br dep add fc-bd-131-zhte fc-bd-100-hqw`; update `BD-131` (`fc-bd-131-zhte`) `## Inputs from dependencies`, `## Done when (plan text, verbatim)`, and acceptance item 1.

---

### R1P-109 — §37.2 omits M1/M2 journey directories (`j-b-03-coating-dma/`, `j-a-04/`, `j-a-rise/`, `trace-0/`), and `BD-132` asks for a measured master curve at M1
- **Sources:** `cc_b3`, `BD-132`, `BD-132 P1` & `BD-132 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — directory tree completeness & M1/M2 data staging)
- **Verification:**
  1. §37.2 (L8213–L8227) lists only `j-a-01-touch/`, `j-b-01-network/`, and `j-b-02-coating-refusal/`, omitting `j-b-03-coating-dma/` (`BD-132`), `j-a-04/` (`BD-186` L13908), `j-a-rise/` (`BD-305` L14056), `trace-0/` (`BD-300` L13923), and `wedge-1a-tg-coupon/` (`R1P-077`).
  2. `BD-132` (M1, L13904) says `"PROT-DMA-01 near 1 Hz at skin temperature from a measured master curve"`, whereas §37.4 `J-B-03` (L8315) says `"M1 protocol, M2 data"`, MVC-1 carries the coating master curve in M2 (§32.9), `BD-128` is not an ancestor, and two-Tg curves refuse `FCHEM-PROT-TWO-TG`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §37.2 (L8226–L8227, inside the `data/journeys/` tree): add `j-a-04/`, `j-a-rise/`, `j-b-03-coating-dma/`, `trace-0/`, `wedge-1a-tg-coupon/` (and `j-b-film-cure/` per `R1P-136`, plus `recipes/` per `R1P-020`).
  - §56.4 `BD-132` (L13904):
    - Current: `PROT-DMA-01 near 1 Hz at skin temperature from a measured master curve;`
    - Replacement: `\`data/journeys/j-b-03-coating-dma/\` runs PROT-DMA-01 near 1 Hz at skin temperature from a committed single-Tg seed/synthetic master-curve card fixture at M1 (MVC-1 measured coating master curves enter in M2 per §37.4; two-Tg curves refuse \`FCHEM-PROT-TWO-TG\`; beads R1);`
- **`br` changes:** `BD-132` (`fc-bd-132-v9pc`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design`. No edge change.

---

### R1P-110 — `BD-133` retired-holdout refusal maps to `FCHEM-GYM-CLUSTER-REUSE`, and PCM `T_m`/`ΔH_f` predictor is missing from `BD-114` / §14.1
- **Sources:** `cc_b3`, `BD-133`, `BD-133 P1` & `BD-133 P2` (`BD-133 P3` merged into `R1P-077`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 3 (refusal code — resolved by existing code) & 6 (missing predictor owner)
- **Verification:**
  1. `BD-133` (L13905) requires `"a planted repair scored on the retired holdout is refused"`. §29.6 (L6370) ALREADY registers `FCHEM-GYM-CLUSTER-REUSE [844]` (`cluster reuse`), which directly covers reusing a retired holdout's clusters for a repair score (preference 2: use what exists!).
  2. `G-WEDGE-01` row 7 (L8358) and `BD-133` (L13905) score `"PCM T_m/ΔH_f ranking ρ ≥ 0.85"`, yet `BD-114` (L13864) lists only `"Tg, ρ, c_p and δ screens"` and §14.1's Joback row (L2962) lists `"T_b, T_c, ΔH_f"` (omitting `T_m`).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §14.1 Joback row (L2962):
    - Current: `| Joback (small molecules) | T_b, T_c, ΔH_f | plasticizers, oligomers, PCM cores |`
    - Replacement: `| Joback (small molecules) | T_m, T_b, T_c, ΔH_f (beads R1) | plasticizers, oligomers, PCM cores |`
  - §56.4 `BD-114` (L13864):
    - Current: `Tg, ρ, c_p and δ screens as SeedPrior;`
    - Replacement: `Tg, ρ, c_p, δ and Joback T_m/ΔH_f screens as SeedPrior (beads R1);`
  - §56.4 `BD-133` (L13905):
    - Current: `a planted repair scored on the retired holdout is refused (R2 review)`
    - Replacement: `a planted repair scored on the retired holdout is refused (\`FCHEM-GYM-CLUSTER-REUSE\` [844]; R2 review; beads R1)`
- **`br` changes:** `BD-114` (`fc-bd-114-45p`) and `BD-133` (`fc-bd-133-7mtl`): update `## Done when (plan text, verbatim)`, acceptance item 1, `## Scope`, and `## Failure modes and refusals`. No edge change.

---

### R1P-111 — §14.3 calls `fsci-linalg` from M1 `fchem-rung-gc`, violating FD-19 confinement (`BD-004`/`BD-302`), and `G-RUNG-14` leaves learner/loss unstated
- **Sources:** `cc_b3`, `BD-134`, `BD-134 P1` & `BD-134 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (owner/confinement mismatch) & 7 (wording)
- **Verification:**
  1. §14.3 (L2988) reads `"solved in closed form with fsci-linalg"`. Yet §41.3 FD-19 (L9440) confines normal `frankenscipy` consumption to `fchem-rung-md` (M3), `BD-004` (L13665) keeps `FD-19` rev-less until M2 `BD-302` pins it (dev-only for `fchem-process`), and `fsci-linalg` links `rayon` (L9440). Using `fsci-linalg` in M1 `fchem-rung-gc` would fail `check-stack-lock` (`BD-020`)! Replacing `fsci-linalg` in §14.3 with an in-crate pure-Rust deterministic closed-form ridge solver (`X^T X + λ I` via Cholesky/QR over the small group-count matrix, keeping `FD-19` untouched and rev-less until `BD-302`) is the smallest, cleanest fix.
  2. `G-RUNG-14` (§50.2 L12140) and `BET-07` say `"beats"` without fixing the paired loss, margin, descriptor set or ridge penalty.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §14.3 Learner row (L2988):
    - Current: `solved in closed form with \`fsci-linalg\`. No frankentorch, no hyperparameter search on the test slice.`
    - Replacement: `solved in closed form by an in-crate pure-Rust deterministic dense ridge solver (no \`fsci-linalg\` edge, keeping FD-19 confined and rev-less until BD-302; §41.3; beads R1). Descriptor set, ridge penalty λ, paired loss (MAE on K, Spearman ρ reported beside), material margin and decision rule are frozen in BD-134's pre-analysis plan before the blind split opens; no frankentorch, no hyperparameter search on the test slice.`
  - §50.2 `G-RUNG-14` row (L12140): note `"paired MAE loss, margin and decision rule frozen before the blind split opens (§14.3; beads R1)"`.
- **`br` changes:** `BD-134` (`fc-bd-134-3ny7`): update `## Design` to specify the in-crate closed-form ridge solver (no `fsci-linalg` dep) and pre-split frozen settings. No Done-when change; no edge change.

---

### R1P-112 — `BD-351` e2e names `J-A-04` journey inputs (`BD-186` depends on `BD-351`) and `INV-PROT-50` leaves `admitted_max_strain` / `DeformationMode` unstated
- **Sources:** `cc_b3`, `BD-351`, `BD-351 P1` & `BD-351 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 1 (`e2e:` input provider not an ancestor) & 7 (wording)
- **Verification:**
  1. `BD-351` (§56.4 L13907) ends `"e2e: the J-A-04 journey logs the 50% and 90% refusals and the small-strain pass in JSON-lines"`, yet `data/journeys/j-a-04/` is created by `BD-186` (L13908), which depends on `BD-351`!
  2. `INV-PROT-50` (L4927) and §36.4 (L8037–L8041) require every mechanical provider to declare `admitted_max_strain` and its deformation mode without specifying `DeformationMode`'s enum or linear Prony recovery's M1 `admitted_max_strain` rule.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-351` (L13907):
    - Current: `e2e: the J-A-04 journey logs the 50% and 90% refusals and the small-strain pass in JSON-lines`
    - Replacement: `e2e: integration test over fixture J-A-04 PROT-CS-04 requests logs the 50% and 90% \`FCHEM-PROT-STRAIN-DOMAIN\` refusals and the small-strain pass in JSON-lines (adopted and rerun inside \`data/journeys/j-a-04/\` by BD-186; beads R1)`
  - §36.4 (L8037): note `\`DeformationMode\` is a closed enum (\`UniaxialCompression\`, \`UniaxialTension\`, \`SimpleShear\`, \`OscillatoryShear\`); linear Prony recovery's M1 \`admitted_max_strain\` is its validated small-strain GF-03 ceiling declared on the provider record, and a provider with undeclared \`admitted_max_strain\` admits no request (beads R1)`.
- **`br` changes:** `BD-351` (`fc-bd-351-g315`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-113 — §37.4 `J-A-04` row conflicts with `BD-186` and `BD-187` on chemical refusal code and card ID (`PROT-CS-01/-02` vs `PROT-CS-04`)
- **Sources:** `cc_b3`, `BD-186`, `BD-186 P1` & `BD-186 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — contradiction with `BD-088`, `BD-186`, `BD-187`)
- **Verification:**
  1. §37.4 `J-A-04` (L8313) reads `"chemical part Refused(FCHEM-DUR-CHEMICAL-SET)"`, whereas `BD-186` (M1, L13908) reads `"the chemical part refuses FCHEM-PROT-NO-ADMITTED-RUNG, naming the coupon test"`, and `BD-187` (M2, L14046) explains why: `"On all forms the chemical part refuses FCHEM-DUR-CHEMICAL-SET (§38.7) until the M3 discrimination step (§56.6), or, under its widest D-003 freeze form with no fchem-durability (R5 review), FCHEM-PROT-NO-ADMITTED-RUNG naming the coupon test as at M1"`. Thus `BD-186` (M1, before `fchem-durability`) intentionally refuses `FCHEM-PROT-NO-ADMITTED-RUNG`, and `BD-187` (M2) switches to `FCHEM-DUR-CHEMICAL-SET` — only §37.4 L8313 needs to reflect that M1→M2 staging!
  2. §37.4 `J-A-04` (L8313) reads `"PROT-CS-01/-02 physical part by Prony recovery (GF-03)"`, contradicting §38.6 (L8749), `BD-088` (L13815) and `BD-186` (L13908), which make `PROT-CS-04` J-A-04's card and keep `PROT-CS-01/-02` as foils!
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §37.4 `J-A-04` row (L8313):
    - Current: `PROT-CS-01/-02 physical part by Prony recovery (GF-03)`
    - Replacement: `PROT-CS-04 physical part (PROT-CS-01/-02 kept as foils) by Prony recovery (GF-03)`
    - Current: `chemical part \`Refused(FCHEM-DUR-CHEMICAL-SET)\``
    - Replacement: `chemical part \`Refused(FCHEM-PROT-NO-ADMITTED-RUNG)\` at M1 (BD-186) and under widest D-003 freeze, and \`Refused(FCHEM-DUR-CHEMICAL-SET)\` from M2 once \`fchem-durability\` opens (BD-187; beads R1)`
- **`br` changes:** `BD-186` (`fc-bd-186-o145`): remove mismatch caveats in `## OPEN items and defaults in force`. No Done-when change; no edge change.

---

### R1P-114 — `BD-135` leaves "fresh" and whether `BD-133` (Tg coupon) counts toward ≥ 3 protocols unstated
- **Sources:** `cc_b3`, `BD-135`, `BD-135 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording)
- **Verification:** `BD-135` (§56.4 L13909, deps `BD-130, BD-132, BD-133, BD-186`) counts `"≥ 3 distinct protocols green at HEAD with fresh receipts"`, without pointing `"fresh"` to `INV-WEDGE-04` (L8263) or clarifying that `BD-133` (a GC Tg screen running no `PROT-*` card) does not count as a virtual-experiment protocol in the census (`BD-130` `PROT-TOUCH-01/-02`, `BD-132` `PROT-DMA-01`, `BD-186` `PROT-CS-04` already supply ≥ 3 `PROT-*` cards).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-135` (L13909):
    - Current: `The receipt census shows ≥ 3 distinct protocols green at HEAD with fresh receipts; otherwise KILL-WEDGE-06 fires.`
    - Replacement: `The receipt census shows ≥ 3 distinct \`PROT-*\` protocol cards green at HEAD with INV-WEDGE-04 fresh receipts (BD-133's GC Tg coupon carries no \`PROT-*\` card and is not counted toward the 3 protocols; beads R1); otherwise KILL-WEDGE-06 fires.`
- **`br` changes:** `BD-135` (`fc-bd-135-qdmm`): update `## Done when (plan text, verbatim)`, acceptance item 1, and remove `[U]` caveats. No edge change.

---

### R1P-115 — `BD-136` writes `G-RUNG-02` bundle without `BD-134` (blind slice) as an ancestor, and §48 dates `fchem-rung-meso` arms M1
- **Sources:** `cc_b3`, `BD-136`, `BD-136 P1` & `BD-136 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency) & 6 (owner phase annotation)
- **Verification:**
  1. `BD-136` (§56.4 L13915, WP-28) writes `"the G-RUNG-02 bundle record (M1) written from its component gates"`, and §50.2 `G-RUNG-02` (L12172) requires `"lineage-clean blind slice for any Rank claim"`, whose producer `BD-134` (L13906, WP-11) is not an ancestor of `BD-136`. Python check confirms: `BD-134` sits above `BD-136`, WP-28 ALREADY draws on WP-11 (§55.1 L13430), adding `BD-136 → BD-134` creates zero cycle and zero §55.1 drift.
  2. §48.4 `CG1-01` (L11472) and `CG1-03` (L11474) list M2 crate `fchem-rung-meso` (and `fchem-durability`) as owners while dating the row `M1` (`CG3-05` already clarified in `R1P-049`). Annotating M1 worker vs M2 `fchem-rung-meso` clears the phase ambiguity.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-136` (L13915):
    - Current: `| BD-136 | Activate the M1 gates (47 live) | WP-28 | BD-063, BD-081, BD-089, BD-101, BD-105, BD-116, BD-114, BD-118, BD-125, BD-505, BD-502 |`
    - Replacement: `| BD-136 | Activate the M1 gates (47 live) | WP-28 | BD-063, BD-081, BD-089, BD-101, BD-105, BD-116, BD-114, BD-118, BD-125, BD-505, BD-502, BD-134 |`
  - §48.4 `CG1-01` (L11472) and `CG1-03` (L11474): annotate `worker` as `(M1, BD-079)` and `fchem-rung-meso` / `fchem-durability` as `(M2; beads R1)`.
  - §56.1 (L13517): update total edge count (batched in Phase B).
- **`br` changes:** `br dep add fc-bd-136-cez7 fc-bd-134-3ny7`; update `## Inputs from dependencies` in `BD-136` (`fc-bd-136-cez7`).

---

### R1P-116 — `KILL-VV-04` (`BD-137`) omits mutant-equivalence adjudication rule and RULE 1.1 job budget
- **Sources:** `cc_b3`, `BD-137`, `BD-137 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording)
- **Verification:** §51.1 `KILL-VV-04` (L12355) and `BD-137` (L13916) leave unstated how non-equivalent mutants are adjudicated and how the audit fits RULE 1.1.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §51.1 `KILL-VV-04` row (L12355):
    - Current: `leaves > 20% of non-equivalent mutants alive in CG0-gated code | Mutation audit |`
    - Replacement: `leaves > 20% of non-equivalent mutants alive in CG0-gated code (a mutant counts as non-equivalent unless the independent auditor records a written equivalence proof; the audit runs as independent ≤ 1-hour RULE 1.1 jobs; beads R1) | Mutation audit |`
- **`br` changes:** `BD-137` (`fc-bd-137-stzf`): align `## Design` and `## Budget and envelope`. No Done-when change; no edge change.

---

### R1P-117 — `KILL-VV-01` (`BD-138`) does not name which bead freezes the wedge acceptance manifest
- **Sources:** `cc_b3`, `BD-138`, `BD-138 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — unnamed producer)
- **Verification:** §51.1 `KILL-VV-01` (L12352) and `BD-138` (L13917) refer to `"the claim-row keys frozen with the wedge acceptance manifest"`, a phrase that appears nowhere else in the plan, leaving the producer and freeze date unnamed. `BD-063` (M0 exit gate activation, already an ancestor of `BD-138` via `BD-136`) publishes all 74 gate rows and `fchem-claims.json` before M1 starts, making `BD-063` the natural producer of `docs/delivery/wedge-1-manifest.json`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §51.1 `KILL-VV-01` row (L12352):
    - Current: `counted over the claim-row keys frozen with the wedge acceptance manifest;`
    - Replacement: `counted over the claim-row keys frozen with the wedge acceptance manifest (\`docs/delivery/wedge-1-manifest.json\`, frozen at M0 exit by BD-063 before M1 work opens; beads R1);`
  - §56.3 `BD-063` (L13768): append `; freezes \`docs/delivery/wedge-1-manifest.json\` (the M1 wedge claim-row keys for KILL-VV-01; beads R1)`.
- **`br` changes:** `BD-063` (`fc-bd-063-msb`): update `## Done when (plan text, verbatim)` and acceptance item 1. `BD-138` (`fc-bd-138-xn2k`): cite `BD-063` and `docs/delivery/wedge-1-manifest.json`. No edge change.

---

### R1P-118 — `BD-139` refusal of a DUR4 roster entering after `month 36 − H` maps to existing `FCHEM-DUR-OUT-OF-HORIZON`
- **Sources:** `cc_b3`, `BD-139`, `BD-139 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 3 (refusal code — resolved by existing §29.6 code)
- **Verification:** `BD-139` (§56.4 L13918) requires `"a planted roster entering after month 36 − H is refused (R2 review)"`. Checking §9.8 `G-DUR-04` (L2036) and §29.6 DUR row (L6394) confirms `FCHEM-DUR-OUT-OF-HORIZON` already refuses any cohort whose ascertainment cannot reach horizon `H` within the observed/plan window (`"a cohort fully ascertained through 12 months of its registered duty is accepted at H = 12 months and refused at H = 36 months (FCHEM-DUR-OUT-OF-HORIZON)"`). Mapping `BD-139`'s late-entering roster directly to `FCHEM-DUR-OUT-OF-HORIZON` (with exclusion from the DUR4 denominator) reuses the existing code cleanly (preference 2).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-139` (L13918):
    - Current: `a planted roster entering after month 36 − H is refused (R2 review)`
    - Replacement: `a planted roster entering after month 36 − H is refused (\`FCHEM-DUR-OUT-OF-HORIZON\`, excluded from the DUR4 denominator; R2 review; beads R1)`
- **`br` changes:** `BD-139` (`fc-bd-139-8gsk`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Failure modes and refusals`. No edge change.

---

### R1P-119 — `KILL-SUB-05` (`BD-140`) leaves "accepted" and post-month-6 filing checkpoints undefined
- **Sources:** `cc_b3`, `BD-140`, `BD-140 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording)
- **Verification:** §51.1 `KILL-SUB-05` (L12341) reads `"The pack-family asks (UA-01, -05, -06, -09, -10, -11) not accepted within two quarters"` with date `"Month 6, two quarters after each ask's filing date"`, without defining `"accepted"` or stating how `BD-140` records an ask filed after week 1 whose two-quarter checkpoint falls after month 6.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §51.1 `KILL-SUB-05` row (L12341):
    - Current: `The pack-family asks (UA-01, -05, -06, -09, -10, -11) not accepted within two quarters`
    - Replacement: `The pack-family asks (UA-01, -05, -06, -09, -10, -11) not accepted (upstream merge or written maintainer acceptance in the UA ledger; silence is not accepted) within two quarters (any ask whose two-quarter checkpoint falls after month 6 is recorded \`Pending (<checkpoint date>)\` at M1 and re-evaluated on that date; beads R1)`
- **`br` changes:** `BD-140` (`fc-bd-140-eoqp`): remove `[U]` caveats in `## Design` and `## OPEN items and defaults in force`. No Done-when change; no edge change.

---

### R1P-120 — `KILL-GYM-04` (`BD-185`) leaves its PASS rule implicit and MVC-0 multi-scan-rate raw DSC traces `[U]`
- **Sources:** `cc_b3`, `BD-185`, `BD-185 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording)
- **Verification:** §51.1 `KILL-GYM-04` (L12369) states only the fail condition (`"no flagship observable gains agreement with independent raw traces at stated tolerance and cost ... and no rate refusal fires on real traffic"`), leaving its negation (PASS on either agreement gain OR real-traffic rate refusal) implicit, and `BD-185` (L13921) marks `[U]` whether MVC-0 items (1)/(3) contain raw DSC traces at ≥ 2 scan rates.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §51.1 `KILL-GYM-04` row (L12369): append ` (PASS if either a flagship observable gains agreement at the predeclared tolerance and cost OR a rate refusal fires on real traffic; \`UNMEASURED-KILLED\` if MVC-0 holds no ≥ 2-scan-rate raw DSC traces; beads R1)` to the Trigger cell.
  - §34.3 MVC-0 row (L7675): note `(raw DSC traces at ≥ 2 scan rates sought in items (1)/(3) for BD-185; shortfall records KILL-GYM-04 \`UNMEASURED-KILLED\`; beads R1)`.
- **`br` changes:** `BD-185` (`fc-bd-185-kj94`): remove `[U]` caveats on the PASS rule. No Done-when change; no edge change.

---

### R1P-121 — `BD-193` omits the owning crate for the K1 independent-unit builder (`fchem-arena` vs `fchem-claim`)
- **Sources:** `cc_b3`, `BD-193`, `BD-193 P2` (`BD-193 P1` merged into `R1P-082`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (unnamed crate owner)
- **Verification:** `BD-193` (§56.4 L13922, WP-12, deps `BD-123, BD-125, BD-117`) specifies `"Unit tests on the unit builder (dependence blocks as connected components of the specimen-overlap graph) and the exact sign-test tail (4/4 gives 0.0625)"` without naming the crate that hosts the unit builder. `fchem-arena` (§44.2 row 19, §25.7) owns comparison cohorts and pre-analysis plans and is already built by `BD-117`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-193` (L13922):
    - Current: `Unit tests on the unit builder`
    - Replacement: `Unit tests on the \`fchem-arena\` unit builder (beads R1)`
- **`br` changes:** `BD-193` (`fc-bd-193-wn2t`): update `## Done when (plan text, verbatim)`, acceptance item 1, and add label `crate:fchem-arena`. No edge change.

---

### R1P-122 — `BD-300` (`trace-0`) lacks `BD-452`/`BD-557` ancestors, leaves its M1 measured trace source unnamed, and lacks `KILL-WK-03` / `No-runner` forms
- **Sources:** `cc_b3`, `BD-300`, `BD-300 P1`, `P2`, `P3`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency) & 7 (wording — trace source and fallback forms)
- **Verification:**
  1. `BD-300` (§56.4 L13923, WP-40, `Depends on: BD-112, BD-116, BD-117, BD-132`) walks public APIs and asserts `"what is known, assumed, measured and inferred, which uncertainty sources it shares"` and `PD-146` (`"drops a shared source"`). Those APIs are `BD-452` (`fchem-claim::budget`, WP-05) and `BD-557` (`TransformRole`s, WP-08) — `BD-300` truly cannot test `PD-146` or measured-vs-inferred `TransformRole`s through public APIs without them! Python check confirms: both `BD-452` (L13873) and `BD-557` (L13891) sit above `BD-300` (L13923), adding `BD-300 → BD-452, BD-557` creates zero cycle, leaves the WP SCC identical (`35/41`, same 6 outside), adds zero chain length, and updates WP-40's §55.1 `Draws on` cell by adding `WP-05, WP-08`.
  2. `BD-300` requires `"a measured DMA or DSC trace"`, while `BD-125` (MVC-0) is not an ancestor; `BD-056` and `BD-550` (sealed `seed-v1` packs and `RightsRecord`s) ARE ancestors of `BD-300` (Python check: both `True`), so `trace-0` uses a committed `seed-v1` measured/reference DMA or DSC card with its `RightsRecord`.
  3. `BD-300` depends on `BD-132` (which carries `KILL-WK-03` and `No-runner` forms), and `BD-016`, `BD-082`, and `BD-183` are ALL ancestors of `BD-300` (Python check: all `True`)! Adding `**KILL-WK-03 form**` and `**No-runner form**` to `BD-300` (where worker-evaluated trace links refuse `FCHEM-WK-NOT-ADMITTED` and the trace walks its worker-free stages end to end, recording worker links deferred/`Unavailable`) requires adding `BD-300` to `BD-016` (L13678), `BD-082` (L13803), `§56.7 item 5` (L14153), and `§56.1` form counts!
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-300` (L13923):
    - Current `Depends on`: `BD-112, BD-116, BD-117, BD-132`
    - Replacement `Depends on`: `BD-112, BD-116, BD-117, BD-132, BD-452, BD-557`
    - Current: `a measured DMA or DSC trace,`
    - Replacement: `a committed \`seed-v1\` measured/reference DMA or DSC trace card with its BD-550 \`RightsRecord\`,`
    - Append to Done-when: `. **KILL-WK-03 form** (BD-016 / BD-082) and **No-runner form** (BD-183's host-availability record): worker-evaluated links refuse \`FCHEM-WK-NOT-ADMITTED\` (deferred, \`Unavailable\` under no-runner), while all worker-free boundary records, \`PD-146\`, \`TransformRole\`s, contract-invalidation check and passports still pass end to end (beads R1)`
  - §55.1 WP-40 `Draws on` cell (L13442): add `WP-05, WP-08, ` in numeric order (`WP-05, WP-07, WP-08, WP-10, ...`).
  - §56.2 `BD-016` (L13678), §56.4 `BD-082` (L13803), and §56.7 item 5 (L14153): add `BD-300` to the `KILL-WK-03` and `No-runner` form lists; update §56.1 edge and form counts in Phase B.
- **`br` changes:** `br dep add fc-bd-300-1dys fc-bd-452-bqw`; `br dep add fc-bd-300-1dys fc-bd-557-413`; update `BD-300` (`fc-bd-300-1dys`), `BD-016` (`fc-bd-016-i6s`), `BD-082` (`fc-bd-082-lti`) `## Done when (plan text, verbatim)`, acceptance item 1, and `## Inputs from dependencies`.

---

### R1P-123 — `BD-142` D-003 freeze manifest writer (`BD-143` is its successor) and `G-WEDGE-01` row 7 TARGET vs `Fallback = none`
- **Sources:** `cc_b3`, `BD-142`, `BD-142 P1` & `BD-142 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — phase boundary & fallback ambiguity)
- **Verification:**
  1. §56.7 rule 5 (L14150) names `BD-143` (successor of `BD-142`) as writer of the D-003 freeze manifest, while `BD-142` (L13924) cites `BD-123`'s ADR and `BD-193`'s K1 disposition (because D-003 freeze changes no M1 bead's form).
  2. `G-WEDGE-01` row 7 (§37.5 L8358) marks its metrics as `(**TARGETs**)` while giving `Fallback if unmet = none` (unlike `G-WEDGE-00` row 4 L8345 which has `target miss recorded`). Under §37.5 (L8327), a row with fallback `none` blocks the exit — fail-closed preserves the gate without weakening it!
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.7 item 5 (L14150):
    - Current: `BD-143 for the D-003 freeze (scoped by default, §56.5; R4 review)`
    - Replacement: `BD-143 for the D-003 freeze (scoped by default, §56.5; R4 review; changes no M1 bead's form, so BD-142 cites BD-123's ADR and BD-193's disposition only; beads R1)`
  - §37.5 `G-WEDGE-01` row 7 (L8358):
    - Current: `PCM Tm/ΔHf ranking ρ ≥ 0.85 (**TARGETs**). | none |`
    - Replacement: `PCM T_m/ΔH_f ranking ρ ≥ 0.85 (hard correctness-gate thresholds — a miss blocks G-WEDGE-01 per fallback \`none\`; beads R1). | none |`
- **`br` changes:** `BD-142` (`fc-bd-142-vjyv`) and `BD-133` (`fc-bd-133-7mtl`): remove row-7 fallback ambiguity note. No Done-when change; no edge change.

---


### R1P-124 — Layering and dependency alignment for `BD-147` and `BD-504` (`ForecastRegistration`, `MechanismBankRef`, `BD-156`)
- **Sources:** `agy_b1`, `BD-147`, `BD-504`, `P-01` & `Q4` (part 1)
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 2 (another missing dependency — also crate layering L3 vs L4/L5)
- **Verification:** §9.7 (`DurabilityForecast.registration`, L1932; `ConditionalPrognosis.bank`, L1940; `ConditionalPrognosis.seal`, L1948) has L3 `fchem-durability` (§44.2 L10422, deps `specimen, claim, thermo-bridge`) carry `ForecastRegistration` (§10.1 L2080, owned by L4 `fchem-gym` / L5 `fchem-ledger`) and registry-resolved `MechanismBankRef`. Also `BD-156` (`predict.seal`, L14008) is not an ancestor of `BD-147` (L13993) or `BD-504` (L13994). **Correction to `agy_b1 P-01` option 2:** adding `BD-504 → BD-156` is **impossible** without reordering §56.5 (`BD-504` sits at L13994 above `BD-156` at L14008, backward in table order) and crosses the D-003 widest boundary (`BD-504` is in D-003 closure while `BD-156` is live). Python ancestry check confirms BOTH `BD-504` and `BD-156` ARE ancestors of `BD-172` (J-B-05, L14039). Therefore placing `ForecastRegistrationRef` / `MechanismBankRef` record and trait types in L1 (`fchem-claim` / `fchem-registry`), testing `BD-504` against an L1 seal-trait fixture in `fchem-durability`, and verifying live hash-chain seal binding against `BD-156` in `BD-172` preserves §44.2 acyclic layering and §56.5 order cleanly.
- **Disposition:** `Accept with correction` (reject the backward `BD-504 → BD-156` edge option; adopt L1 ref/trait split + live `BD-156` seal binding in `BD-172`)
- **Exact edit (plan):**
  - §9.7 (L1932–L1948): note `\`ForecastRegistrationRef\` and \`MechanismBankRef\` (and the seal-verification trait) reside in L1 (\`fchem-claim\` / \`fchem-registry\`) so L3 \`fchem-durability\` depends only downward (§44.2); live hash-chain seal binding against \`fchem-gym\`/\`fchem-ledger\` is verified end to end in BD-172 (J-B-05; beads R1)`.
  - §56.5 `BD-504` (L13994):
    - Current: `sealed through the §10.1 registration before any scoring data;`
    - Replacement: `carrying L1 \`ForecastRegistrationRef\` and \`MechanismBankRef\` (\`fchem-claim\`/\`fchem-registry\`), tested against an L1 seal-trait fixture here and verified against BD-156's live §10.1 hash-chained seal in BD-172 (beads R1);`
- **`br` changes:** `BD-147` (`fc-bd-147-9kt9`), `BD-504` (`fc-bd-504-9l7w`), `BD-172` (`fc-bd-172-ecl2`): update `## Done when (plan text, verbatim)` on `BD-504` (and acceptance item 1), and document the L1 ref/trait split and `BD-172` live-seal check. No edge change.

---

### R1P-125 — Missing explicit `e2e:` clauses in §56.5 Done-when cells for 11 M2 code beads
- **Sources:** `agy_b1`, `BD-147`, `BD-149`, `BD-151`, `BD-152`, `BD-154`, `BD-158`, `BD-161`, `BD-165`, `BD-167`, `BD-168`, `P-02` (plus `BD-156` added by audit)
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 5 (code bead with no `e2e:` stage)
- **Verification:** Automated check over `.beads/issues.jsonl` and §56.5 confirms all 10 `kind:code` beads listed in `agy_b1 P-02` lack `e2e:` in §56.5 (`BD-147` L13993, `BD-149` L13996, `BD-151` L14000 [P-02 wrote L13998], `BD-152` L14002 [P-02 wrote L14001], `BD-154` L14004, `BD-158` L14012, `BD-161` L14017, `BD-165` L14024 [P-02 wrote L14023], `BD-167` L14026, `BD-168` L14027), AND uncovers one additional M2 `kind:code` bead missing `e2e:`: **`BD-156`** (`fc-bd-156-ygmj`, L14008, `fchem-gym`, `fchem-ledger`, prediction seals)! All 11 need explicit `e2e:` clauses per §56.0 rule 3.
- **Disposition:** `Accept with correction` (include the 11th bead `BD-156` L14008 and fix three line citations)
- **Exact edit (plan):** Append explicit `e2e:` clauses in §56.5 to each of the 11 rows (beads R1):
  - `BD-147` (L13993): `; e2e: J-B-05 forecast fixture exercises G-DUR-02/03/04/510 arms and logs JSON-lines (beads R1)`
  - `BD-149` (L13996): `; e2e: round-trip and refusal fixture for the named consumer's format logged in JSON-lines (beads R1)` (active form only; see `R1P-126` for unopened D-009 close form)
  - `BD-151` (L14000): `; e2e: owner-CLI \`ingest.observation\` round trip plus MCP/forgery refusals logged in JSON-lines (beads R1)`
  - `BD-152` (L14002): `; e2e: PROT-DSC-02 isothermal-hold and PROT-AGE-01…07 cards pass \`protocol.check\` and log JSON-lines (beads R1)`
  - `BD-154` (L14004): `; e2e: \`J0-touch\` scoring with NULL-2 and cost-registered NULL-R cohort selection logged in JSON-lines (beads R1)`
  - `BD-156` (L14008): `; e2e: \`predict.seal/list/score\` hash-chain replay and pre-seal refusal [850] on a \`J0-touch\` fixture logged in JSON-lines (beads R1)`
  - `BD-158` (L14012): `; e2e: \`J0-touch\` calibration scoring emits \`CalibrationAssessment\` and cluster-counted proper scores in JSON-lines (beads R1)`
  - `BD-161` (L14017): `; e2e: worker \`fs-bo\` call mapped to \`SurrogateView\` executes CGX-05 in-support pass and PD-48 refusal, logged in JSON-lines (beads R1)`
  - `BD-165` (L14024): `; e2e: \`J-B-03\`/DMA fixture WLF/TTS master-curve generation and \`first-order-in-window\` refusal logged in JSON-lines (beads R1)`
  - `BD-167` (L14026): `; e2e: Shadow Lab synthetic round trip (\`SHADOW\` tag, byte-identical ingest/extraction, production-ingest refusal) logged in JSON-lines (beads R1)`
  - `BD-168` (L14027): `; e2e: MCP-over-\`fchemd\` 200-request canonical parity run and admin-verb refusal logged in JSON-lines (beads R1)`
- **`br` changes:** Update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check` on all 11 beads (`fc-bd-147-9kt9`, `fc-bd-149-jn56`, `fc-bd-151-s309`, `fc-bd-152-ukt7`, `fc-bd-154-wqel`, `fc-bd-156-ygmj`, `fc-bd-158-t4eh`, `fc-bd-161-m2i3`, `fc-bd-165-gulq`, `fc-bd-167-w62m`, `fc-bd-168-ypcv`). No edge change.

---

### R1P-126 — `BD-149` (`fchem-io`) D-009 consumer gating vs. `BD-180` exit edge and M0 code-move layering
- **Sources:** `agy_b1`, `BD-149`, `P-03`
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 2 (missing dependency / deadlock risk) & 6 (crate layering L1)
- **Verification:** Verified against §56.5 `BD-149` (L13996), §56.5 `BD-180` (L14062), §44.2 row 4 (L10409), and §54.4 (L12939, L13108):
  1. `BD-149` says `"Rowed only when a consumer bead names it (D-009)"`, and §54.4 (L12939, L13108) explicitly allows `fchem-io` to remain unrowed at M2 (`26 without io`), yet `BD-180` depends directly on `BD-149` with no unopened-row close form, which would deadlock `BD-180` if no M2 consumer opens `fchem-io`.
  2. §44.2 row 4 (L10409) gives `fchem-io` dependencies `molgraph, polymer` — meaning `fchem-molgraph` and `fchem-polymer` sit **below** `fchem-io` and cannot import `FCHEM-IO-*` code constants from `fchem-io` without a crate cycle. Keeping shared `FCHEM-IO-*` code constants in L0/L1 (`fchem-elements` or `fchem-claim`, or retained in `fchem-molgraph`/`fchem-polymer` and re-exported by `fchem-io`) keeps §44.2 acyclic.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §44.2 row 4 (L10409): clarify `\`FCHEM-IO-*\` code constants shared with \`fchem-molgraph\` / \`fchem-polymer\` reside in L0 (\`fchem-elements\`) or stay defined in their parser crates and are re-exported by \`fchem-io\` so §44.2 stays acyclic (beads R1)`.
  - §56.5 `BD-149` (L13996):
    - Current: `Rowed only when a consumer bead names it (D-009); KILL-PORT-03 checked on its LOC share; G-ID-08 round trip plus a planted refusal per \`FCHEM-IO-*\` code; the M0 codes move from molgraph and polymer unchanged`
    - Replacement: `Rowed only when a consumer bead names it (D-009); when opened, KILL-PORT-03 checked on its LOC share, G-ID-08 round trip plus a planted refusal per \`FCHEM-IO-*\` code, and shared M0 \`FCHEM-IO-*\` constants remain acyclic via L0 \`fchem-elements\` or re-export from molgraph and polymer unchanged (see R1P-125 for active e2e). **D-009 unopened-row form**: if no M2 consumer opens \`fchem-io\` by the M2 cut, close on a recorded D-009 deferral (no \`fchem-io\` crate created; main-workspace cap reduced by one per §44.3/§54.4; beads R1)`
- **`br` changes:** `BD-149` (`fc-bd-149-jn56`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design` with the D-009 unopened-row close form and acyclic code-constant home. No edge change.

---

### R1P-127 — Refusal-code alignment in §29.6 for `BD-146` (`G-RUNG-65`), `BD-460` (`G-CLM-74`) and `BD-190` (source faces)
- **Sources:** `agy_b1`, `BD-146`, `BD-460`, `BD-190`, `P-04` & `Q1`
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 3 (refusal code)
- **Verification:** Checked all three sub-items against §18.1, §18.5, §11.3–§11.4, §16.4, §29.6, and §50.2:
  1. **`BD-146` (`G-RUNG-65`, L13992):** `INV-RUNG-63` (L3931) and §50.2 `G-RUNG-65` (L12226) ALREADY bind all four arms — including mixed 1 atm vs 1 M standard states (recomputed in `python3`: `V_m = R*T/P = 0.082057366 * 298.15 = 24.465404 L/mol`, `RT ln(V_m) = 1.894328 kcal/mol`, matching plan's `1.894 kcal·mol⁻¹` and factor `24.5`) and missing prefactor statement — to **`FCHEM-RUNG-BARRIER-STATE-MISMATCH`**! Only §29.6's parenthetical summary (L6395) truncated the description. No new code needed; expand L6395's parenthetical.
  2. **`BD-460` (`G-CLM-74`, L14006):** `"a robustness label without its set refuses"` has NO dedicated §29.6 code (`FCHEM-CLM-UNSTATED-UNCERTAINTY` is A6 `MeasurementModel` budget, §7.2 L1376, owned by `fchem-admit`/`fchem-claim`, not `fchem-arena`'s `AmbiguitySet`). Mint **`FCHEM-CLM-AMBIGUITY-UNDECLARED`** in §29.6 CLM use (L6392, owned by `fchem-arena` with `fchem-claim`) and Appendix K.
  3. **`BD-190` (§16.4, L14033):** `"a migrant without a declared source face refuses"` is an underidentified migration source in `fchem-rung-meso` — directly fits existing **`FCHEM-RUNG-SOURCE-UNRESOLVED`** (§29.6 L6395, §16.4)! Expanding L6395's parenthetical and naming it in `BD-190` reuses the existing code without minting.
- **Disposition:** `Accept with correction` (reuse existing codes for `BD-146` and `BD-190`; mint one new code `FCHEM-CLM-AMBIGUITY-UNDECLARED` for `BD-460`)
- **Exact edit (plan):**
  - §29.6 RUNG row (L6395):
    - Current: `-BARRIER-STATE-MISMATCH (a reference-fragment descriptor in a state-sensitive slot, or an activation free energy reused at different mandatory axes; §18.1; S20)`
    - Replacement: `-BARRIER-STATE-MISMATCH (a reference-fragment descriptor in a state-sensitive slot, an activation free energy reused at different mandatory axes, mixed standard states, or a rate ratio without a prefactor/pathway statement; §18.1, INV-RUNG-63, G-RUNG-65; S20; beads R1)`
    - Current: `-SOURCE-UNRESOLVED (a point migration flux requested from a scalar sol fraction or an underidentified inventory; §16.4, G-RUNG-52; S04)`
    - Replacement: `-SOURCE-UNRESOLVED (a point migration flux requested from a scalar sol fraction, an underidentified inventory, or a migrant without a declared source face; §16.4, G-RUNG-52; S04; beads R1)`
  - §29.6 CLM use row (L6392): add `fchem-arena` (`-AMBIGUITY-UNDECLARED`) to Owning crates, and append ` · -AMBIGUITY-UNDECLARED (a robustness label emitted without its declared \`AmbiguitySet\`; §11.3, G-CLM-74; beads R1)` (update §29.6 L6387 count in Phase B).
  - §56.5 `BD-460` (L14006): replace `a robustness label without its set refuses` with `a robustness label without its set refuses \`FCHEM-CLM-AMBIGUITY-UNDECLARED\` (beads R1)`.
  - §56.5 `BD-190` (L14033): replace `a migrant without a declared source face refuses;` with `a migrant without a declared source face refuses \`FCHEM-RUNG-SOURCE-UNRESOLVED\` (beads R1);`.
  - Appendix K (FCHEM table): add `| FCHEM-CLM-AMBIGUITY-UNDECLARED | Robustness label emitted without its declared \`AmbiguitySet\` | §11.3 (also §29.6, G-CLM-74; BD-460; beads R1) |`.
- **`br` changes:** `BD-146` (`fc-bd-146-81wy`), `BD-460` (`fc-bd-460-snrh`), `BD-190` (`fc-bd-190-88by`): update `## Done when (plan text, verbatim)` (for `BD-460`, `BD-190`), acceptance item 1, and `## Failure modes and refusals`. No edge change.

---

### R1P-128 — Proposed `KILL-WK-03` clause on `BD-161` (`fs-bo` through worker, FD-12)
- **Sources:** `agy_b1`, `BD-161`, `P-05` & `Q3`
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 7 (wording — refuted by §56.5 worker projection)
- **Verification:** Directly contradicted by §56.5 (L13966–L13967: `"On either worker projection BD-148, BD-161 and BD-169 are gated, and the released edges BD-177 → BD-169 and BD-178 → BD-148, BD-161 carry their KILL-WK-03 forms"`) and `planning/tools/check_beads_dag.py` (L215–L216: `WK_COMMON_GATED = B(148, 161, 169)`, `WK_COMMON_REL = E(177, 169) | E(178, 148, 161)`). Under both `WK0` and `WK1` (and `NR`), `BD-161` is **gated**, never executed in a `KILL-WK-03` fallback form; adding `**KILL-WK-03 form**` to `BD-161` would conflict with §56.5 and fail `check_beads_dag.py`'s `worker_forms` check (L233–L249). (`BD-162` has no `KILL-WK-03` form for the opposite reason — `fs-voi` is Tier A and needs no worker — while `BD-173` and `BD-187` stay live on worker projections.)
- **Disposition:** `Reject` (refuted by §56.5 L13966–L13967 and `check_beads_dag.py` L215: `BD-161` is explicitly gated on `WK0`/`WK1`/`NR`, not a live fallback-form bead)
- **Exact edit:** None.
- **`br` changes:** `BD-161` (`fc-bd-161-m2i3`): optional polish in round 2 to note that `BD-161` is gated on `WK0`/`WK1`/`NR` per §56.5 L13966 (with `BD-178 → BD-161` released). No plan edit, no edge change.

---

### R1P-129 — Refusal-code precedence on `BD-157` (`G-GYM-09` combined `predict.score` → `K-OBS` late-ingest attack)
- **Sources:** `agy_b1`, `BD-157`, `P-06` & `Q2`
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 3 (refusal code — precedence between `predict.score` and `K-OBS`)
- **Verification:** Verified against §27.3 (L5780, L5802), §56.4 `BD-104` (L13842), §56.5 `BD-156` (L14008), and `BD-157` (L14009). In `BD-157` (`G-GYM-09` full run), a pre-seal-acquired, post-seal-ingested measurement crosses both `predict.score` (`FCHEM-GYM-PRESEAL-INGEST` [850], L14009) and `K-OBS` A1/A2 (`FCHEM-CLM-SEAL-AFTER-ACQUISITION` / `FCHEM-CLM-NONCE-PRESEAL`, L5802), and the plan does not specify top-level refusal precedence when both fire. Fixing `FCHEM-GYM-PRESEAL-INGEST` [850] as the top-level refusal at the `predict.score` boundary with the underlying `K-OBS` clause code preserved in structured cause metadata matches `BD-104` (L13842) and `BD-157` (L14009) while keeping both layers auditable and fail-closed.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §27.3 (L5802) and §56.5 `BD-157` (L14009):
    - In `BD-157` (L14009): replace `every planted pre-seal measurement refused [850];` with `every planted pre-seal measurement refused with top-level \`FCHEM-GYM-PRESEAL-INGEST\` [850] at \`predict.score\` and the underlying K-OBS clause code (\`FCHEM-CLM-SEAL-AFTER-ACQUISITION\` / \`FCHEM-CLM-NONCE-PRESEAL\`) preserved in structured cause metadata (zero admission on either layer; beads R1);`.
- **`br` changes:** `BD-157` (`fc-bd-157-zgfm`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Failure modes and refusals`. No edge change.

---

### R1P-130 — `BD-168` (`adapters/mcp/`) nightly toolchain pin alignment with `fastmcp_rust 83e918637`
- **Sources:** `agy_b1`, `BD-168`, `P-07` & `Q4` (part 2)
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 7 (wording — toolchain pin alignment in separate MCP workspace)
- **Verification:** Verified against §42.7 (L9902: `fastmcp_rust` `Cargo.lock` resolves `asupersync 0.6.2` and `"pins nightly-2026-08-25"`), §29.5 (L6265), `ADR-013` (`nightly-2026-08-31`), and `BD-168` (L14027). Because `adapters/mcp/` is its own workspace with its own approved runtime identity in `registries/runtime-identity.toml`, the plan should state explicitly whether `adapters/mcp/rust-toolchain.toml` uses `ADR-013` (`nightly-2026-08-31`) or carries an isolated `nightly-2026-08-25` override if `fastmcp_rust 83e918637` fails to build on `2026-08-31`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §42.7 (after L9902) and §56.5 `BD-168` (L14027):
    - In `BD-168` (L14027): replace `G-SUB-02 there (the MCP workspace's approved runtime id, §42.7)` with `G-SUB-02 there (the MCP workspace's approved runtime id and toolchain pin in \`registries/runtime-identity.toml\`: \`nightly-2026-08-31\` per ADR-013, or an isolated \`nightly-2026-08-25\` override if \`fastmcp_rust 83e918637\` requires it, §42.7; beads R1)`.
- **`br` changes:** `BD-168` (`fc-bd-168-ypcv`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## OPEN items and defaults in force`. No edge change.

---

### R1P-131 — `BD-188` omits constraint-algorithm rule and C1 decomposition needed by `BD-189` (`BET-18`)
- **Sources:** `cc_b2t`, `BD-188`, `Q1` & `Q2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — missing engine requirement for downstream `BD-189`)
- **Verification:** Checked against §17.1 (L3635 `Velocity Verlet; SHAKE/RATTLE for X–H bonds at 2 fs [U]`, L3667–L3668 `BET-18` C1 vs C2), `BD-188` (L14041), and `BD-189` (L14042):
  1. `BD-188` (L14041) does not mention SHAKE/RATTLE constraints; its NVE energy-drift control must therefore pass at the frozen timestep without constraints (or with constraints explicitly implemented and declared in `g-rung-15.toml` if used).
  2. `BD-189` (L14042) runs `BD-188`'s extended `probes/w7-md-pilot/` engine under both a fixed worker partition (`C2`) and a thread-count-independent decomposition (`C1`) to measure `BET-18`'s throughput ratio, yet `BD-188`'s Done-when omits implementing the `C1` decomposition! Adding C1/C2 support to `BD-188`'s Done-when closes the handoff gap cleanly.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.5 `BD-188` (L14041):
    - Current: `PD-28 (a planted Newton's-third-law violation) fails and the energy-drift control passes;`
    - Replacement: `both C2 (fixed worker partition) and C1 (thread-count-independent decomposition) modes for BD-189's BET-18 measurement; PD-28 (a planted Newton's-third-law violation) fails and the energy-drift control passes at the frozen timestep without bond constraints (or with declared constraints if added to \`g-rung-15.toml\`; beads R1);`
- **`br` changes:** `BD-188` (`fc-bd-188-4gc3`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design`. No edge change.

---

### R1P-132 — `BD-189` C1/C2 run-charging boundary, cap-stopped timing rule, and missing PD ID for post-freeze / ineligible receipts
- **Sources:** `cc_b2t`, `BD-189`, `Q3` (and inline `[U]` items on freeze/ineligible receipts & cap-stopped runs)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — RULE 1.1 accounting) & 4 (gate with no planted defect ID)
- **Verification:** Checked against `BD-189` (L14042) and §50.2 `G-RUNG-15` (L12174):
  1. `BD-189` requires both production ns/run and the C1/C2 throughput ratio (`BET-18`) under RULE 1.1 (`OPEN-OWN-02` default: no chains), without stating whether C1 and C2 are separate capped RULE 1.1 runs or whether the C2 production-ns run may serve as the C2 denominator, or whether a cap-stopped run yields an eligible timing. Fail-closed rule: each timed configuration (`C2`, `C1`) is its own capped RULE 1.1 run (charged and receipted independently); C2's production-ns run serves as the C2 denominator when executed from the identical frozen `g-rung-15.toml` BLAKE3; a run terminated by the cap before its declared timing window closes yields no eligible receipt (`NoClaim`).
  2. `G-RUNG-15` requires rejecting post-freeze edits and ineligible W7/micro-benchmark receipts, with no PD ID named; minting **`PD-550`** closes that gap cleanly.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.5 `BD-189` (L14042):
    - Current: `One capped RULE 1.1 run (\`timeout 3600\`, ≤ 8 threads, ≤ 16 GiB) gives production ns per run with scope and resource receipts; the same case at a fixed worker partition (C2) and with a thread-count-independent decomposition (C1) gives BET-18's throughput ratio.`
    - Replacement: `Each timed configuration (C2 fixed worker partition, whose production-ns receipt serves as C2's denominator when run on the identical frozen BLAKE3, and C1 thread-count-independent decomposition) is its own capped RULE 1.1 run (\`timeout 3600\`, ≤ 8 threads, ≤ 16 GiB) with scope and resource receipts; a run stopped by the cap before its declared timing window closes yields no eligible receipt, and a post-freeze-edited case or W7/micro-benchmark receipt offered as G-RUNG-15's is rejected (PD-550; beads R1).`
  - §50.2 `G-RUNG-15` row (L12174): cite `PD-550` in the Evidence cell.
  - Appendix K (PD table): add `| PD-550 | post-freeze edited \`g-rung-15.toml\` or W7/micro-benchmark receipt offered as G-RUNG-15's timing receipt | §50.2 (G-RUNG-15; BD-189; beads R1) |`.
- **`br` changes:** `BD-189` (`fc-bd-189-ryba`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### Gate arms, planted defects and honest controls`. No edge change.

---

### R1P-133 — `BD-174` phase-timing seam on W7 probe fold into M3 `fchem-rung-md` and `KILL-RUNG-04` cross-case
- **Sources:** `agy_b2`, `BD-174`, `P-01` & `Q-01`
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 2 (missing dependency — M2 bead requiring M3 crate, §56.7 rule 3) & 7 (wording)
- **Verification:** Verified against §44.2 row 16 (L10421: `fchem-rung-md` opens at **M3**), §54.5, §56.6 (L14080), and `BD-174` (L14043, M2 month 12). `BD-174`'s ending `"the W7 probe is folded into rung-md or frozen"` asks M2 to fold code into an M3 crate that does not yet exist (§56.7 rule 3 violation!). Also, if month-12 all-atom throughput passes `≥ 0.21 ns/run` while M1 `KILL-RUNG-04` (`BET-09`) fired, `fchem-rung-md` stays gated per §54.5 / L14043 (`"≥ 0.21 with BET-09 passed → all-atom eligible"` and `"stays gated, never dropped, if KILL-RUNG-04 fired"`), and the W7 probe freezes immediately.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.5 `BD-174` (L14043):
    - Current: `the W7 probe is folded into rung-md or frozen`
    - Replacement: `the binding W7-probe disposition is recorded (scheduled for fold into \`fchem-rung-md\` in M3's §56.6 SR3 bead if BET-09 passed, or frozen immediately if KILL-RUNG-04 fired — keeping \`fchem-rung-md\` gated even if K2 throughput ≥ 0.21 ns/run; beads R1)`
- **`br` changes:** `BD-174` (`fc-bd-174-9162`): update `## Done when (plan text, verbatim)` and acceptance item 1. No edge change.

---

### R1P-134 — `BD-175` missing ancestors (`BD-400`, `BD-403`, `BD-404`) for M2 ADR-063 modules' "current state"
- **Sources:** `agy_b2`, `BD-175`, `P-02`
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 2 (another missing dependency — sequencing of M2 module state reporting)
- **Verification:** Verified against `BD-175` (L14044, `Depends on: BD-143, BD-139`) and §56.5. None of the three M2 ADR-063 module beads (`BD-400` L14028, `BD-403` L14037, `BD-404` L14038) is an ancestor of `BD-175` (and all three are in Widest D-003 closure, whereas `BD-175` stays live under Widest D-003!). Therefore `BD-175` cannot wait on `BD-400`/`BD-403`/`BD-404`; clarifying that `BD-175` writes the initial M2 12-module table (`scheduled`/`gated` per `BD-143`'s branch manifest) and `BD-180` reconciles their final M2 active-or-shelved states fixes the seam without adding D-003-breaking edges.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.5 `BD-175` (L14044):
    - Current: `each module's home, phase, gates, kill, shelved form and current state,`
    - Replacement: `each module's home, phase, gates, kill, shelved form and current M2-entry state (\`scheduled\`/\`gated\` per BD-143's branch manifest; BD-180 reconciles the final M2 active-or-shelved states of BD-400, BD-403 and BD-404 at exit; beads R1),`
- **`br` changes:** `BD-175` (`fc-bd-175-zoev`) and `BD-180` (`fc-bd-180-i327`): update `## Done when (plan text, verbatim)` on `BD-175` (and acceptance item 1) and note final 12-module table reconciliation in `BD-180`. No edge change.

---

### R1P-135 — Harmonize `CAP-QUEUED` vs. `G-PORT-101` `design (unfunded/gated)` across §54.9, `BD-175` and `BD-310`
- **Sources:** `agy_b2`, `BD-175`, `P-03` & `Q-02`; **`cc_b3t`, `BD-310`, `P2`** (cross-family duplicate merged!)
- **Family:** `both` (independently found by Gemini `agy_b2` and Claude `cc_b3t`, verified against plan)
- **Category:** 7 (wording — terminology conflict across §54.9, §56.7, `BD-175`, `BD-310`)
- **Verification:** Checked verbatim in §54.9 (L13015: `` `CAP-QUEUED`, meaning never entered because the portfolio was full ``) and §56.7 item 5 (L14188: `` never `CAP-QUEUED`, which means a full portfolio ``) against `BD-175` (L14044: `"every lane not yet entered recorded CAP-QUEUED with its re-open trigger ... and a gated, unfunded lane is reported as a design with re-entry criteria, not as active work (G-PORT-101)"`) and `BD-310` (L14060: `"capped lanes not entered recorded CAP-QUEUED"`). A lane whose entry gate has not yet passed or that is unfunded is **not** held back by a full portfolio cap; labelling it `CAP-QUEUED` directly contradicts §54.9 L13015 and §56.7 L14188! Restricting `CAP-QUEUED` to eligible capped lanes held strictly by the ≤ 2 SRM / ≤ 3 §28A portfolio cap, and classifying entry-gate-blocked or unfunded lanes as `design (unfunded/gated)` with re-entry criteria per `G-PORT-101` (becoming `UNMEASURED-KILLED` / `Unavailable` if their entry gate never opens by deadline), eliminates the contradiction in both beads.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.5 `BD-175` (L14044):
    - Current: `every lane not yet entered recorded \`CAP-QUEUED\` with its re-open trigger, never closed as dropped (ADR-015).`
    - Replacement: `every eligible lane held back strictly by the ≤ 2 portfolio cap recorded \`CAP-QUEUED\` with its re-open trigger, and every entry-gate-blocked or unfunded lane recorded as \`design (unfunded/gated)\` with re-entry criteria (G-PORT-101), never closed as dropped (ADR-015; beads R1).`
  - §56.5 `BD-310` (L14060):
    - Current: `capped lanes not entered recorded \`CAP-QUEUED\`;`
    - Replacement: `eligible capped lanes held back by the ≤ 3 cap recorded \`CAP-QUEUED\`, and entry-gate-blocked or unfunded lanes recorded as \`design (unfunded/gated)\` with re-entry criteria per G-PORT-101 (never active, never dropped; beads R1);`
- **`br` changes:** `BD-175` (`fc-bd-175-zoev`) and `BD-310` (`fc-bd-310-v5sh`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design`. No edge change.

---

### R1P-136 — `BD-304` `fchem-durability::coating::initial_water` slot resolution (L3 layering) and unnamed J-B film-cure journey path (`BD-302`, `BD-304`)
- **Sources:** `agy_b2`, `BD-304`, `P-08` & `Q-07`; **`cc_b3t`, `BD-302`, `P3`** (cross-family duplicate on J-B film-cure journey directory merged!)
- **Family:** `both` (J-B film-cure journey path independently found by Gemini `agy_b2` and Claude `cc_b3t`; `initial_water` consumer slot resolution is Gemini-only in `agy_b2` — Phase C Claude verifier should double-check the `SlotSpec` part)
- **Category:** 2 (missing dependency / crate layering L3) & 7 (wording — unnamed journey directory)
- **Verification:**
  1. `BD-304` (L14055, WP-40, `fchem-process`, deps `BD-302, BD-190`) emits `initial_water` to `fchem-durability::coating::initial_water` (the single water entry viewed by `CoatingState.water`). Neither `BD-146` nor `BD-354` (both WP-17, `fchem-durability`) is an ancestor of `BD-304`. **Correction to `agy_b2 P-08` edge option:** per §44.2 (L10422, L10423), BOTH `fchem-process` and `fchem-durability` are **L3** crates (`fchem-process` deps: `formulation, specimen, claim, thermo-bridge` — NO edge to `fchem-durability`!), and WP-40 does NOT draw on WP-17 (§55.1 L13442). Adding `BD-304 → BD-354` or `BD-146` would create an unnecessary cross-WP edge and encourage an L3→L3 layering violation. Registering `fchem-durability::coating::initial_water`'s consumer `SlotSpec` ID in L1 `fchem-claim` (already an ancestor of both `BD-304` and `BD-146`/`BD-354`, matching `R1P-140`'s `fchem-laws::*` pattern) lets `G-RUNG-09` resolve the consumer cleanly while preserving the single-inventory `CoatingState.water` invariant!
  2. Both `BD-302` (L14053: `"e2e: the J-B film-cure stage with JSON-lines logs per §56.0"`) and `BD-304` (L14055: `"e2e: the J-B film-cure stage ahead of J-B-03, logged"`) leave the `data/journeys/<id>/` directory unnamed, and §37.2 omits it. Naming **`data/journeys/j-b-film-cure/`** (coordinated with `R1P-109`'s §37.2 update) fixes both beads and §37.2.
- **Disposition:** `Accept with correction` (reject the cross-WP `BD-304 → BD-354`/`BD-146` edge option; register the consumer `SlotSpec` in L1 `fchem-claim` and name `data/journeys/j-b-film-cure/`)
- **Exact edit (plan):**
  - §56.5 `BD-302` (L14053): replace `e2e: the J-B film-cure stage with JSON-lines logs per §56.0` with `e2e: \`data/journeys/j-b-film-cure/\` runs the J-B film-cure stage with JSON-lines logs per §56.0 (beads R1)`.
  - §56.5 `BD-304` (L14055):
    - Current: `and \`initial_water\` to \`fchem-durability::coating::initial_water\`, the water entry of the coating's one species inventory that \`CoatingState.water\` views, never a second store`
    - Replacement: `and \`initial_water\` to \`fchem-durability::coating::initial_water\` (consumer \`SlotSpec\` registered in L1 \`fchem-claim\` so G-RUNG-09 resolves without an L3→L3 edge; the water entry of the coating's one species inventory that \`CoatingState.water\` views, never a second store; beads R1)`
    - Current ending: `e2e: the J-B film-cure stage ahead of J-B-03, logged`
    - Replacement: `e2e: \`data/journeys/j-b-film-cure/\` runs the J-B film-cure stage ahead of J-B-03, logged (beads R1)`
  - §37.2 (L8226–L8227): include `j-b-film-cure/` alongside the M1/M2 journey directories added in `R1P-109`.
- **`br` changes:** `BD-302` (`fc-bd-302-yntd`) and `BD-304` (`fc-bd-304-f8a3`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check` (removing `[U]` on the journey directory). No edge change.

---

### R1P-137 — `BD-187` missing `BD-146` ancestor for `FCHEM-DUR-CHEMICAL-SET` (already owned by L1 `fchem-claim`)
- **Sources:** `agy_b2`, `BD-187`, `P-04`
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 2 (missing dependency — refuted edge option) & 6 (owner clarification)
- **Verification:** Checked against §29.6 (L6386, L6394), §56.5 `BD-187` (L14046), and `check_beads_dag.py` D-003 widest closure!
  - **Correction to `agy_b2 P-04` option 2:** adding `BD-187 → BD-146` is **forbidden** by the branch graph — `BD-146` is a Widest D-003 seed, whereas `BD-187` MUST stay LIVE under Widest D-003 (it is one of `BD-177`'s explicit Widest D-003 producers, §56.5 L13979)!
  - **Existing plan resolution:** §29.6 L6386 + L6394 (`| DUR | fchem-claim, fchem-durability; ... |`) ALREADY makes L1 `fchem-claim` (which IS an ancestor of `BD-187` via `BD-045`, Python check: `True`) an owning crate of ALL `DUR` codes, including `FCHEM-DUR-CHEMICAL-SET` (L6376)! Explicitly noting in `BD-187` L14046 that `FCHEM-DUR-CHEMICAL-SET` is carried in shared L1 `fchem-claim` (switching to `FCHEM-PROT-NO-ADMITTED-RUNG` under widest D-003 only because `fchem-durability` is gated) settles the seam with zero edge change.
- **Disposition:** `Accept with correction` (reject the D-003-breaking `BD-187 → BD-146` edge option; clarify L1 `fchem-claim` ownership already given by §29.6 L6386/L6394)
- **Exact edit (plan):**
  - §56.5 `BD-187` (L14046):
    - Current: `On all forms the chemical part refuses \`FCHEM-DUR-CHEMICAL-SET\` (§38.7) until the M3 discrimination step (§56.6),`
    - Replacement: `On all forms the chemical part refuses \`FCHEM-DUR-CHEMICAL-SET\` (carried in shared L1 \`fchem-claim\` per §29.6 so BD-187 stays decoupled from BD-146; §38.7; beads R1) until the M3 discrimination step (§56.6),`
- **`br` changes:** `BD-187` (`fc-bd-187-ca5r`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Failure modes and refusals`. No edge change.

---

### R1P-138 — `BD-184` unlinked M2 rung ancestors (`BD-145`, `BD-190`) for §37.6 `J-C-01` stages
- **Sources:** `agy_b2`, `BD-184`, `P-05`
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 2 (missing dependency — intentionally unlinked to preserve widest D-003)
- **Verification:** Verified against §37.6 (L8398–L8423), §56.5 (L13979, L14047), and `check_beads_dag.py`: `J-C-01`'s illustrative TIM pad stages touch `fchem-rung-meso` (`BD-145`) and film-migration bleed (`BD-190`), both of which are in Widest D-003 closure, whereas `BD-184` (`Depends on: BD-112, BD-152, BD-166`) is intentionally LIVE under Widest D-003 as a producer for `BD-177`. Stating explicitly in `BD-184` that stages whose rung crates are absent or gated under the active branch honestly refuse `FCHEM-PROT-NO-ADMITTED-RUNG` naming the rung gap keeps `BD-184` self-contained across all branch projections.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.5 `BD-184` (L14047):
    - Current: `a missing observable returns \`FCHEM-PROT-NO-ADMITTED-RUNG\` naming the rung gap;`
    - Replacement: `a missing observable or a stage whose rung crate (such as \`fchem-rung-meso\`, BD-145/BD-190) is absent or gated under the active branch returns \`FCHEM-PROT-NO-ADMITTED-RUNG\` naming the rung gap (keeping BD-184 unlinked from D-003-gated rungs; beads R1);`
- **`br` changes:** `BD-184` (`fc-bd-184-4zq5`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design`. No edge change.

---

### R1P-139 — `BD-184` `FCHEM-GYM-EXTENSION-GAP` 6-part emitter vs. `"zero Rust outside data/"`
- **Sources:** `agy_b2`, `BD-184`, `P-06` & `Q-03`
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 6 (owner/scope mismatch) & 7 (wording)
- **Verification:** Verified against `BD-112` (M1, L13856), `BD-184` (M2, L14047), §29.6 (L6396: `FCHEM-GYM-EXTENSION-GAP`, owned by `fchem-vv` with `fchem-gym`), and §37.6 (L8438, L8451, L8488 `G-GYM-102`). `BD-112` does not mention `FCHEM-GYM-EXTENSION-GAP` — it first appears in M2 at `BD-184` (`G-GYM-102` level-1 arm), yet `BD-184`'s Done-when requires `"zero new crates and zero Rust outside data/"` alongside emitting `FCHEM-GYM-EXTENSION-GAP`'s 6-part contract. Clarifying that `"zero Rust outside data/"` governs the J-C flagship addition itself (`INV-WEDGE-01`: zero flagship identifiers in any crate) while the generic, flagship-blind `FCHEM-GYM-EXTENSION-GAP` 6-part emitter is allowed as generic `fchem-gym`/`fchem-cli` infrastructure (in `BD-112` or `BD-184`) resolves the literal contradiction cleanly.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.5 `BD-184` (L14047):
    - Current: `run with zero new crates and zero Rust outside \`data/\`;`
    - Replacement: `run with zero new crates and zero flagship-specific Rust outside \`data/\` (INV-WEDGE-01; generic, flagship-blind 6-part \`FCHEM-GYM-EXTENSION-GAP\` emission lives in \`fchem-gym\`/\`fchem-cli\`; beads R1);`
- **`br` changes:** `BD-184` (`fc-bd-184-4zq5`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Scope`. No edge change.

---

### R1P-140 — `BD-303` `fchem-laws::fchem-cellular-<model>::*` consumer `SlotSpec` registration under `KILL-WK-03`
- **Sources:** `agy_b2`, `BD-303`, `P-07`
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 2 (another missing dependency — worker-gated consumer)
- **Verification:** Verified against `BD-303` (L14054, WP-40, deps `BD-302, BD-145, BD-400`), `BD-148` (L13995, WP-26, worker `fchem-laws`), §12.7 `G-RUNG-09` (L2766, L12177: `"every consumer id resolves"`), and `check_beads_dag.py` (`WK_COMMON_GATED = B(148, 161, 169)`). `BD-303` emits `open_cell_fraction` and `relative_density` to `fchem-laws::fchem-cellular-<model>::*`, yet `BD-148` is NOT an ancestor of `BD-303` and is gated under `KILL-WK-03`/`NR` (while `BD-303` stays live!). Registering `fchem-laws::fchem-cellular-<model>::*` consumer `SlotSpec` IDs in L1 `fchem-claim` (already an ancestor, matching `R1P-136`) with branch-aware `G-RUNG-09` handling when `BD-148` is gated keeps `BD-303` worker-independent.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.5 `BD-303` (L14054):
    - Current: `open-cell fraction emitted as SeedPrior with its label in every passport;`
    - Replacement: `open-cell fraction and relative density emitted as SeedPrior with their labels in every passport (\`fchem-laws::fchem-cellular-<model>::*\` consumer \`SlotSpec\` IDs registered in L1 \`fchem-claim\` so G-RUNG-09 resolves without a worker dependency and under KILL-WK-03; beads R1);`
- **`br` changes:** `BD-303` (`fc-bd-303-akup`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design`. No edge change.

---

### R1P-141 — `BD-309` missing `BD-458` ancestor for `G-GYM-40` arm (r) EP-24 contamination screening
- **Sources:** `agy_b2`, `BD-309`, `P-09` & `Q-05`
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 2 (another missing dependency — cross-WP timing)
- **Verification:** Checked §50.2 `G-GYM-40` (L12211), `BD-309` (L14059, WP-41, deps `BD-306, BD-154, BD-300`), `BD-458` (L14010, WP-22, `EvaluationThreatModel`), and §55.1 WP-41 (L13443: `Draws on: WP-16, WP-19, WP-28, WP-31, WP-40` — WP-41 does NOT draw on WP-22, and WP-41 is one of the 6 WPs outside the 35-WP SCC!). Adding `BD-309 → BD-458` would introduce a new cross-WP edge into WP-22 solely for a screening check that is only executed when arm (r) scores at **M3** (after `BD-180`, where `BD-458` is already closed!). **Correction to `agy_b2 P-09`:** reject the edge option and adopt option 2 — `BD-309` seals the EP-24 contamination-screening precondition in its frozen design contract, and M3 arm (r) executes it through `BD-458`'s `EvaluationThreatModel` before any outcome access.
- **Disposition:** `Accept with correction` (avoid cross-WP edge `BD-309 → BD-458`; seal EP-24 precondition in `BD-309` and execute via `BD-458` before M3 arm (r) scoring)
- **Exact edit (plan):**
  - §56.5 `BD-309` (L14059):
    - Current: `for arm (r), the held-out measured set identified, its route clusters checked disjoint from calibration, and sealed or custodian-held before any outcome access,`
    - Replacement: `for arm (r), the held-out measured set identified, its route clusters checked disjoint from calibration, the EP-24 public-data contamination-screening precondition sealed (executed via BD-458's \`EvaluationThreatModel\` after BD-180 before any M3 arm (r) outcome access; beads R1), and sealed or custodian-held before any outcome access,`
- **`br` changes:** `BD-309` (`fc-bd-309-jhca`): update `## Done when (plan text, verbatim)`, acceptance item 1, and remove `[U]` on EP-24 timing. No edge change.

---

### R1P-142 — `BD-311` / `BD-180` M2 sibling receipt coverage for `xtask scorecards`, and §47.5 CI table omission
- **Sources:** `agy_b2`, `BD-311`, `BD-180`, `P-10` & `Q-06`
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 2 (missing dependency — sibling receipt timing) & 7 (wording — §47.5 CI table omission)
- **Verification:** Checked `BD-311` (L14061, WP-41, `Depends on: BD-178, BD-177`), `BD-180` (L14062, `Depends on: ... BD-311 ...` plus all 25 other M2 terminal beads), and §47.5 (L11116–L11137). Verified that M2 siblings `BD-307`, `BD-158`, `BD-162`, `BD-163`, `BD-176`, `BD-459`, `BD-175`, and `BD-310` are NOT ancestors of `BD-311`, and §47.5's CI table omits `xtask scorecards` (`G-PORT-100`). Adding 8+ cross-WP edges into `BD-311` would tangle WP-41; instead clarifying that `BD-311`'s e2e runs over receipts from its ancestors (surfacing not-yet-closed siblings as explicit `Pending` coverage deficits, never coerced to pass) while `BD-180` re-runs `xtask scorecards` over the complete closed M2 receipt set for `G-PORT-100`/`KILL-PORT-100`, and adding `xtask scorecards` to §47.5, solves both issues cleanly.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.5 `BD-311` (L14061):
    - Current: `e2e: the M2 scorecards for the journeys that exist, logged`
    - Replacement: `e2e: \`xtask scorecards\` runs over the receipts available from BD-311's ancestors (surfacing not-yet-closed M2 siblings explicitly as \`Pending\` coverage deficits, never pass), logged (full M2 set scored at BD-180; beads R1)`
  - §56.5 `BD-180` (L14062):
    - Current: `the three scorecards (BD-311; §54.15, G-PORT-100);`
    - Replacement: `the three scorecards re-run by \`xtask scorecards\` (BD-311) over the complete closed M2 receipt set (§54.15, G-PORT-100 / KILL-PORT-100; beads R1);`
  - §47.5 CI table (after L11136): add `| \`xtask scorecards\` (phase exit / on demand) | Three independent scorecards (engineering, scientific-capability, research-value); PD-149, PD-265 | G-PORT-100; KILL-PORT-100, KILL-WEDGE-14 (BD-311; beads R1) |`.
- **`br` changes:** `BD-311` (`fc-bd-311-ejre`) and `BD-180` (`fc-bd-180-i327`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### End-to-end journey check`. No edge change.

---

### R1P-143 — `BD-180` omits `BD-403` (`G-DUR-61`) and `BD-404` (`G-DUR-60`) from its explicit M2 non-wedge module list
- **Sources:** `agy_b2`, `BD-180`, `P-11`
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 6 (register/acceptance mismatch between §54.4 and `BD-180`)
- **Verification:** Checked §54.4 Acceptance (L12937: `"Modules (§54.9; each passes or is shelved under §56.7 item 5, never blocking the exit): G-DUR-60 arm (a) (BD-404), G-DUR-61 arms (a), (b), (d) and (e) (BD-403) and G-RUNG-61's synthetic arms (BD-400) (R5 review)"`) against `BD-180` (L14062), which explicitly names only `G-RUNG-61 (BD-400), or BD-400's §54.9 shelving record under its shelved form (a record edge, §56.7 item 5; R4 review)` and omits `BD-403` and `BD-404` (both already transitive ancestors of `BD-180` via `BD-172 → BD-177`). **Careful check against `check_beads_dag.py` L454–L462:** `SHELVING_RECORD` matches `\b(BD-\d+)'s §54\.9 shelving record\b` only for `rec_edges = succ[mod] & set(records)`; `BD-400` has `rec_edges = ['BD-180']` while `BD-403` and `BD-404` have `rec_edges = []` (reaching `BD-180` via `BD-172`'s shelved-input form). Keeping `BD-400`'s exact `"BD-400's §54.9 shelving record"` phrase intact and citing `BD-403` and `BD-404` (or their §54.9 shelving records carried through `BD-172`, deferred only under widest D-003) satisfies both §54.4 L12937 and `check_beads_dag.py`!
- **Disposition:** `Accept with correction` (preserve `BD-400`'s exact record-edge wording and note `BD-403`/`BD-404` reach `BD-180` via `BD-172` and defer under widest D-003)
- **Exact edit (plan):**
  - §56.5 `BD-180` (L14062):
    - Current: `G-RUNG-61 (BD-400), or BD-400's §54.9 shelving record under its shelved form (a record edge, §56.7 item 5; R4 review),`
    - Replacement: `G-RUNG-61 (BD-400), or BD-400's §54.9 shelving record under its shelved form (a record edge, §56.7 item 5; R4 review), G-DUR-60 arm (a) (BD-404) and G-DUR-61 arms (a), (b), (d), (e) (BD-403) (or their §54.9 shelving records cited via BD-172's shelved-input form, deferred only under widest D-003; §54.4; beads R1),`
- **`br` changes:** `BD-180` (`fc-bd-180-i327`): update `## Done when (plan text, verbatim)` and acceptance item 1. No edge change.

---

### R1P-144 — `BD-309` has no §29.6 refusal code for an incomplete logged-history assay-count panel (`G-GYM-40`)
- **Sources:** `agy_b2`, `BD-309`, `Q-04`
- **Family:** `gemini-only` (needs Phase C verification by Claude)
- **Category:** 3 (refusal code)
- **Verification:** Verified against §54.15 (L13213–L13216: `"A retrospective assay-count claim is scored only on a sealed panel where every assay either policy can request has a recorded outcome ... without that panel the count is unidentified (R5 review)"`), `BD-309` (L14059: `"a planted logged-history comparison missing a requested assay refused as unidentified"`), and §29.6 (L6362–L6377, L6396). No existing `FCHEM-GYM-*` code covers an unidentified retrospective assay-count comparison over an incomplete logged history (`-UNOBSERVABLE` is forward-operator state/mechanism non-identifiability; `-CENSORED-SCOPE` is outcome-dependent withdrawal/IPCW). Minting **`FCHEM-GYM-PANEL-INCOMPLETE`** in §29.6 GYM row (L6396) and Appendix K covers this distinct failure mode cleanly.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §29.6 GYM row (L6396): append ` · -PANEL-INCOMPLETE (a retrospective assay-count comparison over a logged history missing any assay a compared policy can request, listing missing \`(candidate_id, assay_id)\` pairs; §54.15, G-GYM-40; beads R1)` (update §29.6 L6387 count in Phase B).
  - §54.15 (L13216) and §56.5 `BD-309` (L14059): cite `FCHEM-GYM-PANEL-INCOMPLETE` on the unidentified logged-history refusal.
  - Appendix K (FCHEM table): add `| FCHEM-GYM-PANEL-INCOMPLETE | Retrospective assay-count comparison missing an assay a compared policy can request | §54.15 (also §29.6, G-GYM-40; BD-309; beads R1) |`.
- **`br` changes:** `BD-309` (`fc-bd-309-jhca`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Failure modes and refusals` (replacing `[U]` `UnidentifiedAssayCount` with `FCHEM-GYM-PANEL-INCOMPLETE`). No edge change.

---

### R1P-145 — `BD-308` requires `GF-45` known-answer test while `BD-145` (`fchem-rung-meso`) is D-003-gated and L3
- **Sources:** `cc_b3t`, `BD-308`, `BD-308 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (missing dependency — proposed edge refuted by D-003 closure and L1/L3 layering)
- **Verification:** Checked `BD-308` (L14058, WP-40, `fchem-formulation`, `fchem-claim`, `Depends on: BD-143`), §31.3 `GF-45` (L6932: `"for t ≪ d²/α_top, a layered body's contact temperature equals the two-semi-infinite-bodies contact temperature of the top layer"`), `PD-231` (recomputed in `python3`: `k = diag(1, 1, 4)` rotated `45°` about axis 2 gives co-rotated through-thickness `4.000000` vs unrotated-tensor mutant `sin²(45°)·1 + cos²(45°)·4 = 2.500000`, matching plan!), and `check_beads_dag.py` Widest D-003 closure!
  - **CRITICAL CORRECTION to `BD-308 P1`:** `BD-308 P1` proposed adding edge `BD-308 → BD-145`. That edge is **forbidden** for two independent reasons: (1) `BD-145` (`fchem-rung-meso`) is a **Widest D-003 seed**, whereas `BD-308` MUST stay **LIVE** under Widest D-003 (`BD-180 → BD-308` is NOT released in §56.5 L13947!), so adding `BD-308 → BD-145` would pull `BD-308` into D-003 closure and **FAIL `check_beads_dag.py`**; (2) `BD-308` edits L1 crates (`fchem-formulation`, `fchem-claim`), whereas `BD-145` is L3 (`fchem-rung-meso`).
  - **Clean fix:** Clarify in `BD-308` L14058 that `GF-45` in `BD-308` tests the closed-form early-time two-semi-infinite-bodies top-layer contact-temperature formula on `MaterialArchitecture`'s top layer (self-contained in `BD-308`, matching the fail-closed default `cc_b3t` already wrote in `BD-308`!), while the full layered conduction solver is checked against `GF-45` in M3 `G-RUNG-42` (§50.2 L12208).
- **Disposition:** `Accept with correction` (reject the D-003-breaking / L1→L3 `BD-308 → BD-145` edge; scope `BD-308`'s `GF-45` check to the closed-form early-time top-layer check, with full conduction verified in M3 `G-RUNG-42`)
- **Exact edit (plan):**
  - §56.5 `BD-308` (L14058):
    - Current: `GF-45 as a known-answer test;`
    - Replacement: `GF-45 as a closed-form early-time top-layer contact-temperature known-answer test over \`MaterialArchitecture\` (full layered conduction checked at M3 G-RUNG-42; beads R1);`
- **`br` changes:** `BD-308` (`fc-bd-308-5mdw`): update `## Done when (plan text, verbatim)`, acceptance item 1, and remove `[U]` on P1. No edge change.

---

### R1P-146 — §30.2 `CandidateDesign` row omits `architecture`, and `BD-308` leaves its e2e J-A journey directory unnamed
- **Sources:** `cc_b3t`, `BD-308`, `BD-308 P2` & `BD-308 P3`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — schema table omission & unnamed e2e path)
- **Verification:** Checked §30.2 `CandidateDesign` row (L6585: `| CandidateDesign | candidate | fchem-formulation | (FormulationId, ProcessRouteId); edits are realizable inputs only. |`), which omits `architecture: Option<MaterialArchitecture>` required by `BD-308` (L14058) so two candidates differing only in architecture never share a digest/ID. Also `BD-308` (L14058) ends `"e2e: an architecture-tagged J-A candidate round-tripped and logged"` without naming `data/journeys/j-a-01-touch/`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §30.2 `CandidateDesign` row (L6585):
    - Current: `(FormulationId, ProcessRouteId); edits are realizable inputs only.`
    - Replacement: `(FormulationId, ProcessRouteId, Option<MaterialArchitecture>)` (content-addressed when `Some`, `None` equivalent to one uniform layer per BD-308; edits are realizable inputs only; beads R1).
  - §56.5 `BD-308` (L14058):
    - Current: `e2e: an architecture-tagged J-A candidate round-tripped and logged`
    - Replacement: `e2e: an architecture-tagged \`data/journeys/j-a-01-touch/\` candidate round-tripped and logged (beads R1)`
- **`br` changes:** `BD-308` (`fc-bd-308-5mdw`): update `## Done when (plan text, verbatim)`, acceptance item 1, and remove `[U]` caveats on P2/P3. No edge change.

---

### R1P-147 — `BD-306` / §20A.6 `PD-220` and `PD-221` name no §29.6 refusal codes
- **Sources:** `cc_b3t`, `BD-306`, `BD-306 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 3 (refusal code)
- **Verification:** Checked §20A.6 (L4383–L4384), §29.6 (L6396, L6402), and `BD-306` (L14052). Also independently recomputed ALL §20A.6 binomial bounds in `python3`: power `0.80` over `n=200` gives `P(X≤145)=0.006567`, `P(X≤146)=0.010285` (1% lower bound `146`); null `α=0.05` gives `P(X≤17)=0.987911`, `P(X≤18)=0.994176` (`18`); null `α=0.05/6` gives `P(X≤4)=0.973048`, `P(X≤5)=0.992978` (`5`); raw-loss null `p=0.5` gives `P(X≤18)=1.284e-35`; `0.8^40 = 1.329228e-04` — all exact! For refusal codes:
  1. `PD-220` (`"a split that puts runs of one route cluster on both sides"`): maps directly to existing **`FCHEM-DATA-SPLIT-CUTS-GROUP`** (§29.6 L6402) with each route cluster registered as a `DependenceGroupId`.
  2. `PD-221` (`"a formulation-only baseline that receives a route input or is fitted on held-out clusters"`): the held-out-cluster fitting arm maps directly to existing **`FCHEM-DATA-CIRCULAR-TARGET`** (`TrainTestLeakage`, §29.6 L6402), while a formulation-only baseline receiving a forbidden route input is a distinct baseline-contract feature leak not covered by `Tautology` or `TrainTestLeakage` — mint **`FCHEM-GYM-BASELINE-INPUT-LEAK`** in §29.6 GYM row (L6396, owned by `fchem-arena`) and Appendix K.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §29.6 GYM row (L6396): append ` · -BASELINE-INPUT-LEAK (a restricted or formulation-only baseline given a forbidden input such as a process route; §20A.6, G-RUNG-40, PD-221; beads R1)` (update §29.6 L6387 count in Phase B).
  - §20A.6 (L4383–L4384) and §56.5 `BD-306` (L14052): map `PD-220` to `FCHEM-DATA-SPLIT-CUTS-GROUP` (route clusters registered as `DependenceGroupId`s) and `PD-221` to `FCHEM-GYM-BASELINE-INPUT-LEAK` (forbidden route input) / `FCHEM-DATA-CIRCULAR-TARGET` (`TrainTestLeakage` for held-out fitting).
  - Appendix K (FCHEM table): add `| FCHEM-GYM-BASELINE-INPUT-LEAK | Restricted or formulation-only baseline given a forbidden input (e.g. a process route) | §20A.6 (also §29.6, G-RUNG-40, PD-221; BD-306; beads R1) |`.
- **`br` changes:** `BD-306` (`fc-bd-306-kcoq`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `### Gate arms, planted defects and honest controls` (removing `[U]` on P1). No edge change.

---

### R1P-148 — `BD-306` leaves the synthetic-arm harness crate (`fchem-arena`) and design-record type (`RouteEvaluationPlan`) unnamed
- **Sources:** `cc_b3t`, `BD-306`, `BD-306 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 6 (unnamed crate owner) & 7 (wording)
- **Verification:** Verified against §50.2 `G-RUNG-40` (L12205: owners `` `fchem-process` + `fchem-arena` ``) and `BD-306` (L14052, `Depends on: BD-166, BD-154, BD-158`). Because `BD-306` runs `"over a frozen synthetic route-to-state law (a harness fixture, not fchem-process)"` BEFORE `BD-302` creates `fchem-process`, and `BD-154` (`fchem-arena`) is a direct dependency of `BD-306`, `fchem-arena` is the natural, §50.2-sanctioned home for the synthetic-arm harness and its `RouteEvaluationPlan` pre-analysis design record (matching §55.1 WP-40/WP-19).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.5 `BD-306` (L14052):
    - Current: `if a set exists, the pre-analysis plan`
    - Replacement: `if a set exists, the \`RouteEvaluationPlan\` pre-analysis plan in \`fchem-arena\``
    - Current: `on the sealed harness by month 9`
    - Replacement: `on the sealed \`fchem-arena\` harness by month 9 (beads R1)`
- **`br` changes:** `BD-306` (`fc-bd-306-kcoq`): update `## Done when (plan text, verbatim)`, acceptance item 1, add `crate:fchem-arena` label, and remove `[U]` on P2. No edge change.

---

### R1P-149 — `BD-306` design-input clarification (`146/200` power-0.8 instance) and `BD-561` `OPEN-DATA-40` verdict scope
- **Sources:** `cc_b3t`, `BD-306`, `BD-306 P3` & `BD-306 P4`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — design-input clarity & eligibility-verdict scope)
- **Verification:** Checked §20A.6 (L4376), `BD-561` (L13752, verified ancestor of `BD-306`), and `BD-306` (L14052).
  1. §20A.6 (L4376) states `146 of 200 at power 0.8` as the worked instance; clarifying in `BD-306` that the named alternative and declared power are sealed design inputs in `RouteEvaluationPlan` (with `146/200` being the power-0.8 instance) removes any ambiguity.
  2. `BD-561` (L13752) emits `"a verdict per intended use"` for Palle 2023, Serrano 2021, and Vevere 2025; clarifying in `BD-306` that a Part VII lead counts for `OPEN-DATA-40` only on a sealed report whose verdict explicitly names `OPEN-DATA-40`'s process use (a missing verdict is a shortfall, fail-closed) closes `P4`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.5 `BD-306` (L14052):
    - Current: `Eligibility reports (§34) on the Part VII process leads,`
    - Replacement: `Eligibility reports (§34) on the Part VII process leads (a BD-561 report counts only where its verdict explicitly names OPEN-DATA-40's use; a missing verdict is a shortfall; beads R1),`
    - Current: `at the frozen named alternative, rejections of "no material edge" in at least the declared power's 1% lower binomial bound of 200 route-dependent worlds,`
    - Replacement: `at the sealed design's frozen named alternative and declared power, rejections of "no material edge" in at least that power's 1% lower binomial bound of 200 route-dependent worlds (146 at power 0.8; beads R1),`
- **`br` changes:** `BD-306` (`fc-bd-306-kcoq`): update `## Done when (plan text, verbatim)`, acceptance item 1, and remove `[U]` on P3/P4. No edge change.

---

### R1P-150 — `BD-310` omits its lane-records file path (`docs/delivery/lanes-28a.md`) and default per-lane re-open trigger
- **Sources:** `cc_b3t`, `BD-310`, `BD-310 P1` & `BD-310 P3` (`BD-310 P2` merged into `R1P-135`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — unnamed file path & re-open trigger rule)
- **Verification:** Checked `BD-310` (L14060) and §28A (L6160–L6182). `BD-310` names neither the path for the A01–A10 lane records (`docs/delivery/lanes-28a.md`, beside `BD-175`'s SRM portfolio record in `docs/delivery/`) nor the default per-lane re-open trigger beyond the entry gate (`entry gate passed + free capped slot in §28A's order`, or owner approval where an `OPEN-OWN-41…43` / `OPEN-SUB-40` ruling gates entry).
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.5 `BD-310` (L14060):
    - Current: `One record per lane A01–A10 (A03 pointing to WP-40): owner crates, entry gate, acceptance gate, tranche (compute envelope and calendar window), kill and re-open trigger;`
    - Replacement: `One record per lane A01–A10 in \`docs/delivery/lanes-28a.md\` (A03 pointing to WP-40): owner crates, entry gate, acceptance gate, tranche (compute envelope and calendar window), kill and re-open trigger (default: lane entry gate passed plus a free capped slot in §28A's order, and any governing OPEN-OWN-41…43/OPEN-SUB-40 ruling; beads R1);`
- **`br` changes:** `BD-310` (`fc-bd-310-v5sh`): update `## Done when (plan text, verbatim)`, acceptance item 1, and remove `[U]` on P1/P3. No edge change.

---

### R1P-151 — `BD-307` omits cluster access-history record type (`ClusterAccessLog`) and record storage location (`fchem-ledger`)
- **Sources:** `cc_b3t`, `BD-307`, `BD-307 P1` & `BD-307 P2`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — unnamed record type & storage home)
- **Verification:** Checked §20A.6 (L4437–L4440), §50.0 (L12049: `"Gate records are fchem-ledger entries from M1 and registry gate_evidence before"`), and `BD-307` (L14057, verified `BD-150` `fchem-ledger` is an ancestor!). Naming `ClusterAccessLog` in `fchem-ledger` (fail-closed: a shared cluster with no recorded access history counts as opened/ineligible for any seal without an attested zero-access receipt) and confirming that `G-RUNG-40` / `KILL-RUNG-40` records and passports are stored in `fchem-ledger` (per §50.0 L12049) and rendered into `docs/delivery/` removes both `[U]` gaps.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.5 `BD-307` (L14057):
    - Current: `checked against each cluster's earliest recorded access for every cluster shared with G-RUNG-140 or G-GYM-40 arm (r):`
    - Replacement: `checked against each cluster's \`ClusterAccessLog\` in \`fchem-ledger\` (missing history counts as opened/ineligible, fail-closed) for every cluster shared with G-RUNG-140 or G-GYM-40 arm (r):`
    - Current ending: `every SRP slot not admitted shows SeedPrior in its passport`
    - Replacement: `every SRP slot not admitted shows SeedPrior in its passport (G-RUNG-40/KILL-RUNG-40 records and passports stored in \`fchem-ledger\` per §50.0 and rendered to \`docs/delivery/\`; beads R1)`
- **`br` changes:** `BD-307` (`fc-bd-307-kj58`): update `## Done when (plan text, verbatim)`, acceptance item 1, and remove `[U]` on P1/P2. No edge change.

---

### R1P-152 — `BD-302` / §20A.2 vitrification depends on SR1b `Tg(p)` slot, which ADR-016.3 defers past D-003
- **Sources:** `cc_b3t`, `BD-302`, `BD-302 P1`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 2 (another missing dependency — deferred slot producer)
- **Verification:** Checked §20A.2 (L4259: `| Vitrification | Tg(X) against T | DiBenedetto through SR1b Tg(p) | SR1b Tg(p) | vitrification event; cure stall |`), §44.2 row 14 (L10419: `later Tg(p), kinetic MC`), `ADR-016.3`, and `BD-302` (L14053). No ancestor of `BD-302` produces SR1b's `Tg(p)` slot (`BD-116` omits `Tg(p)`, and `BD-153` is not an ancestor of `BD-302` and is gated on Scoped D-003!). Because `fchem-process` receives SR1b inputs as `SlotClaim`s (§44.2 L10423, ADR-040), clarifying that `BD-302`'s vitrification balance consumes a `Tg(p)` `SlotClaim` when an admitted provider exists (tested on a fixture `SlotClaim` in unit tests) and refuses `FCHEM-PROT-NO-ADMITTED-RUNG` (naming the missing `Tg(p)` slot producer) when SR1b `Tg(p)` is unadmitted resolves the dependency seam cleanly without breaking Scoped D-003!
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §20A.2 Vitrification row (L4259): append ` (consumes SR1b \`Tg(p)\` as a \`SlotClaim\` when admitted; until SR1b \`Tg(p)\` opens past D-003 per ADR-016.3, vitrification claims refuse \`FCHEM-PROT-NO-ADMITTED-RUNG\` naming the \`Tg(p)\` slot gap, while unit tests exercise DiBenedetto over a fixture \`SlotClaim\`; beads R1)`.
  - §56.5 `BD-302` (L14053): note `vitrification consumes a \`Tg(p)\` \`SlotClaim\` (fixture in unit tests; \`FCHEM-PROT-NO-ADMITTED-RUNG\` while SR1b \`Tg(p)\` is unadmitted; beads R1);`.
- **`br` changes:** `BD-302` (`fc-bd-302-yntd`): update `## Done when (plan text, verbatim)`, acceptance item 1, and remove `[U]` on P1. No edge change.

---

### R1P-153 — `BD-302` §20A.2 rheology/vitrification scope and `GF-76` eigen-series reference fixture form
- **Sources:** `cc_b3t`, `BD-302`, `BD-302 P2` & `BD-302 P4` (`BD-302 P3` merged into `R1P-136`)
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — balance scope across `BD-302`/`303`/`304` & fixture form)
- **Verification:** Checked §20A.2 (L4206–L4213, L4256–L4260), §20A.6 (`GF-41` L4461, `GF-43` L4463), and `BD-302` (L14053). Independently recomputed `GF-41` hot-wall (`t_peak = 120·ln(37/5) = 240.18 s`, `T_peak = 323.15 + 25/37 = 323.826 K`), `GF-43` PCM sink (`8.3385–9.3809 K`, matching plan `8.3–9.4 K`), and `GF-77` adiabatic expansion/vented vessel (`300·0.5^0.4 = 227.357 K`, sign-flipped `395.852 K`) — all exact!
  1. §20A.2's balance table (L4256–L4259) lists rheology (`η(T, X)` Castro–Macosko) and vitrification (`Tg(X)` DiBenedetto) beside cure and energy, whereas `BD-302`'s title/Done-when named only `"0-D cure and energy balances"` (and `BD-303` covers gas/density/cell moments while `BD-304` covers film solvent drying). Stating explicitly in `BD-302` that `BD-302` implements the 0-D cure, energy, rheology (`η(T, X)`) and vitrification (`Tg(X)`) balances and events on `RouteTrace` removes the gap.
  2. `G-RUNG-491` in `BD-302` (L14053) checks `GF-76` (`Bi_m = 0.01, 0.1, 1, 10` residual solvent `0.1008..0.5476` and conversion `0.933`/`0.156`); clarifying that `GF-76`'s §20A.2 eigen-series values are committed as a hash-pinned reference data fixture checked against `fchem-process`'s per-balance admission predicate resolves `P4`.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.5 `BD-302` (L14053):
    - Current: `unit tests per balance;`
    - Replacement: `unit tests per balance (0-D cure, energy, Castro–Macosko rheology and DiBenedetto vitrification events on \`RouteTrace\`; gas/cells in BD-303 and film drying in BD-304; beads R1);`
    - Current: `G-RUNG-491's M2 arms on GF-76,`
    - Replacement: `G-RUNG-491's M2 arms on GF-76 (committed hash-pinned §20A.2 eigen-series reference fixture checked against \`fchem-process\`'s per-balance admission predicate; beads R1),`
- **`br` changes:** `BD-302` (`fc-bd-302-yntd`): update `## Done when (plan text, verbatim)`, acceptance item 1, and remove `[U]` on P2/P4. No edge change.

---

### R1P-154 — `BD-141` leaves the §29.6 refusal-catalogue and journey-README generator location and CI check rule unstated
- **Sources:** `cc_b3`, `BD-141`, `Defaults recorded (BD-141)`
- **Family:** `claude` (cross-family verified by Gemini)
- **Category:** 7 (wording — unnamed generator location & CI diff check)
- **Verification:** Checked `BD-141` (§56.4 L13920, WP-39, `Depends on: BD-108, BD-112`): `"each journey directory has a README generated from its journey.toml. The refusal catalogue is generated from the §29.6 tables (both registers and the alias table); a planted emitter that writes a code absent from them fails, and so does one that writes an alias (R2 review)"`, without stating where the generator lives or how CI verifies freshness. Naming `xtask docs generate` / `xtask docs --check` (run in CI over checked-in generated files and failing on drift, matching §47.5's `xtask` pattern) removes the ambiguity cleanly.
- **Disposition:** `Accept`
- **Exact edit (plan):**
  - §56.4 `BD-141` (L13920):
    - Current: `The refusal catalogue is generated from the §29.6 tables (both registers and the alias table);`
    - Replacement: `One \`xtask\` generator emits the journey READMEs and the refusal catalogue from the §29.6 tables (both registers and the alias table) into checked-in files diffed in CI (\`xtask docs --check\`; beads R1);`
- **`br` changes:** `BD-141` (`fc-bd-141-c9y8`): update `## Done when (plan text, verbatim)`, acceptance item 1, and `## Design`. No edge change.

---

## Phase B Coordination: Aggregated Graph, Form, and Register Deltas

All accepted dependency edges, fallback forms, and §55.1/§56.1/§56.7 updates were verified together via a full **in-memory execution of `planning/tools/check_beads_dag.py`** (zero edits written to disk in Phase A): **`exit_code = 0`, `Projections: 75 of 75 OK`, `ALL OK`**, `0` cycles, `0` topological-order violations, `0` §55.1 `Draws on` mismatches, largest WP SCC unchanged (`35/41` outside `WP-04, WP-15, WP-16, WP-21, WP-39, WP-41`).

### 1. Accepted Dependency Edges (+10 edges: `674 → 684`)
| Entry | Edge (`dependent → dependency`) | `br dep add` command | §55.1 `Draws on` delta | Chain impact |
|---|---|---|---|---|
| `R1P-006` | `BD-600 → BD-018` | `br dep add fc-bd-600-f1h fc-bd-018-7fq` | none | none |
| `R1P-055` | `BD-091 → BD-087` | `br dep add fc-bd-091-l3z fc-bd-087-23f` | none | **`BD-142`: `41 → 42`; `BD-180`: `51 → 52`** |
| `R1P-076` | `BD-401 → BD-182` | `br dep add fc-bd-401-6f3 fc-bd-182-e54` | none | none |
| `R1P-091` | `BD-555 → BD-039` | `br dep add fc-bd-555-r02 fc-bd-039-mxu` | none | none |
| `R1P-098` | `BD-559 → BD-555` | `br dep add fc-bd-559-r1j fc-bd-555-r02` | none | none |
| `R1P-101` | `BD-557 → BD-453` | `br dep add fc-bd-557-413 fc-bd-453-piz` | none | none |
| `R1P-108` | `BD-131 → BD-100` | `br dep add fc-bd-131-zhte fc-bd-100-hqw` | none | none |
| `R1P-115` | `BD-136 → BD-134` | `br dep add fc-bd-136-cez7 fc-bd-134-3ny7` | none | none |
| `R1P-122` | `BD-300 → BD-452` | `br dep add fc-bd-300-1dys fc-bd-452-bqw` | `WP-40` adds `WP-05` | none |
| `R1P-122` | `BD-300 → BD-557` | `br dep add fc-bd-300-1dys fc-bd-557-413` | `WP-40` adds `WP-08` | none |

- **§56.1 (L13517):** `674 dependency edges` → `684 dependency edges` (`beads R1`).
- **§56.1 longest-chain table (L13632–L13643):** `BD-016 = 7`, `BD-075 = 27`, **`BD-142 = 42`** (`… 075 → 076 → 085 → 086 → 087 → 091 → 093 → 095 → 098 → 502 → 100 → 108 → 109 → 112 → 141 → 142`; `BD-300` ties at depth `41`), **`BD-180 = 52`** (`… 142 → 143 → 150 → 156 → 158 → 306 → 302 → 303 → 305 → 307 → 180`), solely from `BD-091 → BD-087` (`R1P-055`).

### 2. Added `KILL-WK-03` & `No-runner` Forms (`BD-089` in `R1P-054`, `BD-300` in `R1P-122`)
- `BD-016` (L13678) `WK0` forms: `15 → 17` (add `BD-089` and `BD-300`).
- `BD-082` (L13803) `WK1` forms: `9 → 10` (add `BD-300`; `BD-082` is not an ancestor of `BD-089`).
- `§56.7 item 5` (L14152–L14153) `No-runner` forms: `19 → 21` (add `BD-089` and `BD-300`).
- `§56.1` prose (L13586–L13587): update recounted form totals (`17` on G-WK-00 failure, `10` on G-WK-01 miss).

### 3. Newly Minted IDs (Zero Collisions Verified Against Plan)
- **§29.6 canonical refusal codes (+14: `80 + 149 = 229` → `80 + 163 = 243`, L6387 + Appendix K):**
  `FCHEM-SUB-RUNTIME-PROFILE` (`R1P-007`), `FCHEM-ID-UNKNOWN-ELEMENT` (`R1P-011`), `FCHEM-ID-FORMULA-SYNTAX` (`R1P-012`), `FCHEM-IO-GRAPH-SIZE-CAP` (`R1P-014`), `FCHEM-IO-MWD-INVALID` (`R1P-018`), `FCHEM-WK-FRAME-MALFORMED` (`R1P-043`), `FCHEM-WK-VERSION-MISMATCH` (`R1P-043`), `FCHEM-PROT-STATE-EFFECT` (`R1P-050`), `FCHEM-GYM-EXPLICIT-MISSING` (`R1P-057`), `FCHEM-GYM-DESIGN-INELIGIBLE` (`R1P-082`), `FCHEM-CLM-UNIT-SENSITIVITY` (`R1P-088`), `FCHEM-CLM-AMBIGUITY-UNDECLARED` (`R1P-127`), `FCHEM-GYM-PANEL-INCOMPLETE` (`R1P-144`), `FCHEM-GYM-BASELINE-INPUT-LEAK` (`R1P-147`).
- **Planted defects (`PD-540…579` block, +11, Appendix K):**
  `PD-540` (`R1P-013`), `PD-541` (`R1P-015`), `PD-542` (`R1P-021`), `PD-543` (`R1P-060`), `PD-544` (`R1P-084`), `PD-545` (`R1P-085`), `PD-546` (`R1P-086`), `PD-547` (`R1P-092`), `PD-548` (`R1P-095`), `PD-549` (`R1P-096`), `PD-550` (`R1P-132`).
- **`750–799` ID block (+1, §53.1 + Appendix K):**
  `OPEN-DATA-750` (`R1P-089`; recount OPEN total in §53.1).

### 4. Phase C Cross-Family Verification Queue (`family: gemini-only`)
The **17** entries whose only sources are Gemini logs (`agy_b1` and/or `agy_b2`) are marked `family: gemini-only` and require Claude verification in Phase C before Phase B edits land:
`R1P-124`, `R1P-125`, `R1P-126`, `R1P-127`, `R1P-128`, `R1P-129`, `R1P-130`, `R1P-133`, `R1P-134`, `R1P-137`, `R1P-138`, `R1P-139`, `R1P-140`, `R1P-141`, `R1P-142`, `R1P-143`, `R1P-144` (plus the `fchem-durability::coating::initial_water` `SlotSpec` sub-item of `R1P-136`, which is marked `family: both` for the shared J-B film-cure directory defect).

### 5. Duplicate Proposals/Questions Folded Inline (12 Cross-Bead / Cross-Log Merges)
Duplicate items across logs were consolidated directly into their primary `R1P-xxx` entries (recorded in each entry's `Sources:` line rather than inflating the entry count):
- `cc_b1 P61-9` (`BD-063`) → `R1P-010`
- `cc_b3 Question BD-119` (`BD-119`) → `R1P-039`
- `cc_b2 Q15` (`BD-107`) → `R1P-042`
- `cc_b2 Q06` (`BD-092`) → `R1P-058`
- `cc_b2 Q08`, `Q09` (`BD-098`) → `R1P-061`
- `cc_b2 Q10`, `Q11` (`BD-099`) → `R1P-062`
- `cc_b3 BD-114`, `BD-133 P3` (wedge-1A dir) → `R1P-077`
- `cc_b3 BD-193 P1` (K1 design-ineligible code) → `R1P-082`
- `cc_b3 BD-554 P1` (recipe file path part) → `R1P-020`
- `cc_b3 BD-122 P1` (`BD-039` PolyMetriX ancestor) → `R1P-091`
- `cc_b3t BD-310 P2` (`CAP-QUEUED` vs `G-PORT-101` `design`, cross-family) → `R1P-135`
- `cc_b3t BD-302 P3` (J-B film-cure journey dir, cross-family) → `R1P-136`
(Plus `agy_b1 Q1–Q4` and `agy_b2 Q-01..Q-03, Q-05..Q-07`, self-linked to their own logs' `P-*` items.)

---

## Summary Table (by Category and Disposition)

| Category | Accept | Accept with correction | Merge into R1P-xxx\* | Reject | OPEN | Total |
|---|---:|---:|---:|---:|---:|---:|
| **1** (`e2e:` stage in later phase / input provider not an ancestor) | 12 | 1 | 0 | 0 | 0 | **13** |
| **2** (Another missing dependency / layering / timing) | 31 | 12 | 0 | 0 | 0 | **43** |
| **3** (Refusal code) | 13 | 1 | 0 | 0 | 0 | **14** |
| **4** (Gate with no planted defect) | 6 | 0 | 0 | 0 | 0 | **6** |
| **5** (Code bead with no `e2e:` stage) | 9 | 1 | 0 | 0 | 0 | **10** |
| **6** (Owner or register mismatch) | 20 | 1 | 0 | 0 | 0 | **21** |
| **7** (Wording / schema / non-defect confirmation) | 42 | 2 | 0 | 3 | 0 | **47** |
| **Total** | **133** | **18** | **0** | **3** | **0** | **154** |

\* *Note:* 12 duplicate proposals/questions across logs (listed in Section 5 above) were merged inline into their primary `R1P-xxx` entries rather than assigned separate stub IDs. Rejected entries (3): `R1P-094` (`BD-123` kind label, no plan defect), `R1P-106` (`BD-129` `"at most one"` `RankGrant`, no plan defect), `R1P-128` (`agy_b1 P-05` `KILL-WK-03` on `BD-161`, refuted by §56.5 L13966–L13967 and `check_beads_dag.py` L215).

### Breakdown by Verification Family
| Family | Count | Status |
|---|---:|---|
| `claude` (Claude-found, cross-family verified by Gemini) | 135 | Cross-family verified |
| `both` (Found independently by Claude & Gemini, verified) | 2 | Cross-family verified (`R1P-135`, `R1P-136`\* ) |
| `gemini-only` (Gemini-only sources; queued for Claude in Phase C) | 17 | Needs Phase C Claude check |
| **Total** | **154** | |

\* *Note:* On `R1P-136`, the J-B film-cure directory defect is cross-family (`both`), while the `fchem-durability::coating::initial_water` `SlotSpec` part is Gemini-only and flagged for Phase C Claude verification.

PASS R1P REGISTER DONE
