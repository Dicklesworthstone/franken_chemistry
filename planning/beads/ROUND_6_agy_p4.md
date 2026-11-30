# Round 6 (polishing the granular set): agy_p4

Partition: `planning/beads/partitions/R6_agy_p4.txt`, 67 families: the six pilots (`BD-004`, `BD-020`, `BD-035`,
`BD-036`, `BD-039`, `BD-130`), then lane 3 (`BD-152` through `BD-180` with `BD-400`, `BD-403`, `BD-404`, `BD-456`–
`BD-460`, `BD-500`, `BD-501`, `BD-503`, `BD-506`, `BD-301`–`BD-311`, `BD-352`–`BD-354`, `BD-184`, `BD-187`–`BD-191`),
which only Claude agents have written and polished. Prior round log: `planning/beads/ROUND_5_cc_p8.md`. Brief:
`planning/beads/DECOMPOSE_BRIEF.md` ("Polishing the granular set", read for R6) and `planning/beads/BEADS_BRIEF.md`
("Rounds 2 onward").

Cross-model polish rules applied:
- Each family's round-5 line in `ROUND_5_cc_p8.md` was read first; settled points were not reopened unless the live
  plan text says otherwise.
- Checked for residue from `D1_PROPOSALS_FIX_cc_f5.md`, `D1_PROPOSALS_FIX_cod_f3.md`, `D1_PROPOSALS_FIX2_cc_v5.md`
  (already ended with `PASS D1P FIX2 cc_v5 DONE`, zero overlap with this partition), `D1_PROPOSALS_FIX3_cc_v6.md`
  (`BD-180.08`, `BD-180.11`) and `R2_PROPOSALS_FIX3_cod_v4.md` (`BD-157.06`, `BD-189.01`, `BD-189.02`).
- Each family was audited against its container, all children, its archive `planning/beads/archive/BD-NNN.md` and the
  live plan sections cited. Each changed family line is marked `[wording only]` or `[substantive]`.

## Families
- BD-004 (8 children) [substantive]: D1 Phase C re-check residue (`D1_PROPOSALS_FIX_cod_f3.md` M2): `BD-004.04` had
  replaced §41.5's canonical TOML rules with a pointer ("Apply §41.5's normative canonical TOML byte grammar") and left
  a missing-period splice in acceptance item 6; it now quotes §41.5's full Canonical TOML payload grammar and exact
  golden tag-`0x11` bytes (including final LF) verbatim, adds the absent/empty-table, control-char escape, inline
  array-table and failed-parse/unsupported-value failure checks, failure row, Done-when clause and one superseding
  acceptance item, and reflows Evidence. `.01`–`.03` and `.05`–`.08` unchanged: bundle-first ordering, `deps_clone_blake3`
  encoding, §32.5 siblings, FD-01…FD-35 lock rows, §41.7 source records, G-SUB-01 no-build controls and close-out
  recheck against live §32.5 and §41.1–§41.7 with 0 dropped archive clauses.
- BD-020 (18 children) [substantive]: D1 Phase C re-check residue (`D1_PROPOSALS_FIX_cod_f3.md` M2): `BD-020.04`
  replaced curly apostrophes (`’`) and expanded the pointer-only §41.5 tag-`0x11` note with the self-contained
  canonical TOML rules, exact golden fixture bytes (including final LF) and failed-parse/unsupported-value failure
  control (one acceptance item). `BD-020.01` and `BD-020.03` explicitly invoked a test generator with no seed, case
  count or failing-seed print; both now state a seeded generator with seed in `inputs`, case count `[U]` and failing
  seed printed (one acceptance item each). `BD-020.15` [wording only] aligned Done when and acceptance with Property
  and metamorphic ("none beyond the pair"). `.02`, `.05`–`.14` and `.16`–`.18` unchanged: active workspaces, direct
  confinement (`resolve.nodes[].deps` + `dep_kinds`), BLAKE3 `--locked` guard, lock-diff classification, all eight arms
  both ways and close-out recheck against live §32.5 and §41.4–§41.6 with 0 dropped archive clauses.
- BD-035 (3 children): unchanged: rechecked all three children against live §13.3, §29.6 IO row, §44.2 row 3, §48.6/
  §48.9 and §56.0 rule 2; row criteria (a)–(e), `J0-network` stoichiometry, empty per-operation `## Determinism class`,
  eight-gate table, D1P-012 conditional `check-substrate`, `cod_v2` M5 literal `bead = BD-035.03`, `cod_f3` M3 clean
  4-item acceptance list and §56.0 JSON-lines logging (`policy` null) stand with no residue.
- BD-039 (6 children): unchanged: rechecked all six children against live §13.3, §32.4 (`cache/raw/<source>/`), §33.2
  (PolyMetriX md5 `833ca70192089b0613b3292394b91c57`, 5,296,460 B, 7,367 records; PubChem NIH-origin T-OPEN with
  depositor fields excluded), §37.5 G-WEDGE-00 row 4 and §53.1 OPEN-DATA-05; RFC 1321 vectors verified, seeded
  properties, planted controls, `kind:receipt` close-out, own child `bead` refs and `policy` null stand with no D1/R2
  residue.
- BD-036 (17 children) [substantive]: six children's property tests quantified over random inputs without naming a
  seeded generator, seed in `inputs`, case count `[U]` or failing-seed print (`BD-036.02` random graphs, `.03` random
  graphs and atom relabelling, `.04` random aromatic graphs upstream of `.09`, `.05` 100 permutations, `.06` random
  stereo graphs and permutations, `.14` shared-prefix 32-byte id pairs); each now specifies a (local, where upstream of
  `.09`) seeded generator, seed in `inputs`, count `[U]` logged and failing-seed print, with one acceptance item
  appended each. `.01`, `.07`–`.13` and `.15`–`.17` unchanged: §13.3/§13.5, §30.1–§30.2, §41.3 FD-20, §46.4 200-atom
  cap and ≤ 1 ms p50 TARGET, §48.6 CG3-01/02/11, §48.9 CGX-04 (X1 §3.8 provenance), CGR-06 planted controls, `policy`
  null and close-out recheck against live plan with 0 dropped archive clauses and no D1/R2 residue.
- BD-130 (14 children): unchanged: rechecked all 14 children against live §16.3, §23.3, §37.3, §37.5 rows 1/2/5, §38.1,
  §38.4, §38.5, §38.8 stages 5–11, §38.9, §40.1, §40.5, §43.4, §54.0 rule 7 and App. E.12 (GF-02b 26.5 °C, GF-11
  473.263 / 450.899 / 774.7, GF-54 629.255 / 336.734 and unrounded four-ledger closure verified); D1 Phase C fixes
  (`D1P-027`/BD-135 in `.13`, `cod_v2b #1` exact recharge code in `.07`/`.02`, `cod_v2b #12` §40.1 months 0–3 in
  `.02`/`.12`, `D1P-019` CGR-05 row in `.05`) and R5 defaults (`cc_d2 Q-08`..`Q-12`, `.08` `B5 §5.3` provenance) stand
  with no residue.
- BD-310 (4 children) [wording only]: `BD-310.02` (R5 / D1P-033 residue) cited `§40.2` (J-B month by month) for the
  month-6 KILL-WEDGE-06 / KILL-VV-01 freeze row, which actually lives in `§40.3` (Tripwires, month 6, matching `§54.10`);
  corrected `§40.2` → `§40.3` in body, failure row and Plan references, dropped drifted `L12579` on RISK-41 (`§52.2`),
  and appended a clarifying acceptance item on item 5's section cite. `.01`, `.03`, `.04` unchanged: all ten `§28A.1`
  lane rows, tranche defaults, `check-schedule` / reserved-path planted checks and close-out recheck against live
  `§28A`–`§28A.2`, `§40.3`, `§52.2` and `§54.10`.
- BD-305 (8 children) [wording only]: `BD-305.07` replaced bare `None.` under `### Property and metamorphic` with
  `None, because ...` (`DECOMPOSE_BRIEF`) and added `§50.1` (`G-SUB-06`) and `§51.1` (`KILL-WEDGE-10`) to Plan
  references (already quoted in its body). `.01`–`.06` and `.08` unchanged: `§31.6` worked foam recipe and route
  verified against live plan (`45.73` pphp pMDI, `[3.57, 4.40]` CO₂, `[0.0933, 0.0938]` capsule fraction), `INV-RUNG-40`
  / `PD-145`, `INV-RUNG-490`, `G-GYM-06` [850], `FCHEM-PROT-EXTRACT-UNDEFINED` [103], `INV-WEDGE-02`/`-03`, `EveryMerge`
  and `§56.0` field sets stand with no D1/R2 residue.
- BD-309 (9 children) [substantive]: `BD-309.01` carried `FCHEM-GYM-NO-PREANALYSIS` [502] and `FCHEM-GYM-STUDY-MIXED`
  [501] in its Failure modes table and E2E `refusal` values without a unit test (R5 had tested only `.05`/`.08`'s
  `[850]` row); added a by-name unit test via BD-154's pre-analysis guard (`§25.7`) with honest control and appended one
  acceptance item. `BD-309.02` and `BD-309.08` [wording only] replaced bare `None.` under `### Property and metamorphic`
  with `None, because ...` (`DECOMPOSE_BRIEF`). `.03`–`.07` and `.09` unchanged: `§20A.6` digest adoption,
  `FCHEM-DATA-SPLIT-CUTS-GROUP`, paired budgets, `FCHEM-GYM-PANEL-INCOMPLETE`, R5 `fchem-gym/CONTRACT.md` conformance
  list and seeded property generators stand with no D1/R2 residue.
- BD-180 (11 children) [substantive]: D1P-061 (`§54.9`) added a 13th ADR-063 module row (A05 model-revision workbench,
  already updated in `BD-175.07` in R5), but `BD-180` still cited a 12-module / 12-row ADR-063 reconciliation; updated
  `BD-180.01`, `BD-180.04` (with one superseding acceptance item on item 3's `12-row` count) and `BD-180.11` to
  13-row/13-module, and added a `Corrections` paragraph at the end of `BD-180` container's `## Decomposition`.
  Verified `D1_PROPOSALS_FIX3_cc_v6.md` H1 (`§54.0` rule 5 no-data output inventory) cleanly intact in `.08` and `.11`,
  and `cc_v4` L2 Shadow rerun wording intact in `.05`. `.02`, `.03`, `.05`–`.10` unchanged: `§37.5` rows 1–8 by branch,
  `G-PORT-100` / `KILL-PORT-100`, crate counts, `§54.4` kills, M3 minting above `BD-675` with forward-child mapping
  and verification arms stand with no residue.
- BD-152 (11 children) [substantive]: `BD-152.01` and `BD-152.08` contradicted live `§56.3` `BD-025` and upstream
  `BD-087.02` on the closed `Kernel` enum count and ratchet file (describing a 7-slot enum without updating
  `fchem-enumeration-ratchet.json`); updated `BD-152.01` to extend `BD-087.02`'s 4-variant `Kernel` enum, registry
  and dispatch table to 6 variants, bump `fchem-enumeration-ratchet.json` `current` 4 → 6 (`ceiling` 7 unchanged,
  `diffusion_cell` reserved as the 7th ceiling slot for M3 and refused `FCHEM-PROT-KERNEL-CLOSED` at M2), added
  `BD-025` to Inputs/Plan refs and `fchem-enumeration-ratchet.json` to Files/Evidence, and appended one superseding
  acceptance item; updated `BD-152.08` to verify both `BD-025` ratchet arms (honest `current = 6 ≤ ceiling = 7`,
  planted enum growth without ratchet edit and `current > 7`, one acceptance item). `BD-152.07` [wording only] added
  `FCHEM-PROT-NOT-EQUILIBRATED` to Done when (already in Step 3, Unit tests, Failure modes and acceptance item 2).
  `.02`–`.06` and `.09`–`.11` unchanged: `isothermal_hold`, `mass_tracking`, `PROT-AGE-01..06`, `PROT-TGA-01`,
  `δ-partition`, non-Fickian refusal, `G-PROT-03`, E2E and close-out recheck against live `§23.2`–`§23.3`, `§29.6`,
  `§50.1` and `§56.3` with 0 dropped archive clauses and no D1/R2 residue.
- BD-153 (12 children) [substantive]: five children's random-input property tests lacked a seeded generator, seed in
  `inputs`, case count `[U]` and failing-seed print (`BD-153.02` random reaction trajectories, `.05` random `A_f + B_g`
  stoichiometries and `p < p_c`, `.06` random closed-volume recipes/seeds, `.08` random pause steps, `.09` random
  seeds across partition counts); each now specifies all four with one acceptance item appended. `BD-153.05`–`.10`
  also added `crates/fchem-rung-network/CONTRACT.md` (`## Conformance tests`) to `## Files` matching R5's own
  conformance-list steps (`.07` and `.10` [wording only]). `.01`, `.03`, `.04`, `.11` and `.12` unchanged: Macosko–Miller
  benchmark, `CG0-02`, `CG3-09`, `CG4-02`, `CG5-04`/`CG5-05` OC envelopes, `G-RUNG-03`, `BD-116` comparison and
  close-out recheck against live `§18.4`, `§48.4`–`§48.8` and `§50.2` with 0 dropped archive clauses.
- BD-154 (9 children) [substantive]: added missing sibling edge `BD-154.05` → `BD-154.06` (`fc-bd-154-wqel.5` → `.6`),
  updating `BD-154` container's Decomposition row `.05` and `.05` Inputs (`.05` consumes `.06`'s one-repair policy).
  `BD-154.02`, `.04` and `.06` added seeded generators, seed in `inputs`, case counts `[U]` (keeping `100` on `.02` per
  `§50.2` `G-GYM-04`) and failing-seed prints (one acceptance item each). `BD-154.07` added `G-GYM-12` `GateKind`
  (`INV-VV-80`, `§48.2`; `[U]` default `DeterministicInvariant`), read-back unit test, `BD-505`/`BD-022` Inputs/Plan
  refs and `fchem-arena/CONTRACT.md` in Files (one acceptance item). `.01`, `.03`, `.08` and `.09` unchanged: `NULL-2`,
  `NULL-R` (`DR-X2-08`), `FCHEM-GYM-STUDY-MIXED`, `FCHEM-GYM-NO-PREANALYSIS` and close-out recheck against live `§25.5`,
  `§25.7`, `§29.6` and `§50.2` with 0 dropped archive clauses.
- BD-501 (10 children) [substantive]: `BD-501.01` fixed `## Inputs` citing non-ancestor `BD-153` for `fs-rand` →
  ancestor `BD-007` (`§41.4`, `§44.2` row 25) and stated `§25.7` `ExperimentalUnitHierarchy`, `ContrastAnalysis`,
  `AllocationPlan` and `DesignKind` (5 variants) verbatim (one acceptance item). `BD-501.02`, `.03`, `.04`, `.07` and
  `.08` added seeded generators, seed in `inputs`, case counts `[U]` and failing-seed prints (one acceptance item each).
  `BD-501.03`, `.04`, `.05`, `.06` and `.08` added `fchem-gym/CONTRACT.md` to `## Files` (`.05` and `.06` [wording
  only]). `.09` and `.10` unchanged: `G-GYM-80` (already has `GateKind` + `CGR-80` OC envelopes) and close-out recheck
  against live `§25.7`, `§35.1` and `§50.2` with 0 dropped archive clauses.
- BD-460 (7 children) [substantive]: `BD-460.05` added `G-CLM-74` `GateKind` (`INV-VV-80`, `§48.2`; `[U]` default
  `DeterministicInvariant`), explicit `fchem-arena/CONTRACT.md` `## Conformance tests` entry (`PD-178`, unlabelled
  robustness, nested-set mutant) with `xtask check-contracts` read-back and diff in Evidence (one acceptance item).
  `BD-460.04` fixed nonexistent `App. M` → `App. K` in Files/Plan refs and added failing-case seed/set/margin print on
  its seeded label property. `BD-460.03` [wording only] added `fchem-arena/CONTRACT.md` to `## Files`. `.01`, `.02`,
  `.06` and `.07` unchanged: `AmbiguitySet`, `AssumedAmbiguity`, tipping point `0⁺`, `PD-178` and close-out recheck
  against live `§11.3`, `§48.2` and `§50.2` with 0 dropped archive clauses.
- BD-155 (7 children) [substantive]: `BD-155.03` added a seeded generator, seed in `inputs`, case count `[U]` and
  failing-seed print to its random effect/bound property (one acceptance item). `BD-155.04` added `G-RUNG-13` `GateKind`
  (`INV-VV-80`, `§48.2`; `[U]` default `EmpiricalValidation`) with a read-back unit test and `BD-505` Inputs/Plan refs
  (one acceptance item). `.01`, `.02`, `.05`, `.06` and `.07` unchanged: `D-004` scoped `UtilityComparison`, disjoint
  pairs (`≥ 5` untied units), `KILL-RUNG-01` rule-7 disposition and close-out recheck against live `§12.5`, `§15.4`,
  `§50.2`, `§51.1` and `§54.0` rule 7 with 0 dropped archive clauses.
- BD-156 (8 children) [substantive]: `BD-156.01` expanded Design steps 1–2 with verbatim `§27.3` `PredictionBody`,
  `PredictionSeal`, `AcquisitionMode` and `AcquisitionCommitment` payloads, four selected estimands and three
  non-circular BLAKE3 steps. `BD-156.04` fixed nonexistent `App. M` → `App. K` in Purpose/Plan refs. `BD-156.01`,
  `.03`, `.04`, `.05` and `.06` added seeded generators, seed in `inputs`, case counts `[U]` and failing-seed prints
  (one acceptance item each). `BD-156.02`, `.03`, `.04` and `.06` added `CONTRACT.md` to `## Files` (`.02` [wording
  only]). `BD-156.06` added `G-GYM-06` `GateKind` (`INV-VV-80`, `§48.2`; `[U]` default `DeterministicInvariant`) and
  read-back test. `.07` and `.08` unchanged: `FCHEM-GYM-PRESEAL-INGEST` [850], unwitnessed ceiling and close-out recheck
  against live `§27.3`, `§29.6`, `§48.2` and `§50.2` with 0 dropped archive clauses.
- BD-157 (8 children) [substantive]: `BD-157.04` corrected an inverted `§7.2` A1 vs A2 clause mapping for
  `BlindedArchive` under top-level `FCHEM-GYM-PRESEAL-INGEST` [850] (A1 `FCHEM-CLM-SEAL-AFTER-ACQUISITION` covers
  pre-seal prospective acquisition/late ingest and pre-seal `BlindedArchive` access/release; A2 `FCHEM-CLM-NONCE-PRESEAL`
  covers pre-seal/mismatched prospective nonces and altered archive cohort or raw digest mismatch vs custodian
  precommitment; one clarifying acceptance item). `BD-157.01`, `.02` and `.03` added seeded generators, seed in
  `inputs`, case counts `[U]` and failing-seed prints (one acceptance item each). Confirmed `R2_PROPOSALS_FIX3_cod_v4.md`
  clean on `.06`. `.05`–`.08` unchanged: `G-GYM-09` full both-arms run, `ED-16` DUR4 enrollment/ascertainment guard and
  close-out recheck against live `§7.2`, `§9.6`, `§27.3`, `§29.6` and `§50.2` with 0 dropped archive clauses.
- BD-458 (8 children) [substantive]: added missing sibling edge `BD-458.05` → `BD-458.04` (`fc-bd-458-bmgs.5` → `.4`,
  applies `.04`'s actor-collapse rule), updating `BD-458` container's Decomposition row `.05` and `.05` Inputs, and
  documented `.05`'s `§44.2` crate-layering fail-closed default (carry opaque `WeightFamilyId` and collapse rule in
  `fchem-packs`/`fchem-vv` without adding any upward dependency on L5 `fchem-gym`). `BD-458.06` added `GateId::GGym70`
  `GateKind` (`INV-VV-80`, `§48.2`; `[U]` default `DeterministicInvariant`), `fchem-gym/CONTRACT.md` `## Conformance tests`
  entry (`PD-179`, four planted arms, test name), `xtask check-contracts` read-back test, diff in Evidence and
  `BD-505`/`BD-022` Inputs/Plan refs (one acceptance item). `BD-458.01` [wording only] marked plan-unnamed sketch
  identifiers `[U]`; `.02` and `.04` [wording only] added `fchem-gym/CONTRACT.md` to Files and Evidence matching their
  CG5-01 steps. `.03`, `.07` and `.08` unchanged: `§27.1`/`§27.3` exposure classes, `§47.3` cooperative-attribution
  quote, seeded properties and close-out recheck with 0 dropped archive clauses.
- BD-459 (8 children) [substantive]: `BD-459.01`, `.02` and `.03` added seeded generators, seed in `inputs`, case
  counts `[U]` and failing-seed prints (`.01` also marked non-plan sketch identifiers `[U]`; `.02`/`.03` added
  `CONTRACT.md` to Files; `.03` made risk/utility exhaustive over all four pairs with seeded record payloads; one
  acceptance item each). `BD-459.06` added `G-CLM-72` `GateKind` (`INV-VV-80`, `§48.2`; `[U]` default
  `DeterministicInvariant`) with a read-back unit test, `BD-505`/`BD-022` Inputs/Plan refs and both `CONTRACT.md` files
  in Files (one acceptance item). `.04`, `.05`, `.07` and `.08` unchanged: `NL-70` arm, `FCHEM-CLM-ENDPOINT-SCOPE`,
  `FCHEM-CLM-VERIFIER-DENY`, `FCHEM-CLM-POLICY-MISMATCH` and close-out recheck against live `§6.7`, `§6.9` and `§50.2`.
- BD-158 (8 children) [substantive]: `BD-158.05` corrected R5's inaccurate `§10.3` attribution against live `§10.3` (all
  nine core `CalibrationAssessment` fields and all three parameterized status variants are plan-fixed), aligned
  `InsufficientlyInformative` field `n_clusters` → `n` (independent cluster count per `INV-DATA-01`), and added
  `fchem-vv/CONTRACT.md` to Files (one clarifying acceptance item). `BD-158.02` added seeded generator, seed in
  `inputs`, case count `[U]` and failing-seed print to propriety-over-random-truths (one acceptance item). `BD-158.06`
  added `G-DATA-04` `GateKind` (`INV-VV-80`, `§48.2`; `[U]` default `DeterministicInvariant`) with read-back test,
  `fchem-vv/CONTRACT.md` in Files, `xtask check-contracts` read-back, diff in Evidence and `BD-505`/`BD-022` refs (one
  acceptance item). `BD-158.03` [wording only] added `fchem-vv/CONTRACT.md` to Files; `.04` [wording only] fixed
  nonexistent `App. M` → `App. K` and `INV-CLM-09` cite `§10.6` → `§6.9`. `.01`, `.07` and `.08` unchanged.
- BD-500 (8 children) [substantive]: `BD-500.01`, `.03` and `.04` added seeded generators, seed in `inputs`, case
  counts `[U]` and failing-seed prints to their random-input property tests (newtype domain, e-BH wrapper equivalence
  and Bonferroni ⊆ Holm ⊆ e-BH subset chain; one acceptance item each). `.02`, `.05`–`.08` unchanged: `G-CLM-80`
  (`GateKind` + `CONTRACT.md` conformance + `PD-182` already complete from R5), `§10.5` numbers and close-out recheck.
- BD-166 (6 children): unchanged: rechecked all six children against live `§9.8`, `§27.1`, `§30.9`, `§33.6`–`§33.7`,
  `§34.3`–`§34.7`, `§36.8`, `§39.3`, `§47.3`, `§48.10`, `§51.0`–`§51.1`, `§53.1`–`§53.2`, `§54.0` rule 7 and `§54.13`;
  licence-firewall/rights-purpose/T-FACTS arms, `OPEN-DATA-750`/`KILL-DATA-02`, `G-DATA-14`/`-91`/`-98`/`-99`,
  `OPEN-OWN-06`/`-10` defaults, live `§47.3` exact attribution quotes, `KILL-DUR-01` rule-7 three-field disposition,
  `§51.0` zero-eligible audit default and `§56.0` logs stand with no D1/R2 residue.

- BD-456 (9 children) [substantive]: `BD-456.01` expanded Design steps 1–3 with verbatim `§10.1` `PredictiveRepr`,
  `ScoringTarget`, `MissingnessContract` and five-tuple definitions (marking non-plan helper types `[U]`), named
  registration-time `§29.6` refusal codes (`FCHEM-GYM-SCORE-REPRESENTATION`, `FCHEM-GYM-SCORING-TARGET`,
  `FCHEM-GYM-CENSORED-SCOPE`) in unit tests, failure rows and Plan refs, and stated the `§44.2` crate-layering
  fail-closed default (`[U]`: place shared `ScoringTarget` schema in L1 `fchem-claim` or canonical DTO mirror with zero
  `fchem-gym` ↔ `fchem-vv` edge; plan change proposed). `BD-456.03` added seeded generators, seeds in `inputs`, case
  counts `[U]` and failing-seed prints to representation-guard and log-score propriety properties (one acceptance item).
  `BD-456.07` added `G-DATA-70`/`G-DATA-04` `GateKind` read-back from `BD-505`'s register (`INV-VV-80`, `§48.2`; never
  re-declared here), `xtask check-contracts` read-back on both `fchem-vv/CONTRACT.md` and `fchem-gym/CONTRACT.md`, and
  `BD-505`/`BD-022` refs (one acceptance item). `BD-456.02` and `.05` [wording only] added `fchem-vv/CONTRACT.md` to
  Files matching their CG5-01 steps. `.04`, `.06`, `.08` and `.09` unchanged.
- BD-159 (11 children) [substantive]: five children's random-stream / permutation property tests lacked seeded
  generators, seeds in `inputs`, case counts `[U]` and failing-seed prints (`BD-159.02` random streams for
  `INV-CLM-10`, `.03` random alarm sequences, `.04` reveal-order permutations, `.06` within-subgroup permutations, `.11`
  random streams and within-segment query permutations); each now specifies all four with one acceptance item appended.
  `.02` also corrected `INV-CLM-10`'s section cite `§10.6` → `§6.9`, `.04` added `fchem-vv/CONTRACT.md` to Files, and
  `.01` [wording only] fixed `INV-CLM-81`'s section cite `§10.6` → `§11.4`. `.05`, `.07`–`.10` unchanged.
- BD-160 (9 children) [substantive]: `BD-160.02`, `.03`, `.04` and `.05` added seeded generators, seeds in `inputs`,
  case/schedule counts `[U]` and failing-seed prints to their random-input/interleaving properties (one acceptance item
  each). `BD-160.04` (substantive) and `.07` [wording only] also applied `D1-FIX2` parity, widening unit tests, failure
  rows, Done when and the `G-GYM-07` sensitivity arm to cover both deterministic sealed grids and batteries without a
  justified sampling law (`FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL`, `§27.2`, `§29.6`). `BD-160.01` [wording only] closed
  an unmatched parenthesis in E2E logging. `.06`, `.08` and `.09` unchanged.
- BD-161 (9 children) [substantive]: `BD-161.04` and `.06` added seeded generators, seeds in `inputs`, case/direction
  counts `[U]` and failing-seed prints to their `CGX-07` wire-reply and `CG1-06` directional-gradient properties (one
  acceptance item each). `BD-161.07` added `G-VV-CG1-06` and `G-VV-CGX-05` `GateKind` read-back from `BD-505`'s
  register (`INV-VV-80`, `§48.2`; never re-declared here) and `BD-505`/`BD-022` refs (one acceptance item). `BD-161.02`
  [wording only] added `xtask check-contracts` read-back for `fchem-fsim-worker/CONTRACT.md`. `.01`, `.03`, `.05`, `.08`
  and `.09` unchanged.
- BD-503 (8 children) [substantive]: `BD-503.02`, `.03`, `.04` and `.05` added seeded generators, seeds in `inputs`,
  case/world counts `[U]` (and DP-vs-brute-force tolerance `[U]` on `.04`) and failing-seed prints to their random
  action/campaign/small-world/batch properties and marked non-plan sketch identifiers `[U]` (one acceptance item each).
  `BD-503.03` clarified `CompleteCharacterization` early-vs-terminal STOP unit tests (`§6.0` rule 6, `§26.5`).
  `BD-503.04` added Design step 5, Files and Evidence diff for declaring `ExactLookaheadPolicy`'s size cap in
  `fchem-gym/CONTRACT.md` (consumed by `.06`). `.01`, `.06`–`.08` unchanged.
- BD-162 (9 children) [substantive]: `BD-162.02`, `.03`, `.04` and `.06` aligned their random-input property tests
  with live `§56.0` rule 3 (`beads PRP`: seeded PRNG generator, seed in `inputs`, case count `[U]` logged, failing-seed
  print; one acceptance item each). `BD-162.04` added `§54.0` rule 7's scope and three separate status fields
  (`test_disposition`, `scientific_conclusion`, `portfolio_action` with `§51.1`'s fixed-purchase-ladder fallback as
  policy until a decision policy is registered, plus planted validation checks) to the `KILL-GYM-02` writer. `BD-162.07`
  added `G-GYM-08` `GateKind` read-back from `BD-505`'s register (`INV-VV-80`, `§48.2`; never re-declared here),
  `§54.0` rule-7 three-field records, `fchem-gym/CONTRACT.md` `## Conformance tests` arm names, `check-contracts` diff
  in Evidence and `BD-505`/`BD-022` refs (one acceptance item). `.01`, `.05`, `.08` and `.09` unchanged.
- BD-506 (8 children) [substantive]: `BD-506.01` documented the `§44.2` crate-layering fail-closed default for
  `ForwardMeasurementOperator` (`L3 fchem-durability` and `L4 fchem-arena` have no edge in either direction under
  `check-layers`; `[U]` default places shared operator/`SpecimenRegion` schema in common L1 `fchem-claim` or
  `fchem-specimen` or maps data-only cards at L5 `fchem-gym`; plan change proposed). `BD-506.01`–`.05` aligned all
  five random/generated property tests with live `§56.0` rule 3 (seeded PRNG generator, seed in `inputs`, case count
  `[U]` logged, failing-seed print; one acceptance item each). `BD-506.06` added `G-GYM-82` `GateKind` read-back from
  `BD-505`'s register (`INV-VV-80`, `§48.2`; never re-declared here), `## Conformance tests` arm names, `CONTRACT.md`
  diffs in Evidence and `BD-505`/`BD-022` refs (one acceptance item). `BD-506.07` fixed stale pre-D1 `"§37.2 has no
  J-B-05 directory yet"` and erroneous `BD-153` reference against live `§37.2` (`data/journeys/j-b-05/`, owned
  downstream by `BD-172`; one superseding acceptance item). `.08` unchanged.
- BD-163 (6 children) [substantive]: `BD-163.02` aligned its decoy-menu property test with live `§56.0` rule 3 (seeded
  PRNG generator, seed in `inputs`, case count `[U]` logged, failing-seed print; one acceptance item). `BD-163.04`
  aligned `G-GYM-05`'s `GateKind` step with live `§48.2` (reads `BD-505`'s declaration and never re-declares it), added
  `fchem-gym/CONTRACT.md` `## Conformance tests` entry + `xtask check-contracts` read-back + diff in Evidence, and
  fixed Done when (`policy` → `selector`; one clarifying acceptance item). `BD-163.01` [wording only] added `BD-506.01`
  to Plan refs matching R5's Inputs/dep edge. `.03`, `.05` and `.06` unchanged.
- BD-164 (7 children) [substantive]: `BD-164.01` replaced the erroneous `[U]` no-code default for an unsealed battery
  run with canonical `FCHEM-GYM-NO-ALLOCATION-PLAN` (`§25.7`, `INV-GYM-80`, `§29.6` GYM row) across Design, Unit, E2E
  `refusal`, Failure modes and Plan refs (one superseding acceptance item). `BD-164.01`–`.04` aligned their random
  row-splitting, refusal-fraction, `INV-GYM-04` and `L9` properties with live `§56.0` rule 3 (seeded PRNG generator,
  seed in `inputs`, case count `[U]` logged, failing-seed print; one acceptance item each). `BD-164.04` also widened
  the sensitivity-receipt guard and unit test to cover batteries without a justified sampling law (`§27.2`, `§29.6`)
  and cleaned R5's E2E `refusal` splice. `BD-164.05` added `GateId::GGym10` `GateKind` read-back from `BD-505`'s
  register (`INV-VV-80`, `§48.2`; never re-declared here), `fchem-gym/CONTRACT.md` `## Conformance tests` entry +
  `check-contracts` read-back + diff in Evidence and `BD-505`/`BD-022` refs (one acceptance item). `.06` and `.07`
  unchanged.
- BD-457 (8 children) [substantive]: `BD-457.01`, `.02`, `.03` and `.05` aligned their random design/lab/Kish/
  planted-hierarchy properties with live `§56.0` rule 3 (`beads PRP`: seeded PRNG generator, seed in `inputs`, case
  count `[U]` logged, failing-seed print; one acceptance item each). `BD-457.06` added `GateId::GData71` `GateKind`
  read-back from `BD-505`'s register (`INV-VV-80`, `§48.2`; never re-declared here), `fchem-vv/CONTRACT.md`
  `## Conformance tests` arm test names, `check-contracts` output in Evidence and `BD-505`/`BD-022` refs (one
  acceptance item). `.04`, `.07` and `.08` unchanged.
- BD-165 (10 children) [substantive]: `BD-165.06` named canonical `FCHEM-DATA-ROLE-DESTINATION` (`§29.6`, `§32.7`
  item 4, `§36.8`, `NL-10`) for computed/Shadow cards offered to `data/chemdb` or `data/chemdb/models/` with a by-name
  negative placement unit test (one acceptance item). `BD-165.07` added by-name `FCHEM-DATA-AXES-MISSING` (`PD-549`,
  `§50.1`) assertions, `G-DATA-13` `GateKind` read-back from `BD-505` (`INV-VV-80`, `§48.2`; never re-declared here),
  `check-contracts` output in Done when/Evidence and `BD-505`/`BD-022` refs (one acceptance item). `BD-165.08` aligned
  its WLF re-referencing property with live `§56.0` rule 3, added `G-VV-CG3-05` `GateKind` read-back from `BD-505`,
  `check-contracts` output in Done when/Evidence and `BD-505`/`BD-022` refs (one acceptance item). `BD-165.09` [wording
  only] added `crates_exercised` to E2E body matching acceptance item 2. `.01`–`.05` and `.10` unchanged.
- BD-167 (9 children) [substantive]: `BD-167.06` (`G-DATA-10`) and `BD-167.07` (`G-DATA-11`) added `GateKind` read-back
  from `BD-505`'s register (`INV-VV-80`, `§48.2`; never re-declared here), Done-when sync for `CONTRACT.md`
  `check-contracts` (and `.06`'s `BD-152` mass-tracking deferral), and `BD-505`/`BD-022` refs (one acceptance item
  each). `.01`–`.05`, `.08` and `.09` unchanged.
- BD-168 (12 children) [substantive]: `BD-168.02` added `§42.7`'s planted unamended-toolchain arm (`nightly-2026-08-31`
  without an ADR-013 amendment fails `G-SUB-02`), `G-SUB-02` `GateKind` read-back from `BD-505` (`INV-VV-80`, `§48.2`;
  never re-declared here), `adapters/mcp/CONTRACT.md` `## Conformance tests` entry + `check-contracts` read-back + diff
  in Evidence and `BD-505`/`BD-022` refs (one acceptance item). `BD-168.04` and `.08` resolved non-ancestor M2/M3 verbs
  (`predict.seal`/`predict.list` `BD-156`, `AllocationPlan` `BD-501`, `eval.knobflip` M3 A02) against `BD-108`'s
  "never stubbed" rule (`[U]` fail-closed default: generate tools and run the 200-request corpus strictly on non-admin
  verbs landed at `BD-168`'s revision, expanding when M2 beads close / at `BD-177` and `BD-180`; plan edge/scope
  proposed; `.08` also cited exact `§37.2` path `data/journeys/j-b-02-coating-refusal/`; one clarifying/superseding
  acceptance item each). `BD-168.06` fixed the `OPEN-OWN-02` contradiction (owner-CLI `campaign.open` passes principal
  auth and still refuses `FCHEM-SUB-CAMPAIGN-UNAPPROVED` per `§46.8`/`BD-608`) and non-ancestor `BD-151`
  `ingest.observation` handling via `BD-608`'s `ingest:admin`-class fixture without stubbing (one superseding
  acceptance item). `BD-168.07` added `G-SUB-106` `GateKind` read-back from `BD-505`, `adapters/mcp/CONTRACT.md`
  `## Conformance tests` entry + `check-contracts` read-back + diff in Evidence and `BD-505`/`BD-022`/`BD-168.01` refs
  (one acceptance item). `BD-168.01`, `.09` and `.11` [wording only] synced conformance-entry owners, live `§48.2`
  `GateKind` read-back wording + Evidence diff, and `j-b-02-coating-refusal/` + `crates_exercised`. `.03`, `.05`, `.10`
  and `.12` unchanged.
- BD-403 (12 children) [substantive]: `BD-403.02` and `.07` updated against live `§39.2` (`beads PRP`: six reservoirs
  including `counterface`, `MigrantTransition::SurfaceMigration` for bulk-to-surface bloom and
  `MigrantTransition::CounterfaceTransfer` for counterface removals; `.02` superseded item 4's bloom/counterface `[U]`
  defaults; `.07` aligned its random rub/wipe/rest property with live `§56.0` rule 3 — seeded PRNG generator, default
  1,000 sequences of length 1–32 `[U]`, seed in `inputs`, failing-seed print; one acceptance item each). `BD-403.08`
  added `G-DUR-61` `GateKind` read-back from `BD-505`'s register (`INV-VV-80`, `§48.2`; never re-declared here),
  by-name refusal assertions (`FCHEM-DUR-SURFACE-MASS-UNCLOSED`, `FCHEM-GYM-TACK-BY-FRICTION`, `FCHEM-PROT-OUT-OF-BOX`),
  explicit `fchem-durability/CONTRACT.md` in Files and `BD-505`/`BD-022` refs (one acceptance item). `BD-403.11` fixed
  stale pre-D1 `"§37.2 lists no J-B-05 directory"` against live `§37.2` (`data/journeys/j-b-05/`, `BD-172`; one
  superseding acceptance item). `BD-403.03` and `.10` [wording only] cited live `§29.6` (`fchem-durability`
  `-TACK-BY-FRICTION`) and live `§56.7` item 5's re-open trigger. `.01`, `.04`–`.06`, `.09` and `.12` unchanged.
- BD-404 (12 children) [substantive]: `BD-404.01` added `fchem-specimen/CONTRACT.md` to Files, `xtask check-contracts`
  read-back test (recorded `[U]` inequality + `CG5-01` row) and `BD-022`/`CG5-01` refs (one acceptance item).
  `BD-404.02` and `.09` added live `§9.3.1` (`beads D1`) measured-family-data-only admission (never synthetic alone) and
  by-name `FCHEM-PROT-NO-PHYSICS` refusal naming the missing card on coupling-requiring readouts without an admitted
  card (one acceptance item each). `BD-404.07` aligned its random-history property with live `§56.0` rule 3 (seeded PRNG
  generator, default 1,000 histories of length 1–32 `[U]`, seed in `inputs`, failing-seed print; one acceptance item).
  `BD-404.08` added `G-DUR-60` `GateKind` read-back from `BD-505` (`INV-VV-80`, `§48.2`; never re-declared here),
  by-name refusal assertions (`FCHEM-DUR-STRUCTURAL-STATE-UNKNOWN`, `FCHEM-DUR-AGING-UNSEPARATED`), `§50.2` on-fail
  quote, both `CONTRACT.md` paths in Files and `BD-505`/`BD-022` refs (one acceptance item). `BD-404.10` and `.12`
  superseded stale R4 acceptance items to match live `§47.3` cooperative attribution (`.10` also added `D1P-039` `§54.9`
  M4 exit assembler rule and live `§56.7` item 5 re-open trigger). `BD-404.11` fixed stale pre-D1 `§37.2` J-B-05 claim
  (`data/journeys/j-b-05/`, `BD-172`; one superseding acceptance item). `.03`–`.06` unchanged.
- BD-172 (13 children) [substantive]: added missing sibling edges `BD-172.06` → `BD-172.04` and `BD-172.06` →
  `BD-172.05` (`fc-bd-172-ecl2.6` → `.4`, `.5`), updating `BD-172` container's Decomposition row `.06` and `.06`
  Inputs/Plan refs (`BD-172.06`'s J-B-05 discrimination step consumes `.04` surface and `.05` structural stages in
  ordinary and shelved-input forms). `BD-172.05` distinguished `FCHEM-PROT-NO-PHYSICS` (coupling-requiring readout
  without an admitted card under shelved `BD-404`, live `§9.3.1`) from `FCHEM-DUR-STRUCTURAL-STATE-UNKNOWN` (`Unknown`
  slot) across Design, Unit, Failure modes and E2E (one acceptance item). `BD-172.11` [wording only] aligned
  `crates_exercised` with sibling `BD-172.10`. `.01`–`.04`, `.07`–`.10`, `.12` and `.13` unchanged.
- BD-173 (9 children) [substantive]: `BD-173.02` added `fchem-fsim-worker/CONTRACT.md` to Files, `xtask check-contracts`
  read-back test (both `CG5-01` `## Determinism class` rows), diff + `check-contracts` output in Evidence and
  `BD-022`/`CG5-01` refs (one acceptance item). `BD-173.04` [wording only] named its seeded PRNG generator `[U]` in
  Design step 1 and Property (`§56.0` rule 3). `.01`, `.03`, `.05`–`.09` unchanged.
- BD-188 (10 children) [substantive]: `BD-188.04` and `.06` aligned their random-configuration and rigid-motion
  property tests with live `§56.0` rule 3 (seeded PRNG generator `[U]`, default 64 configurations `[U]`, seed & count in
  E2E `inputs`, failing-seed print; one acceptance item each). `BD-188.05` corrected a factual error in Purpose
  (`CG5-04` opens on M2 kinetic MC `fchem-rung-network`, not M2 `fchem-rung-md`; `fchem-rung-md` opens at M3,
  `§48.8`/`§48.14`). `.01`–`.03` and `.07`–`.10` unchanged.
- BD-189 (10 children) [wording only]: cleared `R2_PROPOSALS_FIX3_cod_v4.md` body-wording residue in `BD-189.01`
  (Design step 2 and Unit bullet 2: `distinct` → `uncovered`) and `BD-189.02` (Unit bullets 2–3: `outside that passing
  control's coverage` / `uncovered frozen tuple`) so both bodies match their already-fixed acceptance items. `.03`–`.10`
  unchanged: freeze manifest, host class, wall-clock bounds, `CG5-01` and close-out recheck against live `§17.6`–`§17.7`
  and `§46.6`.
- BD-174 (11 children) [substantive]: `BD-174.01` aligned its band-partition property with live `§56.0` rule 3 (seeded
  PRNG generator `[U]`, default 4,096 sampled `x` values plus `{0, 0.10, 0.21} ± eps` crossed with all 8 boolean flag
  triples `[U]`, seed in `inputs`, failing-seed print; one acceptance item). `BD-174.02` added `G-RUNG-15` `GateKind`
  read-back from `BD-505`'s register (`INV-VV-80`, `§48.2`; never re-declared here) and `BD-505` refs (one acceptance
  item). `.03`–`.11` unchanged.
- BD-175 (10 children) [substantive]: `BD-175.01` aligned its 13-module-row permutation property with live `§56.0`
  rule 3 (exhaustive 24 lane-row permutations; seeded PRNG generator `[U]`, default 256 module-row permutations `[U]`,
  seed in `inputs`, failing-seed print; one acceptance item). `BD-175.07` aligned row 13's kill date with live `§54.9`
  (`KILL-GYM-494 (month 30)`), quoted live `§54.10` (`beads PRP`, preserving completed measured arms before the M4 exit),
  and resolved the `[U]` cap-manifest owner to `BD-139`'s OPEN-OWN-08 cap branch manifest (`§56.7` item 5, `§56.4`
  `BD-139`; one superseding acceptance item; note child title still reads `twelve-module`, lead-owned). `BD-175.08`
  (`G-RUNG-11`) and `.09` (`G-PORT-101`) added `GateKind` read-back from `BD-505` (`INV-VV-80`, `§48.2`; never
  re-declared here) and `BD-505` refs (one acceptance item each). `BD-175.05` [wording only] clarified parallel sibling
  `BD-175.02` in Inputs. `.02`–`.04`, `.06` and `.10` unchanged.
- BD-176 (10 children) [substantive]: `BD-176.05` aligned its cumulative-charging (`INV-GYM-18`) property with live
  `§56.0` rule 3 (seeded PRNG generator `[U]`, default 1,000 mixes `[U]`, seed in `inputs`, failing-seed print) and
  added `GateKind` read-back from `BD-505`'s register (`INV-VV-80`, `§48.2`; never re-declared here; one acceptance
  item). `BD-176.07` [wording only] clarified E2E `inputs` carries the declaration digest and declared seeds.
  `.01`–`.04`, `.06` and `.08`–`.10` unchanged.
- BD-301 (3 children): unchanged: rechecked all three children against live `§20A.3`, `§20A.5`, `§20A.7`, `§53.0`
  rules 1–5, `§53.2` (`OPEN-OWN-40`, `OPEN-OWN-14`), `§56.0` rule 6 and Appendix F (`UA-40`, `UA-41` verbatim rows);
  ADR-vs-default silence-honesty check, Appendix F source-fidelity and `FCHEM-RUNG-PROCESS-SPATIAL` tests, non-blocking
  `BD-302` graph check, `FCHEM-RUNG-PROCESS-RATE-FORM` check and `policy` null stand with no D1/R2 residue.
- BD-400 (13 children) [substantive]: `BD-400.04` added `xtask check-contracts` read-back test and `CONTRACT.md` diff in
  Evidence (one acceptance item). `BD-400.07` added the two missing S20 unit tests matching its Failure modes rows (one
  acceptance item). `BD-400.09` added `G-RUNG-61` `GateKind` read-back from `BD-505`'s register (`INV-VV-80`, `§48.2`;
  never re-declared here), `fchem-rung-meso/CONTRACT.md` `## Conformance tests` entry + `xtask check-contracts`
  read-back + diff in Evidence and `BD-505`/`BD-022` refs (one acceptance item). `BD-400.12` named the shelved-form
  refusal codes in its body and aligned `§37.2` with live `j-a-02/` (`BD-169, BD-400`; one acceptance item).
  `BD-400.01`–`.03`, `.10` and `.11` [wording only] dropped drifted line numbers and aligned re-open triggers with live
  `§56.7` item 5. `.05`, `.06`, `.08` and `.13` unchanged.
- BD-169 (11 children) [substantive]: `BD-169.01` aligned `§37.2` `j-a-02/` with live plan `(BD-169, BD-400)`, dropping
  the resolved `BD-170` slip note (one clarifying acceptance item). `BD-169.08` fixed receipt-freshness wording against
  `INV-WEDGE-04` and `§49.3` rule 2 (one acceptance item). `BD-169.03`–`.05` and `.07` [wording only] aligned Failure
  modes rows and stage wording. `.02`, `.06`, `.09`–`.11` unchanged.
- BD-170 (11 children) [substantive]: `BD-170.05` added the missing `FCHEM-WK-NOT-ADMITTED` unit test and Failure modes
  row (one acceptance item). `BD-170.08` fixed receipt-freshness wording against `INV-WEDGE-04` and `§49.3` rule 2 (one
  acceptance item). `BD-170.01`, `.03` and `.07` [wording only] corrected `G-RUNG-04`'s section cite (`§16.3` →
  `§16.6`/`§50.2`) and stage wording. `.02`, `.04`, `.06`, `.09`–`.11` unchanged.
- BD-171 (11 children) [substantive]: `BD-171.02` aligned its permutation property with live `§56.0` rule 3 (seeded PRNG
  generator, concrete `[U]` count, seed in `inputs`, failing-seed print; one acceptance item). `BD-171.04` restored the
  missing `BD-145` / `fchem-rung-meso` `G′` covariate in its body (one acceptance item). `BD-171.08` fixed receipt
  freshness against `INV-WEDGE-04` / `§49.3` rule 2 and named `BD-103.04` (one acceptance item). `BD-171.10` aligned
  its D-003 freeze step and eliminated a descendant-wait deadlock against `BD-177` (one acceptance item). `BD-171.01`,
  `.03`, `.06` and `.07` [wording only] aligned live `§54.0` rule 7 (`Continue`) and stage wording. `.05`, `.09` and
  `.11` unchanged.
- BD-353 (11 children) [substantive]: `BD-353.01` updated `MobileSpeciesInventory` against live `§16.4` and `§39.2`
  (`beads PRP`: six reservoirs adding `Counterface`/`counterface`) and aligned its property with live `§56.0` rule 3
  (one superseding acceptance item). `BD-353.02` and `.03` aligned their random-input properties with live `§56.0` rule
  3 (seeded PRNG generators, concrete `[U]` counts, seeds in `inputs`, failing-seed prints; one acceptance item each).
  `BD-353.09` added `G-RUNG-51`/`G-RUNG-52` `GateKind` read-back from `BD-505`'s register (`INV-VV-80`, `§48.2`; never
  re-declared here), added `counterface` in its closure row and added `BD-505`/`BD-022` refs (one acceptance item).
  `BD-353.10` updated the stale pre-D1 `§37.2` J-B-05 note to live `data/journeys/j-b-05/` (`BD-172`; one superseding
  acceptance item). `.04`–`.08` and `.11` unchanged.
- BD-190 (9 children) [substantive]: `BD-190.01` aligned its property with live `§56.0` rule 3 (seeded PRNG generator,
  concrete `[U]` count, seed in `inputs`, failing-seed print; one acceptance item). `BD-190.05` added `G-VV-CG1-01`
  `GateKind` read-back from `BD-505`'s register (`INV-VV-80`, `§48.2`; never re-declared here) and `BD-505` refs (one
  acceptance item). `BD-190.08` updated the stale pre-D1 `§37.2` J-B-05 note to live `data/journeys/j-b-05/` (`BD-172`;
  one superseding acceptance item). `.02`–`.04`, `.06`, `.07` and `.09` unchanged.
- BD-191 (11 children) [substantive]: `BD-191.03` added the property seed to E2E `inputs` and failing-seed print (`§56.0`
  rule 3; one acceptance item). `BD-191.10` updated the stale pre-D1 `§37.2` J-B-05 note to live `data/journeys/j-b-05/`
  (`BD-172`; one superseding acceptance item). `BD-191.05` [wording only] clarified deterministic sweep wording. Note:
  live `§23.3` `PROT-SURF-01` Refuses column still says `FCHEM-PROT-KERNEL-CLOSED` contradicting `§23.3` prose and
  `§50.2` (`FCHEM-PROT-NO-PHYSICS`); logged as a proposal. `.01`, `.02`, `.04`, `.06`–`.09` and `.11` unchanged.
- BD-352 (8 children) [substantive]: `BD-352.01`, `.02` and `.03` aligned their random-input properties with live
  `§56.0` rule 3 (seeded PRNG generators, concrete `[U]` counts, seeds in `inputs`, failing-seed prints) and dropped
  drifted line citations (one acceptance item each). `BD-352.06` added `G-RUNG-50` `GateKind` read-back from `BD-505`
  (`INV-VV-80`, `§48.2`; never re-declared here), `CG5-01` read-back, explicit `fchem-rung-meso/CONTRACT.md` in Files
  and `BD-505`/`BD-022` refs (one acceptance item). `BD-352.07` updated the stale pre-D1 `§37.2` J-B-05 note to live
  `data/journeys/j-b-05/` (`BD-172`; one superseding acceptance item). `.04`, `.05` and `.08` unchanged.
- BD-354 (9 children) [substantive]: `BD-354.01`, `.02`, `.03`, `.04` and `.09` updated against live `§16.4` and `§39.2`
  (`beads PRP`: six reservoirs including `counterface` and **ten** `MigrantTransition` variants adding
  `CounterfaceTransfer` and `SurfaceMigration`; note child title `BD-354.02` still says `eight`, lead-owned); `.01` and
  `.04` also aligned their properties with live `§56.0` rule 3, and `.03` added the missing stoichiometric `Binding`
  `Moles`-only refusal unit test (one superseding/clarifying acceptance item on `.01`–`.04`; `.09` [wording only]).
  `BD-354.07` added `G-DUR-50` `GateKind` read-back from `BD-505` (`INV-VV-80`, `§48.2`; never re-declared here),
  `CG5-01` read-back and `BD-505`/`BD-022` refs (one acceptance item). `BD-354.08` updated the stale pre-D1 `§37.2`
  J-B-05 note to live `data/journeys/j-b-05/` (`BD-172`; one superseding acceptance item). `.05` and `.06` unchanged.
- BD-187 (8 children) [substantive]: added missing sibling edge `BD-187.06` → `BD-187.05` (`fc-bd-187-ca5r.6` → `.5`),
  updating `BD-187` container's Decomposition row `.06` and `.06` Inputs/Plan refs, and resolved a `§43.4` contradiction
  in `BD-187.06` and `.07`: under `KILL-WK-03` and `No-runner`, NS-08's worker-backed physical part inside
  `admitted_max_strain` refuses `FCHEM-WK-NOT-ADMITTED` (live scoring arm `Unavailable` under No-runner; never scored
  by a batch diagnostic; `.06` also dropped drifted line numbers; one superseding/clarifying acceptance item each).
  `BD-187.05` added missing `BD-016` (`G-WK-00` failure, `§56.1`) beside `BD-082` and superseded item 4's stale
  `policy is the policy version` gloss with live `§56.0` (admission policy fingerprint or `null`). `BD-187.02` and `.03`
  aligned their random-input properties with live `§56.0` rule 3 (seeded PRNG generators, concrete `[U]` counts, seeds
  in `inputs`, failing-seed prints; one acceptance item each). `BD-187.01` and `.04` [wording only] enumerated all 8
  mandatory `PROT-CS-03` axes in `.01` Purpose (`§38.6`) and aligned `.04` Failure modes row 1 form list. `.08`
  unchanged.
- BD-184 (11 children) [substantive]: `BD-184.01`, `.06`, `.07` and `.09` aligned their random-input properties with
  live `§56.0` rule 3 (seeded PRNG generators, default 1,000 cases `[U]`, seeds in `inputs`, failing-seed prints; one
  acceptance item each). `BD-184.02` asserted canonical `FCHEM-DATA-AXES-MISSING` by name on its missing-axis card test
  and failure row (`§29.6` DATA row, `G-DATA-13`; one clarifying acceptance item). `BD-184.09` added `G-GYM-102`
  `GateKind` read-back from `BD-505`'s register (`INV-VV-80`, `§48.2`; never re-declared here), a flagship-blind
  `crates/fchem-gym/CONTRACT.md` `## Conformance tests` entry (`§48.2`) + `xtask check-contracts` read-back + diff in
  Evidence (lead question logged) and `BD-184.06`/`.08`/`BD-505`/`BD-022` refs. `.03`–`.05`, `.08`, `.10` and `.11`
  unchanged.
- BD-177 (9 children) [substantive]: added missing sibling edge `BD-177.07` → `BD-177.03` (`fc-bd-177-metf.7` → `.3`),
  updating `BD-177` container's Decomposition row `.07` and `.07` Inputs/Design/Plan refs (`BD-177.03`, `BD-143`) so the
  frozen `arm_manifest` reflects the active ordinary, freeze, KILL-WK-03 or no-runner branch (one clarifying acceptance
  item). `BD-177.03` and `.04` superseded item 4's stale `policy is the policy version` gloss against live `§56.0`
  (`.03` also added `BD-183`/`BD-606` to Plan refs). `BD-177.06` aligned `KILL-GYM-06` with live `§54.0` rule 7
  (`beads PRP` fallback-as-policy: unfired → `CriterionMet / Inconclusive / Continue`; fired → `CriterionNotMet /
  Inconclusive / Stop` with `§51.1`'s collapse fallback, unit-tested) and aligned its monotonicity property with live
  `§56.0` rule 3 (one acceptance item). `BD-177.05` [wording only] dropped drifted `L9321–L9336`. `.01`, `.02`, `.08`
  and `.09` unchanged.
- BD-178 (10 children) [substantive]: `BD-178.01` added `BD-505` `GateKind` read-back verification (`INV-VV-80`, `§48.2`;
  never re-declared here) across all 64 live gates in Design, Unit and Plan refs (one acceptance item). `BD-178.06`
  added the missing `§48.8` C2 fixed-worker-count bitwise replay clause on `CG5-05 (network)` (propagating R5's
  `BD-153.10` fix; one acceptance item). `BD-178.02`, `.07` and `.08` [wording only] clarified deterministic exhaustive
  sweeps over the fixed 47-gate set (`.02`) and 64 owner-edge subsets + 6 named branch manifests (`.08`), and added the
  `CGX-05` worker real-surrogate row to `.07`'s Gate arms table. `.03`–`.05`, `.09` and `.10` unchanged.
- BD-179 (8 children) [substantive]: `BD-179.02` aligned its order-invariance property with live `§56.0` rule 3 (seeded
  PRNG permutation generator, default 64 permutations `[U]`, seed in `inputs`, failing-seed print; one acceptance item).
  `BD-179.05` and `.06` addressed the non-ancestor M2 producer gap (`BD-179` depends only on `BD-141, BD-168` in `§56.5`):
  `.05` added omitted `§37.2` directories `j-b-film-cure/` and `trace-0/`, and both `.05` and `.06` set `[U]`
  fail-closed defaults to process all active directories/artefacts landed at HEAD, record any unlanded non-ancestor M2
  producer outputs as pending closure (never fabricated) and re-check at `BD-180` (plan proposal logged; one clarifying
  acceptance item each). `BD-179.01`, `.03` and `.08` [wording only] stated `policy` null in E2E (also applied on `.02`,
  `.05`, `.06`). `.04` and `.07` unchanged.
- BD-306 (10 children) [substantive]: `BD-306.04` (`G-RUNG-40` PD-220/PD-221), `.07` (`G-RUNG-40` synthetic) and `.08`
  (`G-RUNG-140` synthetic) added `GateKind` read-back from `BD-505`'s register (`INV-VV-80`, `§48.2`; never re-declared
  here), `crates/fchem-arena/CONTRACT.md` `## Conformance tests` entries + `xtask check-contracts` read-back + diff in
  Evidence and `BD-505`/`BD-022` refs (one acceptance item each). `BD-306.03`, `.04` and `.08` aligned their
  permutation, split and record-separation properties with live `§56.0` rule 3 (`.08` also added decision-function and
  route-to-state law digests to E2E `inputs`). `BD-306.05` aligned shortfall / `UNMEASURED-KILLED` records with live
  `§20A.6` (`beads PRP`: `Unavailable` vs `Underpowered`) and `§54.0` rule 7 (`Inconclusive`, `Stop` via `§51.1`
  fallback; one acceptance item). `BD-306.02` and `.06` [wording only] added `BD-306.01` / `§29.6` DATA row refs (`.02`)
  and aligned unmeasured failure-row wording with live `§20A.6` / `§54.0` rule 7 (`.06`). `.01`, `.09` and `.10`
  unchanged.
- BD-302 (12 children) [substantive]: `BD-302.08` (`G-RUNG-41`) and `.10` (`G-RUNG-491`) added `GateKind` read-back from
  `BD-505`'s register (`INV-VV-80`, `§48.2`; never re-declared here), narrowed `[U]` on conformance entries to syntax
  only per live `§48.2`, added `BD-505`/`BD-022` refs (and `BD-302.05` on `.08`), and noted `PD-634` (`§50.2`) as
  M3-only on `.10` (one acceptance item each). `BD-302.04`, `.06`, `.07`, `.08` and `.09` aligned their random-input
  properties with live `§56.0` rule 3 (seeded PRNG generators, concrete `[U]` counts, seeds in `inputs`, failing-seed
  prints; one acceptance item each). `BD-302.09` also dropped copy-paste `and kinetics stage selection` from Unit and
  added `BD-350` to Plan refs. `BD-302.11` [wording only] added `BD-306` to Plan refs. `.01`–`.03`, `.05` and `.12`
  unchanged.
- BD-303 (9 children) [substantive]: `BD-303.07` fixed a direct `OPEN-RUNG-40` contradiction (`1-D spatial worker
  request kind` → `one new Describe-declared worker capability operation for the 1-D path (§43.6; never a new frame
  kind)`, live `§20A.7`/`§53.1`), added `G-RUNG-491` `GateKind` read-back from `BD-505`, `crates/fchem-process/CONTRACT.md`
  `## Conformance tests` entry for the foam 10 mm slab arm + `xtask check-contracts` read-back + diff in Evidence and
  aligned its intermediate-thickness property with live `§56.0` rule 3 (one acceptance item). `BD-303.03` added
  `G-RUNG-41` `GateKind` read-back from `BD-505` and narrowed conformance `[U]` per live `§48.2` (one acceptance item).
  `BD-303.02`, `.04`, `.05` and `.06` wired their missing `CG5-01` `## Determinism class` step/Files/Evidence diff
  (matching R5's `BD-304.01` pattern), and `.01`, `.02`, `.04`, `.05` and `.06` aligned their random-input properties
  with live `§56.0` rule 3 (one acceptance item each). `BD-303` container [wording only] dropped drifted `(line 14054)`.
  `.08` and `.09` unchanged.
- BD-304 (6 children) [substantive]: `BD-304.01` fixed `Done when` unit-test count (`five` → `six`) and aligned its
  thinning property with live `§56.0` rule 3 (one acceptance item). `BD-304.02` added `G-RUNG-491` `GateKind` read-back
  from `BD-505` (`INV-VV-80`, `§48.2`), `crates/fchem-process/CONTRACT.md` `## Conformance tests` entries for the J-B
  film-cure arms + `xtask check-contracts` read-back + diff in Evidence and `BD-505`/`BD-022`/`BD-302.10` refs (one
  acceptance item). `BD-304.03` wired its missing `CG5-01` determinism-row step/Evidence diff (missed in R5) and
  aligned both properties with live `§56.0` rule 3 (one acceptance item). `BD-304.04` aligned its reservoir-sum property
  with live `§56.0` rule 3 (one acceptance item). `BD-304` container and `.05` [wording only] dropped drifted line
  numbers (`L9103-9126`, `line 14055`). `.06` unchanged.
- BD-307 (10 children) [substantive]: `BD-307.03`, `.04`, `.05` and `.07` added `G-RUNG-40` `GateKind` read-back from
  `BD-505`'s register (`INV-VV-80`, `§48.2`; never re-declared here), `crates/fchem-arena/CONTRACT.md`
  `## Conformance tests` entries for their G-RUNG-40 measured/access-check arms + `xtask check-contracts` read-back +
  diff in Evidence and `BD-505`/`BD-022`/`BD-306` refs (one acceptance item each). `BD-307.07` also removed `[U]` on
  `Underpowered` per live `§20A.6` (`beads PRP`), dropped drifted line numbers on `GOAL-40`, and aligned its cluster
  relabelling property with live `§56.0` rule 3. `BD-307.08` completed all three live `§54.0` rule 7 fields for `pass`
  (`CriterionMet / Inconclusive / Continue`) and `UNMEASURED-KILLED` (`Unavailable`/`Underpowered`/... `/ Inconclusive
  / Stop` via `§51.1` fallback) and aligned its grant-invariance property with live `§56.0` rule 3 (one acceptance
  item). `BD-307.10` [wording only] added the `CONTRACT.md` diff and `check-contracts` output to Evidence. `.01`, `.02`,
  `.06` and `.09` unchanged.
- BD-308 (9 children) [substantive]: `BD-308.01`–`.05` aligned their five seeded property/metamorphic tests with live
  `§56.0` rule 3 (concrete default 512 cases `[U]` and failing-case seed print on every failing run; one acceptance item
  each). `.06`–`.09` unchanged: `G-RUNG-42` / `KILL-RUNG-41` deferral, `PD-231` frame guard, `MaterialArchitecture`
  and `SlotSemantics::Tensor` recheck against live `§12.2`–`§12.3`, `§26.3`, `§26.5`, `§30.2`, `§31.1`, `§31.3` and
  `§54.4`.
- BD-311 (11 children) [substantive]: `BD-311.01`–`.04` aligned their four seeded property tests with live `§56.0` rule 3
  (seeded PRNG generators, concrete `[U]` case counts, seeds in E2E `inputs` and failing-case seed prints; one
  acceptance item each). `BD-311.07` added live `§54.0` rule 7 three-field status mapping for `KILL-PORT-100`
  (`ProductExit` → `CriterionMet / Inconclusive / Continue`; `ToolingExitWithValueDeficit` → `CriterionNotMet` on
  measured zero-gain or `Unavailable`/`Underpowered` on unmeasured shortfall, `Inconclusive`, `[U]` default `Shelve`
  with `§51.1` per-task re-entry criteria; lead question logged) and a unit test (one acceptance item). `BD-311.08`
  added `G-PORT-100` `GateKind` read-back from `BD-505`'s register (`INV-VV-80`, `§48.2`; never re-declared here;
  `xtask` carries no `CONTRACT.md` per `§44.5`) and `BD-505` refs (one acceptance item). `.05`, `.06`, `.09`–`.11`
  unchanged.

## Proposals

Each names its reason and the exact live-plan gap it would resolve. None was applied to the plan.

- BD-456 (`§10.1` vs `§44.2`): `§10.1` has `ForecastRegistration` (in L5 `fchem-gym`) embed `ScoringTarget` (currently
  in UTIL `fchem-vv`), while `§44.2` allows zero dependency edge in either direction between `fchem-gym` and `fchem-vv`.
  Proposal: move the shared data-only `ScoringTarget` / `PredictiveRepr` / `MissingnessContract` schema into L1
  `fchem-claim` (common ancestor of both crates) so `BD-456.01` requires no canonical DTO mirror.
- BD-506 (`§27.4` vs `§44.2`): `§27.4` attaches `ForwardMeasurementOperator` / `SpecimenRegion` between L3
  `fchem-durability` and L4 `fchem-arena`, which have zero dependency edge in either direction under `§44.2`
  `check-layers`. Proposal: place the shared data-only `ForwardMeasurementOperator` and `SpecimenRegion` schema in L1
  `fchem-claim` or `fchem-specimen` (or specify explicitly that L5 `fchem-gym` maps the data-only cards).
- BD-168 (`§56.5`): `BD-168` depends only on `BD-109, BD-143`, omitting M2 verb owners `BD-151` (`ingest.observation`),
  `BD-156` (`predict.seal`/`predict.list`), `BD-501` (`AllocationPlan`) and M3 A02 (`eval.knobflip`), while `BD-108`
  forbids stubbing verbs. Proposal: either add M2 verb-owner dependencies to `BD-168` or confirm `BD-168.04`/`.08`'s
  `[U]` fail-closed default (generate tools and run the 200-request parity corpus strictly on non-admin verbs landed at
  `BD-168`'s revision, expanding when M2 verb beads close and at `BD-177`/`BD-180`).
- BD-191 (`§23.3` table vs `§23.3` prose & `§50.2`): in `§23.3`'s protocol table, the `PROT-SURF-01` Refuses cell still
  reads `FCHEM-PROT-KERNEL-CLOSED`, contradicting `§23.3`'s own prose and `§50.2` (`FCHEM-PROT-NO-PHYSICS` for a
  non-Fickian film without an admitted kernel). Proposal: change `PROT-SURF-01`'s Refuses cell in `§23.3` from
  `FCHEM-PROT-KERNEL-CLOSED` to `FCHEM-PROT-NO-PHYSICS`.
- BD-179 (`§56.5`): `BD-179` depends only on `BD-141, BD-168`; none of the M2 journey or `docs/delivery/` artefact
  producers (`BD-169`–`BD-172`, `BD-175`, `BD-177`, `BD-178`, `BD-184`, `BD-187`, `BD-300`, `BD-302`, `BD-304`,
  `BD-305`) is an ancestor. Proposal: either add M2 producer edges to `BD-179` or state explicitly in `§56.5` that
  `BD-179` validates HEAD-present docs (recording unlanded non-ancestor M2 producers as pending closure) and `BD-180`
  reruns `xtask docs --check` after all M2 producers close.

## Questions for the lead

Each states the fail-closed default used in the child bead.

- BD-458.05 (`§44.2` layering): confirm `[U]` default carrying opaque `WeightFamilyId` and the actor-collapse rule in
  `fchem-packs`/`fchem-vv` with zero upward dependency on L5 `fchem-gym`.
- BD-184.09 (`G-GYM-102` level-1): confirm adding a flagship-blind `G-GYM-102` level-1 entry to
  `crates/fchem-gym/CONTRACT.md` `## Conformance tests` (per live `§48.2` "one entry per gate arm or rule", verified
  by `xtask check-contracts` with zero flagship identifiers), even though `BD-184` container Evidence does not currently
  name `CONTRACT.md`.
- BD-311.07 (`KILL-PORT-100` `portfolio_action` under live `§54.0` rule 7): confirm whether `[U]` default `Shelve`
  (product-exit claim shelved as `ToolingExitWithValueDeficit` with `§51.1`'s per-task next-review re-entry criteria
  while refusal-safety gates stay unaffected) or `Stop` is preferred uniformly across `BD-311.07` and `BD-180.08`.
- Lead-owned child titles (outside child-body edit scope): `BD-175.07` title still says `twelve-module` (R5 carry-over;
  live `§54.9` has 13 rows since D1P-061), and `BD-354.02` title still says `eight MigrantTransition kinds` (live `§39.2`
  now has 10 variants after `beads PRP` added `CounterfaceTransfer` and `SurfaceMigration`).

## Process notes

- Scope and tallies: audited all 67 families (630 children) in `planning/beads/partitions/R6_agy_p4.txt` against live
  `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, each family's archive `planning/beads/archive/BD-NNN.md`,
  `ROUND_5_cc_p8.md`, and the D1/R2 fix logs (`D1_PROPOSALS_FIX_cc_f5.md`, `D1_PROPOSALS_FIX_cod_f3.md`,
  `D1_PROPOSALS_FIX2_cc_v5.md`, `D1_PROPOSALS_FIX3_cc_v6.md`, `R2_PROPOSALS_FIX3_cod_v4.md`). Result: 59
  `[substantive]`, 3 `[wording only]` (`BD-189`, `BD-305`, `BD-310`), 5 `unchanged` (`BD-035`, `BD-039`, `BD-130`,
  `BD-166`, `BD-301`); 293 children and 8 containers updated (`R6 agy_p4:` notes line on each); 0 issues touched outside
  the partition; 0 issues closed, deleted or force-updated; plan file untouched.
- Recurring cross-model findings resolved across the partition:
  1. Post-R5 `beads PRP` live-plan alignment: `§16.4`/`§39.2` six reservoirs (`counterface`) and ten `MigrantTransition`
     variants (`CounterfaceTransfer`, `SurfaceMigration`) in `BD-353`, `BD-354`, `BD-403`; `§48.2` `GateKind` read-back
     from `BD-505` (never re-declared in gate beads) and `CONTRACT.md` conformance-list entries across M2 gate beads;
     `§54.0` rule 7 fallback-as-policy three-field records (`BD-162`, `BD-177`, `BD-306`, `BD-307`, `BD-311`); `§56.0`
     rule 3 seeded PRNG generators, concrete `[U]` case counts, seed in `inputs` and failing-seed prints on random-input
     property tests; `§20A.6` `Underpowered` vs `Unavailable` split; `§20A.7`/`§53.1` `OPEN-RUNG-40` (`Describe`-declared
     worker capability operation, never a new frame kind, fixing `BD-303.07`); `§29.6` `fchem-durability`
     `-TACK-BY-FRICTION`; `§37.2` `j-a-02/` `(BD-169, BD-400)` and `j-b-05/`; `§54.10`/`§56.7` item 5 `OPEN-OWN-08`
     `BD-139` cap manifest and re-open trigger; `§56.0` `policy` fingerprint-or-null superseding stale "policy version"
     acceptance glosses.
  2. Structural/factual fixes: `BD-004.04` and `BD-020.04` D1 Phase C M2 canonical TOML residue; `BD-152.01`/`.08`
     6-kernel ratchet sync with `BD-025`/`BD-087.02`; `BD-157.04` inverted `§7.2` A1/A2 `BlindedArchive` mapping;
     `BD-158.05` `CalibrationAssessment` fields; `BD-164.01` canonical `FCHEM-GYM-NO-ALLOCATION-PLAN`; `BD-165.06`
     canonical `FCHEM-DATA-ROLE-DESTINATION`; `BD-168.06` `OPEN-OWN-02` `campaign.open` refusal; `BD-180` 12 → 13
     ADR-063 rows; `BD-187.06`/`.07` `§43.4` NS-08 worker-unadmitted refusal; `BD-188.05` `CG5-04` crate/phase fix;
     `BD-189.01`/`.02` `cod_v4` body wording residue; `BD-404.02`/`.09` and `BD-172.05` live `§9.3.1`
     `FCHEM-PROT-NO-PHYSICS` coupling refusal.
- Graph changes: 6 missing sibling dependency edges added (each updating its container's `## Decomposition` row):
  `BD-154.05` → `BD-154.06`, `BD-458.05` → `BD-458.04`, `BD-172.06` → `BD-172.04`, `BD-172.06` → `BD-172.05`,
  `BD-187.06` → `BD-187.05`, `BD-177.07` → `BD-177.03`.
- Concurrent `beads PRP` fixer: during our final verification, a concurrent `beads PRP` pass (`PRP-001`, `-014`, `-030`,
  `-031`, `-039`, `-046`, `-048`) also appended updates to several partition children after our CAS writes completed;
  all `agy_p4` writes used `--if-unchanged` CAS with read-back verification so zero edits were lost.

## Checks

Verbatim outputs run at close-out (2026-11-29):

1. `RUST_LOG=error python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (exit 0):
```text
issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
plan: 258 beads, 694 edges; br: 3052 issues, 694 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md
```

2. `RUST_LOG=error python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --decomposed` (exit 1; only pre-existing out-of-partition `BD-139`, 0 problems in our 67 families and 0 hierarchy problems across all 2,704 children):
```text
lint: 258 beads; 257 pass; 0 still skeletons; 1 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems (--decomposed: every plan bead must be decomposed)
 - BD-139: Done-when text not present verbatim; acceptance item 1 is not the Done-when verbatim
```

3. `RUST_LOG=error br dep cycles --json` (exit 0):
```json
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}
```

4. Partition verification (`verify_r6_agy_p4.py`): 67/67 families logged (0 missing, 0 extra, 0 child-count mismatches after fixing `BD-152` 9 → 11, 0 tag-format issues, 0 out-of-partition touches, 0 bare `None.` under `### Property and metamorphic`, `br sync --status`: `Dirty issues: 0`, `Status: In sync`).

PASS BEADS R6 agy_p4 DONE
