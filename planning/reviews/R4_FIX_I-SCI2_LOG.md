# R4 fix integration log: I-SCI2 (science S13–S23)

**Scope.** R3XA-V4-04…18 from `R3X_AUDIT_V4.md`. V4-01…03 belong to I-DEL and were not touched.

**Method.**
- Every "old" block was located by content. All 34 blocks occurred exactly once before editing
  (`$TMPDIR/I-SCI2/olds.py`).
- Every number I touched was recomputed in python3 (`$TMPDIR/I-SCI2/nums.py`).
- Bead ancestry was checked with `planning/tools/plan_beads_parse.py`.
- The plan was edited with the Edit tool only. `check_beads_dag.py` reports **ALL OK** after my edits. I changed no
  dependencies; I edited only the done-when text of BD-146, BD-308 and BD-401.

## 1. Dispositions

| Finding | Sev. | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|
| R3XA-V4-04 | Medium | Applied with correction | §21 cost table (SRM-QM TB row); §18.1 Costs and Accuracy (residue) | — | Adds "after the reserve" and "none of the band at 0.70 s". The §18.1 "binds" sentence now states the same limits. The §21 accuracy cell says the 2.67 kcal/mol is a ΔE‡ error (ties to V4-13). |
| R3XA-V4-05 | Medium | Applied | §50.2 G-RUNG-05†; §17.6 (residue) | — | The parity clause is worded as in §17.6 (TARGET, the same `variant_id` on both sides). §17.6 now names the MD parts of CG3-09, CG4-02, CG5-05 and CGX-03, matching the register and §56.6. |
| R3XA-V4-06 | Medium | Applied with correction | §48.5 CG2-06; §14 Verification row; §14.2 pack contents; §14.4 G-RUNG-63; §50.2 G-RUNG-63†; BD-401 done-when; App K PD | PD-230 | Adds a fallback for a source that prints no worked example: a term-by-term fixture from compounds of its own set, checked under G-VV-CGO-03. Without it the new test would pass vacuously for such a source. §14.2 packs now carry the worked examples. BD-401 names the test and PD-230. |
| R3XA-V4-07 | Medium | Applied with extension | §39.0 table; §39.4 row 5; §30.5 surface keys; §39.6 two rows; §23.3 PROT-SURF-01 row (fill, refusal and label); §39.7 PROT-AGE-07 and PROT-SURF-01 rows; App K PROT-SURF-01 | — | All six proposed cells were applied. More residue was fixed: the PROT-SURF-01 refusal "Every virtual run" blocked the readout of a card-carried state that PROT-AGE-07 permits inside a card's box. The "[measured only]" label, the §39.7 "virtual refused" and "Measured only (M2)" cells, and the App K description were also changed. BD-191 (M2, measured-only) and the KILL-DUR-61 fallbacks are correct and were left alone. |
| R3XA-V4-08 | Medium | Applied with correction | §16.9 G-RUNG-62 and the Gates bullet; §50.2 G-RUNG-62†; §23.3 PROT-TACK-60 row; §39.7 PROT-TACK-60 row; §56.6 debond row; App K PROT-TACK-60 | — | See §2, items 1–3. |
| R3XA-V4-09 | Medium | Applied | §16.9 Inputs | — | Cites DR-X3-14 as well, as the §16 rule does. The surface-state input is marked "measured, or card-carried inside its box". I reflowed the bullet's own lines. |
| R3XA-V4-10 | Medium | Applied with correction | §12.2 `SlotSemantics` and `TensorSpec`; §12.2 DESIGN; §31.3; BD-308 done-when; ADR-043; App K PD | PD-231 | See §2, items 4–6. |
| R3XA-V4-11 | Medium | Applied | BD-146 done-when; §56.6 "At SRM-QM entry" row; §50.2 G-RUNG-65† phase cell | — | BD-350 is an ancestor of BD-146 (verified). The register phase cell now names BD-146 for the M2 arms and §56.6 for the SRM-QM arm. 1.894 kcal·mol⁻¹ recomputed. |
| R3XA-V4-12 | Low | Applied with correction | §18.1 two barrier types; INV-RUNG-63; §12.2 slot row; §18.5 | — | The canonical list also binds the **stoichiometric reaction**: S20 binds it to both types, and §18.1's descriptor already had it. §18.1 now points to INV-RUNG-63 as the single list. §12.2 and §18.5 cite it. |
| R3XA-V4-13 | Low | Applied with extension | App. E.15; §18.1 Accuracy; §21 accuracy cell | — | Adds one sentence: C106's errors compare electronic barriers, so the rate factors quoted from them leave out the error of the zero-point, thermal and entropy terms. That sentence is drawn from §18.1's own description of C106. The E.15 numbers were recomputed: 5.35, 14.16, 88.56, 4,389.6; k_BT/h = 6.251×10¹² s⁻¹. |
| R3XA-V4-14 | Low | Applied with extension | §50.2 G-RUNG-64† phase and criteria; §18.5 G-RUNG-64; §56.6 SR3 identity/ensemble/builder row; §56.6 SRM-QM row gates cell | — | The audit staged the SR3 arm but named no owner. The §56.6 M3 SR3 row (opened by BD-120) now owns "G-RUNG-64's SR3 arm". |
| R3XA-V4-15 | Low | Applied | §17.1 System row | — | (0.8333333333 − 0.8333)/0.8333333333 = 3.99999×10⁻⁵, which is 40× the 1e-6 tolerance. The share threshold is 1e-6/4e-5 = 2.5000%. |
| R3XA-V4-16 | Low | Applied | §17.1 Network builder row | — | — |
| R3XA-V4-17 | Low | Applied | §39.5 upstream-gaps table | — | Rows now run 5, 6, 7, 8. The row texts are unchanged. |
| R3XA-V4-18 | Low | Applied | App K INV-RUNG-09 | — | — |

**Totals:** Applied 7 (05, 09, 11, 15, 16, 17, 18); Applied with correction 5 (04, 06, 08, 10, 12); Applied with
extension 3 (07, 13, 14); Rejected 0; Merged 0.

## 2. Corrections made to proposed fixes, with evidence

1. **V4-08, measured equal-G′ pair.** The audit's text was "the measured tack differs and the prediction orders the
   pair as measured". That is a gate on nature: if the real pair shows no difference, an honest kernel fails.
   - Replacement: the predicted tack difference agrees with the measured one within the declared tolerance, and its
     sign matches wherever the measured difference exceeds its combined error.
   - The planted tack-by-modulus provider still fails, because it predicts no difference for a pair that differs.
   - PROT-TACK-60 must contain at least one such pair.
2. **V4-08, ordering.** The audit's text was "the M4 transfer only after G-DUR-61 arm (c) has passed or KILL-DUR-61 has
   fired". KILL-DUR-61 is dated at the M4 exit, which is also KILL-RUNG-60's date. If arm (c) is late, waiting for
   KILL-DUR-61 pushes the debond transfer past its own kill. KILL-RUNG-60 would then record "no data" for a lane that
   could have been measured.
   - Replacement: the transfer waits until arm (c) has a recorded outcome. That outcome is a pass, or a failure or
     shelving with KILL-DUR-61's fallback in force (§56.7 item 5). A shelving can come early at a phase cut, under
     V4-01's rule.
   - In the failure or shelving case, the surface-state arm uses measured surface states only.
   - G-DUR-61 (c)'s "before any tack transfer is attempted" is kept and not weakened.
3. **V4-08, surface-state arm.** The audit defined the held-out surface state only as a state inside a card's box.
   That would remove the arm under BD-403's shelved form. Replacement: a measured PROT-SURF-01 or PROT-SURF-60 state,
   with a card-carried state allowed only inside its box and only after arm (c) has passed.
4. **V4-10, rotation.** The audit routed rotation through "a registered rotation `ConversionLaw`". Rotating a tensor
   between frames is an exact tensor transformation with no constitutive assumption. Replacement: such a rotation is
   allowed directly and recorded on the claim. Only a reduction to an isotropic scalar (trace, directional average,
   Voigt or Reuss bound) needs a registered `ConversionLaw` with its discrepancy.
5. **V4-10, metamorphic relation.** The audit's text was "co-rotating … leaves every through-thickness observable
   unchanged". Re-expressing a tensor in a rotated frame, with frame and components transformed together, leaves
   *every* observable unchanged.
   - PD-231 is now "a frame rotated **out of the layer plane** without its tensor".
   - The out-of-plane condition matters: an in-plane rotation of a layer that is transversely isotropic about its
     thickness axis would not change the through-thickness response, so the planted defect would go undetected.
6. **V4-10, nesting.** `TensorSpec.component` is commented "never Tensor", so tensor slots cannot nest.
7. **V4-06.** See row V4-06 above (the fallback for a source with no worked examples).
8. **V4-12.** See row V4-12 above (the stoichiometric reaction).

**Numbers recomputed (python3).**
- **Cap and reserve:** cap 3,600 s; with a 10% reserve, 3,240 s.
- **Band:** 0.14 × 1,500 = 210 s and 0.70 × 6,500 = 4,550 s. 4,550 s is 75 min 50 s, 950 s (26.39%) over the cap.
- **Gradients that fit at 0.70 s:** 5,142 with no reserve, 4,628 with 10% and 4,114 with 20%.
- **All 6,500 gradients at 0.14 s:** 910 s.
- **×10 sampling:** ×10 on 210 s is 2,100 s, which fits. ×10 fits a pathway below 324 s, which is 2,314 gradients at
  0.14 s and 462 at 0.70 s. That is below the band's 1,500, so no pathway of the band fits at 0.70 s; even the
  smallest needs 10,500 s.
- **×100 sampling:** it needs a pathway below 32.4 s, while the band starts at 210 s. The ×10–100 range is
  2,100–455,000 s.
- **Standard state:** V/n = 24.465 L/mol, and RT·ln(24.465) = 1.8943 kcal·mol⁻¹ at 298.15 K.

## 3. Counts affected (for the consolidation pass; none edited)

- **PD family +2** (PD-230, PD-231), plus whatever other integrators add:
  - the App K heading `### PD — Planted defects (108)`;
  - the Part VIII register table, §48 row: "108 planted defects across the plan (App. K)".
- **No new** gates, kills, OPENs, INVs, refusal codes, ADRs or beads.
  - G-RUNG-64 gains an SR3 arm and G-RUNG-65 is split by owner; both are arms of existing gates.
  - The 74-gate tier count is unchanged: §17.6 only names existing members of G-RUNG-05.
- Line counts change through the added prose in §12.2, §14.2, §16.9, §18.1, §31.3 and App. E.15.

## 4. Cross-integrator notes

- **I-DEL (V4-01/02, R4-cc_4-02).**
  - The §56.6 debond row cites "BD-403's shelved form" and "(§56.7 item 5)". Both must resolve to I-DEL's text,
    including V4-01's early-shelving state rule.
  - §54.9's SR3-crate row lists the G-RUNG-05 battery but not G-RUNG-64's SR3 arm, which is now staged with the SR3
    crate. I suggest adding it there; I did not edit §54.
- **I-SCI1 (S08).** BD-350's done-when lists the four M1 arms of `SlotSemantics` (Mechanical, Diffusion, Source,
  Scalar). BD-308, which descends from BD-350, adds `Tensor`. This is consistent, and I left BD-350 alone. An optional
  "(BD-308 adds `Tensor`)" would remove any doubt.
- **I-EV (App K, §6–§10).**
  - I edited shared App K rows only for my own concepts: INV-RUNG-09, PROT-SURF-01 and PROT-TACK-60, plus the new
    PD-230 (after PD-169) and PD-231 (after PD-156).
  - G-DUR-61 arm (c) in §9.8 ("before any tack transfer is attempted") is consistent with the new debond ordering, so
    I did not edit it.
- **Consolidation.**
  - App K's PD block is not in numeric order (…169, 230, 170…189, 150…156, 231, 157, 140…149, 200). PD-230 and PD-231
    follow the audit's chosen anchors.
  - The ADR-043 row in App J now carries "(`SlotSemantics::Tensor`, frame mandatory; §12.2)".
