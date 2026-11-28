# R4 fix integration: I-DATA log

Integrator I-DATA. Scope: data identity, provenance roots, transformation roles, chemdb namespaces, NL-05. Findings:
R3XA-V5-01…14 (`R3X_AUDIT_V5.md`) and R4-cc_4-05 (`R4_cc_4.md`). All plan edits were made with the Edit tool and
located by content. The plan was byte-identical to `snapshots/PLAN_R3.md` at start (`cmp`), and other integrators
edited it concurrently throughout. Every problem below was re-confirmed in the current text before its edit.

## 1. Dispositions

| Finding | Sev | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|
| R3XA-V5-01 | High | Applied with correction | §22.4; BD-053 | — | The §22.4 exemption also names a *run* receipt, because every §36 analysis is a gym study with a `RunReceipt` (INV-DATA-12) and INV-DATA-94 already says "run or fit receipt". BD-053 (M0) keeps the deny arms plus a lab-acquisition honest arm. BD-557 (M1) adds the role arms and the `ReportedEvent`/`EvaluatedReference` roots. |
| R3XA-V5-02 | High | Applied with correction | §36.8 (root check, new `ChainRoot` enum); §32.7 item 4; §32.4 `data/chemdb/` row; §34.7 `SecondaryCompilation` row; §35.2 INV-DATA-11; §32.10 G-DATA-02, INV-DATA-160/161; §50.1 G-DATA-02; §34.5 and §50.1 G-DATA-09; §30.2 `ObservationRef` row; §7.5 L4; BD-557; App. K INV-DATA-11, -160, -161 | INV-DATA-160 | See §2 items 1–6. The MVC-0 literature corpus now has an admissible typed root, and untraced handbook values stay rootless. |
| R3XA-V5-03 | Medium | Applied with correction | §32.4 new `data/inferred/` row; §32.7 enum, item 4, default paragraph; §36.8 role table, new origin-map bullet, G-DATA-97 honest arm; §32.10 and §50.1 G-DATA-16; §50.1 G-DATA-97; BD-557; ADR-094; App. K ADR-094 | INV-DATA-161 | See §2 items 7–10. |
| R3XA-V5-04 | Medium | Applied, one block skipped | §0.4 item 5 (R∅); §0.5 Stockroom; §5 NS-03 row and NS-03 path; §20.2 data path; §44.1 repository tree; glossary (new "Measured card") | — | The glossary R∅ block was skipped under reconciliation rule 4 (I-EV owns that row). The §0.5 text was merged with R4-cc_4-05's §0.5 edit and also names `data/inferred/` and "two-key curation". |
| R3XA-V5-05 | Medium | Applied | §8.3 key table (Network row); §30.5 key table; glossary "Crosslink density" | — | ν_e is always inferred under a model, so it is never "observed". |
| R3XA-V5-06 | Medium | Applied with correction | BD-127 | — | Lists five variants, adding `Inferred` from V5-03. Adds the edge BD-557 → BD-127. BD-557 sits above BD-127, and the DAG checker reports no cycle and no unknown or not-earlier dependency. |
| R3XA-V5-07 | Medium | Applied | §33 decision row; §33.5; §7.5 L4; §6.5 ER-E0→ER-E1 row; App. F UA-17; App. K UA-17 | — | L4 was also extended under V5-02 (INV-DATA-160, G-DATA-02). |
| R3XA-V5-08 | Medium | Applied | §1.2 and §1.4 headings | — | No other text cites the old heading strings (grep). |
| R3XA-V5-09 | Medium | Applied with addition | §30.8; §30.7 G-ID-90 | — | Adds the matching honest arm to G-ID-90's pass cell. The finding added only the planted cell, and a gate needs both directions (§48). |
| R3XA-V5-10 | Low | Applied | §7.5 (L17–L22) | L17–L22 | Every cited gate, invariant and code exists. No App. K row was added: see §3. |
| R3XA-V5-11 | Low | Applied | Glossary CorpusSeal | — | — |
| R3XA-V5-12 | Low | Applied | §38.4 decisive-properties row "Melting range and Δh" | — | 12 + 8 + 5 = 25 checks against §34.3. |
| R3XA-V5-13 | Low | Applied | §0.6 | — | `planning/evidence-bundle/` is absent (`ls`), and BD-553 builds it. The rewrap of the following sentence leaves two short lines. |
| R3XA-V5-14 | Low | Applied | §8.4 (rewrap); §1.2 line "documentation; its workflow schemas [U])." | — | Line 377 was split at its sentence boundary instead of reflowing the whole §1.2 paragraph, which is I-EV/I-AMB text. See §5 for the ID question. |
| R4-cc_4-05 | Medium | Applied with correction (rule 5) | §7.4 NL-05 (canonical) and test column; §32.8 NL-05 (enforcement); §36.8 destination (superseded by V5-03); §0.5; App. K NL-05; §36.8 and §50.1 G-DATA-97 planted arm; §32.10 and §50.1 G-DATA-02 (residue) | — | See §2 item 11. |

Totals: 15 findings. 6 Applied, 8 Applied with correction or addition, 1 Applied with one block skipped by rule.
0 Rejected, 0 Merged.

## 2. Corrections to proposed fixes, with evidence

1. **V5-01: run receipts.** The proposal exempted only "a fit or extraction receipt". A DSC latent heat is extracted
   inside a §36 gym study that carries a `RunReceipt` (INV-DATA-12; `StepReceipt` admits `RunReceipt`), so §22.4 now
   says "a run, fit or extraction receipt", matching INV-DATA-94.
2. **V5-02: a type for the root.** INV-DATA-160 speaks of a *typed* root, but the plan had no type for it.
   - §36.8 now declares `enum ChainRoot { LabAcquisition, ReportedEvent, EvaluatedReference }`.
   - It lives in `fchem-packs`, beside the §30.9 identities it names (`PhysicalMeasurementEventId`,
     `ExtractionOccurrenceId`, `DependenceGroupId`, all `fchem-packs` per §30.2), and `place` resolves it.
   - A first draft put the root inside `ProvenanceStep`. I reverted that: `ProvenanceStep` is in `fchem-specimen`, and
     `place` and the identities are in `fchem-packs`.
3. **V5-02: dependence wording.** "Its primary events forming one `DependenceGroupId`" became "it shares one
   `DependenceGroupId` with the primary events it evaluates, so it never counts beside them". The point is that the
   evaluated value and any separately curated primary event never count as two evidence units (§30.9, INV-DATA-91).
4. **V5-02: the honest arm needs an owner bead.**
   - The new G-DATA-02 honest arm (a literature T_m with a `ReportedEvent` root) needs BD-555's identities, which are
     M1.
   - BD-557 therefore owns the arm and gains the edge BD-555 → BD-557. BD-555 sits above BD-557, and BD-555's closure
     (BD-052, BD-045) does not reach BD-557. The checker reports the DAG cycle-free.
   - BD-053 (M0) names only the lab-acquisition honest arm.
5. **V5-02: MVC-0 must test the roots.** Rule 5 requires the three roots to make MVC-0 admissible. G-DATA-09 (§34.5 and
   §50.1) now requires a typed root on every MVC-0 row, so admissibility is tested, not only allowed.
6. **V5-02 and R4-cc_4-05: residue of "offered as an observation".**
   - Before: G-DATA-02 (§32.10, §50.1) and §32.7 item 4 refused a latent-state step only when it was "offered as an
     observation". This is the gap cc_4-05 named.
   - Now: both refuse any chain carrying a latent-state or forward-prediction step at `place(Chemdb)`.
   - In addition, `place(Chemdb)` names the rootless `SecondaryCompilation` refusal, and the §30.2 `ObservationRef`
     row says "authenticated root (a `ChainRoot`…)" instead of "acquisition root".
7. **V5-03: the fitter's `rung`.**
   - The proposal set "its `rung` the fitter's method card". `ClaimOrigin::Calibrated.rung` is a `RungId`, and the plan's
     rungs are SR0–SRP (App. K SR family). A Prony or GAB fitter is not one.
   - The origin map therefore states `run` (the fit study's `RunReceipt`) and `calibration_set` and leaves `rung`
     unassigned. This is flagged to I-EV (§4 note 3).
8. **V5-03: anchors.**
   - The proposal gives a source-reported ν_e `Measured` origin (it has no run) and makes only K-OBS check the role.
   - INV-CLM-13 admits any `Measured` anchor (GR-3), so a paper-reported ν_e could have anchored an `AnchoredContrast`.
     That is the L17 laundering route.
   - The origin map and INV-DATA-161 now refuse every use that needs a `Measured` record, the anchor included, when the
     chain carries a `LatentStateInference` step. Flagged to I-EV so that INV-CLM-13 cites it (§4 note 2).
9. **V5-03: scope of INV-DATA-161.**
   - "Lives only in `data/inferred/`" would have contradicted NL-10 and §36.6 for an inference from computed or Shadow
     inputs.
   - INV-DATA-161 now covers only authenticated-root chains, and a computed-chain inference stays in `ledger/computed`.
   - `Inferred` admits records whose chains reach an authenticated root. The proposal said "chemdb inputs", which would
     exclude a source-reported ν_e on a `ReportedEvent` root.
10. **V5-03: the §50.1 row.** §50.1 G-DATA-97's pass cell now names the ν_e inference and its `data/inferred/`
    destination, so the §50.1 row agrees with §36.8's honest arm.
11. **R4-cc_4-05 under reconciliation rule 5.**
    - §7.4 stays the single canonical NL-05, and §32.8 states only its enforcement. Both name the typed roots, and
      both send a latent-state inference to `data/inferred/` (V5-03 supersedes `ledger/computed`).
    - §32.8 also names `place(Inferred)` and the rootless refusal.
    - Both statements agree on the retained measurement model and uncertainty, on the two collections and on the gate
      lists (G-DATA-02, G-DATA-97).
12. **V5-06.** BD-127 lists five `Destination` variants, because V5-03 adds `Inferred`.
13. **V5-09.** G-ID-90 gains the honest arm: after an aromaticity-model bump, the old and new `MoleculeId`s map to one
    class, and the `FormulationId` and evidence count are unchanged.

## 3. Counts affected (for the consolidation pass; none edited)

- App. K header "Total: 1,375 IDs": +2 (INV-DATA-160, INV-DATA-161).
- App. K "### INV — Invariants (160)": +2.
- App. A glossary "146 terms" (generator comment and prose): +1 ("Measured card", an R3X addition, unmarked).
- §56 prose "657 dependency edges": +2 from I-DATA (BD-555 → BD-557, BD-557 → BD-127). The checker reported 660 after
  my edits, and `check_plan_ids.py` later reported 665 with other integrators' edits included.
- §7.5 laundering catalogue: 16 → 22 rows. No count of these rows is stated anywhere.
- L17–L22 are catalogue row numbers, not an App. K family: L1–L16 are not indexed in App. K, and the brief's ID-family
  list does not include L. No App. K rows were added for them; consolidation may decide otherwise.
- §32.4 namespaces: +1 row (`data/inferred/`). §32.7 `Destination`: 4 → 5 variants. No stated count remains: BD-127's
  "all three destinations" was replaced by an explicit list.
- No new gate, kill, OPEN, ADR, refusal code or bead. ADR-094 was amended in place.

## 4. Cross-integrator notes

1. **I-EV, §7.2 A8.** "Resolve to no `RunReceipt`, virtual specimen, model output or Shadow Lab world" is the same
   bare ancestry ban V5-01 removed from §22.4 and BD-053.
   - Read literally, it refuses a measured-derived DSC latent heat (extracted in a gym study) as a physical reference.
   - Suggested wording: "are rooted in no `RunReceipt`, virtual specimen or Shadow world and carry no latent-state or
     forward-prediction step; a run, fit or extraction receipt on an authenticated-root chain is not by itself a
     refusal (§6.0 rule 5; §36.8)".
   - The App. K and §29.6 meaning of `FCHEM-CLM-SYNTHETIC-PROVENANCE` ("resolves to a run…") needs the same fix.
2. **I-EV, INV-CLM-13 (§7.7, App. K).** A source-reported latent-state inference keeps `Measured` origin (§36.8 origin
   map), so the anchor rule should also refuse an anchor whose chain carries a `LatentStateInference` step
   (INV-DATA-161).
3. **I-EV, §6.3 `ClaimOrigin::Calibrated { rung: RungId, … }`.** Under rule 1, a fitted card is `Calibrated`, but a §36
   fitter is not a scale rung. §6.3 should state what `rung` holds for a `ConstitutiveFit` card, for example an
   optional rung or a provider or fitter id. §36.8 leaves it unassigned.
4. **I-EV, glossary R∅ row (rule 4).** V5-04's change, "measured cards, and calibrated cards fitted only from them", is
   still to be merged with V2-02's change in that row.
5. **I-EV (§9.3.1, "Coupling to response") and I-SCI1 (§16.8, "Growth and phase states").** Both texts call a *fitted*
   card a "measured card": a Struik aging shift μ, and a capsule growth time. Under the new glossary entry these are
   calibrated cards (`data/chemdb/models/`). Suggested wording: "a calibrated card fitted from measurements".
6. **Consolidation.** The glossary's "L1–L5" (FrankenSim maturity levels) and §7.5's L1–L22 share the "L" prefix. This
   ambiguity predates R4.
7. **Checkers (provisional, not from I-DATA edits).** `check_beads_dag.py` now fails the negative controls "WK0/WK1
   without BD-180 → BD-400 not orphaned", because BD-400 has new dependents (BD-169, BD-303). That is I-DEL or I-PROC
   territory. `check_plan_ids.py` reports a topo-order violation (BD-559, BD-453). My bead edits (BD-053, BD-557,
   BD-127) introduce no cycle, no unknown dependency and no order violation.

## 5. ID question: "ADR-16", "INV-DATA-16", "OPEN-DATA-16"

- **R3XA-V5-14 cites no IDs.** It concerns line wraps at 1494–1495 and 377.
- **Where the strings come from.** They appear only in the last row of V5's §3 residue-sweep appendix, as grep regexes:
  `INV-DATA-16[0-9]`, `G-DATA-16[0-9]`, `PD-24[0-9]`, `ADR-16[0-9]` and `OPEN-DATA-16[0-9]`. The row checked that
  V5's proposal block (160–169) was unused. Rendered without the character class, they read as "ADR-16" and so on.
- **They are not typos for existing IDs.** The plan has zero occurrences of `ADR-16`, `ADR-16x`, `INV-DATA-16`,
  `INV-DATA-16x` (before this pass), `OPEN-DATA-16` and `OPEN-DATA-16x`.
- **Look-alikes are unrelated.** `ADR-016` (with sub-items such as ADR-016.13) is a three-digit series, and
  `G-DATA-16` is a real gate, which V5-03 edits.
- **What was minted.** Only INV-DATA-160 and INV-DATA-161 come from that block. No ID from my extra block (240–249;
  PD-295–299) was needed.
