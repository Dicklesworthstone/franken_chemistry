# R3X integration log — I-A (S01, S13, A01–A10, Part VI)

Integrator I-A. Number block 40–49 (ADR-040–049); bead block BD-300…349. All plan edits were targeted Edit-tool
replacements in `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. Other integrators' text was built on, never reverted.

## Summary of dispositions

| Entry | Disposition |
|---|---|
| S01 | Applied with correction (adopted as the SRP capability: section, crate, ADR, gates, kill, beads, milestone rows) |
| S13 | Adopted as a planned capability |
| A01–A10 | Adopted as planned capabilities or lanes (A03 through SRP plus a transfer lane) |
| Part VI.1–VI.5 | Applied |

No entry is wholly OPEN. Seven sub-questions became OPEN items, each with a fail-closed default and a deadline:
OPEN-OWN-40, -41, -42, -43; OPEN-RUNG-40; OPEN-DATA-40; OPEN-SUB-40.

## Verification

### Recomputed with python3

- **§31.6 equivalents.** Reproduced: active H 0.374884 eq; pMDI at index 90 is 45.730 pphp; CO₂ interval
  [3.5723, 4.3972] pphp. These agree with I-D's D10 recomputation.
- **GF-42, CO₂-only reference density.** Ideal-gas CO₂ at 296.15 K and 101 325 Pa occupies 1.973–2.428 L. Using
  liquid density 1.05–1.15 g/mL on 160.76–159.93 g of foam gives 75.6–76.1 kg/m³ at the low CO₂ bound and 62.0–62.3
  kg/m³ at the high bound. Plan statement: 62–76 kg/m³.
- **GF-43, PCM exotherm sink.** 15·f_core·200/(159.93·1.8) gives 8.34 K at f_core = 0.80, 8.86 K at 0.85 and 9.38 K
  at 0.90. Plan statement: 8.3–9.4 K, with Δh and c_p marked [U].
- **Sign-test floor.** 0.5⁴ = 0.0625 and 0.5⁵ = 0.03125, so G-RUNG-40 needs at least 5 route clusters.
- **Lumped-domain numbers (illustrative properties [U]).**
  - 60 µm film: L²/α = 0.0356 s; Bi = 0.003 at h = 10 and 0.015 at h = 50 W/(m²·K).
  - Foam at 5 cm half-thickness: L²/α = 5,625 s (1.56 h).
  - 5 mm foam coupon: Bi = 0.625 at h = 10 W/(m²·K).

### Code claims, read-only via `git show`

**frankensim `fc82b4ab2e`, `fs-thermochem/CONTRACT.md` (about lines 2943–2980)**
- Up to 512 elementary reactions with Arrhenius forward rates, bound to "the original NASA-9 bank".
- "Separate integer reactant/product orders retain explicit catalysts".
- Concentrations are normalized by 1 mol/m³.
- "Original source thermodynamics supplies the adiabatic instantaneous temperature rate".
- "supplies no time integrator … fractional-order global reactions".
- `CONTRACT.md:2750`: a condensed-species card mislabeled as gas is not detected.
- **This produced the S01 correction below.**
- [U]: an irreversible-channel option is inferred only from the "reversible-channel" wording.

**Other upstream facts, gathered earlier in this session**
- `fs-material` `reaction_batch`: closed-form bilinear second order; used as the GF-40 oracle.
- `fs-flux` `EvolvingBubblePopulation`: fixed-number, dilute (void fraction ≤ 0.01), with no nucleation,
  coalescence or gas diffusion. This is why UA-41 was filed.
- frankenscipy `f16c708bc`: `fsci-integrate` has BDF and Radau. It is a dev-only oracle (PD-60's rule).

**franken_manim `81001ba65b`**
- Version 0.5.0; 24-crate workspace, including fmn-render, -scene, -output, -runtime and -cli.
- README written in the 1.0 target tense ("note on tense").
- `--reproducible` covers png, png_sequence and wav, with a sidecar manifest.
- Bit-certified on linux-x86-64, linux-aarch64 and macos-aarch64.
- Pins asupersync by git rev `a5d23e8d…`. A main-workspace Cargo edge would therefore break one-asupersync-id. Hence
  ADR-042 and OPEN-SUB-40: an offline CLI by default, or a separate `adapters/viz` workspace.

**franken_threed `49387e1bee`**
- "Phase 0/1 work is in progress … no speedup has been measured".
- A Three.js-application specializer with a JS CLI.
- Pixel parity on 10 scenes, SwiftShader only.
- Consequence: it is a later consumer only, at M4 or after, once its renderer path is qualified.

### Marked [U] in the plan

- Karimi and Marchisio 2015 and PUFoam 2017, cited from the review and not re-read.
- The Castro–Macosko and DiBenedetto model forms.
- The 10–15 % core expansion on melting.
- All illustrative property values: Biot inputs, Δh = 200 J/g, c_p = 1.8 J/(g·K).
- The cross-ISA determinism of the SRP integrator.
- The AiiDA and OpenFF Evaluator descriptions, until I-D's Appendix I.4 read them (I-D then annotated §1.2).

## Per-entry record

### S01 — process-to-structure prediction (Applied with correction)

**What was applied.** A new rung, SRP, implemented as the `ProcessModel` family in §20A. It is the joined chain
recipe + route → achieved state → measured behaviour → decision. Process actions are the decision variables; achieved
state is predicted, measured, or labelled hypothetical (INV-RUNG-40).

- **Physics (0-D at M2):** cure extents; energy, including latent sinks; CO₂ (dissolved, bubbles, escaped);
  Castro–Macosko rheology; vitrification; bubble moments; open-cell closure (SeedPrior); film solvent loss;
  capsule integrity (mixing breakage, thermal damage, solvent attack); residuals.
- **Separate types:** `HypotheticalState` and `ProcessPrediction`, with refusal `FCHEM-GYM-HYPOTHETICAL-AS-ROUTE`.
- **Execution:** inside `specimen.bind`, so opcodes, kernels and worker kinds are unchanged.
- **Slots:** nine emitted slots, each with a consumer.
- **1-D path (M3):** one worker request kind (OPEN-RUNG-40).
- **Geometry and flow:** only through a FrankenSim owner (UA-41).
- **Acceptance:** G-RUNG-40, a held-out route and formulation test on at least 5 route clusters against a
  formulation-only baseline, R∅ and NULL-0, scored by CRPS. G-RUNG-41, a conservation ledger across CO₂ loss,
  solvent removal and shrinkage.
- **Kill:** KILL-RUNG-40, per observable.

**Correction 1 (verified).** The bridge cannot carry PU cure kinetics today. fs-thermochem kinetics binds to a
gas-phase NASA-9 bank and cannot detect a mislabelled condensed species, so authoring condensed pseudo-species as gas
would launder. The kinetics path is therefore staged:
- Default: measured `CureTrajectory` cards, evaluated inside their measured box.
- K0: through the bridge over `PseudoCondensed` species, forward rates only, with planted-query guards. By ruling
  only.
- K-local: a local Kamal–Sourour evaluator. By ruling only.
- K1: when UA-40 lands.
- The ruling is OPEN-OWN-40, which extends D-007; default (c), deadline month 9.
- The time integrator is local in `fchem-process`, amending X-R1-1 for lumped balances only (ADR-040).

**Correction 2 (verified).** The review proposed starting with 0-D balances. Foams are never lumped: Bi ≈ 0.6 even for
a 5 mm coupon. So 0-D covers only two limits, the lumped film and the adiabatic core. The adiabatic core gives an
upper bound on peak temperature (GF-41), not a coupon prediction. Everything between the limits refuses
`FCHEM-RUNG-PROCESS-SPATIAL` until the 1-D path exists.

**Sections changed**
- §1.2, §1.3 (sentence 6 and pitch), §1.5 (row), §1.6.
- §12.1 (diagram line), §12.2 (slot rows).
- Part III scope table; §15.1; §19.2 (X-R1-1 amendment); §19.3 (cure row); §20.1 (capsule row); new §20A.
- §21 (cost row), §21.4 (determinism row); §22.1 (2); §26.3 (process-route row); §31.3 (forward edge).
- §37.4 (`J0-rise`); §38.2 (stage 1b and stage 2); §38.3 (capsule-during-foaming row); §39.4 (stage 1b).
- §41.3 FD-19; §41.4 FD-01.
- §44.1, §44.2 (crate 28 and gym edge), §44.3 (M2 row).
- §50.2, §51.1, §51.2, §52.2, §53.1 (incl. OPEN-RUNG-10), §53.2.
- §54.4 (owner rulings and new row), §54.11, §54.12, §54.13.
- §55.1 WP-40; §56.5; §56.6; App. F, J, K.

**New IDs**
- Crate `fchem-process` (#28); ADR-040.
- G-RUNG-40, G-RUNG-41; KILL-RUNG-40; INV-RUNG-40, INV-RUNG-41.
- OPEN-OWN-40, OPEN-RUNG-40, OPEN-DATA-40; UA-40, UA-41.
- GF-40…GF-44; NS-40; BET-40; GOAL-40; RISK-40; WP-40.
- BD-301…BD-307.
- Refusals `FCHEM-RUNG-PROCESS-RATE-FORM`, `-PROCESS-SPATIAL`, `-PROCESS-LEDGER` and
  `FCHEM-GYM-HYPOTHETICAL-AS-ROUTE`.
- Journey stage `J0-rise`; rung code SRP.

**Cross-references**
- D01 (I-D): the predicted extents are the forward counterpart of `RealizedComposition`, §31.8.
- Part VII (I-D): process leads are candidates for OPEN-DATA-40.
- S12 (I-S2): the `pcm_population::as_made_intact_fraction` slot.
- S14 (I-S2): post-gel stress, §16.9.
- AR19 (I-AR): `fchem-process` is gated with the bridge under D-003 and re-dated by the evidence-dependency rule.

### S13 — manufacturing geometry and loading as co-design variables (Adopted as capability)

**Design**
- `CandidateDesign.architecture: Option<Id<MaterialArchitecture>>`, with layers, graded loading, interfaces
  (resistance as its own slot, validated separately), orientation frames for tensor-valued k and elasticity, and
  geometry (§31.1).
- A new §26.3 "Material architecture" action row: equal mass, latent capacity and budget across comparisons;
  makeable routes; deformation under the declared contact and load.
- §31.3 DESIGN paragraph, with the semi-infinite early-time known answer GF-45. It links to §16.3's thin PCM-rich
  layer without editing I-S1's region.

**Acceptance and work**
- G-RUNG-42: equal-inventory uniform against layered designs, with interface resistance measured separately (M3).
- KILL-RUNG-41.
- BD-308: schema and tensor `SlotSemantics`, at M2.
- A §56.6 M3 row.

**Verification.** GF-45 is the classical contact temperature of two semi-infinite bodies,
T_c = (e₁T₁ + e₂T₂)/(e₁ + e₂). It holds for t ≪ d²/α of the top layer (analytic; no numbers introduced).

**Sections changed:** §26.3, §31.1, §31.3, §4.1, §2, §50.2, §51.1, §56.5, §56.6, App. J, K.

**New IDs:** ADR-043, GOAL-41, BET-41, G-RUNG-42, KILL-RUNG-41, GF-45, BD-308.

### A01–A10 — Part V lanes (all Adopted as capability)

New §28A holds three parts:
- a lane register, giving each lane its capability, owner crates, phase, entry gate, acceptance gate, kill and
  related entries;
- invariants and refusals;
- the earned extension path.

Lanes follow the SRM discipline: tranches, continuation decisions, shelving in a §54.9 state (KILL-PORT-40), at most
three active, and none before G-WEDGE-02 (ADR-041). Every lane also has a GOAL, a BET with a falsifier (§2), a
§50.2 gate, §54 milestone rows M3–M6, §56.6 rows and a lane record in BD-310.

| Lane | Owner crates | Phase | Acceptance | GOAL / BET | Cross-reference |
|---|---|---|---|---|---|
| A01 coupled inference/decision graph | `fchem-ir`, `fchem-gym`, `fchem-claim` | M3–M4 | G-GYM-43 | GOAL-42 / BET-42 | EP-16 (I-EP2) |
| A02 certified feasibility | `fchem-arena`, `fchem-rung-meso` | M3 | G-GYM-41; NS-41; `FCHEM-GYM-WITNESS-SCOPE`; INV-GYM-41 | GOAL-43 / BET-43 | EP-21 (I-EP2) |
| A03 process-to-microstructure and transfer | `fchem-process` | M2–M5 | G-RUNG-40 transfer arm | GOAL-40 / BET-40 | S01 |
| A04 synthesis-aware creation | `fchem-formulation`, `fchem-molgraph`, `fchem-gym` | M4 | G-ID-40 (reuses `FCHEM-ID-COMPOSITION-UNCLOSED`); OPEN-OWN-42 | GOAL-44 / BET-44 | EP-23 (I-EP2) |
| A05 disagreement and partial identification | `fchem-gym`, `fchem-durability`, `fchem-arena` | M3 / M5 | G-GYM-42 | GOAL-45 / BET-45 | EP-21, EP-22 (I-EP2) |
| A06 qualified perception | `fchem-protocol`, `fchem-claim` | M4–M6 | G-CLM-40; OPEN-OWN-41; `FCHEM-CLM-PERCEPTION-UNQUALIFIED`; INV-CLM-40; NONGOAL-07 amended | GOAL-46 / BET-46 | — |
| A07 visual workbench | `fchem-cli`; reserved `[V] fchem-viz` | M3 manim / ≥ M4 threed | G-IO-40; OPEN-SUB-40; `FCHEM-IO-VIEW-UNBOUND`; INV-IO-40; NONGOAL-09 and GOAL-15 amended; §41.3 FD-34 and FD-35 rows | GOAL-15 (amended) | ADR-042 |
| A08 decision economics and yield | `fchem-arena`, `fchem-gym` | M3–M4 | G-GYM-46; OPEN-OWN-43; `FCHEM-GYM-COST-AS-ACCEPTANCE`; INV-GYM-40 | GOAL-47 / BET-47 | EP-17 (I-EP2) |
| A09 transferable learning | `fchem-claim`, `fchem-gym` | M4–M5 | G-GYM-44 (reuses `FCHEM-CLM-PROXY-TRANSFER`) | GOAL-48 / BET-48 | EP-14 (I-EP1) |
| A10 discovery benchmark | `fchem-vv`, `fchem-gym`, custodian | M4–M6 | G-GYM-45 | GOAL-49 / BET-49 | EP-24 (I-EP1) |

**A06 note.** The NONGOAL-07 amendment keeps the strict separation of heat transfer, probe tack and feel.

**A07 note.** franken_manim was inspected before anything was claimed, and the consumer path was constrained by the
asupersync pin found there (see Verification).

**Sections changed:** §1.3 (pitch), §1.7, §2, §4.1, §4.2, §5, new §28A, §29.6, §41.3, §44.1, §44.2, §44.3, §50.2,
§51.1, §51.2, §52.2, §53.1, §53.2, §54.5–§54.8 (new rows), §54.13, §55.1 WP-41, §56.5 (BD-310), §56.6, App. J,
App. K.

**New IDs**
- GOAL-42…GOAL-48 (GOAL-15 amended); BET-42…BET-48.
- G-GYM-41…G-GYM-46, G-CLM-40, G-ID-40, G-IO-40.
- INV-GYM-40, INV-GYM-41, INV-CLM-40, INV-IO-40; KILL-PORT-40.
- OPEN-OWN-41…43, OPEN-SUB-40.
- ADR-041, ADR-042; NS-41; RISK-41; WP-41; BD-310.
- Refusals: `FCHEM-GYM-WITNESS-SCOPE`, `-COST-AS-ACCEPTANCE`, `FCHEM-CLM-PERCEPTION-UNQUALIFIED`,
  `FCHEM-IO-VIEW-UNBOUND`.

**Novelty claims (§1.2, §1.4).** The categorical claim is replaced by a sharpened, falsifiable one:
- the precedents are named (AiiDA, OpenFF Evaluator);
- the composition is joined to the manufacturing route;
- novelty is stated as measurable decision improvement (BET-42, BET-49).

D06 is owned by I-D, who built on this text and added the Appendix I.4 feature matrix.

### Part VI — revision program (items 1–5 Applied)

1. **Worked trace.** BD-300 (`trace-0`) in §56.4, at M1, with the six-question boundary contract (§54.15). It
   exercises I-EP1's central contract change.
2. **Coupled decision.**
   - G-GYM-40: J-A recipes and processing windows at fixed mass and cost, or J-B discrimination of sorption, aging,
     scission and residue.
   - A pass is a measured design improvement or a measured reduction in assays.
   - It is kept separate from wedge exits.
   - Related IDs: BET-49, KILL-GYM-40, BD-309, §56.6 M4 row, §1.3 sentence 6, §1.6 note.
3. **Parallel de-risking.**
   - The revision-stage table, as dependency priorities, in §54.15.
   - Resource and information dependencies become edges in the branch manifest.
   - Freezes are scoped to evidence dependencies; cross-referenced to AR19 (which rescoped ADR-016.12) and AR21.
4. **Three scorecards.**
   - §1.7 and the §54.15 table, with what each is "never evidence for".
   - BD-311 is the generator, with a planted mislabel.
   - RISK-42; GOAL-49.
5. **Earned extension path.** §28A.3 counts reuse in decisions, cross-referenced to AR20 (I-AR, ADR-115).

**Sections changed:** §1.3, §1.6, §1.7, §54.4, §54.15 (new), §56.4, §56.5, §56.6, §51.1, §52.2.

**New IDs:** GOAL-49, BET-49, G-GYM-40, KILL-GYM-40, RISK-42, BD-300, BD-309, BD-311.

## Consolidation notes

1. **Planted defects renumbered.** Under the lead's ID-block correction, planted defects use PD-140…PD-149, because
   PD-40…PD-49 are already taken by PD-01…PD-66. I had minted no PD in 40–49, so nothing needed renumbering. Ten
   planted defects are now numbered, cited in their gates and beads, and indexed in Appendix K:
   - PD-140: dropped escaped CO₂.
   - PD-141: double-counted PCM sink.
   - PD-142: density below the CO₂-only reference.
   - PD-143: runtime use of the fsci-integrate oracle.
   - PD-144: a thermodynamic query on a `PseudoCondensed` species.
   - PD-145: a hypothetical state printed as a recipe prediction.
   - PD-146: an unlabelled trace boundary.
   - PD-147: a cost-for-requirement trade.
   - PD-148: a view that alters a value.
   - PD-149: an engineering gate cited as materials evidence.

   Three planted cases stay unnumbered because they test refusals or batteries, not single defects: the 10 mm slab
   (SPATIAL refusal), the unbalanced route program (an existing refusal) and the G-GYM-41 feasible-spec battery. I
   checked every other family I minted against the `PLAN_R2.md` snapshot; none of my 40–49 numbers was previously
   taken.
2. **Counts left unedited, as the brief requires:**
   - Appendix K: the group headers (GOAL 17, NONGOAL 9, NS 9, BET 23, INV, G, KILL, ADR, OPEN, RISK, UA, J, SR 9,
     GF 12, FCHEM), the total, and the preamble ranges "WP-01…WP-39" and "BD-001…BD-193";
   - §44.2 LOC sums and §44.3 cumulative counts (the M2 row still says 26 with `fchem-process` added);
   - §54.4 "Crates created … 26" and the §54.11 counts line;
   - BD-180's "26 crates"; the §56.0 "first 193 units"; the §56.1 graph facts;
   - §55.1 "Draws on" for WP-40 and WP-41 is "—".
3. **Crate number.** `fchem-process` is #28 in §44.2. If I-AR also added a numbered crate, renumber one of them.
   `[V] fchem-viz` is a reserved row with 0 LOC, like `[M]`.
4. **New sections.** §20A, §28A, §1.7 and §54.15 are new, and §1.3 now says "Six sentences". Check that no other
   integrator also added a thesis sentence.
5. **Not wedge rows.** G-GYM-40 and G-RUNG-40 are deliberately not G-WEDGE rows, and BD-180 (the M2 exit) has no edge
   to BD-301…BD-311. Decide whether the M2 exit record should cite BD-307 and BD-311. BD-305 depends on BD-170, not
   the reverse, so G-WEDGE-02 is not gated on SRP.
6. **BD-300 placement.** It sits in §56.4 above BD-142, but nothing in M1 depends on it. Its first dependents are
   BD-302 and BD-309 in §56.5.
7. **New GYM row in §29.6.** The per-area table gained a GYM row for the three new GYM codes; the other GYM codes stay
   in the first table. Check that the robot-docs and refusal-catalogue generator expects a GYM row there.
8. **X-R1-1 is amended only for lumped process balances (ADR-040).** Reconcile this with any I-EP or I-AR text on
   X-R1-1 or on OPEN-OWN-14.
9. **Owner-packet heading.** The §53.2 heading still reads "OPEN-OWN-01 … OPEN-OWN-14"; OPEN-OWN-40…43 now follow
   OPEN-OWN-14 in the table.
10. **Overlaps cross-referenced, not duplicated:**
    - I-EP1: central contract change, EP-14, EP-24.
    - I-EP2: EP-16, EP-17, EP-21, EP-22, EP-23.
    - I-AR: AR19, AR20, AR21, AR23.
    - I-D: D01, D06, Part VII.
    - I-S2: S12 (`pcm_population`), S14 (§16.9).
    - I-S1: the §16.3 region was not edited.
11. **Not done (optional, low value):**
    - Appendix A glossary entries for SRP and `ProcessModel`;
    - §0.5 subsystem-codename text naming SRP under Ladder;
    - the §54.0 summary table (it carries crate counts).
