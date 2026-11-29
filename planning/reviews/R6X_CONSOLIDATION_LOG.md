# R6X consolidation log: C-R6X

Consolidator C-R6X (Claude), 2026-11-28, following `planning/brenner/intake/MO-CONSOL-R6X.md`. Baseline: the R6 freeze
`758b9b1` (`planning/reviews/snapshots/PLAN_R6.md`); integrated and re-verified work: `d81362f`. Plan edits are
targeted Edit-tool replacements only. No file was deleted. Scratch scripts are under `$TMPDIR/c-r6x/`.

**Takeover.** A first C-R6X agent stopped at its usage limit without writing a log. Its only plan work was the
uncommitted diff against `d81362f`: four plan hunks applying cross-integrator notes (the §48.12 `algebraic-identity`
row; two §48.13 TOML hunks splitting the G-VV-CG0-05 entry into arms i and ii, both from K-SCI1's notes to K-GOV; the
§53.2 OPEN-OWN-02 sentence, from K-ENG's note). It had also split the integration diff into per-integrator hunk files
under `$TMPDIR/c-r6x/`, written a reviewer brief (`REVIEW_AGENT_BRIEF.md`) and started reviewers whose scripts sit in
`rv-*/`, with no recorded findings. This consolidator verified the four hunks (§4, items T1–T3) and redid every task
below. At most two read-only reviewer subagents ran at once (on the K-STAT and K-DATA hunks, under that brief); the
consolidator made every plan edit and checked every proposed correction against the plan and a recomputation before
applying it.

**Result.** All 80 items are integrated with a normative rule and an executable acceptance test; every
cross-integrator note is applied or disposed of; every decidability statement recomputes; every stated count matches
the text; the four checkers pass. Plan: 16,864 lines at `d81362f` → 16,904 now (+334 / −294 lines over 117 hunks).
Beads 258 and edges 673, unchanged by the consolidation. No ID was minted (block 600–609 unused).

## 1. Hunk review

**Method.** `git diff -U0 758b9b1 d81362f` gives 512 hunks (`hunk_index.tsv`). Each was attributed by its
`(R6X review, <ID>)` citations, or by a citation within 3, 8, 15 or 30 lines (404 self-attributed, 108 by window):
K-GOV 91 + 2 shared, K-DATA 79 + 15, K-ENG 70 + 5, K-SCI2 70 + 12, K-STAT 62 + 11, K-SCI1 43 + 6, unattributed 49.
Every unattributed hunk was read: all serve logged items (rewraps next to an edit, table-row continuations, App. K
rows, count lines). Each hunk was checked for (a) what the log claims, (b) the item's normative rule, (c) its
executable test, (d) provenance, (e) residue and style. Two read-only reviewers took the K-STAT and K-DATA hunks
under `REVIEW_AGENT_BRIEF.md`; the consolidator reviewed K-SCI1, K-SCI2, K-GOV and K-ENG directly and re-checked every
reviewer finding before acting on it.

**P0 items first.**

| Item | Owner | Verdict | What was checked |
|---|---|---|---|
| R01 | K-GOV | Sound | §48.12 four dimensions, 13 seed rows (§49.4), KILL-VV-06; the exact-evaluation sentence lives once in §48.12 (the `constitutive-evaluation` row); §49.4's Prony seed row applies it. The `algebraic-identity` row was corrected at takeover (T1) |
| R02 | K-GOV | Sound after cross-note | Integrity versus coverage and the registered invalidation event (INV-WEDGE-03). The ED-11 status mapping onto rule 7 fields was missing; applied (§4, K-STAT A1) |
| R03 | K-GOV | Sound | The four feasibility states; G-GYM-50 and its † row; `FCHEM-GYM-TASK-UNSATISFIABLE` reserved for `InfeasibilityCertified`, whose §38.5 definition cites §31.8 and G-DATA-90 (rule 7) |
| R04 | K-GOV | Sound | CGR-05 and the §48.13 requalification rule; OC values recomputed (§2) |
| S01 | K-SCI1 | Sound | Constrained-swelling roots and PD-410 (mixing-only μ has no root at χ = 0.4) recomputed |
| S02 | K-SCI1 | Sound (applied with correction in its log) | G₀J^(−1/3) = 0.5G₀ against G₀/J = 0.125G₀ at J = 8; G₁₃ − G₃₁ = 0.663919 = σ₃₃ − σ₁₁ = Π; PD-411 fails |
| S03 | K-SCI2 | Sound (applied with correction) | GF-74 W, closure and monotone-miss values recomputed; G-RUNG-62 states energy, not monotonicity |
| S04 | K-SCI2 | Sound | GF-75: one DSC ratio 0.60 for intact-uncrystallized and ruptured-retained worlds; PD-421 fails; INV-RUNG-490 keeps four capsule states |
| S06 | K-SCI1 | Sound | CG0-05 arm (i) per-reaction K_c(ΔG°, c°) and arm (ii) Wegscheider (necessary, not sufficient); PD-412 6.907755, PD-413 0.405465 |
| S07 | K-SCI1 | Sound | CG0-06 (c): ensemble-declared Φ with an absolute-plus-extensive tolerance; a gauge shift cannot change the verdict |
| S11 | K-SCI2 | Sound | G-RUNG-491 per-balance admission; GF-76 Bi_m ≤ 0.01 gives 0.76% < 1%; `UniformTSpatialSpecies` cites §16.4 (rule 3) |
| S13 | K-SCI1 | Sound | Spinodal row and `FCHEM-RUNG-SPINODAL-UNREGULARIZED`; −D Fick Nyquist rates and the CH fastest mode recomputed |
| ED-01 | K-DATA | Sound | `AffineOverPositiveAffine` certificate, `PositiveLowerBoundProof`, interval B&B for bilinear forms (9/16 = 0.5625 at (0.75, 0.75) above both vertices); `FCHEM-DATA-COMPOSITION-ENCLOSURE` |
| ED-02 | K-STAT | Sound | Capped-IPCW tilt and original-population bounds recomputed: complete-case 0.0911 against population 0.250; bounds 0.0674 + 0.26·{0.01, 0.81} = [0.070, 0.278] (the [0.070, 0.279] beside it is the stated simulated draw) |
| ED-03 | K-STAT | Sound after cross-note | Reveal-order monitor; P(≥ 9 misses) = 0.9991446; INV-CLM-81's filtration-valid guarantee now names its check (K-STAT A6) |
| E01 | K-ENG | Sound | One boundary per job: 512 + 256 = 768 MiB retained in a 1,024 MiB contract; the per-attempt defect splits charge |
| E02 | K-ENG | Sound | Minimal build-runner qualification keeps BD-183 (availability) and BD-606 (host qualification) acyclic; BD-008/BD-009 probe workspaces kept (rule 14) |
| E05 | K-ENG | Sound | Retry resolves the idempotency key at the committed head regardless of ACK delivery; G-GYM-100's ACK-loss fixture counts evaluations 1, 0, 0 |

**All other hunks** were reviewed the same way. Corrections the consolidator applied (each verified first):

- **E19 / X01 (rules 2 and 14).** §37.6 named A03/SRP's reduced-process chain as the first scientific consumer of
  `fchem.cap.sens.*`, against rule 14 and K-SCI1's note 7. Now: "First scientific consumer in M3: A01's model compiler
  (§28A.1; R6X review, X01), whose compiled constrained-swelling tangent and adjoint operators use this product; then
  A03/SRP's …". The §56.6 M3 row reads the same. The failed-criterion sentence was reflowed. No ID or edge change.
- **K-STAT partition (reviewer findings A1–A15, all applied):**
  - A1: the §10.3 mapping of `CalibrationAssessment` states onto §54.0 rule 7 fields, with invalidation returning to
    `Unassessed` (INV-WEDGE-03; R02).
  - A2: ED-05 df 16 → 18 in §25.7, G-GYM-80, G-GYM-80† and BD-501. The 24 coupon means less 4 chamber blocks, F
    and T × F leave 18; the reason is stated.
  - A3: the nonexistent `ScoringTransform` → "its `scored_distribution` mode" (§34.7 and §36.8 rows).
  - A4–A5, A8, A13: thresholds and power wording (X05 fixture requirement and paired bound; drift power 0.995400;
    ED-22 known-variance normal power with the t-test values 0.2951 / 0.8464; G-GYM-510 paired bound).
  - A6–A7: INV-CLM-81 names G-CLM-07 (b) as the check; G-CLM-07 (c) has per-fixture statuses.
  - A9: "independent marker(s)" → "discriminating marker(s) (§9.5)".
  - A10–A12: the ED-19 confusion set on INV-CLM-12; BD-506 never enlarges an `IdentifiedSet`; the G-DATA-71
    episode-level block (`SelectionEpisodeId`).
  - A15: style.
- **K-DATA partition (reviewer findings A1–A14, all applied):**
  - A1: BD-552 `EquivalencePurpose` names aligned with §30.8.
  - A2: the `StateEffect` struct that `ProtocolCard::state_effect` referenced was missing; added after the §24.3
    enum.
  - A3: G-DATA-12 thresholds with computed values.
  - A4: rule 15 wording in §37.6 X08.
  - A5: G-GYM-533 replay scope.
  - A6: G-PROT-03's refusal code (`FCHEM-PROT-NO-PHYSICS`).
  - A7: the four measured-only cards in G-PROT-03†, BD-086 and App. K PD-442.
  - A8: the §26.2 `protocol.run` row and BD-112.
  - A9: KILL-GYM-530†.
  - A10: "validated nonlinear enclosure (such as interval B&B)" in ADR-090, G-DATA-90† and BD-554.
  - A11: the R03 citation at §31.8.
  - A12: the §36.2 seed-row reference.
  - A13: A02's ED-01 citation.
  - A14: the §26.5 paragraph and the §51.2 line split.
- **Provenance.** Bare item IDs in code comments became `(R6X review, <ID>)`: ED-02, S11, ED-06, ED-19, ED-18, ED-04,
  ED-24, X02, ED-23 (three), ED-08 (two), ED-15 (two). Overlong comment lines were split.
- **Style.**
  - Every R6X-new line over the wrap limit was rewrapped (`linelen2.py`: 0 remain).
  - Every new mid-paragraph fragment was reflowed (`frag2.py`; 3 remain, all deliberate: one precedes a
    `**DERIVATION` head, one is a sentence end before a separate paragraph line, one is the generated glossary
    comment).
  - Formulas, backtick spans and `0.5 + 0.5·(1 − e^(−1,800/7,500)) = 0.607 < 0.9` are kept on one line.
- **Residue of K-ENG's note.** The repository tree in §44.1 still said `AGENTS.md` "carries a copy of RULE 1.1 once
  the owner rules"; it now reads "restates RULE 1.1 under the OPEN-OWN-02 default; BD-070 updates it to the ruling",
  matching §53.2 and AGENTS.md's RULE 1.1 section.

**Log-versus-plan discrepancies (logs are historical; the plan governs; no plan change needed):**

- K-STAT log §1 uses 21 draft identifiers the plan does not use; the plan carries each concept under its final name.
  Examples: `AsAssignedPolicyEffect` → `AsAssignedPolicy`, `FirstCrossingByTime` → `FirstCrossing`,
  `ErrorCorrectedProperRule` → `ErrorCorrectedScore`, `Miscalibrated` / `NotCalibratable` → `Contradicted` /
  `InsufficientlyInformative`, `ScoringTransform` → `scored_distribution`.
- K-STAT's log gives ED-05's df as 16; the plan now says 18 (A2).
- K-STAT's log lists earlier ED-20 refusal codes; the plan's §29.6 codes govern.
- K-SCI2's note 4 says §16.8 does not cite §9.7; the plan cites §9.7 only where a durability endpoint forecasts a
  crossing time, which is what rule 10 asks.
- K-DATA's ED-16 row lists §35.2, which was not edited; the ED-16 text is in §35.4 (a bold sub-heading).

## 2. Decidability check

Recomputed with `python3 -I $TMPDIR/c-r6x/dec_core.py` (numpy 2.5.4, scipy 1.18.1), plus this pass's reviewers'
scripts (`rv-stat/verify2.py`, `rv-data/ed09.py`, `rv-data/fixes.py`). Column (iii) names where the plan states the
rule. Every row passes.

| Test (item) | (i) Defect → fails | (ii) Honest → passes | (iii) Plan states the rule | Recomputed |
|---|---|---|---|---|
| CGR-05 requalification (R04) | Tightening a 500-run, p = 0.01 gate to K > 5 fires at P = 0.3840 | Registered K > 11: false fire 0.0052080443, detection at p = 0.03 0.8193 (K > 12: 0.7362); 1,000-seed arm 0.0069 / 0.9881 | §48.13 CGR-05 | Exact binomial: match |
| PD-452 decade rule (R04) | 1e-15 bound against a 1e-14 enclosure refuses | 1e-13 ≥ 10 × 1e-14 passes | §48.13 | match |
| GF-82 (R03 / X07) | w = 0.7 needs Q = 97.5 | w ≤ 0.4 caps Q at 60 | §38.5 | match |
| ED-21 stopping labels (R02 / ED-21) | A single miss read as disproof | se 0.1782; miss at 0.5 0.1987; CI [−0.149, 0.549] and [−0.449, 0.249] stay `Inconclusive`; fire probabilities 0.00103 / 0.0250 / 0.391 | §54.0 rule 7 | match |
| S01 constrained swelling | PD-410 mixing-only μ: no root at χ = 0.4 | ν = 100: J free 6.442265, constrained 3.027930, σ₁ = −ΠJ = −2.0103 MPa; ν = 400 likewise | §12.3, App. E.22 | match |
| S02 moduli (PD-411) | G₀/J = 0.125G₀ at J = 8 | G₀J^(−1/3) = 0.5G₀; G₁₃ − G₃₁ = 0.663919 = Π | §12.3, G-RUNG-53 | match |
| CG0-05 (S06) | PD-412 6.907755 (ln 1000), PD-413 0.405465 (ln 1.5) | Gibbs-derived reverses with c°: residual 0; min (r_f − r_r)·ln(r_f/r_r) over 1e5 pairs ≥ 0 | §48.3, §48.13 arms i, ii | match |
| CG0-06 (c) (S07) | 1e-12·\|G\| tolerance moves from 1e-7 to 1 under a gauge shift | Extensive tolerance 1.2495e-7 at 50 mol, invariant; V and p ensembles reach their own optima | §48.3 | match |
| CG3-61 (S08) | ν_e − μ_e read as b₁ | b₁ for tree, triangle, two triangles, K₄, self-loop = 0, 1, 2, 3, 1 | §17.7, §48.6 | match |
| Moving-domain kinematics (S09) | Fixed-domain loss 1 − 1/J (0.3333, 0.5000) | J^(2/3) scaling 1.5874, 4.0000; no-advection L2 1.4128 | §16.4, App. E.13 | match |
| Spinodal (S13) | −D Fick: Nyquist rates 2,021, 8,085, 32,341 grow | CH q* = 22.3607, fastest k = 4; GF-51 Γ = −0.1 | §12.3, G-RUNG-51 | match |
| GF-73 rare events (S15) | Biased clock: MFPT 10.5601, rate overstated 3.455× | MFPT 36.4835/D; D = 10 gives ratio 10.000000; Kramers 11% off; ⟨e^(βV_b)⟩ = 3.4933 over the well gives 36.889 (1.1%, inside 5%) | G-RUNG-66 | match |
| S16 MD conventions | Undeclared convention | Madelung/2 = −1.418648; √(2/300) = 0.0816 | §17.1, §48.5 | match |
| GF-74 (S03) | Monotone-in-rate law misses by ≥ 0.233916 (8.16%; min–max 8.89%) | W = 1.739533, 2.866357, 2.398524 at v = 0.01, 0.3, 10; energy closure ≤ 3.7e-16 | G-RUNG-62 | match |
| GF-75 (S04) | DSC ratio as integrity: 0.60 in both worlds | Orthogonal integrity observation separates 1.0 and 0.0 | G-RUNG-61 | match |
| S05 hazard identities | Time-scaled hazard misread | F(60) = 0.864665 both ways; S_c 0.223130; X_cλ(60) 0.767456 against X_λ(120) 0.824410 | §16.8 | match |
| GF-76 (S11) | Lumped at Bi_m = 0.02: 1.51%; 0.05: 3.71% | Bi_m ≤ 0.01: 0.76% < 1% | §20A.2, G-RUNG-491 | match |
| GF-77 (S12) | Variable mass shift 648.109; C_v enthalpy 420.272 (offset 60.000) | 227.357; 172.305; −4.020; p 385.909; V 480.272; 351.545 | §20A.2 | match |
| S14 evolving state | Recoverable-energy reading of residual strain | Residual strain 0.1, stored 0.01 booked | §20.4, CG0-80 (iii), G-RUNG-60 | match |
| S17 PCM | Single population | X(60) = 0.6321, 0.5713, 0.3199; ratio 1.98 | §16.8 | match |
| S18 durability regimes | Bulk fit extrapolated: 1.95× at 23 °C | φ 2.308 / 3.033, η 0.425 / 0.328; E_app 64.0 kJ/mol; η = 0.9 needs φ ≤ 0.584 | §39.3 | match |
| S19 wet contact | Dry scaling | Stefan R⁴ ×2 → 16; Kendall R^1.5 ×2 → 2.828 | §12.2, G-RUNG-492 | match |
| S20 / X03 | Bulk-only kinetics | 0.153518 at 10 s, 0.632121 at 60 s; X03 0.285064 / 0.104869 | §16.8 (citing §26.6, §27.4) | match |
| X04 cure profile | Mean cure 0.388 hides 71.1% below 0.5 | Surface 0.933, substrate 0.156; misses 0.232, 0.545 | §20A.2, §20A.7 | match |
| ED-02 IPCW | Normalized capped IPCW reverses the ranking (0.250000 vs 0.138889) | Uncapped 0.361111 / 0.250000; bounds [0.150000, 0.550000], [0.083333, 0.483333] | §10.2, G-DATA-70 | match |
| ED-03 monitor | Reveal order: P(≥ 9 misses) = 0.9991446 | Filtration-valid order holds the false-alarm bound | G-CLM-07 | match |
| ED-05 strata | df 16 or pseudoreplicated | 18 df for F and T × F (rank computed) | §25.7, G-GYM-80 | match after A2 |
| ED-09 Prony recovery | Single-node fit ≥ 10.5% and 0.17 | 1.55% and 0.0261; weights to 1.6e-15; diff 4.44e-16 | G-DATA-12 | match after A3 |
| ED-22 power | t-test reading | Known-variance normal power; t test on 18 and 9 df 0.2951 / 0.8464 | §25.7 | match after A8 |
| E01 / G-SUB-100 | Per-attempt groups: 256 MiB in the new boundary, 512 MiB elsewhere | One boundary keeps 512 + 256 = 768 MiB | §46.6 | match |
| E02 / G-SUB-100 build | Two 70 MiB descendants: 140 MiB against a 128 MiB request; nine admissions past an eight-slot cap | 60 MiB honest build exits 0; unqualified path starts no script | §46.1, §21.3 | match |
| E03 / G-SUB-09 saturation | 2,048 retained 64 KiB captures = 131,072 KiB; inline fallback | At most 1,152 KiB retained, the other 2,030 refused or backpressured | §46.7 | match |
| E04 / G-SUB-100 host | 16 eligible CPUs (800,000 CPU-µs in 50,000 µs); 9 kernel tasks on an 8-task grant | At most 8 CPUs; the ninth task refuses | §46.7 | match |
| E06 / G-SUB-104 | A flipped middle byte or a published short variant accepted | All 45 unpublished-tail cuts recover two records; 132 / 132 published short variants refuse | §42.8, §46.4 | match |
| E11 / G-WK-100 | A paused 64 MiB frame still needs 33,554,368 bytes | Reserved control lane observes cancel | §43.2 | match |
| E16 / G-PORT-102 | Per-bead non-regression rejects all 21 nine-unit solutions | A = 1 gives 10; A = 2 improves to 9 with d at 4, 5 or 6 | §56.7 | match (enumeration) |
| E18 / G-PORT-102 | One owner held 504 h for a one-hour ruling | 503 owner-hours released from hour 1 | §54.16 | match |
| E19 / G-GYM-102 | Wrong-sign adjoint: inner product −16 | JVP 8; duality 32 = 32 | §37.6 | match |
| E20 / G-SUB-104 restore | Budget reset to 120 | Spend 40 + 20 restores 60 spent, 60 remaining | §29.7 | match |

The K-STAT and K-DATA tables in their logs were re-run by the reviewers and spot-checked by the consolidator (ED-05
rank, ED-09 off-grid fixture, ED-02, ED-03); ED-05, ED-09 and ED-22 matched only after the corrections above.

## 3. Reconciliation rules 1–17

| Rule | Owner | Holds | Evidence |
|---|---|---|---|
| 1 Proposition-typed evidence | K-GOV | Yes | §48.12 four dimensions and 13 seed rows (§49.4); exact-evaluation sentence once (§48.12 `constitutive-evaluation`); X01's compiler emits obligations under it; ED-09's Prony row and S16 cite it |
| 2 Constrained thermodynamics | K-SCI1 | Yes | §12.3 modulus/tangent rows (S02) and spinodal row (S13) by K-SCI1; species-conservation row by K-SCI2 (S10); X01's swelling demonstration consumes them |
| 3 Film transport | split | Yes | §16.4 kinematics, App. E.13, E.22 (K-SCI1, S09); `MobileSpecies`, §39.2 and §20A reductions (K-SCI2); `UniformTSpatialSpecies` cites §16.4 by citation (§20A.2) |
| 4 Passivity and energy | K-SCI2 | Yes | G-RUNG-62 (S03), G-RUNG-60 and CG0-80 (iii) (S14); CG0-05/06/09 by K-SCI1; §28A.1's X01 cites the evolving-state rule, which now exists |
| 5 Partial identification | K-STAT | Yes | `IdentifiedResult` in §26.6, decision invariance in §27.4; S04, S17, S20, ED-09, ED-17, ED-19 cite them; no new set-valued type |
| 6 Action set and VOI | K-STAT | Yes | `ExperimentActionKind` defined once (§27.4); ED-23 (§24.3) and ED-24 (§8.4, §23.1) register by citation; X06 cites the set and X05 |
| 7 Feasibility states | K-GOV | Yes | Four states and G-GYM-50 in §38.5; `InfeasibilityCertified` cites §31.8 and G-DATA-90 (ED-01) |
| 8 Status vocabulary | K-GOV | Yes, after fix | ED-11's states are now scoped labels on §54.0 rule 7 fields (A1); E20 uses integrity and coverage ("a restored withdrawal remains in force") |
| 9 Threshold changes | K-GOV | Yes | §25.7 ED-22 cites "requalification under CGR-05 (§48.13; R6X review, R04)" |
| 10 Calibration and delayed outcomes | K-STAT | Yes | ED-12 extends §9.7's conforming-prognosis definition; §16.8's S05 identities stay separate and cite §9.7 only for a crossing time |
| 11 Selection | K-STAT | Yes | G-RUNG-140 design, month-9 family and seals intact; `SelectionEpisodeId` is the sampling unit (G-DATA-71 after A12) |
| 12 Experimental units | K-STAT | Yes, after fix | §25.7, BD-501, INV-GYM-80, G-GYM-80 share one hierarchy; df corrected to 18 (A2) |
| 13 Spec compiler | K-GOV | Yes | BD-600 stays at M0 with BD-017, BD-016; E16 classifies edges through it (§56.7); BD-109 → BD-675 recorded as `policy` |
| 14 Engineering state machine | K-ENG | Yes, after fix | BD-183 / BD-606 roles kept, no cycle (`check_beads_dag.py`); BD-008/BD-009 probes kept; E19 now names X01 as first scientific consumer (§1) |
| 15 Archive evidence | K-DATA | Yes, after fix | ED-16 qualifies evidence by properties and acquisition mode (§34.6, §35.4); X08 in §37.6 now says so (A4) and cites E09's trust root (§47.6) |
| 16 Integration order | K-GOV | Yes | §54.15 DESIGN mapping onto existing milestones; G-GYM-40 arm (p) seven-link trace; one Part 0 rule (§0.7 "A safeguard states its scope"); no parallel ladder |
| 17 Cross-partition edits | all | Yes | Every note is listed in §4; no integrator edited another's owned text except where a note asked and the owner had finished |

## 4. Cross-integrator notes

**Takeover hunks (the first C-R6X agent's diff).**

- **T1, §48.12 `algebraic-identity` row (K-SCI1 note 1 → K-GOV).** Kept. The row now reads "per-reaction K_c(ΔG°, c°)
  under the declared rate convention, and Wegscheider cycle affinity (CG0-05 (i), (ii); R6X review, S06)", the
  note's exact text, matching CG0-05 in §48.3.
- **T2, §48.13 TOML (K-SCI1 note 2 → K-GOV), two hunks.** Kept. `[gate."G-VV-CG0-05".arm."i"]` (bound 1e-10, planted
  residual 0.405465 = PD-413's ln 1.5, PD-412 6.907755) and `.arm."ii"` (Wegscheider, "necessary, not sufficient"),
  following §48.13's one-entry-per-arm rule. Both planted values recompute.
- **T3, §53.2 OPEN-OWN-02 (K-ENG note 2).** Kept. "This repository's `AGENTS.md` restates it as RULE 1.1 under the
  default (binding, no chains), and BD-070 updates that section to the ruling or marks it 'default governs'" matches
  AGENTS.md (its RULE 1.1 section) and BD-070. Residue in the §44 repository tree was fixed (§1).

**K-SCI1 notes.**

1. → K-GOV, §48.12: applied (T1).
2. → K-GOV, §48.13: applied (T2).
3. → K-SCI2, G-RUNG-52 fixed domain: applied by K-SCI2 ("fixed domain inside its declared swelling-strain bound";
   BD-353 likewise).
4. → K-SCI2, E.13 closing clause: applied by K-SCI2 (§39.2's stoichiometric amount balance); the kinematics sentence
   is unchanged.
5. → K-SCI2, SRP 1-D film kinematics: applied in §20A.5 ("…or a fixed-domain swelling-strain bound with its reported
   error, else `FCHEM-RUNG-TRANSPORT-KINEMATICS`").
6. → K-SCI2, S14 referent: CG0-80 arm (iii) and G-RUNG-60's evolving-state arms exist.
7. → K-ENG, E19: the plan contradicted it. §37.6 and §56.6 named A03/SRP as the first consumer. Corrected by the
   consolidator (§1); rule 14 holds.
8. → K-GOV, R01: no edit needed; X01's obligations and S16's `convention-undeclared` are typed under §48.12.
9. → consolidator, S15 scripts: only the `s15b.py` numbers are in the plan; recomputed (§2, GF-73).

**K-SCI2 notes.**

1. → K-SCI1 note 6: confirmed (above).
2. → K-SCI1 notes 3–4: confirmed (above).
3. → K-SCI1 note 5: confirmed (above).
4. → K-STAT, rules 5 and 10: confirmed. S04 and S20 cite §26.6 and §27.4, S17 only the refusal path, X03 cites
   `CompatibleHypothesisSet`. The note's §9.7 sentence is imprecise (§1 discrepancies), but the plan meets rule 10.
5. → K-DATA, undefined IDs: resolved; `check_plan_ids.py` reports only the 21 provenance aliases present at R6
   (§9).
6. → K-ENG, X04 annex: confirmed in §20A.5 (KILL-GYM-05's annex benchmark, with robust no-update control as a second
   baseline). The KILL-GYM-05 row is unchanged.
7. → K-GOV: no edit needed.
8. → consolidator, recount: done (§7). KILL-RUNG-61's date is unchanged; it also decides S17 and S20.

**K-STAT notes.**

1. → K-DATA, ED-10 cross-references in §34.7 and §36.8: applied by K-DATA, with the wrong type name
   `ScoringTransform`; corrected to the `scored_distribution` mode (A3). ED-23 and ED-24 cite §27.4's
   `ExperimentActionKind` (lines with `CalibrationStandardOrBlank` and `DestructiveAssayWithDescendants`). ED-09 and
   X06 cite §26.6 and §27.4.
2. → K-SCI2, rules 5 and 10: applied (see K-SCI2 note 4).
3. → K-SCI1, A01 row: confirmed. The row keeps ED-17, X02, X05, ED-23 and ED-24 beside X01's compiler clause (checked
   against `d81362f`; no concurrent-write loss).
4. → K-GOV, ED-11 and ED-22:
   - ED-11's alignment with rule 7 was claimed but absent from the plan. The consolidator applied it (A1), the
     owner having finished.
   - ED-22's CGR-05 citation is present.

**K-DATA notes.**

1. → K-STAT: applied, with the A3 type-name correction.
2. → K-ENG, X08 against E20: confirmed. §29.7 and ADR-119 keep redistributable decision-level capsules distinct from
   E20's access-controlled recovery archives. Contributed executables qualify through §47.6's trust root and §33.7's
   rights (G-GYM-533, KILL-GYM-533†).
3. → K-GOV, rules 1, 7 and 8: confirmed. The missing R03 citation at §31.8 was added (A11).
4. → consolidator, counts: done (§7). App. K, §29.6 (229 canonical codes) and the totals match.

**K-GOV notes.**

- → K-SCI1, S16 and X01 cite §48.12 without restating it: confirmed.
- → K-STAT, ED-22 and ED-11: ED-22 confirmed. ED-11 was not applied, so the consolidator applied it (A1).
- → K-ENG, E16, E18 and E20:
  - BD-600 keeps BD-017 and BD-016, with no new edges.
  - E20 uses the shared status fields.
  - BD-068's deps include BD-067.
  - All confirmed.
- → K-DATA, ED-01 and ED-09: confirmed (§38.5 cites §31.8 and G-DATA-90; the Prony seed row states the separate
  empirical permission).

**K-ENG notes.**

- → K-GOV, R02 and ED-21: confirmed. §29.7 says "a restored withdrawal remains in force, and missing coverage cannot
  be filled from an older grant".
- → K-GOV, R06 and ORDER (K-GOV had finished):
  - §54.16 consumes BD-600 and ADR-117, and BD-601 keeps its dependency.
  - BD-109 → BD-675 is classified `policy` in §56.7 item 2 and counted in §56.1, so the BD-600 compiler emits it from
    the bead table.
  - The §53.2 sentence was applied (T3).
- → K-SCI1, X01: applied by the E19 correction (§1). The compiler's forward/backward checkpoint and law-closure link
  is in §37.6's TARGET.
- → K-DATA, X08: confirmed (above).

## 5. Presence check (concurrent-write losses)

- `presence.py` read every `| <ID> |` row in the six logs and checked that the plan still carries an R6X citation for
  that item anywhere, in each claimed section, and in each claimed BD row.
- All 80 items are cited.
- Section-level misses were triaged with `sect_changed.py`, which compares each claimed section against PLAN_R6. Every
  miss has one of four explanations:
  - The log lists the section as a residue-sweep "consistent / no change" site, not an edit:
    - S06: §0.2, §48.0;
    - S07: §20A.3;
    - S08: §39.4, §15.2;
    - S19: §7 BET-10;
    - ED-01: §13.4 (moment bounds, unrelated) and BD-562;
    - ED-16: §9.6, in a decidability statement.
  - The log says the section was verified, not edited: ED-01 §31.6 (the exact rationals).
  - The edit sits in a subsection or table row the script attributes to a parent heading:
    - S04: §12 and §20 (the "Conditional: capsule damage" row changed against R6);
    - ED-16: §35.4, a bold sub-heading.
  - The citation sits in the gate row, not in the prose section the log names: the K-ENG §50.x rows (G-SUB-01,
    G-SUB-09, G-SUB-100, -101, -103, -104, G-GYM-100, -102, G-WK-06, -100, -101, G-PORT-102). Each of those rows
    differs from R6, and each of K-ENG's prose sections carries its own citation.
- No claimed edit was lost.

## 6. Coverage spot-check

`r6x_coverage.py`: items = 80, logs = all six, no missing disposition, no missing citation, exit 0. Sample:
`random.seed(66)` → positions [9, 12, 31, 32, 37, 39, 55, 57, 63, 71] → S03, S06, ED-05, ED-06, ED-11, ED-13, E05, E07,
E13, X01.

| Item | Normative rule | Executable acceptance test | Residue |
|---|---|---|---|
| S03 | §16.9 "Energy, not monotonicity" bullet | G-RUNG-62 with GF-74 (monotone-law miss ≥ 0.233916) and its † row | `monotone in rate`: 0 hits |
| S06 | CG0-05 (i) per-reaction K_c, (ii) Wegscheider; §19.1 | CG0-05 rows, §48.13 arms i/ii, PD-412/413; BD-144 | `k_f/k_r`, `Gibbs-derived reverses`: only correct uses |
| ED-05 | §25.7 `ExperimentalUnitHierarchy`, factor-specific strata | G-GYM-80 and † (18 df), INV-GYM-80, BD-501 | old df 16: 0 hits after A2 |
| ED-06 | §25.7 `DeviationStrategy` bound to the estimand | G-GYM-80 swapped-runs fixture (`AsAssignedPolicy` RMSE 1.0000); §35.1 sheet | post-hoc exclusion: none |
| ED-11 | §10.3 `CalibrationAssessment`, mapped onto rule 7 | G-CLM-07 (c) and †; INV-CLM-15; BD-158/159 | `Calibrated{n, coverage}`: 3 hits, all naming what is replaced |
| ED-13 | §30.8 immutable versioned IDs and explicit migrations | G-ID-90 and †, INV-ID-90, BD-552 | `versioned ID identical`: 0 |
| E05 | §42.8 Recovery and item 5 Retry | G-GYM-100 ACK-loss fixture (evaluations 1, 0, 0); App. J | `acknowledged prefix`: 0 |
| E07 | §42.8 item 2 shielded finalizer, `FinalizationPending` | G-GYM-100 100 ms deadline stall fixture | none |
| E13 | §43.4 production runtime arm of G-SUB-09 | G-SUB-09 production arm (planted parking behavior fails) on BD-183/BD-606 | none |
| X01 | §28A.1 A01's model compiler | G-GYM-43 arm (c) planted-drift battery; §56.6 M3; first consumer of §37.6 (after the E19 fix) | none |

All ten: REFLECTED.

## 7. Counts

Counted from the text by `count_r6x.py` and `count_ext_r6x.py` (`$TMPDIR/c-r6x/`). Every stated count now matches
("BAD: none"). The integrators left summary counts to this pass (brief: "No summary-count edits"). This pass corrected:

- the App. K preamble and family headers: total 1,413 → 1,519; BET 35 → 46, INV 162 → 166, G 252 → 264, KILL
  72 → 82, GF 28 → 36, PD 134 → 184, FCHEM 256 → 267;
- §50.0 and §51.0: 252 (174 outside G-VV) → 264 (186);
- §29.6: 79 + 139 = 218 → 80 + 149 = 229;
- the glossary: 147 → 148;
- the Part VIII and Part IX maps, including 257 → 258 beads;
- the §56.1 FACT line (rerun after R6X: 258 beads, 673 edges);
- the §0.6.1 line count.

| Count | Stated | Counted |
|---|---|---|
| App. K total / unique | 1,519 / 1,519 | 1,519 / 1,519 |
| App. K families | GOAL 27, NONGOAL 9, NS 11, BET 46, INV 166, NL 13, G 266 (+2 aliases), KILL 82, ADR 85, OPEN 133, FD 35, RISK 26, UA 36, J 13, TASK 14, PROT 37, SR 10, W 7, DUR 5, ER 4, GF 36, PD 184, MVC 3, NULL 4, FCHEM 267 | same |
| §50.0 gates | 264 (186 outside G-VV), each area row | same |
| §51.0 kills / Part VIII map | 82 | 82 |
| §53.0 OPEN | 133 (114 technical + 19 owner); per area 19, 18, 20, 22, 14, 12, 9, 19 | same |
| §53.2 owner packet | 19 | 19 |
| §29.6 refusal codes | 80 + 149 = 229 canonical; 6 named and 32 numeric aliases; App. K FCHEM 267 | same |
| Glossary | 148 terms; 5 †, 68 ⁺ | same |
| §48.0 / §48.14 | 74 gates (CG0 13, CG1 6, CG2 11, CG3 13, CG4 5, CG5 5, CGX 8, CGR 9, CGO 4); live 29 / 47 / 64 / 74 at M0–M3 | same |
| Part VIII map | 74 CG gates, 184 PDs, 14 M0 rows, 186 / 264 gates, 82 kills, 26 risks, 10 stories, 16 §49.3 rules, 13 seeds | same |
| Part IX map, §55.1, §56.1 | 41 WPs; 258 beads (17 / 72 / 95 / 74), 673 edges | same; `check_beads_dag.py` 258 / 673 |
| §0.6.1 R6X churn | 15,288 → 16,864 → 16,904 | `wc -l` 16,904 |

R6X minted 106 App. K IDs (`PLAN_R6` against now): BET 11, INV 4, G 12, KILL 10, GF 8, PD 50 (PD-410…459), FCHEM 11.
It also minted one bead (BD-675) and two edges (BD-675 → BD-084, BD-109 → BD-675). None was removed.

**§0.6.1 and the version row.**

- R6X row added before R7:
  - the external deep review of PLAN_R5 (v0.6) by a GPT-family model;
  - the six integrators with model families, then this consolidation (Claude);
  - 80 = 71 items (7 R, 20 S, 24 ED, 20 E) + 8 extensions + the integration order;
  - per-integrator dispositions from the logs (74 applied, 6 with correction: K-SCI1 9 / 1, K-SCI2 10 / 3, K-STAT
    14 / 1, K-DATA 12 / 0, K-GOV 9 / 0, K-ENG 20 / 1), the IDs minted;
  - churn PLAN_R6 15,288 → 16,864 → PLAN_R6X 16,904; beads 257 → 258, edges 671 → 673.
- R7 stays "Pending".
- The header names PLAN_R6X (frozen by the lead) and the `R6X_K-<area>_LOG.md` logs.
- Version row: 0.8, incorporating R1–R6, R3X and R6X.
- No §0.3 "R6X blocks" bullet was added, because R4–R6 have none either; the blocks are in the brief.

## 8. Residue sweep

`residue.py` ran the 26 patterns from the marching order against the whole plan. Each hit was read. None is true
residue.

| Pattern | Hits | Disposition |
|---|---|---|
| R01 nearest variant as evidence class | 1 | §48.12's prohibition itself |
| R02 ratchet forbids withdrawal | 0 | — |
| R03 no positive control ⇒ unsatisfiable | 0 | — |
| R04 tightening is free | 0 | — |
| S01 μ without p·Ω | 1 | App. E.22's correct μ = ∂W/∂C + Π·v |
| S02 modulus rescaled by J | 5 | PD-411 statements and the correct G₀J^(−1/3) |
| S03 monotone in rate | 0 | — |
| S04 DSC ratio as intact fraction | 3 | PD-421, INV-RUNG-490, GF-75 (the defect named) |
| S06/S07 k_f/k_r = K, cycle-only, 1e-12·\|G\| | 2 | CG0-80 cycle text (correct); TOML arm ii "necessary, not sufficient" |
| S10 every species conserved | 1 | BD-353's scoped property test (no booked reaction) |
| S11 Biot as uniformity proof | 0 | — |
| ED-01 polytope vertices | 0 | — |
| ED-02 capped IPCW population | 9 | All state the refusal, the bound or the uncapped recovery |
| ED-03 reveal order without filtration | 9 | All state the refusal (PD-431, INV-CLM-81, G-CLM-07) |
| ED-04 zero VOI ⇒ infeasible | 1 | §27.4's "only when … conditionally irrelevant" (the corrected rule) |
| ED-11 `Calibrated{n, coverage}` | 3 | The replacement statement; line 1060's `Calibrated {by: ModelSource}` is a provenance variant, unrelated |
| ED-13 versioned ID identical | 0 | — |
| ED-15 provisional non-commercial default | 4 | All say "never non-commercial" or name the defect |
| ED-16 no new lab ⇒ no validation | 0 | — |
| ED-21 miss as disproof | 1 | §0.7's rule that forbids it |
| E01 per-attempt cgroups | 0 | — |
| E02 jobs-only caps as hard envelope | 0 | — |
| E05 acknowledged prefix | 0 | — |
| E10 update-ref onto checked-out branch | 2 | FACT probe record and the corrected transaction |
| E15 interval union as the only check | 0 | — |
| E16 every task starts no later | 1 | The scoped statement ("applies only under …") |

Extra sweeps:

- The old E19 first-consumer wording: 0 hits after the fix.
- `ScoringTransform`: 0.
- ED-05 "16 df": 0.
- The §44 AGENTS.md copy line: fixed.
- The ED-02 bounds 0.278 / 0.279: consistent (expectation against a simulated draw).
- Long lines and new fragments: as in §1.

## 9. Checker outputs

```text
$ python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
defined=1816 referenced=1743 undefined=21 dup_in_K=0
  (the same 21 provenance aliases as PLAN_R6: AN-001 BET-1 BET-2 BET-7 G-FC-4 GF-1 NL-1 NL-4 NL-8 OPEN-GYM-1
   OPEN-OWN-LAB OPEN-OWN-RIDER UA-1 … UA-9)
beads=258 edges=673 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []
exit=0

$ python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md; echo exit=$?
...
BD ids cited in Part IX but missing []
largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']

ALL OK
exit=0

$ python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md \
    COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews
entries=99 logs=['I-A', 'I-AR', 'I-D', 'I-EP1', 'I-EP2', 'I-S1', 'I-S2']
owner logs not yet written: []
no disposition in owner log (0): []
no R3X citation in plan (0): []
exit=0

$ python3 -I planning/tools/r6x_coverage.py planning/reviews/R6X_deep_review_external.md \
    COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews; echo exit=$?
items=80 logs=['K-DATA', 'K-ENG', 'K-GOV', 'K-SCI1', 'K-SCI2', 'K-STAT']
owner logs not yet written: []
no disposition in owner log (0): []
no R6X citation in plan (0): []
exit=0

Code fences: 114 fence lines, balanced (even, alternating open/close).
Plan: 16,904 lines.
```

`check_beads_dag.py` was not modified: no integrator left a claimed check that the code does not run.

**Hand-off.**

- Not committed.
- The lead freezes `PLAN_R6X` from this state.
- Open risks:
  - The logs keep draft identifiers (§1).
  - The §56.6 M3 sensitivity row lists WP-26 and WP-40 but not WP-41, A01's package. This is a draws-on question
    for the next review; `check_beads_dag.py` passes as is.
- Next: R7 convergence reviews.

PASS C-R6X DONE planning/reviews/R6X_CONSOLIDATION_LOG.md
