# R5 Fix Integration Log: J-EPI (Epistemic Residue)

**Integrator:** J-EPI (Gemini)  
**Brief:** `planning/reviews/R5_FIX_INTEGRATION_BRIEF.md` (Partition row J-EPI; Reconciliation rule 9)  
**Findings owned:** `R5-cc_5-05`, `R5-cc_5-06`, `R5-cc_5-11`, `R5-cc_5-12`, `R5-cc_5-13`, `R5-cc_5-14` (all Low, from `planning/reviews/R5_cc_5.md`)  
**Target plan:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (edited strictly via targeted exact-string replacements; no files deleted)

---

## 1. Disposition Summary

**Totals:** 6 findings owned — **2 Applied**, **4 Applied with correction**, **0 Rejected**, **0 Merged**. **New IDs minted:** None.

| Finding | Severity | Disposition | Plan sections changed | New IDs minted | Note |
|---|---|---|---|---|---|
| `R5-cc_5-05` | Low | Applied with correction | §4.1 (`GOAL-16`), §37.6 (opening DESIGN + sealant paragraph); residue sweep: §12.6, §23.3, §37.0, §44.5 | None | Scoped data-only composition to level 1 of §37.6 and routed genuinely new science to level-2 qualified generic extension (ADR-115; R3X review, AR20); extended beyond proposed 3 sites to 4 additional AR20 residue sites. |
| `R5-cc_5-06` | Low | Applied with correction | §12.6, §39.4 (row 3); residue sweep: §39.4 (row 6), §20 (table rows `ViscoHyperelastic`, `coating`), §20.3 (J-A paragraph) | None | Replaced "measured Prony/WLF" and "measured master curve (GeneralizedMaxwell + WLF)" with calibrated cards fitted to measured master curves (`data/chemdb/models/`, §36.8; R3X review, D11); extended to §39.4 row 3's claim-class cell, §39.4 row 6, and §20/§20.3 "measured foam Prony" / "measured film fits". |
| `R5-cc_5-11` | Low | Applied with correction | §45 (summary table), App. J (`ADR-107`), App. K (`INV-SUB-12`); residue sweep: §49.3 item 4 | None | Qualified that replay scope is the only strength order among the six adapter-boundary determinism classes while numerical semantics (weakest input) and bound provenance (weakest step) compose by their own §45.5 rules; extended to tighten §49.3 item 4. |
| `R5-cc_5-12` | Low | Applied with correction | §6.8 (example 3, ER/permission cell) | None | Aligned SR1b's ΔG contrast permission cell with INV-RUNG-11, OPEN-RUNG-03 and §6.0 rule 4; corrected cc_5's "plus the family `RankGrant`" to "plus at most one family `RankGrant` where GR-2 holds" so it does not grant `RankGrant` unconditionally. |
| `R5-cc_5-13` | Low | Applied | App. K (`PROT-AGE-07`) | None | Updated index row from "measured only" to "measured, or virtual only inside an admitted `SurfaceTransitionCard`'s box (M3; G-DUR-61 arm (c))", matching §23.3, §39.2 and §39.7; verified all 18 `PROT-AGE-07` sites across the plan. |
| `R5-cc_5-14` | Low | Applied | §1.2, §53.3 | None | Replaced "names the next measurement to take" / "refusals that name their next measurements" with `EvidenceActionPlan` or `NoKnownIdentifyingAction` / irreducible-ambiguity wording (INV-CLM-12; R3X review, EP-21); verified all other summary sites are already clean. |

---

## 2. Corrections and Extensions Made to Proposed Fixes (with Evidence)

### `R5-cc_5-05` (AR20 two-level extension contract)
- **Verification:** Confirmed the normative two-level contract in §37.6 (`ADR-115`; R3X review, AR20): level 1 (composition within the admitted vocabulary is pure data under `data/journeys/`) and level 2 (genuinely new science enters via a qualified generic extension package in an owning generic crate, never a flagship crate; an eighth kernel remains a ratcheted ADR change under `INV-SUB-06`; unsupported capabilities refuse `FCHEM-GYM-EXTENSION-GAP`). Confirmed that the low-VOC sealant's missing condensed-phase kinetics law has no capability manifest today (`UA-06`, `UA-07`), so `FCHEM-GYM-EXTENSION-GAP` is exact.
- **Correction / extension:** Applied cc_5's three edits (`GOAL-16` in §4.1, and §37.6's opening sentence and sealant paragraph, wrapped at ~118 characters with `(ADR-115; R3X review, AR20)` provenance). Plan-wide sweep uncovered four additional universal zero-crate/zero-kernel residue sites outside any other integrator's scope, all fixed locally without changing any normative rule:
  1. **§12.6** ("A third flagship adds slot registrations, packs and journey data, not crates"): scoped to the admitted vocabulary, never a flagship crate (`INV-SUB-05`), pointing new science at §37.6 level 2 (`ADR-115`).
  2. **§23.3** ("A third flagship adds cards, task files and journeys in `data/`, never a kernel or a crate"): scoped to level 1 of §37.6, pointing new science at level-2 qualified generic extension (eighth kernel stays ratcheted under `INV-SUB-06`).
  3. **§37.0 Summary table** (`Third flagship` row: "A new `data/journeys/` directory: zero new crates, zero new protocol kernels"): updated to summarize the two-level contract of §37.6 (`ADR-115`).
  4. **§44.5** ("a third flagship is added under `data/journeys/` without a new crate"): scoped to the admitted vocabulary, pointing new science at §37.6 level 2 (`ADR-115`).
- **Verified clean (not edited):** `NS-09` (§5), `BD-184`, and §54.4 Artifacts explicitly define and test level-1 composition on existing observables ("zero new crates"); §0.4 item 15 states flagship definitions live as data in `data/journeys/` and no crate is flagship-named.

### `R5-cc_5-06` (D11 transformation roles: calibrated cards vs measured observations)
- **Verification:** Confirmed §6.0 rule 5, §36 table, §36.8 (`ADR-094`; R3X review, D11), and Glossary `Measured card`: shifted master-curve observations are `Measured-derived` (`ObservableExtraction` in `data/chemdb`), whereas Prony (`GeneralizedMaxwell`), WLF/Arrhenius, and GAB cards fitted to them are `Calibrated` (`ConstitutiveFit` in `data/chemdb/models/`), and evaluations of those cards are `Computed` (`ForwardPrediction` in `ledger/computed`).
- **Correction / extension:** Applied cc_5's edits to §12.6 and §39.4 row 3 (Physics column). Inspection of the same table and a plan-wide D11 sweep uncovered four additional places calling fitted cards "measured", all outside any other integrator's scope and fixed locally:
  1. **§39.4 row 3 (Claim-class column):** "Measured curve in band: Calibrated · AnchoredContrast · AnchoredDelta · ER-E0/E1." → "Calibrated card fitted to a measured master curve, in band: Calibrated · AnchoredContrast · AnchoredDelta · ER-E0/E1."
  2. **§39.4 row 6 (Claim-class column):** "Computed from a measured curve" → "Computed from a calibrated card fitted to a measured curve (`ForwardPrediction`, §36.8; R3X review, D11)".
  3. **§20 table (`ViscoHyperelastic` and `coating` rows):** "measured foam Prony" → "calibrated foam Prony card fitted to measured curves (`data/chemdb/models/`, §36.8; R3X review, D11)"; "measured film fits" → "calibrated film fits from measured DMA (`data/chemdb/models/`, §36.8; R3X review, D11)".
  4. **§20.3 (J-A paragraph):** "a measured foam Prony reference (only one exists, C085)" → "a calibrated foam Prony reference card fitted to measured curves (only one exists, C085; §36.8; R3X review, D11)".
- **Verified clean (not edited):** All remaining `measured master curve` occurrences (§1.5, §12.2, §20 `TemperatureShift`, §20.3, §32.5, §37.4, §38.7, `BD-132`) denote shifted observations per Glossary `Measured card`.

### `R5-cc_5-11` (`INV-SUB-12` / `ADR-107`: per-property composition rules)
- **Verification:** Confirmed §45.5 (`ADR-107`), §6.7, `INV-CLM-04`, and Glossary `Determinism class`: replay scope composes by weakest owner (`cross-isa` > `same-isa` > `one-host` > `none`), numerical semantics by weakest input, bound provenance by weakest step, portability by intersection, and stochastic estimand is declared per operation.
- **Correction / extension:** Applied cc_5's edits to §45 summary table (`Composition` row), App. J (`ADR-107`), and App. K (`INV-SUB-12`). Plan-wide sweep also identified **§49.3 item 4** ("Only replay scope is ordered this way."), which risked the same misreading; tightened it to state that among the six adapter-boundary classes only replay scope carries this weakest-owner order while numerical semantics (weakest input) and bound provenance (weakest step) compose by their own §45.5 rules. (No overlap with J-STAT1's edit in §49.3 item 14.)

### `R5-cc_5-12` (§6.8 example 3 vs `INV-RUNG-11` / `OPEN-RUNG-03`)
- **Verification:** Confirmed `INV-RUNG-11` (§15.4: "Network outputs are a `ModelBracket` (ideal, kMC); Rank-only (`PriorUse` plus at most one family `RankGrant`); plateau premise checked or refused"), `OPEN-RUNG-03` (§15.4, §53.1: "Rank-only (no contrast or threshold grant)"), §15.0 ("Ceiling (policy v1): Rank"), §6.0 rule 4 (`INV-CLM-71`), and §6.4 `GR-2`.
- **Correction:** cc_5's diff wrote `under policy v1 PriorUse plus the family RankGrant (INV-RUNG-11)`. That slightly overstated `RankGrant` as automatic, whereas `INV-RUNG-11` says "at most one family `RankGrant`" and example 3's own Why column right beside it says "a `RankGrant` remains only where GR-2's own rank record holds for the family, never as a fall-back from the refused contrast (§6.4; R3X review, EP-02)". Tightened the cell to:
  `under policy v1 PriorUse (plus at most one family RankGrant where GR-2 holds; INV-RUNG-11, OPEN-RUNG-03); AnchoredDelta only after G-CLM-01 passes for the edit class and a policy amendment lifts INV-RUNG-11's Rank-only ceiling for it (§6.0 rule 4; R5 review)`.
- **Residue sweep:** Checked all occurrences of `INV-RUNG-11`, `OPEN-RUNG-03`, and `SR1b` with `AnchoredContrast`/`AnchoredDelta`/`ContrastGrant`; no other site contradicted `INV-RUNG-11`.

### `R5-cc_5-13` (S15 `PROT-AGE-07` App. K index residue)
- **Verification:** Confirmed §23.3, §39.2 (`ADR-060`), §39.6, §39.7, `G-DUR-61`, and `KILL-DUR-61`: virtual `PROT-AGE-07` runs are allowed from M3 only inside an admitted `SurfaceTransitionCard`'s box (`G-DUR-61` arm (c)), and refused outside it (`FCHEM-PROT-NO-PHYSICS`). Applied cc_5's exact replacement to App. K `PROT-AGE-07`.
- **Residue sweep:** Checked all 18 occurrences of `PROT-AGE-07`. `BD-191` (M2) lists `PROT-AGE-07` as measured-ingest-only at M2, which is consistent because measured `SurfaceTransitionCard` admission (`G-DUR-61` arm (c)) lands at M3 (§56.6). No other residue exists.

### `R5-cc_5-14` (EP-21 refusal wording residue)
- **Verification:** Confirmed §0.4 item 4, §6.0 rule 6, §7.6, and `INV-CLM-12`: a refusal `fix` is an `EvidenceActionPlan` or a `NoKnownIdentifyingAction` (irreducible-ambiguity) result. Applied cc_5's edits to §1.2 and §53.3 (wrapped cleanly at ~118 characters with `(INV-CLM-12; R3X review, EP-21)`).
- **Residue sweep:** Checked all occurrences of `next measurement`, `deciding measurement`, `names the measurement`, `EvidenceActionPlan`, `NoKnownIdentifyingAction`, and `irreducible-ambiguity`. Top summary, §0.4 item 4, §1.3 (item 3 and pitch), §7.0, §7.6, §15.3 (single-measurement Tg case), §38.7, §39.8, §39.11 (explicitly "head of its `EvidenceActionPlan`"), §49.3 item 15, and App. K `INV-CLM-12` are all consistent.

---

## 3. Counts Affected (for the Consolidation Pass)

- **Summary / register counts:** None changed. Zero new IDs minted; zero IDs retired; zero beads or dependency edges added, removed, or reordered; zero gate, kill, OPEN, ADR, or crate counts changed.
- **Line count:** J-EPI's 20 targeted edits added **+15 net lines** to `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (recount total plan lines and update §0.6.1 churn at consolidation after all four integrators complete).

---

## 4. Cross-Integrator Notes

1. **For J-STAT1 (`R5-cc_5-07`, `FCHEM-DUR-SERVICE-LIFE` vs `ConditionalPrognosis`):**
   - In **§39.4 row 10** (`Durability forecast`, Refusal column), the table still reads `` `FCHEM-DUR-SERVICE-LIFE` for any field time `` without exempting a sealed, conditioned `ConditionalPrognosis` (§9.7, `G-DUR-80` (e)). J-EPI did not edit row 10 because Reconciliation rule 3 assigns `FCHEM-DUR-SERVICE-LIFE` trigger scope to J-STAT1.
   - Similarly check **§23.3 `PROT-AGE-06`** Refusal column (`any mapping of radiant dose to field time (FCHEM-DUR-SERVICE-LIFE)`) for consistency with the qualified/bare distinction.
2. **Consolidation / future terminology note (S15 vs D11):**
   - §39.2 defines `SurfaceTransitionCard` as "fitted to measured series from PROT-AGE-07, PROT-SURF-60", while several S15 sites (§9.8 `G-DUR-61`, §39.2 struct comment on `SurfaceTransitionCard`, §50.2 `G-DUR-61`, §56.6 M3 row) refer to these as "measured cards" / "measured surface-transition cards" rather than calibrated cards fitted to measured series. Left untouched by J-EPI per Reconciliation rule 9 (avoid altering S15 normative/gate text).
3. **Consolidation / minor note (§45.1 `INV-SUB-12` body):**
   - In §45.1 `INV-SUB-12`, the sentence "Its numerical semantics compose by §45.5's rules, and neither is ever stronger than its weakest owner" slightly compresses weakest-input (numerical semantics) / weakest-step (bound provenance) into "weakest owner". Left untouched per Reconciliation rule 9.
4. **Conflicts with other integrators:** None. All 20 J-EPI edits landed cleanly with zero overlap against J-DEL, J-STAT1, or J-STAT2.

---

## 5. Verification

After all edits, verified with `python3 -I -B`:
- All 23 expected replacement snippets present in `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`; zero residual instances of any targeted phrase remain (confirmed `rg -i 'only replay scope is ordered'` matches only the newly qualified App. K `INV-SUB-12` row).
- `planning/tools/check_plan_ids.py`: `defined=1708 referenced=1632 undefined=21 dup_in_K=0`, `beads=257 edges=667 unknown_deps=[]`, `cycles=0`, `topo_order_violations=0` (all 21 undefined strings are the documented provenance false positives).
- `planning/tools/check_beads_dag.py`: `R4 projections: 37 of 37 OK`, `ALL OK`.
- `planning/tools/r3x_coverage.py`: `entries=99`, `no disposition in owner log (0)`, `no R3X citation in plan (0)`.

PASS R5-FIX J-EPI DONE

---

## 5. Final re-verification

- **Plan state checked:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (15,202 lines, read-only after all four R5 integrators finished).
- **Edits checked:** **20 of 20** full J-EPI replacement blocks verified intact by exact content match (count = 1 each):
  1. §1.2 (`R5-cc_5-14`) — present
  2. §4.1 `GOAL-16` (`R5-cc_5-05`) — present
  3. §6.8 example 3 (`R5-cc_5-12`) — present
  4. §12.6 (`R5-cc_5-06` + `R5-cc_5-05` sweep) — present
  5. §20 table `ViscoHyperelastic` row (`R5-cc_5-06` sweep) — present
  6. §20 table `coating` row (`R5-cc_5-06` sweep) — present
  7. §20.3 J-A paragraph (`R5-cc_5-06` sweep) — present
  8. §23.3 (`R5-cc_5-05` sweep) — present
  9. §37.0 Summary table `Third flagship` row (`R5-cc_5-05` sweep) — present
  10. §37.6 opening sentence (`R5-cc_5-05`) — present
  11. §37.6 sealant paragraph (`R5-cc_5-05`) — present
  12. §39.4 row 3 (`R5-cc_5-06`) — present
  13. §39.4 row 6 (`R5-cc_5-06` sweep) — present
  14. §44.5 (`R5-cc_5-05` sweep) — present
  15. §45 summary table `Composition` row (`R5-cc_5-11`) — present
  16. §49.3 item 4 (`R5-cc_5-11` sweep) — present
  17. §53.3 (`R5-cc_5-14`) — present
  18. App. J `ADR-107` (`R5-cc_5-11`) — present
  19. App. K `INV-SUB-12` (`R5-cc_5-11`) — present
  20. App. K `PROT-AGE-07` (`R5-cc_5-13`) — present
- **Residual-pattern re-check:** 0 resurrected residual phrases across all 6 findings (`only replay scope is ordered` matches only the newly qualified App. K `INV-SUB-12` row at line 13892).
- **Edits reapplied:** **0** (none missing or overwritten).

PASS R5-FIX J-EPI REVERIFIED
