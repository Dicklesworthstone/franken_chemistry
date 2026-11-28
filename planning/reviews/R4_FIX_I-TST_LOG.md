# R4 fix integration log: I-TST

**Scope.** R3XA-V2-03…10 and R3XA-V2-12…22 (`R3X_AUDIT_V2.md`): verification tests, VOI, durability and DUR4
sizing, design of experiments, KILL-WEDGE-05. V2-01, V2-02 and V2-11 belong to I-EV.

**Method.** Every "old" block was located by content in the live plan before each edit; every edit was made with the
Edit tool after re-reading its region. Every statistic touched was recomputed with python3. Scripts are in
`$TMPDIR/I-TST/` (`/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/I-TST/`): `dur4.py` (binomial sizing, n = 59,
DUR4 parameterization), `restarts.py` (confidence-sequence and e-process restarts against fs-eproc's betting rule),
`kk.py` (Kramers–Kronig quadrature), `pd01.py` and `pd01_search.py` (CG0-06 normalized ratio), `holm.py` (Holm and
e-BH subset), `anc.py` and `anc2.py` (bead ancestry for new Done-when tests), and `verify.py` (80 presence checks, all
exactly once at the end of the pass).

## 1. Dispositions

| Finding | Severity | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|
| R3XA-V2-03 | Medium | Applied | §2 milestone table (M5–M6), NS-03 TARGETs, §37.5 G-WEDGE cap row, §40.1 and §40.2 month 36, §40.4, §54.1 M6, §54.7 owner rulings, §54.11; residue: the §40 failure-mode row "DUR4 is promised inside 24 months" | — | All nine sites now say "no 36-month DUR4" and keep a shorter, fully ascertained H admissible. Residue fix: the detector "any roadmap line with DUR4 before month 36" contradicted §9.2's DUR4 "Earliest" column and OPEN-OWN-08's own consequence. It now flags a DUR4 claim at H dated before enrollment + H, or a 36-month claim before month 36 |
| R3XA-V2-04 | Medium | Applied | Spine item 10, NONGOAL-01, §34 table, §38.7 and §39.10 `SERVICE-LIFE` fix columns, §40.0, glossary DUR0–DUR4, D-015, E.16, App. K DUR4 | — | Ten sites. Spine item 10 also carries the EP-18 qualification ("nothing qualified … `ConditionalPrognosis` may still be expressed") |
| R3XA-V2-05 | Medium | Applied | §37.5 G-WEDGE-06 row 1, §50.4 G-WEDGE-06, §54.8 acceptance, §53.2 OPEN-OWN-08, App. K G-WEDGE-06 | — | Verified that at q_max = 0.10 the zero-failure count is 29 (bound 0.098145; 28 gives 0.101466), so the old "≥ 59" text would refuse a valid design |
| R3XA-V2-06 | Medium | Applied with correction | §51.1 KILL-WEDGE-05 (trigger and gate column), App. K KILL-WEDGE-05, §36.7, §9.8 G-DUR-80 new arm (e), §50.2 G-DUR-80 row, BD-504 Done-when | — | See §2.1. The exemption covers only a sealed prognosis whose model set carries every registered alternative |
| R3XA-V2-07 | Medium | Applied with correction | Anti-goal 6, NS-02, §9.0 Outputs and Temperature rows, §39.8 FACT, §39.10, §39.13, §53.2 OPEN-OWN-12 (question, default, consequence), §53.3, §54.5, App. H C042, App. K (OPEN-OWN-12, `FCHEM-DUR-BELOW-TESTED-T`); residue: the §11.2 unknowns-table row "Mechanism change between test window and service" | — | See §2.2. All 14 edits applied. The §11.2 default "No claim below the lowest tested T" was residue that the audit did not list |
| R3XA-V2-08 | Medium | Applied | §36.7 failure-mode table | — | Rechecked: PD-180 is KK-consistent (causal) but active, so KK cannot be the guard |
| R3XA-V2-09 | Medium | Applied with correction | §35.1 new "Allocation on the sheet" bullet, §25.7 G-GYM-80 new arm (e), §50.2 G-GYM-80 row, BD-501 Done-when | — | See §2.3. The BD-501 test is split by bead ancestry |
| R3XA-V2-10 | Medium | Applied with correction | §27.4 admission sentence and KILL-GYM-02, §50.2 G-GYM-08 row, §51.1 KILL-GYM-02, BD-162 Done-when; residue: §29.2 `eval.voi` op row, App. K KILL-GYM-02 and `FCHEM-GYM-VOI-GATED` | — | See §2.4. I-EV added arm (d) (selection) at the same time, and both objectives keep arms (c) and (d) |
| R3XA-V2-12 | Low | Applied with correction (edits 1–4, 6); edit 5 merged into R3XA-V1-13 | `ClaimPassport` comment (§6), §11 failure modes, §29.6 PROT row, §38.7 header, glossary "Claim passport" | — | See §2.5. I-EV already applied the §39.8 line under V1-13, with the cost-model, contingency and residual content V2-12 proposed |
| R3XA-V2-13 | Low | Applied with correction | App. E.8 | — | See §2.6. "Passivity needs Eᵢ ≥ 0" is false as a necessary condition and is restated as a sufficient one |
| R3XA-V2-14 | Low | Applied | §48.3 CG0-10 planted cell; CG0-80 honest cell; BD-145 Done-when; App. K PD index | **PD-130** (proposed by V2-14; 0 prior hits) | Closed-form and numerical residuals agree: −0.182137, −0.333303, −0.207692 at ω = 0.3, 0.7, 1.5. G″ ≥ 0 for every ω. CG0-80's honest column and BD-145 now name PD-130, so the separation is tested in both directions |
| R3XA-V2-15 | Low | Applied | §48.3 CG0-10 criterion; BD-145 Done-when | — | Truncation at 5,000 rad/s leaves −1.273e-4 at every test ω, equal to −2/(π·5000). The Cauchy-weighted rule (QAWC) with the analytic remainder gives ≤ 1.1e-16, a figure added to the text |
| R3XA-V2-16 | Low | Applied with correction | §10.3 restart paragraph (the trailing sentence was rewrapped) | — | See §2.7. New Monte Carlo figures |
| R3XA-V2-17 | Low | Applied with correction | §48.3 CG0-06 planted cell | — | See §2.8. The proposed 9.0e-3 is not PD-01's value |
| R3XA-V2-18 | Low | Applied | §10.5 | — | Consistent with §10.3: alarms only demote, so FDR accounting grants nothing |
| R3XA-V2-19 | Low | Applied | BD-500 Done-when | — | Recomputed: 0 violations in 200,000 random vectors (Bonferroni ⊆ Holm ⊆ e-BH). The audit's proof also holds: (k − 1)(m − k) ≥ 0 |
| R3XA-V2-20 | Low | Applied | §49.3 rules 11 and 14 (rule 14 tail rewrapped); BD-500 Done-when | — | Added the test the audit left implicit: `check-chem-claims` refuses an ER-V or DUR4 row whose receipt's target is `Fdr`. BD-059, which owns the checker, is an ancestor of BD-500 (`anc.py`), so no edge was needed |
| R3XA-V2-21 | Low | Applied | §50.2 G-GYM-05 row, §26.5 G-GYM-05 sentence | — | Consistent with BD-163 ("or the gap ladder only") and the gate's "Gap ladder only" fallback |
| R3XA-V2-22 | Low | Applied | NS-07 (paragraph rewrapped locally), §38.5 foil set, glossary "Foil material" | — | Matches §28.1's role DESIGN and G-GYM-83 (d) |

**Totals.** Applied 11 (V2-03, -04, -05, -08, -14, -15, -18, -19, -20, -21, -22). Applied with correction 8 (V2-06,
-07, -09, -10, -12, -13, -16, -17). Rejected 0. One sub-edit (V2-12 edit 5) was merged into R3XA-V1-13.

## 2. Corrections to the proposed fixes, with evidence

### 2.1 V2-06: KILL-WEDGE-05 exempts only a full-model-set prognosis

As proposed, any "sealed, conditioned, unqualified `ConditionalPrognosis`" would not trigger the kill. That also
exempts a prognosis whose model set is one Arrhenius line. G-DUR-80 (c) plants exactly that loophole, §9.1 says "a
generic Arrhenius fit cannot narrow it", and EP-18 says "do not use generic Arrhenius fits to satisfy it". MR47 forbids
a life "from a constitutive formula or one accelerated test".

- **Kill trigger.** The kill now also fires on a prognosis rendered "with a model set that omits a registered
  mechanism alternative". The exemption covers only a prognosis "over every registered alternative".
- **Arm (e).** It states that a bare "lasts N years" print is refused with `FCHEM-DUR-SERVICE-LIFE` (the plan's code
  for a "lasts N years" mapping, §38.7) as well as `FCHEM-DUR-BELOW-TESTED-T`. Both that print and the arm (c)
  single-Arrhenius prognosis fire KILL-WEDGE-05.
- **Registers.** G-DUR-80 (e) was added to the kill's gate column, the §50.2 register row and BD-504, so the
  acceptance test is in the bead.

### 2.2 V2-07: same model-set qualifier, and INV-DUR-01's refusal-text allowance

- **Anti-goal 6.** The proposed "a sealed, unqualified `ConditionalPrognosis` is not this" sits next to "Lifetimes
  from one Arrhenius line". The text now reads "…whose model set carries every registered mechanism alternative is not
  this" (same reason as §2.1).
- **OPEN-OWN-12 consequence.** The proposal said "service life" appears "only in a `ConditionalPrognosis`'s
  conditional wording". INV-DUR-01 also allows it in refusal text, so the text now reads "only in refusal text and a
  `ConditionalPrognosis`'s conditional wording".
- **§36.7 (V2-06 edit 3).** It carries the same model-set qualifier and cites INV-DUR-80.

### 2.3 V2-09: BD-501's new test respects bead ancestry

The proposed e2e appends "a swapped run at ingest recorded as a `ProtocolDeviation`". `anc2.py` shows the following:

- `lab.sheet` (BD-108) is an ancestor of BD-501.
- `ingest.observation` (BD-151) and the Shadow Lab (BD-167) are not.

BD-501 therefore now tests the sheet through BD-108 and the plan-versus-actual check as a unit test. The ingest wiring
is "on the Shadow Lab once BD-151 and BD-167 land", the same deferral pattern BD-501 already uses for its planted-world
arms. No edge was added. G-GYM-80 (e) and the §50.2 row cite §35.1.

### 2.4 V2-10: arm (d) applies to both objectives

While I worked, I-EV (EP-01) added G-GYM-08 arm (d) (PD-120, selection) in §27.4, §50.2 and BD-162. The audit's
per-objective split named only arms (a)–(c). The applied split is:

- **Decision campaigns:** arms (b), (c) and (d).
- **Characterization campaigns:** arms (a), (c) and (d).

Neither objective skips the gaming or selection arm, so nothing is loosened. The BD-162 criterion is now per objective
and names its arms.

### 2.5 V2-12: wording follows reconciliation rule 3

The §38.7 column header is "Measurement or experiment set that would decide it (`EvidenceActionPlan` head, §7.6)",
not "Evidence-action plan (head; §7.6)". This matches the brief's single EP-21 wording and I-EV's V1-13 and V2-11
text. The `ClaimPassport` comment is "// open causes; plan's first step (IW-03; §7.6)". The proposed comment pushed
the code line to 134 characters.

### 2.6 V2-13: Eᵢ ≥ 0 is sufficient for passivity, not necessary

Counterexample: E₁ = 1 at τ = 1 s and E₂ = −0.01 at τ = 1.01 s. The ratio of the negative term to the positive one in
E″ is 0.0101·(1 + ω²)/(1 + 1.0201ω²) ≤ 0.0101 < 1, so E″ > 0 at every ω while a weight is negative. E.8 now says
"Eᵢ ≥ 0, τᵢ > 0 make the series thermodynamically admissible and passive", cites CG0-06 (d) and CG0-80, and keeps the
proposal's KK-versus-sign sentence.

### 2.7 V2-16: recomputed restart figures

`restarts.py` reimplements fs-eproc's `BettingEProcess` from frankensim HEAD 1db0c116
(`crates/fs-eproc/src/lib.rs`):

- aggressiveness 0.5;
- cap 0.5/max(m, 1 − m);
- a plug-in bet with a pseudo-observation at the null;
- rejection at log wealth ≥ −ln α.

The setup is 10⁴ resolutions at miss probability exactly ε = 0.2, split into scheduled segments. The results over six
seeds of 10,000 runs (60,000 runs) were:

| Fresh starts | Recycled α = 0.05 | Spending α/[r(r+1)] | Budget α·R/(R+1) |
|---|---|---|---|
| 50 | 0.4486–0.4609 (pooled 0.454) | 0.0070–0.0087 (pooled 0.008) | 0.0490 |
| 200 | 0.5641–0.5752 (pooled 0.568) | 0.0010–0.0019 (pooled 0.0016) | 0.0498 |

The plan now gives the pooled 60,000-run values and keeps 0.415 and 0.545 as the first 400-run pass. The audit's
"about 0.009" for 50 starts is slightly high; 0.008 is the pooled figure. The spending sum is stated as R segments
spending α·R/(R+1) < α.

The same script reproduces three of the plan's other figures:

- one boundary monitor false-alarmed in 0.024 of 2,000 runs (the plan says 0.022, within about 1 SE);
- at p = 0.35 every run demoted, with a median of 61 resolutions (exact);
- an all-miss stream crosses 1/α at n = 9 (exact).

### 2.8 V2-17: 9.0e-3 belongs to a unit-rate cycle, not to PD-01

**The audit's figure is right for its own network.** `pd01.py` reproduces 9.0103e-3 for A⇌B⇌C⇌A with every rate
constant 1 and one reverse rate ×1.5.

**That network is not PD-01.** Unit rates give a cycle flux of −4.76e-2, σ/R of 1.93e-2 and 14.29% off Boltzmann.
PD-01 records −4.24e-2, 1.72e-2 and 16.233%. Neither the plan nor B6 records PD-01's rate constants.

**PD-01's ratio cannot be pinned down.** On a small grid, `pd01_search.py` finds 1,035 rate sets that reproduce
PD-01's flux and σ/R, with normalized ratios from 1.7e-3 to 9e-3.

**The applied text** keeps the requirement that the fixture record the dimensionless ratio criterion (b) tests, at its
own rate constants, and that the ratio exceed 1e-12 by orders of magnitude. It cites 9.0e-3 only as "the same ×1.5
defect on a cycle with all rate constants 1". It also labels the unnormalized σ_ss/R 1.72e-2 as "in rate units".

### 2.9 Statistics verified unchanged (my area; `dur4.py`)

All of the following match the plan exactly:

- 1 − 0.05^(1/n) at n = 10, 30, 58 and 59: 0.258866, 0.095034, 0.050339 and 0.049508.
- ln 0.05/ln 0.95 = 58.404.
- One failure in 59: upper bound 0.0778979, and P[X ≤ 1 | 59, 0.05] = 0.1990828.
- The whole §9.6 table (q_max 0.10, 0.05 and 0.01; 0–3 failures), each design also refused one unit short.
- Planned power: 0.5527 at q₁ = 0.01 and 0.3036 at q₁ = 0.02. The smallest 80% designs are 124 units accepting ≤ 2
  failures (0.8716) and 234 units accepting ≤ 6 (0.8091), the same whether or not the search is restricted to minimal
  counts.
- 0/59 at q_max = 0.01 gives 0.0495.

## 3. Counts affected (for the consolidation pass; none edited)

- **App. K PD index.** The heading "### PD — Planted defects (108)" needs +1 for PD-130.
- **Gate arms.** G-DUR-80 goes from four arms to five, (a)–(e). G-GYM-80 goes from four to five, (a)–(e). I found no
  summary count that cites either.
- **Unchanged registers.** There are no new gates, kills, OPEN items, INV rows, refusal codes, ADRs or beads, and the
  §48 count of "74 gates" is unchanged.
- **Bead Done-when cells edited.** BD-145, BD-162, BD-500, BD-501 and BD-504. No dependency cell changed.
- **Checker runs at the end of my pass (provisional while others edit).**
  - `check_beads_dag.py`: 257 beads, 667 edges, cycles=0, topo_order_violations=0, unknown_deps=[], and every
    negative control refused on the final run. A mid-pass run had reported one control, "WK0/WK1 without BD-180 →
    BD-400 → NOT REFUSED", as not refused. It did not involve my edits and had cleared by the final run.
  - `check_plan_ids.py`: dup_in_K=0, and PD-130 resolves. The 26 undefined IDs are not mine (see §4.3).

## 4. Cross-integrator notes

1. **I-EV, V1-13 and V2-12 edit 5.** The §39.8 "(4) typed refusals with a measurement plan" sentence was already
   rewritten by I-EV, including V2-12's cost-model, contingency and residual content. I recorded it as merged and did
   not edit it.
2. **I-EV, G-GYM-08 arm (d).** PD-120 is still UNDEF in `check_plan_ids.py`: no App. K row exists yet. My
   per-objective admission text cites arm (d) in both objectives, so if I-EV renames or drops arm (d), §27.4, the §50.2
   G-GYM-08 row, KILL-GYM-02 and BD-162 need the same change.
3. **Open checker items not from I-TST.** I changed no edges. The mid-pass bead-DAG control failure (BD-400 under
   WK0/WK1 without BD-180) had cleared by my final run. Undefined IDs still open on that run include PD-120, PD-121,
   PD-250 and OPEN-SUB-170.
4. **Now-redundant reading rules in §9.6.** "'≥ 59' elsewhere in this plan names the worked design…" and "Elsewhere in
   this plan 'no DUR4 under a 24-month cap' means that flagship claim" no longer have residue to explain. I left them,
   since they are harmless and the first also declares the 59/59 regression fixture. The consolidation pass may trim
   the second.
5. **OPEN-OWN-08 defaults left unchanged.** "No DUR4 claim within the plan" (Part 0 owner defaults, §53.2 default,
   §53.3, §54.5 "-08") and §53.3's "no DUR4 (RISK-23)" are OPEN-OWN-08's fail-closed defaults (no funded enrollment;
   q_max unset, OPEN-OWN-11), not the 24-month-cap reading. They are consistent with §9.6.
6. **Summary refusal rows left unchanged.** The §29.6 catalogue row "VOI before G-GYM-08" (FCHEM-GYM-VOI-GATED) and
   the "VOI after G-GYM-08" mentions in §3 and §11 are summaries. The per-objective rule lives in §27.4, the §29.2 op
   row and App. K.
