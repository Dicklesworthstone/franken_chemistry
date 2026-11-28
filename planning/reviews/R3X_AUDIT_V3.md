# R3X second-pass audit: V3 (S01–S12, Part VIII)

Auditor V3, under `R3X_AUDIT_BRIEF.md`. The plan is `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (byte-identical to
`snapshots/PLAN_R3.md`), and line numbers refer to it. Entries owned:

- S01–S12 of `R3X_deep_review_external.md`;
- Part VIII: the Stefan counterexample, its independent energy check, and "corrections and checks that should
  survive".

Integrator logs read: `R3X_I-A_INTEGRATION.md` (S01), `R3X_I-S1_INTEGRATION.md` (S02–S09, Part VIII) and
`R3X_I-S2_INTEGRATION.md` (S10–S12). R4-cc_4-01…10 are treated as known. R4-cc_4-02 (BD-400/403/404 shelving, and
KILL-RUNG-61/KILL-DUR-60 firing only at the M4 exit) bears on S10 and S12 and is cited there, not re-reported.

Helper scripts are in `$TMPDIR/V3/`:

| Script | What it checks |
|---|---|
| `stefan.py`, `ledger4.py` | Two-phase Stefan problem, by bisection and Brent, plus quadrature of the explicit fields |
| `swell_diff.py` | Hong/Flory–Rehner swelling by direct energy minimisation; Darken factor |
| `ia_checks.py` | I-A's process numbers and the survivors |
| `gf41.py` | GF-41 under a heated mould |
| `appk.py` | App. K duplicates and counts |
| `uniq.py`, `check_audit.py` | Every "exact old text" below occurs exactly once, and no two overlap |
| `sweep.sh` | The residue sweep |

New IDs proposed (all grep-free in the plan):

| ID | Meaning |
|---|---|
| G-RUNG-140 | Route-to-product chain endpoint validation |
| PD-220 | A split leaks a route cluster |
| PD-221 | The formulation-only baseline sees the route |
| PD-222 | Rear-boundary heat booked as sensible storage |
| PD-223 | A high-strain surrogate is served at an unvalidated compression level |

No new bead IDs are proposed. Existing beads' "Done when" are amended, and App. K regenerates at integration (its
preamble).

## 1. Verdict table

| Entry | Verdict | Where it landed (§ and IDs) | Acceptance test ID(s) | Findings |
|---|---|---|---|---|
| S01 Process → structure | RESIDUE (High), also SUBOPTIMAL | §20A (new rung SRP, `ProcessModel`, `StateSource`, `HypotheticalState`, K-meas/K0/K1/K-local, local stiff integrator); §15.1; §19.2–19.3; §26.3; §31.3; ADR-040; UA-40, UA-41; OPEN-OWN-40, OPEN-RUNG-40, OPEN-DATA-40; INV-RUNG-40/41; A03 | G-RUNG-40 (BD-306, BD-307, month 12), G-RUNG-41 (BD-302, BD-303), GF-40…44, PD-140…145, KILL-RUNG-40 | V3-01…07 |
| S02 Network swelling | FULLY REFLECTED (Low residue) | §16.7 (one ψ, INV-RUNG-51, OPEN-RUNG-50); §19.2 UA-08 extended; §19.3 row; §36.5; App. E.21; UA-50 | G-RUNG-50, GF-50, PD-150 (BD-352); `FCHEM-RUNG-SWELLING-NO-NETWORK` | V3-19 |
| S03 Diffusion kinds | SUBOPTIMAL (Low) | §12.2 `DiffusionSpec`/`DiffusionKind`; §12.3 conversions; §17 W3; §17.1; §18 row; App. E.13, E.22 | G-RUNG-51, GF-51, PD-151 (BD-353); G-RUNG-53; `FCHEM-RUNG-DIFFUSION-KIND` | V3-20 |
| S04 Mobile inventory | FULLY REFLECTED (Low) | §16.4 `MobileSpeciesInventory`; §12.2 `source_inventory`; §15.2 species-resolved sol; App. E.13 units | G-RUNG-52, GF-52, PD-152 | V3-21 |
| S05 Migrant transitions | FULLY REFLECTED (Low) | §39.2 `MigrantState`/`MigrantTransition`; §9.3 row; INV-DUR-50; ADR-051 | G-DUR-50, GF-53, PD-153 (BD-354; measured arms M3) | V3-22 |
| S06 Two-phase thermal | RESIDUE | §16.3 scope DESIGN and FACT; §38.1 falsifiers and four ledgers; §38.2 stage 8; PROT-TOUCH-02; §38.9 OPEN-WEDGE-03; App. E.12; ADR-052; `FCHEM-PROT-SCENARIO-AS-ENVELOPE` | GF-54, PD-154 (G-GYM-01, G-VV-CG2-02, BD-088, BD-130) | V3-08…11 |
| S07 Recharge window | FULLY REFLECTED | §38.5 TASK-J-A-02-01 operating window; GF-55 cards A/B/C; ADR-055 | G-GYM-50, GF-55, PD-155 (BD-103) | — |
| S08 Slot semantics | RESIDUE | §12.2 `SlotSemantics`/`MechanicalMeasure` and `e_inf` row; §12.3 table; §15.2 bracket DESIGN; §20 rows; App. E.3 | G-RUNG-53, GF-56, PD-156 (BD-350) | V3-12 |
| S09 Strain domain | GAP | §36.4 strain-domain DESIGN; INV-PROT-50; §38.2 stage 8; §38.3/§38.4 rows; UA-51; ADR-053 | G-PROT-50, PD-157, GF-57 (BD-351); the high-strain arm has no pass condition | V3-13…15 |
| S10 Physical aging | FULLY REFLECTED | §9.3.1; §9.8 (INV-DUR-60, G-DUR-60 (a)–(d), KILL-DUR-60); PROT-AGE-60; UA-61 | G-DUR-60, KILL-DUR-60 (BD-404; shelving per R4-cc_4-02) | — |
| S11 Beyond one master curve | RESIDUE | §20.4 multiphase provider; §36.1 routing of refused two-Tg data | G-RUNG-60, GF-61, KILL-RUNG-62; `FCHEM-RUNG-MULTIPHASE-OUT-OF-HULL` | V3-16 |
| S12 Capsule population | RESIDUE | §16.8; §12.2 `nakamura_rate` as a reduction; §16.3 gap; §18.4 population output; PROT-DSC-60; App. E.12 | G-RUNG-61, GF-60, INV-RUNG-65, KILL-RUNG-61 (BD-400; R4-cc_4-02) | V3-17, V3-18 |
| Part VIII counterexample and energy check | FULLY REFLECTED | App. E.12; §16.3 FACT; §38.1 FACT table; G-GYM-01; G-VV-CG2-02 | GF-54, PD-154 | V3-08 strengthens ledger 4 |
| Part VIII survivors | FULLY REFLECTED | App. E.23; §31.6; §15.2; §36.4; §18.1; §34.3; §9.6; App. E.7 | the existing GF and CG rows | — |

**Counts (14 rows).**

| Verdict | Rows |
|---|---|
| FULLY REFLECTED | 7 |
| RESIDUE | 5 |
| SUBOPTIMAL | 1 |
| GAP | 1 |
| WRONG | 0 |

**Findings.** 22 in total: High 1, Medium 11, Low 10.

### 1.1 Correction checks (integrator "Applied with correction")

| Correction | Verdict | Evidence |
|---|---|---|
| I-A correction 1 (S01): no PU cure kinetics through fs-thermochem | **Right** | Read-only, `frankensim` at the pin `fc82b4ab2e`. The owner is `IdealGasKineticsV1` (`kinetics.rs:312`), bound to one NASA-9 bank. `evaluate` (`kinetics.rs:574`) first calls `evaluate_thermodynamics`, which builds the ideal-gas reduction `pressure = (R * t) * n` (`kinetics.rs:551`) over every species' NASA-9 properties. `CONTRACT.md` "supplies no time integrator … fractional-order global reactions", and a mislabelled condensed card is not detected. Rates use c* = 1 mol/m³ (`kinetics.rs:16-20`), as §20A.3 says. The intent is kept, but the old claim survives at §23.3 and §20A.0 (V3-01). |
| I-A correction 2 (S01): Bi ≈ 0.6, so no foam is lumped | **Right**, with the slab convention L = V/A | See below. |
| I-S1 S09: no hyperfoam owner | **Right** | At `b21249bd88` and at the pin `fc82b4ab2e` (an ancestor of it), `fs-material/src/hyper.rs:120-170` `HyperelasticModel` has NeoHookean, MooneyRivlin, Gent, Ogden and HolzapfelGasserOgden. `visco_hyper.rs` relaxes isochorically (det F_v = 1). `git grep -i 'hyperfoam\|storakers'` over `crates/fs-material` finds 0 hits at both revisions. UA-51 is warranted. |
| I-S2 S12: the source is PROT-DSC-02, not DSC-04 | **Right** | PROT-DSC-04 is oxidation-induction time (L7477, L13984). The crystallization induction-time distribution comes from PROT-DSC-02's hold at T_return (L7145). |

The Bi check behind I-A correction 2:

- With k = 0.04, half-thickness 2.5 mm and h = 10 W/(m²·K), Bi = 0.625.
- At h = 50 W/(m²·K), Bi = 3.125.
- L²/α = 5,625 s = 1.56 h at 5 cm.
- The 60 µm film gives L²/α = 0.036 s and Bi = 0.003–0.015.
- The wording leaves h and L implicit (V3-05).

### 1.2 Independent recomputations (python3)

- **Two-phase Stefan (Part VIII, S06).**
  - **Roots.** λ = 0.220016272743 / 0.189133632133 / 0.164309394447 at ΔT_s = 0 / 4 / 8 K. Bisection and Brent agree
    to ≤ 1e-16.
  - **Surface coefficients.** 473.262846 / 548.251342 / 629.254760 (+32.96%).
  - **Latent-front coefficients.** 450.899183 / 387.608603 / 336.734055 (−25.32%).
  - **Stefan jump at 8 K.** The front receives 612.493679 from the liquid and passes 275.759624 into the solid; the
    jump residual is about 1e-13.
  - **Ledgers at 300 s.** At 0 K, 16,394.306 = 774.700 + 15,619.606. At 8 K, 21,798.024 = 2,913.583 + 7,219.632 +
    11,664.810. The residual is about 1e-11.
  - **Melt depths.** 5.207 / 4.476 / 3.888 mm.
  - **One-phase case at 6 K.** 588.580 / 547.970.
  - **New: 10 mm accounting plane, 8 K, 300 s.** 21,798.024 = 2,913.583 (sensible, liquid) + 3,054.154 (sensible,
    solid, front to plane) + 11,664.810 (latent) + 4,165.478 (through the plane). The residual is −7.3e-12, and the
    plane passes 19.1% of the surface heat; at 0 K it passes 0 (V3-08).
- **Swelling (S02).** This is Hong's free-energy form, minimised directly and checked against the closed form to
  about 1e-10.
  - **χ = 0.4.** ν_e = 100 / 400 mol/m³ gives J_free 6.44227 / 3.74681, J_constrained 3.02793 / 2.19402, and
    |s₁| 2.0103 / 3.7544 MPa.
  - **χ = 0.9.** J_free 1.60942 / 1.57875 and J_constrained 1.57700 / 1.49667.
  - **Limits.** The uncrosslinked root at χ = 0.9 gives J = 1.62127. At χ = 0.4 there is no root, so the polymer
    dissolves.
  - **Equal χ, different crosslinking.** At χ = 0.4, ν_e = 50…800 gives J = 8.74 / 6.44 / 4.86 / 3.75 / 2.96. Equal χ
    with different crosslinking gives different uptake, as the review claims.
  - **Model-form spread.** Classical affine Flory–Rehner (φ^{1/3} − φ/2) gives 5.93 / 3.33 at χ = 0.4, a spread of
    8–12%. §16.7 already makes the elastic member a declared choice, so this is no finding.
  - **GF-05.** 400.9 mol/m³ at 300 K gives 0.99998 MPa.
- **Darken (S03).**
  - **Γ.** Γ = (1 − φ₁)(1 − 2χφ₁) is 0.846 / 0.684 / −0.100. D_V/D*₁ is 0.7614 / 0.6156 / −0.0500, matching
    G-RUNG-51.
  - **Spinodal.** At χ = 1.2 it is at φ₁ = 0.41667.
  - **Equal D\*, different χ.** At φ₁ = 0.2, χ = 0.3 vs 0.45 gives D_V = 0.5632 vs 0.5248.
  - **GF-52.** The ratio is 0.55.
  - **GF-60 (S12).** Volume law 0.320 / 0.440 / 0.538 / 0.691 / 0.983; surface law 0.336 / 0.471 / 0.665 / 0.955 /
    1.000.
- **I-A's process numbers (S01).**
  - **GF-42, CO₂-only density.** Pre-CO₂ mass 164.328 g. Density is 75.62–76.10 kg/m³ at 3.5724 g CO₂ and
    61.98–62.30 kg/m³ at 4.3972 g, which confirms 62–76.
  - **GF-43, PCM sink.** 8.294–9.379 K, which confirms 8.3–9.4.
  - **GF-41 under a heated mould (V3-04).** Start at 296.15 K in a 323.15 K mould, with a 10 K adiabatic rise and
    hA/(m·c_p) = 1/60 s⁻¹. The correct 0-D trace peaks at 323.826 K, above the current bound of 306.15 K.
  - **Sign test (G-RUNG-40).** 0.5⁴ = 0.0625 and 0.5⁵ = 0.03125.
- **Survivors (Part VIII), all intact.** Each is in App. E.23, §31.6, §15.2, §36.4, §18.1 or §34.3, and none was
  altered.
  - The 59 → 0.0495076 and 58 → 0.0503393 bounds; the first n = 93 with one failure (59 gives 0.0778979).
  - 14/14 → 0.807364 and the sign test 1/16.
  - TB 4,550 s = 75 min 50 s, 950 s over the cap.
  - C14–C24 = 11 homologues.
  - OpenFF 1-4 at 0.8333333333 (4.0e-5).
  - The CS basis 0.0974 / 0.1947 / 0.3505.
  - The WLF pole at T₀ − C₂′ = T_r − C₂.
  - The gel point (0.6832, 0.6584 > 0.6388).
  - Water 9.0075, pMDI 45.7271 (old EW) beside 45.7285, CO₂ 3.5721–4.3972, capsule 0.0933097–0.0937911 and core
    0.0746478–0.0844120.
  - 193 beads / 453 edges, kept as the R3-stage count in §56.1.
  - App. K: 1,375 rows, no duplicate ID. The G header says 251 plus the 2 aliases, which matches the 253 rows.

### 1.3 The held-out manufacturing-route acceptance test (owner's synthesis)

The test **exists** as G-RUNG-40 (L3662–3669, L10098; BD-306 sealed design, BD-307 scoring at month 12, transfer arm
M4–M5). It covers:

- route- and formulation-grouped splits;
- at least 5 route clusters;
- exotherm, rise h(t), conversion, density, and cell and open-cell summaries;
- CRPS against the formulation-only baseline, R∅ and NULL-0.

It is **not yet executable**:

- It runs only if OPEN-DATA-40 finds a route-varied set. The default is unscored, or `UNMEASURED-KILLED`.
- It has no synthetic or planted arm, so the harness first runs on real data (V3-03).

It **does not validate the complete route-to-observable chain**. It stops at process and state observables, while
A03 (L4976) promises a whole-chain `EndpointValidation` with no gate ID (V3-02). G-GYM-40 (M4) is a decision test
that may carry achieved state as an uncertainty set; it is not a chain validation.

## 2. Findings

Each finding gives: severity | entry | plan line | problem | exact old text | exact new text.

- Every old text was confirmed to occur exactly once, with no two overlapping (`uniq.py`, `check_audit.py`).
- Each old text sits inside a code block, verbatim. A table row stays one line.
- Rewrap prose after insertion at about 118 characters.

---

### R3XA-V3-01 | High | S01 (I-A correction 1) | L4021, L3551

**Problem.** I-A verified, and §20A.3 and §19.3 now state, that PU cure kinetics cannot go through the bridge today.
fs-thermochem binds every species to the gas-phase NASA-9 bank, and a condensed card mislabelled as gas is not
detected. The default kinetics source is a measured `CureTrajectory` (K-meas). K0 over `PseudoCondensed` species is
allowed only by OPEN-OWN-40 ruling (a).

The §23.3 rheometer row still routes SR1b "over cure kinetics via the bridge (integer orders with explicit catalysts
are expressible; meta §8 item 4)", in phase M2–M3. An implementer building PROT-RHEO-01's virtual trace would author
gas-phase cards for condensed species, which is exactly what the correction forbids. §20A's own introduction repeats
the uncorrected "rheometer with expressible cure kinetics" from the review's scope qualification.

Old (L4021, rung cell):
```
SR1b network statistics (Flory–Stockmayer, Macosko–Miller gel point) over cure kinetics via the bridge (integer orders with explicit catalysts are expressible; meta §8 item 4)
```
New:
```
SR1b network statistics (Flory–Stockmayer, Macosko–Miller gel point) over a conversion trajectory from SRP's active kinetics stage: a measured `CureTrajectory` card inside its box by default (K-meas), K0 bridge channels over `PseudoCondensed` species only by OPEN-OWN-40 ruling (a); never gas-phase NASA-9 cards authored for condensed species (§20A.3; R3X review, S01, I-A correction 1)
```
Old (L4021, failure-mode cell):
```
cure kinetics outside the bridge's expressible forms (UA-07)
```
New:
```
a cure rate form outside the active kinetics stage (`FCHEM-RUNG-PROCESS-RATE-FORM`; UA-07, UA-40)
```
Old (L3551):
```
§23.3's rheometer with expressible cure kinetics,
```
New:
```
§23.3's rheometer (its cure kinetics now staged by §20A.3, since gas-phase NASA-9 cards cannot carry condensed PU species),
```

---

### R3XA-V3-02 | Medium | S01 (with A03; owner's synthesis) | L3669, L3695, L10098, L4976, L11714, L11752

**Problem.** No gate validates the complete chain from route to product observable:

- G-RUNG-40 scores process and state observables only.
- The A03 lane row promises "a whole route-to-observable chain (`EndpointValidation`, §6.7)" but names no gate.
- G-GYM-40 is a decision test that may carry the state as an uncertainty set.

So a route edit's effect on a J-A product observable is never scored as a frozen pipeline. Under NL-07 it can never
earn more than its weakest stage, and the plan has no record that would let it. The fix adds G-RUNG-140 in V3's
block: sealed with G-RUNG-40's design and scored on the same held-out route clusters.

Old (L3669, end of the G-RUNG-40 paragraph):
```
through the model, with uncertainty, or the slot stays hypothetical.
```
New:
```
through the model, with uncertainty, or the slot stays hypothetical.

**DESIGN (G-RUNG-140, the route-to-product chain; R3X review, S01, A03; R3X audit V3).** G-RUNG-40 scores process
and state observables; a product decision consumes the whole chain. The frozen pipeline recipe + route → SRP
`ProcessPrediction` → state-aware product laws (cellular solid, `PcmComposite`, foam conductivity) → J-A product
observable (PROT-TOUCH-02 Q(t) with its four ledgers, foam modulus at the declared load, latent capacity on
excised-foam DSC) is scored on G-RUNG-40's held-out route clusters (≥ 5) by CRPS under the same sealed plan, against
the formulation-only baseline run through the same downstream laws, R∅ and NULL-0. The same downstream chain fed the
*measured* achieved state is reported beside it as the attribution control: the gap between the two is SRP's share of
the endpoint error. A pass is that pipeline's `EndpointValidation` for that endpoint and population only (§6.7; GR-8;
NL-70) and upgrades no stage. Without it a route-edit product claim keeps the compositional default (NL-07), and
unmeasured at the deadline counts as killed for that endpoint (KILL-RUNG-40; E036).
```
Old (L3695, §20A.7 table):
```
| **G-RUNG-41** | Ledger closure, both arms (§20A.6) |
```
New:
```
| **G-RUNG-41** | Ledger closure, both arms (§20A.6) |
| **G-RUNG-140** | Route-to-product chain endpoint validation on G-RUNG-40's held-out route clusters (§20A.6) |
```
Old (L10098, end of the G-RUNG-40 gate row; it starts after the cell's leading pipe, so it does not overlap V3-03):
```
KILL-RUNG-40 for that observable; the slot stays SeedPrior or hypothetical |
```
New:
```
KILL-RUNG-40 for that observable; the slot stays SeedPrior or hypothetical |
| G-RUNG-140† | Route-to-product chain (§20A.6; R3X review, S01, A03; R3X audit V3) | `fchem-process` + `fchem-arena` + `fchem-claim` | Design sealed month 9 (BD-306); scored M3–M4, before G-GYM-40 | On G-RUNG-40's ≥ 5 held-out route clusters, the frozen chain recipe + route → `ProcessPrediction` → state-aware product laws → J-A product observable (PROT-TOUCH-02 Q(t) with its four ledgers, foam modulus at the declared load, excised-foam latent capacity) beats, per endpoint by CRPS under the sealed plan, the formulation-only baseline through the same downstream laws, R∅ and NULL-0; the measured-state chain is reported beside it as the attribution control; the synthetic arm (V3-03) runs the same chain on a synthetic product law first | Sealed `EndpointValidation` record (GR-8, NL-70) | KILL-RUNG-40 for that endpoint; route-edit product claims keep the compositional default (NL-07) |
```
Old (L4976, A03 row):
```
| G-RUNG-41 green; G-RUNG-40 scored for the observable |
```
New:
```
| G-RUNG-41 green; G-RUNG-40 scored for the observable; G-RUNG-140's chain record for the product endpoint |
```
Old (L11714, BD-306):
```
CRPS losses, power) sealed before outcome access;
```
New:
```
CRPS losses, power), with G-RUNG-140's product endpoints, measured-state attribution control and frozen downstream laws in the same plan, sealed before outcome access;
```
Old (L11752, §56.6, insert a row before it):
```
| M4 | G-GYM-40, the first coupled decision, on BD-309's sealed design; A01's J-B demonstration;
```
New:
```
| M3–M4 | G-RUNG-140, the route-to-product chain: BD-306's sealed chain scored on held-out route clusters once `J0-touch` and the route-varied set carry the product observables (R3X review, S01, A03) | WP-40, WP-32 | BD-307; BD-305; a route-varied set with product observables (OPEN-DATA-40) | G-RUNG-140 record; KILL-RUNG-40 per endpoint |
| M4 | G-GYM-40, the first coupled decision, on BD-309's sealed design; A01's J-B demonstration;
```

---

### R3XA-V3-03 | Medium | S01 | L3668, L10098, L11714

**Problem.** G-RUNG-40 has no executable arm before real data, and OPEN-DATA-40 defaults to "unscored". Its two
definite errors have no planted defect:

- route leakage across the grouped split;
- a "formulation-only" baseline that sees the route.

Its false-positive behaviour under a route-null truth is also never tested. The harness would first run at month 12
on real data. A synthetic arm makes the test executable at month 9 whatever OPEN-DATA-40 finds. The null bound is
recomputed: for 200 worlds at α = 0.05, P(X ≤ 18) = 0.9942.

Old (L3668):
```
observable by CRPS (G-DATA-04) under a frozen pre-analysis plan (§25).
```
New:
```
observable by CRPS (G-DATA-04) under a frozen pre-analysis plan (§25). The sealed harness runs first on seeded
synthetic route worlds (a frozen SRP truth with declared noise, ≥ 5 route clusters), before any outcome access and
whether or not a real set exists: a route-dependent world shows the honest model's edge at the declared power; over
200 route-null worlds an edge is reported at most 18 times (the 99% binomial bound at α = 0.05; R3X audit V3); a
split that puts runs of one route cluster on both sides is refused before scoring (PD-220); and a formulation-only
baseline that receives a route input, or is fitted on held-out clusters, is refused (PD-221).
```
Old (L10098, phase cell):
```
| `fchem-process` + `fchem-arena` | Month 12 (M2; BD-307); transfer arm M4–M5 |
```
New:
```
| `fchem-process` + `fchem-arena` | Synthetic arm month 9 (BD-306); month 12 (M2; BD-307); transfer arm M4–M5 |
```
Old (L10098, pass cell end):
```
the transfer arm holds out thickness, mould and scale clusters | Sealed test record |
```
New:
```
the transfer arm holds out thickness, mould and scale clusters; the synthetic arm (§20A.6) passes first: the route-dependent edge is detected, at most 18 of 200 route-null worlds report an edge, PD-220 (one route cluster on both sides of a split) and PD-221 (a formulation-only baseline given route inputs or fitted on held-out clusters) are refused | Sealed test record; synthetic-arm record |
```
Old (L11714, BD-306 end):
```
if none, the shortfall and KILL-RUNG-40's `UNMEASURED-KILLED` date recorded |
```
New:
```
if none, the shortfall and KILL-RUNG-40's `UNMEASURED-KILLED` date recorded; in either case G-RUNG-40's synthetic arm green on the sealed harness by month 9, PD-220 and PD-221 refused (R3X audit V3) |
```

---

### R3XA-V3-04 | Medium | S01 | L3680 (GF-41)

**Problem.** GF-41 bounds T_peak by T₀ + Q_max/(m·c_p,min) "for every route with sinks ignored". From M2, mould and
substrate temperature are route actions (§26.3). In §20A.2's energy balance the term −hA(T − T_amb) is a **source**
while T < T_amb, and it is not a sink that the rule drops. BD-302 runs GF-41 "as a property test over seeded random
routes", so a correct model fails it on heated-mould routes. Recomputed (`gf41.py`): from 296.15 K in a 323.15 K
mould, with a 10 K adiabatic rise, the correct trace peaks at 323.826 K against a bound of 306.15 K. The corrected
bound below holds, at 333.15 K.

Old:
```
| GF-41 | Adiabatic bound: T_peak ≤ T₀ + Q_max/(m · c_p,min) for every route with sinks ignored; the PCM sink is credited only once the trace has crossed the measured melt range |
```
New:
```
| GF-41 | Adiabatic bound: T_peak ≤ T_ref + Q_max/(m · c_p,min) for every route with sinks ignored, where T_ref = max(T₀, T_b,max) and T_b,max is the highest mould, substrate or ambient temperature the route declares (DERIVATION: wherever T > T_ref every boundary term is a loss, so T − T_ref grows by at most the released heat over m · c_p,min; recomputed, R3X audit V3: a correct 0-D trace from 296.15 K in a 323.15 K mould with a 10 K adiabatic rise peaks at 323.826 K, above T₀ + 10 K and below T_ref + 10 K); the PCM sink is credited only once the trace has crossed the measured melt range |
```

---

### R3XA-V3-05 | Low | S01 (I-A correction 2) | L3588

**Problem.** "Bi ≈ 0.6" is right only for L = V/A = 2.5 mm (a 5 mm slab) at h = 10 W/(m²·K). The film sentence just
above states h = 10–50, which gives Bi = 0.625–3.125 for the coupon. Stating L and h makes the check reproducible.

Old:
```
Even a 5 mm foam coupon has Bi ≈ 0.6, so no foam is lumped;
```
New:
```
Even a 5 mm foam coupon (half-thickness L = V/A = 2.5 mm) has Bi = hL/k ≈ 0.6–3 at h = 10–50 W/(m²·K), so no foam is lumped;
```

---

### R3XA-V3-06 | Low | S01 | L3679 (GF-40)

**Problem.** GF-40 uses only the single closed-form bilinear case. At the pin, fs-material also has
`reaction_batch::network::BilinearBatchNetwork`: 1..=32 bilinear models sharing one consumed reagent, fixed V and T,
RK4 step doubling, not stiff, and "no product can feed a reactant" (`contracts/part-02.md:5502-5525`). That is the
gelling/blowing competition for NCO with the urea step off, which makes it an independent isothermal oracle. The
selectivity identity holds exactly: d ln B₁ / d ln B₂ = k₁/k₂.

Old:
```
to its declared tolerance; Robertson's problem at rtol 1e-8 is the stiff control |
```
New:
```
to its declared tolerance; two isothermal bilinear channels sharing NCO (NCO + OH and NCO + H₂O, the amine–NCO urea step off) match `reaction_batch::network::BilinearBatchNetwork` (FACT, `fs-material/contracts/part-02.md:5502-5525` at `fc82b4ab2e`: 1..=32 bilinear models sharing one consumed reagent, fixed V and T, RK4 step doubling, not stiff, no product feeding a reactant) within the sum of the two declared budgets, and both keep the selectivity identity B₁/B₁₀ = (B₂/B₂₀)^(k₁/k₂) (DERIVATION; R3X audit V3); Robertson's problem at rtol 1e-8 is the stiff control |
```

---

### R3XA-V3-07 | Low | S01 | L3620 (K0 row)

**Problem.** The [U] "irreversible-channel option is inferred" can now be stated as FACT. Two facts at the pin bear on
the K0 guard:

- `ElementaryReactionV1::irreversible()` exists (`kinetics.rs:265-271`), and its doc warns that the channel's
  entropy production can be negative.
- `evaluate` always runs the ideal-gas reduction over each species' NASA-9 entry first. So K0 still needs placeholder
  NASA-9 entries, whose derived pressure is meaningless.

Old:
```
heat comes from measured reaction heats [U: an irreversible-channel option is inferred from the contract's "reversible-channel" wording]
```
New:
```
heat comes from measured reaction heats. FACT (`fs-thermochem/src/kinetics.rs` at `fc82b4ab2e`): `ElementaryReactionV1::irreversible()` (lines 265–271) keeps a source channel without a derived reverse rate and warns that its entropy production can be negative, so SRP never reads an entropy rate from it; `evaluate` (line 574) first runs the ideal-gas reduction p = RT·Σc over every species' NASA-9 entry (line 551), so K0 still needs placeholder NASA-9 entries for `PseudoCondensed` species whose derived pressure is meaningless, which is why every thermodynamics-derived query is refused (R3X audit V3)
```

---

### R3XA-V3-08 | Medium | S06, Part VIII | L12340 (App. E.12), L4065 (G-GYM-01)

**Problem.** GF-54 claims four ledgers, but in its only arm the rear ledger is identically 0 (semi-infinite). A
solver that drops ledger 4, or books rear export as sensible storage, therefore passes. The plan's own product layer
is 1 cm. At 8 K and 300 s, 19.1% of the surface heat crosses x = 10 mm (recomputed by quadrature, residual −7.3e-12).

Old (App. E.12):
```
(s = 3.8883 mm); rear boundary 0 (semi-infinite).
```
New:
```
(s = 3.8883 mm); rear boundary 0 (semi-infinite). *Ledger-4 arm (FACT, recomputed; R3X audit V3):* an accounting
plane at x = 10 mm (the 1 cm layer of §16.3), inside a domain of at least 100 mm, splits the 8 K solid term into
3,054.154 J·m⁻² stored between the front and the plane and 4,165.478 J·m⁻² passed through it (19.1% of the surface
heat): 21,798.024 = 2,913.583 + 3,054.154 + 11,664.810 + 4,165.478, residual below 1e-11; at 0 K the plane passes 0.
```
Old (L4065, the GF-54 part of G-GYM-01):
```
11,664.810 latent J/m², rear boundary 0; App. E.12; R3X review, S06)
```
New:
```
11,664.810 latent J/m², rear boundary 0; and the 10 mm accounting-plane arm, 21,798.024 = 2,913.583 + 3,054.154 sensible + 11,664.810 latent + 4,165.478 through the plane, a solver that books the plane's heat as sensible storage failing (PD-222); App. E.12; R3X review, S06)
```

---

### R3XA-V3-09 | Medium | S06 | L6993–6995 (§38.1, under FACT)

**Problem.** The FACT definition says sustained absorption is "bounded by the latent capacity". That conflates the
total surface ledger with the latent ledger, against the four-ledger DESIGN a few lines below and against GF-54:
subcooled foam takes 33% more surface heat while its latent uptake falls 25%.

Old:
```
- **Sustained absorption:** heat taken up over a session. Near the melting range it is bounded by the latent capacity
  m_PCM·Δh of the heated contact zone. Once that zone has melted, uptake falls to sensible storage and conduction until
  the PCM refreezes (C077).
```
New:
```
- **Sustained absorption:** heat taken up at the contact surface over a session. It closes as sensible storage, latent
  uptake and heat passed through the rear boundary (the four ledgers below; R3X review, S06). Only the latent ledger is
  bounded by the latent capacity m_PCM·Δh of the layer; the total is not, because sensible storage and rear export add
  to it, and subcooled foam takes more surface heat than foam at T_m (GF-54). Once the contact zone has melted, its
  latent ledger stops growing and uptake continues as sensible storage and conduction until the PCM refreezes (C077).
```

---

### R3XA-V3-10 | Medium | S06 | L10512 (§53.1 OPEN-WEDGE-03†)

**Problem.** This is a registry-row residue. §38.9's OPEN-WEDGE-03 (L7216) and §38.2 stage 8 (L7196) were corrected:
the conduction limit comes from the enthalpy solver at the declared initial field, and GF-11 and GF-54 only verify
it. The §53.1 open register still caps fluxes by "(GF-11)", the one-phase, foam-at-T_m case.

Old:
```
each flux capped where it would need the contact surface above the skin-analog temperature (GF-11); no verdict
```
New:
```
each flux capped where it would need the contact surface above the skin-analog temperature (conduction limit from the enthalpy solver at the declared initial temperature field, verified by GF-11 and GF-54; R3X review, S06); no verdict
```

---

### R3XA-V3-11 | Low | S06 | L11958, L2956–2957, L4024, L7000–7001, L10740, L10741

**Problem.** Summary and citation residues still present GF-11 as the sustained-absorption figure, or omit GF-54.

Old (glossary, L11958):
```
drawn at a conduction-limited rate (GF-11)
```
New:
```
drawn at a conduction-limited rate that the enthalpy solver computes from the initial temperature field (GF-11 and GF-54 verify it; neither bounds it)
```
Old (§16.6 J-A, L2956–2957):
```
conduction-limited
sustained absorption (GF-11);
```
New:
```
conduction-limited
sustained absorption (enthalpy solver; GF-11 and GF-54 verify it, neither bounds it);
```
Old (§23.3, L4024):
```
PROT-TOUCH-02's known answer is GF-11, the conduction-limited one-phase melt, with separate driven-surface (heat absorbed from the contact) and moving-front (Stefan) flux targets (R2 review)
```
New:
```
PROT-TOUCH-02's known answers are GF-11, the conduction-limited one-phase melt, with separate driven-surface (heat absorbed from the contact) and moving-front (Stefan) flux targets (R2 review), and GF-54, the subcooled two-phase case with the four ledgers (R3X review, S06); both verify the solver and bound no product
```
Old (§38.1 Fermi, L7000–7001):
```
but conduction through the melted foam
limits uptake to about 473–589/√t W/m² for skin 4–6 K above T_m:
```
New:
```
but in GF-11's one-phase idealization
conduction through the melted foam gives about 473–589/√t W/m² for skin 4–6 K above T_m:
```
Old (§54.4 M1 exit, L10740):
```
The GF-11 fixture under G-GYM-01 and CG2-02.
```
New:
```
The GF-11 and GF-54 fixtures under G-GYM-01 and CG2-02.
```
Old (§54.4 M1 exit, L10741):
```
Gym: G-GYM-01 (GF-01, GF-02a, GF-02b, GF-03, GF-11) and -02 (month 4)
```
New:
```
Gym: G-GYM-01 (GF-01, GF-02a, GF-02b, GF-03, GF-11, GF-54) and -02 (month 4)
```

---

### R3XA-V3-12 | Medium | S08 | L2776–2777 (§15 J-A/J-B note)

**Problem.** This J-A/J-B summary is the line an implementer of SR1b → SR2 reads, and it contradicts §15.2 and §12.2
three ways:

- It feeds "the matrix plateau modulus" to the cellular slot. The cellular law consumes the solid's Young's modulus
  E_s.
- §15.2 and §12.2 admit only the bracket's **permanent** shear member, through the registered shear-to-Young
  conversion.
- J-B's "E_rubbery" is untyped.

Old:
```
**J-A.** The matrix plateau modulus feeds the SR2 cellular slot as SeedPrior. **J-B (decisive).** E_rubbery where the
plateau premise holds;
```
New:
```
**J-A.** The bracket's permanent-network shear member feeds the SR2 cellular solid modulus E_s as SeedPrior only
through §12.3's registered shear-to-Young conversion with a declared bulk response; the temporary part and a
finite-frequency plateau never do (G-RUNG-53; R3X review, S08). **J-B (decisive).** E_rubbery from that converted
permanent member where the plateau premise holds;
```

---

### R3XA-V3-13 | Medium | S09 | L10096 (G-PROT-50 row), L6588 (§36.4)

**Problem.** S09's acceptance asks for three things:

- "reproduce load–unload and recovery at multiple held-out compression levels";
- "identify the admitted maximum strain";
- separate "geometric nonlinearity, reversible cell instability, pneumatic response and irreversible damage".

G-PROT-50 has only the refusal, the small-strain identity and GF-57. The §56.6 M3 row (L11748) cites a "G-PROT-50
high-strain arm" that no gate defines. A surrogate admitted at one level could therefore be served at another.

Old (L10096):
```
GF-57 (the finite-strain owner, when it exists, recovers GF-03 as strain → 0) | Fixture suite | Physical compression set only at small strain |
```
New:
```
GF-57 (the finite-strain owner, when it exists, recovers GF-03 as strain → 0); high-strain arm (M3, §56.6; R3X review, S09): an admitted finite-strain or protocol-surrogate provider reproduces load–unload and recovery at ≥ 2 compression levels held out from its fit (of the protocol's 25–90% levels) at the declared dwell, recovery time and environment within its declared tolerance; its `admitted_max_strain` is the highest level so validated; it declares which of geometric nonlinearity, reversible cell instability, pneumatic (cell-gas) response and irreversible damage it represents, and a request needing one it lacks refuses; a planted surrogate fitted at one level and served at a held-out level fails (PD-223) | Fixture suite; high-strain arm on MVC-1 series | Physical compression set only at small strain; above it `FCHEM-PROT-STRAIN-DOMAIN` |
```
Old (§36.4, L6588):
```
finite-strain owner must recover GF-03 as strain → 0 (GF-57).
```
New:
```
finite-strain owner must recover GF-03 as strain → 0 (GF-57). A high-strain provider is admitted only on compression
levels held out from its fit, and it separates geometric nonlinearity, reversible cell instability, pneumatic
response and irreversible damage, declaring which it represents (G-PROT-50 high-strain arm; PD-223; R3X review, S09).
```

---

### R3XA-V3-14 | Medium | S09 | L514, L825, L1620, L4025, L10760

**Problem.** Part 0/I summaries, the NS-08 scenario, the §9.3 table, the §23.3 instrument row and the §54.4 exit claim
still offer the physical compression set "via Prony recovery … Estimated" with no strain domain. The product
protocol is 25–90%, which is exactly the S09 error. §38's rows (L6982, L7062, L7085, L7104) are corrected.

Old (§1.5, L514):
```
| Compression set | Physical part via Prony recovery; chemical part (network rearrangement, C086) has no verifiable predictive model | Physical part Estimated; chemical part refused |
```
New:
```
| Compression set | Physical part via Prony recovery inside the provider's admitted small-strain domain; 25–90% foam compression only through a finite-strain owner (UA-51) or a protocol surrogate admitted at that strain (INV-PROT-50; R3X review, S09); chemical part (network rearrangement, C086) has no verifiable predictive model | Physical part Estimated within `admitted_max_strain`, else refused (`FCHEM-PROT-STRAIN-DOMAIN`); chemical part refused |
```
Old (NS-08, L825):
```
the physical part of compression set (viscoelastic recovery) `Estimated` from the Prony card;
```
New:
```
the physical part of compression set (viscoelastic recovery) `Estimated` from the Prony card only inside its
`admitted_max_strain`, and at a 50% or 90% seat-cushion compression only through an admitted finite-strain owner or
protocol surrogate, else `FCHEM-PROT-STRAIN-DOMAIN` (INV-PROT-50; R3X review, S09);
```
Old (§9.3, L1620):
```
The physical part via Prony recovery is Estimated;
```
New:
```
The physical part via Prony recovery is Estimated inside the provider's `admitted_max_strain`, and above it only through a finite-strain owner or an admitted protocol surrogate (INV-PROT-50; R3X review, S09);
```
Old (§23.3, L4025):
```
Physical part: Prony recovery (GF-03) and, from M2, a cellular-law adapter in `fchem-laws`;
```
New:
```
Physical part: Prony recovery (GF-03) inside the provider's `admitted_max_strain` and, from M2, a cellular-law adapter in `fchem-laws`; above it the finite-strain owner (UA-51) or an admitted protocol surrogate, else `FCHEM-PROT-STRAIN-DOMAIN` (INV-PROT-50; R3X review, S09);
```
Old (§54.4, L10760):
```
Compression set, physical part only.
```
New:
```
Compression set, physical part only, inside each provider's `admitted_max_strain` (INV-PROT-50).
```

---

### R3XA-V3-15 | Low | S09 | L11704 (BD-187)

**Problem.** The M2 stage scores "the physical part" on the MVC-1 PROT-CS-03 series without the strain qualifier.
BD-186 → BD-351 carries INV-PROT-50 at the type level, so this is wording, but the "Done when" should not read as
scoring Prony at product strain.

Old:
```
The physical part scored on MVC-1 data with the PROT-CS-03 dry-against-humid recovery series (`isothermal_hold` then `load_unload`),
```
New:
```
The physical part scored on MVC-1 data with the PROT-CS-03 dry-against-humid recovery series (`isothermal_hold` then `load_unload`) at strains inside the provider's `admitted_max_strain` (INV-PROT-50; BD-351), higher-strain series refusing `FCHEM-PROT-STRAIN-DOMAIN` until the G-PROT-50 high-strain arm admits a provider,
```

---

### R3XA-V3-16 | Medium | S11 | L6629, L509, L7411, L7414, L3502, L764

**Problem.** §20.4 and §36.1 now route refused two-Tg data to the multiphase provider (G-RUNG-60). The J-B summaries,
however, still say that "the coating master curve gives E′ near 1 Hz". J-B's film has two Tg events (E087), so its
global master curve is refused. Other J-B rows list only a skin-temperature fit or the T seam, which leaves out the
upgrade path S11 asked for.

Old (§36 J-A/J-B note, L6629):
```
**J-B.** The coating master curve gives E′ near 1 Hz at skin temperature;
```
New:
```
**J-B.** The two-Tg coating has no global master curve (`FCHEM-PROT-TWO-TG`): E′ near 1 Hz at skin temperature comes
from a single-temperature card at skin temperature or, from M3, the multiphase provider (§20.4; G-RUNG-60; R3X
review, S11);
```
Old (§1.5, L509):
```
| Storage modulus near 1 Hz at skin temperature | Prony/WLF on measured master curves (fs-material, in the worker);
```
New:
```
| Storage modulus near 1 Hz at skin temperature | Prony/WLF on measured master curves where TTS holds (fs-material, in the worker); for a two-Tg film, single-temperature cards or the multiphase provider (§20.4; G-RUNG-60; R3X review, S11);
```
Old (§39.4 stage 3, L7411):
```
measured master curve (GeneralizedMaxwell + WLF) in band
```
New:
```
measured master curve (GeneralizedMaxwell + WLF) in band where TTS holds, else single-temperature cards or, from M3, the multiphase provider (§20.4; R3X review, S11)
```
Old (§39.4 stage 6, L7414):
```
Needs a soft-touch fit at skin temperature with 2π rad/s in band, or a T/moisture seam on the film law (`fchem-laws`; C074).
```
New:
```
Needs a soft-touch fit at skin temperature with 2π rad/s in band, a T/moisture seam on the film law (`fchem-laws`; C074), or from M3 the multiphase provider inside its measured hull (§20.4; G-RUNG-60; `FCHEM-RUNG-MULTIPHASE-OUT-OF-HULL`; R3X review, S11).
```
Old (§20.3 J-B, L3502):
```
**J-B.** The 1 Hz skin-temperature readout needs either a soft-touch fit at skin temperature or the temperature seam,
```
New:
```
**J-B.** The 1 Hz skin-temperature readout needs a soft-touch fit at skin temperature, the temperature seam, or the
multiphase provider of §20.4,
```
Old (NS-03, L764):
```
a two-Tg waterborne PU) are refused with `FCHEM-PROT-TTS-INVALID`; otherwise
```
New:
```
a two-Tg waterborne PU) are refused a global master curve with `FCHEM-PROT-TTS-INVALID` and kept as single-temperature
cards for the multiphase provider's fit (§20.4; R3X review, S11); otherwise
```

---

### R3XA-V3-17 | Medium | S12 | L6819, L6865, L7079, L7099

**Problem.** INV-RUNG-65 allows the scalar crystal-fraction composite only where G-RUNG-61 admitted it for the
task's hold conditions. The J-A-02 wedge rows nevertheless build recharge on that composite, with only "a planted
supercooling fixture" and no admission; §38.3 and §38.4 still name a single Nakamura law. An implementer of J-A-02
at M2 would follow the wedge row.

Under R4-cc_4-02's BD-400 shelving, the consistent outcome is that J-A-02 recharge refuses (or reports the lumped
population result alone), and the wedge rows must say so.

Old (§37.4, L6819):
```
| J-A-02 PCM recharge | PROT-DSC-02 (melt and slow-rate cooling segments); finite-rate crystal-fraction composite (C082); recharge observable |
```
New:
```
| J-A-02 PCM recharge | PROT-DSC-02 (melt, slow-rate cooling and isothermal-hold segments) and PROT-DSC-60; the capsule population (§16.8), with the finite-rate crystal-fraction composite (C082) only as a reduction G-RUNG-61 admits for the task's hold conditions (INV-RUNG-65; R3X review, S12); recharge observable |
```
Old (§37.5 G-WEDGE-02 row 2, L6865):
```
J-A-02: the finite-rate crystal-fraction composite in `fchem-laws` reproduces a planted supercooling fixture, and PROT-DSC-02 runs end to end
```
New:
```
J-A-02: the capsule population reproduces GF-60, the finite-rate crystal-fraction composite in `fchem-laws` reproduces a planted supercooling fixture and serves the recharge stage only where G-RUNG-61 admits it (INV-RUNG-65; else `FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED`; R3X review, S12), and PROT-DSC-02 runs end to end
```
Old (§38.3, L7079):
```
| Finite-rate composite variant (C082) in `fchem-laws`, from M2 |
```
New:
```
| The capsule population (§16.8; BD-400), with the finite-rate composite variant (C082) in `fchem-laws` from M2 as its admitted reduction (G-RUNG-61) |
```
Old (§38.4, L7099):
```
| Crystallization onset and supercooling | Nakamura kinetics with source-bound rates |
```
New:
```
| Crystallization onset and supercooling | Capsule-population nucleation hazard and growth (§16.8); Nakamura kinetics only as an admitted scalar reduction (INV-RUNG-65) |
```

---

### R3XA-V3-18 | Low | S12 | L3242 (§18 SRM table), L3336 (§18.4)

**Problem.** §18.4's own "Population output" bullet (L3346–3347) gives SRM-PF's output as per-population hazard and
growth laws. The §18 summary row and §18.4's purpose line still name only the Nakamura slot.

Old (L3242):
```
| `fchem-laws::crystal_composite::nakamura_rate` (SeedPrior) |
```
New:
```
| `fchem-rung-meso::pcm_population` per-class hazard and growth laws, and `fchem-laws::crystal_composite::nakamura_rate` as their reduction (SeedPrior; G-RUNG-61; R3X review, S12) |
```
Old (L3336):
```
feeding the Nakamura rate slot of the `fchem-laws` crystal composite.
```
New:
```
feeding §16.8's per-population hazard and growth laws and, as their admitted reduction, the Nakamura rate slot of the
`fchem-laws` crystal composite.
```

---

### R3XA-V3-19 | Low | S02 | L6535 (§36.0 table), L6003 (§32.9 row 10)

**Problem.** §36.5 (L6593–6595) correctly fits a crosslinked specimen's isotherm with §16.7's coupled potential. The
§36.0 workflow table and the MVC-1 dataset row still say "GAB or Flory–Huggins card" only. That invites an FH fit
whose χ absorbs the network term and is then reused as ψ_mix, which double-counts the elastic term.

Old (L6535):
```
| GAB or Flory–Huggins card; `water_uptake_equilibrium` |
```
New:
```
| GAB or Flory–Huggins card; on a crosslinked specimen, §16.7's coupled potential at its ν_e and constraint (§36.5; R3X review, S02); `water_uptake_equilibrium` |
```
Old (L6003):
```
| sorption protocol; GAB/FH cards |
```
New:
```
| sorption protocol; GAB/FH cards, coupled-potential fits for crosslinked films (§16.7) |
```

---

### R3XA-V3-20 | Low | S03 | L2946 (G-RUNG-51), L512 (§1.5)

**Problem.** S03's acceptance asks for "a multicomponent case [that] preserves mass and frame invariance". G-RUNG-51
uses a two-component case, where frame invariance is nearly trivial, and gives no reason for the weaker version. The
J-B film is at least ternary (polymer, plasticizer, water). Separately, the §1.5 summary leaves the MD D untyped.

Old (L2946):
```
a two-component case conserves total mass and gives the same mass history in volume- and polymer-fixed frames.
```
New:
```
a two-component case conserves total mass and gives the same mass history in volume- and polymer-fixed frames, and a ternary case (polymer, plasticizer, water) with nonzero Maxwell–Stefan cross terms conserves each species' mass and gives the same species histories in volume-, mass- and polymer-fixed frames (the review's multicomponent arm).
```
Old (L512):
```
| Fick with partition; free volume; D above Tg from MD only by owner ruling (D-001) |
```
New:
```
| Fick with partition; free volume; an MD self-D above Tg only by owner ruling (D-001), reaching the Fick slot only through §12.3's registered conversion (R3X review, S03) |
```

---

### R3XA-V3-21 | Low | S04 | L2705–2706 (§15.2 scission bullet)

**Problem.** The scission extension still emits only the total w_sol(p_s). The J-B note (L2777) and §16.4 need the
inventory after scission.

Old:
```
- **Scission extension.** ν_e(p_s) and w_sol(p_s) under random scission of a declared bond class, and the critical
  p_s* at which the network disappears (reverse gel point).
```
New:
```
- **Scission extension.** ν_e(p_s), w_sol(p_s) and the species- or bin-resolved `MobileSpeciesInventory` after
  scission (or its underidentified set; §16.4; R3X review, S04) under random scission of a declared bond class, and
  the critical p_s* at which the network disappears (reverse gel point).
```

---

### R3XA-V3-22 | Low | S05 | L12357–12358 (App. E.13)

**Problem.** E.13's boundary still defines a "non-volatile surface reservoir" fed only by the diffusive flux. Under
S05, evaporation, wipe transfer and desorption are per-species transitions of that reservoir (§39.2).

Old:
```
a
non-volatile surface reservoir grows as dm_s/dt = −D ∂c/∂x |_(x=L) [kg·m⁻²·s⁻¹].
```
New:
```
a
surface reservoir per species grows as dm_s/dt = −D ∂c/∂x |_(x=L) [kg·m⁻²·s⁻¹] minus that species' declared surface
transitions (evaporation, wipe transfer, desorption into a contacting medium; §39.2), zero only for a species and
boundary declared non-volatile and unwiped (R3X review, S05).
```

---

### Clean entries (one line each)

- **S07.** The operating window replaces the reversed onset counter, with GF-55 cards A, B and C, G-GYM-50 and PD-155.
  The only "melting onset above skin temperature" hits are reversal notes (ADR-055, PD-155).
- **S10.** G-DUR-60 (a)–(d) covers equal chemistry with different history, rejuvenation, a held-out aging time and
  marker separation. KILL-DUR-60 and PROT-AGE-60 are present. Only R4-cc_4-02 applies.
- **Part VIII.** The counterexample, the energy check and every survivor are intact. V3-08 adds a nonzero ledger-4 arm
  without changing any number.

## Appendix A. Residue sweep

The sweep is case-insensitive ERE over the whole plan (Part 0/I, tables, Part IX beads, appendices, glossary,
App. K), via `$TMPDIR/V3/sweep.sh`. "Correct" means a rule text, a reversal note or a correctly scoped use.

| # | Old concept (entry) | Pattern | Hits | Disposition |
|---|---|---|---|---|
| 1 | Colder foam lowers the surface flux (S06) | `lowers the flux\|sensible heating (of\|lowers)\|colder foam (must )?absorb(s)? less\|lowers? (the )?surface flux` | 1 | L12343 is E.12's statement of what the counterexample disproves. Correct. |
| 2 | A Neumann-band falsifier (S06) | `Neumann band\|outside the Neumann\|one-phase band` | 7 | L2951, 5143, 7011, 7174, 9500, 12343 and 14180 are failure-mode, refusal-code, withdrawn-falsifier or PD-154 texts. Correct. |
| 3 | A flux falsifier (S06) | `falsif[a-z]* .{0,80}(flux\|Neumann)\|(flux\|Neumann).{0,80}falsif` | 2 | L7011 (withdrawn) and L7174 (`FCHEM-PROT-SCENARIO-AS-ENVELOPE`). Correct. |
| 4 | GF-11 as a product ceiling (S06) | `GF-11` | 32 | See below. |
| 5 | Conduction limit (S06) | `conduction-limited\|limits uptake\|conduction limit` | 10 | L862 (NS-41 feasibility witness), 2834 (scoped), 5591 (§31.3), 6983, 7196 and 7216 are correct. L2956, 4024, 7001 and 11958 are residue (V3-11). |
| 6 | "Favourable" envelope (S06) | `favourable\|favorable (drive\|boundary\|envelope)\|upper bound on (the )?(surface )?flux` | 4 | L2847 is a negation. L2015, 2759 and 12450 are sign-test "favourable pairs", unrelated. Correct. |
| 7 | Latent capacity as the bound (S06) | `bounded by the latent capacity\|latent capacity m_PCM` | 1 | L6993 is residue (V3-09). |
| 8 | Melting onset above skin (S07) | `onset above\|above skin\|above the skin-analog\|melting onset` | 6 | L7119 (window), 12913 (ADR-055) and 14181 (PD-155) are correct. L7196, 7216 and 10512 are flux caps, not onset (L10512 is V3-10 for another reason). |
| 9 | G_N to e_inf untyped (S08) | `G_N` | 20 | Typed as a shear plateau, permanent or temporary, or in rule text: L2188, 2258, 2307, 2404, 2653, 2709–2739, 3449, 5141, 11544, 11962, 12260–12264, 14182, 14433. L2768 and 10260 (KILL-RUNG-08 "SR1b G_N slot") name the bracket emission. Acceptable. |
| 10 | Untyped equilibrium modulus (S08) | `e_inf\|E_∞\|E_rubbery\|rubbery modulus` | 12 | All are rule or typed texts except L2776, which is residue (V3-12). |
| 11 | Plateau modulus as the feed (S08) | `plateau modulus feeds\|matrix plateau modulus` | 1 | L2776 is residue (V3-12). |
| 12 | MSD/self-D as Fick D (S03) | `D_self\|self-diffusion\|self diffusion\|MSD\|tracer` | 19 | All typed (`SelfTracer`, registered conversion) or failure modes: L2195, 2243, 2262, 2280, 2309, 2330, 2404, 2410, 2946, 2953, 3094, 3169, 3228, 5141, 12366, 12432, 14177, 14426, 14430. No residue. |
| 13 | Untyped diffusivity (S03) | `D above Tg from MD\|diffusivity slot` and `diffusivity\|diffusion coefficient` (minus typed) | 2 + 6 | L512 is residue (V3-20). L2195 is typed. L2699, 3169, 6356, 10218, 12600 and 13547 are correct or unrelated. |
| 14 | FH-only uptake (S02) | `Flory.Huggins\|GAB/FH\|\bFH\b` | 23 | Mixing-only or rule texts: L2946, 2979, 2987, 2997, 3409, 3427, 3436, 5120, 6592, 9397, 9468, 9524, 10499, 10547, 12426, 12435, 12476, 12808, 13752, 13895, 14362. L6003 and 6535 are residue (V3-19). |
| 15 | Swelling without a network term (S02) | `swelling` | 44 | All in §16.7, §19.2–19.3, §36.5, E.21, UA-50, PROT-HSP-01 (measurement), §26/§28 design rows, the registry or App. K. No FH-only swelling. Correct. |
| 16 | Scalar sol as the migration source (S04) | `w_sol\|sol_fraction\|sol fraction` and `migration source\|…` | 77 + 8 | Every migration-source use is `source_inventory`/`MobileSpeciesInventory` (L2263, 2414, 2777, 2953, 3646, 3708, 11650, 11946). The other w_sol uses are totals, gates or keys. L2705 (scission total only) is residue (V3-21). |
| 17 | `source_sol_fraction` (S04) | `source_sol_fraction` | 1 | L2263 is the "(was …)" rename note. Correct. |
| 18 | Non-volatile, irreversible migrants (S05) | `non-volatile\|nonvolatile` | 3 | L1615 is correct. L5566 is the `SolidsFraction` unit, unrelated. L12358 is residue (V3-22). |
| 19 | Irreversible migrants (S05) | `irreversib[a-z]* (migrant\|uptake)\|reversible-uptake\|migrant.{0,40}irreversib` | 2 | L4163 has transition slots (sorption against scission), which is consistent. L7293 is a reversal note. Correct. |
| 20 | Small-strain Prony at 25–90% (S09) | `prony recovery\|viscoelastic recovery\|from the Prony card` and `physical part` | 15 + 13 | Residue (V3-14): L514, 825, 1620, 4025, 10760. Correct (strain-domain scoped): L4069, 6583, 6822, 6982, 7062, 7085, 7104, 7173, 11587, 14183. L6655 is an unrelated E′ example. L9725 names the GF-03 verification fixture. L11704 is Low (V3-15). |
| 21 | Product strains (S09) | `25.90 ?%\|90 ?% compression\|90% foam` | 11 | All in S09 landing texts. L11748 cites an undefined "high-strain arm" (V3-13). |
| 22 | No foaming-process model (S01) | `foaming.process\|no process model\|causal middle` | 3 | L7055 is a reversal note; L12578 is historical evidence E037. L6680 ("none of the causal middle from chemistry to modulus") states FrankenSim's coverage; SRP adds process → state, not chemistry → modulus. Correct. |
| 23 | Cure kinetics via the bridge (S01, I-A correction 1) | `cure.kinetics\|expressible` | 18 | L2668, 2770, 3418, 3432, 3620, 10501, 10528, 10548, 10759 and 13798 are correctly staged. L1790, 1791, 10075, 10492, 11010 and 12926 use "expressible" in an unrelated sense. **L4021 and L3551 are residue (V3-01, High).** |
| 24 | Achieved morphology as an action (S01) | `foaming level\|morphology.{0,40}(action\|decision variable)\|never an action` | 11 | L1457, 4444, 4497, 4500, 5274, 5362, 5511, 5570, 7055, 11888 and 12154 are all "output, never an action" rules or route actions through SRP. Correct. |
| 25 | Held-out route test and chain (S01) | `G-RUNG-40` and `EndpointValidation` | 36 + 30 | Every G-RUNG-40 hit is a process or state test. No gate validates the product chain. A03 (L4976) promises one (V3-02). The test is non-executable without data (V3-03). |
| 26 | A single crystallization law (S12) | `nakamura\|avrami` | 11 | L2264, 3022, 3347, 10830 typed as reduction, 6357 and 3454 (FrankenSim law) are correct. L7059 (per population) is acceptable. L3336 and 3242 are residue (V3-18); L7099 is residue (V3-17). |
| 27 | Crystal fraction without a population (S12) | `crystal.fraction` | 19 | Adapter implementation texts (L3465, 8313–8314, 10753, 11653) and reduction rules (L1618, 2863, 3002, 3016, 3026, 3066, 5141, 11687, 13229, 14440) are correct. L6819 and 6865 are residue (V3-17). L12349 is followed by E.12's population form, so acceptable. |
| 28 | Deterministic supercooling threshold (S12) | `T_ambient ≤ T_m\|supercooling degree\|ΔT_sc` | 1 | L12348 is acceptable: the next sentence gives the population form. |
| 29 | A single master curve (S11) | `master curve\|master-curve` | 45 | Generic or J-A capability statements (L368, 421, 648, 718, 2257, 2382, 3450, 3487, 3494, 7103, 7148, 7168) and the S11 landing (L3469, 3505–3539, 6526–6552) are correct. L6000 (an MVC-1 data item) and L6824 (J-B-03 at M2, with through-Tg refusal) are acceptable. L509, 6629, 7411 and 7414 are residue (V3-16). |
| 30 | Refusal as the endpoint (S11) | `TWO-TG\|TTS-INVALID` | 21 | All refusal texts. §36.1 (L6543–6544) and §20.4 route onward. L764 (NS-03) and L3502 are residue (V3-16). |
| 31 | Aging conflated with scission (S10) | `physical aging\|fictive\|structural state` | 19 | All S10 landing or registry texts. No residue. |

Disposition of the 32 GF-11 hits (row 4):

- **Correct (one-phase scenario, verification, or with GF-54):** L2838, 2845, 2857, 2951, 4065, 5143, 6855, 6983,
  7003, 7006, 7019, 7147, 7174, 7196, 7216, 9500, 10039, 11145, 11494, 11581, 12328, 12332, 12910, 13629, 14065 and
  14180.
- **Residue:** L2957, 4024, 10740, 10741 and 11958 (V3-11); L10512 (V3-10).

Other checks run:

| Check | Result |
|---|---|
| App. K (`appk.py`) | 1,375 ID rows, 0 duplicates; group headers match |
| `grep -E '\b(G\|GF\|PD\|INV\|KILL\|OPEN)-[A-Z]*-?14[0-9]\b\|\bPD-22[0-9]\b'` | G-RUNG-140 and PD-220…223 are unused. The hits are PD-140…149 (I-A's block), so they do not collide. |
| `uniq.py`, `check_audit.py` | All 54 "Old" blocks above occur exactly once in the plan, and no two overlap |
