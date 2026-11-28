# R3X integration log: I-D (D01–D14, Part VII)

Integrator I-D. Scope: review entries D01–D14 and Part VII (data leads) of `R3X_deep_review_external.md`, integrated
into `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` by targeted Edit-tool replacements only. ID block 90–99, beads
BD-550…599. FrankenSim facts were read at `93cb0d8678` with `git show`. Python checks are in the session scratchpad
(`scripts/d_checks.py` and `scripts/bead_topo.py`).

## Dispositions

| Entry | Disposition | Count |
|---|---|---|
| D01, D02, D03, D04, D05, D07, D08, D09, D11, D12, D13, D14 | Adopted as capability (designed section, owner crate, gates, beads) | 12 |
| D06 | Applied (feature matrix, comparison gate; categorical novelty already softened by I-A) | 1 |
| D10 | Applied with correction | 1 |
| Part VII | Adopted as capability (dated eligibility tasks, gate, bead; leads not counted) | 1 |

## Per entry

### D01: commanded recipe versus realized composition
- **Disposition:** Adopted as capability.
- **Verification:**
  - Recomputed the §31.6 foam in exact rationals at EW 9.0075 and at 9.008.
  - Water eq 0.1998335; pMDI 45.7284747 pphp; CO₂ 3.5723526–4.3972356; capsule 0.0933090–0.0937903; core
    0.0746472–0.0844113.
  - Scale-error cancellation: w_i = m_i(1+ε)/Σm_j(1+ε).
  - The JCGM and VIM texts were not re-read, so they are marked [U].
- **Sections:**
  - §31 decision row; §31.1 (`ExactRecipe` alias; the `derived` comment limited to commanded bases).
  - §31.2 constants paragraph, now "exact conditional on inputs and convention".
  - §31.6 DESIGN and DERIVATION; §31.7 rows.
  - New §31.8 with the `RealizedComposition` and `WeighedMass` sketch.
  - §13.4 Formulation bullet; §30.2 `RealizedCompositionRef`.
- **IDs:** INV-DATA-90, G-DATA-90, FCHEM-DATA-MARGINAL-COMPOSITION, ADR-090, BD-554.
- **Cross-references:** I-EP1 EP-04 (shared calibration covariance) and §6.0.

### D02: measurement-event de-duplication
- **Disposition:** Adopted as capability.
- **Verification:** `ObservationDataset::content_hash` frames specimen, method, artifact, caveats, provenance source,
  licence and optional artifact. It is therefore record identity, not physical-event identity (FACT at
  `93cb0d8678`).
- **Sections:**
  - §30 decision row; §30.2 rows (`work`, `event`, `extract`, `depgroup`); `LineageKey` narrowed to the root
    SourceWorkId.
  - New §30.9; §30.7 rows.
  - §33.5 step (3) replaced: de-duplication now runs on `PhysicalMeasurementEventId`, not
    `(PolymerSpecId, LineageKey)`.
  - §34.4 item 7; G-DATA-09 amended in §34.5 and §50.1.
- **IDs:** INV-DATA-91, G-DATA-91, FCHEM-DATA-SPLIT-CUTS-GROUP, ADR-091, BD-555 (added as a dependency of BD-122).
- **Cross-references:** I-EP1 EP-14 (grouped sampling) and §10.4.

### D03: composite scientific object
- **Disposition:** Adopted as capability.
- **Verification (FACT at `93cb0d8678`):**
  - `ConstitutiveModelCard` (`cards.rs:71`) has no per-parameter uncertainty field.
  - `constitutive-v1` admits only `model`, `parameter` and `validity` rows.
  - `JointStatistics` (`pack.rs:281`) exists only for observation datasets.
  - The xtask manifest parser refuses unknown records (`unknown_manifest_record`).
- **Sections:**
  - §32.6 rows and FACT paragraph.
  - §32.7 `EmittedPack.manifest` and the upstream-path paragraph: export waits; local use is unaffected.
  - §32.8 seal now binds `composite_manifest_digest`.
  - §32.10 rows; new §32.11; §30.2 `CorpusSeal`; §36.6.
- **IDs:** INV-DATA-92, G-DATA-92, OPEN-DATA-91, FCHEM-DATA-EXTENSION-MISSING, ADR-092, BD-556.

### D04: purpose-specific rights
- **Disposition:** Adopted as capability.
- **Verification (read):**
  - The NIST licensing statement separates SRD (the Secretary may secure copyright; "All rights reserved"), §105
    employee works (possibly subject to foreign copyright) and contractor works.
  - The ThermoML archive is hosted "with permission of the journal publishers" and states no licence.
  - CC BY-NC-ND 4.0 §2(a)(1) grants rights "for NonCommercial purposes only"; §2(a)(2) covers exceptions.
  - The commercial-use terms of the individual SRD releases remain [U], which is why OPEN-DATA-90 exists.
- **Sections:**
  - §33 decision row; §33.2 note (tiers become display profiles; the 32-claim cap is not authorization).
  - §33.2 NIST rows (FACTs); §33.3 NC-ND row (in-process use is not commercial authorization).
  - §33.6 checks 9–10; new §33.7 (`RightsRecord`, `Purpose`, `Grant`, default deny, joins, NC, NIST/ThermoML,
    private lab data).
  - §32.4 `evidence/` store; §32.7 place rules; §35.2 retention; §47.3.
  - §53.2 OPEN-OWN-13 (f); §54.12 Month 1; §6.0 pointer.
- **IDs:** INV-DATA-93, G-DATA-93, OPEN-DATA-90 (counsel ruling, month 1, through OPEN-OWN-13), KILL-DATA-90,
  FCHEM-DATA-RIGHTS-PURPOSE, ADR-093, BD-550.

### D05: portable evidence bundle
- **Disposition:** Adopted as capability.
- **Verification:** the four rerun cases are values already recomputed in this round:
  - the 1,4-butanediol enclosure [90.11486, 90.12704];
  - 0.8¹⁰ = 0.107374;
  - 28 licence strings over 873 manifests (§33.3 FACT);
  - the 12-crate xtask closure (§32.5).
- **Sections:** §0.6 DESIGN paragraph (`planning/evidence-bundle/v1/`); Appendix G header note.
- **IDs:** G-DATA-94, ADR-098, BD-553.

### D06: novelty claim against workflow prior art
- **Disposition:** Applied.
- **Verification:**
  - AiiDA's provenance database and workflow engine, from the Huber et al. 2020 abstract (arXiv 2003.12476).
  - OpenFF Evaluator `PhysicalProperty` fields, from its API documentation.
  - Evaluator workflow schemas and both systems' licences are [U].
- **Sections:**
  - §1.2: I-A's [U] replaced with what was read, keeping I-A's text.
  - New Appendix I.4: feature matrix, with "?" for unexamined cells.
  - §50.2 G-CLM-90; §56.6 M3 row.
- **IDs:** G-CLM-90.
- **Cross-references:**
  - I-A owns §1.2 and §1.4 and BET-42/BET-49. No BET-90 was minted, because the decision-improvement claim is already
    BET-42/BET-49.

### D07: four identities
- **Disposition:** Adopted as capability.
- **Sections:**
  - §30 decision row; §30.2 (`equiv`, `interp`; `PolymerSpecId` row).
  - New §30.8; §30.7 rows.
  - §13.4 BigSMILES and PolymerSpec text (sequence architecture, tacticity; BigSMILES is not a complete record).
- **IDs:** INV-ID-90, G-ID-90, ADR-095, BD-552.

### D08: distribution ambiguity sets
- **Disposition:** Adopted as capability.
- **Verification (recomputed):**
  - All-triol versus a 1:1 diol–tetrol mixture: f_n 3 and 3, f_w 3 and 10/3, α_c 0.70711 and 0.65465.
  - 1:1 mixture of 1,000 and 3,000 g/mol versus 500/2,500/4,000 at fractions 2/7, 2/3 and 1/21: Mn 2,000 and Mw
    2,500 g/mol in both, Mz 2,800 versus 2,700 g/mol (exact fractions).
- **Sections:** §13.4 new bullet; §13.5 row and INV and G text; §31.4 "Hidden structure"; §30.2 `PolymerSpecId`.
- **IDs:** INV-ID-91, G-ID-91, ADR-096, BD-562.
- **Cross-references:** I-EP1 EP-25 (declared ambiguity sets, §11.3, G-CLM-74).

### D09: analytical-record interop
- **Disposition:** Adopted as capability.
- **Verification:** AnIML, ThermoML and QCSchema schemas were not read, so they are [U], and OPEN-DATA-93 holds the
  survey.
- **Sections:** new §35.5 (`AnalyticalRecord`); §35.2 bullet; §35 failure row; Appendix I.3 rows; §30.2
  `AnalyticalRecordId`.
- **IDs:** INV-DATA-97, G-DATA-96, OPEN-DATA-93, FCHEM-IO-ANALYTICAL-CONVENTION, ADR-097, BD-558 (added as a
  dependency of BD-151).

### D10: small inconsistencies
- **Disposition:** Applied with correction.
- **Water EW:**
  - The review's arithmetic reproduces at 9.008.
  - The plan now pins EW_water = 18.015/2 = 9.0075 exactly (PU-CONV-1).
  - This moves four 6-decimal intermediate cells in §31.6: water eq, total, the pMDI factor and the CO₂ lower bound.
    Every displayed result is unchanged at its printed precision.
  - The old and new unrounded values are recorded in a §31.6 DERIVATION.
- **Alkanes:**
  - "12+ n-alkanes C14–C24" was wrong: C14–C24 has 11 homologues.
  - The range was widened to C14–C25 (12 homologues) rather than cutting the count, which preserves the ≥25 total
    (12 + 8 + 5).
- **Statistics re-verified unchanged:**
  - 59 zero failures: 0.0495076; 58: 0.0503393.
  - 14/14 lower bound: 0.807364.
  - Sign test 4/4: 0.0625.
- **Cross-references:** I-S1 (Minor defects and Part VIII) already points to §31.2 and §34.3. I-S1's §15.1 and E.20
  text agrees.

### D11: transformation roles
- **Disposition:** Adopted as capability. I-EP1 owns the normative rule (§6.0 rule 5); I-D supplied the types and pack
  rules.
- **Correction applied:** the §36 table labelled the Prony fit "Measured-derived"; it is now "Calibrated model". The
  GAB/FH card and the WLF card are also split into a calibrated model, separate from their measured-derived
  observables.
- **Sections:**
  - §32.4 `data/chemdb` and the new `data/chemdb/models/` row.
  - §32.7 item 4 rewritten as role-, root- and rights-based eligibility, plus the default paragraph.
  - §32.8 NL-05 row.
  - §32.10 G-DATA-02 amended; INV-DATA-94 added.
  - §36 decision row and claim-class cells; §36.6 destinations; NL-10; new §36.8.
  - §50.1 G-DATA-02; §30.2 `ProvenanceStep`.
- **IDs:** INV-DATA-94, G-DATA-97, FCHEM-DATA-ROLE-DESTINATION, ADR-094, BD-557 (added as a dependency of BD-128).
- **Cross-references:** I-EP1 §6.0 rule 5 and its §7.4 NL-05 row, which were already aligned.

### D12: isotope-conditional molar mass
- **Disposition:** Adopted as capability.
- **Verification:**
  - The CIAAW normal-materials exclusions were read.
  - The 1,4-butanediol interval [90.11486, 90.12704] was recomputed.
- **Sections:** §13.1 DESIGN; §13.5 rows and INV and G text; §6.8 example 1; §7.1 K-VER paragraph; GR-7 row; §31.2.
- **IDs:** INV-ID-92, G-ID-92, FCHEM-ID-ISOTOPE-CONVENTION, BD-551.

### D13: spread is not uncertainty
- **Disposition:** Adopted as capability.
- **Sections:**
  - §34 decision row; §34.3 item (1); G-DATA-09 (§34.5 and §50.1).
  - New §34.7, first half: `BetweenSourceSpread`, `ModelResidual`, `UnresolvedDiscrepancy`.
  - §8.4: a pointer added to I-EP1's sentence.
- **IDs:** INV-DATA-95, G-DATA-98, FCHEM-DATA-SPREAD-AS-UNCERTAINTY, ADR-099 (shared with D14), BD-559.
- **Cross-references:** I-EP1 EP-04, EP-11 and EP-14 (§8.4 `MeasurementModel`, reused and not duplicated).

### D14: measurement-model audit
- **Disposition:** Adopted as capability.
- **Verification:**
  - Palle 2023: the Europe PMC full text (PMC10007325) was read. It has four NCO/OH ratios (0.5–0.8), DMA "at a 10 Hz
    frequency" and "10 °C min−1", E′ = 3 V_e R T, a sol fraction, data "available upon request", and a CC BY licence.
  - The ν_e = E′/(3RT) round trip at E′ = 10 MPa and T = 400 K gives 1,002.27 mol/m³ and returns 10 MPa exactly.
- **Sections:** §34 decision row; §34.1 month-2 row; §34.4 item 8; new §34.7, second half (`TargetAudit`, four
  classes); §36.8 `LatentStateInference` row.
- **IDs:** INV-DATA-96, G-DATA-99, FCHEM-DATA-CIRCULAR-TARGET, BD-560 (added as a dependency of BD-125, and through it
  of BD-193).

### Part VII: acquisition leads
- **Disposition:** Adopted as capability.
- **Verification (Europe PMC records and full texts read):**
  - **Serrano 2021 (PMC8309617):** rigid PU foam with microcapsules; atmospheric, 800 and 700 mbar; ASTM D1621;
    "extracted from the author Ángel Serrano's doctoral thesis"; no data-availability statement found; CC BY.
  - **Vevere 2025 (PMC11944478):** start and rise times, maximal temperature and component-A viscosity (Table 3);
    DSC, DMA, compression, tensile, adhesion and ISO 8301 k; poured and sprayed; data "available on request by
    email"; CC BY.
- **Sections:** §34 decision row; §34.1 months 1–2 row; new §34.8 (leads table, eligibility fields, G-DATA-95);
  §54.12 months 1–2 row.
- **IDs:** G-DATA-95, BD-561.
- **Counting:** the leads are not counted toward any gate or MVC.

## New IDs (all in block 90–99, beads BD-550…562)

| Family | IDs |
|---|---|
| Invariants | INV-DATA-90…97; INV-ID-90…92 |
| Gates | G-DATA-90…99; G-ID-90…92; G-CLM-90 |
| Kill | KILL-DATA-90 |
| Open items | OPEN-DATA-90, -91, -93 |
| ADRs | ADR-090…099 |
| Refusal codes | FCHEM-DATA-MARGINAL-COMPOSITION, -SPLIT-CUTS-GROUP, -EXTENSION-MISSING, -RIGHTS-PURPOSE, -ROLE-DESTINATION, -SPREAD-AS-UNCERTAINTY, -CIRCULAR-TARGET; FCHEM-ID-ISOTOPE-CONVENTION; FCHEM-IO-ANALYTICAL-CONVENTION |
| Identity kind tags (§30.2) | `realized`, `step`, `work`, `event`, `extract`, `depgroup`, `equiv`, `interp`, `rights`, `analytic`, all 10 characters or fewer |
| Beads | BD-550…BD-562 |

The registers that received rows:
- §29.6;
- §50.1 and §50.2;
- §51.1;
- §53.1 and §53.2 (as OPEN-OWN-13 (f));
- Appendix J;
- Appendix K.

No counts or totals were edited.

**Bead placement:**
- **M0:** BD-553 after BD-019, BD-552 after BD-045, BD-551 after BD-050, and BD-550 and BD-561 after BD-054.
- **M1:**
  - BD-554 and BD-555 above BD-122;
  - BD-559 and BD-560 above BD-125;
  - BD-557 above BD-127;
  - BD-556 between BD-127 and BD-128.
- **M2:** BD-558 and BD-562 above BD-151.
- **Beyond M2:** one §56.6 M3 row for G-CLM-90.
- **Edges added to existing beads:**
  - BD-122 ← BD-555
  - BD-125 ← BD-559, BD-560
  - BD-128 ← BD-557
  - BD-151 ← BD-558
- **Check:** a topological check over all 225 §56 rows found 0 missing or forward dependencies.

## Consolidation notes

1. **Counts and summaries to recompute:**
   - §50.0, §51.0 and §53.0 counts.
   - Appendix K group headers and the total.
   - §56.0's "first 193 units" and §56.6's "ids continue after … BD-193".
   - The §56.1 graph facts.
   - §55.1 "Draws on" for WP-01, -02, -08, -09, -12, -34, -35, -39.
2. **§29.6 rows:** I added separate `ID (R3X review, D12)` and `IO (R3X review, D09)` rows rather than editing the
   existing ID and IO rows. The pass should merge them into the area rows. The DATA row was extended in place.
3. **Appendix G:** its header is generated by `tools/gen_evidence_index.py`. The D05 bundle note added there must be
   carried into the generator, or the next regeneration drops it.
4. **`evidence/` path:** `evidence/` (outside git, §32.4) is the rights-restricted payload store, distinct from
   `planning/evidence-bundle/v1/` (§0.6). Keep the names apart.
5. **§35 section numbering:** the bold paragraphs "35.3" and "35.4" are not headings. I numbered the new heading
   §35.5 to avoid a clash. A pass that converts the paragraphs to headings should keep §35.5.
6. **Gate phases:** G-DATA-99 runs as a month-2 manual audit; its code bead BD-560 is M1. G-ID-91 and G-DATA-96 are M2.
7. **Overlaps already reconciled by cross-reference:**
   - I-EP1: §6.0 rule 5 and NL-05 (D11); §8.4 (D13); EP-25 (D08).
   - I-A: §1.2 and §1.4 (D06); BET-42 and BET-49 are used instead of a new BET.
   - I-S1: D10 water and alkanes in §15.1, E.20 and Part VIII.
   - I-AR: no conflict found.
8. **OPEN-DATA-92 is unassigned**, a deliberate gap.
