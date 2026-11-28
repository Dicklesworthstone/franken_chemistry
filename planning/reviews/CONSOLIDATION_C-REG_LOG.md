# Consolidation log: C-REG

Scope: Tasks 2–8 of `CONSOLIDATION_BRIEF.md` and everything outside §55–§56. §55 and §56 were not edited (C-GRAPH).
The plan was edited only with the Edit tool, as targeted exact-string replacements. No file was deleted and every
repository stayed read-only. The plan had 14,392 lines at the start and about 14,480 at the end; C-GRAPH was editing
at the same time.

Scripts (read-only over the plan), in `$TMPDIR/creg/` (`/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/creg/`):

- `kparse.py`: App. K group headers compared with row counts, plus duplicates.
- `fchem.py`: §29.6 first table, register and alias table compared with plan usage and the K FCHEM group.
- `kfchem_order.py`: the K FCHEM "Defined in" column and alphabetical placement.
- `regs.py`: per-family IDs in K and in register tables, with compressed ranges.
- `kcheck.py`: IDs referenced but missing from K, and K rows never referenced.
- `secrefs.py`: § and App. references that resolve to no heading.
- `where.py`: the section(s) in which a token occurs.
- `hygiene.py`: fence balance, table cell counts, duplicated paragraphs and rows, and long prose lines.

## 1. Appendix K

Completeness: every ID referenced before App. K has a row, except the known non-IDs that `check_plan_ids.py` also
reports. These are AN-001, BET-1/2/7, G-FC-4, GF-1, NL-1/4/8, OPEN-GYM-1 (session or mining-precedent labels),
OPEN-OWN-LAB and OPEN-OWN-RIDER (aliases, §0.3), UA-1…9 (B-report labels in App. F's "From" column), and the brace
shorthands FCHEM-IO-SMILES/SDF/CIF/OPTIMADE/XYZ. There are no duplicates in K.

| Group | Header old → new | Rows |
|---|---|---|
| GOAL | 17 → 27 | 27 |
| NS | 9 → 11 | 11 |
| BET | 23 → 33 | 33 |
| INV | 120 → 160 | 160 |
| NL | 11 → 13 | 13 |
| G | 162 → 251, plus the 2 aliases G-FC-0 and G-FC-1 | 253 |
| KILL | 56 → 67 | 67 |
| ADR | 32 → 85 | 85 |
| OPEN | 110 → 132 | 132 |
| RISK | 23 → 26 | 26 |
| UA | 28 → 36 | 36 |
| J | 11 → 13 (11 journeys plus `J0-rise` and `trace-0`, now stated in the header) | 13 |
| TASK | 13 → 14 | 14 |
| PROT | 32 → 37 | 37 |
| SR | 9 → 10 | 10 |
| GF | 12 → 28 | 28 |
| PD | 66 → 108 | 108 |
| FCHEM | 188 → 255; preamble canonical 150 → 217 (6 named and 32 numeric aliases unchanged) | 255 |
| Total line | 991 → 1,375 IDs; WP-01…WP-39 → WP-01…WP-41; BD-001…BD-193 → the 257 beads in eight blocks (BD-001…193, -300…311, -350…354, -400…404, -450…460, -500…506, -550…562, -600…610) | 1,375 |

After the edit, `kparse.py` reports every header equal to its row count. G's header counts 251 plus the 2 aliases,
which gives 253 rows.

## 2. §29.6

- **Register rows.** 22 → 12, one row per area, with CLM keeping separate authority and use rows. The duplicate rows
  were folded into their area rows and deleted: "CLM numerics", "GYM execution and extension", "ID (D12)", the
  three R3X RUNG rows, the two R3X DUR rows, "PROT and GYM", "IO (D09)", "GYM (S15)" and the "CLM, DUR, GYM, PROT
  (EP-…)" row. A new PROT row holds -STRAIN-DOMAIN, -SCENARIO-AS-ENVELOPE and -TAIL-UNBOUNDED.
- **Row cells.** Each merged row's owner cell names every owning crate, with code-specific owners in brackets. Each
  "Defined in" cell names every defining section.
- **Citations.** Every merged code keeps its description and its R3X citation.
- **Preamble.** It now states that there is one row per area and that a first-table code takes its area row's owners.
  It also states the counts: 79 + 138 = 217 canonical codes, 6 named aliases and 32 numeric aliases.
- **Check.** `fchem.py` before and after: 217 unique canonical codes and 0 duplicates. Every canonical code and named
  alias has a K row, and K holds no code that §29.6 lacks.

## 3. Register summaries

| Place | Old → new |
|---|---|
| §50.0 table | SUB 11 → 18; WK 8 → 10; DATA 17 → 29; ID 8 → 13; CLM 7 → 16; RUNG 15 → 29; DUR 4 → 8; PROT 3 → 4; GYM 15 → 35; IO new, 1; Verification 67 → 78 (74 tier + 4 §50.3); WEDGE 7; PORT new, 3; **Total 162 (95 outside G-VV) → 251 (173 outside G-VV)** |
| §50.3 | "The 67 `G-VV-*` gates" → "The 74 tier gates `G-VV-CG*`", plus a sentence: with G-VV-100…103 the register holds 78 |
| §48.0 tier table | CG0 12 → 13 (passivity); CG2 8 → 11; CG3 11 → 13; CGR 8 → 9; Total 67 → 74; "Live at month 2" 29 unchanged |
| §48.14 | header "Live (67)" → "Live (74)"; M1 46 → 47; M2 61 → 64; M3 67 → 74 (CG2-60, -61, CG3-60, -61 added to the M3 cell) |
| Part VIII summary | §48 row 67 gates and 66 PD → 74 gates (64 + 3 + 7) plus four §50.3 gates, 108 PD; §50 95 (162) → 173 (251); §51 56 → 67; §52 23 → 26 risks; §53 95 + 14 → 113 + 19 |
| §51.0 | CLM/ID/DUR 5 → 7; DATA 5 → 6; RUNG and PORT 11 → 18; GYM 7 → 8; **Total 56 → 67** |
| §52.0 | added the RISK-40…42 row (process, lanes and scorecards) |
| §53.0 | SUB/WK 13 → 18; DATA 14 → 18; ID/CLM/DUR 17 → 20; RUNG/PORT 18 → 22; GYM 13 → 14; VV 12; WEDGE 9; OWN 14 → 19; added **Total 132 (113 technical, 19 owner)** |
| §53.2 | heading "OPEN-OWN-01 … OPEN-OWN-14" → "… -14, -40 … -43 and -100"; the intro now names the five R3X rulings with default and deadline (-40 month 9; -41, -42, -43 month 18; -100 month 6). The §53.2 rows and §54.13 rows already held them |
| §53.2 OPEN-OWN-09 question; §54.10 row | merge rows 11 / 18 / 22 / 23 → 11 / 18 / 23 / 24 |
| §54.0 rule 2 | staging totals 29 / 46 / 61 / 67 → 29 / 47 / 64 / 74 |
| §54.2 | "All 67 G-VV rows" → "All 74 G-VV tier-gate rows" |
| §54.3 | 46 → 47 live G-VV gates (+CGR-80) |
| §54.4 | 61 → 64 live (+CG0-80, CG2-80) |
| §54.5 | "All 67 G-VV gates live" → "All 74 tier gates live" (+CG2-60, -61, CG3-60, -61) |
| §54.13 | OPEN-OWN-09 row counts 12/22/26/27 → 12/22/27/28 |
| Part IX intro | §54 row adds §54.15, §54.16, OPEN-OWN-40…43, -100 and ADR-116 |

## 4. Crates

`fchem-process` is crate 28 (L3, M2, ADR-040). `[V] fchem-viz` is reserved in a separate workspace and appears in no
count (ADR-042, OPEN-SUB-40 (b)). I-AR added no crate.

| Place | Old → new |
|---|---|
| §44.0 | schedule 12 / 22 / 26 / 27 → 12 / 22 / 27 / 28; the "Crate names" row names crate 28 and `[V]` |
| §43 (isolation sentence) | "27 main-workspace crates" → 28 |
| §44.2 sums | main 127.5k–256.5k → 133.5k–268.5k (recomputed from the 28 rows); with xtask, worker and MCP 140k–283.5k → 146k–295.5k; `[V]` counts 0; the preamble was rewrapped |
| §44.3 | M2 26 (25 without io) → 27 (26 without io or before process's data condition); M3 27 (26) → 28 (27); M3–M6 27 + [M] → 28 + [M], with `[V]` outside the count; merges 11 / 18 / 22 / 23 → 11 / 18 / 23 / 24 |
| §54.0 table | M2 26 → 27; M3 27 (26) → 28 (27); M4 27 → 28 |
| §54.4 / §54.5 | crates created 26 (25) → 27 (26); 27/26 → 28/27 |
| §54.11 | counts line 12 / 22 / 26 (25) / 27 → 12 / 22 / 27 (26) / 28, naming crate 28 and `[V]`; merges → 11 / 18 / 23 / 24; added a `fchem-viz` row (Hood, ≥ M3, gated on OPEN-SUB-40 (b), G-IO-40, 0 until gated) |

## 5. Appendices F, J and A

- **App. F.** UA-40 and UA-41 moved before UA-50, so the table is sorted.
- **App. J.** ADR-040…043 moved after ADR-019 and before ADR-050, so the table is sorted. App. J has 73 rows and 72
  IDs: ADR-004 also has an "(amended)" row.
- **App. A (glossary).** Six entries were added, in alphabetical place: ComposedEvidence, Coupling namespace,
  MobileSpeciesInventory, ProcessModel (SRP), Replay capsule (the review's "scientific capsule") and Three
  scorecards.
  - Extended: OperationGrant ("an operation-specific grant"), Determinism class (now the §45.5 replay scope), and NL
    rule (NL-01…08 → NL-01…11, -70, -71, each with its defining section).
  - EndpointValidation and SelectionPolicy already existed.
  - Header "130 terms" → 146. The appendix already held 140 entries before this pass.
- **§0.3.** Added the R3X owner rulings and an "R3X blocks" convention: IDs in numbered blocks 40–119 and beads in
  BD-300…610; a gap is unassigned, never a deletion.
- **§0.6.1.** The placeholder table was replaced by one compact table: R1, R2, R3, R3X and R4 (pending). It gives
  reviewers with their model family, date, findings, dispositions and churn.
  - R1 has 69 findings: 52 adopted and 17 adapted.
  - R2 has 30: 27 adopted and 3 adapted.
  - R3 has 7: 6 adopted and 1 adapted.
  - R3X has 99 entries: 49 applied, 10 applied with correction and 40 adopted, none OPEN.
- **Version row.** 0.3 → 0.4. It now says the plan incorporates R1, R2, R3 and the R3X deep review.

## 6. Terminology sweeps (hits found / changed)

| Sweep | Hits | Changed | Notes |
|---|---|---|---|
| "Rank-capped" | 1 | 0 | The glossary's "Rank-only" entry records the rename |
| `permission_ceiling` | 0 | 0 | — |
| "permission ceiling(s)" | 4 | 0 | INV-CLM-71: these are policy rows, not an order |
| Permission ladder used as an order | 7 | 7 | G-RUNG-06 "a permission above `SeedPrior`" → "a grant beyond `PriorUse` (Rank, Contrast or Threshold grant, §6.4)"; §17 partial charges "capped at SeedPrior" → "holding only `PriorUse`"; OPEN-RUNG-02 "SeedPrior cap" → "`PriorUse` only"; INV-RUNG-16 "at most `PriorUse`" → "only" (×3: §18 table, §18 prose, App. K); §54.5 "no more than the permission its G-RUNG-06 test earned" → "used only for the operations its G-RUNG-06 test granted" |
| "weakest input wins" and its variants | 22 | 0 | Each is the composition default (NL-07, INV-CLM-04, ADR-071, WP-05, BD-047), a FrankenSim FACT (`NumericalKind`), a numerical-semantics or replay-scope rule (§45.5) or NL-10. None states a universal claim-permission rule |
| "hard cap" | 3 | 0 | All three are already qualified per host class |
| "byte-identical(ly)" | 19 | 2 | Of the 4 replay contexts, 2 were qualified "at its/their replay scope (§45.5)": §28A G-IO-40 and §50.1's KILL-WK-03 arm. §50.2's G-IO-40 was already qualified, and the §56 one was qualified by C-GRAPH. The other 15 are re-key, round-trip, lock or licence contexts |
| "deciding measurement" (I-EP2 note 8) | 10 | 3 | §1.2 thesis, the Part IX intro and the §39 J-B tack row now say "the next measurement (the head of its `EvidenceActionPlan`, INV-CLM-12)". The rest already use the new sense, or are §29.6's §38.7 repair cell (narrow sense, kept) |
| §47.7 custody | 1 | 1 | Item 5 now defines "custodian" (external, as in §7.2 A1–A3 and §27.3 `BlindedArchive`) and "in-system custody" (`custody: cooperative`). See conflict 1 |
| X-R1-1 / OPEN-OWN-14 (I-A note 8) | 1 | 1 | The §53.2 OPEN-OWN-14 default now carries ADR-040's exception for lumped process balances, as §54.4 already did |

## 7. Numbering collisions

None found, so none fixed:

- App. E has E.1–E.23, each once.
- §16.7–§16.9, §20A, §28A, §35.5, §54.15 and §54.16 are unique.
- `secrefs.py` reports duplicate headings: 0. Every unresolved § reference points into an external document (B2,
  B3, B6, FSIM, the robotics plan, IEC 60216-3, U.S.C.).

## 8. Traceability (R3X coverage)

Four citations were added, in the Related column of the §28A.1 lane rows: (R3X review, A04), (A05), (A09) and (A10).

| | No disposition in owner log | No R3X citation in plan |
|---|---|---|
| Before | 0: [] | 4: ['A04', 'A05', 'A09', 'A10'] |
| After | 0: [] | 0: [] |

`check_plan_ids.py`:

- **Before:** defined = 1671, referenced = 1594, undefined = 21 (the known non-IDs above), dup_in_K = 0; beads 257,
  edges 630, cycles 0.
- **After:** defined = 1671, referenced = 1594, undefined = 21, dup_in_K = 0; beads 257, edges 657 (C-GRAPH's
  edges), cycles 0, topological-order violations 0, unnamed sinks 0.

## 9. Hygiene

- Fences: 108 fence lines, balanced.
- Table cell counts: 2 rows were wrong and are now 0. CG2-60 and CG2-61 in §48.5 had a 6th planted-defect cell; it
  is now a "Planted:" sentence in the Criterion cell, as CG2-80 does it.
- Duplicated paragraphs: 0.
- Duplicated table rows: 7. These are header rows, plus the §8 Tg-key rows deliberately restated in §30.
- Long lines: 53 prose lines over 120 characters remain. All predate this pass, and none was introduced by it.

## Substantive conflicts for the lead

1. **Custody vocabulary.** §47.7 item 5 says that under the cooperative default nothing may assert custody against
   the run principal. §7.2 A1–A3 and §27.3's `BlindedArchive` rely on a "custodian".
   - I applied the more fail-closed reading. An external custodian's precommitment is an independent record that the
     cooperative default does not weaken.
   - In-system custody (`fchem-confirm`) is only `custody: cooperative`, and a blindness that rests on it is never
     asserted until OPEN-OWN-100 chooses strong separation.
   - Please confirm.
2. **NL-05 is stated twice** (I-EP1 note 4): in §7.4 and in §32.8 (the role-and-root lint). The two are consistent.
   Both were kept, with no winner picked. You may want one canonical statement with an "also" pointer.
3. **G-CLM-01 data-only margin against GR-3** (I-EP2 note 11): not reconciled. I-EP2 left the margin on purpose.
   Confirm it with I-EP1's GR-3 grant.
4. **`adapters/viz` and §44.1.** The path appears in the §44.1 tree but not in the main workspace's `exclude` list.
   It is harmless while reserved, but it must be excluded if OPEN-SUB-40 (b) is chosen. Left unchanged as a design
   detail.
5. **App. K FCHEM order and "Defined in".** The rows are complete and unique. 37 rows sit out of alphabetical place,
   and many R3X codes say "§29.6" although their first use comes earlier (for example §20A, §28A). K's rule is
   "first use in plan order". This was left for the generated render (ADR-117, BD-600); no content conflict.
6. **§18's register table** starts under §18.5 and mixes old and new rows (I-S2 note 6). It was not split.

## For C-GRAPH (§55–§56; not edited)

- BD-021: "Rows for all 27 crates" → 28 (`fchem-process`; `[V] fchem-viz` counts 0).
- Already correct when checked, at the end of this pass:
  - BD-136 (47 live) and BD-178 (64 live);
  - BD-180 (27 crates);
  - BD-146's pointer to BD-403;
  - the §56 KILL-WK-03 replay wording ("at their replay scope (§45.5)");
  - WP-40 and WP-41 "Draws on".
- Rerun the §56.1 graph facts after the final edits. Edges stood at 657 when last checked.
