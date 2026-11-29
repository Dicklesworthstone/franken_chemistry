# R7 fix integration — F-SCI-B log (science residue, GF-73, milestone rows)

Integrator: F-SCI-B (Claude, pane 3). Brief: `planning/reviews/R7_FIX_INTEGRATION_BRIEF.md`, reconciliation rules 4–7
and 18. Sources: `R7_agy_1.md` (-01, -05, -06, -07, -08, -09, -13, -14) and `R7_cc_9.md` (-06, -07, -10). Every
plan edit was a targeted Edit-tool replacement, re-read immediately before it, with text located by content (the plan
grew from 16,904 lines while other integrators edited). Scratch computations are in this session's scratchpad,
directory `F-SCI-B/` (`gf73.py`, `gf73_sim.py`, `gf73_basin.py`, `s01fd.py`, `s01vw.py`, `verify_edits.py`).

## 1. Dispositions

| Finding | Severity | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|
| R7-agy_1-01 | High | Applied with correction | §56.5 BD-304; §20A.2 DESIGN (species admission: L at the wet thickness); §39.4 stage 1b; §26.5 J-B knobs; §29.6 RUNG `-PROCESS-SPATIAL`; §53 OPEN-RUNG-40†; §56.6 SRP M3 row (with cc_9-07) | none | Proposed §29.6 text dropped the foam adiabatic-core domain; kept it. BD-304 does not take the `-TRANSPORT-KINEMATICS` refusal test: its owner (`fchem-rung-meso`, BD-353) is not an ancestor. The bead uses S09's kinematics in the form that is satisfiable at M2 (see §2). |
| R7-agy_1-05 | High | Applied with correction (merged with cc_9-06) | §18.5 G-RUNG-66 (GF-73) | none | One parameterization: x₀, V_b, the hyperdynamics trajectory clock as the declared estimator, N = 40,000, and an integrator step bound. The proposed equilibrium-ratio estimator was not adopted (see §2). |
| R7-cc_9-06 | Medium | Merged into R7-agy_1-05 | as above | none | Its trajectory-clock numbers (3.5121, 37.088, 1.7%) are the ones now printed. |
| R7-agy_1-06 | Medium | Applied, plus residue | §9.8 J-A bullet; App. hypothesis register row H005 | none | The H005 register row also said that DSC decides. Fixed in the same way. |
| R7-agy_1-07 | Medium | Applied with correction | §16.6 G-RUNG-51 (spectral qualifier; GF-72 due phase); App. E.22; §50.2 G-RUNG-51† (owner and pass cells only); §56.6 SRM-lanes row | none | Rule 11 keeps §50 phase columns with F-STAT. The GF-72 phase is therefore stated in the gate text, the † pass cell and §56.6, not in the † phase cell (cross-integrator note 1). |
| R7-agy_1-08 | Medium | Applied with correction | §54.0 M5 summary kills cell; §54.7 kill row; §54.12 Month-30 row; §56.6 X03 row | none | §54.0 rule 2 means the gates are not pasted into §54.7's acceptance or lanes rows (they are not exit-critical). The kills are listed: they are checked at that exit, as at M4. Rule 18 adds both kills and gates to the Month-30 row. WP-21 was rejected: it is `fchem-ledger`, not `fchem-ir`. Only WP-41 was added. |
| R7-agy_1-09 | Medium | Applied | §50.2 G-GYM-102† pass cell; §56.6 sensitivity row (WP-41) | none | Together with -08, this closes the rule-7 WP-41 sweep. |
| R7-agy_1-13 | Low | Applied | §29.6 RUNG owning crates (`-qm`) | none | `fchem-rung-qm` exists (11 references), and G-RUNG-66† names it. |
| R7-agy_1-14 | Low | Applied with correction (merged with cc_9-10, rule 5) | §16.7 G-RUNG-50; §48.9 CGX-03 PD-46(i) | none | The case change Π·v₁ → Π·V₁ was not a unit error: vᵢ is §16.7's generic species volume. It now matches App. E.21, which already wrote Π·V₁/RT. N_indep ≈ 2,400 is corrected to n_eff = 2,500 from K-SCI1's script. |
| R7-cc_9-07 | Low | Applied (merged into R7-agy_1-01 hunk 5) | §56.6 SRP M3 "Closes on" | none | — |
| R7-cc_9-10 | Low | Applied with correction (rule 5) | §16.7 G-RUNG-50 | none | The sampler is now registered in the plan text. The miss formula uses the new normalization. The virtual-work arm's PD-410 "≥ 3.1e-2" had the same defect and was fixed too. |

## 2. Corrections to the proposed fixes, with evidence

**GF-73 (rule 4; agy_1-05, cc_9-06).** I recomputed with `gf73.py`, which uses backward-Kolmogorov quadrature on grids of
1–4 × 10⁶ points; the results agree to 6 digits:

| Quantity | Value |
|---|---|
| Unbiased MFPT from x₀ = −1 | 36.483535/D (36.52837 from −2.5, 36.31536 from −0.7) |
| Biased MFPT, raw clock | 10.560065/D |
| Reused-clock rate overstatement | 3.454859× |
| Hyperdynamics trajectory clock E[∫e^{βV_b}dt] | 37.088268/D (+1.6576%); mean boost 3.512125 |
| Equilibrium basin ratio Z_U/Z_{U+V_b} | [−2.5, 0]: 3.493285 → 36.8893 (+1.112%); [−2.5, −0.5]: 3.702393 → +7.165%; [−2.5, 1]: 1.831639 → −46.98% |
| First-passage CV | 0.994 (unbiased), 0.976 (raw biased), 0.990 (boosted) |
| Reference rate ratio, D = 1 against 10 | 10.000000000 |
| Kramers against 1/MFPT | ×1.1066 |

- *Why not the equilibrium-ratio estimator (agy_1-05).* It depends on the declared basin: [−2.5, −0.5] fails the 5%. It
  also clashes with "alternate declared basin definitions run too", so it would need a basin clause. It is no more
  robust to the step size either (below).
- *Why the trajectory clock.* It is the standard hyperdynamics clock, and it is basin-free. The defect differs from
  the honest code by one factor in the same accumulator.
- *Step size (not in either review).* `gf73_sim.py` ran Euler–Maruyama with the biased walkers started at −1:

  | Run | Raw clock | Hyperdynamics clock |
  |---|---|---|
  | Δt·D = 10⁻³, N = 20,000 | 10.577 ± 0.073 | 38.385 ± 0.269 (+5.2% vs the reference: an honest run FAILS) |
  | Δt·D = 2.5×10⁻⁴, N = 20,000 | 10.499 | 37.175 ± 0.258 (matches quadrature) |
  | Δt·D = 10⁻³, unbiased, N = 10,000 | 36.234 ± 0.359 (−0.7%) | — |

  `gf73_basin.py` gives the basin average under Euler–Maruyama: 3.6104 at 10⁻³ (+3.4%) and 3.5177 at 2.5×10⁻⁴. The
  step bias comes from the e^{βV_b} weight near x = −1, where U + V_b has a local maximum (curvature −93 kT). Both
  estimators carry it. The plan therefore states Δt·D ≤ 2.5×10⁻⁴ for an Euler–Maruyama clock.

**BD-304 (rule 6; agy_1-01).**
- *S09's kinematic form.* BD-304 is 0-D at M2, and its ancestors (BD-302, BD-190) do not include BD-353, which owns
  `-TRANSPORT-KINEMATICS`. A refusal test for that code would not be satisfiable. The proposed hunk is therefore
  corrected:
  - S09 enters as the thinning film's declared volume balance.
  - The species admission is evaluated at the wet thickness and the lowest D. Max L and min D bound Bi_m and L²/D
    over the whole drying path, so the bound is conservative.
  - The profiled thinning-film path with its kinematic form is pointed to §56.6's M3 row.
  - So that the bead does not carry a rule its source lacks, §20A.2's DESIGN now states "L the wet thickness".
- *S10's water view.* `initial_water` now goes to `fchem-durability::coating::initial_water`, the water entry of the
  one inventory that `CoatingState.water` views (§20A.4 table, §39.2).
- *Adiabatic core.* The proposed §29.6 `-PROCESS-SPATIAL` text would have removed the foam adiabatic-core domain
  (§20A.2: "a route between the two limits refuses `FCHEM-RUNG-PROCESS-SPATIAL`"), so it was kept. OPEN-RUNG-40†'s
  fail-closed default carried the same "lumped-film" residue and was rewritten the same way.

**G-RUNG-50 (rule 5; agy_1-14, cc_9-10).** I wrote my own implementation in `s01fd.py`: Hong et al. ψ, an augmented ℒ,
analytic s and μ, Richardson central FD at relative step 1e-3, and cc_9's sampler with det F > 0.2 and T = 296 K. Over
5 seeds × 200 states:

| Measure | Result |
|---|---|
| Unnormalized honest μ relative error | up to 4.0e-10 at \|μ\| = 0.21 J/mol, scaling as 1/\|μ\|, so honest code fails once \|μ\| ≲ 1e-2 J/mol (the decidability defect is confirmed) |
| Honest μ error / max(\|μ\|, RT) | ≤ 2.8e-12 |
| Honest ‖Δs‖_F / max(‖s‖_F, ν_e·R·T) | ≤ 3.5e-10 |
| PD-410 miss / max(\|μ\|, RT) | min 7.7e-5 to 5.3e-4, median 2.0e-2 to 2.5e-2, max 8.1e-2 |
| Max \|μ_mix\| over the sampler box | 14,544 J/mol (with \|Πv\| ≤ 200), so \|Π\| > 1.5 Pa already gives a miss > 1e-8; the plan says 2 Pa |

The "≥ 1.5e-2" minimum is therefore a median-like figure. The minimum depends on the sampler, as cc_9-10 said. The
verdict on PD-410 still holds.

The virtual-work arm, in `s01vw.py`, uses exactly constraint-preserving paths F(t) = (J(t)/J₀)^{1/3}·F·exp(tB) with B
traceless and v·δC = δJ, sized at 3e-3 in both C and J:

| Measure | Result |
|---|---|
| Honest residual relative to \|δψ\| | ≤ 2.3e-10 |
| Honest residual relative to ∫(\|s:dF\| + \|μ·dC\|) | ≤ 2.7e-11 |
| PD-410 residual | median 3.0e-2 to 3.1e-2, min 3e-5 |

The plan's "≥ 3.1e-2" was also a median. Sizing the path from C alone gave an 11% change in J and a honest residual of
1e-8, which is why the plan now says "in both C and J".

**CGX-03 (agy_1-14).** K-SCI1's script (`$TMPDIR/K-SCI1/s15_s16.py`, re-run) takes the standard error as
sd/√(50,000/(2τ/Δt)), with τ = 0.1 and Δt = 0.01. That gives n_eff = 2,500 and reproduces 28.7σ and 1.0480. The
reviewer's ≈ 2,400 was back-derived from a rounded ratio. The plan states n_eff = 2,500. For comparison, CG2-61's
power-driven n_eff ≈ 540 would give about 13.7σ, so the verdict holds either way.

**R7-agy_1-07.** I recomputed the PD-418 Nyquist rates:
- Fourier-spectral |D|(πN)²: 2,021.3, 8,085.2 and 32,340.7.
- Second-order FD 4|D|N²: 819.2, 3,276.8 and 13,107.2.

GF-72's fastest mode is k = 4 at N = 64, 128 and 256 in both discretizations, so GF-72's own claim needs no qualifier.
The provider is SRM-PF's fs-flux consumer (§18.4), in crate `fchem-rung-phasefield` (WP-16, reserved, M4 at the
earliest in §54.9). The proposed text had phased the GF-72 arm at "SRM-PF / square-gradient provider entry". The plan
now ties it to the phase that claims that provider (ADR-113, obligations follow claimed coverage), with the §56.6
SRM-lanes row as its schedule owner.

**R7-agy_1-08.**
- *WP-21.* WP-21 is `fchem-ledger` (§55.1), not `fchem-ir`. G-GYM-494's owners (`fchem-gym`, `fchem-arena`,
  `fchem-ir`) all sit in WP-19, WP-20 and WP-41. Only WP-41 was added.
- *Rule 7 sweep.* Every §56.6 row was scanned for work on lanes A01, A02, A04–A10, the scorecards or the coupled
  decision. Only the X03 row and the M3 sensitivity row lacked WP-41. A03 work is WP-40's, so the X04 row is correct.
- *Kills and gates.* The M4 precedent is "the ADR-063 module kills dated at this exit" in §54.0, §54.6 and §54.12, so
  the four kills went into §54.0's M5 cell and §54.7's kill row. The gates were not pasted into §54.7's acceptance or
  lanes rows. Under §54.0 rule 2, §50's phase column already makes them due at M5, and they are not exit-critical:
  each failure fires a kill with a fallback instead of blocking G-WEDGE-05. Rule 18 adds both the kills and the gates
  to the Month-30 row.

## 3. Decidability statements

1. **GF-73 biased-clock arm (G-RUNG-66).**
   - (i) Defect: the reused raw biased clock (PD-419(b)) has mean 10.5601/D (EM at 10⁻³: 10.577), so
     |t̂·D/36.4835 − 1| = 0.711. FAIL. A free-energy-only rate (PD-419(a)) is the same for D = 1 and D = 10, so at
     least one of the two misses its reference by a factor of 10. FAIL.
   - (ii) Honest: the hyperdynamics clock has mean 37.088/D (+1.66%). With 40,000 passages the SE is
     0.99/√40,000 = 0.50%, so the margin is (5 − 1.66)/0.50 = 6.7 SE. EM at Δt·D = 2.5×10⁻⁴ gives 37.17 (+1.9%,
     margin 6.3 SE), so the false-fail probability is below 1e-9. PASS.
   - (iii) Rule: pass iff |t̂·D/36.4835 − 1| ≤ 0.05, with t̂ the mean over 40,000 independent first passages from
     x₀ = −1, and Δt·D ≤ 2.5×10⁻⁴ for Euler–Maruyama. The EM run at 10⁻³ (38.38, +5.2%) shows that the step bound is
     needed.
2. **GF-73 MFPT reference arm (start point added).**
   - (i) Defect: a method that starts from basin equilibrium gives 36.36/D, or from −0.7 gives 36.32/D. Each is within
     0.5%, so the start is not a verdict flip, but an equality assertion at 36.4835 fails without x₀.
   - (ii) Honest: 36.4835/D from −1 (EM at 10⁻³: 36.23 ± 0.36). PASS.
   - (iii) Rule: |t̂·D/36.4835 − 1| ≤ 0.05.
   - D-ratio: the reference rates are in the ratio 10.000000; each estimate is held to its own reference.
3. **BD-304 per-balance check.**
   - (i) Defect: a thermal-Bi-only check admits lumped residual solvent at Bi_m = 10 and reports 0.1000, against the
     spatial 0.5476 (GF-76). The test expects a refusal, so the returned value FAILS it.
   - (ii) Honest: it returns `FCHEM-RUNG-PROCESS-SPATIAL` naming Bi_m and keeps T(t) admitted. A planted thick film
     (Bi_T > bound) also refuses the thermal reduction. At Bi_m ≤ 0.01 the lumped value is within 1% (0.77% at 0.01).
     PASS.
   - (iii) Rule: refusal code and named criterion match exactly, and the T(t) output is present and admitted.
4. **BD-304 metamorphic (doubling the wet thickness).**
   - (i) Defect: a dry thickness not proportional to the solids per area (for example, a fixed thickness), giving a
     ratio ≠ 2. FAIL.
   - (ii) Honest: L_dry = V_solids/A doubles to 1e-12 relative. The fixture picks a thickness at which the thicker film
     also passes the species admission (Bi_m ×2, L²/D ×4). PASS.
   - (iii) Rule: |L_dry(2L₀)/L_dry(L₀) − 2| ≤ 1e-12, and both films are admitted.
5. **G-RUNG-50 FD arm (normalized).**
   - (i) Defect: PD-410's normalized miss is ≥ 7.7e-5 at every state and ≥ 1e-8 whenever |Π| > 2 Pa. P(no state with
     |Π| > 2 Pa among 200) = (1e-6)²⁰⁰. FAIL.
   - (ii) Honest: μ ≤ 2.8e-12; s ≤ 3.5e-10 (≤ 4.9e-11 with cc_9's step). PASS.
   - (iii) Rule: every state satisfies |Δμ|/max(|μ|, RT) ≤ 1e-8 and ‖Δs‖_F/max(‖s‖_F, ν_e·R·T) ≤ 1e-8. The unnormalized
     form was undecidable: the honest error grows as 1/|μ|.
6. **G-RUNG-50 virtual-work arm.**
   - (i) Defect: PD-410's residual is median 3.0e-2 and min 3e-5. FAIL.
   - (ii) Honest: ≤ 2.7e-11 against the work scale (≤ 2.3e-10 against |δψ|). PASS.
   - (iii) Rule: |∫(s:dF + μ·dC) − δψ| / ∫(|s:dF| + |μ·dC|) ≤ 1e-8 on every variation.
7. **G-RUNG-51 refinement arm (qualifier only).**
   - (i) Defect: a negative-D Fick kernel peaks at the Nyquist mode, at 2,021 → 32,341 (spectral) or 819 → 13,107
     (FD). The peak grows as N² and the solution never converges. FAIL.
   - (ii) Honest: a square-gradient kernel has its fastest mode at k = 4 at all three N in both discretizations. PASS.
   - (iii) Rule: the fastest-mode index and rate are stable under N → 2N.
   - The GF-72 arm itself is unchanged; it is now phased.
8. **CGX-03 PD-46(i) (statement only).**
   - (i) Defect: the biased pump has ratio 1.048 and z = 28.7 at n_eff = 2,500. CG2-61 at α = 0.01 rejects it.
   - (ii) Honest: Bussi has ratio 0.9994 (z ≈ 0.4 at the same n_eff). PASS.
   - (iii) Rule: CG2-61's distribution test at its frozen α = 0.01.
9. **§56.6 "Closes on" additions** (the G-RUNG-491 `UniformTSpatialSpecies` arm; G-RUNG-51's GF-72 arm). No arm is new;
   their decidability is G-RUNG-491's (GF-76 numbers) and GF-72's, as stated in the plan.

## 4. Counts affected (for C-R7)

- No new IDs were minted: no G, KILL, OPEN, INV, BET, PD, GF, BD or ADR.
- No register row was added and no summary count was edited.
- §50.0, §51.0 and App. K totals are unchanged.
- §54.0's M5 "Kills checked at exit" cell, §54.7's kill row and §54.12's Month-30 row now cite four existing kills,
  and the Month-30 row also cites four existing gates.
- The bead table is unchanged: BD-304's "Done when" was edited, not its id, dependencies or work package.
- Checkers run after the edits:

  | Checker | Result |
  |---|---|
  | `check_plan_ids.py` | defined = 1822, undefined = 21 (known aliases), dup_in_K = 0, beads = 258, edges = 673, cycles = 0, topo_order_violations = 0 |
  | `check_beads_dag.py` | ALL OK |
  | `r6x_coverage.py` | 0 missing |
  | `r3x_coverage.py` | 0 missing |

## 5. Cross-integrator notes

1. **F-STAT (rule 11, §50 phase columns).** G-RUNG-51†'s phase cell could add "GF-72 arm with SRM-PF's square-gradient
   consumer (M4 at the earliest)". I put that phase in the owner and pass cells and in §16.6 and §56.6 instead, and
   left the phase cell untouched.
2. **Consolidation: M4 residue of the same kind as R7-agy_1-08.** KILL-GYM-510, -511 and -530…533 trigger "by the M4
   exit", but they are absent from §54.0's M4 kills cell, §54.6's kill row and §54.12's Month-24 row (grep-verified).
   These are K-STAT and K-DATA items, so I did not edit them.
3. **F-SCI-A (rule 1).** G-RUNG-50's R-dependent numbers (Π·V₁/RT = 0.00382 …, the roots) are F-SCI-A's to recompute.
   I changed only the symbol case and the normalization wording. My sampler check used R = 8.31446261815324 at 296 K.
4. **F-GEM (R7-cc_8-01).** I edited the §56.6 SRP M3 row: "per-balance reduction refusals" and the added "Closes on"
   arm. Its runner clauses ("BD-606-qualified runner", "`Unavailable` until the host qualifies") are F-GEM's and are
   untouched.
5. **F-GOV (rule 18).** In §54.12's Month-30 row I appended only my four gates and kills, after "G-RUNG-40's transfer
   arm (KILL-RUNG-40)", and did not touch X07's G-GYM-45 entry.
6. **Not edited, noted for consolidation.**
   - §56.6's SRM-lanes row now names the GF-72 arm under WP-16.
   - The H005 hypothesis-register row was edited as residue of R7-agy_1-06.
   - §20A.8's 0-D row and the ProcessModel glossary entry were already in the per-balance form, so they needed no
     edit.

PASS R7-FIX F-SCI-B DONE


## Final re-verification

Script: `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/e2f5e251-4ba1-4151-a8e1-131194810b7c/scratchpad/F-SCI-B/verify_edits.py`. Rerun from the repository root with
`python3 -I /Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/e2f5e251-4ba1-4151-a8e1-131194810b7c/scratchpad/F-SCI-B/verify_edits.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. The script is inlined below, because a
reboot or a scratch cleanup can remove that folder.

- It checks that each of the 31 new strings occurs exactly once and that each of the 11 replaced strings occurs zero
  times.
- Against the plan at 17,043 lines (SHA-256 prefix `a7c37ce9de46c984`) it reports `PROBLEMS 0`. No edit was missing,
  so nothing was reapplied.
- One snippet was lengthened so that it is unique. The bare `Π·V₁/RT = 0.00382` also occurs in App. E.21, where it was
  already written before R7.

```python
import sys

plan = open(sys.argv[1], encoding="utf-8").read()
snips = [
    "started at x₀ = −1, reflecting at x = −2.5",
    "the hyperdynamics clock, each biased step advancing physical time by Δt·e^{βV_b(x)}, has mean 37.088/D",
    "Each estimate is the mean of 40,000 independent first passages",
    "Per-balance reduction check on the J-B film (INV-RUNG-491; G-RUNG-491's M2 rule from BD-302)",
    "drying range and L the wet thickness, since the film thins as it dries (§16.4; R7 review)",
    "§31.5's route through SRP's film balances, each reduction admitted on its own balance",
    "SRP's film balances, each reduction admitted on its own balance (INV-RUNG-491; R3X review, S01, S13, A03; R6X review,",
    "`-md`, `-qm`, `-mlip`; `fchem-process`",
    "-PROCESS-SPATIAL (while only 0-D is admitted, a foam route outside the adiabatic-core domain",
    "0-D only: a foam route outside the adiabatic-core domain, or a film reduction outside its own balance criterion",
    "G-RUNG-41; G-RUNG-491's `UniformTSpatialSpecies` arm (R6X review, S11); runner-dependent",
    "the per-balance reduction refusals narrowed accordingly",
    "damage stays a hypothesis until an admitted orthogonal integrity observation (microscopy or tomography,",
    "an orthogonal integrity observation before/after mechanical vs thermal cycling decides, DSC reading only",
    "Fourier-spectral growth rates \\|D\\|(πN)² = 2,021",
    "SRM-PF's fs-flux consumer, §18.4; the arm is due when a phase claims that provider",
    "Nyquist mode with Fourier-spectral rates |D|(πN)² = 2,021, 8,085 and 32,341 (4|D|N² = 819, 3,277 and 13,107 in",
    "`fchem-rung-phasefield` for the GF-72 arm",
    "SRM-PF's square-gradient consumer carries G-RUNG-51's GF-72 arm, §18.4",
    "the branch and lane kills dated at this exit (KILL-RUNG-492, KILL-DUR-493, KILL-GYM-494, KILL-RUNG-495); KILL-PORT-100",
    "The branch and lane kills dated at this exit (KILL-RUNG-492, KILL-DUR-493, KILL-GYM-494, KILL-RUNG-495; R6X review",
    "the measured or physical arms of G-RUNG-492 (KILL-RUNG-492), G-DUR-493 (KILL-DUR-493)",
    "prospective tests on newly held-out challenges | WP-19, WP-20, WP-41 |",
    "(§37.6; R6X review, E19) | WP-26, WP-40, WP-41 |",
    "each sensitivity scope, A01's compiled constrained-swelling operators (X01) as first consumer and then A03/SRP",
    "the μ error scaled by max(\\|μ\\|, RT) and the s error in Frobenius norm",
    "\\|Π\\|·v₁/max(\\|μ\\|, RT) at each state, above 1e-8 wherever \\|Π\\| > 2 Pa",
    "over 200 states; R7 review), and misses the bath at the roots by Π·V₁/RT = 0.00382",
    "| WP-40 | BD-302, BD-190 | Per-balance reduction check on the J-B film",
    "| operator | 0-D only: a foam route outside the adiabatic-core domain, or a film reduction outside its own balance criterion (INV-RUNG-491), refuses `FCHEM-RUNG-PROCESS-SPATIAL` |",
    "over n_eff = 2,500: 50,000 samples at an autocorrelation length 2τ/Δt = 20",
]
gone = [
    "Lumped-film domain check (Bi and L²/α against the cure time",
    "time recovered by ⟨e^{βV_b}⟩ = 3.4933 gives 36.889",
    "by at least 1.5e-2 relative on the random states",
    "≥ 3.1e-2 relative",
    "SRP's lumped-film domain",
    "SRP's lumped-film balances",
    "a route outside the lumped-film and adiabatic-core domains",
    "routes outside the lumped-film and adiabatic-core domains",
    "the A03/SRP sensitivity scope passes",
    "until DSC before and after mechanical versus thermal cycling decides it",
    "DSC before/after mechanical vs thermal cycling decides (§9.3, §38.3) |",
]
bad = 0
for s in snips:
    n = plan.count(s)
    bad += n != 1
    print("present x%d  %s" % (n, s[:90]))
for s in gone:
    n = plan.count(s)
    bad += n != 0
    print("residue x%d  %s" % (n, s[:90]))
print("PROBLEMS", bad)
```

Output:

```
present x1  started at x₀ = −1, reflecting at x = −2.5
present x1  the hyperdynamics clock, each biased step advancing physical time by Δt·e^{βV_b(x)}, has m
present x1  Each estimate is the mean of 40,000 independent first passages
present x1  Per-balance reduction check on the J-B film (INV-RUNG-491; G-RUNG-491's M2 rule from BD-30
present x1  drying range and L the wet thickness, since the film thins as it dries (§16.4; R7 review)
present x1  §31.5's route through SRP's film balances, each reduction admitted on its own balance
present x1  SRP's film balances, each reduction admitted on its own balance (INV-RUNG-491; R3X review,
present x1  `-md`, `-qm`, `-mlip`; `fchem-process`
present x1  -PROCESS-SPATIAL (while only 0-D is admitted, a foam route outside the adiabatic-core doma
present x1  0-D only: a foam route outside the adiabatic-core domain, or a film reduction outside its 
present x1  G-RUNG-41; G-RUNG-491's `UniformTSpatialSpecies` arm (R6X review, S11); runner-dependent
present x1  the per-balance reduction refusals narrowed accordingly
present x1  damage stays a hypothesis until an admitted orthogonal integrity observation (microscopy o
present x1  an orthogonal integrity observation before/after mechanical vs thermal cycling decides, DS
present x1  Fourier-spectral growth rates \|D\|(πN)² = 2,021
present x1  SRM-PF's fs-flux consumer, §18.4; the arm is due when a phase claims that provider
present x1  Nyquist mode with Fourier-spectral rates |D|(πN)² = 2,021, 8,085 and 32,341 (4|D|N² = 819,
present x1  `fchem-rung-phasefield` for the GF-72 arm
present x1  SRM-PF's square-gradient consumer carries G-RUNG-51's GF-72 arm, §18.4
present x1  the branch and lane kills dated at this exit (KILL-RUNG-492, KILL-DUR-493, KILL-GYM-494, K
present x1  The branch and lane kills dated at this exit (KILL-RUNG-492, KILL-DUR-493, KILL-GYM-494, K
present x1  the measured or physical arms of G-RUNG-492 (KILL-RUNG-492), G-DUR-493 (KILL-DUR-493)
present x1  prospective tests on newly held-out challenges | WP-19, WP-20, WP-41 |
present x1  (§37.6; R6X review, E19) | WP-26, WP-40, WP-41 |
present x1  each sensitivity scope, A01's compiled constrained-swelling operators (X01) as first consu
present x1  the μ error scaled by max(\|μ\|, RT) and the s error in Frobenius norm
present x1  \|Π\|·v₁/max(\|μ\|, RT) at each state, above 1e-8 wherever \|Π\| > 2 Pa
present x1  over 200 states; R7 review), and misses the bath at the roots by Π·V₁/RT = 0.00382
present x1  | WP-40 | BD-302, BD-190 | Per-balance reduction check on the J-B film
present x1  | operator | 0-D only: a foam route outside the adiabatic-core domain, or a film reduction
present x1  over n_eff = 2,500: 50,000 samples at an autocorrelation length 2τ/Δt = 20
residue x0  Lumped-film domain check (Bi and L²/α against the cure time
residue x0  time recovered by ⟨e^{βV_b}⟩ = 3.4933 gives 36.889
residue x0  by at least 1.5e-2 relative on the random states
residue x0  ≥ 3.1e-2 relative
residue x0  SRP's lumped-film domain
residue x0  SRP's lumped-film balances
residue x0  a route outside the lumped-film and adiabatic-core domains
residue x0  routes outside the lumped-film and adiabatic-core domains
residue x0  the A03/SRP sensitivity scope passes
residue x0  until DSC before and after mechanical versus thermal cycling decides it
residue x0  DSC before/after mechanical vs thermal cycling decides (§9.3, §38.3) |
PROBLEMS 0
```

PASS R7-FIX F-SCI-B REVERIFIED
