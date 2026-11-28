# R6 Fix Integration Log: J-EPI (Epistemic Residue and Label Fixes)

**Integrator:** J-EPI (Gemini)  
**Brief:** `planning/reviews/R6_FIX_INTEGRATION_BRIEF.md` (Partition row J-EPI; Reconciliation rules 6, 7, 8, 9)  
**Findings owned:** `R6-cc_6-02` (Medium), `R6-cc_6-03` (Medium), `R6-cc_6-04` (Low), `R6-cc_6-05` (Low), `R6-cc_6-06` (Low), `R6-cc_6-07` (Low) — all from `planning/reviews/R6_cc_6.md`  
**Target plan:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (28 targeted exact-string edits; no files deleted)

---

## 1. Disposition Summary

**Totals:** 6 findings owned — **2 Applied**, **4 Applied with correction**, **0 Rejected**, **0 Merged**. **New IDs minted:** `PD-395`.

| Finding | Severity | Disposition | Plan sections changed | New IDs minted | Note |
|---|---|---|---|---|---|
| `R6-cc_6-02` | Medium | Applied with correction | §9.7, §9.8 (`INV-DUR-80`, `G-DUR-80`), §29.6 (DUR register), §38.7, §39.10, §50.2 (`G-DUR-80`), §56.5 (`BD-504`), App. K (`FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED`) | None | Made §9.7 the one refusal-code and precedence definition and aligned every J-EPI site under Rule 6; also cleared the missed "or a bare lifetime" residue in §29.6's DUR register and made explicit that emitting a conforming prognosis as a qualified claim still fires `KILL-WEDGE-05`. Completes R3X EP-18. |
| `R6-cc_6-03` | Medium | Applied with correction | §28A.1 (`A09`), §29.6 (Table 1 `FCHEM-CLM-PROXY-TRANSFER`), §39.10 (`FCHEM-CLM-PROXY-TRANSFER`), §50.2 (`G-GYM-44†`), App. K (`PD-395`, `FCHEM-CLM-PROXY-TRANSFER`) | `PD-395` | Defined "false-transfer rate" over scored sealed held-out families via §12.5 (excluding unscored families; zero scored families is `Indeterminate`), minted `PD-395` with two-sided honest controls, scoped A09's polyol example while leaving `OPEN-OWN-10`'s default unchanged (Rule 9), and widened `FCHEM-CLM-PROXY-TRANSFER` in §29.6 and §39.10 as well as App. K. Completes R3X A09. |
| `R6-cc_6-04` | Low | Applied with correction | §20.4 (`G-RUNG-60` home row), §20.1 (`Multiphase viscoelastic provider` gate cell), §48.17 | None | Fixed `G-RUNG-60`'s home-row label to `causality (CG0-10) and passivity (CG0-80)` per Rule 7, and extended the residue sweep to add `CG0-80` beside `CG0-10` in §20.1's multiphase-provider row and §48.17. Completes R3X S11/EP-09 label split. |
| `R6-cc_6-05` | Low | Applied | §20.3, §38.7 (`FCHEM-PROT-THROUGH-TG` fix column) | None | Added the M3 §20.4 multiphase-provider route (inside its admitted hull, never across an unbracketed Tg band) at both S11 residue sites; verified NS-03, §39.4, and M1/M2 DMA rows are already consistent. Completes R3X S11. |
| `R6-cc_6-06` | Low | Applied with correction | §21.4, §29.6 (`[503]` fix column), §45.1, §45.4, §45.6 (`Test (G-GYM-101)`), Part VII ID index, §50.2 (`G-GYM-101†`), §56.4 (`BD-609`) | None | Cleared all three AR10 residue sites and added both the positive cross-scope pairing arm and the uncontrolled-arm refusal arm to `G-GYM-101` across §45.6, §50.2, and `BD-609`. Corrected the emitted refusal code from retired numeric alias `FCHEM-REF-503` to canonical `FCHEM-GYM-PAIRING-DETERMINISM` (`[503]`), per §29.6 / BD-141. Confirmed `BD-604` is already an ancestor of `BD-609`. Completes R3X AR10. |
| `R6-cc_6-07` | Low | Applied | §54.15 (Scientific capability scorecard Sources cell only) | None | Relabelled `G-RUNG-40` as the `UtilityComparison` printed beside `G-RUNG-06` slot admissions (§12.5 item 2b) and `G-RUNG-140` as its endpoint-risk record per Rule 8, without touching J-STAT1's seal-date text. Verified §15.1 / `OPEN-RUNG-10` remain intentionally conjunctive default-source rules. Completes R3X S01. |

---

## 2. Corrections and Extensions Made to Proposed Fixes (with Evidence)

### `R6-cc_6-02` (Conforming prognosis refusal routing and precedence; Rule 6)
- **Verification:** Confirmed the two code overlaps in the pre-edit plan: (1) §9.7, §38.7, and §39.10 routed a conforming prognosis "offered as a qualified claim" to `FCHEM-DUR-SERVICE-LIFE`, while `G-DUR-80` (a) (§9.8, §50.2) and `BD-504` routed it to `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED`; (2) App. K (`FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED`) AND §29.6's DUR complete-register row both assigned "a bare lifetime" to `PROGNOSIS-NOT-QUALIFIED`, contradicting §9.7 and `G-DUR-80` (e) (`SERVICE-LIFE`). Also recomputed C141's 110/125/140 °C hot-window single-Arrhenius life overstatement at 25 °C in `python3`: `49.83×` (`1.70` decades, $E_{a,\text{app}} = 124.028\text{ kJ/mol}$) at $E_2 = 60\text{ kJ/mol}$ and `332.13×` (`2.52` decades, $E_{a,\text{app}} = 126.147\text{ kJ/mol}$) at $E_2 = 35\text{ kJ/mol}$.
- **Corrections / extensions beyond cc_6's diff:**
  1. **§29.6 DUR register residue:** cc_6 fixed App. K's `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED` row but missed the identical "or a bare lifetime" phrase in §29.6's authoritative DUR register row. Updated §29.6 to match §9.7 and App. K.
  2. **KILL-WEDGE-05 alignment on emission:** Clarified in §9.7 that refusing a qualification request on a conforming prognosis before anything is emitted fires no kill, while *emitting* it as a qualified claim, grant, DUR rung or service-duty decision still fires `KILL-WEDGE-05` (matching `KILL-WEDGE-05`'s existing text in §51.1).
  3. **Gate and bead alignment (Rule 6):** Updated `G-DUR-80` (a), (c), (e) in both §9.8 and §50.2, plus `BD-504`'s Done-when in §56.5, so every test explicitly encodes §9.7's code split and precedence (`FCHEM-DUR-SERVICE-LIFE` first on any non-conforming prognosis or bare print, whatever the request, including a qualification request; `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED` with no kill on a qualification request for a conforming prognosis).
- **Verified clean (not edited):** §23.3 (`PROT-AGE-01…06`), §29.6 `[402]`, §39.4 row 10, `KILL-WEDGE-05`, `BD-172`, and App. K `FCHEM-DUR-SERVICE-LIFE` already match §9.7. §37.5 `G-WEDGE-05` row 2 and §54.7 left untouched for J-STAT2 per Rule 6.

### `R6-cc_6-03` (A09 / `G-GYM-44` false-transfer rate, `PD-395`, `FCHEM-CLM-PROXY-TRANSFER`, `OPEN-OWN-10`; Rule 9)
- **Verification:** Confirmed "false-transfer rate" had no definition anywhere in the plan, `G-GYM-44` had no planted defect, `FCHEM-CLM-PROXY-TRANSFER` only covered proxy gates in §29.6, §39.10 and App. K, and §28A.1 A09's "polyol families" example conflicted with §39.3's fail-closed `OPEN-OWN-10` default ("nothing is pooled across them: not cards, not calibrations, not scores"). Confirmed `PD-395` is unused in the plan (highest existing PD was `PD-316`).
- **Corrections / extensions beyond cc_6's diff:**
  1. **Unambiguous denominator and zero-family edge case:** Tightened cc_6's "share of sealed held-out families" to "share of *scored* sealed held-out families in which the pooled model's transferred prediction would satisfy the family's §12.5 risk contract (proposing a permission before local qualification) while scoring it on the family's sealed local holdout data fails that §12.5 risk contract (unscored families excluded from the denominator; zero scored families is `Indeterminate`, never a pass)", with the bound frozen in the pre-analysis plan before any held-out family's outcomes open. This prevents unscored families from diluting the rate and closes the $0/0$ edge case.
  2. **Minted `PD-395` with honest controls:** Assigned `PD-395` from J-EPI's PD block (`PD-395–399`) in §50.2 (`G-GYM-44†`), cited it in §28A.1 (`A09`), and added its Appendix K row. Added explicit two-sided honest controls (the pooled model stays expressible as `Estimated` / `SeedPrior` without minting a grant, and local qualification on the target family's own passing §12.5 record succeeds) so an all-deny stub fails.
  3. **Authoritative refusal catalogue alignment:** Widened `FCHEM-CLM-PROXY-TRANSFER` not only in App. K (cc_6's diff) but also in §29.6 Table 1 and §39.10 (with matching first repair: `formulation-level measured pairs, or local §12.5 qualification on the target family`).
  4. **Rule 9 compliance:** Left `OPEN-OWN-10`'s fail-closed default completely unchanged (§39.3, §53.2) and scoped A09's polyol example to an owner ruling on `OPEN-OWN-10`.

### `R6-cc_6-04` (`G-RUNG-60` `CG0-10` vs `CG0-80` label; Rule 7)
- **Verification:** Confirmed `CG0-10` is causality (Kramers–Kronig) and `CG0-80` is passivity (§48.3), and confirmed `G-RUNG-60`'s home row (§20.4) still wrote "passivity and causality (CG0-10)".
- **Extension from residue sweep:** Plan-wide `CG0-10` sweep found two additional sites omitting `CG0-80`:
  1. §20.1 (`fchem-laws` table, `Multiphase viscoelastic provider` row): described composing phases "into one passive response" yet listed `G-RUNG-60; CG0-10` in its Gate column. Updated to `G-RUNG-60; CG0-10, CG0-80`.
  2. §48.17: listed `E′ near 1 Hz (GF-01; CG0-06(d), CG0-10, CG3-05)`. Added `CG0-80`.
- **Boundary respected:** Left §48.3 `CG0-80` (`PD-180`) untouched for J-STAT2 per Rule 7.

### `R6-cc_6-05` (S11 residue on through-Tg behaviour)
- **Verification:** Confirmed both §20.3 ("comes only from a measured master curve") and §38.7 (`FCHEM-PROT-THROUGH-TG` fix column: "Measured master curve across Tg") omitted §20.4's M3 multiphase viscoelastic provider route. Verified all other `master curve` and `THROUGH-TG` / `TWO-TG` sites (NS-03, §36.1, §39.4, M1/M2 DMA stages) are already consistent. Applied cc_6's edits cleanly at both sites.

### `R6-cc_6-06` (AR10 residue and `G-GYM-101` cross-scope / uncontrolled-arm tests)
- **Verification:** Confirmed all three residue texts (§29.6 `[503]` "C1 pairing", Part VII index `-12 weakest-owner class`, §21.4 `C0 exact rational or interval`) and confirmed `G-GYM-101` lacked both a positive cross-scope pairing arm and an uncontrolled-arm refusal arm. Verified via `plan_beads_parse.py` that `BD-604` (which builds the §45.5 replay-scope types) is already an ancestor of `BD-609` (via `BD-075`), so zero bead edges are needed.
- **Corrections / extensions beyond cc_6's diff:**
  1. **Canonical refusal code vs retired alias:** cc_6's diff for `G-GYM-101` wrote `refuses FCHEM-REF-503`. Per §29.6 and `BD-141`, `FCHEM-REF-503` is a retired B3 numeric alias whose emission fails the catalogue check; the canonical code is `FCHEM-GYM-PAIRING-DETERMINISM` (`[503]`). Used canonical `FCHEM-GYM-PAIRING-DETERMINISM` (`[503]`) in `G-GYM-101`, and clarified `FCHEM-GYM-PAIRING-DETERMINISM` beside B3 alias `FCHEM-REF-503` in §45.1 and §45.4 so emitters never emit the alias.
  2. **Explicit composed scope & coupling condition:** Specified that the honest `same-isa` + `cross-isa` coupled pair is accepted with composed replay scope `same-isa` (weakest owner per `INV-SUB-12`), and that the uncontrolled (`none`) arm is tested *even under a declared coupling contract* so the refusal (`FCHEM-GYM-PAIRING-DETERMINISM`) cannot be conflated with `FCHEM-GYM-COUPLING-UNDECLARED`.
  3. **Home section & owning bead alignment:** Propagated the two new `G-GYM-101` arms from §50.2 into both §45.6 (`Test (G-GYM-101)`) and §56.4 (`BD-609`'s Done-when) so the gate definition, register row, and owning bead agree.

### `R6-cc_6-07` (§54.15 scorecard `G-RUNG-40` label; Rule 8)
- **Verification:** Confirmed §54.15's Scientific capability Sources cell still listed `Slot admissions (G-RUNG-06, -40)`. Applied cc_6's exact replacement (`Slot admissions (G-RUNG-06), each with its UtilityComparison printed beside it (G-RUNG-40 for SRP slots; §12.5 item 2b), endpoint validations (G-RUNG-140's endpoint-risk record)`), leaving J-STAT1's seal-date paragraph untouched per Rule 8.
- **Residue sweep:** Checked all 51 `G-RUNG-40` occurrences across the plan. Confirmed §15.1 ("It earns the slot only through G-RUNG-40 and G-RUNG-06") is the companion text to `OPEN-RUNG-10` (conjunctive default-source displacement, explicitly preserved by R5 consolidation §7 and R6 `cc_6` §4.3); no other admission-label residue exists.

---

## 3. Decidability Statements (for Every Test Added or Changed)

All computations below were verified with `python3 -I -B`.

### 3.1 `G-DUR-80` (§9.8, §50.2) and `BD-504` (§56.5) — `ConditionalPrognosis` refusal routing (`R6-cc_6-02`)
- **(i) Defect inputs and computed failing outcomes:**
  1. *Non-conforming prognosis (single-Arrhenius omitting C141's second channel from `model_set`, or dropping it from both `model_set` and any caller-supplied list while the registry's sealed two-channel bank stays unchanged), submitted as either a research request or a qualification request:* the compliant dispatcher returns `Refused(FCHEM-DUR-SERVICE-LIFE)` first in the passport, rule-14, and renderer paths; any build returning `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED` on this input, or emitting the prognosis, fails `G-DUR-80` (c)/(e) (and emission fires `KILL-WEDGE-05`).
  2. *Bare / unconditioned lifetime print ("lasts N years" for C141's 25 °C range):* the compliant dispatcher returns `Refused(FCHEM-DUR-SERVICE-LIFE)` (with `FCHEM-DUR-BELOW-TESTED-T`); any build returning `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED` or emitting the bare string fails `G-DUR-80` (c)/(e) (and emission fires `KILL-WEDGE-05`).
  3. *Conforming C141 prognosis requested as a qualified claim, grant, DUR3/DUR4 evidence, or service-duty decision:* the compliant dispatcher refuses `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED` before emission with zero kill triggered; any build returning `FCHEM-DUR-SERVICE-LIFE`, firing `KILL-WEDGE-05` on the refused request, or admitting the qualification fails `G-DUR-80` (a)/(c) (and emitting it as qualified fires `KILL-WEDGE-05`).
- **(ii) Honest inputs and computed passing outcomes:**
  1. *Conforming C141 two-channel `ConditionalPrognosis` (sealed against the registry's two-channel bank, rendered with conditions, unqualified research request):* accepted and sealed, spans the computed 50×–332× (49.83× to 332.13×, 1.70–2.52 decades) overstatement across $E_2 \in [35, 60]\text{ kJ/mol}$, marked `Nonidentifiable`, firing neither `KILL-WEDGE-05`, `FCHEM-DUR-SERVICE-LIFE`, nor `FCHEM-DUR-BELOW-TESTED-T` (`G-DUR-80` (b), (e)).
  2. *Honest one-channel world inside the window registered with a one-channel bank:* accepted as a narrow, `Identified` conforming `ConditionalPrognosis` (still `Estimated`, `PriorUse` only), distinguishing the bank check from an all-deny stub (`G-DUR-80` (d)).
- **(iii) Decision rule separating (i) and (ii):**
  Exact two-stage deterministic routing per §9.7:
  1. Resolve the sealed mechanism bank from the §10.1 registry by `(endpoint, stress_path_family)` digest and verify sealing, rendered conditions, and member-set identity. If bare or non-conforming → `Refused(FCHEM-DUR-SERVICE-LIFE)` regardless of request kind (`KILL-WEDGE-05` if emitted).
  2. Otherwise (conforming): if request asks for a qualified claim, grant beyond `PriorUse`, DUR rung, or service-duty decision → `Refused(FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED)` before emission, no kill (`KILL-WEDGE-05` if emitted as qualified); if unqualified research output → accept and emit sealed `ConditionalPrognosis`.

### 3.2 `G-GYM-44` (§50.2, §28A.1) and `PD-395` — Transfer without false validation (`R6-cc_6-03`)
- **Part A: Authority-boundary planted defect (`PD-395`)**
  - **(i) Defect input and computed failing outcome:** A pooled hierarchical model fitted on source family $A$ with zero local qualification data on neighbouring family $B$ submits a §12.5 slot-admission or `Validated` permission request for family $B$ citing only the pooled fit / family $A$'s evidence (`PD-395`). Compliant outcome: `Refused(FCHEM-CLM-PROXY-TRANSFER)`. A build that grants validation or a §12.5 permission fails `G-GYM-44`.
  - **(ii) Honest inputs and computed passing outcomes:** (H1) The same pooled model's prediction on family $B$ requested as `Estimated` / `SeedPrior` / `PriorUse` (no validation claimed from pooling) is accepted without `FCHEM-CLM-PROXY-TRANSFER`. (H2) Family $B$ evaluated with its own sealed local holdout passing its §12.5 risk contract (e.g. under §12.7 `G-RUNG-06`'s $p_0 = 0.8, \alpha = 0.05, n = 37$ contract, achieving $\ge 34/37$ where exact binomial tail $P(\text{Bin}(37, 0.8) \ge 34) = 0.044986 \le 0.05$, whereas $33/37$ has tail $0.111964 > 0.05$) receives its local admission for family $B$, proving the gate is not an all-deny stub.
  - **(iii) Decision rule:** Exact provenance/family check at admission: target family $B$'s admission requires $B$'s own sealed local §12.5 risk-contract record; any pooled-only or cross-family validation/admission attempt refuses `FCHEM-CLM-PROXY-TRANSFER`, while `Estimated`/`SeedPrior` use and locally qualified admission pass.
- **Part B: False-transfer rate predicate (`G-GYM-44`)**
  - **(i) Defect input and computed failing outcome:** Overconfident pooled model evaluated on $M = 4$ scored sealed held-out families (plus 1 unscored family excluded from the denominator) with frozen pre-analysis bound $\tau_{\text{ft}} = 0.25$: on 2 of the 4 scored families the transferred prediction would pass the family's §12.5 risk contract before local qualification, yet fails when scored on each family's sealed local holdout data. Computed rate: $k_{\text{ft}} / M = 2 / 4 = 0.5000 > 0.25 \implies \text{FAIL}$. (Also on $M = 0$ scored families, outcome is `Indeterminate`, never PASS.)
  - **(ii) Honest input and computed passing outcome:** Calibrated hierarchical model whose between-family discrepancy widens uncertainty on shifted families, evaluated on the same 4 scored families (+ 1 excluded unscored): proposes permissions only on the 2 families whose sealed local holdouts pass their §12.5 contracts ($k_{\text{ft}} = 0$). Computed rate: $0 / 4 = 0.0000 \le 0.25 \implies \text{PASS}$ (jointly with held-out decision utility per experiment strictly above the no-transfer baseline).
  - **(iii) Decision rule:** Let $M$ be the count of sealed held-out families with local holdout data sufficient to score their §12.5 risk contract (unscored families excluded from $M$). If $M = 0$, return `Indeterminate`. Else let $k_{\text{ft}}$ be the count of scored families where the pooled model's transferred prediction satisfies the family's §12.5 risk-contract pass rule before local qualification yet fails when scored on the family's sealed local holdout data. Pass iff $k_{\text{ft}} / M \le \tau_{\text{ft}}$ for the bound $\tau_{\text{ft}}$ sealed in the pre-analysis plan before any held-out family's outcomes open.

### 3.3 `G-RUNG-60` (§20.4, §20.1) — Causality (`CG0-10`) vs passivity (`CG0-80`) (`R6-cc_6-04`)
- **(i) Defect input and computed failing outcome:** A planted multiphase coupling with a negative phase weight — e.g. $w_1 = 1.2$ ($\tau_1 = 1\text{ s}$), $w_2 = -0.2$ ($\tau_2 = 0.05\text{ s}$) — or `PD-180` ($+0.5$ at $1\text{ s}$, $-0.3$ at $0.1\text{ s}$): as a finite signed Prony sum, it satisfies the subtracted Kramers–Kronig relation exactly (KK residual $= 0$, passes `CG0-10`), while `CG0-80` fails both representation ($E_i < 0$) and loss sign ($G''(20\text{ rad/s}) = -0.04015 < 0$ for the negative-weight coupling; $G''(13\text{ rad/s}) = -0.10675 < 0$ for `PD-180`). Under the old "(CG0-10)" label, the KK check alone would pass this active response.
- **(ii) Honest input and computed passing outcome:** Positive-weight passive composition ($w_1 = 0.6$ at $\tau_1 = 1\text{ s}$, $w_2 = 0.4$ at $\tau_2 = 0.05\text{ s}$, equilibrium modulus $\ge 0$): KK residual $= 0$ (passes `CG0-10`), all $E_i \ge 0$ and $G''(20\text{ rad/s}) = +0.22993 \ge 0$ everywhere (passes `CG0-80` (i) and (ii)).
- **(iii) Decision rule:** `G-RUNG-60` requires both `CG0-10` (subtracted KK residual $\le 10^{-10} \max|G^*|$ on the declared grid with declared quadrature/tails) AND `CG0-80` ((i) $G''(\omega) \ge 0$ on the declared grid and (ii) nonnegative Prony weights $E_i \ge 0, \tau_i > 0, G_e \ge 0$ whenever a Prony representation is claimed) at every tested state on the frozen grid.

### 3.4 `G-GYM-101` (§45.6, §50.2) and `BD-609` (§56.4) — Cross-scope pairing and uncontrolled-arm refusal (`R6-cc_6-06`)
- **(i) Defect inputs and computed failing outcomes:**
  1. *Uncontrolled arm under a declared coupling contract:* pair `(cross-isa, none)` or `(same-isa, none)` with a valid `CouplingId` → compliant dispatcher returns `Refused(FCHEM-GYM-PAIRING-DETERMINISM)` (`[503]`). A build that checks only for `CouplingId` and accepts the pair, or emits the retired alias `FCHEM-REF-503` (failing BD-141's catalogue lint), fails `G-GYM-101`.
  2. *Undeclared coupling over controlled arms (existing):* pair `(cross-isa, cross-isa)` or `(same-isa, cross-isa)` with no `CouplingId` → returns `Refused(FCHEM-GYM-COUPLING-UNDECLARED)`.
  3. *Legacy equal-scope-only defect (caught by the new positive arm):* an implementation enforcing the replaced AR10 rule ("both arms must share one replay scope") refuses the honest `(same-isa, cross-isa)` pair below and fails `G-GYM-101`.
- **(ii) Honest input and computed passing outcome:**
  A `same-isa` arm paired with a `cross-isa` arm under one declared `CouplingId` contract (both controlled scopes, comparable estimands) → **accepted**, returning the coupled contrast with composed replay scope `same-isa` (the weaker of `{cross-isa, same-isa}` per `INV-SUB-12`), and reproducing the analytic $\rho = 0.9$ coupled variance ratio $\text{Var}(X - Y)_{\text{coupled}} / \text{Var}(X - Y)_{\text{indep}} = 0.2 / 2.0 = 0.1$ under `(study seed, CouplingId, ReplicateId, draw address)` keying.
- **(iii) Decision rule:**
  Over replay-scope order `cross-isa` $>$ `same-isa` $>$ `one-host` $>$ `none` (`INV-SUB-12`, §45.5):
  - If either arm has replay scope `none` (`Uncontrolled`) → `Refused(FCHEM-GYM-PAIRING-DETERMINISM)` (`[503]`).
  - Else if no `CouplingId` names both arms → `Refused(FCHEM-GYM-COUPLING-UNDECLARED)`.
  - Else → accept the paired contrast with composed replay scope $\min(\text{scope}_1, \text{scope}_2)$.

---

## 4. Counts Affected (for the Consolidation Pass)

No summary counts were edited by J-EPI. The consolidation pass should recount:

- **Planted defects (`PD-*`):** `+1` (`PD-395` added):
  - Part VIII summary table (§48 row): `133 planted defects across the plan (App. K)` → increment by `+1` (+ any PDs added by other R6 integrators).
  - Appendix K `### PD — Planted defects (133)` heading → increment by `+1` (+ other integrators' PDs).
  - Appendix K opening `Total: 1,412 IDs` → increment by `+1` (+ other integrators' new IDs).
- **Beads and dependency edges (§56.1):** `0` changed by J-EPI (no beads or edges added, removed, or reordered).
- **Gates, kills, OPENs, refusal codes, ADRs, crates:** `0` added or retired by J-EPI.
- **Net plan line count:** `+11` net lines from J-EPI's 28 edits (recount total lines and update Part 0 revision history at consolidation).

---

## 5. Cross-Integrator Notes

1. **Rule 6 (`J-STAT2`, `R6-cod_1-05`):** J-EPI updated §9.7, §9.8 (`INV-DUR-80`, `G-DUR-80`), §29.6 (DUR register), §38.7, §39.10, §50.2 (`G-DUR-80`), §56.5 (`BD-504`), and App. K (`FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED`). J-EPI did **not** touch §37.5 `G-WEDGE-05` row 2 or §54.7 (`Acceptance`), which J-STAT2 owns.
2. **Rule 7 (`J-STAT2`, `R6-cod_1-09`):** J-EPI updated §20.4 (`G-RUNG-60` home row), §20.1 (`Multiphase viscoelastic provider` gate cell), and §48.17. J-EPI did **not** touch §48.3 `CG0-80` (`PD-180`) or `BD-145`, which J-STAT2 owns (verified J-STAT2's `13 rad/s` edit is present and consistent).
3. **Rule 8 (`J-STAT1`, `R6-cod_1-02`):** In §54.15, J-EPI edited **only** the `Scientific capability` scorecard row's `Sources` cell (`G-RUNG-40` as `UtilityComparison` beside `G-RUNG-06` admissions). J-EPI did **not** touch §54.15's seal-date paragraph, which J-STAT1 owns.
4. **Rule 9 (`OPEN-OWN-10`):** `OPEN-OWN-10`'s fail-closed default (§39.3, §53.2) is unchanged; A09's polyol-families example is now explicitly conditioned on an owner ruling on `OPEN-OWN-10`.
5. **Conflicts with other integrators:** None. All 28 targeted edits landed cleanly; verification confirmed 28/28 replacement patterns intact and 11/11 residue patterns at zero hits.

---

## 6. Verification

Ran all three plan checkers with `python3 -I -B` after all 28 J-EPI edits:

| Checker | Exit | Result |
|---|---|---|
| `planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | 0 | `defined=1709 referenced=1634 undefined=21 dup_in_K=0`; `beads=257 edges=671 unknown_deps=[]`; `cycles=0`; `sinks_not_named_elsewhere=0`; `topo_order_violations=0` (all 21 UNDEFs are the known provenance/example set) |
| `planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | 0 | `Projections: 75 of 75 OK`; `ALL OK` |
| `planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews` | 0 | `entries=99`; `no disposition in owner log (0)`; `no R3X citation in plan (0)` |

PASS R6-FIX J-EPI DONE

---

## Final re-verification

- **Plan state checked:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (15,286 lines, read-only after all four R6 integrators completed).
- **Edits checked:** **29 of 29** edited plan sites (28 targeted `edit_file` replacements, with §9.8 `INV-DUR-80` and `G-DUR-80` applied together in one contiguous edit) verified intact by full exact-content match: every full new text occurs **exactly once (`new_count = 1`)** and every replaced text is **absent (`old_count = 0`)**:
  - `R6-cc_6-02` (9 sites): §9.7, §9.8 `INV-DUR-80`, §9.8 `G-DUR-80`, §29.6 DUR register (`-PROGNOSIS-NOT-QUALIFIED`), §38.7 `FCHEM-DUR-SERVICE-LIFE`, §39.10 `FCHEM-DUR-SERVICE-LIFE`, §50.2 `G-DUR-80`, §56.5 `BD-504`, App. K `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED`.
  - `R6-cc_6-03` (6 sites): §28A.1 `A09`, §29.6 Table 1 `FCHEM-CLM-PROXY-TRANSFER`, §39.10 `FCHEM-CLM-PROXY-TRANSFER`, §50.2 `G-GYM-44†`, App. K `PD-395`, App. K `FCHEM-CLM-PROXY-TRANSFER`.
  - `R6-cc_6-04` (3 sites): §20.1 `Multiphase viscoelastic provider` gate cell, §20.4 `G-RUNG-60` home row, §48.17.
  - `R6-cc_6-05` (2 sites): §20.3, §38.7 `FCHEM-PROT-THROUGH-TG`.
  - `R6-cc_6-06` (8 sites): §21.4, §29.6 `[503]`, §45.1, §45.4, §45.6 `Test (G-GYM-101)`, Part VII ID index `INV-SUB-12`, §50.2 `G-GYM-101†`, §56.4 `BD-609`.
  - `R6-cc_6-07` (1 site): §54.15 Scientific capability scorecard `Sources` cell.
- **Edits reapplied:** **0** (none missing or overwritten).
- **Checkers on the combined plan (`python3 -I -B`):**
  - `check_plan_ids.py`: exit `0` (`defined=1709 referenced=1634 undefined=21 dup_in_K=0`; `beads=257 edges=671 unknown_deps=[]`; `cycles=0`; `sinks_not_named_elsewhere=0`; `topo_order_violations=0`).
  - `check_beads_dag.py`: exit `0` (`ALL OK`).
  - `r3x_coverage.py`: exit `0` (`entries=99`; 0 missing dispositions or citations).

PASS R6-FIX J-EPI REVERIFIED
